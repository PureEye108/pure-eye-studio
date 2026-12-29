//! Slow, soft pictures made once for every photo: brightness without fine detail, haze, and the look of the camera. They work at any zoom.
use super::{colour::{self, app, luma, step, Lab, Table}, sensor::{mend, Level, Photo, ONE}, settings::Profile};
use rayon::prelude::*;

pub struct Maps { pub w: usize, pub h: usize, /// linear Rec. 2020 with the camera's white balance
    pub px: Vec<[f32; 3]>, /// log2 of the brightness, smooth but with edges
    pub base: Vec<f32>, /// how much of the light comes through the haze
    pub clear: Vec<f32>, pub air: [f32; 3], /// noise of the full size picture in the square root of the light
    pub noise: f32, /// how much larger red and blue lie than green
    pub fringe: [f32; 2], pub look: Look }
/// The tone curve and colours of the camera, learned from the small picture inside the RAW file.
#[derive(Clone)]
pub struct Look { /// (log2 brightness in, brightness out)
    pub curve: Vec<[f32; 2]>, pub hue: [f32; 8], pub sat: [f32; 8], pub learned: bool }

pub const HUES: [f32; 8] = [29.0, 58.0, 103.0, 142.0, 195.0, 255.0, 305.0, 345.0];
/// The two neighbours of a hue (degrees) and the share of the second.
#[inline(always)] pub fn hue_place(h: f32) -> (usize, usize, f32) { let h = h.rem_euclid(360.0); for i in 0..7 { if h >= HUES[i] && h < HUES[i + 1] { let f = (h - HUES[i]) / (HUES[i + 1] - HUES[i]); return (i, i + 1, f * f * (3.0 - 2.0 * f)); } } let d = if h >= HUES[7] { h - HUES[7] } else { h + 360.0 - HUES[7] }; let f = d / (360.0 - HUES[7] + HUES[0]); (7, 0, f * f * (3.0 - 2.0 * f)) }

/// Mean of a square around every point, quick for any size.
pub fn boxed(v: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let line = |s: &[f32], o: &mut [f32]| { let n = s.len(); let mut a = 0f64; for x in s.iter().take(r.min(n)) { a += *x as f64; } let mut c = r.min(n); for i in 0..n { if i + r < n { a += s[i + r] as f64; c += 1; } if i > r { a -= s[i - r - 1] as f64; c -= 1; } o[i] = (a / c as f64) as f32; } };
    let mut t = vec![0f32; w * h]; t.par_chunks_mut(w).zip(v.par_chunks(w)).for_each(|(o, s)| line(s, o));
    let mut q = flipped(&t, w, h); let mut o = vec![0f32; w * h]; o.par_chunks_mut(h).zip(q.par_chunks(h)).for_each(|(o, s)| line(s, o)); q = flipped(&o, h, w); q
}
fn flipped(v: &[f32], w: usize, h: usize) -> Vec<f32> { let mut o = vec![0f32; w * h]; o.par_chunks_mut(h * 16).enumerate().for_each(|(b, o)| for y in 0..h { for (i, r) in o.chunks_mut(h).enumerate() { r[y] = v[y * w + b * 16 + i]; } }); o }
/// Smooths `p` but keeps the edges of `g`.
pub fn guided(g: &[f32], p: &[f32], w: usize, h: usize, r: usize, eps: f32) -> Vec<f32> {
    let m = |a: &[f32], b: &[f32]| -> Vec<f32> { a.par_iter().zip(b).map(|(x, y)| x * y).collect() };
    let (mg, mp, gg, gp) = (boxed(g, w, h, r), boxed(p, w, h, r), boxed(&m(g, g), w, h, r), boxed(&m(g, p), w, h, r));
    let a: Vec<f32> = (0..w * h).into_par_iter().map(|i| (gp[i] - mg[i] * mp[i]) / (gg[i] - mg[i] * mg[i] + eps)).collect(); let b: Vec<f32> = (0..w * h).into_par_iter().map(|i| mp[i] - a[i] * mg[i]).collect();
    let (a, b) = (boxed(&a, w, h, r), boxed(&b, w, h, r)); (0..w * h).into_par_iter().map(|i| a[i] * g[i] + b[i]).collect()
}
#[inline(always)] pub fn sample(v: &[f32], w: usize, h: usize, x: f32, y: f32) -> f32 { let (x, y) = ((x * w as f32 - 0.5).clamp(0.0, w as f32 - 1.0), (y * h as f32 - 0.5).clamp(0.0, h as f32 - 1.0)); let (i, j) = ((x as usize).min(w - 2), (y as usize).min(h - 2)); let (f, g) = (x - i as f32, y - j as f32); let k = j * w + i; let a = v[k] + (v[k + 1] - v[k]) * f; let b = v[k + w] + (v[k + w + 1] - v[k + w]) * f; a + (b - a) * g }

pub const LOW: f32 = -14.0;
pub fn level_for_maps(l: &[Level]) -> usize { l.iter().position(|l| l.w.max(l.h) <= 2100).unwrap_or(l.len() - 1) }
impl Maps {
    /// `levels` may already contain repairs.
    pub fn new(p: &Photo, levels: &[Level]) -> Maps {
        let l = &levels[level_for_maps(levels)]; let (w, h) = (l.w, l.h);
        let px: Vec<[f32; 3]> = l.px.par_iter().map(|c| app(&p.matrix, mend(c.map(|x| x as f32 / ONE), p.shot_gain)).map(|x| x.max(0.0))).collect();
        let y: Vec<f32> = px.par_iter().map(|c| luma(*c).max(1e-6).log2().max(LOW)).collect(); let long = w.max(h);
        let base = guided(&y, &y, w, h, (long / 45).max(2), 0.25);
        // haze: in clear air every small area has something dark in one colour
        let mut lum: Vec<f32> = px.iter().step_by(7).map(|c| luma(*c)).collect(); lum.sort_by(f32::total_cmp); let top = lum[(lum.len() * 995 / 1000).min(lum.len() - 1)].max(1e-3);
        let r = (long / 130).max(1); let dark = low(&px.par_iter().map(|c| c[0].min(c[1]).min(c[2])).collect::<Vec<_>>(), w, h, r); let mut q: Vec<usize> = (0..w * h).step_by(5).collect(); q.sort_by(|a, b| dark[*b].total_cmp(&dark[*a])); q.truncate((q.len() / 500).max(8));
        let mut air = [0f32; 3]; for i in &q { for k in 0..3 { air[k] += px[*i][k] / q.len() as f32; } } let air = air.map(|x| x.clamp(top * 0.3, top * 1.5));
        let d: Vec<f32> = px.par_iter().map(|c| (c[0] / air[0]).min(c[1] / air[1]).min(c[2] / air[2])).collect(); let d = low(&d, w, h, r); let clear: Vec<f32> = guided(&y, &d, w, h, (long / 50).max(2), 0.02).into_par_iter().map(|d| 1.0 - 0.92 * d.clamp(0.0, 1.0)).collect();
        let noise = noise(&levels[0]); let look = p.look.as_ref().and_then(|k| learn(&px, w, h, k)).unwrap_or_else(|| if p.is_raw { natural() } else { straight() });
        Maps { w, h, px, base, clear, air, noise, fringe: if p.is_raw { super::sensor::fringes(&levels[0]) } else { [0.0; 2] }, look }
    }
}
/// The lowest value nearby.
fn low(v: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> { let line = |s: &[f32], o: &mut [f32]| { let mut q = std::collections::VecDeque::new(); let n = s.len(); for i in 0..n + r { if i < n { while q.back().is_some_and(|j: &usize| s[*j] >= s[i]) { q.pop_back(); } q.push_back(i); } if i >= r { let c = i - r; while q.front().is_some_and(|j| *j + r < c) { q.pop_front(); } o[c] = s[*q.front().unwrap()]; } } }; let mut t = vec![0f32; w * h]; t.par_chunks_mut(w).zip(v.par_chunks(w)).for_each(|(o, s)| line(s, o)); let q = flipped(&t, w, h); t.par_chunks_mut(h).zip(q.par_chunks(h)).for_each(|(o, s)| line(s, o)); flipped(&t, h, w) }
/// Noise from the middle size of the finest differences.
pub fn noise(l: &Level) -> f32 { let mut v = vec![]; let st = (l.w * l.h / 60000).max(1); let mut i = l.w + 1; while i + l.w + 1 < l.px.len() { let g = |j: usize| (l.px[j][1] as f32 / ONE).sqrt(); if l.px[i][1] as f32 > ONE * 0.002 && (l.px[i][1] as f32) < ONE * 0.8 { v.push((g(i) - (g(i - 1) + g(i + 1) + g(i - l.w) + g(i + l.w)) * 0.25).abs()); } i += st; } if v.len() < 100 { return 0.002; } let n = v.len() / 3; v.select_nth_unstable_by(n, f32::total_cmp); (v[n] / 0.43 / 1.118).clamp(0.0002, 0.08) }

/// A gentle film-like curve: grey stays grey, bright light fades softly to white.
pub fn natural() -> Look { let f = |x: f32| { let y = x.powf(1.28); let k = 0.18f32.powf(1.28) * (1.0 / 0.205 - 1.0); y / (y + k) * 1.045 }; Look { curve: (0..=60).map(|i| { let e = LOW + (4.0 - LOW) * i as f32 / 60.0; [e, f(2f32.powf(e)).min(1.0)] }).collect(), hue: [0.0; 8], sat: [1.12; 8], learned: false } }
fn straight() -> Look { Look { curve: (0..=60).map(|i| { let e = LOW + (2.0 - LOW) * i as f32 / 60.0; [e, 2f32.powf(e).min(1.0)] }).collect(), hue: [0.0; 8], sat: [1.0; 8], learned: false } }
impl Look {
    pub fn table(&self) -> Table { let p: Vec<[f32; 2]> = self.curve.iter().map(|c| [c[0], colour::oetf(c[1])]).collect(); let f = colour::spline(&p); let first = self.curve[0]; Table::new(16.0, move |x| if x <= 2f32.powf(first[0]) { first[1] * x / 2f32.powf(first[0]) } else { colour::eotf(f(x.log2()).clamp(0.0, 1.0)) }) }
    /// The brightness that becomes middle grey, in log2.
    pub fn middle(&self) -> f32 { self.curve.windows(2).find(|w| w[1][1] >= 0.18).map(|w| w[0][0] + (w[1][0] - w[0][0]) * ((0.18 - w[0][1]) / (w[1][1] - w[0][1]).max(1e-6)).clamp(0.0, 1.0)).unwrap_or(-2.5) }
}
/// Puts the tone curve on a colour: partly on each channel (as film does), partly on the brightness only (keeps the hue).
#[inline(always)] pub fn toned(t: &Table, c: [f32; 3]) -> [f32; 3] { let y = luma(c).max(1e-7); let k = t.at(y) / y; let mut o = [0.0; 3]; for i in 0..3 { let c = c[i].max(0.0); o[i] = 0.55 * t.at(c) + 0.45 * c * k; } o }

/// Compares the RAW picture with the camera's own picture and learns its curve and colours.
fn learn(px: &[[f32; 3]], w: usize, h: usize, k: &crate::decode::Pic) -> Option<Look> {
    if ((k.w as f32 / k.h as f32) / (w as f32 / h as f32) - 1.0).abs() > 0.03 { return None; }
    let (n, m) = if w > h { (192usize, (192 * h / w).max(8)) } else { ((192 * w / h).max(8), 192usize) }; let small = k.resized_with(n, m, fast_image_resize::FilterType::Box); let to = colour::mul(&colour::inv(&colour::R2020_XYZ), &colour::SRGB_XYZ);
    let mut l = vec![]; for y in 1..m - 1 { for x in 1..n - 1 { let (x0, x1, y0, y1) = (x * w / n, (x + 1) * w / n, y * h / m, (y + 1) * h / m); let mut s = [0f32; 3]; let mut c = 0.0; for j in y0..y1 { for i in x0..x1 { let p = px[j * w + i]; for q in 0..3 { s[q] += p[q]; } c += 1.0; } } let p = small.at(x, y); l.push((s.map(|v| v / c), app(&to, [p[0], p[1], p[2]].map(|v| colour::eotf(v as f32 / 255.0))))); } }
    // median output for every step of input brightness
    let mut bin: Vec<Vec<f32>> = vec![vec![]; 72]; for (a, b) in &l { let e = luma(*a).max(1e-6).log2(); let i = ((e - LOW) * 4.0) as isize; if (0..72).contains(&i) { bin[i as usize].push(luma(*b)); } }
    let mut p: Vec<[f32; 3]> = bin.iter_mut().enumerate().filter(|(_, v)| v.len() >= 12).map(|(i, v)| { v.sort_by(f32::total_cmp); [LOW + (i as f32 + 0.5) / 4.0, v[v.len() / 2], v.len() as f32] }).collect(); if p.len() < 5 { return None; }
    // the curve must rise: neighbours that do not are joined
    let mut i = 0; while i + 1 < p.len() { if p[i + 1][1] <= p[i][1] { let (a, b) = (p[i], p[i + 1]); let n = a[2] + b[2]; p[i] = [(a[0] * a[2] + b[0] * b[2]) / n, (a[1] * a[2] + b[1] * b[2]) / n, n]; p.remove(i + 1); i = i.saturating_sub(1); } else { i += 1; } } if p.len() < 3 { return None; }
    // outside of what the photo shows, the usual shape of a camera curve goes on
    let nat = natural(); let f = colour::spline(&nat.curve); let (a, z) = (p[0], p[p.len() - 1]);
    let fit = |q: [f32; 3]| { let mut e = LOW; while f(e) < q[1] && e < 4.0 { e += 0.02; } e - q[0] }; let (sa, sz) = (fit(a), fit(z)); if sa.abs() > 5.0 || sz.abs() > 5.0 { return None; }
    let mut c: Vec<[f32; 2]> = vec![]; let mut e = LOW; while e < a[0] - 0.4 { c.push([e, f(e + sa).min(a[1])]); e += 0.5; } for q in &p { c.push([q[0], q[1]]); } e = z[0] + 0.4; while e <= 4.0 { c.push([e, f(e + sz).max(z[1]).min(1.0)]); e += 0.4; }
    // a little smoothing
    for _ in 0..2 { let v = c.clone(); for i in 1..c.len() - 1 { let o = |j: usize| colour::oetf(v[j][1]); c[i][1] = colour::eotf(o(i) * 0.5 + (o(i - 1) + (o(i + 1) - o(i - 1)) * (v[i][0] - v[i - 1][0]) / (v[i + 1][0] - v[i - 1][0])) * 0.5); } }
    let mut k = Look { curve: c, hue: [0.0; 8], sat: [1.0; 8], learned: true };
    let (t, lab) = (k.table(), Lab::new()); let mut hs: [Vec<(f32, f32)>; 8] = Default::default(); let mut all = vec![];
    for (a, b) in &l { let (x, y) = (lab.from(toned(&t, *a)), lab.from(*b)); let (cx, cy) = (x[1].hypot(x[2]), y[1].hypot(y[2])); if cx < 0.02 || y[0] < 0.15 || y[0] > 0.97 { continue; } let (hx, hy) = (x[2].atan2(x[1]).to_degrees(), y[2].atan2(y[1]).to_degrees()); let d = (hy - hx + 540.0).rem_euclid(360.0) - 180.0; if d.abs() > 40.0 { continue; } let (i, j, f) = hue_place(hx); hs[if f < 0.5 { i } else { j }].push((cy / cx, d)); all.push(cy / cx); }
    let med = |v: &mut Vec<f32>| { v.sort_by(f32::total_cmp); v[v.len() / 2] }; let whole = if all.len() > 40 { med(&mut all).clamp(0.7, 1.8) } else { 1.15 };
    for i in 0..8 { let n = hs[i].len() as f32; let t = (n / (n + 60.0)) * (n > 15.0) as u8 as f32; let (mut a, mut b): (Vec<f32>, Vec<f32>) = hs[i].iter().copied().unzip(); let (s, h) = if a.is_empty() { (whole, 0.0) } else { (med(&mut a), med(&mut b)) }; k.sat[i] = (whole + (s - whole) * t).clamp(0.6, 2.0); k.hue[i] = (h * t).clamp(-20.0, 20.0); }
    Some(k)
}
/// (contrast, saturation, shadows) that a profile adds to the look
pub fn profile(p: Profile) -> (f32, f32, f32) { match p { Profile::Camera | Profile::Natural => (0.0, 0.0, 0.0), Profile::Vivid => (14.0, 22.0, 0.0), Profile::Portrait => (-8.0, -6.0, 12.0), Profile::Landscape => (8.0, 16.0, 8.0), Profile::Flat => (-35.0, -12.0, 25.0), Profile::Mono => (10.0, 0.0, 0.0) } }
pub fn weights(x: f32) -> [f32; 4] { [step(-0.7, 3.0, x), 1.0 - step(-4.5, 0.4, x), step(0.8, 3.6, x), 1.0 - step(-6.5, -1.6, x)] }

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn mean_of_a_square() { let v: Vec<f32> = (0..20 * 10).map(|i| (i % 7) as f32).collect(); let o = boxed(&v, 20, 10, 2); let mut s = 0.0; for y in 3..8 { for x in 8..13 { s += v[y * 20 + x]; } } assert!((o[5 * 20 + 10] - s / 25.0).abs() < 1e-4); assert!((boxed(&vec![3.0; 200], 20, 10, 6)[0] - 3.0).abs() < 1e-5); }
    #[test] fn edges_stay() { let (w, h) = (60, 40); let v: Vec<f32> = (0..w * h).map(|i| if i % w < 30 { 0.0 } else { 4.0 }).collect(); let o = guided(&v, &v, w, h, 6, 0.1); assert!(o[20 * w + 27] < 0.3 && o[20 * w + 33] > 3.7); }
    #[test] fn natural_curve() { let l = natural(); let t = l.table(); assert!((t.at(0.18) - 0.2).abs() < 0.03, "{}", t.at(0.18)); assert!(t.at(8.0) > 0.98 && t.at(0.0) == 0.0); let mut b = 0.0; for i in 0..400 { let v = t.at(i as f32 / 40.0); assert!(v >= b - 1e-4); b = v; } }
    #[test] fn hues_are_complete() { for h in 0..360 { let (a, b, f) = hue_place(h as f32); assert!(a < 8 && b < 8 && (0.0..=1.0).contains(&f)); } let (a, _, f) = hue_place(142.0); assert_eq!((a, f), (3, 0.0)); }
}

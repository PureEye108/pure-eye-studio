//! From the numbers of the sensor to the finished picture, for any part of the photo at any size.
use super::{colour::{app, luma, mul, oetf, step, Lab, Space, Table, M3}, geo::Geo, maps::{self, hue_place, sample, toned, Maps}, sensor::{mend, Level, Photo, ONE}, settings::*};
use rayon::prelude::*;

/// Finished pixels, 0 to 1, already with the curve of the colour space.
pub struct Out { pub w: usize, pub h: usize, pub px: Vec<[f32; 3]> }
impl Out { pub fn pic(&self) -> crate::decode::Pic { let mut px = vec![255u8; self.w * self.h * 4]; px.par_chunks_exact_mut(4).zip(&self.px).for_each(|(o, c)| for i in 0..3 { o[i] = (c[i] * 255.0 + 0.5) as u8; }); crate::decode::Pic { w: self.w, h: self.h, px } } }
/// Which part of the finished picture (0 to 1), and how many pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View { pub at: [f32; 4], pub w: usize, pub h: usize, /// show the whole straightened frame, for the crop tool
    pub whole: bool }
impl View { pub fn all(w: usize, h: usize) -> View { View { at: [0.0, 0.0, 1.0, 1.0], w, h, whole: false } } }
pub struct Job<'a> { pub photo: &'a Photo, pub levels: &'a [Level], pub maps: &'a Maps, pub set: &'a Settings, pub masks: &'a [Vec<f32>], /// the photo without noise, and where the subject is
    pub clean: Option<(&'a [Level], Option<&'a [f32]>)>, pub lut: Option<&'a super::lut::Lut>, pub space: Space, /// how much lighter spots of the skin must become (log2, as large as the maps); the blurred background
    pub even: Option<&'a [[f32; 3]]>, pub soft: Option<&'a super::skin::Soft>, pub more: More<'a> }
/// People and light: what was worked out for them. `touch`: light to add on skin and clothes (log2); `smooth`: how much the skin is smoothed; `front`: where the subject is.
#[derive(Clone, Copy, Default)] pub struct More<'a> { pub touch: Option<(&'a [[f32; 3]], &'a [f32])>, pub paint: &'a [super::portrait::Paint], pub warp: Option<&'a super::portrait::Warp>, pub air: Option<&'a super::light::Air>, pub front: Option<&'a [f32]>, /// colours for a black and white photo; another background and things
    pub tint: Option<&'a [[f32; 3]]>, pub scene: Option<&'a super::scene::Scene> }

/// Everything that is the same for all pixels.
pub struct Look<'a> { j: &'a Job<'a>, gain: [f32; 3], m: M3, look: Table, mid: f32, tone: [Table; 3], has_tone: bool, lab: Lab, extra: (f32, f32, f32), out: M3, base: [f32; ADJ], parts: Vec<(usize, [f32; ADJ])>, learned: maps::Look, calib: Option<M3>, has_hsl: bool, has_grade: bool, mono: bool, vig: (f32, f32), pamount: f32 }
impl<'a> Look<'a> {
    pub fn new(j: &'a Job<'a>) -> Look<'a> {
        let s = j.set; let p = j.photo; let k = s.profile_amount / 100.0;
        let gain = match s.wb { Some([k, t]) => { let g = super::colour::gains(&p.cam, k, t); let r = [0, 1, 2].map(|i| g[i] / p.shot_gain[i]); let y = luma(app(&p.matrix, r)).max(0.05); r.map(|x| x / y) } None => [1.0; 3] };
        // the camera's curve, or the plain one; "amount" goes between a flat picture and the full look
        let mut look = if s.profile == Profile::Camera || !p.is_raw || !j.maps.look.learned { j.maps.look.clone() } else { let mut n = maps::natural(); let d = n.middle() - j.maps.look.middle(); for c in &mut n.curve { c[0] -= d; } n };
        for i in 0..8 { look.sat[i] = 1.0 + (look.sat[i] - 1.0) * k; look.hue[i] *= k; }
        let zones = s.zones; let cut = [0.0, s.splits[0], s.splits[1], s.splits[2], 1.0]; let master = super::colour::spline(&s.curve[0]); let ch = [super::colour::spline(&s.curve[1]), super::colour::spline(&s.curve[2]), super::colour::spline(&s.curve[3])];
        let has_tone = zones.iter().any(|z| *z != 0.0) || s.curve.iter().any(|c| !c.is_empty());
        let f = |x: f32| { let b = |c: f32, w: f32| (-((x - c) / w).powi(2)).exp(); let y = x + 0.0012 * (0..4).map(|i| { let w = (cut[i + 1] - cut[i]) / 0.25; zones[i] * b(cut[i] + (cut[i + 1] - cut[i]) * [0.48, 0.44, 0.56, 0.52][i], [0.13, 0.17, 0.17, 0.13][i] * w) }).sum::<f32>() * (x * (1.0 - x) * 8.0).min(1.0); master(y.clamp(0.0, 1.0)).clamp(0.0, 1.0) };
        let tone = [0, 1, 2].map(|i| Table::new(1.0, |x| ch[i](f(x)).clamp(0.0, 1.0)));
        let e = maps::profile(s.profile); let extra = (e.0 * k, e.1 * k, e.2 * k);
        let parts = s.masks.iter().enumerate().filter(|(i, m)| m.on && !m.adj.is_zero() && *i < j.masks.len()).map(|(i, m)| (i, m.adj.list())).collect();
        Look { gain, m: p.matrix, mid: look.middle(), look: look.table(), tone, has_tone, lab: Lab::new(), extra, out: j.space.from_work(), base: s.adj.list(), parts, has_hsl: s.hsl.iter().flatten().any(|x| *x != 0.0), has_grade: s.grade.iter().any(|g| g[1] != 0.0 || g[2] != 0.0), mono: s.mono || s.profile == Profile::Mono, learned: look, calib: calibration(&s.calib), vig: (s.vignette / 100.0, s.vignette_mid / 100.0), pamount: k, j }
    }
    /// The adjustments at one place: those for everything plus those of the masks.
    #[inline(always)] fn here(&self, u: f32, v: f32) -> [f32; ADJ] { let mut p = self.base; if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) { for (i, a) in &self.parts { let m = sample(&self.j.masks[*i], self.j.maps.w, self.j.maps.h, u, v); if m > 0.001 { for k in 0..ADJ { p[k] += a[k] * m; } } } } p }
    /// Camera colours to linear Rec. 2020.
    #[inline(always)] fn work(&self, c: [f32; 3]) -> [f32; 3] { let c = if self.j.photo.is_raw { mend(c, self.j.photo.shot_gain) } else { c }; app(&self.m, [c[0] * self.gain[0], c[1] * self.gain[1], c[2] * self.gain[2]]).map(|x| x.max(0.0)) }
    #[inline(always)] fn calibrated(&self, c: [f32; 3]) -> [f32; 3] { match &self.calib { Some(m) => { let y = luma(c); let o = app(m, c); let k = 1.0 - step(4.0, 14.0, y); [0, 1, 2].map(|i| (c[i] + (o[i] - c[i]) * k).max(0.0)) } None => c } }
    /// One pixel. c: linear Rec. 2020; (u, v) in the photo; (x, y) in the finished picture; fine: change of the square root of the light by sharpening; rough: brightness without fine detail (log2), for clarity.
    #[inline(always)] fn pixel(&self, c: [f32; 3], p: &[f32; ADJ], u: f32, v: f32, x: f32, y: f32, rough: f32, shape: f32) -> [f32; 3] {
        let s = self.j.set; let m = self.j.maps; let mut c = self.calibrated(c);
        if p[13] != 0.0 { let k = p[13] / 100.0; let t = sample(&m.clear, m.w, m.h, u, v).clamp(0.05, 1.0); if k > 0.0 { let t = (1.0 - k * (1.0 - t)).max(0.12); for i in 0..3 { let a = m.air[i] * self.gain[i].clamp(0.5, 2.0) * 0.98; c[i] = ((c[i] - a) / t + a).max(c[i] * 0.02); } } else { let q = -k * 0.55 * (1.0 - 0.6 * t); for i in 0..3 { c[i] += (m.air[i] * 0.85 - c[i]) * q; } } }
        if p[6] != 0.0 || p[7] != 0.0 { let (t, g) = (p[6] / 100.0, p[7] / 100.0); c = [c[0] * 2f32.powf(t * 0.45 + g * 0.12), c[1] * 2f32.powf(-g * 0.3), c[2] * 2f32.powf(-t * 0.6 + g * 0.12)]; }
        // light and dark areas, seen without their fine detail
        let base = sample(&m.base, m.w, m.h, u, v); let l = base + p[0] - self.mid; let w = maps::weights(l); let mut ev = p[0] + p[2] / 100.0 * 1.7 * w[0] + (p[3] + self.extra.2) / 100.0 * 2.0 * w[1] + p[4] / 100.0 * 1.0 * w[2] + p[5] / 100.0 * 1.4 * w[3];
        if p[12] != 0.0 { let d = (rough - base).clamp(-1.5, 1.5); ev += p[12] / 100.0 * 0.85 * d * step(-7.0, -2.0, l) * (1.0 - 0.6 * step(1.5, 3.5, l)); }
        let mut shade = None; if self.vig.0 != 0.0 { let (fx, fy) = ((x - 0.5) * 2.0, (y - 0.5) * 2.0); let r = s.vignette_round / 100.0; let e = 2.0 + if r < 0.0 { -r * 6.0 } else { 0.0 }; let d = (fx.abs().powf(e) + fy.abs().powf(e)).powf(1.0 / e) / if r < 0.0 { 1.0 + 0.0 * shape } else { 1.18 }; let a = 0.15 + self.vig.1 * 0.8; let soft = 0.1 + s.vignette_soft / 100.0 * 0.9; let q = step(a - soft * 0.5, a + soft, d); let q = if s.vignette_high > 0.0 && self.vig.0 < 0.0 { q * (1.0 - s.vignette_high / 100.0 * step(0.3, 2.6, l + p[0])) } else { q }; if s.vignette_style == 0 { ev += self.vig.0 * 2.4 * q; } else { shade = Some(self.vig.0 * 2.4 * q); } }
        if s.lens_corner != 0.0 { let r = ((u - 0.5) * 2.0).powi(2) * 0.69 + ((v - 0.5) * 2.0).powi(2) * 0.31; ev += s.lens_corner / 100.0 * 1.6 * r; }
        if ev != 0.0 { let g = 2f32.powf(ev); c = [c[0] * g, c[1] * g, c[2] * g]; }
        let mut c = toned(&self.look, c);
        let con = (p[1] + self.extra.0) / 100.0; if con != 0.0 || self.has_tone || self.pamount != 1.0 {
            for i in 0..3 { let mut x = oetf(c[i].min(1.0)); if con > 0.0 { let q = x * x * (3.0 - 2.0 * x); let q = q * q * (3.0 - 2.0 * q) * 0.35 + q * 0.65; x += (q - x) * con * 0.75; } else if con < 0.0 { x += (0.46 - x) * -con * 0.5 * (1.0 - (2.0 * x - 0.92).abs() * 0.15); } if self.pamount != 1.0 { let q = x + (x - 0.46) * (self.pamount - 1.0) * 0.35; x = q.clamp(0.0, 1.0); } if self.has_tone { x = self.tone[i].at(x); } c[i] = super::colour::eotf(x.clamp(0.0, 1.0)); } }
        if s.calib[0] != 0.0 { let g = 1.0 - s.calib[0] / 100.0 * 0.22 * (1.0 - step(0.0, 0.16, luma(c))); c[1] *= g; }
        if let Some(d) = shade { let k = 2f32.powf(d); if s.vignette_style == 1 { let y = luma(c); let c2 = c.map(|x| x * k); let y2 = luma(c2); c = c2.map(|x| (y2 + (x - y2) * (1.0 + (1.0 - k).clamp(-0.5, 0.5) * 0.15)).max(0.0)); let _ = y; } else { let to = if d > 0.0 { 1.0 } else { 0.0 }; let q = 1.0 - 2f32.powf(-d.abs()); c = c.map(|x| super::colour::eotf((oetf(x.clamp(0.0, 1.0)) + (to - oetf(x.clamp(0.0, 1.0))) * q).clamp(0.0, 1.0))); } }
        // colours
        let mut q = self.lab.from(c); let mut ch = q[1].hypot(q[2]); let mut hue = q[2].atan2(q[1]).to_degrees(); let (a, b, f) = hue_place(hue); let mix = |v: [f32; 2]| v[0] + (v[1] - v[0]) * f;
        if self.mono { let k = mix([s.mix[a], s.mix[b]]) / 100.0; q[0] = (q[0] * (1.0 + k * 0.45 * (ch * 9.0).min(1.0))).clamp(0.0, 1.0); ch = 0.0; }
        else {
            ch *= mix([self.learned.sat[a], self.learned.sat[b]]); hue += mix([self.learned.hue[a], self.learned.hue[b]]);
            let sat = p[8] + self.extra.1; if sat != 0.0 { ch *= 1.0 + if sat > 0.0 { sat / 100.0 * 1.1 } else { sat.max(-100.0) / 100.0 }; }
            if p[9] != 0.0 { let d = (hue - 52.0 + 540.0).rem_euclid(360.0) - 180.0; let skin = 1.0 - 0.6 * (1.0 - step(12.0, 34.0, d.abs())); ch *= 1.0 + p[9] / 100.0 * 1.1 * (1.0 - step(0.02, 0.26, ch)) * skin; }
            if self.has_hsl { let v = |i: usize| mix([s.hsl[a][i], s.hsl[b][i]]) / 100.0; let on = (ch * 25.0).min(1.0); let (dh, ds, dl) = (v(0), v(1), v(2)); hue += dh * 32.0 * on; ch *= (1.0 + ds * if ds > 0.0 { 1.0 } else { 1.0 }).max(0.0); q[0] = (q[0] + dl * 0.22 * on * (ch * 8.0).min(1.0) * (1.0 - (2.0 * q[0] - 1.0).powi(4))).clamp(0.0, 1.0); }
            if p[10] != 0.0 { hue += p[10] * 1.8; }
            // colour fringes at hard edges
            if s.defringe > 0.0 { let e = (rough.exp2().sqrt() - luma(c).max(0.0).sqrt()).abs(); let far = |h: f32| ((hue - h + 540.0).rem_euclid(360.0) - 180.0).abs(); if far(315.0) < 45.0 || far(150.0) < 30.0 { ch *= 1.0 - (s.defringe / 100.0) * step(0.02, 0.12, e); } }
        }
        let (sn, cs) = hue.to_radians().sin_cos(); q[1] = ch * cs; q[2] = ch * sn;
        if self.has_grade { let bal = s.grade_balance / 100.0 * 0.25; let wd = 0.12 + s.grade_blend / 100.0 * 0.45; let l = q[0] + bal; let hi = step(0.62 - wd * 0.5, 0.62 + wd, l); let lo = 1.0 - step(0.42 - wd, 0.42 + wd * 0.5, l); let md = (1.0 - hi) * (1.0 - lo); for (g, k) in s.grade.iter().zip([lo, md, hi, 1.0]) { if k > 0.0 && (g[1] != 0.0 || g[2] != 0.0) { let (sn, cs) = g[0].to_radians().sin_cos(); let a = g[1] / 100.0 * 0.11 * k * (q[0] * 4.0).min(1.0) * ((1.02 - q[0]) * 5.0).clamp(0.0, 1.0); q[1] += a * cs; q[2] += a * sn; q[0] = (q[0] + g[2] / 100.0 * 0.18 * k * (1.0 - (2.0 * q[0] - 1.0).powi(2) * 0.6)).clamp(0.0, 1.0); } } }
        self.lab.back(q)
    }
    /// Colours that the screen cannot show lose a little colour instead of being cut off.
    #[inline(always)] fn fit(&self, c: [f32; 3]) -> [f32; 3] { let mut o = app(&self.out, c); let y = (o[0] * 0.2126 + o[1] * 0.7152 + o[2] * 0.0722).clamp(0.0, 1.0); let lo = o[0].min(o[1]).min(o[2]); if lo < 0.0 { let k = y / (y - lo).max(1e-6); o = o.map(|x| y + (x - y) * k); } let hi = o[0].max(o[1]).max(o[2]); if hi > 1.0 { let k = (1.0 - y) / (hi - y).max(1e-6); let k = k + (1.0 - k) * 0.35; o = o.map(|x| y + (x - y) * k); } o.map(|x| x.clamp(0.0, 1.0)) }
}

/// The three basic colours turned and strengthened; white and greys stay as they are.
fn calibration(v: &[f32; 7]) -> Option<M3> {
    if v[1..].iter().all(|x| *x == 0.0) { return None; } let mut c = [[0f32; 3]; 3];
    for i in 0..3 { let (h, s) = (v[1 + i * 2] / 100.0, v[2 + i * 2] / 100.0); c[i][i] = 1.0; let to = if h > 0.0 { (i + 1) % 3 } else { (i + 2) % 3 }; c[i][to] += h.abs() * 0.28; let y = luma(c[i]); for x in &mut c[i] { *x = y + (*x - y) * (1.0 + s * 0.45); } }
    // rows of the matrix are normalised, so that neutral stays neutral
    let mut m = [[0f32; 3]; 3]; for r in 0..3 { let n = c[0][r] + c[1][r] + c[2][r]; for k in 0..3 { m[r][k] = c[k][r] / n; } } Some(m)
}
/// Bell-shaped blur; small sizes exact, large ones by three quick means.
fn blur(v: &[f32], w: usize, h: usize, s: f32) -> Vec<f32> {
    if s < 0.25 { return v.to_vec(); } if s > 5.0 { let r = ((s * s * 4.0 + 1.0).sqrt() * 0.5) as usize; let mut a = maps::boxed(v, w, h, r); for _ in 0..2 { a = maps::boxed(&a, w, h, r); } return a; }
    let r = (s * 3.0).ceil() as usize; let mut k: Vec<f32> = (0..=r).map(|i| (-((i * i) as f32) / (2.0 * s * s)).exp()).collect(); let n = k[0] + 2.0 * k[1..].iter().sum::<f32>(); for x in &mut k { *x /= n; }
    let mut t = vec![0f32; w * h]; t.par_chunks_mut(w).zip(v.par_chunks(w)).for_each(|(o, i)| for x in 0..w { let mut a = i[x] * k[0]; for (d, k) in k.iter().enumerate().skip(1) { a += k * (i[x.saturating_sub(d)] + i[(x + d).min(w - 1)]); } o[x] = a; });
    let mut o = vec![0f32; w * h]; o.par_chunks_mut(w).enumerate().for_each(|(y, o)| { for (d, k) in k.iter().enumerate() { let (a, b) = (&t[y.saturating_sub(d) * w..][..w], &t[(y + d).min(h - 1) * w..][..w]); if d == 0 { for x in 0..w { o[x] = a[x] * k; } } else { for x in 0..w { o[x] += k * (a[x] + b[x]); } } } }); o
}
/// Takes noise away: brightness and colour apart, in several sizes; what stands out clearly is kept.
fn quiet(b: &mut [[f32; 3]], w: usize, h: usize, sigma: f32, scale: f32, detail: f32, light: f32, col: f32, more: [f32; 3]) {
    let r: Vec<[f32; 3]> = b.par_iter().map(|c| c.map(|x| x.max(0.0).sqrt())).collect(); let y: Vec<f32> = r.par_iter().map(|c| (c[0] + 2.0 * c[1] + c[2]) * 0.25).collect(); let u: Vec<f32> = r.par_iter().zip(&y).map(|(c, y)| c[0] - y).collect(); let v: Vec<f32> = r.par_iter().zip(&y).map(|(c, y)| c[2] - y).collect();
    let run = |p: &[f32], n: usize, th: &dyn Fn(usize) -> f32| -> Vec<f32> { let mut a = p.to_vec(); let mut o = vec![0f32; w * h]; for i in 0..n { let st = 1usize << i; let mut t = vec![0f32; w * h]; let k = [0.375f32, 0.25, 0.0625]; t.par_chunks_mut(w).zip(a.par_chunks(w)).for_each(|(o, s)| for x in 0..w { o[x] = s[x] * k[0] + (s[x.saturating_sub(st)] + s[(x + st).min(w - 1)]) * k[1] + (s[x.saturating_sub(2 * st)] + s[(x + 2 * st).min(w - 1)]) * k[2]; }); let mut l = vec![0f32; w * h]; l.par_chunks_mut(w).enumerate().for_each(|(y, o)| { let g = |j: usize| &t[j.min(h - 1) * w..][..w]; let (a, b, c, d, e) = (g(y), g(y.saturating_sub(st)), g(y + st), g(y.saturating_sub(2 * st)), g(y + 2 * st)); for x in 0..w { o[x] = a[x] * k[0] + (b[x] + c[x]) * k[1] + (d[x] + e[x]) * k[2]; } });
        let t = th(i); o.par_iter_mut().zip(&a).zip(&l).for_each(|((o, a), l)| { let d = a - l; let m = d.abs(); *o += if m <= t { d * (m / t.max(1e-9)).powi(2) * 0.35 } else { d - d.signum() * t * 0.65 * (t / m) }; }); a = l; } o.par_iter_mut().zip(&a).for_each(|(o, a)| *o += a); o };
    let s = sigma * scale; let f = [0.89f32, 0.2, 0.086, 0.041, 0.02]; let k = 3.6 - detail * 0.024;
    let ny = if light > 0.0 { run(&y, 4, &|i| s * f[i] * k * if i > 1 { 1.0 - more[0] / 100.0 * 0.8 } else { 1.0 }) } else { y.clone() }; let (nu, nv) = if col > 0.0 { { let a = |i: usize| s * 1.6 * f[i] * 7.0 * (1.5 - more[1] / 100.0) * if i > 2 { 0.5 + more[2] / 100.0 } else { 1.0 }; (run(&u, 5, &a), run(&v, 5, &a)) } } else { (u.clone(), v.clone()) };
    b.par_iter_mut().enumerate().for_each(|(i, o)| { let yy = y[i] + (ny[i] - y[i]) * light; let uu = u[i] + (nu[i] - u[i]) * col; let vv = v[i] + (nv[i] - v[i]) * col; let r = yy + uu; let bl = yy + vv; let g = yy - (uu + vv) * 0.5; *o = [r, g, bl].map(|x| x.max(0.0).powi(2)); });
}
/// Takes the softness of lens and sensor back: Richardson-Lucy deconvolution of the brightness in linear light. Calm places stay as they are, so noise does not grow, and no edge gets a bright line.
fn unblur(b: &mut [[f32; 3]], w: usize, h: usize, s: f32, k: f32, noise: f32) {
    let y: Vec<f32> = b.par_iter().map(|c| luma(*c).max(1e-5)).collect(); let mut e = y.clone(); for _ in 0..12 { let a = blur(&e, w, h, s); let r: Vec<f32> = y.par_iter().zip(&a).map(|(y, a)| y / a.max(1e-6)).collect(); let r = blur(&r, w, h, s); e.par_iter_mut().zip(&r).for_each(|(e, r)| { let r = r.clamp(0.5, 2.0); *e *= r * r.sqrt() }); }
    let root: Vec<f32> = y.par_iter().map(|x| x.sqrt()).collect(); let soft = blur(&root, w, h, (s * 1.8).max(1.0)); let d: Vec<f32> = root.par_iter().zip(&soft).map(|(a, b)| (a - b).abs()).collect(); let d = blur(&d, w, h, (s * 1.2).max(0.8)); let (lo, hi) = (noise * 0.75 + 0.0015, noise * 1.6 + 0.006);
    // the brightest and darkest neighbour are the limit
    let near = |i: usize| { let (x, r) = (i % w, i / w); let (mut a, mut b) = (f32::MAX, 0f32); for v in r.saturating_sub(2)..(r + 3).min(h) { for u in x.saturating_sub(2)..(x + 3).min(w) { let q = y[v * w + u]; a = a.min(q); b = b.max(q); } } (a, b) };
    b.par_iter_mut().enumerate().for_each(|(i, c)| { let m = step(lo, hi, d[i]) * k; if m > 0.0 { let (a, z) = near(i); let t = e[i].clamp(a * 0.7, z * 1.22); let f = 1.0 + (t / y[i] - 1.0) * m; *c = c.map(|x| x * f.clamp(0.4, 2.2)); } });
}
#[inline(always)] pub(super) fn sample3(v: &[[f32; 3]], w: usize, h: usize, x: f32, y: f32) -> [f32; 3] { let (x, y) = ((x * w as f32 - 0.5).clamp(0.0, w as f32 - 1.0), (y * h as f32 - 0.5).clamp(0.0, h as f32 - 1.0)); let (i, j) = ((x as usize).min(w - 2), (y as usize).min(h - 2)); let (f, g) = (x - i as f32, y - j as f32); let k = j * w + i; [0, 1, 2].map(|c| { let a = v[k][c] + (v[k + 1][c] - v[k][c]) * f; let b = v[k + w][c] + (v[k + w + 1][c] - v[k + w][c]) * f; a + (b - a) * g }) }
#[inline(always)] fn cubic(t: f32) -> [f32; 4] { let t2 = t * t; let t3 = t2 * t; [-0.5 * t3 + t2 - 0.5 * t, 1.5 * t3 - 2.5 * t2 + 1.0, -1.5 * t3 + 2.0 * t2 + 0.5 * t, 0.5 * t3 - 0.5 * t2] }
/// Colour of the photo at a place between the pixels.
#[inline(always)] fn take(l: &Level, u: f32, v: f32, fine: bool) -> [f32; 3] {
    let (x, y) = (u * l.w as f32 - 0.5, v * l.h as f32 - 0.5); let (i, j) = (x.floor(), y.floor()); let (f, g) = (x - i, y - j); let (i, j) = (i as isize, j as isize); let at = |i: isize, j: isize| l.px[j.clamp(0, l.h as isize - 1) as usize * l.w + i.clamp(0, l.w as isize - 1) as usize];
    if fine { if (f < 0.002 || f > 0.998) && (g < 0.002 || g > 0.998) { return at(i + (f > 0.5) as isize, j + (g > 0.5) as isize).map(|x| x as f32 / ONE); } let (a, b) = (cubic(f), cubic(g)); let mut o = [0f32; 3]; for (n, b) in b.iter().enumerate() { for (m, a) in a.iter().enumerate() { let p = at(i + m as isize - 1, j + n as isize - 1); for k in 0..3 { o[k] += p[k] as f32 * a * b; } } } return o.map(|x| x.max(0.0) / ONE); }
    let (p, q, r, s) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1)); let mut o = [0f32; 3]; for k in 0..3 { let a = p[k] as f32 + (q[k] as f32 - p[k] as f32) * f; let b = r[k] as f32 + (s[k] as f32 - r[k] as f32) * f; o[k] = (a + (b - a) * g) / ONE; } o
}
#[inline(always)] fn grain(x: i32, y: i32) -> f32 { let mut h = (x as u32).wrapping_mul(0x9E3779B1) ^ (y as u32).wrapping_mul(0x85EBCA77); h ^= h >> 15; h = h.wrapping_mul(0x2C1B3C6D); h ^= h >> 12; h = h.wrapping_mul(0x297A2D39); h ^= h >> 15; (h & 0xffff) as f32 / 65535.0 + (h >> 16) as f32 / 65535.0 - 1.0 }

pub fn render(j: &Job, v: View) -> Out { let k = Look::new(j); let (glow, un) = (shine(j), under(j)); part(j, &k, v, glow.as_ref(), un.as_ref()) }
/// The picture once small, to see what light and colours meet the new background and the things.
fn under<'a>(j: &Job<'a>) -> Option<super::scene::Under<'a>> { let sc = j.more.scene?; let mut s = j.set.clone(); s.glow = 0.0; s.grain = 0.0; s.lut.clear(); let g = Geo::new(&s, j.photo.w(), j.photo.h()); let (w, h) = g.size(); let f = 420.0 / w.max(h); let (w, h) = (((w * f) as usize).max(4), ((h * f) as usize).max(4)); let px = { let q = Job { set: &s, lut: None, more: More { air: None, scene: None, ..j.more }, ..*j }; part(&q, &Look::new(&q), View::all(w, h), None, None).px }; let px: Vec<[f32; 3]> = px.iter().map(|c| c.map(|x| j.space.decode(x))).collect(); let own: Vec<f32> = match j.more.front { Some(m) => (0..w * h).map(|i| { let p = g.back(((i % w) as f32 + 0.5) / w as f32, ((i / w) as f32 + 0.5) / h as f32); if (0.0..=1.0).contains(&p[0]) && (0.0..=1.0).contains(&p[1]) { sample(m, j.maps.w, j.maps.h, p[0], p[1]) } else { 0.0 } }).collect(), None => vec![0.0; w * h] }; Some(super::scene::under(sc, &j.set.backdrop, &j.set.things, w, h, &px, &own, j.space)) }
/// Soft light around bright places, worked out small.
fn shine(j: &Job) -> Option<Glow> { (j.set.glow > 0.0).then(|| { let mut s = j.set.clone(); s.glow = 0.0; s.grain = 0.0; let (w, h) = Geo::new(&s, j.photo.w(), j.photo.h()).size(); let f = 220.0 / w.max(h); let (w, h) = (((w * f) as usize).max(4), ((h * f) as usize).max(4)); let q = Job { set: &s, more: More { air: None, scene: None, ..j.more }, ..*j }; let o = part(&q, &Look::new(&q), View::all(w, h), None, None); let c: Vec<Vec<f32>> = (0..3).map(|i| blur(&o.px.iter().map(|p| super::colour::eotf(p[i]) * step(0.45, 0.95, p[0].max(p[1]).max(p[2]))).collect::<Vec<_>>(), w, h, 5.5)).collect(); (w, h, c) }) }
type Glow = (usize, usize, Vec<Vec<f32>>);
fn part(j: &Job, k: &Look, v: View, glow: Option<&Glow>, un: Option<&super::scene::Under>) -> Out {
    let s = j.set; let (pw, ph) = (j.photo.w(), j.photo.h()); let g = Geo::new(s, pw, ph); let (fw, fh) = if v.whole { (g.fw, g.fh) } else { g.size() };
    // photo pixels for one pixel of the result
    let scale = (fw * (v.at[2] - v.at[0]) / v.w as f32).max(1e-4); let q = 1.0 / scale; let mut n = 0; while n + 1 < j.levels.len() && scale / (1 << (n + 1)) as f32 >= 0.999 { n += 1; } let l = &j.levels[n]; let rest = scale / (1 << n) as f32; let fine = rest <= 1.2; let long = j.photo.long();
    let (nl, nc) = (k.base[15] + s.noise, s.noise_colour); let max_n = nl + k.parts.iter().map(|p| p.1[15].max(0.0)).sum::<f32>(); let noisy = j.photo.is_raw && q > 0.3 && (max_n > 0.0 || nc > 0.0);
    let any = |i: usize| k.base[i] != 0.0 || k.parts.iter().any(|p| p.1[i] != 0.0); let r1 = s.sharp_radius * q.min(1.5); let sharp = (s.sharp + k.base[14] != 0.0 || any(14)) && q > 0.35; let r2 = long / 1500.0 * q; let silk = j.more.touch.map(|t| t.1).filter(|t| !t.is_empty()); let tex = any(11) || any(16) || silk.is_some(); let need = tex || any(12) || s.defringe > 0.0;
    let rc = s.crisp_radius * q; let crisp = s.crisp > 0.0 && q > 0.45 && rc < 6.0;
    let m = (if noisy { 34.0 } else { 0.0f32 }).max(if sharp { r1 * 3.0 } else { 0.0 }).max(if need { r2 * 3.0 } else { 0.0 }).max(if crisp { rc * 7.0 + 3.0 } else { 0.0 }).ceil() as usize + 2; let (w, h) = (v.w + 2 * m, v.h + 2 * m);
    let place = |x: usize, y: usize, dx: f32, dy: f32| -> (f32, f32) { (v.at[0] + (x as f32 - m as f32 + dx) / v.w as f32 * (v.at[2] - v.at[0]), v.at[1] + (y as f32 - m as f32 + dy) / v.h as f32 * (v.at[3] - v.at[1])) }; let to = |x: f32, y: f32| { let p = if v.whole { g.frame(x, y) } else { g.back(x, y) }; match j.more.warp { Some(w) if (0.0..=1.0).contains(&p[0]) && (0.0..=1.0).contains(&p[1]) => { let p = w.at(p); [p[0].clamp(0.0, 1.0), p[1].clamp(0.0, 1.0)] } _ => p } };
    let own = if s.ca_auto && q > 0.3 { j.maps.fringe } else { [0.0; 2] }; let (cr, cb) = (1.0 + own[0] + s.ca_red / 100.0 * 0.002, 1.0 + own[1] + s.ca_blue / 100.0 * 0.002); let ca = cr != 1.0 || cb != 1.0; let many = if rest > 1.2 { 2 } else { 1 };
    // the photo without noise is mixed in: one strength for the background, one for the subject
    let clean = j.clean.filter(|c| c.0.len() == j.levels.len() && c.0[n].px.len() == l.px.len()).map(|c| (&c.0[n], c.1)); let (kb, ks) = (s.clean[0] / 100.0, s.clean[1] / 100.0); let left = if clean.is_some() { 1.0 - 0.85 * kb.min(ks) } else { 1.0 };
    let take = |l: &Level, u: f32, v: f32, fine: bool| -> [f32; 3] { let a = take(l, u, v, fine); let Some((c, m)) = clean else { return a }; let k = match m { Some(m) if kb != ks => kb + (ks - kb) * sample(m, j.maps.w, j.maps.h, u.clamp(0.0, 1.0), v.clamp(0.0, 1.0)), _ => kb }; if k <= 0.0 { return a; } let c = take(c, u, v, fine); [0, 1, 2].map(|i| a[i] + (c[i] - a[i]) * k) };
    let mut b = vec![[0f32; 3]; w * h]; b.par_chunks_mut(w).enumerate().for_each(|(y, o)| for (x, o) in o.iter_mut().enumerate() { let mut a = [0f32; 3]; for j_ in 0..many { for i_ in 0..many { let e = |i: usize| (i as f32 + 0.5) / many as f32; let (px, py) = place(x, y, e(i_), e(j_)); let p = to(px, py); let c = take(l, p[0], p[1], fine); if ca { let r = |k: f32, i: usize| take(l, (p[0] - 0.5) * k + 0.5, (p[1] - 0.5) * k + 0.5, fine)[i]; a[0] += r(cr, 0); a[1] += c[1]; a[2] += r(cb, 2); } else { for i in 0..3 { a[i] += c[i]; } } } } *o = a.map(|x| x / (many * many) as f32); });
    if noisy { let light = if max_n > 0.0 { (max_n / 100.0).min(1.0) } else { 0.0 }; let plain = if k.parts.iter().any(|p| p.1[15] != 0.0) { Some(b.clone()) } else { None }; quiet(&mut b, w, h, j.maps.noise * left, q.min(1.0) * if n > 0 { 0.9 } else { 1.0 }, s.noise_detail, light, nc / 100.0, [s.noise_contrast, s.noise_colour_detail, s.noise_colour_smooth]);
        if let Some(a) = plain { b.par_chunks_mut(w).enumerate().for_each(|(y, o)| for (x, o) in o.iter_mut().enumerate() { let (px, py) = place(x, y, 0.5, 0.5); let p = to(px, py); let e = k.here(p[0], p[1]); let f = ((e[15] + s.noise).max(0.0) / max_n).clamp(0.0, 1.0).max(nc / 100.0 * 0.5); let i = a[y * w + x]; for c in 0..3 { o[c] = i[c] + (o[c] - i[c]) * f; } }); } }
    if crisp { let n = j.maps.noise * left; unblur(&mut b, w, h, rc, s.crisp / 100.0 * (1.0 - 0.9 * step(0.009, 0.02, n)), n * q.min(1.0)); }
    let even = j.even.filter(|_| any(17));
    let touch = j.more.touch.map(|t| t.0).filter(|t| !t.is_empty()); if even.is_some() || touch.is_some() || j.soft.is_some() { b.par_chunks_mut(w).enumerate().for_each(|(y, o)| for (x, c) in o.iter_mut().enumerate() { let (px, py) = place(x, y, 0.5, 0.5); let p = to(px, py); if !(0.0..=1.0).contains(&p[0]) || !(0.0..=1.0).contains(&p[1]) { continue; }
        if let Some(e) = even { let a = k.here(p[0], p[1])[17]; if a > 0.0 { let d = sample3(e, j.maps.w, j.maps.h, p[0], p[1]); let f = a.min(100.0) / 100.0; for i in 0..3 { c[i] *= 2f32.powf(d[i] * f); } } }
        if let Some(t) = touch { let d = sample3(t, j.maps.w, j.maps.h, p[0], p[1]); if d != [0.0; 3] { for i in 0..3 { c[i] *= 2f32.powf(d[i]); } } }
        if let Some(s) = j.soft { let m = sample(&s.mix, j.maps.w, j.maps.h, p[0], p[1]); if m > 0.0 { let e = sample3(&s.px, s.w, s.h, p[0], p[1]); for i in 0..3 { c[i] += (e[i] - c[i]) * m; } } } }); }
    b.par_iter_mut().for_each(|c| *c = k.work(*c));
    if let Some(t) = j.more.tint { let f = s.old.colour / 100.0; b.par_chunks_mut(w).enumerate().for_each(|(y, o)| for (x, c) in o.iter_mut().enumerate() { let (px, py) = place(x, y, 0.5, 0.5); let p = to(px, py); let d = sample3(t, j.maps.w, j.maps.h, p[0].clamp(0.0, 1.0), p[1].clamp(0.0, 1.0)); let l = luma(*c); *c = d.map(|d| l * (1.0 + (d - 1.0) * f).max(0.0)); }); }
    if !j.more.paint.is_empty() { b.par_chunks_mut(w).enumerate().for_each(|(y, o)| for (x, c) in o.iter_mut().enumerate() { let (px, py) = place(x, y, 0.5, 0.5); let p = to(px, py); for q in j.more.paint { if let Some(d) = q.get(p[0], p[1]) { if d != [0.0; 3] { for i in 0..3 { c[i] *= 2f32.powf(d[i]); } } } } }); }
    let root: Vec<f32> = if sharp || need { b.par_iter().map(|c| luma(*c).sqrt()).collect() } else { vec![] }; let soft1 = if sharp { blur(&root, w, h, r1) } else { vec![] }; let soft2 = if need { blur(&root, w, h, r2) } else { vec![] }; let small = if tex { blur(&root, w, h, r2 * 0.12) } else { vec![] };
    let mut o = vec![[0f32; 3]; v.w * v.h]; let gs = 1.0 + s.grain_size / 100.0 * 3.0; let edge = s.sharp_edges / 100.0 * 0.035 + j.maps.noise * left * q.min(1.0) * 0.5;
    let z = g.size(); let (tall_, shape_) = (z.1 * q, z.0 / z.1);
    o.par_chunks_mut(v.w).enumerate().for_each(|(y, o)| for (x, o) in o.iter_mut().enumerate() {
        let i = (y + m) * w + x + m; let (px, py) = place(x + m, y + m, 0.5, 0.5); let p = to(px, py); let (sx, sy) = if v.whole { ((px - s.crop[0]) / (s.crop[2] - s.crop[0]), (py - s.crop[1]) / (s.crop[3] - s.crop[1])) } else { (px, py) }; let un = un.filter(|_| (0.0..=1.0).contains(&sx) && (0.0..=1.0).contains(&sy)); let tall = tall_; if s.backdrop.kind > 0 && un.is_some() && (!(0.0..=1.0).contains(&p[0]) || !(0.0..=1.0).contains(&p[1])) { *o = un.unwrap().put([0.0; 3], sx, sy, 0.0, tall, shape_, true).map(|x| j.space.encode(x).clamp(0.0, 1.0)); continue; }
        if !(-0.0005..=1.0005).contains(&p[0]) || !(-0.0005..=1.0005).contains(&p[1]) { *o = if v.whole { [0.09; 3] } else { [0.0; 3] }; continue; }
        let mut a = k.here(p[0], p[1]); if let Some(t) = silk { a[16] = (a[16] + sample(t, j.maps.w, j.maps.h, p[0].clamp(0.0, 1.0), p[1].clamp(0.0, 1.0))).min(100.0); } let mut c = b[i];
        if sharp || tex { let r = root[i]; let mut d = 0.0; if sharp { let e = r - soft1[i]; let f = (s.sharp + a[14]) / 100.0; let f = if f > 0.0 { f * 1.5 * step(edge * 0.3, edge * 1.6 + 1e-5, e.abs()) } else { f }; d += (e * f).clamp(-0.1, 0.1); }
            if tex { let e = small[i] - soft2[i]; d += e * a[11] / 100.0 * 0.9; if a[16] > 0.0 { let t = root[i] - soft2[i]; let keep = step(0.02, 0.09, t.abs()); d -= t * a[16] / 100.0 * 0.85 * (1.0 - keep * 0.8); } }
            if d != 0.0 { let f = (((r + d).max(r * 0.3)) / r.max(1e-4)).powi(2).min(6.0); c = c.map(|x| x * f); } }
        let rough = if need { (soft2[i] * soft2[i]).max(1e-6).log2().max(maps::LOW) } else { 0.0 };
        let mut c = k.fit(k.pixel(c, &a, p[0], p[1], px, py, rough, fw / fh));
        if let Some((gw, gh, gl)) = glow { let f = s.glow / 100.0 * 0.7; for n in 0..3 { let e = sample(&gl[n], *gw, *gh, px, py) * f; c[n] = 1.0 - (1.0 - c[n]) * (1.0 - e.min(1.0)); } }
        if let Some(u) = un { let own = j.more.front.map(|m| sample(m, j.maps.w, j.maps.h, p[0].clamp(0.0, 1.0), p[1].clamp(0.0, 1.0))).unwrap_or(0.0); c = u.put(c, sx, sy, own, tall, shape_, false); }
        if let Some(q) = j.more.air { if (0.0..=1.0).contains(&px) && (0.0..=1.0).contains(&py) { let own = j.more.front.map(|m| sample(m, j.maps.w, j.maps.h, p[0].clamp(0.0, 1.0), p[1].clamp(0.0, 1.0))).unwrap_or(0.0); for (l, m) in [(&q.back, 1.0 - own), (&q.front, 1.0)] { if let Some(l) = l { if m > 0.0 { let (g, e) = (sample3(&l.gain, q.w, q.h, px, py), sample3(&l.add, q.w, q.h, px, py)); for n in 0..3 { let g = 1.0 + (g[n] - 1.0) * m; let mut x = c[n] * g; if g > 1.0 && x > 0.75 { x = 0.75 + 0.25 * (1.0 - (-(x - 0.75) / 0.25).exp()); x = x.max(c[n].min(1.0)); } c[n] = 1.0 - (1.0 - x.min(1.0)) * (1.0 - e[n] * m); } } } } } }
        let mut c = c.map(|x| j.space.encode(x));
        if let Some(t) = j.lut { let e = t.at(c); let f = s.lut_amount / 100.0; for n in 0..3 { c[n] += (e[n] - c[n]) * f; } }
        if s.grain > 0.0 { let (gx, gy) = (px * fw / gs, py * fh / gs); let (ix, iy) = (gx.floor(), gy.floor()); let (tx, ty) = (gx - ix, gy - iy); let r = |a: i32, b: i32| grain(ix as i32 + a, iy as i32 + b); let e = (r(0, 0) * (1.0 - tx) + r(1, 0) * tx) * (1.0 - ty) + (r(0, 1) * (1.0 - tx) + r(1, 1) * tx) * ty; let e = if s.grain_rough != 50.0 { let at = |k: f32, o: i32| { let (a, b) = (gx * k, gy * k); let (i, j) = (a.floor(), b.floor()); let (f, h) = (a - i, b - j); let r = |a: i32, b: i32| grain(i as i32 + a + o, j as i32 + b - o); (r(0, 0) * (1.0 - f) + r(1, 0) * f) * (1.0 - h) + (r(0, 1) * (1.0 - f) + r(1, 1) * f) * h }; let q = (s.grain_rough - 50.0) / 50.0; if q > 0.0 { e * (1.0 - q * 0.25) + at(0.33, 7919) * q * 0.95 } else { e + ((e + at(0.7, 104729) + at(0.9, 1299)) * 0.45 - e) * -q } } else { e }; let l = c[0] * 0.3 + c[1] * 0.6 + c[2] * 0.1; let e = e * s.grain / 100.0 * 0.2 * (0.35 + 1.3 * l * (1.0 - l) * 2.0) * q.min(1.0).sqrt(); c = c.map(|x| x + e); }
        *o = c.map(|x| x.clamp(0.0, 1.0));
    });
    Out { w: v.w, h: v.h, px: o }
}
/// The whole picture in strips, so that large photos need little memory. `tell` gets the finished share and may say stop.
pub fn full(j: &Job, w: usize, h: usize, mut tell: impl FnMut(f32) -> bool, mut put: impl FnMut(usize, &[[f32; 3]])) -> bool { let n = (3_000_000 / w.max(1)).clamp(64, 1024); let (k, glow, un) = (Look::new(j), shine(j), under(j)); let mut y = 0; while y < h { let e = (y + n).min(h); if !tell(y as f32 / h as f32) { return false; } let o = part(j, &k, View { at: [0.0, y as f32 / h as f32, 1.0, e as f32 / h as f32], w, h: e - y, whole: false }, glow.as_ref(), un.as_ref()); put(y, &o.px); y = e; } tell(1.0) }
/// The same look for finished pictures: every colour goes in as the plain look shows it and comes out with these settings.
pub fn table(d: &super::Doc, s: &Settings, n: usize) -> Vec<[f32; 3]> {
    let plain = Settings::default(); let (ja, jb) = (d.job(&plain, Space::Srgb), d.job(s, Space::Srgb)); let (a, b) = (Look::new(&ja), Look::new(&jb)); let run = |k: &Look, c: [f32; 3], p: &[f32; ADJ]| k.fit(k.pixel(c, p, 0.5, 0.5, 0.5, 0.5, 0.0, 1.5)).map(oetf); let (pa, pb) = (a.base, b.base); let to = mul(&super::colour::inv(&super::colour::R2020_XYZ), &super::colour::SRGB_XYZ);
    // the light that leads to this colour in the plain look is found by trying closer and closer
    (0..n * n * n).into_par_iter().map(|i| { let want = [i % n, i / n % n, i / n / n].map(|x| x as f32 / (n - 1) as f32); let mut x = want.map(|v| super::colour::eotf(v) * 0.7 + 1e-4); for _ in 0..40 { let o = run(&a, app(&to, x).map(|v| v.max(0.0)), &pa); for k in 0..3 { let r = ((super::colour::eotf(want[k]) + 2e-4) / (super::colour::eotf(o[k]) + 2e-4)).clamp(0.25, 4.0); x[k] = (x[k] * r.powf(0.8)).clamp(1e-6, 14.0); } } let c = app(&to, x).map(|v| v.max(0.0)); let g = [0, 1, 2].map(|k| c[k] * b.gain[k].clamp(0.2, 5.0)); run(&b, if s.wb.is_some() { g } else { c }, &pb) }).collect()
}

#[cfg(test)] mod tests { use super::*;
    #[test] fn softness_is_taken_back() { let (w, h) = (64, 64); let sharp: Vec<f32> = (0..w * h).map(|i| if (i % w / 6 + i / w / 6) % 2 == 0 { 0.5 } else { 0.1 }).collect(); let soft = blur(&sharp, w, h, 1.0); let mut b: Vec<[f32; 3]> = soft.iter().map(|x| [*x; 3]).collect(); unblur(&mut b, w, h, 1.0, 1.0, 0.0); let err = |v: &dyn Fn(usize) -> f32| (0..w * h).map(|i| (v(i) - sharp[i]).abs()).sum::<f32>() / (w * h) as f32; let (a, z) = (err(&|i| soft[i]), err(&|i| b[i][0])); assert!(z < a * 0.76, "{a} {z}"); assert!(b.iter().all(|c| c[0] < 0.62 && c[0] > 0.06)); let mut flat = vec![[0.3f32; 3]; w * h]; for (i, c) in flat.iter_mut().enumerate() { *c = [0.3 + ((i * 7919 % 13) as f32 - 6.0) * 0.0005; 3]; } let was = flat.clone(); unblur(&mut flat, w, h, 1.0, 1.0, 0.01); assert_eq!(was, flat, "calm places with noise stay"); }
    #[test] fn calibration_keeps_grey() { assert!(calibration(&[9.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).is_none()); let m = calibration(&[0.0, 60.0, -40.0, 100.0, 80.0, -90.0, 30.0]).unwrap(); let o = app(&m, [0.4; 3]); assert!(o.iter().all(|x| (x - 0.4).abs() < 1e-5), "{o:?}"); let hue = app(&calibration(&[0.0, 60.0, 0.0, 0.0, 0.0, 0.0, 0.0]).unwrap(), [0.6, 0.1, 0.1]); assert!(hue[1] > 0.15 && hue[2] < 0.11, "red goes to orange: {hue:?}"); let sat = app(&calibration(&[0.0, 0.0, 100.0, 0.0, 0.0, 0.0, 0.0]).unwrap(), [0.6, 0.1, 0.1]); assert!(sat[1] < 0.05 && sat[0] > 0.59, "stronger red: {sat:?}"); }
}

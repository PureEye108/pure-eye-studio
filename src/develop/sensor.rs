//! Opens a photo for editing: sensor numbers of a RAW file joined to colours (own code), or the pixels of a JPEG, PNG or TIFF. The result is linear light, 16 bit.
use super::colour::{self, inv, mul, M3};
use crate::{decode, meta, raw};
use rayon::prelude::*;
use std::{ffi::c_void, path::Path, sync::Arc};

/// 1.0 (the brightest grey the sensor can hold) as a stored number. Above it there is room for bright coloured light.
pub const ONE: f32 = 16000.0;
#[derive(Clone)]
pub struct Level { pub w: usize, pub h: usize, pub px: Arc<Vec<[u16; 3]>> }
/// A photo ready for editing, upright. `levels[0]` is the full size, every further one half as large.
pub struct Photo { pub levels: Vec<Level>, /// camera colours to linear Rec. 2020
    pub matrix: M3, /// XYZ to camera colours
    pub cam: M3, pub shot_gain: [f32; 3], pub shot_wb: [f32; 2], pub is_raw: bool, pub info: meta::Info, /// the camera's own picture, small
    pub look: Option<decode::Pic> }
impl Photo { pub fn w(&self) -> usize { self.levels[0].w } pub fn h(&self) -> usize { self.levels[0].h } pub fn long(&self) -> f32 { self.w().max(self.h()) as f32 } }

#[repr(C)] #[derive(Clone, Copy)]
struct Sensor { width: i32, height: i32, flip: i32, filters: i32, colors: i32, crop_x: i32, crop_y: i32, crop_w: i32, crop_h: i32, maximum: i32, black: [f32; 4], cam_mul: [f32; 4], rgb_cam: [[f32; 4]; 3], cam_xyz: [[f32; 3]; 4] }
extern "C" { fn pd_sensor(h: *mut c_void, o: *mut Sensor, p: *mut *mut u16) -> i32; fn pd_linear(h: *mut c_void, o: *mut Sensor, p: *mut *mut u16) -> i32; fn ppv_free(p: *mut u8); }

pub fn open(p: &Path) -> Result<Photo, String> {
    let info = meta::read(p); let d = decode::map(p)?;
    if decode::is_raw(p) { raw_photo(&d, info, p) } else { plain(&d, info, p) }
}
fn finish(l: Level, matrix: M3, cam: M3, gain: [f32; 3], is_raw: bool, info: meta::Info, look: Option<decode::Pic>, _p: &Path) -> Photo { let mut levels = vec![l]; while levels.last().is_some_and(|l| l.w.min(l.h) > 300) { levels.push(half(levels.last().unwrap())); } Photo { levels, matrix, cam, shot_gain: gain, shot_wb: colour::kelvin(&cam, gain), is_raw, info, look } }

fn raw_photo(d: &[u8], info: meta::Info, p: &Path) -> Result<Photo, String> {
    let r = raw::Raw::open(d)?;
    // SAFETY: Sensor is plain data; the C side fills it and gives memory of the size it reports, which is copied and freed at once.
    let (s, bayer, v) = unsafe {
        let mut s: Sensor = std::mem::zeroed(); let mut q = std::ptr::null_mut(); let mut bayer = true; let mut e = pd_sensor(r.handle(), &mut s, &mut q); let mut keep = None;
        if e >= 1000 { bayer = false; let k = raw::Raw::open(d)?; e = pd_linear(k.handle(), &mut s, &mut q); keep = Some(k); }
        if e != 0 || q.is_null() { return Err(format!("this RAW compression cannot be developed (code {e})")); }
        let n = s.width as usize * s.height as usize * if bayer { 1 } else { 3 }; let v = std::slice::from_raw_parts(q, n).to_vec(); ppv_free(q as *mut u8); drop(keep); (s, bayer, v)
    };
    // the camera's own picture shows how the photo should look
    let look = r.preview(1600).ok().and_then(|q| match q { raw::Preview::Jpeg(j) => decode::open_bytes(&j, "jpg", 1024, false).ok().map(|s| s.pic), raw::Preview::Rgb(w, h, v) => Some(decode::Pic::from_rgb(w, h, &v)) });
    drop(r);
    let g = [s.cam_mul[0] / s.cam_mul[1], 1.0, s.cam_mul[2] / s.cam_mul[1]].map(|x| if x.is_finite() && x > 0.05 { x } else { 1.0 });
    let (w, h) = (s.width as usize, s.height as usize);
    let l = if bayer { let f: Vec<f32> = scale(&s, &v, g); drop(v); let px = demosaic(&f, w, h, s.filters as u32); Level { w, h, px: Arc::new(px) } } else { Level { w, h, px: Arc::new(v.par_chunks_exact(3).map(|c| [c[0], c[1], c[2]].map(|x| (x as f32 / 65535.0 * ONE) as u16)).collect()) } };
    let l = if s.crop_w > 0 { cut(&l, s.crop_x as usize, s.crop_y as usize, s.crop_w as usize, s.crop_h as usize) } else { l };
    let look = look.map(|k| { let o = match s.flip { 3 => 3, 5 => 8, 6 => 6, _ => 1 }; if (k.w > k.h) == (s.width > s.height) { k.oriented(o) } else { k } });
    let l = turn(l, s.flip);
    let m: M3 = [0, 1, 2].map(|i| [s.rgb_cam[i][0], s.rgb_cam[i][1], s.rgb_cam[i][2]]); let m = if m.iter().flatten().all(|x| *x == 0.0) { [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] } else { m };
    let mut cam: M3 = [s.cam_xyz[0], s.cam_xyz[1], s.cam_xyz[2]]; if cam.iter().flatten().map(|x| x.abs()).sum::<f32>() < 0.1 { cam = inv(&colour::SRGB_XYZ); }
    Ok(finish(l, mul(&mul(&inv(&colour::R2020_XYZ), &colour::SRGB_XYZ), &m), cam, g, true, info, look, p))
}
fn plain(d: &[u8], info: meta::Info, p: &Path) -> Result<Photo, String> {
    let e = decode::ext(p); let mut l = None;
    // 16 bit files keep all their steps
    if matches!(e.as_str(), "png" | "tif" | "tiff") { if let Ok(i) = image::load_from_memory(d) { if matches!(i.color(), image::ColorType::Rgb16 | image::ColorType::Rgba16 | image::ColorType::L16) { let i = i.into_rgb16(); let (w, h) = (i.width() as usize, i.height() as usize); let t: Vec<u16> = (0..65536).map(|x| (colour::eotf(x as f32 / 65535.0) * ONE) as u16).collect(); l = Some(Level { w, h, px: Arc::new(i.as_raw().par_chunks_exact(3).map(|c| [t[c[0] as usize], t[c[1] as usize], t[c[2] as usize]]).collect()) }); } } }
    let l = match l { Some(l) => l, None => { let s = decode::open_bytes(d, &e, 0, false)?.pic; let t: Vec<u16> = (0..256).map(|x| (colour::eotf(x as f32 / 255.0) * ONE) as u16).collect(); Level { w: s.w, h: s.h, px: Arc::new(s.px.par_chunks_exact(4).map(|c| [t[c[0] as usize], t[c[1] as usize], t[c[2] as usize]]).collect()) } } };
    if l.w < 16 || l.h < 16 { return Err("the picture is too small".into()); }
    Ok(finish(l, mul(&inv(&colour::R2020_XYZ), &colour::SRGB_XYZ), inv(&colour::SRGB_XYZ), [1.0; 3], false, info, None, p))
}
#[inline(always)] fn fc(f: u32, y: usize, x: usize) -> usize { (f >> ((((y << 1) & 14) | (x & 1)) << 1) & 3) as usize }
/// Black taken away, white balance of the camera applied, 1.0 = the brightest grey.
fn scale(s: &Sensor, v: &[u16], g: [f32; 3]) -> Vec<f32> {
    let w = s.width as usize; let f = s.filters as u32; let mut o = vec![0f32; v.len()];
    o.par_chunks_mut(w).zip(v.par_chunks(w)).enumerate().for_each(|(y, (o, v))| { let c = [fc(f, y, 0), fc(f, y, 1)]; let k = c.map(|c| (s.black[c], g[if c == 3 { 1 } else { c }] / (s.maximum as f32 - s.black[c]).max(1.0))); for x in 0..w { let (b, m) = k[x & 1]; o[x] = (v[x] as f32 - b) * m; } }); o
}
/// Joins the single colours of the sensor to full colours. Along each line and column the difference between green and the other colour is estimated and smoothed; the calmer direction counts more.
fn demosaic(f: &[f32], w: usize, h: usize, filters: u32) -> Vec<[u16; 3]> {
    const B: usize = 8; const T: usize = 120; let mut out = vec![[0u16; 3]; w * h];
    out.par_chunks_mut(w * T).enumerate().for_each(|(ti, out)| {
        let y0 = ti * T; let rows = out.len() / w; let hh = rows + 2 * B; let ww = w + 2 * B;
        // this strip with a mirrored border, so that the edges need no special care
        let mir = |i: isize, n: usize| -> usize { let n = n as isize; let i = if i < 0 { -i } else if i >= n { 2 * n - 2 - i } else { i }; i.clamp(0, n - 1) as usize };
        let mut c = vec![0f32; ww * hh]; for y in 0..hh { let sy = mir((y0 + y) as isize - B as isize, h); let r = &mut c[y * ww..(y + 1) * ww]; r[B..B + w].copy_from_slice(&f[sy * w..(sy + 1) * w]); for i in 0..B { r[i] = r[2 * B - i]; r[B + w + i] = r[B + w - 2 - i]; } }
        let col = |y: usize, x: usize| { let k = fc(filters, (y0 + y).wrapping_sub(B) & 7, x & 1); if k == 3 { 1 } else { k } }; // B is even: the pattern stays
        let green: [[bool; 2]; 2] = [0, 1].map(|y| [col(y, 0) == 1, col(y, 1) == 1]);
        let (mut dh, mut dv) = (vec![0f32; ww * hh], vec![0f32; ww * hh]);
        for y in 2..hh - 2 { for x in 2..ww - 2 { let i = y * ww + x; let s = if green[y & 1][x & 1] { 1.0 } else { -1.0 };
            dh[i] = s * (c[i] - (c[i - 1] + c[i + 1]) * 0.5 - (2.0 * c[i] - c[i - 2] - c[i + 2]) * 0.25 * 1.0 + 0.0);
            dv[i] = s * (c[i] - (c[i - ww] + c[i + ww]) * 0.5 - (2.0 * c[i] - c[i - 2 * ww] - c[i + 2 * ww]) * 0.25); } }
        let mut g = vec![0f32; ww * hh]; let mut d = vec![0f32; ww * hh]; // d = green minus the colour of this place
        for y in 6..hh - 6 { for x in 6..ww - 6 { if green[y & 1][x & 1] { let i = y * ww + x; g[i] = c[i]; continue; } let i = y * ww + x;
            let k = [0.0625, 0.1, 0.125, 0.14, 0.145]; let mut e = [0f32; 2]; let mut q = [0f32; 2];
            for (n, (m, st)) in [(&dh, 1usize), (&dv, ww)].into_iter().enumerate() {
                // only values that belong together are averaged: beside a hard edge the other side does not count
                let c0 = m[i] * 0.5 + (m[i - st] + m[i + st]) * 0.25; let tau = 0.012 + 0.05 * c[i].abs(); let tau = 1.0 / (tau * tau); let mut n_ = 0.0; let mut mean = 0.0; for j in 0..5 { let p = 4 - j; for t in if p == 0 { &[0isize][..] } else { &[1isize, -1][..] } { let v = m[(i as isize + t * (p * st) as isize) as usize]; let w = k[j] / (1.0 + (v - c0) * (v - c0) * tau).powi(2); n_ += w; mean += w * v; } } let mean = mean / n_;
                let var = [i - 2 * st, i - st, i, i + st, i + 2 * st].iter().map(|j| (m[*j] - mean).powi(2)).sum::<f32>();
                // also what the neighbours in the other direction say about this direction
                let o = if st == 1 { ww } else { 1 }; let near = [i - 2 * o, i - o, i + o, i + 2 * o].iter().map(|j| (m[*j] - m[*j - st]).powi(2) + (m[*j] - m[*j + st]).powi(2)).sum::<f32>();
                let own = (m[i] - m[i - st]).powi(2) + (m[i] - m[i + st]).powi(2);
                e[n] = mean; q[n] = 1.0 / (var + 0.5 * near + own + 1e-7);
            }
            d[i] = (e[0] * q[0] + e[1] * q[1]) / (q[0] + q[1]); g[i] = c[i] + d[i];
        } }
        // red and blue: green minus the difference, first at the places of the other colour, then at green
        let mut dr = [vec![0f32; ww * hh], vec![0f32; ww * hh]];
        for y in 7..hh - 7 { for x in 7..ww - 7 { let k = col(y, x); if k == 1 { continue; } let i = y * ww + x; let own = k / 2; dr[own][i] = d[i];
            let a = [i - ww - 1, i + ww + 1, i - ww + 1, i + ww - 1]; let mut n = 0.0; let mut s = 0.0;
            for j in 0..4 { let (p, o) = (a[j], a[j ^ 1]); let t = 1.0 / ((g[i] - g[p]).abs() + (d[p] - d[o]).abs() + 0.002); n += t; s += t * d[p]; } dr[1 - own][i] = s / n; } }
        for y in B..hh - B { for x in B..ww - B { let i = y * ww + x; let mut v = [0.0, g[i], 0.0];
            if green[y & 1][x & 1] { for q in 0..2 { let m = &dr[q]; let mut n = 0.0; let mut s = 0.0; for p in [i - 1, i + 1, i - ww, i + ww] { let t = 1.0 / ((g[i] - g[p]).abs() + 0.004); n += t; s += t * m[p]; } v[q * 2] = g[i] - s / n; } } else { v[0] = g[i] - dr[0][i]; v[2] = g[i] - dr[1][i]; }
            out[(y - B) * w + x - B] = v.map(|x| (x * ONE).clamp(0.0, 65535.0) as u16);
        } }
    }); calm(&mut out, w, h); out
}
/// Single dots of wrong colour at hard edges: the colour difference takes the middle value of its neighbours.
fn calm(v: &mut Vec<[u16; 3]>, w: usize, h: usize) {
    let s = v.clone(); v.par_chunks_mut(w).enumerate().skip(1).for_each(|(y, o)| { if y + 1 >= h { return; } for x in 1..w - 1 { let i = y * w + x; for c in [0, 2] { let d = |j: usize| s[j][c] as i32 - s[j][1] as i32; let m = d(i); let (a, b, e, f) = (d(i - 1), d(i + 1), d(i - w), d(i + w)); let lim = 90 + s[i][1] as i32 / 48; if (2 * m - a - b).abs() < 2 * lim && (2 * m - e - f).abs() < 2 * lim { continue; } let mut q = [d(i - w - 1), e, d(i - w + 1), a, m, b, d(i + w - 1), f, d(i + w + 1)]; q.sort_unstable(); o[x][c] = (s[i][1] as i32 + q[4]).clamp(0, 65535) as u16; } } });
}
/// Colour fringes of the lens: how much larger red and blue lie on the sensor than green (0.001 = one thousandth).
pub fn fringes(l: &Level) -> [f32; 2] {
    let (cx, cy) = (l.w as f32 / 2.0, l.h as f32 / 2.0); let half = cx.hypot(cy); let at = |x: f32, y: f32| -> [f32; 3] { let (i, j) = (x as usize, y as usize); let (f, g) = (x - i as f32, y - j as f32); let p = [l.px[j * l.w + i], l.px[j * l.w + i + 1], l.px[(j + 1) * l.w + i], l.px[(j + 1) * l.w + i + 1]]; [0, 1, 2].map(|k| ((p[0][k] as f32 * (1.0 - f) + p[1][k] as f32 * f) * (1.0 - g) + (p[2][k] as f32 * (1.0 - f) + p[3][k] as f32 * f) * g).sqrt()) };
    let st = (l.w / 700).max(3); let found: Vec<[Option<f32>; 2]> = (12..l.h.saturating_sub(12) / st).into_par_iter().flat_map_iter(|j| { let y = (j * st) as f32; let mut o = vec![]; for i in 12 / st + 4..l.w.saturating_sub(12) / st { let x = (i * st) as f32; let (dx, dy) = (x - cx, y - cy); let r = dx.hypot(dy); if r < half * 0.22 || x < 12.0 || y < 12.0 || x > l.w as f32 - 12.0 || y > l.h as f32 - 12.0 { continue; } let (ux, uy) = (dx / r, dy / r);
        let (a, b) = (at(x - 2.0 * ux, y - 2.0 * uy), at(x + 2.0 * ux, y + 2.0 * uy)); if (a[1] - b[1]).abs() < 14.0 || a[1].max(b[1]) > 122.0 || a[0].max(b[0]) > 122.0 || a[2].max(b[2]) > 122.0 { continue; }
        let line: Vec<[f32; 3]> = (-16..=16).map(|t| { let t = t as f32 * 0.5; at(x + t * ux, y + t * uy) }).collect(); let norm = |v: &mut [f32]| { let m = v.iter().sum::<f32>() / v.len() as f32; let mut e = 0.0; for x in v.iter_mut() { *x -= m; e += *x * *x; } let e = e.sqrt().max(1e-6); for x in v.iter_mut() { *x /= e; } }; let mut g: Vec<f32> = line[8..25].iter().map(|c| c[1]).collect(); norm(&mut g);
        o.push([0usize, 2].map(|c| { let mut s = [0f32; 13]; for (k, s) in s.iter_mut().enumerate() { let mut v: Vec<f32> = line[k + 2..k + 19].iter().map(|p| p[c]).collect(); norm(&mut v); *s = v.iter().zip(&g).map(|(a, b)| a * b).sum(); } let k = (1..12).max_by(|a, b| s[*a].total_cmp(&s[*b])).unwrap(); if s[k] < 0.93 || s[k] < s[k - 1] || s[k] < s[k + 1] { return None; } let d = 0.5 * (s[k - 1] - s[k + 1]) / (s[k - 1] - 2.0 * s[k] + s[k + 1]).min(-1e-6); Some((k as f32 - 6.0 + d) * 0.5 / r) })); } o }).collect();
    [0, 1].map(|c| { let mut v: Vec<f32> = found.iter().filter_map(|f| f[c]).collect(); if v.len() < 80 { return 0.0; } v.sort_by(f32::total_cmp); let n = v.len(); let (m, a, b) = (v[n / 2], v[n / 4], v[n * 3 / 4]); if (b - a) > 0.0011 && m.abs() < (b - a) * 0.6 { 0.0 } else { m.clamp(-0.0015, 0.0015) } })
}
pub fn half(l: &Level) -> Level {
    let (w, h) = (l.w / 2, l.h / 2); let mut px = vec![[0u16; 3]; w * h];
    px.par_chunks_mut(w).enumerate().for_each(|(y, r)| { let (a, b) = (&l.px[y * 2 * l.w..], &l.px[(y * 2 + 1) * l.w..]); for (x, o) in r.iter_mut().enumerate() { let i = x * 2; for k in 0..3 { o[k] = ((a[i][k] as u32 + a[i + 1][k] as u32 + b[i][k] as u32 + b[i + 1][k] as u32 + 2) / 4) as u16; } } });
    Level { w, h, px: Arc::new(px) }
}
fn cut(l: &Level, x: usize, y: usize, w: usize, h: usize) -> Level { let mut px = vec![[0u16; 3]; w * h]; px.par_chunks_mut(w).enumerate().for_each(|(j, r)| r.copy_from_slice(&l.px[(y + j) * l.w + x..][..w])); Level { w, h, px: Arc::new(px) } }
fn turn(l: Level, flip: i32) -> Level {
    let (w, h) = (l.w, l.h); if !matches!(flip, 3 | 5 | 6) { return l; } let (nw, nh) = if flip == 3 { (w, h) } else { (h, w) }; let mut px = vec![[0u16; 3]; w * h];
    px.par_chunks_mut(nw).enumerate().for_each(|(y, r)| for (x, o) in r.iter_mut().enumerate() { let (sx, sy) = match flip { 3 => (w - 1 - x, h - 1 - y), 5 => (w - 1 - y, x), _ => (y, h - 1 - x) }; *o = l.px[sy * w + sx]; }); Level { w: nw, h: nh, px: Arc::new(px) }
}
/// Bright places where one colour of the sensor was full: the missing colour is taken from the others, so that clouds and white feathers do not turn pink.
#[inline(always)] pub fn mend(c: [f32; 3], g: [f32; 3]) -> [f32; 3] {
    let f = [c[0] / g[0], c[1] / g[1], c[2] / g[2]]; let m = f[0].max(f[1]).max(f[2]); if m < 0.93 { return c; } let mut o = c; let top = c[0].max(c[1]).max(c[2]);
    for i in 0..3 { let k = ((f[i] - 0.93) / 0.06).clamp(0.0, 1.0); if k > 0.0 { let (a, b) = (c[(i + 1) % 3], c[(i + 2) % 3]); let want = c[i].max((a + b) * 0.5).min(top); o[i] = c[i] + (want - c[i]) * k; } }
    // everything full: plain white
    let all = ((f[0].min(f[1]).min(f[2]) - 0.93) / 0.06).clamp(0.0, 1.0); if all > 0.0 { for x in &mut o { *x += (top - *x) * all; } } o
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn fringes_are_measured() { let (w, h) = (1800usize, 1200usize); let k = [1.0011f32, 1.0, 0.9992]; let px: Vec<[u16; 3]> = (0..w * h).into_par_iter().map(|i| k.map(|k| { let (x, y) = (((i % w) as f32 + 0.5 - 900.0) / k, ((i / w) as f32 + 0.5 - 600.0) / k); let a = (x * 0.13).sin() * (y * 0.11).sin(); let e = 1.0 / (1.0 + (-a * 9.0).exp()); (1500.0 + 9000.0 * e) as u16 })).collect(); let f = fringes(&Level { w, h, px: Arc::new(px) }); assert!((f[0] - 0.0011).abs() < 0.0002 && (f[1] + 0.0008).abs() < 0.0002, "{f:?}"); }
    /// A picture with fine colour lines and edges, seen through a colour filter, must come back close to the original.
    #[test] fn joining_colours() {
        let (w, h) = (200, 260); let pic = |x: usize, y: usize| -> [f32; 3] { let (fx, fy) = (x as f32, y as f32); let l = 0.4 + 0.2 * (fx * 0.35).sin() * (fy * 0.21).cos(); if x > 120 { [l * 0.9, l * 0.5, l * 0.3] } else if y > 130 { [l * 0.3, l * 0.6, l * 0.8] } else { [l, l, l] } };
        for f in [0x94949494u32, 0x16161616, 0x61616161, 0x49494949] { let v: Vec<f32> = (0..w * h).map(|i| { let k = fc(f, i / w, i % w); pic(i % w, i / w)[if k == 3 { 1 } else { k }] }).collect(); let o = demosaic(&v, w, h, f);
            let mut e = 0.0; for y in 0..h { for x in 0..w { let a = pic(x, y); for k in 0..3 { e += (o[y * w + x][k] as f32 / ONE - a[k]).abs(); } } } let e = e / (w * h * 3) as f32; assert!(e < 0.004, "{f:x} {e}"); }
    }
    #[test] fn turning() { let l = Level { w: 3, h: 2, px: Arc::new((0..6).map(|i| [i, 0, 0]).collect()) }; let a = turn(l.clone(), 6); assert_eq!((a.w, a.h), (2, 3)); assert_eq!(a.px.iter().map(|p| p[0]).collect::<Vec<_>>(), [3, 0, 4, 1, 5, 2]); let b = turn(l, 5); assert_eq!(b.px.iter().map(|p| p[0]).collect::<Vec<_>>(), [2, 5, 1, 4, 0, 3]); }
    #[test] fn full_white_has_no_colour() { let g = [1.9, 1.0, 1.5]; let o = mend([1.9, 1.0, 1.5], g); assert!((o[0] - o[1]).abs() < 1e-3 && (o[1] - o[2]).abs() < 1e-3, "{o:?}"); let k = [0.4, 0.5, 0.3]; assert_eq!(mend(k, g), k); }
}

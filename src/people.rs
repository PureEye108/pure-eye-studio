//! People in a photo: where skin, eyes, lips, teeth, hair and clothes are, whether the eyes are open and whether somebody smiles.
//! Two small networks of Google MediaPipe (Apache-2.0) do it: "Face Landmarker" (478 points of a face) and "Selfie Multiclass" (hair, skin, clothes).
use crate::{decode::Pic, know::{self, Net}};
use std::sync::OnceLock;

#[derive(Clone, Debug)] pub struct Face { /// x y w h and all points as parts of the picture
    pub b: [f32; 4], /// eyes, nose, mouth in pixels, for knowing who it is
    pub five: Option<[[f32; 2]; 5]>, pub mesh: Vec<[f32; 2]>, pub wide: f32 }
const N: usize = 256;
fn mesh_net() -> Option<&'static Net> { static M: OnceLock<Option<Net>> = OnceLock::new(); M.get_or_init(|| know::load(include_bytes!("../assets/mesh.onnx"), [1, 3, N, N])).as_ref() }
fn part_net() -> Option<&'static Net> { static M: OnceLock<Option<Net>> = OnceLock::new(); M.get_or_init(|| know::load(include_bytes!("../assets/person.onnx"), [1, N, N, 3])).as_ref() }

/// A turned square of the picture, N pixels wide, colours 0 to 1 in the order y, x, colour. Outside the picture it is black.
pub fn square(p: &Pic, cx: f32, cy: f32, side: f32, turn: f32) -> Vec<f32> {
    use rayon::prelude::*; let (s, c) = turn.sin_cos(); let k = side / N as f32; let n = (k.ceil() as usize).clamp(1, 12); let mut o = vec![0f32; N * N * 3];
    o.par_chunks_mut(N * 3).enumerate().for_each(|(y, r)| for x in 0..N { let mut a = [0f32; 3]; for j in 0..n { for i in 0..n { let (u, v) = ((x as f32 + (i as f32 + 0.5) / n as f32 - N as f32 / 2.0) * k, (y as f32 + (j as f32 + 0.5) / n as f32 - N as f32 / 2.0) * k); let (px, py) = (cx + u * c - v * s - 0.5, cy + u * s + v * c - 0.5); if px < -0.5 || py < -0.5 || px > p.w as f32 - 0.5 || py > p.h as f32 - 0.5 { continue; } let (px, py) = (px.clamp(0.0, p.w as f32 - 1.001), py.clamp(0.0, p.h as f32 - 1.001)); let (ix, iy) = (px as usize, py as usize); let (f, g) = (px - ix as f32, py - iy as f32); let at = |i: usize, j: usize| &p.px[(j.min(p.h - 1) * p.w + i.min(p.w - 1)) * 4..]; let (q, w, e, t) = (at(ix, iy), at(ix + 1, iy), at(ix, iy + 1), at(ix + 1, iy + 1)); for z in 0..3 { a[z] += (q[z] as f32 * (1.0 - f) + w[z] as f32 * f) * (1.0 - g) + (e[z] as f32 * (1.0 - f) + t[z] as f32 * f) * g; } } } for z in 0..3 { r[x * 3 + z] = a[z] / (n * n) as f32 / 255.0; } }); o
}
/// The 478 points of a face whose box and eyes (in pixels) are known.
pub fn mesh(p: &Pic, b: [f32; 4], k: &[[f32; 2]; 5]) -> Option<Vec<[f32; 2]>> {
    let side = b[2].max(b[3]) * 1.5; let (l, r) = if k[0][0] <= k[1][0] { (k[0], k[1]) } else { (k[1], k[0]) }; let turn = (r[1] - l[1]).atan2(r[0] - l[0]); let (cx, cy) = (b[0] + b[2] / 2.0, b[1] + b[3] / 2.0);
    let q = square(p, cx, cy, side, turn); let mut d = vec![0f32; q.len()]; for i in 0..N * N { for z in 0..3 { d[z * N * N + i] = q[i * 3 + z]; } }
    let o = know::run(mesh_net()?, [1, 3, N, N], &d)?; let v = o.iter().find(|x| x.len() == 478 * 3)?; let sure = o.iter().find(|x| x.len() == 1).map(|x| x[0]).unwrap_or(0.0); if !(sure > 0.0) || v.iter().any(|x| !x.is_finite()) { return None; }
    let (s, c) = turn.sin_cos(); let f = side / N as f32; Some(v.chunks_exact(3).map(|a| { let (u, v) = ((a[0] - N as f32 / 2.0) * f, (a[1] - N as f32 / 2.0) * f); [(cx + u * c - v * s) / p.w as f32, (cy + u * s + v * c) / p.h as f32] }).collect())
}
/// All faces of a picture with their points; `more` also looks for small faces.
pub fn faces(p: &Pic, more: bool) -> Vec<Face> {
    let (w, h) = (p.w as f32, p.h as f32); know::find_faces(p, more).into_iter().take(24).map(|(b, k)| Face { mesh: if b[2] >= 24.0 { mesh(p, b, &k).unwrap_or_default() } else { vec![] }, b: [b[0] / w, b[1] / h, b[2] / w, b[3] / h], five: Some(k), wide: w / h }).collect()
}

// ---------- what a face does ----------
const EYES: [[usize; 6]; 2] = [[33, 160, 158, 133, 153, 144], [362, 385, 387, 263, 373, 380]];
impl Face {
    fn far(&self, a: usize, b: usize) -> f32 { let (p, q) = (self.mesh[a], self.mesh[b]); ((p[0] - q[0]) * self.wide).hypot(p[1] - q[1]) }
    /// How far the eyes are open: about 0.3 is wide open, under 0.13 closed. The eye that is seen better counts.
    pub fn open(&self) -> Option<f32> { if self.mesh.is_empty() { return None; } let e = EYES.map(|e| { let w = self.far(e[0], e[3]); (w, (self.far(e[1], e[5]) + self.far(e[2], e[4])) / (2.0 * w.max(1e-6))) }); Some(if e[0].0 > e[1].0 * 1.5 { e[0].1 } else if e[1].0 > e[0].0 * 1.5 { e[1].1 } else { (e[0].1 + e[1].1) / 2.0 }) }
    /// 0 = serious, 1 = a clear smile: the corners of the mouth are wide apart and higher than its middle.
    pub fn smile(&self) -> f32 { if self.mesh.is_empty() { return 0.0; } let eyes = self.far(33, 263).max(1e-6); let wide = self.far(61, 291) / eyes; let up = { let (a, b) = (self.mesh[33], self.mesh[263]); let (dx, dy) = ((b[0] - a[0]) * self.wide, b[1] - a[1]); let n = dx.hypot(dy).max(1e-6); let h = |i: usize| { let q = self.mesh[i]; (-(q[0] - a[0]) * self.wide * dy + (q[1] - a[1]) * dx) / n }; ((h(13) + h(14)) / 2.0 - (h(61) + h(291)) / 2.0) / eyes }; ((wide - 0.52) * 4.5 + (up - 0.01) * 9.0).clamp(0.0, 1.0) }
    /// 0 = looks into the camera, 1 = seen from the side.
    pub fn turned(&self) -> f32 { if self.mesh.is_empty() { return 1.0; } let (a, b) = (self.far(4, 234), self.far(4, 454)); (1.0 - a.min(b) / a.max(b).max(1e-6)).clamp(0.0, 1.0) }
}

// ---------- parts of the body ----------
/// Shares of every place of a w x h map: hair, skin of the body, skin of the face, clothes, things worn (glasses, jewels).
pub struct Parts { pub v: [Vec<f32>; 5] }
fn part_of(p: &Pic, cx: f32, cy: f32, side: f32) -> Option<Vec<f32>> { let d = square(p, cx, cy, side, 0.0); let o = know::run(part_net()?, [1, N, N, 3], &d)?; let mut v = o.into_iter().next().filter(|v| v.len() == N * N * 6)?; for c in v.chunks_exact_mut(6) { let m = c.iter().fold(f32::MIN, |a, x| a.max(*x)); let s: f32 = c.iter().map(|x| (x - m).exp()).sum(); for x in c.iter_mut() { *x = (*x - m).exp() / s; } } Some(v) }
pub fn parts(p: &Pic, faces: &[Face], w: usize, h: usize) -> Option<Parts> {
    use rayon::prelude::*; let (pw, ph) = (p.w as f32, p.h as f32); let mut l = vec![(pw / 2.0, ph / 2.0, pw.max(ph), part_of(p, pw / 2.0, ph / 2.0, pw.max(ph))?)];
    // people who are small in the photo are looked at closely
    let mut f: Vec<&Face> = faces.iter().collect(); f.sort_by(|a, b| (b.b[2] * b.b[3]).total_cmp(&(a.b[2] * a.b[3]))); for f in f.into_iter().take(10) { let a = (f.b[2] * pw).max(f.b[3] * ph); for k in [4.2, 1.9] { let s = a * k; if s < pw.max(ph) * 0.8 { let (cx, cy) = ((f.b[0] + f.b[2] / 2.0) * pw, (f.b[1] + f.b[3] * if k > 3.0 { 1.1 } else { 0.45 }) * ph); if let Some(v) = part_of(p, cx, cy, s) { l.push((cx, cy, s, v)); } } } }
    let mut o: Vec<[f32; 5]> = vec![[0.0; 5]; w * h]; o.par_chunks_mut(w).enumerate().for_each(|(y, r)| for (x, o) in r.iter_mut().enumerate() { let (px, py) = ((x as f32 + 0.5) / w as f32 * pw, (y as f32 + 0.5) / h as f32 * ph); let mut n = 0.0; for (cx, cy, s, v) in &l {
        let (u, q) = ((px - cx) / s + 0.5, (py - cy) / s + 0.5); let e = u.min(q).min(1.0 - u).min(1.0 - q); if e <= 0.0 { continue; } let k = if *s >= pw.max(ph) * 0.999 { 0.02 } else { (e * 5.0).min(1.0) * (pw.max(ph) / s) }; let (a, b) = ((u * N as f32 - 0.5).clamp(0.0, N as f32 - 1.001), (q * N as f32 - 0.5).clamp(0.0, N as f32 - 1.001)); let (i, j) = (a as usize, b as usize); let (f, g) = (a - i as f32, b - j as f32); for (c, o) in o.iter_mut().enumerate() { let at = |i: usize, j: usize| v[(j * N + i) * 6 + c + 1]; *o += k * ((at(i, j) * (1.0 - f) + at(i + 1, j) * f) * (1.0 - g) + (at(i, j + 1) * (1.0 - f) + at(i + 1, j + 1) * f) * g); } n += k; } if n > 0.0 { for o in o { *o /= n; } } });
    Some(Parts { v: [0, 1, 2, 3, 4].map(|i| o.iter().map(|c| c[i]).collect()) })
}

// ---------- shapes from the points ----------
pub const EYE: [[usize; 16]; 2] = [[33, 246, 161, 160, 159, 158, 157, 173, 133, 155, 154, 153, 145, 144, 163, 7], [263, 466, 388, 387, 386, 385, 384, 398, 362, 382, 381, 380, 374, 373, 390, 249]];
pub const LIPS: [usize; 20] = [61, 185, 40, 39, 37, 0, 267, 269, 270, 409, 291, 375, 321, 405, 314, 17, 84, 181, 91, 146];
pub const MOUTH: [usize; 20] = [78, 191, 80, 81, 82, 13, 312, 311, 310, 415, 308, 324, 318, 402, 317, 14, 87, 178, 88, 95];
pub const BROWS: [[usize; 10]; 2] = [[70, 63, 105, 66, 107, 55, 65, 52, 53, 46], [300, 293, 334, 296, 336, 285, 295, 282, 283, 276]];
const LIDS: [[usize; 9]; 2] = [[33, 7, 163, 144, 145, 153, 154, 155, 133], [362, 382, 381, 380, 374, 373, 390, 249, 263]];
/// The skin under an eye, where rings are: a band along the lower lid.
pub fn under(f: &Face, eye: usize) -> Vec<[f32; 2]> {
    let l = LIDS[eye].map(|i| f.mesh[i]); let (a, b) = (l[0], l[8]); let (dx, dy) = ((b[0] - a[0]) * f.wide, b[1] - a[1]); let (nx, ny) = (-dy, dx); let put = |p: [f32; 2], k: f32| [p[0] + nx * k / f.wide, p[1] + ny * k]; let bow = |i: usize| (i as f32 / 8.0 * std::f32::consts::PI).sin();
    let mut o: Vec<[f32; 2]> = l.iter().enumerate().map(|(i, p)| put(*p, 0.09 + 0.05 * bow(i))).collect(); o.extend(l.iter().enumerate().rev().map(|(i, p)| put(*p, 0.16 + 0.36 * bow(i)))); o
}
/// Fills a shape with a soft edge; `soft` and `grow` in pixels of the map.
pub fn fill(o: &mut [f32], w: usize, h: usize, pts: &[[f32; 2]], grow: f32, soft: f32) {
    if pts.len() < 3 { return; } let p: Vec<[f32; 2]> = pts.iter().map(|p| [p[0] * w as f32, p[1] * h as f32]).collect(); let m = grow.max(0.0) + soft + 1.0; let lim = |k: usize, f: fn(f32, f32) -> f32, a: f32| p.iter().map(|q| q[k]).fold(a, f);
    let (x0, x1, y0, y1) = ((lim(0, f32::min, f32::MAX) - m).max(0.0) as usize, ((lim(0, f32::max, f32::MIN) + m).max(0.0) as usize + 1).min(w), (lim(1, f32::min, f32::MAX) - m).max(0.0) as usize, ((lim(1, f32::max, f32::MIN) + m).max(0.0) as usize + 1).min(h));
    for y in y0..y1 { for x in x0..x1 { let (a, b) = (x as f32 + 0.5, y as f32 + 0.5); let mut inside = false; let mut d = f32::MAX; let mut j = p.len() - 1; for i in 0..p.len() { let (u, v) = (p[i], p[j]); if (u[1] > b) != (v[1] > b) && a < (v[0] - u[0]) * (b - u[1]) / (v[1] - u[1]) + u[0] { inside = !inside; } let (ex, ey) = (v[0] - u[0], v[1] - u[1]); let t = (((a - u[0]) * ex + (b - u[1]) * ey) / (ex * ex + ey * ey).max(1e-9)).clamp(0.0, 1.0); d = d.min((a - u[0] - t * ex).hypot(b - u[1] - t * ey)); j = i; } let s = if inside { d } else { -d } + grow; let e = ((s + soft * 0.5) / soft.max(0.01)).clamp(0.0, 1.0); let e = e * e * (3.0 - 2.0 * e); let q = &mut o[y * w + x]; *q = q.max(e); } }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn networks_load() { assert!(mesh_net().is_some() && part_net().is_some()); }
    #[test] fn shapes_are_filled() { let mut o = vec![0f32; 100]; fill(&mut o, 10, 10, &[[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]], 0.0, 0.5); assert_eq!((o[0], o[55]), (0.0, 1.0)); }
}

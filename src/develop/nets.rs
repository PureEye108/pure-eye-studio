//! Three networks for people and pictures: where the joints of a body are (MediaPipe Pose, inside the program), what lies behind an unwanted thing (LaMa, OpenCV Zoo), and a larger picture with more detail (Real-ESRGAN general x4). Licences: Apache-2.0, Apache-2.0, BSD-3.
use super::{portrait::Body, sensor::Level, settings::Spot};
use crate::{decode::Pic, know, people};
use rayon::prelude::*;
use std::{path::Path, sync::{Arc, OnceLock}};

// ---------- the body ----------
/// The small viewer has no editor, so it does not carry this network.
#[cfg(not(feature = "viewer"))] const POSE: &[u8] = include_bytes!("../../assets/pose.onnx");
#[cfg(feature = "viewer")] const POSE: &[u8] = &[];
fn pose_net() -> Option<&'static know::Net> { static M: OnceLock<Option<know::Net>> = OnceLock::new(); M.get_or_init(|| know::load(POSE, [1, 256, 256, 3])).as_ref() }
/// One look: middle, width of the square and turn in pixels. Gives 33 joints, and where to look closer.
fn look(p: &Pic, c: [f32; 2], side: f32, turn: f32) -> Option<(Body, [f32; 2], f32, f32)> {
    let d = people::square(p, c[0], c[1], side, turn); let o = know::run(pose_net()?, [1, 256, 256, 3], &d)?; let v = o.iter().find(|v| v.len() == 195)?; let sure = o.iter().find(|v| v.len() == 1).map(|v| v[0]).unwrap_or(0.0); let sure = if (0.0..=1.0).contains(&sure) { sure } else { 1.0 / (1.0 + (-sure).exp()) }; if sure < 0.5 { return None; }
    let (s, k) = turn.sin_cos(); let f = side / 256.0; let to = |a: &[f32]| { let (u, v) = ((a[0] - 128.0) * f, (a[1] - 128.0) * f); [c[0] + u * k - v * s, c[1] + u * s + v * k] }; let e = |x: f32| 1.0 / (1.0 + (-x).exp()); let b: Body = v.chunks_exact(5).take(33).map(|a| { let q = to(a); ([q[0] / p.w as f32, q[1] / p.h as f32], e(a[3]).min(e(a[4]))) }).collect(); let (m, r) = (to(&v[33 * 5..]), to(&v[34 * 5..])); let (dx, dy) = (r[0] - m[0], r[1] - m[1]); Some((b, m, dx.hypot(dy) * 2.5, dx.atan2(-dy)))
}
/// The bodies of the people whose faces are known; people seen from behind are looked for in the whole picture.
pub fn bodies(p: &Pic, faces: &[people::Face]) -> Vec<Body> {
    let (w, h) = (p.w as f32, p.h as f32); let mut l: Vec<([f32; 2], f32, Option<([f32; 2], f32)>)> = faces.iter().filter(|f| f.b[2] > 0.012).take(12).map(|f| { let k = f.b[3] * h; ([(f.b[0] + f.b[2] / 2.0) * w, f.b[1] * h + k * 3.6], k * 9.0, Some(([(f.b[0] + f.b[2] / 2.0) * w, f.b[1] * h + k / 2.0], k))) }).collect(); if l.is_empty() { l.push(([w / 2.0, h / 2.0], w.max(h) * 1.05, None)); }
    let mut o: Vec<Body> = vec![]; // in a group the network may slip to the neighbour: the nose must lie in this face
    for (c, s, f) in l { let own = |b: &Body| f.is_none_or(|(c, k)| (b[0].0[0] * w - c[0]).hypot(b[0].0[1] * h - c[1]) < k); let Some((mut b, m, r, t)) = look(p, c, s, 0.0) else { continue }; if r > w.max(h) * 0.03 && r < w.max(h) * 4.0 { if let Some(x) = look(p, m, r, t) { if own(&x.0) { b = x.0; } } } if !own(&b) { continue; } let q = b[24].0; if o.iter().all(|x| (x[24].0[0] - q[0]).hypot(x[24].0[1] - q[1]) > 0.02) { o.push(b); } } o
}

// ---------- taking things away ----------
pub const REMOVE: &str = "remove.onnx"; pub const ENLARGE: &str = "enlarge.onnx"; const N: usize = 512;
pub fn can_remove() -> bool { !crate::store::simple() && crate::brain::file(REMOVE).is_some() }
pub fn can_enlarge() -> bool { !crate::store::simple() && crate::brain::file(ENLARGE).is_some() }
/// What the network has painted: a square of 512 pixels for a part of the photo, in the numbers of the sensor.
pub struct Patch { at: [f32; 4], px: Vec<[u16; 3]> }
fn seen(l: &Level, x0: f32, y0: f32, x1: f32, y1: f32) -> [f32; 3] { let (a, b) = ((x0 as usize).min(l.w - 1), (y0 as usize).min(l.h - 1)); let (c, d) = ((x1.ceil() as usize).clamp(a + 1, l.w.max(a + 1)), (y1.ceil() as usize).clamp(b + 1, l.h.max(b + 1))); let mut o = [0f32; 3]; for y in b..d.min(l.h) { for x in a..c.min(l.w) { let p = l.px[y * l.w + x]; for i in 0..3 { o[i] += p[i] as f32; } } } let n = ((c.min(l.w) - a) * (d.min(l.h) - b)).max(1) as f32; o.map(|v| v / n) }
/// Paints what could be behind the marked place. `from`: the photo with everything that was repaired before.
pub fn paint(from: &[Level], s: &Spot) -> Result<Patch, String> {
    let (w, h) = (from[0].w as f32, from[0].h as f32); let r = s.size * w.max(h); /* a little wider than painted, so that no edge of the thing stays */ let b = s.pts.iter().filter(|p| p[0] > -1.0).fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| [b[0].min(p[0] * w), b[1].min(p[1] * h), b[2].max(p[0] * w), b[3].max(p[1] * h)]); if s.pts.is_empty() { return Err("nothing is marked".into()); }
    let (bw, bh) = (b[2] - b[0] + 2.0 * r, b[3] - b[1] + 2.0 * r); let side = (bw.max(bh) * 2.3).max(N as f32); let (sw, sh) = (side.min(w), side.min(h)); let x0 = ((b[0] + b[2]) / 2.0 - sw / 2.0).clamp(0.0, w - sw); let y0 = ((b[1] + b[3]) / 2.0 - sh / 2.0).clamp(0.0, h - sh);
    let mut n = 0; while n + 1 < from.len() && sw.max(sh) / (1 << (n + 1)) as f32 >= N as f32 { n += 1; } let l = &from[n]; let (kx, ky) = (l.w as f32 / w, l.h as f32 / h); let (px, py) = (sw / N as f32, sh / N as f32);
    let v: Vec<[f32; 3]> = (0..N * N).into_par_iter().map(|i| { let (x, y) = ((i % N) as f32, (i / N) as f32); seen(l, (x0 + x * px) * kx, (y0 + y * py) * ky, (x0 + (x + 1.0) * px) * kx, (y0 + (y + 1.0) * py) * ky) }).collect();
    let line: Vec<[f32; 2]> = s.pts.iter().map(|p| [p[0] * w, p[1] * h]).collect(); let m: Vec<f32> = (0..N * N).into_par_iter().map(|i| { let q = [x0 + ((i % N) as f32 + 0.5) * px, y0 + ((i / N) as f32 + 0.5) * py]; (super::repair::far(q, &line) <= r * 1.14 + px.max(py)) as u8 as f32 }).collect();
    // bright enough for the network, whatever the light of the photo was
    // each colour for itself: a strong blue sky has hardly any red in the numbers of the sensor
    let out: Vec<usize> = (0..N * N).filter(|i| m[*i] == 0.0).collect(); if out.len() < N { return Err("too large".into()); } let k = (out.len() as f32 * 0.995) as usize; let white = [0, 1, 2].map(|j| { let mut t: Vec<f32> = out.iter().map(|i| v[*i][j]).collect(); t.select_nth_unstable_by(k, |a, b| a.total_cmp(b)).1.max(64.0) });
    let to = |c: f32, j: usize| (c / white[j]).min(1.0).powf(1.0 / 2.2); let mut d = vec![0f32; 3 * N * N]; for (i, c) in v.iter().enumerate() { for j in 0..3 { d[j * N * N + i] = to(c[j], j); } }
    let put = |f: &(dyn Fn(usize, usize) -> f32 + Sync), white: [f32; 3]| Patch { at: [x0 / w, y0 / h, sw / w, sh / h], px: (0..N * N).map(|i| [0, 1, 2].map(|j| (f(j, i).clamp(0.0, 1.0).powf(2.2) * white[j]).min(65535.0) as u16)).collect() };
    if let Some(c) = calm(&d, &m) { return Ok(put(&|j, i| c[j][i], white)); }
    let o = crate::brain::ask_two(&crate::brain::file(REMOVE).ok_or("remove.onnx is missing")?, (&[1, 3, N, N], d), (&[1, 1, N, N], m)).filter(|o| o.len() == 3 * N * N).ok_or("the network gave no picture")?; Ok(put(&|j, i| o[j * N * N + i] / 255.0, white))
}
/// An even sky or wall around the painted place simply goes on behind it: a soft surface through everything near the border. A branch or a bird that is near does not count. Nothing when the surroundings are not calm; then the network knows better. `d`: three colours, `m`: 1 = painted.
fn calm(d: &[f32], m: &[f32]) -> Option<Vec<Vec<f32>>> {
    let near = super::maps::boxed(m, N, N, 45); let ring: Vec<usize> = (0..N * N).filter(|i| m[*i] == 0.0 && near[*i] > 0.0).step_by(5).collect(); if ring.len() < 400 { return None; }
    let base = |i: usize| { let (x, y) = ((i % N) as f64 / 256.0 - 1.0, (i / N) as f64 / 256.0 - 1.0); [1.0, x, y, x * x, x * y, y * y] }; let mut use_ = vec![true; ring.len()]; let mut c = [[0f64; 6]; 3]; let mut dev = [0f32; 3];
    for turn in 0..5 {
        let mut a = [[0f64; 9]; 6]; for (q, i) in ring.iter().enumerate() { if !use_[q] { continue; } let b = base(*i); for r in 0..6 { for k in 0..6 { a[r][k] += b[r] * b[k]; } for j in 0..3 { a[r][6 + j] += b[r] * d[j * N * N + i] as f64; } } } for (r, row) in a.iter_mut().enumerate() { row[r] += 1e-3; }
        for p in 0..6 { let b = (p..6).max_by(|x, y| a[*x][p].abs().total_cmp(&a[*y][p].abs())).unwrap(); a.swap(p, b); let v = a[p][p]; if v.abs() < 1e-9 { return None; } for k in p..9 { a[p][k] /= v; } for r in 0..6 { if r != p { let f = a[r][p]; for k in p..9 { a[r][k] -= f * a[p][k]; } } } } for j in 0..3 { for k in 0..6 { c[j][k] = a[k][6 + j]; } }
        let off: Vec<[f32; 3]> = ring.iter().map(|i| { let b = base(*i); [0, 1, 2].map(|j| (d[j * N * N + i] - (0..6).map(|k| c[j][k] * b[k]).sum::<f64>() as f32).abs()) }).collect(); dev = [0, 1, 2].map(|j| { let mut v: Vec<f32> = off.iter().map(|o| o[j]).collect(); let n = v.len() / 2; *v.select_nth_unstable_by(n, |a, b| a.total_cmp(b)).1 }); if turn < 4 { for (u, o) in use_.iter_mut().zip(&off) { *u = (0..3).all(|j| o[j] < (dev[j] * 4.0).max(0.006)); } }
    }
    let kept = use_.iter().filter(|u| **u).count() as f32 / use_.len() as f32; if dev.iter().any(|v| *v > 0.011) || kept < 0.72 { return None; }
    Some((0..3).map(|j| (0..N * N).map(|i| { let b = base(i); (0..6).map(|k| c[j][k] * b[k]).sum::<f64>() as f32 }).collect()).collect())
}
impl Patch {
    /// The painted colour at a place of the photo.
    pub fn get(&self, u: f32, v: f32) -> [f32; 3] { let (x, y) = (((u - self.at[0]) / self.at[2] * N as f32 - 0.5).clamp(0.0, N as f32 - 1.001), ((v - self.at[1]) / self.at[3] * N as f32 - 0.5).clamp(0.0, N as f32 - 1.001)); let (i, j) = (x as usize, y as usize); let (f, g) = (x - i as f32, y - j as f32); let (f, g) = (f * f * (3.0 - 2.0 * f), g * g * (3.0 - 2.0 * g)); let k = j * N + i; let q = &self.px; [0, 1, 2].map(|c| { let a = q[k][c] as f32 * (1.0 - f) + q[k + 1][c] as f32 * f; let b = q[k + N][c] as f32 * (1.0 - f) + q[k + N + 1][c] as f32 * f; a + (b - a) * g }) }
    /// Pixels of a photo of this width for one of the network.
    pub fn coarse(&self, w: usize) -> f32 { self.at[2] * w as f32 / N as f32 }
    fn bytes(&self) -> Vec<u8> { let mut o = b"PES1".to_vec(); for a in self.at { o.extend(a.to_le_bytes()); } for p in &self.px { for c in p { o.extend(c.to_le_bytes()); } } o }
    fn read(d: &[u8]) -> Option<Patch> { if d.len() != 20 + N * N * 6 || &d[..4] != b"PES1" { return None; } let at = [0, 1, 2, 3].map(|i| f32::from_le_bytes(d[4 + i * 4..8 + i * 4].try_into().unwrap())); if at.iter().any(|x| !x.is_finite()) || at[2] <= 0.0 || at[3] <= 0.0 { return None; } Some(Patch { at, px: d[20..].chunks_exact(6).map(|c| [0, 1, 2].map(|i| u16::from_le_bytes([c[i * 2], c[i * 2 + 1]]))).collect() }) }
}
fn place(p: &Path, s: &Spot, before: usize) -> std::path::PathBuf { use sha2::Digest; let t = std::fs::metadata(p).map(|m| m.len()).unwrap_or(0); let h = sha2::Sha256::digest(format!("{}|{t}|{before}|{}", p.display(), serde_json::to_string(s).unwrap_or_default())); crate::store::data_dir().join("removed").join(format!("{}.bin", h.iter().take(14).map(|b| format!("{b:02x}")).collect::<String>())) }
/// The painted place from last time, or a new one, which is kept for next time.
pub fn painted(p: &Path, from: &dyn Fn() -> Vec<Level>, s: &Spot, before: usize) -> Result<Arc<Patch>, String> {
    let f = place(p, s, before); if let Some(q) = std::fs::read(&f).ok().and_then(|d| Patch::read(&d)) { return Ok(Arc::new(q)); } let q = paint(&from(), s)?; let d = f.parent().unwrap(); if std::fs::create_dir_all(d).is_ok() { let _ = std::fs::write(&f, q.bytes());
        // the oldest ones go when there are many; they can always be made again
        let mut l: Vec<_> = std::fs::read_dir(d).into_iter().flatten().flatten().filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).filter(|e| e.1.extension().is_some_and(|x| x == "bin")).collect(); if l.len() > 300 { l.sort(); for e in &l[..l.len() - 300] { let _ = std::fs::remove_file(&e.1); } } } Ok(Arc::new(q))
}

// ---------- larger pictures ----------
/// The largest picture that is made, in million pixels: more does not fit into most computers.
pub const MOST: usize = 160;
/// A picture 2 or 4 times as wide and high. `tell` gets the finished share and may say stop.
pub fn enlarge(p: &Pic, times: usize, tell: &mut dyn FnMut(f32) -> bool) -> Result<Pic, String> {
    let (ow, oh) = (p.w * times, p.h * times); if !(times == 2 || times == 4) || p.w < 2 || p.h < 2 { return Err("2 or 4".into()); } if ow * oh > MOST * 1_000_000 { return Err(format!("{} {} x {}", crate::lang::t("The picture would be too large:"), ow, oh)); } let f = crate::brain::file(ENLARGE).ok_or("enlarge.onnx is missing")?;
    const T: usize = 256; const E: usize = 12; const C: usize = T - 2 * E; let (nx, ny) = (p.w.div_ceil(C), p.h.div_ceil(C)); let mut o = Pic::new(ow, oh, [0, 0, 0, 255]); let q = 4 / times;
    for ty in 0..ny { for tx in 0..nx { if !tell((ty * nx + tx) as f32 / (nx * ny) as f32) { return Err("stopped".into()); } let (x0, y0) = (tx * C, ty * C); let mut d = vec![0f32; 3 * T * T]; let edge = |a: isize, n: usize| -> usize { let n = n as isize; let mut a = a; if a < 0 { a = -a; } if a >= n { a = 2 * n - 2 - a; } a.clamp(0, n - 1) as usize };
        for y in 0..T { let sy = edge(y0 as isize + y as isize - E as isize, p.h); for x in 0..T { let sx = edge(x0 as isize + x as isize - E as isize, p.w); let c = p.at(sx, sy); for i in 0..3 { d[(i * T + y) * T + x] = c[i] as f32 / 255.0; } } }
        let r = crate::brain::ask(&f, &[1, 3, T, T], d).filter(|v| v.len() == 3 * T * T * 16).ok_or("the network gave no picture")?; let (cw, ch) = (C.min(p.w - x0) * times, C.min(p.h - y0) * times); let big = T * 4;
        o.px[y0 * times * ow * 4..(y0 * times + ch) * ow * 4].par_chunks_mut(ow * 4).enumerate().for_each(|(y, l)| for x in 0..cw { for i in 0..3 { let mut a = 0.0; for v in 0..q { for u in 0..q { a += r[(i * big + E * 4 + y * q + v) * big + E * 4 + x * q + u]; } } l[(x0 * times + x) * 4 + i] = (a / (q * q) as f32 * 255.0 + 0.5).clamp(0.0, 255.0) as u8; } }); } }
    // see-through places stay see-through
    if p.px.chunks_exact(4).any(|c| c[3] != 255) { let a = p.resized(ow, oh); for (o, a) in o.px.chunks_exact_mut(4).zip(a.px.chunks_exact(4)) { o[3] = a[3]; } } tell(1.0); Ok(o)
}
#[cfg(all(test, not(feature = "viewer")))] mod tests { use super::*;
    #[test] fn the_pose_network_runs() { let p = Pic::new(300, 400, [120, 110, 100, 255]); assert!(pose_net().is_some()); let d = people::square(&p, 150.0, 200.0, 420.0, 0.0); let o = know::run(pose_net().unwrap(), [1, 256, 256, 3], &d).unwrap(); assert!(o.iter().any(|v| v.len() == 195)); assert!(bodies(&p, &[]).is_empty()); }
    #[test] fn a_patch_is_kept_and_read_again() { let p = Patch { at: [0.1, 0.2, 0.3, 0.4], px: (0..N * N).map(|i| [(i % 60000) as u16, 7, 9]).collect() }; let q = Patch::read(&p.bytes()).unwrap(); assert_eq!((q.at, &q.px), (p.at, &p.px)); assert!(Patch::read(b"PES1").is_none()); }
}
#[cfg(test)] mod calm_tests { use super::*;
    #[test] fn the_sky_goes_on_behind_a_painted_place() { let m: Vec<f32> = (0..N * N).map(|i| ((i % N) < 200 && (150..300).contains(&(i / N))) as u8 as f32).collect(); let sky = |i: usize, j: usize| 0.3 + 0.1 * j as f32 + 0.2 * (i % N) as f32 / N as f32 - 0.1 * (i / N) as f32 / N as f32; let mut d = vec![0f32; 3 * N * N]; for j in 0..3 { for i in 0..N * N { d[j * N * N + i] = sky(i, j) + if (i * 7919) % 13 > 6 { 0.004 } else { -0.004 }; } }
        for y in 0..N { for x in 215..230 { for j in 0..3 { d[j * N * N + y * N + x] = 0.05; } } } // a branch near it
        let c = calm(&d, &m).expect("calm"); for i in [200 * N + 5, 220 * N + 100, 290 * N + 190] { for j in 0..3 { assert!((c[j][i] - sky(i, j)).abs() < 0.01, "{i} {j}: {} {}", c[j][i], sky(i, j)); } }
        let wild: Vec<f32> = (0..3 * N * N).map(|i| ((i * 7919) % 97) as f32 / 97.0).collect(); assert!(calm(&wild, &m).is_none()); }
}

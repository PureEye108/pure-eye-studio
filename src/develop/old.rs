//! Old photographs: scratches, creases and dust are found by one network (Microsoft, "Bringing Old Photos Back to Life", MIT) and painted over by another (LaMa); black and white pictures get colours (DDColor tiny, Apache-2.0).
use super::{colour::{app, inv, luma, mul, M3, R2020_XYZ, SRGB_XYZ}, maps::{boxed, sample}, sensor::Level};
use crate::decode::Pic;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::{path::Path, sync::Arc};

#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)] #[serde(default)]
pub struct Old { /// how many of the scratches are taken away: 0 none, 50 the clear ones, 100 also faint ones
    pub scratches: f32, /// how strong the new colours are
    pub colour: f32 }
pub const SCRATCH: &str = "scratches.onnx"; pub const COLOUR: &str = "colours.onnx";
pub fn can_scratch() -> bool { !crate::store::simple() && crate::brain::file(SCRATCH).is_some() && super::nets::can_remove() }
pub fn can_colour() -> bool { !crate::store::simple() && crate::brain::file(COLOUR).is_some() }

/// How sure the network is that there is a scratch (0 to 255).
pub struct Found { w: usize, h: usize, v: Vec<u8> }
pub fn find(p: &Pic) -> Result<Found, String> {
    // it was made for small pictures; larger ones show it finer scratches, but very large ones hide the wide ones
    let long = p.w.max(p.h).clamp(256, 1024) as f32; let k = long / p.w.max(p.h) as f32; let d = |n: usize| ((n as f32 * k / 16.0).round() as usize).max(2) * 16; let (w, h) = (d(p.w), d(p.h)); let q = p.resized(w, h); let f = crate::brain::file(SCRATCH).ok_or("scratches.onnx is missing")?;
    let g: Vec<f32> = q.px.chunks_exact(4).map(|c| (c[0] as f32 * 0.299 + c[1] as f32 * 0.587 + c[2] as f32 * 0.114) / 127.5 - 1.0).collect(); let v = crate::brain::ask(&f, &[1, 1, h, w], g).filter(|v| v.len() == w * h).ok_or("the network gave no picture")?; Ok(Found { w, h, v: v.iter().map(|x| (x.clamp(0.0, 1.0) * 255.0) as u8).collect() })
}
/// The painted places: as large as one of the levels of the photo.
pub struct Mended { w: usize, h: usize, m: Vec<u8>, px: Vec<[u16; 3]> }
const N: usize = 512;
/// Paints over everything that was found. `tell` gets the finished share and may say stop.
pub fn mend(l: &Level, f: &Found, strength: f32, tell: &mut dyn FnMut(f32) -> bool) -> Result<Mended, String> {
    let (w, h) = (l.w, l.h); let low = 255.0 * (0.72 - 0.62 * (strength / 100.0).clamp(0.0, 1.0)); let (fw, fh) = (f.w, f.h);
    // a little wider than found, so that no edge of the scratch stays
    let hit: Vec<f32> = f.v.iter().map(|v| (*v as f32 >= low) as u8 as f32).collect(); let wide: Vec<f32> = { let r = 1 + (fw.max(fh) > 700) as usize; boxed(&hit, fw, fh, r).iter().map(|v| (*v * ((2 * r + 1) * (2 * r + 1)) as f32).min(1.0)).collect() };
    let m: Vec<f32> = (0..w * h).into_par_iter().map(|i| { let v = sample(&wide, fw, fh, ((i % w) as f32 + 0.5) / w as f32, ((i / w) as f32 + 0.5) / h as f32); super::colour::step(0.25, 0.6, v) }).collect();
    let mut px: Vec<[u16; 3]> = l.px.as_ref().clone(); let file = crate::brain::file(super::nets::REMOVE).ok_or("remove.onnx is missing")?; let mut done = vec![false; w * h]; const C: usize = 352; let (nx, ny) = (w.div_ceil(C).max(1), h.div_ceil(C).max(1)); let want: Vec<(usize, usize)> = (0..nx * ny).map(|i| (i % nx * C, i / nx * C)).filter(|(x, y)| (*y..(y + C).min(h)).any(|b| m[b * w + x..b * w + (x + C).min(w)].iter().any(|v| *v > 0.3))).collect(); let all = want.len();
    for (no, (cx, cy)) in want.into_iter().enumerate() { if !tell(no as f32 / all as f32) { return Err("stopped".into()); }
        let e = (N - C) / 2; let edge = |a: isize, n: usize| -> usize { let n = n as isize; let mut a = a; for _ in 0..8 { if a < 0 { a = -a - 1; } else if a >= n { a = 2 * n - 1 - a; } else { break; } } a.clamp(0, n - 1) as usize }; let at = |i: usize| edge((cy + i / N) as isize - e as isize, h) * w + edge((cx + i % N) as isize - e as isize, w);
        let hole: Vec<f32> = (0..N * N).map(|i| { let q = at(i); (m[q] > 0.02 && !done[q]) as u8 as f32 }).collect(); let mut top: Vec<f32> = (0..N * N).filter(|i| hole[*i] == 0.0).map(|i| px[at(i)].iter().copied().max().unwrap() as f32).collect(); if top.len() < 64 { continue; } let k = (top.len() as f32 * 0.995) as usize; let white = top.select_nth_unstable_by(k, |a, b| a.total_cmp(b)).1.max(64.0);
        let mut d = vec![0f32; 3 * N * N]; for i in 0..N * N { let c = px[at(i)]; for j in 0..3 { d[j * N * N + i] = (c[j] as f32 / white).min(1.0).powf(1.0 / 2.2); } } let o = crate::brain::ask_two(&file, (&[1, 3, N, N], d), (&[1, 1, N, N], hole)).filter(|o| o.len() == 3 * N * N).ok_or("the network gave no picture")?;
        for y in cy..(cy + C).min(h) { for x in cx..(cx + C).min(w) { let q = y * w + x; if m[q] > 0.02 { let i = (y - cy + e) * N + x - cx + e; px[q] = [0, 1, 2].map(|j| ((o[j * N * N + i] / 255.0).clamp(0.0, 1.0).powf(2.2) * white).min(65535.0) as u16); done[q] = true; } } } }
    // the grain of the old paper also lies over the painted places
    let g: Vec<f32> = l.px.par_iter().map(|c| (c[1] as f32).sqrt()).collect(); let soft = boxed(&g, w, h, 1); let mut n: Vec<f32> = (0..w * h).step_by((w * h / 20000).max(1)).filter(|i| m[*i] == 0.0).map(|i| (g[i] - soft[i]).abs()).collect(); let grain = if n.len() > 50 { let k = n.len() / 2; *n.select_nth_unstable_by(k, |a, b| a.total_cmp(b)).1 * 1.5 } else { 0.0 };
    px.par_iter_mut().enumerate().for_each(|(i, c)| if m[i] > 0.02 { let e = (super::light::hash((i % w) as i32, (i / w) as i32, 5) + super::light::hash((i % w) as i32, (i / w) as i32, 6) - 1.0) * grain * 1.7; *c = c.map(|v| ((v as f32).sqrt() + e).max(0.0).powi(2).min(65535.0) as u16); });
    tell(1.0); Ok(Mended { w, h, m: m.iter().map(|v| (v * 255.0) as u8).collect(), px })
}
impl Mended {
    pub fn share(&self) -> f32 { self.m.iter().filter(|m| **m > 127).count() as f32 / self.m.len().max(1) as f32 }
    /// The same level of the photo with the painted places.
    pub fn over(&self, l: &Level) -> Level { let mut px = l.px.as_ref().clone(); let (w, h) = (l.w, l.h); let (kx, ky) = (self.w as f32 / w as f32, self.h as f32 / h as f32); let (mw, mh) = (self.w, self.h); px.par_chunks_mut(w).enumerate().for_each(|(y, r)| for (x, o) in r.iter_mut().enumerate() { let (u, v) = (((x as f32 + 0.5) * kx - 0.5).clamp(0.0, mw as f32 - 1.0), ((y as f32 + 0.5) * ky - 0.5).clamp(0.0, mh as f32 - 1.0)); let (i, j) = (u as usize, v as usize); let (f, g) = (u - i as f32, v - j as f32); let (i2, j2) = ((i + 1).min(mw - 1), (j + 1).min(mh - 1)); let p = [j * mw + i, j * mw + i2, j2 * mw + i, j2 * mw + i2]; if p.iter().all(|p| self.m[*p] == 0) { continue; } let q = [(1.0 - f) * (1.0 - g), f * (1.0 - g), (1.0 - f) * g, f * g]; let m = (0..4).map(|k| self.m[p[k]] as f32 * q[k]).sum::<f32>() / 255.0; for c in 0..3 { let n = (0..4).map(|k| self.px[p[k]][c] as f32 * q[k]).sum::<f32>(); o[c] = (o[c] as f32 * (1.0 - m) + n * m) as u16; } }); Level { w, h, px: Arc::new(px) } }
    fn bytes(&self) -> Vec<u8> { let mut o = b"PESO1".to_vec(); for n in [self.w, self.h] { o.extend((n as u32).to_le_bytes()); } for (i, m) in self.m.iter().enumerate() { if *m > 0 { o.extend((i as u32).to_le_bytes()); o.push(*m); for c in self.px[i] { o.extend(c.to_le_bytes()); } } } o }
    fn read(d: &[u8], l: &Level) -> Option<Mended> { if d.len() < 13 || &d[..5] != b"PESO1" || !(d.len() - 13).is_multiple_of(11) { return None; } let n = |i: usize| u32::from_le_bytes(d[i..i + 4].try_into().unwrap()) as usize; let (w, h) = (n(5), n(9)); if (w, h) != (l.w, l.h) { return None; } let (mut m, mut px) = (vec![0u8; w * h], l.px.as_ref().clone()); for c in d[13..].chunks_exact(11) { let i = u32::from_le_bytes(c[..4].try_into().unwrap()) as usize; if i >= w * h { return None; } m[i] = c[4]; px[i] = [0, 1, 2].map(|k| u16::from_le_bytes([c[5 + k * 2], c[6 + k * 2]])); } Some(Mended { w, h, m, px }) }
}
fn place(p: &Path, k: f32) -> std::path::PathBuf { use sha2::Digest; let t = std::fs::metadata(p).map(|m| m.len()).unwrap_or(0); let h = sha2::Sha256::digest(format!("old|{}|{t}|{k}", p.display())); crate::store::data_dir().join("removed").join(format!("{}.bin", h.iter().take(14).map(|b| format!("{b:02x}")).collect::<String>())) }
/// The painted places from last time, or new ones, which are kept for next time.
pub fn mended(p: &Path, l: &Level, pic: &Pic, found: &mut Option<Found>, k: f32, tell: &mut dyn FnMut(f32) -> bool) -> Result<Mended, String> { let f = place(p, k); if let Some(m) = std::fs::read(&f).ok().and_then(|d| Mended::read(&d, l)) { return Ok(m); } if found.is_none() { *found = Some(find(pic)?); } let m = mend(l, found.as_ref().unwrap(), k, tell)?; if std::fs::create_dir_all(f.parent().unwrap()).is_ok() { let _ = std::fs::write(&f, m.bytes()); } Ok(m) }

/// Colours for a picture without them: for every place the colour (linear Rec. 2020, brightness 1) that the network thinks of.
pub fn colours(p: &Pic) -> Result<Vec<[f32; 3]>, String> {
    let f = crate::brain::file(COLOUR).ok_or("colours.onnx is missing")?; let q = p.resized_with(N, N, fast_image_resize::FilterType::Box); let g = |c: &[u8]| c[0] as f32 * 0.299 + c[1] as f32 * 0.587 + c[2] as f32 * 0.114; let mut d = vec![0f32; 3 * N * N]; for (i, c) in q.px.chunks_exact(4).enumerate() { let v = g(c) / 255.0; for k in 0..3 { d[k * N * N + i] = v; } }
    let o = crate::brain::ask(&f, &[1, 3, N, N], d).filter(|o| o.len() == 2 * N * N).ok_or("the network gave no colours")?; let (a, b) = o.split_at(N * N); let to: M3 = mul(&inv(&R2020_XYZ), &SRGB_XYZ); let back: M3 = [[3.2404542, -1.5371385, -0.4985314], [-0.969266, 1.8760108, 0.041556], [0.0556434, -0.2040259, 1.0572252]];
    Ok((0..p.w * p.h).into_par_iter().map(|i| { let (x, y) = (((i % p.w) as f32 + 0.5) / p.w as f32, ((i / p.w) as f32 + 0.5) / p.h as f32); let (a, b) = (sample(a, N, N, x, y), sample(b, N, N, x, y)); let v = super::colour::eotf(g(&p.px[i * 4..]) / 255.0);
        // very dark and very bright places would get colours that are far too strong
        let l = if v > 0.008856 { 116.0 * v.cbrt() - 16.0 } else { 903.3 * v }.clamp(22.0, 93.0); let fy = (l + 16.0) / 116.0; let q = |t: f32| if t > 0.206897 { t * t * t } else { (t - 16.0 / 116.0) / 7.787 }; let c = app(&back, [0.95047 * q(fy + a / 500.0), q(fy), 1.08883 * q(fy - b / 200.0)]).map(|x| x.max(0.001)); let c = app(&to, c).map(|x| x.max(0.0005)); let y = luma(c).max(1e-4); c.map(|x| x / y) }).collect())
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn painted_places_are_kept_and_put_on_every_size() { let l = Level { w: 40, h: 30, px: Arc::new(vec![[100, 200, 300]; 1200]) }; let mut m = Mended { w: 40, h: 30, m: vec![0; 1200], px: l.px.as_ref().clone() }; for y in 10..20 { for x in 10..20 { m.m[y * 40 + x] = 255; m.px[y * 40 + x] = [5000, 6000, 7000]; } } let q = Mended::read(&m.bytes(), &l).unwrap(); assert_eq!((&q.m, &q.px), (&m.m, &m.px)); let big = Level { w: 80, h: 60, px: Arc::new(vec![[100, 200, 300]; 4800]) }; let o = q.over(&big); assert_eq!(o.px[30 * 80 + 30], [5000, 6000, 7000]); assert_eq!(o.px[5 * 80 + 5], [100, 200, 300]); assert!(Mended::read(b"PESO1", &l).is_none()); }
}

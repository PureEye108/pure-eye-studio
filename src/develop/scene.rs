//! Another background behind the subject, and things put into the picture. Both are drawn in the finished picture, in linear light; the photo itself is never changed.
use super::{colour::{app, eotf, luma, mul, step, Space, M3}, maps::{boxed, sample}};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)] #[serde(default)]
pub struct Backdrop { /// number in `KINDS`, 0 = the photo keeps its own
    pub kind: u8, pub colour: [u8; 3], /// own picture
    pub path: String, pub blur: f32, pub light: f32, /// how much the subject takes over light and colour of the new background
    pub fit: f32, /// shadow on the ground below the subject
    pub shadow: f32, pub size: f32, /// middle of an own picture, or height of the floor
    pub at: [f32; 2], pub flip: bool, pub seed: u32, /// the cut runs further outside (+) or inside (-)
    pub edge: f32, /// how much of the old background is taken out of hair and edges
    pub spill: f32 }
impl Default for Backdrop { fn default() -> Self { Backdrop { kind: 0, colour: [255, 255, 255], path: String::new(), blur: 0.0, light: 0.0, fit: 30.0, shadow: 0.0, size: 100.0, at: [0.5, 0.5], flip: false, seed: 1, edge: 0.0, spill: 75.0 } } }
pub const KINDS: [&str; 17] = ["One colour", "Own picture", "Grey studio", "Dark studio", "White room with floor", "Soft colour", "Colour from top to bottom", "Painted canvas", "Blue sky", "Evening sky", "City lights at night", "Garden out of focus", "Autumn out of focus", "Blossoms out of focus", "Wooden table", "Marble table", "Starry night"];
impl Backdrop {
    /// How a background starts, so that it looks right at once.
    pub fn new(kind: u8) -> Backdrop { let d = Backdrop { kind, ..Default::default() }; match kind { 1 => Backdrop { fit: 0.0, ..d }, 3 | 4 => d, 5 => Backdrop { shadow: 60.0, fit: 15.0, ..d }, 6 => Backdrop { colour: [150, 185, 205], ..d }, 7 => Backdrop { colour: [245, 180, 160], ..d }, 8 => Backdrop { colour: [128, 108, 88], ..d }, 15 | 16 => Backdrop { shadow: 75.0, fit: 25.0, ..d }, 11 | 17 => Backdrop { fit: 55.0, ..d }, _ => Backdrop { fit: 45.0, ..d } } }
}
/// A picture of his own that is put into the photo.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)] #[serde(default)]
pub struct Thing { pub path: String, /// middle, in the finished picture
    pub at: [f32; 2], /// width as a part of the width of the finished picture, 0 to 100 and more
    pub size: f32, pub turn: f32, pub k: f32, pub blur: f32, pub light: f32, pub warm: f32, /// light and colour like the place where it stands
    pub fit: f32, pub shadow: f32, pub behind: bool, pub flip: bool, /// only the subject of the picture, without its background
    pub cut: bool }
impl Default for Thing { fn default() -> Self { Thing { path: String::new(), at: [0.5, 0.6], size: 35.0, turn: 0.0, k: 100.0, blur: 0.0, light: 0.0, warm: 0.0, fit: 40.0, shadow: 30.0, behind: false, flip: false, cut: true } } }

pub struct Sheet { pub w: usize, pub h: usize, pub px: Vec<[f32; 3]> }
/// The picture of a thing in several sizes, colours already multiplied with how solid they are.
pub struct Card { pub levels: Vec<(usize, usize, Vec<[u16; 4]>)>, /// average colour of what can be seen
    pub mean: [f32; 3] }
/// Everything that was drawn or opened for these settings.
#[derive(Default)] pub struct Scene { pub back: Option<(Backdrop, u32, Result<Sheet, String>)>, pub cards: Vec<(String, bool, Result<Arc<Card>, String>)> }
impl Scene {
    pub fn prepare(&mut self, b: &Backdrop, l: &[Thing], wide: f32) {
        // only what changes the picture of the background itself
        let key = Backdrop { fit: 0.0, shadow: 0.0, edge: 0.0, spill: 0.0, ..b.clone() }; if b.kind == 0 { self.back = None; } else if self.back.as_ref().is_none_or(|x| x.0 != key || (f32::from_bits(x.1) - wide).abs() > 0.004) { let r = sheet(b, wide); self.back = Some((key, wide.to_bits(), r)); }
        for t in l { if !self.cards.iter().any(|c| c.0 == t.path && c.1 == t.cut) { let r = card(&t.path, t.cut).map(Arc::new); self.cards.push((t.path.clone(), t.cut, r)); } } if self.cards.len() > l.len() + 3 { self.cards.retain(|c| l.iter().any(|t| t.path == c.0 && t.cut == c.1)); }
    }
    pub fn card(&self, t: &Thing) -> Option<Arc<Card>> { self.cards.iter().find(|c| c.0 == t.path && c.1 == t.cut).and_then(|c| c.2.as_ref().ok().cloned()) }
    /// A picture that is not there any more: nobody may export without knowing it.
    pub fn bad(&self, b: &Backdrop, l: &[Thing]) -> Option<String> { if b.kind > 0 { if let Some((_, _, Err(e))) = &self.back { return Some(e.clone()); } } l.iter().find_map(|t| self.cards.iter().find(|c| c.0 == t.path && c.1 == t.cut).and_then(|c| c.2.as_ref().err().cloned())) }
}
fn missing(p: &str, e: String) -> String { crate::store::log(&format!("{p}: {e}")); format!("{} {p}", crate::lang::t("This picture cannot be opened:")) }
fn card(path: &str, cut: bool) -> Result<Card, String> {
    let p = crate::decode::open(std::path::Path::new(path), 2000, false).map_err(|e| missing(path, e))?.pic; if p.w < 2 || p.h < 2 { return Err(missing(path, "empty".into())); } let (w, h) = p.fit(2000, 2000); let p = if (w, h) != (p.w, p.h) && w < p.w { p.resized(w, h) } else { p }; let clear = p.px.chunks_exact(4).any(|c| c[3] < 250);
    // a picture that has see-through places is cut out already
    let m = (cut && !clear).then(|| super::mask::Finder::plain(p.clone(), None).subject()).filter(|m| m.iter().filter(|x| **x > 0.5).count() > m.len() / 400);
    let px: Vec<[f32; 4]> = p.px.par_chunks_exact(4).enumerate().map(|(i, c)| { let a = c[3] as f32 / 255.0 * m.as_ref().map(|m| step(0.12, 0.92, m[i])).unwrap_or(1.0); [eotf(c[0] as f32 / 255.0) * a, eotf(c[1] as f32 / 255.0) * a, eotf(c[2] as f32 / 255.0) * a, a] }).collect();
    // empty borders go, so that the size that is set is the size of the thing
    let (px, p) = if m.is_some() || clear { let mut b = [p.w, p.h, 0, 0]; for (i, c) in px.iter().enumerate() { if c[3] > 0.03 { let (x, y) = (i % p.w, i / p.w); b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)]; } } if b[2] < b[0] + 2 || b[3] < b[1] + 2 { (px, (p.w, p.h)) } else { let q = (b[1]..b[3]).flat_map(|y| px[y * p.w + b[0]..y * p.w + b[2]].to_vec()).collect(); (q, (b[2] - b[0], b[3] - b[1])) } } else { (px, (p.w, p.h)) }; struct Z { w: usize, h: usize } let p = Z { w: p.0, h: p.1 };
    let n = px.iter().map(|c| c[3] as f64).sum::<f64>().max(1.0); let mean = [0, 1, 2].map(|i| (px.iter().map(|c| c[i] as f64).sum::<f64>() / n) as f32);
    let pack = |v: &[[f32; 4]]| v.iter().map(|c| c.map(|x| (x * 65535.0 + 0.5) as u16)).collect::<Vec<_>>(); let mut levels = vec![(p.w, p.h, pack(&px))]; let (mut w, mut h, mut v) = (p.w, p.h, px); while w.max(h) > 12 { let (nw, nh) = (w.div_ceil(2), h.div_ceil(2)); let s: Vec<[f32; 4]> = (0..nw * nh).into_par_iter().map(|i| { let (x, y) = (i % nw * 2, i / nw * 2); let g = |x: usize, y: usize| v[y.min(h - 1) * w + x.min(w - 1)]; let (a, b, c, d) = (g(x, y), g(x + 1, y), g(x, y + 1), g(x + 1, y + 1)); [0, 1, 2, 3].map(|k| (a[k] + b[k] + c[k] + d[k]) / 4.0) }).collect(); levels.push((nw, nh, pack(&s))); (w, h, v) = (nw, nh, s); } Ok(Card { levels, mean })
}
impl Card {
    /// Colour and how solid it is at a place of the picture (0 to 1); `wide`: how many pixels of the largest size one pixel of the result covers.
    fn at(&self, u: f32, v: f32, wide: f32) -> [f32; 4] { let f = wide.max(1.0).log2().min(self.levels.len() as f32 - 1.0); let i = f as usize; let a = self.one(i, u, v); if f - (i as f32) < 0.02 || i + 1 >= self.levels.len() { return a; } let b = self.one(i + 1, u, v); let t = f - i as f32; [0, 1, 2, 3].map(|k| a[k] + (b[k] - a[k]) * t) }
    fn one(&self, i: usize, u: f32, v: f32) -> [f32; 4] { let (w, h, p) = &self.levels[i]; let (x, y) = (u * *w as f32 - 0.5, v * *h as f32 - 0.5); let (a, b) = (x.floor(), y.floor()); let (f, g) = (x - a, y - b); let at = |x: f32, y: f32| { let (x, y) = (x as isize, y as isize); if x < 0 || y < 0 || x >= *w as isize || y >= *h as isize { [0.0; 4] } else { p[y as usize * w + x as usize].map(|q| q as f32 / 65535.0) } }; let (p, q, r, s) = (at(a, b), at(a + 1.0, b), at(a, b + 1.0), at(a + 1.0, b + 1.0)); [0, 1, 2, 3].map(|k| (p[k] * (1.0 - f) + q[k] * f) * (1.0 - g) + (r[k] * (1.0 - f) + s[k] * f) * g) }
}

// ---------- backgrounds ----------
fn hash(x: i32, y: i32, s: u32) -> f32 { super::light::hash(x, y, s) }
fn cloud(x: f32, y: f32, s: u32) -> f32 { super::light::cloud(x, y, s) }
fn lin(c: [u8; 3]) -> [f32; 3] { c.map(|v| eotf(v as f32 / 255.0)) }
fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] { [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t) }
fn sheet(b: &Backdrop, wide: f32) -> Result<Sheet, String> {
    let long = 1600.0; let (w, h) = if wide >= 1.0 { (long as usize, ((long / wide) as usize).max(16)) } else { (((long * wide) as usize).max(16), long as usize) }; let z = (b.size / 100.0).clamp(0.2, 5.0); let s = b.seed; let c = lin(b.colour); let hz = b.at[1] + 0.17; let side = if b.flip { -1.0 } else { 1.0 };
    let mut px: Vec<[f32; 3]> = if b.kind == 2 {
        let p = crate::decode::open(std::path::Path::new(&b.path), 2400, false).map_err(|e| missing(&b.path, e))?.pic; if p.w < 2 || p.h < 2 { return Err(missing(&b.path, "empty".into())); } let k = (w as f32 / p.w as f32).max(h as f32 / p.h as f32) * z.max(1.0); let (nw, nh) = (((p.w as f32 * k).round() as usize).max(w), ((p.h as f32 * k).round() as usize).max(h)); let (nw, nh) = if nw * nh > 60_000_000 { (w, h) } else { (nw, nh) }; let q = p.resized(nw, nh); let (x0, y0) = (((1.0 - b.at[0].clamp(0.0, 1.0)) * (nw - w) as f32) as usize, ((1.0 - b.at[1].clamp(0.0, 1.0)) * (nh - h) as f32) as usize);
        (0..w * h).into_par_iter().map(|i| { let x = if b.flip { w - 1 - i % w } else { i % w }; let p = q.at(x0 + x, y0 + i / w); lin([p[0], p[1], p[2]]) }).collect()
    } else { (0..w * h).into_par_iter().map(|i| {
        let (u, v) = (((i % w) as f32 + 0.5) / w as f32, ((i / w) as f32 + 0.5) / h as f32); let (x, y) = ((u - 0.5) * wide * side, v); let r = (x / wide.max(1.0) * 1.5).hypot((y - 0.42) * 1.25) / z; let fall = step(0.0, 0.95, r);
        let g = |a: f32, b: f32| { let t = eotf(a + (b - a) * fall); [t; 3] };
        // a table or a floor seen from a little above
        let deep = (v - hz) / (1.0 - hz).max(0.05); let (fx, fz) = (x / (0.35 + deep.max(0.0)) * 1.0, 1.0 / (0.35 + deep.max(0.0)));
        match b.kind {
            1 => c, 3 => g(0.80, 0.46), 4 => g(0.34, 0.07),
            5 => { let wall = 0.985 - 0.05 * fall; let floor = 0.90 + 0.085 * step(0.0, 0.9, deep); let t = step(-0.16, 0.16, v - hz); [eotf(wall + (floor - wall) * t); 3] }
            6 => mix(mix(c, [1.0; 3], 0.22), c.map(|x| x * 0.32), fall), 7 => { let t = step(0.0, 1.0, v); let d = [c[2] * 0.75 + c[0] * 0.25, c[0] * 0.35 + c[1] * 0.5, c[1] * 0.5 + c[2] * 0.6]; mix(mix(c, [1.0; 3], 0.3), d, t) }
            8 => { let n = cloud(x * 2.2 / z + 5.0, y * 2.2 / z, s) * 0.65 + cloud(x * 7.0 / z, y * 7.0 / z, s + 9) * 0.35; let e = mix(c.map(|x| x * 0.35), mix(c, [1.0, 0.95, 0.88], 0.25), step(0.2, 0.8, n)); e.map(|q| q * (1.05 - 0.75 * fall)) }
            9 => { let n = cloud(x * 1.7 / z + 2.0, y * 3.4 / z, s); let m = step(0.48, 0.80, n) * (0.35 + 0.65 * step(0.0, 0.55, v)); let sky = mix([0.045, 0.19, 0.56], [0.48, 0.70, 0.90], step(-0.1, 1.05, v)); mix(sky, [0.94, 0.95, 0.97], m * 0.92) }
            10 => { let stops: [(f32, [f32; 3]); 5] = [(0.0, [0.035, 0.05, 0.16]), (0.35, [0.20, 0.10, 0.24]), (0.62, [0.78, 0.25, 0.14]), (0.82, [0.98, 0.52, 0.16]), (1.0, [0.62, 0.26, 0.16])]; let q = stops.windows(2).find(|p| v <= p[1].0).unwrap_or(&stops[3..5]); let e = mix(q[0].1, q[1].1, step(q[0].0, q[1].0, v)); let n = step(0.45, 0.78, cloud(x * 1.1 / z + 1.0, y * 6.5 / z, s)); let hi = mix([0.95, 0.42, 0.22], [0.30, 0.13, 0.25], 1.0 - v); mix(e, hi, n * 0.6) }
            11 => mix([0.006, 0.010, 0.030], [0.035, 0.026, 0.040], v * 0.8 + 0.3 * cloud(x * 2.0, y * 2.0, s)),
            12 | 13 | 14 => { let n = cloud(x * 2.4 / z + 3.0, y * 2.4 / z, s); let q = cloud(x * 1.1 / z, y * 1.3 / z + 4.0, s + 3); let (a, d, e) = match b.kind { 12 => ([0.022, 0.060, 0.016], [0.16, 0.32, 0.05], [0.55, 0.66, 0.24]), 13 => ([0.060, 0.024, 0.010], [0.46, 0.17, 0.025], [0.85, 0.50, 0.12]), _ => ([0.30, 0.15, 0.19], [0.74, 0.42, 0.50], [0.94, 0.80, 0.82]) }; let t = step(0.25, 0.75, n); mix(mix(a, d, t), e, step(0.48, 0.80, q) * (1.0 - v * 0.55) * 0.85) }
            15 | 16 if v < hz => { let n = cloud(x * 1.3 + 1.0, y * 1.5, s + 2); let k = 1.0 - 0.5 * ((x / wide.max(1.0) * 1.5).hypot((v - hz * 0.5) * 1.2)).min(1.0); let a = if b.kind == 15 { mix([0.20, 0.13, 0.085], [0.58, 0.45, 0.33], step(0.25, 0.75, n)) } else { mix([0.36, 0.37, 0.38], [0.74, 0.74, 0.73], step(0.25, 0.75, n)) }; a.map(|q| q * k) }
            15 => { let n = 2.4 / z; let plank = (fx * n).floor(); let t = (fx * n).fract(); let own = hash(plank as i32, 7, s); let long_ = fz * 2.3 + own * 19.0; let grain = cloud(fx * 34.0 / z, long_ * 1.6, s + plank as i32 as u32 % 97) * 0.55 + cloud((fx * 9.0 + cloud(long_, fx * 2.0, s + 3) * 1.6) / z, long_ * 0.7, s + 5) * 0.45; let e = mix([0.115, 0.052, 0.022], [0.44, 0.245, 0.115], step(0.2, 0.8, grain) * 0.8 + own * 0.2); let gap = step(0.0, 0.012 / z, t.min(1.0 - t)); let near = 0.7 + 0.4 * step(0.0, 0.7, deep); e.map(|q| q * (0.25 + 0.75 * gap) * near) }
            16 => { let (p, q) = (fx * 1.7 / z, fz * 2.2 / z); let bend = cloud(p * 1.3, q * 1.3, s) * 2.6; let vein = |k: f32, o: f32, t: f32| { let n = ((p * 0.8 + q * 0.6) * k + bend * k * 0.55 + o).sin().abs(); 1.0 - step(0.0, t, n) }; let m = (vein(2.1, 0.3, 0.055) * 0.55 + vein(4.7, 1.9, 0.045) * 0.28 + vein(1.2, 2.6, 0.16) * 0.16).min(1.0); let e = mix([0.84, 0.83, 0.81], [0.26, 0.27, 0.29], m * (0.35 + 0.65 * cloud(p * 2.0, q * 2.0, s + 8))); e.map(|x| x * (0.82 + 0.2 * step(0.0, 0.8, deep))) }
            _ => { let n = cloud(x * 1.6 / z, (y + x * 0.5) * 2.6 / z, s); let e = mix([0.003, 0.006, 0.022], [0.045, 0.030, 0.085], step(0.35, 0.8, n) * 0.8); mix(e, [0.06, 0.05, 0.07], step(0.6, 1.1, v) * 0.5) }
        } }).collect() };
    // lights out of focus, and stars
    let mut dots = |n: usize, r: [f32; 2], cols: &[[f32; 3]], k: [f32; 2], low: f32, edge: f32, rim: f32| { for (j, c) in cols.iter().enumerate() { let mut m = vec![0f32; w * h]; let d: Vec<_> = (0..n / cols.len()).map(|i| { let q = |o: i32| hash(i as i32 * 7 + o, j as i32 * 13 + 5, s + 77); let rr = long * z * (r[0] + (r[1] - r[0]) * q(3)); ([q(1) * w as f32, (low + (1.0 - low) * q(2)) * h as f32], rr, rr, 0.0, k[0] + (k[1] - k[0]) * q(4)) }).collect(); super::light::discs(&mut m, w, h, &d, edge, rim); px.par_iter_mut().zip(&m).for_each(|(p, m)| for i in 0..3 { p[i] = 1.0 - (1.0 - p[i]) * (1.0 - c[i] * m); }); } };
    match b.kind { 11 => dots(110, [0.008, 0.030], &[[1.0, 0.60, 0.22], [0.95, 0.30, 0.12], [0.35, 0.55, 1.0], [0.95, 0.85, 0.65]], [0.15, 0.75], 0.12, 0.06, 0.3), 12 => dots(60, [0.010, 0.040], &[[0.75, 0.90, 0.40], [0.95, 0.95, 0.70]], [0.08, 0.34], 0.0, 0.08, 0.25), 13 => dots(60, [0.010, 0.040], &[[1.0, 0.72, 0.25], [1.0, 0.45, 0.12]], [0.08, 0.36], 0.0, 0.08, 0.25), 14 => dots(70, [0.012, 0.045], &[[1.0, 0.86, 0.90], [1.0, 0.68, 0.78]], [0.10, 0.42], 0.0, 0.10, 0.2), 17 => { dots(900, [0.0004, 0.0011], &[[1.0, 0.95, 0.9], [0.75, 0.85, 1.0]], [0.1, 1.0], 0.0, 0.6, 0.0); } _ => {} }
    // a wall behind a table is out of focus, and the edge of the table a little
    let soft = match b.kind { 12..=14 => 0.006, 11 => 0.0016, _ => 0.0 } + b.blur / 100.0 * 0.035; let r = (long * soft) as usize; if r > 0 { for c in 0..3 { let v: Vec<f32> = px.iter().map(|p| p[c]).collect(); let v = boxed(&boxed(&boxed(&v, w, h, r), w, h, r), w, h, r); px.par_iter_mut().zip(&v).for_each(|(p, v)| p[c] = *v); } } else if matches!(b.kind, 15 | 16) { let e = (hz * h as f32) as usize; let n = h / 260 + 1; let old = px.clone(); for y in e.saturating_sub(n * 2)..(e + n * 2).min(h) { for x in 0..w { let mut a = [0f32; 3]; for d in 0..=2 * n { let q = old[(y + d).saturating_sub(n).min(h - 1) * w + x]; for i in 0..3 { a[i] += q[i]; } } px[y * w + x] = a.map(|v| v / (2 * n + 1) as f32); } } }
    // brightness, and a trace of grain so that wide soft areas get no steps; one plain colour stays exact
    let k = 2f32.powf(b.light / 100.0 * 2.0); if b.kind > 1 || b.light != 0.0 { let g = if b.kind == 1 { 0.0 } else { 0.010 }; px.par_iter_mut().enumerate().for_each(|(i, p)| { let n = 1.0 + (hash((i % w) as i32, (i / w) as i32, 99) - 0.5) * g * 2.0; *p = p.map(|x| (x * k * n).clamp(0.0, 1.0)); }); } Ok(Sheet { w, h, px })
}

// ---------- putting it together ----------
/// What is worked out once for a picture: the old background where it shines through hair and soft edges, the light for the subject, shadows, and where the things are.
pub struct Under<'a> { w: usize, h: usize, old: Vec<[f32; 3]>, gain: [f32; 3], shade: Vec<f32>, /// along the edge: how near it is, and the colour of the subject further inside
    near: Vec<f32>, fore: Vec<[f32; 3]>, spill: f32, back: Option<&'a Sheet>, edge: f32, set: Vec<Put>, to: Option<M3> }
struct Put { card: Arc<Card>, at: [f32; 2], sin: f32, cos: f32, /// size in parts of the height of the finished picture
    w: f32, h: f32, gain: [f32; 3], k: f32, soft: f32, shade: f32, behind: bool, flip: bool }
/// How much a place belongs to the subject, after moving the cut.
#[inline(always)] fn cut(a: f32, edge: f32) -> f32 { ((a - 0.5) * 1.35 + 0.5 + edge).clamp(0.0, 1.0) }
#[inline(always)] fn sample3(v: &[[f32; 3]], w: usize, h: usize, x: f32, y: f32) -> [f32; 3] { super::pipe::sample3(v, w, h, x, y) }
/// `px`: the finished picture, small, in linear light; `own`: the subject in it.
pub fn under<'a>(sc: &'a Scene, b: &Backdrop, l: &[Thing], w: usize, h: usize, px: &[[f32; 3]], own: &[f32], space: Space) -> Under<'a> {
    let to = (space != Space::Srgb).then(|| mul(&space.from_work(), &super::colour::inv(&Space::Srgb.from_work()))); let wide = w as f32 / h as f32; let back = sc.back.as_ref().filter(|_| b.kind > 0).and_then(|x| x.2.as_ref().ok()); let edge = b.edge / 100.0 * 0.7; let (mut old, mut gain, mut shade, mut near, mut fore) = (vec![], [1.0; 3], vec![], vec![], vec![]); let conv = |c: [f32; 3]| match &to { Some(m) => app(m, c).map(|x| x.max(0.0)), None => c };
    if let Some(bk) = back {
        let a: Vec<f32> = own.iter().map(|a| cut(*a, edge)).collect(); let spread = |wt: &[f32], r0: &[usize]| { let (mut done, mut o) = (vec![false; w * h], vec![[0f32; 3]; w * h]); for r in r0 { let r = (*r).min(w.max(h)); let n = boxed(wt, w, h, r); let c: Vec<Vec<f32>> = (0..3).map(|i| boxed(&px.iter().zip(wt).map(|(p, w)| p[i] * w).collect::<Vec<_>>(), w, h, r)).collect(); for i in 0..w * h { if !done[i] && n[i] > 0.06 { o[i] = [c[0][i] / n[i], c[1][i] / n[i], c[2][i] / n[i]]; done[i] = true; } } if done.iter().all(|d| *d) { break; } } o };
        old = spread(&a.iter().map(|a| (1.0 - a).powi(6)).collect::<Vec<_>>(), &[2, 5, 12, 30, 80, 200]); let r = (w.max(h) / 70).max(1); let deep = boxed(&boxed(&a, w, h, r), w, h, r); near = deep.iter().map(|d| 1.0 - step(0.55, 0.97, *d)).collect(); fore = spread(&a.iter().zip(&deep).map(|(a, d)| a * step(0.86, 0.99, *d)).collect::<Vec<_>>(), &[3, 7, 14, 30, 80, 200]);
        // average light of the subject and of the new surroundings
        let (mut s, mut n) = ([0f64; 3], 0f64); for (p, a) in px.iter().zip(&a) { if *a > 0.9 { for i in 0..3 { s[i] += p[i] as f64; } n += 1.0; } } if n > 30.0 && b.fit > 0.0 { let s = s.map(|x| (x / n) as f32 + 0.01); let m = bk.px.iter().step_by(37).fold([0f64; 4], |m, p| [m[0] + p[0] as f64, m[1] + p[1] as f64, m[2] + p[2] as f64, m[3] + 1.0]); let m = [0, 1, 2].map(|i| (m[i] / m[3]) as f32 + 0.01); let (ys, ym) = (luma(s), luma(m)); let f = b.fit / 100.0; let y = (ym / ys).powf(0.30 * f).clamp(0.55, 1.5); gain = [0, 1, 2].map(|i| y * ((m[i] / ym).powf(0.38 * f)).clamp(0.7, 1.4)); let g = luma(gain).max(0.1); gain = gain.map(|x| x / g * y); }
        if b.shadow > 0.0 { let broad: Vec<usize> = (0..h).map(|y| a[y * w..][..w].iter().filter(|a| **a > 0.5).count()).collect(); let most = broad.iter().copied().max().unwrap_or(0); let base = (0..h).rev().find(|y| broad[*y] > (most / 4).max(w / 120)).unwrap_or(h - 1) as f32; let flat = |k: f32, up: f32, r: f32| { let v: Vec<f32> = (0..w * h).map(|i| { let (x, y) = (i % w, (i / w) as f32); let d = if y > base { (y - base) / k } else { (base - y) / up }; let q = base - d; if q < 0.0 { 0.0 } else { let (q, f) = (q as usize, q.fract()); let g = |y: usize| a[y.min(h - 1) * w + x]; g(q) * (1.0 - f) + g(q + 1) * f } }).collect(); let r = ((w.max(h) as f32 * r) as usize).max(1); boxed(&boxed(&v, w, h, r), w, h, r) }; let (big, near) = (flat(0.10, 0.16, 0.020), flat(0.018, 0.05, 0.004)); let k = b.shadow / 100.0; shade = big.iter().zip(&near).map(|(a, b)| 1.0 - (1.0 - 0.55 * a * k) * (1.0 - 0.6 * b * k)).collect(); }
    }
    let set = l.iter().filter(|t| t.k > 0.0).filter_map(|t| { let card = sc.card(t)?; let (cw, ch) = (card.levels[0].0 as f32, card.levels[0].1 as f32); let tw = t.size / 100.0 * wide; let th = tw * ch / cw; let (sin, cos) = t.turn.to_radians().sin_cos(); let f = t.fit / 100.0; let mut g = [1.0f32; 3];
        if f > 0.0 { let (mut s, mut n) = ([0f32; 3], 0f32); for i in (0..w * h).step_by(3) { let (x, y) = (((i % w) as f32 + 0.5) / w as f32, ((i / w) as f32 + 0.5) / h as f32); if ((x - t.at[0]) * wide / tw.max(0.02)).hypot((y - t.at[1]) / th.max(0.02)) < 0.8 { let p = match back { Some(b) if cut(own[i], edge) < 0.5 => sample3(&b.px, b.w, b.h, x, y), _ => px[i] }; for k in 0..3 { s[k] += p[k]; } n += 1.0; } } if n > 0.0 { let s = s.map(|x| x / n + 0.01); let m = conv(card.mean).map(|x| x + 0.01); let (ys, ym) = (luma(s), luma(m)); let y = (ys / ym).powf(0.5 * f).clamp(0.3, 2.2); g = [0, 1, 2].map(|i| y * ((s[i] / ys) / (m[i] / ym)).powf(0.45 * f).clamp(0.6, 1.6)); } }
        let k = 2f32.powf(t.light / 100.0 * 2.0); let c = super::light::tint(t.warm); let g = [0, 1, 2].map(|i| g[i] * k * (0.5 + 0.5 * c[i]) * if t.warm > 0.0 { 1.0 + 0.1 * t.warm / 100.0 } else { 1.0 }); Some(Put { at: t.at, sin, cos, w: tw.max(1e-4), h: th.max(1e-4), gain: g, k: t.k / 100.0, soft: t.blur / 100.0, shade: t.shadow / 100.0, behind: t.behind, flip: t.flip, card }) }).collect();
    Under { w, h, old, gain, shade, near, fore, spill: b.spill / 100.0, back, edge, set, to }
}
impl Under<'_> {
    /// c: finished colour in linear light at (x, y) of the finished picture; own: subject or not; tall: height of the finished picture in pixels of the result. `none`: here is no photo at all.
    pub fn put(&self, c: [f32; 3], x: f32, y: f32, own: f32, tall: f32, wide: f32, none: bool) -> [f32; 3] {
        let conv = |c: [f32; 3]| match &self.to { Some(m) => app(m, c).map(|x| x.clamp(0.0, 1.0)), None => c }; let mut c = c; let mut a = own;
        if let Some(b) = self.back { a = if none { 0.0 } else { cut(own, self.edge) }; let mut n = conv(sample3(&b.px, b.w, b.h, x, y)); if !self.shade.is_empty() { let s = 1.0 - sample(&self.shade, self.w, self.h, x, y); n = n.map(|v| v * s); }
            if a <= 0.0 { c = n; } else { // what shone through soft edges was the old background: it is taken out and the new one put in
                let o = sample3(&self.old, self.w, self.h, x, y); let e = sample(&self.near, self.w, self.h, x, y) * self.spill * 1.5;
                if e > 0.01 { let grey = |c: [f32; 3]| { let y = c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722; c.map(|x| x - y) }; let (yc, f) = (c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722, sample3(&self.fore, self.w, self.h, x, y)); let yf = (f[0] * 0.2126 + f[1] * 0.7152 + f[2] * 0.0722).max(1e-4); let (gb, gc, gf) = (grey(o), grey(c), grey(f)); let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2]; let (bb, k) = (dot(gb, gb), (yc / yf).min(1.5)); let strong = step(0.10, 0.30, bb.sqrt() / (o[0] * 0.2126 + o[1] * 0.7152 + o[2] * 0.0722 + 0.003)); let t = (dot(gc, gb) - k * dot(gf, gb).max(0.0)) / bb.max(1e-7); /* light clothes with a trace of the same colour are not the old background: it must be as strong in colour, and not much brighter */ let yo = o[0] * 0.2126 + o[1] * 0.7152 + o[2] * 0.0722 + 0.003; let like = step(0.22, 0.62, (dot(gc, gc).sqrt() / (yc + 0.003)) / (bb.sqrt() / yo).max(1e-4)) * (1.0 - step(1.15, 2.0, yc / yo)); a *= 1.0 - step(0.04, 0.85, t) * e.min(1.0) * strong * like; }
                let q = [0, 1, 2].map(|i| (c[i] - (1.0 - a) * o[i]).max(0.0) * self.gain[i] + (1.0 - a) * n[i]); let t = step(0.01, 0.35, a); c = [0, 1, 2].map(|i| (n[i] + (q[i] - n[i]) * t).clamp(0.0, 1.0)); } }
        for t in &self.set { let m = if t.behind { 1.0 - a } else { 1.0 }; if m <= 0.0 { continue; } let (dx, dy) = ((x - t.at[0]) * wide, y - t.at[1]); let to = |dx: f32, dy: f32| { let (p, q) = ((dx * t.cos + dy * t.sin) / t.w, (-dx * t.sin + dy * t.cos) / t.h); (if t.flip { 0.5 - p } else { p + 0.5 }, q + 0.5) }; let big = t.card.levels[0].0 as f32; let px = big / (t.w * tall);
            if t.shade > 0.0 { let (u, v) = to(dx, dy - t.h * 0.035); if (-0.2..1.2).contains(&u) && (-0.2..1.2).contains(&v) { let s = t.card.at(u, v, (big * 0.045).max(px))[3] * t.shade * t.k * m * 0.75; c = c.map(|x| x * (1.0 - s)); } }
            let (u, v) = to(dx, dy); if !(-0.15..1.15).contains(&u) || !(-0.15..1.15).contains(&v) { continue; } let e = t.card.at(u, v, px.max(big * 0.06 * t.soft)); if e[3] <= 0.0 { continue; } let f = t.k * m; let q = conv([e[0], e[1], e[2]]); let e3 = e[3]; for i in 0..3 { let g = (q[i] / e3.max(1e-4) * t.gain[i]).clamp(0.0, 1.0); c[i] = c[i] * (1.0 - e3 * f) + g * e3 * f; } }
        c
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn every_background_is_a_picture_of_its_own() { let mut seen = std::collections::HashSet::new(); for k in (1..=17u8).filter(|k| *k != 2) { let s = sheet(&Backdrop::new(k), 1.5).unwrap(); assert_eq!((s.w, s.h), (1600, 1066)); assert!(s.px.iter().flatten().all(|x| x.is_finite() && (0.0..=1.0).contains(x)), "{k}"); let m = s.px.iter().step_by(101).fold(0f64, |a, p| a + (p[0] * 1.3 + p[1] * 2.1 + p[2]) as f64); assert!(seen.insert((m * 10.0) as i64), "{k}"); } assert!(sheet(&Backdrop { path: "/no/where.jpg".into(), ..Backdrop::new(2) }, 1.0).is_err()); }
    #[test] fn a_new_background_reaches_everything_but_the_subject() { let (w, h) = (60, 40); let px = vec![[0.2, 0.3, 0.1]; w * h]; let own: Vec<f32> = (0..w * h).map(|i| if (20..40).contains(&(i % w)) { 1.0 } else { 0.0 }).collect(); let b = Backdrop { colour: [255, 0, 0], ..Backdrop::new(1) }; let mut s = Scene::default(); s.prepare(&b, &[], 1.5); let u = under(&s, &b, &[], w, h, &px, &own, Space::Srgb); assert_eq!(u.put([0.2, 0.3, 0.1], 0.05, 0.5, 0.0, 400.0, 1.5, false), [1.0, 0.0, 0.0]); let c = u.put([0.2, 0.3, 0.1], 0.5, 0.5, 1.0, 400.0, 1.5, false); assert!((c[1] - 0.3).abs() < 1e-4, "{c:?}"); }
    #[test] fn a_thing_lies_where_it_was_put() { let f = std::env::temp_dir().join(format!("pes-thing-{}.png", std::process::id())); let p = crate::decode::Pic::new(40, 20, [0, 255, 0, 255]); std::fs::write(&f, crate::save::png(&p).unwrap()).unwrap(); let t = Thing { path: f.display().to_string(), at: [0.5, 0.5], size: 50.0, fit: 0.0, shadow: 0.0, cut: false, ..Default::default() }; let mut s = Scene::default(); let b = Backdrop::default(); s.prepare(&b, std::slice::from_ref(&t), 1.0); let px = vec![[0.5; 3]; 100]; let own = vec![0.0; 100]; let u = under(&s, &b, &[t], 10, 10, &px, &own, Space::Srgb); let c = u.put([0.5; 3], 0.5, 0.5, 0.0, 200.0, 1.0, false); assert!(c[0] < 0.01 && c[1] > 0.99, "{c:?}"); assert_eq!(u.put([0.5; 3], 0.5, 0.8, 0.0, 200.0, 1.0, false), [0.5; 3]); let _ = std::fs::remove_file(f); }
}

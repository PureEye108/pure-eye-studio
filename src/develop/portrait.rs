//! People: skin of one face or of all, wrinkles, make-up, clothes, and the shape of face and body.
//! Everything is worked out from the points of the face (MediaPipe Face Landmarker) and of the body (MediaPipe Pose, both Apache-2.0) and is only numbers beside the photo.
use super::{colour::{self, app, luma, mul, step}, mask::Finder, maps::{boxed, sample}, sensor::{Level, ONE}};
use crate::people::{self, Face};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)] #[serde(default)]
pub struct Make { /// number in the list of looks, 0 = put together by hand
    pub look: u8, pub amount: f32, pub lips: [u8; 3], pub lips_k: f32, pub blush: [u8; 3], pub blush_k: f32, pub lid: [u8; 3], pub lid_k: f32, pub liner: f32, /// the line goes out at the corner of the eye
    pub wing: f32, pub lashes: f32, pub brows: f32, pub contour: f32, pub shine: f32, pub freckles: f32 }
impl Default for Make { fn default() -> Self { Make { look: 0, amount: 100.0, lips: [190, 50, 70], lips_k: 0.0, blush: [225, 110, 110], blush_k: 0.0, lid: [150, 105, 80], lid_k: 0.0, liner: 0.0, wing: 0.0, lashes: 0.0, brows: 0.0, contour: 0.0, shine: 0.0, freckles: 0.0 } } }
impl Make { pub fn on(&self) -> bool { self.amount > 0.0 && [self.lips_k, self.blush_k, self.lid_k, self.liner, self.lashes, self.brows, self.contour, self.shine, self.freckles].iter().any(|x| *x > 0.0) } }

/// What can be set for one face. All from 0 to 100, shapes from -100 to 100.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)] #[serde(default)]
pub struct FaceSet { pub spots: f32, pub lines: f32, pub rings: f32, pub smooth: f32, pub slim: f32, pub jaw: f32, pub chin: f32, pub forehead: f32, pub eyes: f32, pub nose: f32, pub mouth: f32, pub smile: f32, pub head: f32, pub make: Make }
impl FaceSet { fn shapes(&self) -> [f32; 9] { [self.slim, self.jaw, self.chin, self.forehead, self.eyes, self.nose, self.mouth, self.smile, self.head] } }
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)] pub enum PushKind { Move, Bigger, Smaller, Back }
/// One stroke of the push brush, in parts of the photo.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)] pub struct Push { pub kind: PushKind, pub pts: Vec<[f32; 2]>, pub size: f32, pub k: f32 }
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)] #[serde(default)]
pub struct Portrait { /// for every face without settings of its own
    pub all: FaceSet, /// a face (its middle in parts of the photo) with its own settings
    pub each: Vec<([f32; 2], FaceSet)>, /// lines and marks on the skin of the body; folds of the clothes
    pub marks: f32, pub folds: f32, pub waist: f32, pub hips: f32, pub legs: f32, pub shoulders: f32, pub push: Vec<Push> }
impl Portrait {
    /// The settings that count for a face.
    pub fn of(&self, f: &Face) -> &FaceSet { let c = middle(f); self.each.iter().map(|e| (((e.0[0] - c[0]) / f.b[2].max(1e-4)).hypot((e.0[1] - c[1]) / f.b[3].max(1e-4)), &e.1)).filter(|e| e.0 < 0.6).min_by(|a, b| a.0.total_cmp(&b.0)).map(|e| e.1).unwrap_or(&self.all) }
    /// For other photos: what belongs to single faces and to this picture only stays behind.
    pub fn general(&self) -> Portrait { Portrait { each: vec![], push: vec![], ..self.clone() } }
    fn sets(&self) -> impl Iterator<Item = &FaceSet> { std::iter::once(&self.all).chain(self.each.iter().map(|e| &e.1)) }
    pub fn touches(&self) -> bool { self.marks > 0.0 || self.folds > 0.0 || self.sets().any(|s| s.spots > 0.0 || s.lines > 0.0 || s.rings > 0.0 || s.smooth > 0.0) }
    pub fn paints(&self) -> bool { self.sets().any(|s| s.make.on()) }
    pub fn bends(&self) -> bool { !self.push.is_empty() || self.bends_body() || self.sets().any(|s| s.shapes().iter().any(|x| *x != 0.0)) }
    /// Only what counts for skin and clothes (0), make-up (1) or shape (2), to see whether that has changed.
    pub fn only(&self, what: u8) -> Portrait { let f = |s: &FaceSet| match what { 0 => FaceSet { spots: s.spots, lines: s.lines, rings: s.rings, smooth: s.smooth, ..Default::default() }, 1 => FaceSet { make: s.make.clone(), ..Default::default() }, _ => FaceSet { spots: 0.0, lines: 0.0, rings: 0.0, smooth: 0.0, make: Make::default(), ..s.clone() } }; let mut p = Portrait { all: f(&self.all), each: self.each.iter().map(|e| (e.0, f(&e.1))).collect(), ..Default::default() }; if what == 0 { p.marks = self.marks; p.folds = self.folds; } if what == 2 { p.waist = self.waist; p.hips = self.hips; p.legs = self.legs; p.shoulders = self.shoulders; p.push = self.push.clone(); } p }
    pub fn bends_body(&self) -> bool { self.waist != 0.0 || self.hips != 0.0 || self.legs != 0.0 || self.shoulders != 0.0 }
}
pub fn middle(f: &Face) -> [f32; 2] { [f.b[0] + f.b[2] / 2.0, f.b[1] + f.b[3] / 2.0] }

// ---------- skin and clothes ----------
/// What must be added to the light (log2) so that thin dark lines or folds disappear: everything whose size lies between `lo` and `hi` (pixels of the map). `light`: how much of bright lines goes too; `lim`: larger differences are edges and change no more than this.
fn band(y: &[f32], m: &[f32], w: usize, h: usize, lo: usize, hi: usize, light: f32, lim: f32) -> Vec<f32> {
    let mean = |v: &[f32], n: &[f32], r: usize| { let t: Vec<f32> = v.par_iter().zip(n).map(|(a, b)| a * b).collect(); let (a, k) = (boxed(&t, w, h, r), boxed(n, w, h, r)); a.par_iter().zip(&k).zip(v).map(|((a, k), y)| if *k > 0.02 { a / k } else { *y }).collect::<Vec<f32>>() };
    // the dark places found first do not pull their surroundings along
    let far = mean(y, m, hi); let n: Vec<f32> = m.par_iter().zip(y).zip(&far).map(|((m, y), f)| m * (1.0 - step(0.1, 0.4, f - y))).collect(); let far = mean(&mean(y, &n, hi), m, hi / 2); let near = if lo > 0 { mean(y, m, lo) } else { y.to_vec() };
    let deep = boxed(m, w, h, (hi / 2).max(1)); far.par_iter().zip(&near).zip(m).zip(&deep).map(|(((f, n), m), k)| { let m = m * step(0.45, 0.92, *k); let d = f - n; let d = if d > 0.0 { d } else { d * light }; lim * (d / lim).tanh() * m }).collect()
}
/// The parts of this work that take time; they are kept while the strengths change.
#[derive(Default)] pub struct Kept { spots: Option<Vec<[f32; 3]>>, lines: Option<Vec<f32>>, folds: Option<Vec<f32>>, marks: Option<Vec<f32>>, rings: Option<Vec<[f32; 3]>> }
/// All of it together: what is added to the light of every place of the map (log2 for each colour of the sensor), and how much the skin is smoothed there.
pub fn touch(p: &Portrait, l: &Level, f: &Finder, w: usize, h: usize, k: &mut Kept) -> (Vec<[f32; 3]>, Vec<f32>) {
    let faces = f.faces(); let size = f.face_size(); let mut o = vec![[0f32; 3]; w * h]; if l.w * l.h != w * h { return (o, vec![0.0; w * h]); }
    let lum = || -> Vec<f32> { l.px.par_iter().map(|p| ((p[0] as f32 + 2.0 * p[1] as f32 + p[2] as f32) / (4.0 * ONE)).max(1e-5).log2()).collect() };
    // which strength counts where: every face has its own circle, the rest has the common one
    let share = |g: &(dyn Fn(&FaceSet) -> f32 + Sync), base: f32| -> Vec<f32> { let l: Vec<([f32; 4], f32)> = faces.iter().map(|f| (f.b, g(p.of(f)))).collect(); (0..w * h).into_par_iter().map(|i| { let (x, y) = (((i % w) as f32 + 0.5) / w as f32, ((i / w) as f32 + 0.5) / h as f32); let (mut a, mut n) = (base * 0.02, 0.02); for (b, v) in &l { let d = ((x - b[0] - b[2] / 2.0) / (b[2] * 0.85)).hypot((y - b[1] - b[3] / 2.0) / (b[3] * 0.85)); if d < 1.0 { let e = (1.0 - d * d).powi(2); a += v * e; n += e; } } a / n / 100.0 }).collect() };
    let any = |g: &dyn Fn(&FaceSet) -> f32| p.sets().any(|s| g(s) > 0.0);
    // where two of them do the same thing it is done once
    let join = |a: f32, b: f32| if a * b > 0.0 { if a.abs() > b.abs() { a } else { b } } else { a + b };
    if any(&|s| s.spots) { let e = k.spots.get_or_insert_with(|| super::skin::even(l, &f.skin(), size)); let a = share(&|s| s.spots, p.all.spots); o.par_iter_mut().zip(e.par_iter()).zip(&a).for_each(|((o, e), a)| for c in 0..3 { o[c] += e[c] * a; }); }
    if any(&|s| s.lines) { let e = k.lines.get_or_insert_with(|| { let m = f.wrinkle_skin(); band(&lum(), &m, w, h, ((size * 0.0035) as usize).max(0), ((size * 0.03) as usize).max(3), 0.3, 0.45) }); let a = share(&|s| s.lines, p.all.lines); o.par_iter_mut().zip(e.par_iter()).zip(&a).for_each(|((o, e), a)| for (c, k) in o.iter_mut().zip([0.9, 1.0, 1.1]) { *c = join(*c, e * a * k); }); }
    if any(&|s| s.rings) { let e = k.rings.get_or_insert_with(|| rings(l, f, w, h, size)); let a = share(&|s| s.rings, p.all.rings); o.par_iter_mut().zip(e.par_iter()).zip(&a).for_each(|((o, e), a)| for c in 0..3 { o[c] = join(o[c], e[c] * a); }); }
    if p.marks > 0.0 { let e = k.marks.get_or_insert_with(|| band(&lum(), &f.body_skin(), w, h, ((size * 0.004) as usize).max(0), ((size * 0.07) as usize).max(4), 1.0, 0.5)); let a = p.marks / 100.0; o.par_iter_mut().zip(e.par_iter()).for_each(|(o, e)| for c in o { *c = join(*c, e * a); }); }
    if p.folds > 0.0 { let e = k.folds.get_or_insert_with(|| folds(l, f, w, h, size, &lum())); let a = p.folds / 100.0; o.par_iter_mut().zip(e.par_iter()).for_each(|(o, e)| for c in o { *c += e * a; }); }
    let s = if any(&|s| s.smooth) { let a = share(&|s| s.smooth, p.all.smooth); let m = f.skin(); a.par_iter().zip(m.par_iter()).map(|(a, m)| a * m * 100.0).collect() } else { vec![] };
    (o, s)
}
/// Folds are changes of the light only. Where the colour changes too it is a pattern, and that stays.
fn folds(l: &Level, f: &Finder, w: usize, h: usize, size: f32, y: &[f32]) -> Vec<f32> {
    let m = f.clothes(); let r = ((size * 0.05) as usize).max(3); let hue: Vec<Vec<f32>> = [0usize, 2].iter().map(|c| l.px.par_iter().map(|p| ((p[*c] as f32 + 64.0) / (p[1] as f32 + 64.0)).log2()).collect()).collect(); let rough: Vec<Vec<f32>> = hue.iter().map(|v| { let a = boxed(v, w, h, 1); let b = boxed(v, w, h, r); a.par_iter().zip(&b).map(|(a, b)| (a - b).abs()).collect() }).collect(); let rough: Vec<f32> = rough[0].par_iter().zip(&rough[1]).map(|(a, b)| a.max(*b)).collect(); let rough = boxed(&rough, w, h, r);
    let m: Vec<f32> = m.par_iter().zip(&rough).map(|(m, r)| m * (1.0 - step(0.07, 0.2, *r))).collect(); let (a, b) = (band(y, &m, w, h, ((size * 0.008) as usize).max(1), ((size * 0.09) as usize).max(4), 0.9, 0.9), band(y, &m, w, h, ((size * 0.05) as usize).max(2), ((size * 0.3) as usize).max(8), 0.9, 0.9)); a.par_iter().zip(&b).map(|(a, b)| (a * 0.75 + b * 0.55).clamp(-0.8, 0.8)).collect()
}
/// Rings under the eyes: the band under every eye gets the light and colour of the cheek below it.
fn rings(l: &Level, f: &Finder, w: usize, h: usize, size: f32) -> Vec<[f32; 3]> {
    let mut o = vec![[0f32; 3]; w * h]; let r = ((size * 0.02) as usize).max(1); let skin = f.skin();
    for a in f.faces().iter().filter(|a| !a.mesh.is_empty() && a.turned() < 0.88) { let s = a.b[2] * w as f32; for e in 0..2 {
        let mut m = vec![0f32; w * h]; people::fill(&mut m, w, h, &people::under(a, e), s * 0.01, s * 0.07); let cheek = a.mesh[[50, 280][e]]; let (cx, cy, q) = (cheek[0] * w as f32, cheek[1] * h as f32, s * 0.055); let mean = |g: &dyn Fn(usize, usize) -> f32| { let mut t = [0f64; 4]; let (x0, x1, y0, y1) = ((cx - s * 0.4).max(0.0) as usize, ((cx + s * 0.4) as usize).min(w), (cy - s * 0.5).max(0.0) as usize, ((cy + s * 0.3) as usize).min(h)); for y in y0..y1 { for x in x0..x1 { let k = (g(x, y) * skin[y * w + x]) as f64; if k > 0.0 { let p = l.px[y * w + x]; for c in 0..3 { t[c] += (p[c] as f64 / ONE as f64).max(1e-5).log2() * k; } t[3] += k; } } } (t[3] > 3.0).then(|| [0, 1, 2].map(|c| (t[c] / t[3]) as f32)) };
        let Some(to) = mean(&|x, y| (1.0 - ((x as f32 - cx).hypot(y as f32 - cy) / q)).max(0.0)) else { continue };
        // the soft shadow is taken away, not the fine skin on it
        for c in 0..3 { let v: Vec<f32> = l.px.par_iter().map(|p| (p[c] as f32 / ONE).max(1e-5).log2()).collect(); let v = boxed(&v, w, h, r); for i in 0..w * h { if m[i] > 0.0 { let d = (to[c] - v[i]).clamp(-0.1, 0.8) * 0.75 * m[i] * (0.25 + 0.75 * skin[i]); if d.abs() > o[i][c].abs() { o[i][c] = d; } } } } } } o
}

// ---------- make-up ----------
/// The painted part around one face: factors for the light (log2, linear Rec. 2020), finer than the maps.
pub struct Paint { pub at: [f32; 4], pub w: usize, pub h: usize, pub px: Vec<[f32; 3]> }
impl Paint { #[inline(always)] pub fn get(&self, u: f32, v: f32) -> Option<[f32; 3]> { let b = self.at; if u <= b[0] || v <= b[1] || u >= b[2] || v >= b[3] { return None; } let (x, y) = (((u - b[0]) / (b[2] - b[0]) * self.w as f32 - 0.5).clamp(0.0, self.w as f32 - 1.001), ((v - b[1]) / (b[3] - b[1]) * self.h as f32 - 0.5).clamp(0.0, self.h as f32 - 1.001)); let (i, j) = (x as usize, y as usize); let (f, g) = (x - i as f32, y - j as f32); let k = j * self.w + i; let q = &self.px; Some([0, 1, 2].map(|c| { let a = q[k][c] + (q[k + 1][c] - q[k][c]) * f; let b = q[k + self.w][c] + (q[k + self.w + 1][c] - q[k + self.w][c]) * f; a + (b - a) * g })) } }
fn light(c: [u8; 3]) -> [f32; 3] { let to = mul(&colour::inv(&colour::R2020_XYZ), &colour::SRGB_XYZ); app(&to, c.map(|v| colour::eotf(v as f32 / 255.0))).map(|x| x.max(1e-4)) }
/// A colour that only takes light away, like powder on the skin.
fn powder(c: [u8; 3]) -> [f32; 3] { let l = light(c); let m = l[0].max(l[1]).max(l[2]); let m = m.max(0.42); l.map(|x| (x / m).log2().max(-4.0)) }
const UPPER: [[usize; 9]; 2] = [[33, 246, 161, 160, 159, 158, 157, 173, 133], [263, 466, 388, 387, 386, 385, 384, 398, 362]]; const LOWER: [[usize; 9]; 2] = [[33, 7, 163, 144, 145, 153, 154, 155, 133], [263, 249, 390, 373, 374, 380, 381, 382, 362]];
struct Board<'a> { w: usize, h: usize, px: &'a mut Vec<[f32; 3]> }
impl Board<'_> {
    fn add(&mut self, m: &[f32], c: [f32; 3], k: f32) { if k == 0.0 { return; } self.px.par_iter_mut().zip(m).for_each(|(o, m)| if *m > 0.0 { for i in 0..3 { o[i] += c[i] * m * k; } }); }
    /// A line of changing width; points and widths in pixels of the board.
    fn line(m: &mut [f32], w: usize, h: usize, p: &[[f32; 3]]) { for s in p.windows(2) { let (a, b) = (s[0], s[1]); let r = a[2].max(b[2]) + 1.5; let (dx, dy) = (b[0] - a[0], b[1] - a[1]); let n = (dx * dx + dy * dy).max(1e-6); for y in (a[1].min(b[1]) - r).max(0.0) as usize..((a[1].max(b[1]) + r).max(0.0) as usize + 1).min(h) { for x in (a[0].min(b[0]) - r).max(0.0) as usize..((a[0].max(b[0]) + r).max(0.0) as usize + 1).min(w) { let (u, v) = (x as f32 + 0.5 - a[0], y as f32 + 0.5 - a[1]); let t = ((u * dx + v * dy) / n).clamp(0.0, 1.0); let d = (u - t * dx).hypot(v - t * dy); let q = a[2] + (b[2] - a[2]) * t; let e = (q + 0.5 - d).clamp(0.0, 1.0) * (q * 2.0).min(1.0); let o = &mut m[y * w + x]; *o = o.max(e); } } } }
    fn cloud(m: &mut [f32], w: usize, h: usize, c: [f32; 2], rx: f32, ry: f32, turn: f32, k: f32) { let (s, q) = turn.sin_cos(); let r = rx.max(ry) * 2.2; for y in (c[1] - r).max(0.0) as usize..((c[1] + r).max(0.0) as usize).min(h) { for x in (c[0] - r).max(0.0) as usize..((c[0] + r).max(0.0) as usize).min(w) { let (u, v) = (x as f32 + 0.5 - c[0], y as f32 + 0.5 - c[1]); let (a, b) = ((u * q + v * s) / rx, (-u * s + v * q) / ry); let e = (-(a * a + b * b) * 1.3).exp() * k; let o = &mut m[y * w + x]; *o = o.max(e); } } }
}
/// `pw`, `ph`: size of the photo in pixels.
pub fn paint(p: &Portrait, f: &Finder, pw: usize, ph: usize) -> Vec<Paint> {
    f.faces().iter().filter(|a| !a.mesh.is_empty() && a.turned() < 0.93 && p.of(a).make.on()).map(|a| one(&p.of(a).make, a, f, pw, ph)).collect()
}
fn one(k: &Make, a: &Face, f: &Finder, pw: usize, ph: usize) -> Paint {
    let (mut b, m) = ([f32::MAX, f32::MAX, f32::MIN, f32::MIN], &a.mesh); for q in m { b = [b[0].min(q[0]), b[1].min(q[1]), b[2].max(q[0]), b[3].max(q[1])]; } let (mx, my) = ((b[2] - b[0]) * 0.12, (b[3] - b[1]) * 0.08); let at = [b[0] - mx, b[1] - my, b[2] + mx, b[3] + my];
    let (fw, fh) = ((at[2] - at[0]) * pw as f32, (at[3] - at[1]) * ph as f32); let z = (1500.0 / fw.max(fh)).min(1.6); let (w, h) = (((fw * z) as usize).max(16), ((fh * z) as usize).max(16)); let mut px = vec![[0f32; 3]; w * h];
    let q: Vec<[f32; 2]> = m.iter().map(|q| [(q[0] - at[0]) / (at[2] - at[0]), (q[1] - at[1]) / (at[3] - at[1])]).collect(); let s = ((q[234][0] - q[454][0]) * w as f32).hypot((q[234][1] - q[454][1]) * h as f32).max(8.0); let pt = |i: usize| [q[i][0] * w as f32, q[i][1] * h as f32]; let g = k.amount / 100.0;
    // hair, hands and glasses in front of the face stay as they are
    let place = |i: usize| (at[0] + ((i % w) as f32 + 0.5) / w as f32 * (at[2] - at[0]), at[1] + ((i / w) as f32 + 0.5) / h as f32 * (at[3] - at[1])); let (fm, worn) = (f.face_skin(), f.worn()); let (mw, mh) = f.size(); let look = |v: &[f32], i: usize| { let (u, t) = place(i); if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&t) { 0.0 } else { sample(v, mw, mh, u, t) } };
    let skin: Vec<f32> = (0..w * h).into_par_iter().map(|i| step(0.25, 0.7, look(&fm, i)) * (1.0 - look(&worn, i))).collect(); let free: Vec<f32> = (0..w * h).into_par_iter().map(|i| 1.0 - look(&worn, i)).collect();
    let up = { let (a, b) = (pt(152), pt(10)); let (x, y) = (b[0] - a[0], b[1] - a[1]); let n = x.hypot(y).max(1.0); [x / n, y / n] }; let side = [-up[1], up[0]]; let go = |p: [f32; 2], r: f32, u: f32| [p[0] + side[0] * r * s + up[0] * u * s, p[1] + side[1] * r * s + up[1] * u * s]; let tilt = side[1].atan2(side[0]);
    let clear = || vec![0f32; w * h]; let poly = |v: &[[f32; 2]]| -> Vec<[f32; 2]> { v.iter().map(|p| [p[0] / w as f32, p[1] / h as f32]).collect() }; let mut board = Board { w, h, px: &mut px }; let times = |m: &mut Vec<f32>, k: &[f32]| m.par_iter_mut().zip(k).for_each(|(m, k)| *m *= k);
    // eyes stay free of everything
    let mut eyes = clear(); for e in &people::EYE { people::fill(&mut eyes, w, h, &e.map(|i| q[i]), 0.0, s * 0.008); } let not: Vec<f32> = eyes.iter().map(|x| 1.0 - x).collect();
    if k.lips_k > 0.0 {
        let mut l = clear(); people::fill(&mut l, w, h, &people::LIPS.map(|i| q[i]), s * 0.002, s * 0.016); let mut i = clear(); let (t, o) = (pt(13), pt(14)); if (t[0] - o[0]).hypot(t[1] - o[1]) > s * 0.018 { people::fill(&mut i, w, h, &people::MOUTH.map(|i| q[i]), 0.0, s * 0.01); } for (l, i) in l.iter_mut().zip(&i) { *l *= 1.0 - i; } times(&mut l, &free);
        // lipstick covers: the lips get its colour in the light of this face, and keep their fine lines
        let have = f.mean_light(&people::LIPS.map(|i| m[i]), a, true).unwrap_or(light([170, 105, 100])); let face = f.mean_light(&[], a, false).unwrap_or(light([200, 160, 140])); let e = (luma(face) / luma(light([214, 172, 150]))).clamp(0.12, 3.0).powf(0.85); let to = light(k.lips).map(|x| x * e); let d = [0, 1, 2].map(|c| (to[c] / have[c].max(1e-4)).log2().clamp(-3.6, 1.6)); board.add(&l, d, k.lips_k / 100.0 * g * 0.92);
    }
    let eye = |e: usize| { let (o, i) = (pt(UPPER[e][0]), pt(UPPER[e][8])); ([(o[0] + i[0]) / 2.0, (o[1] + i[1]) / 2.0], (o[0] - i[0]).hypot(o[1] - i[1]).max(1.0)) };
    if k.lid_k > 0.0 { let mut m = clear(); for e in 0..2 { let u = UPPER[e].map(pt); let brow = [[70usize, 63, 105, 66, 107], [300, 293, 334, 296, 336]][e]; let mut v: Vec<[f32; 2]> = u.to_vec(); let o = if e == 0 { -1.0 } else { 1.0 }; v[0] = go(v[0], o * 0.03, 0.012); let top: Vec<[f32; 2]> = (0..5).map(|i| { let (a, b) = (u[i * 2], pt(brow[i])); let t = [0.42, 0.52, 0.55, 0.5, 0.34][i]; [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t] }).collect(); v.extend(top.iter().rev()); people::fill(&mut m, w, h, &poly(&v), s * 0.002, s * 0.05); } times(&mut m, &not); times(&mut m, &skin);
        // strongest close to the lashes
        let mut near = clear(); for e in 0..2 { let u = UPPER[e].map(pt); let l: Vec<[f32; 3]> = u.iter().map(|p| [p[0], p[1], s * 0.004]).collect(); Board::line(&mut near, w, h, &l); } let near = boxed(&near, w, h, ((s * 0.022) as usize).max(1)); let near = boxed(&near, w, h, ((s * 0.02) as usize).max(1)); let t = near.iter().fold(1e-6f32, |a, x| a.max(*x)); let m: Vec<f32> = m.iter().zip(&near).map(|(m, n)| m * (0.5 + 0.7 * (n / t).min(1.0))).collect(); board.add(&m, powder(k.lid), k.lid_k / 100.0 * g * 0.85); }
    if k.blush_k > 0.0 { let mut m = clear(); for (c, o) in [(50usize, -1.0f32), (280, 1.0)] { let p = go(pt(c), o * 0.05, 0.035); Board::cloud(&mut m, w, h, p, s * 0.125, s * 0.07, tilt - o * 0.5, 1.0); } times(&mut m, &skin); times(&mut m, &not); board.add(&m, powder(k.blush), k.blush_k / 100.0 * g * 0.44); }
    if k.contour > 0.0 { let mut m = clear(); for (a, b, o) in [(127usize, 205usize, -1.0f32), (356, 425, 1.0)] { let (a, b) = (go(pt(a), 0.0, -0.10), go(pt(b), o * 0.05, -0.02)); let l: Vec<[f32; 3]> = (0..=6).map(|i| { let t = i as f32 / 6.0; [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, s * 0.028 * (1.0 - t * 0.6)] }).collect(); Board::line(&mut m, w, h, &l); } for l in [[172usize, 136, 150, 149, 176, 148], [397, 365, 379, 378, 400, 377]] { let l: Vec<[f32; 3]> = l.iter().map(|i| { let p = go(pt(*i), 0.0, -0.005); [p[0], p[1], s * 0.018] }).collect(); Board::line(&mut m, w, h, &l); }
        for (a, b) in [(193usize, 129usize), (417, 358)] { let (a, b) = (pt(a), pt(b)); Board::line(&mut m, w, h, &[[a[0], a[1], s * 0.008], [b[0], b[1], s * 0.006]]); } let r = ((s * 0.036) as usize).max(1); let mut m = boxed(&boxed(&m, w, h, r), w, h, r); times(&mut m, &skin); times(&mut m, &not); board.add(&m, [-0.42, -0.62, -0.72], k.contour / 100.0 * g * 1.15); }
    if k.shine > 0.0 { let mut m = clear(); for (c, o) in [(117usize, -1.0f32), (346, 1.0)] { Board::cloud(&mut m, w, h, go(pt(c), o * 0.06, 0.005), s * 0.075, s * 0.024, tilt - o * 0.55, 1.0); } let (a, b) = (pt(168), pt(4)); Board::line(&mut m, w, h, &[[a[0], a[1], s * 0.008], [b[0], b[1], s * 0.009]]); Board::cloud(&mut m, w, h, go(pt(0), 0.0, 0.012), s * 0.025, s * 0.01, tilt, 0.8); for e in 0..2 { Board::cloud(&mut m, w, h, go(pt([105usize, 334][e]), if e == 0 { -0.03 } else { 0.03 }, -0.035), s * 0.05, s * 0.012, tilt, 0.7); } let mut m = boxed(&m, w, h, ((s * 0.012) as usize).max(1)); times(&mut m, &skin); times(&mut m, &not); board.add(&m, [0.62, 0.56, 0.46], k.shine / 100.0 * g); }
    if k.brows > 0.0 { let mut m = clear(); for b in &people::BROWS { people::fill(&mut m, w, h, &b.map(|i| q[i]), s * 0.004, s * 0.028); } times(&mut m, &free); let n: Vec<f32> = m.iter().map(|x| x * x).collect(); board.add(&n, [-0.8, -0.95, -1.1], k.brows / 100.0 * g * 0.85); }
    if k.liner > 0.0 { let mut m = clear(); for e in 0..2 { let u = UPPER[e].map(pt); let (_, wide) = eye(e); let o = if e == 0 { -1.0 } else { 1.0 }; let mut l = vec![]; if k.wing > 0.0 { let t = go(u[0], o * 0.085 * k.wing / 100.0, 0.045 * k.wing / 100.0); l.push([t[0], t[1], 0.3]); } for (i, p) in u.iter().enumerate() { let t = i as f32 / 8.0; let r = wide * 0.03 * (1.0 - t * 0.65) * (0.5 + k.liner / 130.0); let p = go(*p, 0.0, r / s * 0.6); l.push([p[0], p[1], r]); } Board::line(&mut m, w, h, &l); } times(&mut m, &free); let m = boxed(&m, w, h, (s * 0.0015) as usize); board.add(&m, [-3.4, -3.5, -3.5], (k.liner / 100.0).sqrt() * g); }
    if k.lashes > 0.0 { let mut m = clear(); for e in 0..2 { let o = if e == 0 { -1.0 } else { 1.0 }; let (c, wide) = eye(e); for (lid, long, dir, n) in [(UPPER[e].map(pt), 0.17f32, 1.0f32, 46usize), (LOWER[e].map(pt), 0.065, -1.0, 19)] { for i in 0..n { let t = (i as f32 + 0.3 + 0.4 * ((i * 7919 % 97) as f32 / 97.0)) / n as f32; let x = t * 8.0; let j = (x as usize).min(7); let p = [lid[j][0] + (lid[j + 1][0] - lid[j][0]) * (x - j as f32), lid[j][1] + (lid[j + 1][1] - lid[j][1]) * (x - j as f32)];
        // out and up, turned away from the middle of the eye, longest at the outer half
        let away = ((p[0] - c[0]) * side[0] + (p[1] - c[1]) * side[1]) / wide; let len = wide * long * (0.55 + 0.6 * (1.0 - t)) * (0.85 + 0.3 * ((i * 31 % 17) as f32 / 17.0)) * (0.6 + k.lashes / 160.0); let mix = (i * 53 % 29) as f32 / 29.0 - 0.5; let lean = away * 1.35 + o * 0.16 + mix * 0.42; let d = [side[0] * lean + up[0] * dir, side[1] * lean + up[1] * dir]; let nn = d[0].hypot(d[1]).max(1e-3); let bow = 0.42 * dir; let r = (wide * 0.0042).max(0.28); let l: Vec<[f32; 3]> = (0..=4).map(|q| { let t = q as f32 / 4.0; let (a, b) = (len * t, len * bow * t * t); [p[0] + d[0] / nn * a + up[0] * b, p[1] + d[1] / nn * a + up[1] * b, r * (1.0 - t * 0.75)] }).collect(); Board::line(&mut m, w, h, &l); } } } times(&mut m, &free); board.add(&m, [-2.6, -2.7, -2.7], (k.lashes / 100.0).sqrt() * g * 0.9); }
    if k.freckles > 0.0 { let mut m = clear(); let mut z = 0x2545F491u32; let mut r = || { z ^= z << 13; z ^= z >> 17; z ^= z << 5; (z & 0xffff) as f32 / 65535.0 }; let n = pt(5); for _ in 0..150 { let (a, b) = ((r() - 0.5) * 0.85, (r() + r() - 1.0) * 0.14 - 0.02); let p = go(n, a, b); let q = s * (0.0025 + 0.0045 * r() * r()); let k = 0.35 + 0.65 * r(); Board::cloud(&mut m, w, h, p, q, q * (0.8 + 0.3 * r()), 0.0, k); } times(&mut m, &skin); times(&mut m, &not); board.add(&m, [-0.55, -0.95, -1.35], k.freckles / 100.0 * g); }
    let _ = (board.w, board.h); Paint { at, w, h, px }
}
/// The 22 ready looks: name, then what is put on.
pub fn looks() -> &'static [(&'static str, Make)] {
    static L: std::sync::OnceLock<Vec<(&'static str, Make)>> = std::sync::OnceLock::new(); L.get_or_init(|| {
        let f = |n: &'static str, lips: [u8; 3], lk: f32, blush: [u8; 3], bk: f32, lid: [u8; 3], ek: f32, v: [f32; 6]| (n, Make { look: 0, amount: 100.0, lips, lips_k: lk, blush, blush_k: bk, lid, lid_k: ek, liner: v[0], wing: v[1], lashes: v[2], brows: v[3], contour: v[4], shine: v[5], freckles: 0.0 });
        let mut l = vec![
            f("Barely there", [196, 112, 108], 35.0, [226, 134, 124], 30.0, [176, 136, 116], 20.0, [0.0, 0.0, 30.0, 20.0, 0.0, 15.0]), f("Natural", [190, 92, 94], 50.0, [224, 120, 112], 45.0, [160, 116, 94], 35.0, [15.0, 0.0, 45.0, 30.0, 15.0, 25.0]), f("Fresh", [214, 96, 104], 50.0, [240, 124, 120], 65.0, [206, 150, 130], 30.0, [0.0, 0.0, 40.0, 25.0, 0.0, 45.0]), f("Office", [172, 82, 84], 55.0, [212, 116, 108], 40.0, [146, 112, 96], 45.0, [30.0, 0.0, 45.0, 40.0, 20.0, 20.0]),
            f("Peach", [224, 112, 92], 60.0, [244, 142, 110], 70.0, [226, 160, 122], 50.0, [10.0, 0.0, 45.0, 25.0, 0.0, 40.0]), f("Pink", [222, 84, 122], 65.0, [240, 116, 146], 70.0, [222, 146, 166], 50.0, [15.0, 0.0, 50.0, 25.0, 0.0, 40.0]), f("Coral", [230, 84, 72], 70.0, [240, 122, 100], 55.0, [200, 138, 108], 40.0, [15.0, 20.0, 50.0, 30.0, 10.0, 30.0]), f("Classic red", [178, 20, 34], 88.0, [214, 106, 102], 35.0, [170, 130, 108], 35.0, [60.0, 60.0, 65.0, 45.0, 25.0, 25.0]),
            f("Dark red", [118, 16, 32], 88.0, [190, 90, 90], 40.0, [112, 76, 66], 60.0, [50.0, 30.0, 65.0, 50.0, 45.0, 20.0]), f("Berry", [140, 34, 74], 80.0, [204, 92, 116], 55.0, [130, 84, 102], 55.0, [40.0, 20.0, 60.0, 45.0, 30.0, 25.0]), f("Brown nude", [150, 86, 70], 70.0, [198, 116, 92], 50.0, [134, 92, 68], 65.0, [35.0, 20.0, 60.0, 50.0, 50.0, 30.0]), f("Bride", [206, 92, 100], 65.0, [236, 132, 130], 60.0, [196, 152, 132], 55.0, [35.0, 20.0, 75.0, 40.0, 20.0, 60.0]),
            f("Evening", [156, 40, 54], 78.0, [204, 100, 98], 50.0, [92, 70, 66], 80.0, [70.0, 50.0, 80.0, 55.0, 45.0, 45.0]), f("Smoky eyes", [186, 112, 104], 50.0, [202, 116, 108], 35.0, [62, 56, 58], 95.0, [75.0, 30.0, 85.0, 50.0, 40.0, 30.0]), f("Cat eyes", [188, 84, 88], 60.0, [214, 116, 108], 40.0, [170, 132, 112], 30.0, [90.0, 100.0, 80.0, 50.0, 30.0, 30.0]), f("Golden", [186, 92, 70], 65.0, [222, 132, 96], 50.0, [204, 148, 72], 75.0, [35.0, 25.0, 65.0, 45.0, 35.0, 70.0]),
            f("Sunset", [214, 82, 66], 70.0, [236, 122, 92], 55.0, [206, 104, 72], 75.0, [25.0, 20.0, 60.0, 35.0, 20.0, 45.0]), f("Plum", [112, 44, 84], 78.0, [186, 98, 122], 50.0, [108, 72, 112], 75.0, [50.0, 30.0, 65.0, 45.0, 30.0, 30.0]), f("Blue hour", [196, 108, 112], 50.0, [216, 124, 124], 40.0, [82, 104, 146], 70.0, [50.0, 40.0, 65.0, 40.0, 15.0, 45.0]), f("Soft Korean", [226, 78, 92], 60.0, [246, 146, 142], 60.0, [230, 178, 160], 45.0, [25.0, 15.0, 45.0, 30.0, 0.0, 55.0]),
            f("Old film", [138, 20, 32], 90.0, [206, 112, 106], 30.0, [150, 122, 108], 40.0, [80.0, 70.0, 75.0, 65.0, 40.0, 25.0]), f("Sun-kissed", [200, 102, 88], 45.0, [232, 124, 94], 75.0, [178, 126, 94], 40.0, [0.0, 0.0, 40.0, 25.0, 25.0, 60.0])];
        l[21].1.freckles = 60.0; for (i, x) in l.iter_mut().enumerate() { x.1.look = i as u8 + 1; } l })
}

// ---------- shape ----------
/// Where every place of the picture is taken from, as a shift in parts of the photo.
#[derive(Clone)] pub struct Warp { pub w: usize, pub h: usize, d: Vec<[f32; 2]> }
impl Warp {
    #[inline(always)] pub fn shift(&self, p: [f32; 2]) -> [f32; 2] { let (x, y) = ((p[0] * self.w as f32 - 0.5).clamp(0.0, self.w as f32 - 1.001), (p[1] * self.h as f32 - 0.5).clamp(0.0, self.h as f32 - 1.001)); let (i, j) = (x as usize, y as usize); let (f, g) = (x - i as f32, y - j as f32); let k = j * self.w + i; let q = &self.d; [0, 1].map(|c| { let a = q[k][c] + (q[k + 1][c] - q[k][c]) * f; let b = q[k + self.w][c] + (q[k + self.w + 1][c] - q[k + self.w][c]) * f; a + (b - a) * g }) }
    #[inline(always)] pub fn at(&self, p: [f32; 2]) -> [f32; 2] { let d = self.shift(p); [p[0] + d[0], p[1] + d[1]] }
    /// The other way: where a place of the photo is seen now.
    pub fn seen(&self, p: [f32; 2]) -> [f32; 2] { let mut q = p; for _ in 0..8 { let d = self.shift(q); q = [p[0] - d[0], p[1] - d[1]]; } q }
}
/// The body of one person: points of MediaPipe Pose in parts of the photo, and how sure each is.
pub type Body = Vec<([f32; 2], f32)>;
/// Puts one shift on top of those that are there: `s` says how far a place is moved back.
fn onto(v: &mut Warp, b: [f32; 4], s: impl Fn([f32; 2]) -> [f32; 2] + Sync) { let (w, h) = (v.w, v.h); let (x0, y0, x1, y1) = (((b[0] * w as f32).floor().max(0.0)) as usize, ((b[1] * h as f32).floor().max(0.0)) as usize, (((b[2] * w as f32).ceil().max(0.0)) as usize + 1).min(w), (((b[3] * h as f32).ceil().max(0.0)) as usize + 1).min(h)); if x0 >= x1 || y0 >= y1 { return; }
    let new: Vec<Vec<[f32; 2]>> = (y0..y1).into_par_iter().map(|y| (x0..x1).map(|x| { let p = [(x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32]; let a = s(p); let o = v.shift([p[0] + a[0], p[1] + a[1]]); [a[0] + o[0], a[1] + o[1]] }).collect()).collect(); for (y, l) in new.into_iter().enumerate() { v.d[(y0 + y) * w + x0..(y0 + y) * w + x1].copy_from_slice(&l); } }
/// `wide`: width of the photo divided by its height. Lengths are counted in heights.
pub fn warp(p: &Portrait, faces: &[Face], body: impl FnOnce() -> Vec<(Body, [f32; 2])>, wide: f32) -> Warp {
    let long = 900.0; let (w, h) = if wide >= 1.0 { (long as usize, (long / wide) as usize) } else { ((long * wide) as usize, long as usize) }; let mut v = Warp { w: w.max(8), h: h.max(8), d: vec![[0.0; 2]; w.max(8) * h.max(8)] };
    if p.bends_body() { let l = body(); for (b, sides) in &l { shape_body(&mut v, p, b, *sides, wide); } if p.legs != 0.0 { let tall = |b: &Body| (b[11].0[1] + b[12].0[1] - b[23].0[1] - b[24].0[1]).abs(); if let Some((b, _)) = l.iter().filter(|b| [11, 12, 23, 24].iter().all(|i| b.0[*i].1 > 0.4)).max_by(|a, b| tall(&a.0).total_cmp(&tall(&b.0))) { longer(&mut v, p.legs, b); } } }
    for f in faces.iter().filter(|f| !f.mesh.is_empty() && f.turned() < 0.95) { let s = p.of(f); if s.shapes().iter().any(|x| *x != 0.0) { shape_face(&mut v, s, f, wide); } }
    let bump = |d: f32| if d < 1.0 { (1.0 - d * d).powi(2) } else { 0.0 };
    for q in &p.push { let r = (q.size * wide.max(1.0)).max(0.002); let (rx, ry) = (r / wide, r); let k = q.k / 100.0; let far = |p: [f32; 2], c: [f32; 2]| ((p[0] - c[0]) * wide).hypot(p[1] - c[1]) / r; let around = |c: [f32; 2]| [c[0] - rx, c[1] - ry, c[0] + rx, c[1] + ry];
        match q.kind {
            PushKind::Move => for s in q.pts.windows(2) { let (dx, dy) = (s[1][0] - s[0][0], s[1][1] - s[0][1]); let l = (dx * wide).hypot(dy); if l < 1e-6 { continue; } let n = (l / (r * 0.25)).ceil().max(1.0) as usize; for i in 0..n { let t = (i as f32 + 1.0) / n as f32; let c = [s[0][0] + dx * t, s[0][1] + dy * t]; let m = [dx / n as f32 * k, dy / n as f32 * k]; onto(&mut v, around(c), |p| { let e = bump(far(p, c)); [-m[0] * e, -m[1] * e] }); } }
            PushKind::Bigger | PushKind::Smaller => for c in &q.pts { let z = 0.045 * k * if q.kind == PushKind::Bigger { -1.0 } else { 1.0 }; onto(&mut v, around(*c), |p| { let e = bump(far(p, *c)) * z; [(p[0] - c[0]) * e, (p[1] - c[1]) * e] }); }
            PushKind::Back => for c in &q.pts { let (w, h) = (v.w, v.h); let b = around(*c); for y in (b[1] * h as f32).max(0.0) as usize..((b[3] * h as f32).max(0.0) as usize + 1).min(h) { for x in (b[0] * w as f32).max(0.0) as usize..((b[2] * w as f32).max(0.0) as usize + 1).min(w) { let e = 1.0 - bump(far([(x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32], *c)) * 0.35 * k; let d = &mut v.d[y * w + x]; d[0] *= e; d[1] *= e; } } } } }
    v
}
/// Many places that are pulled, each with its own circle; where circles meet, their mean counts. All in heights of the photo.
struct Pull { at: [f32; 2], r: f32, to: [f32; 2] }
fn pull(v: &mut Warp, l: &[Pull], wide: f32) { if l.is_empty() { return; } let b = l.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, q| [b[0].min((q.at[0] - q.r) / wide), b[1].min(q.at[1] - q.r), b[2].max((q.at[0] + q.r) / wide), b[3].max(q.at[1] + q.r)]);
    onto(v, b, |p| { let (x, y) = (p[0] * wide, p[1]); let (mut a, mut n) = ([0f32; 2], 0f32); for q in l { let d = (x - q.at[0]).hypot(y - q.at[1]) / q.r; if d < 1.0 { let e = (1.0 - d * d).powi(2); a[0] += q.to[0] * e; a[1] += q.to[1] * e; n += e; } } let n = n.max(1.0); [-a[0] / n / wide, -a[1] / n] }); }
fn shape_face(v: &mut Warp, s: &FaceSet, f: &Face, wide: f32) {
    let m = |i: usize| [f.mesh[i][0] * wide, f.mesh[i][1]]; let fw = (m(234)[0] - m(454)[0]).hypot(m(234)[1] - m(454)[1]); let up = { let (a, b) = (m(152), m(10)); let (x, y) = (b[0] - a[0], b[1] - a[1]); let n = x.hypot(y).max(1e-6); [x / n, y / n] }; let side = [-up[1], up[0]]; let mid = m(1); let along = |p: [f32; 2]| (p[0] - mid[0]) * side[0] + (p[1] - mid[1]) * side[1];
    // a face seen from the side is changed less on the side that is turned away
    let (l, r) = (along(m(234)).abs(), along(m(454)).abs()); let part = |p: [f32; 2]| { let a = along(p); (if a < 0.0 { l } else { r }) / (fw * 0.5).max(1e-6) }; let inward = |i: usize, k: f32, u: f32| { let p = m(i); let a = along(p); let q = part(p).clamp(0.2, 1.2); [side[0] * -a.signum() * k * fw * q + up[0] * u * fw, side[1] * -a.signum() * k * fw * q + up[1] * u * fw] };
    let mut o = vec![]; let mut put = |i: usize, r: f32, to: [f32; 2]| o.push(Pull { at: m(i), r: r * fw, to });
    if s.slim != 0.0 { let k = s.slim / 100.0 * 0.065; for i in [93usize, 132, 58, 172, 136, 323, 361, 288, 397, 365] { put(i, 0.3, inward(i, k, 0.0)); } } if s.jaw != 0.0 { let k = s.jaw / 100.0; for i in [172usize, 136, 150, 149, 397, 365, 379, 378] { put(i, 0.22, inward(i, k * 0.07, k * 0.022)); } }
    if s.chin != 0.0 { let k = s.chin / 100.0 * 0.075; for i in [152usize, 148, 377, 176, 400] { put(i, 0.24, [up[0] * -k * fw, up[1] * -k * fw]); } } if s.forehead != 0.0 { let k = s.forehead / 100.0 * 0.07; for i in [10usize, 109, 338, 67, 297, 103, 332] { put(i, 0.28, [up[0] * k * fw, up[1] * k * fw]); } }
    pull(v, &o, wide); let mut o = vec![]; let mut put = |i: usize, r: f32, to: [f32; 2]| o.push(Pull { at: m(i), r: r * fw, to });
    if s.nose != 0.0 { let k = -s.nose / 100.0 * 0.03; for i in [129usize, 358, 64, 294] { put(i, 0.1, inward(i, k, 0.0)); } } if s.smile != 0.0 { let k = s.smile / 100.0; for i in [61usize, 291] { put(i, 0.17, inward(i, -k * 0.022, k * 0.042)); } } pull(v, &o, wide);
    let mut size = |c: [f32; 2], r: f32, k: f32| { let r = r * fw; onto(v, [(c[0] - r) / wide, c[1] - r, (c[0] + r) / wide, c[1] + r], |p| { let (x, y) = (p[0] * wide - c[0], p[1] - c[1]); let d = x.hypot(y) / r; if d >= 1.0 { return [0.0; 2]; } let e = (1.0 - d * d).powi(2) * -k; [x * e / wide, y * e] }); };
    if s.eyes != 0.0 { for (a, b) in [(33usize, 133usize), (263, 362)] { let (a, b) = (m(a), m(b)); size([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], 0.19, s.eyes / 100.0 * 0.22); } } if s.mouth != 0.0 { let (a, b) = (m(13), m(14)); size([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], 0.3, s.mouth / 100.0 * 0.2); }
    if s.head != 0.0 { let c = m(168); size([c[0] + up[0] * fw * 0.1, c[1] + up[1] * fw * 0.1], 1.45, s.head / 100.0 * 0.13); }
}
/// `sides`: left and right edge of the body at the waist, in parts of the width (0, 0 when not known).
fn shape_body(v: &mut Warp, p: &Portrait, b: &Body, sides: [f32; 2], wide: f32) {
    let q = |i: usize| [b[i].0[0] * wide, b[i].0[1]]; let sure = |l: &[usize]| l.iter().all(|i| b[*i].1 > 0.4); let half = |a: [f32; 2], b: [f32; 2]| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]; if !sure(&[11, 12, 23, 24]) { return; } let (s1, s2, h1, h2) = (q(11), q(12), q(23), q(24)); let (s, h) = (half(s1, s2), half(h1, h2)); let tall = (s[0] - h[0]).hypot(s[1] - h[1]).max(1e-4); let across = |a: [f32; 2], b: [f32; 2]| { let (x, y) = (b[0] - a[0], b[1] - a[1]); let n = x.hypot(y).max(1e-5); [x / n, y / n] };
    let mut o = vec![]; let wd = ((s1[0] - s2[0]).hypot(s1[1] - s2[1]) + (h1[0] - h2[0]).hypot(h1[1] - h2[1])) / 2.0;
    if p.waist != 0.0 { let c = [s[0] + (h[0] - s[0]) * 0.64, s[1] + (h[1] - s[1]) * 0.64]; let half_w = if sides[1] > sides[0] { None } else { Some(wd * 0.5) }; let (l, r) = match half_w { None => (sides[0] * wide, sides[1] * wide), Some(k) => (c[0] - k, c[0] + k) }; let k = p.waist / 100.0 * 0.13 * (r - l); let g = tall * 0.42; o.push(Pull { at: [l, c[1]], r: g, to: [k, 0.0] }); o.push(Pull { at: [r, c[1]], r: g, to: [-k, 0.0] }); }
    for (on, a, b, r) in [(p.hips, h1, h2, 0.42), (p.shoulders, s1, s2, 0.36)] { if on != 0.0 { let d = across(a, b); let e = (a[0] - b[0]).hypot(a[1] - b[1]); let k = on / 100.0 * 0.16 * e.max(wd * 0.5); let g = tall * r; let x = e * 0.22; o.push(Pull { at: [a[0] - d[0] * x, a[1] - d[1] * x], r: g, to: [-d[0] * k, -d[1] * k] }); o.push(Pull { at: [b[0] + d[0] * x, b[1] + d[1] * x], r: g, to: [d[0] * k, d[1] * k] }); } } pull(v, &o, wide);
}
/// Everything below the hips gets longer, evenly down to the feet; the ground below only moves along. For the largest person only: it changes the whole width of the picture.
fn longer(v: &mut Warp, legs: f32, b: &Body) { let h = (b[23].0[1] + b[24].0[1]) / 2.0; let tall = (h - (b[11].0[1] + b[12].0[1]) / 2.0).abs().max(1e-4); let top = h + tall * 0.05; let foot = [27usize, 28, 31, 32].iter().filter(|i| b[**i].1 > 0.3).map(|i| b[*i].0[1]).fold(0f32, f32::max); let foot = if foot > top + tall * 0.4 { foot } else { 1.0 }; let k = legs / 100.0 * 0.14; let len = (foot - top).max(1e-3); onto(v, [0.0, top, 1.0, 1.0], |q| { let y = q[1] - top; if y <= 0.0 { return [0.0; 2]; } let e = len * (1.0 + k); let back = if y < e { let t = y / e; let f = step(0.0, 0.35, t); y * (1.0 - f + f / (1.0 + k)) } else { y - len * k }; [0.0, back - y] });
}
#[cfg(test)] mod tests { use super::*;
    fn face() -> Face { let mut m = vec![[0.5f32, 0.5]; 478]; for (i, p) in [(234usize, [0.4, 0.5]), (454, [0.6, 0.5]), (10, [0.5, 0.3]), (152, [0.5, 0.7]), (1, [0.5, 0.52]), (4, [0.5, 0.52]), (172, [0.42, 0.62]), (397, [0.58, 0.62]), (136, [0.44, 0.65]), (365, [0.56, 0.65]), (93, [0.4, 0.54]), (323, [0.6, 0.54]), (132, [0.41, 0.57]), (361, [0.59, 0.57]), (58, [0.415, 0.6]), (288, [0.585, 0.6]), (33, [0.43, 0.46]), (133, [0.47, 0.46]), (263, [0.57, 0.46]), (362, [0.53, 0.46])] { m[i] = p; } Face { b: [0.4, 0.3, 0.2, 0.4], five: None, mesh: m, wide: 1.0 } }
    fn seen(w: &Warp, p: [f32; 2]) -> [f32; 2] { w.seen(p) }
    #[test] fn a_slimmer_face_comes_in_on_both_sides_and_the_rest_stays() { let p = Portrait { all: FaceSet { slim: 100.0, ..Default::default() }, ..Default::default() }; let w = warp(&p, &[face()], Vec::new, 1.0); let (l, r) = (seen(&w, [0.41, 0.57]), seen(&w, [0.59, 0.57])); assert!(l[0] > 0.416 && r[0] < 0.584, "{l:?} {r:?}"); assert!(((l[0] - 0.5) + (r[0] - 0.5)).abs() < 0.002); let far = w.shift([0.1, 0.1]); assert_eq!(far, [0.0, 0.0]); }
    #[test] fn eyes_grow_around_their_middle() { let p = Portrait { all: FaceSet { eyes: 100.0, ..Default::default() }, ..Default::default() }; let w = warp(&p, &[face()], Vec::new, 1.0); let (a, b) = (seen(&w, [0.44, 0.46]), seen(&w, [0.46, 0.46])); assert!(b[0] - a[0] > 0.022, "{a:?} {b:?}"); assert!((seen(&w, [0.45, 0.46])[0] - 0.45).abs() < 0.001); }
    #[test] fn one_face_has_its_own_settings() { let mut b = face(); b.b[0] = 0.05; for q in &mut b.mesh { q[0] -= 0.35; } let own = FaceSet { slim: 100.0, ..Default::default() }; let p = Portrait { each: vec![(middle(&face()), own)], ..Default::default() }; assert_eq!(p.of(&face()).slim, 100.0); assert_eq!(p.of(&b).slim, 0.0); assert!(p.general().each.is_empty()); let w = warp(&p, &[face(), b], Vec::new, 1.0); assert!(w.shift([0.41, 0.57])[0] != 0.0 && w.shift([0.06, 0.57])[0] == 0.0); }
    #[test] fn a_push_moves_the_picture_and_back_takes_it_away() { let mv = Push { kind: PushKind::Move, pts: vec![[0.5, 0.5], [0.55, 0.5]], size: 0.1, k: 100.0 }; let mut p = Portrait { push: vec![mv], ..Default::default() }; let w = warp(&p, &[], Vec::new, 1.5); let q = seen(&w, [0.5, 0.5]); assert!(q[0] > 0.525 && q[0] < 0.555, "{q:?}"); assert_eq!(w.shift([0.9, 0.9]), [0.0, 0.0]);
        // nothing is folded over: neighbours stay in order
        for i in 0..200 { let (a, b) = (i as f32 / 200.0, (i + 1) as f32 / 200.0); assert!(w.at([b, 0.5])[0] > w.at([a, 0.5])[0]); } p.push.push(Push { kind: PushKind::Back, pts: vec![[0.54, 0.5]; 30], size: 0.2, k: 100.0 }); let w = warp(&p, &[], Vec::new, 1.5); assert!(w.shift([0.54, 0.5])[0].abs() < 0.003); }
    #[test] fn legs_get_longer_and_the_body_stays() { let mut b: Body = vec![([0.5, 0.5], 1.0); 33]; for (i, x, y) in [(11, 0.45, 0.25), (12, 0.55, 0.25), (23, 0.46, 0.5), (24, 0.54, 0.5), (27, 0.47, 0.85), (28, 0.53, 0.85), (31, 0.47, 0.88), (32, 0.53, 0.88)] { b[i] = ([x, y], 1.0); } let p = Portrait { legs: 100.0, waist: 100.0, ..Default::default() }; let w = warp(&p, &[], || vec![(b.clone(), [0.44, 0.56])], 1.0); let f = seen(&w, [0.5, 0.88]); assert!(f[1] > 0.91, "{f:?}"); assert!((seen(&w, [0.5, 0.2])[1] - 0.2).abs() < 1e-4); let e = seen(&w, [0.44, 0.41]); assert!(e[0] > 0.447, "{e:?}"); }
    #[test] fn thin_lines_go_and_large_shapes_stay() { let (w, h) = (200, 200); let y: Vec<f32> = (0..w * h).map(|i| -2.0 - (i % w) as f32 * 0.002 - if (98..101).contains(&(i / w)) { 0.4 } else { 0.0 }).collect(); let d = band(&y, &vec![1.0; w * h], w, h, 0, 8, 0.3, 1.1); let on = y[99 * w + 100] + d[99 * w + 100]; assert!((on - y[60 * w + 100]).abs() < 0.15, "{on} {}", y[60 * w + 100]); assert!(d[40 * w + 60].abs() < 0.03); }
    #[test] fn twenty_two_looks() { assert_eq!(looks().len(), 22); assert!(looks().iter().all(|l| l.1.on())); }
}

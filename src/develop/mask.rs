//! Parts of the photo: by hand, by brightness or colour, or found by the small networks inside the program.
use super::{colour::{luma, oetf, step, Lab}, maps::{boxed, guided, Maps}, settings::{Join, Kind, Mask}};
use crate::{decode::Pic, focus::Spot, know, people::{self, Face}, subject};
use rayon::prelude::*;
use std::{collections::HashMap, sync::{Arc, Mutex, OnceLock}};

type Soft = Arc<Vec<f32>>;
/// What the networks have found in this photo. Every question is answered once only.
pub struct Finder { pub pic: Pic, af: Option<Spot>, w: usize, h: usize, seen: Mutex<HashMap<String, Soft>>, lum: Vec<f32>, people: OnceLock<Vec<Face>>, parts: OnceLock<Option<[Soft; 5]>> }
impl Finder {
    /// `pic`: the photo in normal colours, as large as the maps.
    pub fn new(m: &Maps, pic: Pic, af: Option<Spot>) -> Finder { let mid = 2f32.powf(-m.look.middle()) * 0.18; Finder { lum: m.px.par_iter().map(|c| oetf((luma(*c) * mid).min(1.0))).collect(), pic, af, w: m.w, h: m.h, seen: Default::default(), people: OnceLock::new(), parts: OnceLock::new() } }
    /// For a finished picture: the light is taken from its colours.
    pub fn plain(pic: Pic, af: Option<Spot>) -> Finder { Finder { lum: pic.px.par_chunks_exact(4).map(|c| crate::decode::luma(c) as f32 / 255.0).collect(), w: pic.w, h: pic.h, pic, af, seen: Default::default(), people: OnceLock::new(), parts: OnceLock::new() } }
    fn once(&self, k: String, f: impl FnOnce() -> Vec<f32>) -> Soft { if let Some(v) = self.seen.lock().unwrap().get(&k) { return v.clone(); } let v = Arc::new(f()); self.seen.lock().unwrap().insert(k, v.clone()); v }
    pub fn subject(&self) -> Soft { self.once("subject".into(), || {
        // first where it is (person, bird, animal), then its exact shape
        let b = subject::main(&self.pic, self.af).or_else(|| subject::small_bird(&self.pic, self.af)).map(|s| [s.x - s.w / 2.0, s.y - s.h / 2.0, s.x + s.w / 2.0, s.y + s.h / 2.0]);
        match b { Some(b) => {
            // when the shape is cut off by the edge of the part that was looked at, a larger part is used
            let (mut b, mut o) = (b, vec![]); for turn in 0..3 { o = self.cut_out(b, 0.2); if turn == 2 { break; } let (w, h) = (self.pic.w as f32, self.pic.h as f32); let m = ((b[2] - b[0]) * w).max((b[3] - b[1]) * h) * 0.2; let e = [(b[0] - m / w).max(0.0), (b[1] - m / h).max(0.0), (b[2] + m / w).min(1.0), (b[3] + m / h).min(1.0)]; let at = |x: f32, y: f32| super::maps::sample(&o, self.w, self.h, x, y); let (dx, dy) = ((e[2] - e[0]) * 0.02, (e[3] - e[1]) * 0.02);
                let hit = |f: &dyn Fn(f32) -> f32| (0..200).filter(|i| f(*i as f32 / 199.0) > 0.35).count() > 3; let side = [e[0] > 0.0 && hit(&|t| at(e[0] + dx, e[1] + t * (e[3] - e[1]))), e[1] > 0.0 && hit(&|t| at(e[0] + t * (e[2] - e[0]), e[1] + dy)), e[2] < 1.0 && hit(&|t| at(e[2] - dx, e[1] + t * (e[3] - e[1]))), e[3] < 1.0 && hit(&|t| at(e[0] + t * (e[2] - e[0]), e[3] - dy))]; if !side.iter().any(|x| *x) { break; } let (gw, gh) = ((b[2] - b[0]) * 0.45, (b[3] - b[1]) * 0.45); if side[0] { b[0] = (b[0] - gw).max(0.0); } if side[1] { b[1] = (b[1] - gh).max(0.0); } if side[2] { b[2] = (b[2] + gw).min(1.0); } if side[3] { b[3] = (b[3] + gh).min(1.0); } } o } None => self.cut_out([0.0, 0.0, 1.0, 1.0], 0.0) } }) }
    /// The subject for another background. When the network for shapes has left out a good part of a person, the person is added from the network for people: only what hangs together with that face.
    pub fn whole(&self) -> Soft { self.once("whole".into(), || {
        let s = self.mask(&Mask::new("", Kind::Subject)); let (w, h) = (self.w, self.h); let lost: Vec<[f32; 4]> = self.faces().iter().map(|f| f.b).filter(|b| b[2] > 0.025).collect(); if lost.is_empty() { return s.to_vec(); }
        let _ = self.body(0); let Some(v) = self.parts.get().and_then(|p| p.as_ref()) else { return s.to_vec() }; let sure: Vec<f32> = (0..w * h).map(|i| (v[0][i] + v[2][i] + v[3][i] + v[4][i]).min(1.0)).collect();
        // skin counts where the network is sure of it, or where it lies between other parts of the person: a warm wall looks like skin too
        let (mut left, mut right, mut up) = (vec![false; w * h], vec![false; w * h], vec![false; w * h]); for y in 0..h { let mut a = false; for x in 0..w { a |= sure[y * w + x] > 0.6; left[y * w + x] = a; } a = false; for x in (0..w).rev() { a |= sure[y * w + x] > 0.6; right[y * w + x] = a; } } for x in 0..w { let mut a = false; for y in 0..h { a |= sure[y * w + x] > 0.6; up[y * w + x] = a; } }
        let all: Vec<f32> = (0..w * h).map(|i| { let skin = v[1][i]; (sure[i] + if left[i] && right[i] && up[i] { skin } else { skin * step(0.72, 0.95, skin) }).min(1.0) }).collect();
        person(&s, &all, &self.lum, w, h, &lost, ((self.face_size() * 0.06) as usize).clamp(2, w.max(h) / 90)) }) }
    /// The thing inside a box. `more`: border around the box that the network may also look at.
    fn cut_out(&self, b: [f32; 4], more: f32) -> Vec<f32> {
        let (w, h) = (self.pic.w as f32, self.pic.h as f32); let m = ((b[2] - b[0]) * w).max((b[3] - b[1]) * h) * more; let x0 = (b[0] * w - m).max(0.0) as usize; let y0 = (b[1] * h - m).max(0.0) as usize; let x1 = ((b[2] * w + m) as usize).clamp(x0 + 8, self.pic.w.max(x0 + 8)).min(self.pic.w); let y1 = ((b[3] * h + m) as usize).clamp(y0 + 8, self.pic.h.max(y0 + 8)).min(self.pic.h);
        let mut o = vec![0f32; self.w * self.h]; if x1 < x0 + 8 || y1 < y0 + 8 { return o; } let c = crate::edit::crop(&self.pic, x0, y0, x1 - x0, y1 - y0); let Some((n, v)) = shape(&c) else { return o };
        let (cw, ch) = ((x1 - x0) as f32 / w, (y1 - y0) as f32 / h); let (bx, by) = (x0 as f32 / w, y0 as f32 / h);
        o.par_chunks_mut(self.w).enumerate().for_each(|(y, r)| for (x, q) in r.iter_mut().enumerate() { let (u, t) = (((x as f32 + 0.5) / self.w as f32 - bx) / cw, ((y as f32 + 0.5) / self.h as f32 - by) / ch); if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&t) { *q = super::maps::sample(&v, n, n, u, t); } });
        o
    }
    /// The sky: starts at the upper edge and grows over calm areas of similar colour.
    pub fn sky(&self) -> Soft { self.once("sky".into(), || {
        let lab = Lab::new(); let (w, h) = (200usize, (200 * self.pic.h / self.pic.w.max(1)).clamp(20, 400)); let s = self.pic.resized_with(w, h, fast_image_resize::FilterType::Box); let to = super::colour::mul(&super::colour::inv(&super::colour::R2020_XYZ), &super::colour::SRGB_XYZ);
        let c: Vec<[f32; 3]> = s.px.chunks_exact(4).map(|p| lab.from(super::colour::app(&to, [p[0], p[1], p[2]].map(|v| super::colour::eotf(v as f32 / 255.0))))).collect(); let d = |a: [f32; 3], b: [f32; 3]| ((a[0] - b[0]).powi(2) * 0.6 + ((a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)) * 6.0).sqrt();
        let rough: Vec<f32> = (0..w * h).map(|i| { let (x, y) = (i % w, i / w); let mut m = 0f32; for (dx, dy) in [(1, 0), (0, 1)] { if x + dx < w && y + dy < h { m = m.max(d(c[i], c[(y + dy) * w + x + dx])); } } m }).collect(); let soft = super::maps::boxed(&rough, w, h, 1);
        let sky = |p: [f32; 3]| p[0] > 0.42 && p[2] < 0.05 && p[1] < 0.05 && !(p[1] < -0.012 && p[2] > -0.012); let mut on = vec![false; w * h]; let mut q = std::collections::VecDeque::new(); let mut start = vec![0usize; w * h]; for y in 0..2 { for x in 0..w { let i = y * w + x; if soft[i] < 0.02 && sky(c[i]) { on[i] = true; start[i] = i; q.push_back(i); } } }
        while let Some(i) = q.pop_front() { let (x, y) = (i % w, i / w); for (dx, dy) in [(1isize, 0isize), (-1, 0), (0, 1), (0, -1)] { let (a, b) = (x as isize + dx, y as isize + dy); if a < 0 || b < 0 || a >= w as isize || b >= h as isize { continue; } let j = b as usize * w + a as usize; if on[j] || soft[j] > 0.045 || d(c[i], c[j]) > 0.05 || d(c[start[i]], c[j]) > 0.42 || !sky(c[j]) { continue; } on[j] = true; start[j] = start[i]; q.push_back(j); } }
        let v: Vec<f32> = on.iter().map(|b| *b as u8 as f32).collect(); if v.iter().sum::<f32>() < (w * h) as f32 * 0.015 { return vec![0.0; self.w * self.h]; }
        (0..self.w * self.h).into_par_iter().map(|i| super::maps::sample(&v, w, h, ((i % self.w) as f32 + 0.5) / self.w as f32, ((i / self.w) as f32 + 0.5) / self.h as f32)).collect() }) }
    /// Places that are in focus in the photo itself, 0 to 1: clear edges and what lies close around them.
    fn crisp(&self) -> Vec<f32> {
        let (w, h) = (self.w, self.h); let v = &self.lum; let near = boxed(v, w, h, 1); let far = boxed(v, w, h, (w.max(h) / 260).max(3)); let e: Vec<f32> = (0..w * h).into_par_iter().map(|i| { let (x, y) = (i % w, i / w); if x == 0 || y == 0 || x + 1 >= w || y + 1 >= h { return 0.0; } let g = (v[i + 1] - v[i - 1]).hypot(v[i + w] - v[i - w]) * 0.5; let wide = (near[i] - far[i]).abs(); (g - 0.35 * wide).max(0.0) }).collect();
        // compared with the noise of the photo, which is everywhere
        let mut s: Vec<f32> = e.iter().step_by(11).copied().collect(); let k = s.len() / 2; let noise = *s.select_nth_unstable_by(k, |a, b| a.total_cmp(b)).1; let on: Vec<f32> = e.par_iter().map(|x| step(noise * 4.0 + 0.02, noise * 7.0 + 0.06, *x)).collect();
        // grows a little, so that a thin stem is whole, and follows the edges
        let r = (w.max(h) / 420).max(2); let g: Vec<f32> = boxed(&on, w, h, r).into_iter().map(|x| step(0.06, 0.24, x)).collect(); guided(v, &g, w, h, r * 2, 2e-4).into_iter().map(|x| x.clamp(0.0, 1.0)).collect()
    }
    /// The blurred background: how strong at every place (0 to 1) and how much of it is mixed in. Nothing at the distance of the subject, so its branch stays sharp, and nothing in front of it; more the farther it is behind. What is in focus in the photo has to be clearly farther away before it is blurred. Without the network for distances it is simply everything but the subject.
    pub fn blurred(&self) -> (Vec<f32>, Vec<f32>) {
        let back = self.behind(); let plain = |b: Vec<f32>| { let m = b.iter().map(|k| step(0.04, 0.8, *k)).collect(); (b, m) }; let Some((dw, dh, d)) = distance(&self.pic) else { return plain(back) }; let (w, h) = (self.w, self.h);
        let d: Vec<f32> = (0..w * h).into_par_iter().map(|i| super::maps::sample(&d, dw, dh, ((i % w) as f32 + 0.5) / w as f32, ((i / w) as f32 + 0.5) / h as f32)).collect(); let d = guided(&self.lum, &d, w, h, (w.max(h) / 260).max(2), 2e-4);
        let mid = |mut v: Vec<f32>, q: f32| { let k = ((v.len() - 1) as f32 * q) as usize; *v.select_nth_unstable_by(k, |a, b| a.total_cmp(b)).1 };
        let on: Vec<f32> = d.iter().zip(&back).step_by(3).filter(|x| *x.1 < 0.15).map(|x| *x.0).collect(); if on.len() < 12 { return plain(back); } let a = mid(on, 0.25); let all: Vec<f32> = d.iter().step_by(7).copied().collect(); let (lo, hi) = (mid(all.clone(), 0.02), mid(all, 0.98)); let span = (hi - lo).max(1e-3);
        // the network sees the subject at the very back: the simple way
        if a - lo < span * 0.1 { return plain(back); }
        let crisp = self.crisp(); let deep = a - lo; let c: Vec<f32> = d.par_iter().zip(&crisp).map(|(d, s)| { let from = 0.1 + 0.45 * s; (((a - d) / deep - from) / (0.92 - from)).clamp(0.0, 1.0).powf(0.7) }).collect(); let r = (w.max(h) / 700).max(1); let c = boxed(&c, w, h, r);
        let m = c.par_iter().zip(&back).map(|(c, k)| step(0.02, 0.3, *c) * step(0.04, 0.8, *k)).collect(); (c.iter().zip(&back).map(|(c, k)| c * k).collect(), m)
    }
    /// What lies behind bird or person, for the blurred background: hair and arms that the first network misses are left out too.
    pub fn behind(&self) -> Vec<f32> { let mut o = self.mask(&Mask::new("", Kind::Background)); if self.faces().iter().any(|f| f.b[2] > 0.03) { for i in [0, 1, 2, 3, 4] { for (o, b) in o.iter_mut().zip(self.body(i).iter()) { *o = o.min(1.0 - b); } } } o }
    pub fn faces(&self) -> &[Face] { self.people.get_or_init(|| people::faces(&self.pic, true)) }
    /// Width of the main face in pixels of the map; without a face a guess.
    pub fn face_size(&self) -> f32 { self.faces().iter().map(|f| f.b[2]).fold(0.0, f32::max).max(0.03) * self.w as f32 }
    /// 0 hair, 1 skin of the body, 2 skin of the face, 3 clothes, 4 glasses and jewels; the edges follow the photo.
    fn body(&self, i: usize) -> Soft { self.once(format!("body{i}"), || { let l = self.parts.get_or_init(|| people::parts(&self.pic, self.faces(), self.w, self.h).map(|p| p.v.map(Arc::new))); let Some(v) = l else { return vec![0.0; self.w * self.h] }; if i == 4 { return v[4].to_vec(); } let r = ((self.face_size() * 0.05) as usize).clamp(2, self.w.max(self.h) / 90); guided(&self.lum, &v[i], self.w, self.h, r, 6e-4).into_iter().map(|x| step(0.12, 0.88, x)).collect() }) }
    pub fn size(&self) -> (usize, usize) { (self.w, self.h) }
    pub fn face_skin(&self) -> Soft { self.body(2) } pub fn worn(&self) -> Soft { self.body(4) } pub fn clothes(&self) -> Soft { self.body(3) }
    /// Skin below the face only.
    pub fn body_skin(&self) -> Soft { self.once("bodyskin".into(), || { let (a, b) = (self.skin(), self.body(1)); a.iter().zip(b.iter()).map(|(a, b)| a.min(*b)).collect() }) }
    /// Skin of the face where lines may go: the fold between cheek and mouth yes, nostrils and the edge of the face no.
    pub fn wrinkle_skin(&self) -> Soft { self.once("lineskin".into(), || { let no = self.shape_of(|f, o| { let s = f.b[2] * self.w as f32; for l in [[48usize, 64, 98, 97, 2, 94, 19, 220], [278, 294, 327, 326, 2, 94, 19, 440]] { people::fill(o, self.w, self.h, &Self::points(f, &l), s * 0.004, s * 0.03); } }); let (a, b) = (self.skin(), self.body(2)); let r = ((self.face_size() * 0.015) as usize).max(1); let e = boxed(&b, self.w, self.h, r); (0..a.len()).map(|i| a[i].min(b[i]) * (1.0 - no[i]) * step(0.75, 1.0, e[i])).collect() }) }
    /// Middle colour (linear Rec. 2020) inside a shape, or of the skin of the face when no shape is given.
    pub fn mean_light(&self, l: &[[f32; 2]], f: &Face, _lips: bool) -> Option<[f32; 3]> { let (w, h) = (self.w, self.h); let mut m = vec![0f32; w * h]; let s = f.b[2] * w as f32; if l.is_empty() { let k = self.skin(); let b = self.body(2); for y in (f.b[1] * h as f32) as usize..(((f.b[1] + f.b[3]) * h as f32) as usize).min(h) { for x in (f.b[0].max(0.0) * w as f32) as usize..(((f.b[0] + f.b[2]) * w as f32) as usize).min(w) { m[y * w + x] = k[y * w + x] * b[y * w + x]; } } } else { people::fill(&mut m, w, h, l, -s * 0.01, s * 0.01); let t = self.mouth(); for (m, t) in m.iter_mut().zip(t.iter()) { *m *= 1.0 - t; } }
        let to = super::colour::mul(&super::colour::inv(&super::colour::R2020_XYZ), &super::colour::SRGB_XYZ); let mut a = [0f32; 4]; for (i, k) in m.iter().enumerate() { if *k > 0.05 { let q = self.pic.at(((i % w) * self.pic.w / w).min(self.pic.w - 1), ((i / w) * self.pic.h / h).min(self.pic.h - 1)); let c = super::colour::app(&to, [q[0], q[1], q[2]].map(|v| super::colour::eotf(v as f32 / 255.0))); for j in 0..3 { a[j] += c[j] * k; } a[3] += k; } } (a[3] > 2.0).then(|| [a[0] / a[3], a[1] / a[3], a[2] / a[3]]) }
    /// Left and right edge of a person at one height, starting from the middle; as parts of the width.
    pub fn edges_at(&self, c: [f32; 2], most: f32) -> Option<[f32; 2]> { let (w, h) = (self.w, self.h); let y = ((c[1] * h as f32) as usize).min(h - 1); let (a, b) = (self.body(1), self.body(3)); let on = |x: usize| { let i = y * w + x; a[i] + b[i] > 0.45 }; let x = ((c[0].clamp(0.0, 1.0) * w as f32) as usize).min(w - 1); if !on(x) { return None; } let n = (most * w as f32) as usize; let (mut l, mut r) = (x, x); while l > 0 && on(l - 1) && x - l < n { l -= 1; } while r + 1 < w && on(r + 1) && r - x < n { r += 1; } Some([l as f32 / w as f32, (r + 1) as f32 / w as f32]) }
    fn shape_of(&self, f: impl Fn(&Face, &mut Vec<f32>)) -> Vec<f32> { let mut o = vec![0f32; self.w * self.h]; for a in self.faces().iter().filter(|a| !a.mesh.is_empty()) { f(a, &mut o); } o }
    fn points(f: &Face, l: &[usize]) -> Vec<[f32; 2]> { l.iter().map(|i| f.mesh[*i]).collect() }
    fn eyes(&self) -> Soft { self.once("eyes".into(), || self.shape_of(|f, o| { let s = f.b[2] * self.w as f32; for e in &people::EYE { people::fill(o, self.w, self.h, &Self::points(f, e), s * 0.004, s * 0.018); } })) }
    fn lips(&self) -> Soft { self.once("lips".into(), || { let o = self.shape_of(|f, o| { let s = f.b[2] * self.w as f32; people::fill(o, self.w, self.h, &Self::points(f, &people::LIPS), 0.0, s * 0.025); }); let m = self.mouth(); o.iter().zip(m.iter()).map(|(a, b)| a * (1.0 - b)).collect() }) }
    fn mouth(&self) -> Soft { self.once("mouth".into(), || self.shape_of(|f, o| { let p = Self::points(f, &people::MOUTH); let s = f.b[2] * self.w as f32; if ((p[5][1] - p[15][1]) * self.h as f32).abs() > s * 0.018 { people::fill(o, self.w, self.h, &p, 0.0, s * 0.012); } })) }
    /// The bright places inside an open mouth that have little colour.
    fn teeth(&self) -> Soft { self.once("teeth".into(), || { let m = self.mouth(); m.par_iter().enumerate().map(|(i, m)| { if *m <= 0.0 { return 0.0; } let q = self.pic.at(((i % self.w) * self.pic.w / self.w).min(self.pic.w - 1), ((i / self.w) * self.pic.h / self.h).min(self.pic.h - 1)); let (r, g, b) = (q[0] as f32 / 255.0, q[1] as f32 / 255.0, q[2] as f32 / 255.0); let hi = r.max(g).max(b); let red = (r - g) / hi.max(0.01); m * step(0.2, 0.42, hi) * (1.0 - step(0.2, 0.36, red)) * (1.0 - step(0.45, 0.65, (hi - b) / hi.max(0.01))) }).collect() }) }
    fn under(&self) -> Soft { self.once("under".into(), || { let o = self.shape_of(|f, o| { if f.turned() < 0.88 { let s = f.b[2] * self.w as f32; for e in 0..2 { people::fill(o, self.w, self.h, &people::under(f, e), 0.0, s * 0.045); } } }); let k = self.body(4); o.iter().zip(k.iter()).map(|(a, b)| a * (1.0 - b)).collect() }) }
    /// Skin of face and body, without eyes, brows, lips and glasses.
    pub fn skin(&self) -> Soft { self.once("skin".into(), || { let no = self.shape_of(|f, o| { let s = f.b[2] * self.w as f32; for e in &people::EYE { people::fill(o, self.w, self.h, &Self::points(f, e), s * 0.018, s * 0.03); } for e in &people::BROWS { people::fill(o, self.w, self.h, &Self::points(f, e), s * 0.006, s * 0.03); } people::fill(o, self.w, self.h, &Self::points(f, &people::LIPS), s * 0.008, s * 0.03); }); let (a, b, c) = (self.body(1), self.body(2), self.body(4));
        // beard and stubble are much darker than the skin of this person: they keep their sharpness
        let mut l: Vec<f32> = (0..self.w * self.h).step_by(7).filter(|i| b[*i] > 0.8).map(|i| self.lum[i]).collect(); let m = if l.len() < 20 { 0.0 } else { let k = l.len() / 2; *l.select_nth_unstable_by(k, |a, b| a.total_cmp(b)).1 }; let soft = boxed(&self.lum, self.w, self.h, ((self.face_size() * 0.012) as usize).max(1));
        (0..self.w * self.h).into_par_iter().map(|i| (a[i] + b[i]).min(1.0) * (1.0 - no[i]) * (1.0 - c[i]) * step(0.3 * m, 0.52 * m + 1e-4, soft[i])).collect() }) }
    fn one(&self, k: &Kind) -> Soft {
        let (w, h) = (self.w, self.h); let long = w.max(h) as f32;
        let each = |f: &(dyn Fn(f32, f32, usize) -> f32 + Sync)| -> Soft { Arc::new((0..w * h).into_par_iter().map(|i| f((i % w) as f32 + 0.5, (i / w) as f32 + 0.5, i)).collect()) };
        match k {
            Kind::Subject => self.subject(), Kind::Background => Arc::new(self.subject().iter().map(|x| 1.0 - x).collect()), Kind::Sky => self.sky(), Kind::Skin => self.skin(), Kind::Eyes => self.eyes(), Kind::Face => self.body(2), Kind::UnderEyes => self.under(), Kind::Teeth => self.teeth(), Kind::Lips => self.lips(), Kind::Hair => self.body(0), Kind::Clothes => self.body(3),
            Kind::Object(b) => self.once(format!("{b:?}"), || self.cut_out([b[0].min(b[2]), b[1].min(b[3]), b[0].max(b[2]), b[1].max(b[3])], 0.04)),
            Kind::Rect(b, soft) => { let (x0, x1, y0, y1) = (b[0].min(b[2]) * w as f32, b[0].max(b[2]) * w as f32, b[1].min(b[3]) * h as f32, b[1].max(b[3]) * h as f32); let s = (soft * 0.5 * (x1 - x0).min(y1 - y0)).max(1.0); each(&|x, y, _| step(-s * 0.5, s * 0.5, (x - x0).min(x1 - x).min(y - y0).min(y1 - y))) }
            Kind::Circle(c, r, turn, soft) => { let (s, k) = turn.to_radians().sin_cos(); let (rx, ry) = ((r[0] * long).max(1.0), (r[1] * long).max(1.0)); let (cx, cy) = (c[0] * w as f32, c[1] * h as f32); let a = 1.0 - soft.clamp(0.02, 1.0); each(&|x, y, _| { let (x, y) = (x - cx, y - cy); 1.0 - step(a, 1.0, ((x * k + y * s) / rx).hypot((y * k - x * s) / ry)) }) }
            Kind::Linear(a, b) => { let (ax, ay, bx, by) = (a[0] * w as f32, a[1] * h as f32, b[0] * w as f32, b[1] * h as f32); let (dx, dy) = (bx - ax, by - ay); let n = (dx * dx + dy * dy).max(1.0); each(&|x, y, _| 1.0 - step(0.0, 1.0, ((x - ax) * dx + (y - ay) * dy) / n)) }
            Kind::Brush(l) => { let mut o = vec![0f32; w * h]; for s in l { let r = (s.size * long).max(0.7); let a = r * (1.0 - s.soft.clamp(0.02, 1.0)); let p: Vec<[f32; 2]> = s.pts.iter().map(|p| [p[0] * w as f32, p[1] * h as f32]).collect(); let mut t = vec![0f32; 0]; t.resize(w * h, 0.0); let two = |a: [f32; 2], b: [f32; 2]| (a, b); let seg: Vec<_> = if p.len() == 1 { vec![two(p[0], p[0])] } else { p.windows(2).map(|q| two(q[0], q[1])).collect() };
                for (p, q) in seg { let (dx, dy) = (q[0] - p[0], q[1] - p[1]); let n = (dx * dx + dy * dy).max(1e-6); for y in (p[1].min(q[1]) - r).max(0.0) as usize..((p[1].max(q[1]) + r) as usize + 1).min(h) { for x in (p[0].min(q[0]) - r).max(0.0) as usize..((p[0].max(q[0]) + r) as usize + 1).min(w) { let (u, v) = (x as f32 + 0.5 - p[0], y as f32 + 0.5 - p[1]); let k = ((u * dx + v * dy) / n).clamp(0.0, 1.0); let d = (u - k * dx).hypot(v - k * dy); if d < r { let m = 1.0 - step(a, r, d); let o = &mut t[y * w + x]; *o = o.max(m); } } } }
                for (o, t) in o.iter_mut().zip(&t) { *o = if s.erase { *o * (1.0 - t) } else { o.max(*t) }; } } Arc::new(o) }
            Kind::Luma(a, b, s) => { let s = s.max(0.01) * 0.5; each(&|_, _, i| { let l = self.lum[i]; step(a - s, *a + 1e-4, l) * (1.0 - step(*b - 1e-4, b + s, l)) }) }
            Kind::Color(c, r) => { let lab = Lab::new(); let (hx, cx) = (c[1].atan2(c[0]), c[0].hypot(c[1])); let to = super::colour::mul(&super::colour::inv(&super::colour::R2020_XYZ), &super::colour::SRGB_XYZ); let r = r.clamp(0.02, 1.0); each(&|x, y, _| { let p = self.pic.at(((x / w as f32 * self.pic.w as f32) as usize).min(self.pic.w - 1), ((y / h as f32 * self.pic.h as f32) as usize).min(self.pic.h - 1)); let l = lab.from(super::colour::app(&to, [p[0], p[1], p[2]].map(|v| super::colour::eotf(v as f32 / 255.0)))); let q = l[1].hypot(l[2]); let mut d = (l[2].atan2(l[1]) - hx).abs(); if d > std::f32::consts::PI { d = std::f32::consts::TAU - d; } let near = d * (q.min(cx) * 6.0).min(1.0) + (q - cx).abs() * 2.5; 1.0 - step(r * 0.5, r * 1.1, near) }) }
        }
    }
    /// The finished mask, 0 to 1, as large as the maps.
    pub fn mask(&self, m: &Mask) -> Vec<f32> {
        let mut o: Option<Vec<f32>> = None;
        for p in &m.parts { let v = self.one(&p.kind); let v: Vec<f32> = if p.invert { v.iter().map(|x| 1.0 - x).collect() } else { v.to_vec() }; o = Some(match o { None => if p.join == Join::Subtract { v.iter().map(|x| 1.0 - x).collect() } else { v }, Some(o) => o.iter().zip(&v).map(|(a, b)| match p.join { Join::Add => a.max(*b), Join::Subtract => a * (1.0 - b), Join::Overlap => a * b }).collect() }); }
        let mut o = o.unwrap_or_else(|| vec![0.0; self.w * self.h]);
        if m.edges { let r = (self.w.max(self.h) / 260).max(2); o = guided(&self.lum, &o, self.w, self.h, r, 4e-4).into_iter().map(|x| step(0.06, 0.94, x)).collect(); }
        if m.invert { for x in &mut o { *x = 1.0 - *x; } } let k = m.amount / 100.0; if k != 1.0 { for x in &mut o { *x = (*x * k).clamp(0.0, 1.0); } } o
    }
}
/// Three networks for the shape of the subject: U2NetP (inside the program, Apache-2.0), ISNet (comes along, Apache-2.0) and BiRefNet Lite (a download, MIT; needs much memory).
pub const BIG: &str = "subject-large.onnx"; pub const FINE: &str = "subject-fine.onnx";
fn find(n: &str) -> Option<std::path::PathBuf> { crate::brain::file(n).or_else(|| { let mut l = vec![crate::store::data_dir().join(n)]; if let Some(d) = crate::store::home() { l.insert(0, d.join(n)); } l.into_iter().find(|p| p.is_file()) }) }
pub fn big_file() -> Option<std::path::PathBuf> { find(BIG) } pub fn fine_file() -> Option<std::path::PathBuf> { find(FINE) }
/// 0 small, 1 ISNet, 2 BiRefNet Lite
static WANT: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(1);
pub fn use_net(n: u8) { WANT.store(n, std::sync::atomic::Ordering::Relaxed); }
/// Puts the person around the lost faces (boxes) into the cut that is there already.
fn person(s: &[f32], all: &[f32], lum: &[f32], w: usize, h: usize, lost: &[[f32; 4]], r: usize) -> Vec<f32> {
    let mut on = vec![false; w * h]; let mut q = vec![]; for b in lost { for y in ((b[1] + b[3] * 0.25) * h as f32).max(0.0) as usize..(((b[1] + b[3] * 0.75) * h as f32).max(0.0) as usize).min(h) { for x in ((b[0] + b[2] * 0.25) * w as f32).max(0.0) as usize..(((b[0] + b[2] * 0.75) * w as f32).max(0.0) as usize).min(w) { let i = y * w + x; if all[i] > 0.5 && !on[i] { on[i] = true; q.push(i); } } } }
    while let Some(i) = q.pop() { let (x, y) = (i % w, i / w); for j in [(x > 0).then(|| i - 1), (x + 1 < w).then_some(i + 1), (y > 0).then(|| i - w), (y + 1 < h).then_some(i + w)].into_iter().flatten() { if !on[j] && all[j] > 0.5 { on[j] = true; q.push(j); } } }
    // a person who is cut out well already stays exactly as he is
    let (mut n, mut gone) = (0usize, 0usize); for i in 0..w * h { if on[i] { n += 1; gone += (s[i] < 0.4) as usize; } } if gone * 4 < n.max(1) { return s.to_vec(); }
    let own: Vec<f32> = boxed(&on.iter().map(|o| *o as u8 as f32).collect::<Vec<_>>(), w, h, r * 2).into_iter().zip(all).map(|(n, a)| if n > 0.02 { *a } else { 0.0 }).collect(); guided(lum, &own, w, h, r, 6e-4).into_iter().zip(s).map(|(a, s)| s.max(step(0.25, 0.75, a))).collect()
}
fn shape(c: &Pic) -> Option<(usize, Vec<f32>)> {
    static S: OnceLock<Option<know::Net>> = OnceLock::new(); let want = WANT.load(std::sync::atomic::Ordering::Relaxed); let (mean, dev) = ([0.485, 0.456, 0.406], [0.229, 0.224, 0.225]);
    let data = |n: usize, mean: [f32; 3], dev: [f32; 3], full: bool| { let s = c.resized_with(n, n, fast_image_resize::FilterType::Bilinear); let top = if full { 255.0 } else { s.px.chunks_exact(4).flat_map(|p| p[..3].iter()).copied().max().unwrap_or(255).max(1) as f32 }; let mut d = vec![0f32; 3 * n * n]; for (i, p) in s.px.chunks_exact(4).enumerate() { for k in 0..3 { d[k * n * n + i] = (p[k] as f32 / top - mean[k]) / dev[k]; } } d };
    let even = |v: Vec<f32>| { let (a, b) = v.iter().fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(*x), b.max(*x))); v.into_iter().map(|x| (x - a) / (b - a).max(1e-6)).collect::<Vec<f32>>() };
    if want == 2 { if let Some(v) = fine_file().and_then(|f| crate::brain::ask(&f, &[1, 3, 1024, 1024], data(1024, mean, dev, true))).filter(|v| v.len() == 1024 * 1024) { return Some((1024, v.into_iter().map(|x| 1.0 / (1.0 + (-x).exp())).collect())); } }
    if want >= 1 { if let Some(v) = big_file().and_then(|f| crate::brain::ask(&f, &[1, 3, 1024, 1024], data(1024, [0.5; 3], [1.0; 3], false))).filter(|v| v.len() == 1024 * 1024) { return Some((1024, even(v))); } }
    let net = S.get_or_init(|| know::load(include_bytes!("../../assets/shape.onnx"), [1, 3, 320, 320])).as_ref()?; let o = know::run(net, [1, 3, 320, 320], &data(320, mean, dev, false))?; Some((320, even(o.into_iter().next().filter(|v| v.len() == 320 * 320)?)))
}
/// How near everything is (a large number = near), for the whole picture: width, height, numbers. Network: Depth Anything V2 Small (Apache-2.0).
pub fn distance(p: &Pic) -> Option<(usize, usize, Vec<f32>)> {
    let f = find("depth.onnx")?; let k = 770.0 / p.w.max(p.h) as f32; let n = |x: usize| (((x as f32 * k / 14.0).round() as usize) * 14).max(28); let (w, h) = (n(p.w), n(p.h)); let s = p.resized_with(w, h, fast_image_resize::FilterType::CatmullRom); let mut d = vec![0f32; 3 * w * h]; for (i, p) in s.px.chunks_exact(4).enumerate() { for (k, (m, v)) in [(0.485, 0.229), (0.456, 0.224), (0.406, 0.225)].into_iter().enumerate() { d[k * w * h + i] = (p[k] as f32 / 255.0 - m) / v; } }
    crate::brain::ask(&f, &[1, 3, h, w], d).filter(|v| v.len() == w * h).map(|v| (w, h, v))
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn a_lost_person_comes_back_but_the_leaves_do_not() { let (w, h) = (100, 100); let all: Vec<f32> = (0..w * h).map(|i| { let (x, y) = (i % w, i / w); if (40..70).contains(&x) && (30..90).contains(&y) || x < 15 && y < 15 { 1.0 } else { 0.0 } }).collect(); let o = person(&vec![0.0; w * h], &all, &all, w, h, &[[0.45, 0.35, 0.2, 0.2]], 2); assert!(o[60 * w + 55] > 0.95 && o[45 * w + 55] > 0.95); assert!(o[5 * w + 5] < 0.01 && o[60 * w + 20] < 0.01); let good: Vec<f32> = (0..w * h).map(|i| { let (x, y) = (i % w, i / w); if (42..68).contains(&x) && (32..90).contains(&y) { 1.0 } else { 0.0 } }).collect(); assert_eq!(person(&good, &all, &all, w, h, &[[0.45, 0.35, 0.2, 0.2]], 2), good); }
}

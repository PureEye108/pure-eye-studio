//! The detail editor: a picture made of layers. Pixels lie in squares of 256 that are shared between the steps of undo, so a step costs only what was changed.
pub mod brush; pub mod file; pub mod filter; pub mod psd; pub mod select;
use crate::{decode::Pic, edit};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, OnceLock};

pub const T: usize = 256;
/// One square with its smaller copies (128, 64, 32, 16, 8), made when they are needed.
pub struct Tile { pub px: Vec<u8>, small: OnceLock<Vec<Vec<u8>>> }
impl Tile { pub fn new(px: Vec<u8>) -> Arc<Tile> { Arc::new(Tile { px, small: OnceLock::new() }) } }
pub const LEVELS: usize = 5;
/// Pixels with N numbers each (4: colour and alpha, 1: mask). A missing square is empty.
#[derive(Clone)] pub struct Grid<const N: usize> { pub w: usize, pub h: usize, pub t: Vec<Option<Arc<Tile>>>, pub empty: u8 }
impl<const N: usize> Grid<N> {
    pub fn new(w: usize, h: usize, empty: u8) -> Self { Grid { w, h, t: vec![None; w.div_ceil(T) * h.div_ceil(T)], empty } }
    pub fn cols(&self) -> usize { self.w.div_ceil(T) }
    pub fn from_fn(w: usize, h: usize, f: impl Fn(usize, usize) -> [u8; N] + Sync) -> Self { let mut g = Self::new(w, h, 0); let c = g.cols(); g.t.par_iter_mut().enumerate().for_each(|(i, t)| { let (x0, y0) = (i % c * T, i / c * T); let mut p = vec![0u8; T * T * N]; let mut some = false; for y in 0..T.min(h - y0) { for x in 0..T.min(w - x0) { let v = f(x0 + x, y0 + y); if v[N - 1] != 0 { some = true; } p[(y * T + x) * N..][..N].copy_from_slice(&v); } } if some { *t = Some(Tile::new(p)); } }); g }
    #[inline(always)] pub fn at(&self, x: isize, y: isize) -> [u8; N] { if x < 0 || y < 0 || x >= self.w as isize || y >= self.h as isize { return [self.empty; N]; } let (x, y) = (x as usize, y as usize); match &self.t[y / T * self.cols() + x / T] { Some(t) => t.px[((y % T) * T + x % T) * N..][..N].try_into().unwrap(), None => [self.empty; N] } }
    fn small(t: &Tile, l: usize) -> &[u8] {
        if l == 0 { return &t.px; } &t.small.get_or_init(|| { let mut o: Vec<Vec<u8>> = vec![]; let mut s = T; for k in 0..LEVELS { let d = s / 2; let mut q = vec![0u8; d * d * N]; { let p: &[u8] = if k == 0 { &t.px } else { &o[k - 1] }; for y in 0..d { for x in 0..d { let i = [(y * 2 * s + x * 2) * N, (y * 2 * s + x * 2 + 1) * N, ((y * 2 + 1) * s + x * 2) * N, ((y * 2 + 1) * s + x * 2 + 1) * N]; let r = &mut q[(y * d + x) * N..][..N];
            if N == 4 { let a: u32 = i.iter().map(|i| p[i + 3] as u32).sum(); if a > 0 { for c in 0..3 { r[c] = ((i.iter().map(|i| p[i + c] as u32 * p[i + 3] as u32).sum::<u32>() + a / 2) / a) as u8; } r[3] = ((a + 2) / 4) as u8; } } else { r[0] = ((i.iter().map(|i| p[*i] as u32).sum::<u32>() + 2) / 4) as u8; } } } } o.push(q); s = d; } o })[l - 1]
    }
    /// A row of pixels at a smaller size: 2^l pixels become one. Outside is empty.
    pub fn row(&self, l: usize, x0: isize, y: isize, o: &mut [u8]) {
        let s = T >> l; let (w, h) = ((self.w >> l).max(1) as isize, (self.h >> l).max(1) as isize); let n = (o.len() / N) as isize; if y < 0 || y >= h { o.fill(self.empty); return; } let c = self.cols(); let mut i = 0isize;
        while i < n { let x = x0 + i; if x < 0 { let k = (-x).min(n - i); o[i as usize * N..(i + k) as usize * N].fill(self.empty); i += k; continue; } if x >= w { o[i as usize * N..].fill(self.empty); break; } let (tx, off) = (x as usize / s, x as usize % s); let k = ((s - off) as isize).min(n - i).min(w - x) as usize; let q = &mut o[i as usize * N..][..k * N]; match self.t.get(y as usize / s * c + tx).and_then(|t| t.as_ref()) { Some(t) => q.copy_from_slice(&Self::small(t, l)[((y as usize % s) * s + off) * N..][..k * N]), None => q.fill(self.empty) } i += k as isize; }
    }
    /// Changes all pixels in a box; squares are worked on at the same time. f(x, y, pixel)
    pub fn change(&mut self, b: [isize; 4], f: impl Fn(usize, usize, &mut [u8]) + Sync) { let b = [b[0].max(0) as usize, b[1].max(0) as usize, b[2].clamp(0, self.w as isize) as usize, b[3].clamp(0, self.h as isize) as usize]; if b[0] >= b[2] || b[1] >= b[3] { return; } let (c, e) = (self.cols(), self.empty); self.t.par_iter_mut().enumerate().for_each(|(i, t)| { let (x0, y0) = (i % c * T, i / c * T); if x0 >= b[2] || y0 >= b[3] || x0 + T <= b[0] || y0 + T <= b[1] { return; } let mut p = match t { Some(t) => t.px.clone(), None => vec![e; T * T * N] }; for y in b[1].max(y0)..b[3].min(y0 + T) { for x in b[0].max(x0)..b[2].min(x0 + T) { f(x, y, &mut p[((y - y0) * T + x - x0) * N..][..N]); } } *t = if p.iter().skip(N - 1).step_by(N).all(|v| *v == e) && (N == 1 || e == 0) { None } else { Some(Tile::new(p)) }; }); }
    pub fn whole(&self) -> [isize; 4] { [0, 0, self.w as isize, self.h as isize] }
    /// The box that holds everything that is not empty, exact to the pixel.
    pub fn bounds(&self) -> Option<[isize; 4]> { let c = self.cols(); self.t.par_iter().enumerate().filter_map(|(i, t)| { let t = t.as_ref()?; let (x0, y0) = ((i % c * T) as isize, (i / c * T) as isize); let mut b: Option<[isize; 4]> = None; for y in 0..T { for x in 0..T { if t.px[(y * T + x) * N + N - 1] != self.empty { let (x, y) = (x0 + x as isize, y0 + y as isize); let q = b.get_or_insert([x, y, x + 1, y + 1]); *q = [q[0].min(x), q[1].min(y), q[2].max(x + 1), q[3].max(y + 1)]; } } } b }).reduce_with(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]) }
}
pub type Colours = Grid<4>; pub type Soft = Grid<1>;
impl Colours {
    pub fn from_pic(p: &Pic) -> Colours { Grid::from_fn(p.w, p.h, |x, y| p.px[(y * p.w + x) * 4..][..4].try_into().unwrap()) }
    pub fn pic(&self, b: [isize; 4]) -> Pic { let (w, h) = ((b[2] - b[0]).max(1) as usize, (b[3] - b[1]).max(1) as usize); let mut px = vec![0u8; w * h * 4]; px.par_chunks_mut(w * 4).enumerate().for_each(|(y, r)| self.row(0, b[0], b[1] + y as isize, r)); Pic { w, h, px } }
}
impl Soft { pub fn values(&self, b: [isize; 4]) -> Vec<u8> { let (w, h) = ((b[2] - b[0]).max(1) as usize, (b[3] - b[1]).max(1) as usize); let mut v = vec![0u8; w * h]; v.par_chunks_mut(w).enumerate().for_each(|(y, r)| self.row(0, b[0], b[1] + y as isize, r)); v } }

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)] pub enum Blend { Normal, Darken, Multiply, ColorBurn, Lighten, Screen, ColorDodge, Overlay, SoftLight, HardLight, LinearLight, Difference, Hue, Saturation, Color, Luminosity }
pub const BLENDS: [(Blend, &str, &[u8; 4]); 16] = [(Blend::Normal, "Normal", b"norm"), (Blend::Darken, "Darken", b"dark"), (Blend::Multiply, "Multiply", b"mul "), (Blend::ColorBurn, "Colour burn", b"idiv"), (Blend::Lighten, "Lighten", b"lite"), (Blend::Screen, "Screen", b"scrn"), (Blend::ColorDodge, "Colour dodge", b"div "), (Blend::Overlay, "Overlay", b"over"), (Blend::SoftLight, "Soft light", b"sLit"), (Blend::HardLight, "Hard light", b"hLit"), (Blend::LinearLight, "Linear light", b"lLit"), (Blend::Difference, "Difference", b"diff"), (Blend::Hue, "Hue", b"hue "), (Blend::Saturation, "Saturation", b"sat "), (Blend::Color, "Colour", b"colr"), (Blend::Luminosity, "Brightness only", b"lum ")];
#[inline(always)] fn lum(c: [f32; 3]) -> f32 { 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2] }
#[inline(always)] fn with_lum(c: [f32; 3], l: f32) -> [f32; 3] { let d = l - lum(c); let c = c.map(|x| x + d); let l = lum(c); let (n, x) = (c[0].min(c[1]).min(c[2]), c[0].max(c[1]).max(c[2])); let c = if n < 0.0 { c.map(|v| l + (v - l) * l / (l - n)) } else { c }; if x > 1.0 { c.map(|v| l + (v - l) * (1.0 - l) / (x - l)) } else { c } }
#[inline(always)] fn sat(c: [f32; 3]) -> f32 { c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2]) }
#[inline(always)] fn with_sat(c: [f32; 3], s: f32) -> [f32; 3] { let (n, x) = (c[0].min(c[1]).min(c[2]), c[0].max(c[1]).max(c[2])); if x - n < 1e-6 { [0.0; 3] } else { c.map(|v| (v - n) * s / (x - n)) } }
/// b: what lies below, s: this layer.
#[inline(always)] pub fn mix(m: Blend, b: [f32; 3], s: [f32; 3]) -> [f32; 3] {
    let e = |f: fn(f32, f32) -> f32| [f(b[0], s[0]), f(b[1], s[1]), f(b[2], s[2])];
    match m { Blend::Normal => s, Blend::Darken => e(|b, s| b.min(s)), Blend::Multiply => e(|b, s| b * s), Blend::ColorBurn => e(|b, s| if b >= 1.0 { 1.0 } else if s <= 0.0 { 0.0 } else { 1.0 - ((1.0 - b) / s).min(1.0) }), Blend::Lighten => e(|b, s| b.max(s)), Blend::Screen => e(|b, s| b + s - b * s), Blend::ColorDodge => e(|b, s| if b <= 0.0 { 0.0 } else if s >= 1.0 { 1.0 } else { (b / (1.0 - s)).min(1.0) }),
        Blend::Overlay => e(|b, s| if b <= 0.5 { 2.0 * b * s } else { 1.0 - 2.0 * (1.0 - b) * (1.0 - s) }), Blend::HardLight => e(|b, s| if s <= 0.5 { 2.0 * b * s } else { 1.0 - 2.0 * (1.0 - b) * (1.0 - s) }), Blend::SoftLight => e(|b, s| if s <= 0.5 { b - (1.0 - 2.0 * s) * b * (1.0 - b) } else { let d = if b <= 0.25 { ((16.0 * b - 12.0) * b + 4.0) * b } else { b.sqrt() }; b + (2.0 * s - 1.0) * (d - b) }), Blend::LinearLight => e(|b, s| (b + 2.0 * s - 1.0).clamp(0.0, 1.0)), Blend::Difference => e(|b, s| (b - s).abs()),
        Blend::Hue => with_lum(with_sat(s, sat(b)), lum(b)), Blend::Saturation => with_lum(with_sat(b, sat(s)), lum(b)), Blend::Color => with_lum(s, lum(b)), Blend::Luminosity => with_lum(b, lum(s)) }
}

/// An adjustment that changes everything below it. All sliders go from -100 to 100 unless told otherwise.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Adj { Light { bright: f32, contrast: f32 }, /// black 0-250, middle 0.1-5, white 5-255
    Levels { lo: f32, mid: f32, hi: f32 }, Curves([Vec<(f32, f32)>; 4]), Hue { hue: f32, sat: f32, light: f32 }, Vibrance { vib: f32, sat: f32 }, /// red, green, blue for shadows, middle, highlights
    Balance([[f32; 3]; 3]), BlackWhite([f32; 3]), Exposure { ev: f32, gamma: f32 }, Invert }
impl Adj {
    pub fn all() -> [(Adj, &'static str); 9] { [(Adj::Light { bright: 0.0, contrast: 0.0 }, "Brightness and contrast"), (Adj::Levels { lo: 0.0, mid: 1.0, hi: 255.0 }, "Levels"), (Adj::Curves(Default::default()), "Curves"), (Adj::Exposure { ev: 0.0, gamma: 1.0 }, "Exposure"), (Adj::Hue { hue: 0.0, sat: 0.0, light: 0.0 }, "Hue and saturation"), (Adj::Vibrance { vib: 0.0, sat: 0.0 }, "Vibrance"), (Adj::Balance([[0.0; 3]; 3]), "Colour balance"), (Adj::BlackWhite([30.0, 59.0, 11.0]), "Black and white"), (Adj::Invert, "Negative")] }
    /// Tables for the parts that work on each colour alone.
    fn ready(&self) -> Ready<'_> { let t = |f: &dyn Fn(f32, usize) -> f32| Some(Box::new([0, 1, 2].map(|c| { let mut o = [0f32; 1025]; for (i, o) in o.iter_mut().enumerate() { *o = f(i as f32 / 1024.0, c).clamp(0.0, 1.0); } o }))); let table = match self { Adj::Light { bright, contrast } => { let k = contrast / 100.0; let k = if k > 0.0 { 1.0 + k * 1.6 } else { 1.0 + k * 0.85 }; let g = 2f32.powf(-bright / 100.0 * 1.1); t(&|x, _| (x.powf(g) - 0.5) * k + 0.5) } Adj::Levels { lo, mid, hi } => { let (l, h) = (lo / 255.0, (hi / 255.0).max(lo / 255.0 + 0.004)); t(&|x, _| ((x - l) / (h - l)).clamp(0.0, 1.0).powf(1.0 / mid.max(0.05))) } Adj::Curves(c) => { let c: Vec<[u8; 256]> = c.iter().map(|p| edit::curve_table(p)).collect(); let at = |k: usize, x: f32| { let f = x.clamp(0.0, 1.0) * 255.0; let i = f as usize; let a = c[k][i] as f32; (a + (c[k][(i + 1).min(255)] as f32 - a) * (f - i as f32)) / 255.0 }; t(&|x, i| at(i + 1, at(0, x))) } Adj::Exposure { ev, gamma } => { let k = 2f32.powf(*ev); t(&|x, _| (x.powf(2.2) * k).min(1.0).powf(1.0 / 2.2 / gamma.max(0.05))) }
        Adj::Balance(b) => t(&|x, c| { let s = (1.0 - x * 2.2).clamp(0.0, 1.0); let h = (x * 2.2 - 1.2).clamp(0.0, 1.0); let m = 1.0 - s - h; x + (b[0][c] * s + b[1][c] * m + b[2][c] * h) / 100.0 * 0.28 * (4.0 * x * (1.0 - x) * 0.7 + 0.3) }), Adj::Invert => t(&|x, _| 1.0 - x), _ => None }; Ready { a: self, table } }
}
struct Ready<'a> { a: &'a Adj, table: Option<Box<[[f32; 1025]; 3]>> }
impl Ready<'_> { #[inline(always)] fn run(&self, c: [f32; 3]) -> [f32; 3] { if let Some(t) = &self.table { return [0, 1, 2].map(|i| { let f = c[i].clamp(0.0, 1.0) * 1024.0; let k = (f as usize).min(1023); t[i][k] + (t[i][k + 1] - t[i][k]) * (f - k as f32) }); }
    match self.a { Adj::Hue { hue, sat, light } => { let y = lum(c); let (s, k) = hue.to_radians().sin_cos(); let (u, v) = (c[0] - y, c[2] - y); let m = 1.0 + if *sat > 0.0 { sat / 100.0 * 1.5 } else { sat / 100.0 }; let turned = if *hue != 0.0 { let q = 0.57735 * s; let p = (1.0 - k) / 3.0; [c[0] * (k + p) + c[1] * (p - q) + c[2] * (p + q), c[0] * (p + q) + c[1] * (k + p) + c[2] * (p - q), c[0] * (p - q) + c[1] * (p + q) + c[2] * (k + p)] } else { c }; let _ = (u, v); let t = turned.map(|x| y + (x - lum(turned)) * m); let l = light / 100.0; t.map(|x| (if l > 0.0 { x + (1.0 - x) * l } else { x * (1.0 + l) }).clamp(0.0, 1.0)) }
        Adj::Vibrance { vib, sat: s } => { let y = lum(c); let q = sat(c); let k = (1.0 + vib / 100.0 * 1.3 * (1.0 - q).powi(2)) * (1.0 + s / 100.0); c.map(|x| (y + (x - y) * k.max(0.0)).clamp(0.0, 1.0)) } Adj::BlackWhite(w) => { let y = ((c[0] * w[0] + c[1] * w[1] + c[2] * w[2]) / 100.0).clamp(0.0, 1.0); [y; 3] } _ => c } } }

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)] pub struct Words { pub text: String, pub size: f32, pub col: [u8; 3], pub bold: bool, pub shadow: bool }
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)] pub enum Kind { Pixels, Adjust(Adj), Text(Words) }
#[derive(Clone)] pub struct Layer { pub name: String, pub on: bool, pub alpha: f32, pub blend: Blend, /// shows only where the layer below has pixels
    pub clip: bool, pub kind: Kind, pub px: Colours, pub x: isize, pub y: isize, pub mask: Option<Soft>, pub mask_on: bool }
impl Layer {
    pub fn pixels(name: &str, px: Colours) -> Layer { Layer { name: name.into(), on: true, alpha: 1.0, blend: Blend::Normal, clip: false, kind: Kind::Pixels, px, x: 0, y: 0, mask: None, mask_on: true } }
    pub fn adjust(name: &str, a: Adj) -> Layer { Layer { kind: Kind::Adjust(a), ..Layer::pixels(name, Grid::new(1, 1, 0)) } }
    pub fn words(w: Words, x: isize, y: isize) -> Layer { let p = edit::text(&w.text, w.size, [w.col[0], w.col[1], w.col[2], 255], w.bold, w.shadow); Layer { x, y, px: Colours::from_pic(&p), ..Layer::pixels(&w.text.chars().take(24).collect::<String>(), Grid::new(1, 1, 0)) }.with(Kind::Text(w)) }
    fn with(mut self, k: Kind) -> Layer { self.kind = k; self }
    /// Everything except the pixels.
    fn head(&self) -> (bool, f32, Blend, bool, &Kind, isize, isize, bool, bool, usize, usize) { (self.on, self.alpha, self.blend, self.clip, &self.kind, self.x, self.y, self.mask.is_some(), self.mask_on, self.px.w, self.px.h) }
}
#[derive(Clone)] pub struct Doc { pub w: usize, pub h: usize, pub layers: Vec<Layer>, pub cur: usize, /// the mask of the layer is painted, not its pixels
    pub on_mask: bool, pub sel: Option<Soft> }
impl Doc {
    pub fn new(p: &Pic, name: &str) -> Doc { Doc { w: p.w, h: p.h, layers: vec![Layer::pixels(name, Colours::from_pic(p))], cur: 0, on_mask: false, sel: None } }
    pub fn layer(&self) -> Option<&Layer> { self.layers.get(self.cur) }
    pub fn all(&self) -> [isize; 4] { [0, 0, self.w as isize, self.h as isize] }
    /// Puts a layer above the present one.
    pub fn add(&mut self, l: Layer) { let i = if self.layers.is_empty() { 0 } else { self.cur + 1 }; self.layers.insert(i, l); self.cur = i; self.on_mask = false; }
    pub fn remove(&mut self) -> bool { if self.layers.len() < 2 { return false; } self.layers.remove(self.cur); self.cur = self.cur.saturating_sub(1); self.on_mask = false; if let Some(l) = self.layers.first_mut() { l.clip = false; } true }
    /// The finished picture, or its lower `n` layers. b: box in pixels of the level.
    pub fn compose(&self, lv: usize, b: [isize; 4], n: usize) -> Pic {
        let (w, h) = ((b[2] - b[0]).max(1) as usize, (b[3] - b[1]).max(1) as usize); let mut px = vec![0u8; w * h * 4]; let ready: Vec<Option<Ready>> = self.layers.iter().map(|l| if let Kind::Adjust(a) = &l.kind { Some(a.ready()) } else { None }).collect(); let (dw, dh) = ((self.w >> lv).max(1) as isize, (self.h >> lv).max(1) as isize);
        px.par_chunks_mut(w * 4).enumerate().for_each_init(|| (vec![[0f32; 4]; w], vec![0u8; w * 4], vec![255u8; w], vec![0f32; w]), |(acc, src, mk, base), (y, out)| {
            let y = b[1] + y as isize; if y < 0 || y >= dh { return; } acc.fill([0.0; 4]); base.fill(1.0);
            for (l, r) in self.layers.iter().zip(&ready).take(n) { if !l.on || l.alpha <= 0.0 { if !l.clip { base.fill(0.0); } continue; }
                match l.mask.as_ref().filter(|_| l.mask_on) { Some(m) => m.row(lv, b[0], y, mk), None => mk.fill(255) }
                if let Some(r) = r { for x in 0..w { let a = mk[x] as f32 / 255.0 * l.alpha * if l.clip { base[x] } else { 1.0 }; let q = &mut acc[x]; if a <= 0.0 || q[3] <= 0.0 { continue; } let c = [q[0], q[1], q[2]]; let mut s = r.run(c); if l.blend != Blend::Normal { s = mix(l.blend, c, s); } for i in 0..3 { q[i] = c[i] + (s[i] - c[i]) * a; } } continue; }
                l.px.row(lv, b[0] - (l.x >> lv), y - (l.y >> lv), src);
                for x in 0..w { let s = &src[x * 4..][..4]; let own = s[3] as f32 / 255.0 * mk[x] as f32 / 255.0; let a = own * l.alpha * if l.clip { base[x] } else { 1.0 }; if !l.clip { base[x] = own; } if a <= 0.0 { continue; } let c = [s[0] as f32 / 255.0, s[1] as f32 / 255.0, s[2] as f32 / 255.0]; let q = &mut acc[x]; if a >= 1.0 && l.blend == Blend::Normal { *q = [c[0], c[1], c[2], 1.0]; continue; } let ab = q[3]; let cb = [q[0], q[1], q[2]]; let m = if l.blend == Blend::Normal || ab <= 0.0 { c } else { mix(l.blend, cb, c) }; let ao = a + ab * (1.0 - a); for i in 0..3 { q[i] = (a * (1.0 - ab) * c[i] + a * ab * m[i] + (1.0 - a) * ab * cb[i]) / ao; } q[3] = ao; }
            }
            for x in 0..w { if b[0] + x as isize >= dw || b[0] + (x as isize) < 0 { continue; } let q = acc[x]; for i in 0..3 { out[x * 4 + i] = (q[i] * 255.0 + 0.5) as u8; } out[x * 4 + 3] = (q[3] * 255.0 + 0.5) as u8; }
        }); Pic { w, h, px }
    }
    pub fn picture(&self) -> Pic { self.compose(0, self.all(), usize::MAX) }
    /// A small copy with a long side of at most `long`.
    pub fn small(&self, long: usize) -> Pic { let mut l = 0; while l < LEVELS && (self.w.max(self.h) >> (l + 1)) >= long { l += 1; } let p = self.compose(l, [0, 0, (self.w >> l).max(1) as isize, (self.h >> l).max(1) as isize], usize::MAX); let (w, h) = p.fit(long, long); if w < p.w { p.resized(w, h) } else { p } }
    /// What has to be drawn again after a change: nothing, some boxes, or everything (None).
    pub fn changed(&self, old: &Doc) -> Option<Vec<[isize; 4]>> {
        if (self.w, self.h, self.layers.len()) != (old.w, old.h, old.layers.len()) { return None; } let mut o = vec![]; let t = T as isize;
        for (a, b) in self.layers.iter().zip(&old.layers) { if a.head() != b.head() { return None; } let c = a.px.cols(); for (i, (p, q)) in a.px.t.iter().zip(&b.px.t).enumerate() { if !same(p, q) { let (x, y) = ((i % c) as isize * t + a.x, (i / c) as isize * t + a.y); o.push([x, y, x + t, y + t]); } } if let (Some(m), Some(n)) = (&a.mask, &b.mask) { let c = m.cols(); for (i, (p, q)) in m.t.iter().zip(&n.t).enumerate() { if !same(p, q) { let (x, y) = ((i % c) as isize * t, (i / c) as isize * t); o.push([x, y, x + t, y + t]); } } } if o.len() > 400 { return None; } }
        o.sort(); o.dedup(); Some(o)
    }
    /// This layer and the one below become one.
    pub fn merge_down(&mut self) -> bool { if self.cur == 0 { return false; } let i = self.cur; let (lo, hi) = (self.layers[i - 1].clone(), self.layers[i].clone()); let plain = Layer { alpha: 1.0, blend: Blend::Normal, clip: false, on: true, ..lo.clone() }; let d = Doc { w: self.w, h: self.h, layers: vec![plain, Layer { clip: false, on: true, ..hi }], cur: 0, on_mask: false, sel: None }; if matches!(lo.kind, Kind::Adjust(_)) { return false; } let p = d.compose(0, d.all(), 2); self.layers[i - 1] = Layer { px: Colours::from_pic(&p), x: 0, y: 0, mask: None, kind: Kind::Pixels, ..lo }; self.layers.remove(i); self.cur = i - 1; self.on_mask = false; true }
    pub fn flatten(&mut self) { let p = self.picture(); self.layers = vec![Layer::pixels("Photo", Colours::from_pic(&p))]; self.cur = 0; self.on_mask = false; }
    /// Cuts the whole picture to a box.
    pub fn crop(&mut self, b: [isize; 4]) { let b = [b[0].max(0), b[1].max(0), b[2].min(self.w as isize), b[3].min(self.h as isize)]; if b[2] - b[0] < 2 || b[3] - b[1] < 2 { return; } self.w = (b[2] - b[0]) as usize; self.h = (b[3] - b[1]) as usize; for l in &mut self.layers { l.x -= b[0]; l.y -= b[1]; if let Some(m) = &mut l.mask { *m = shifted(m, self.w, self.h, b[0], b[1]); } } self.sel = None; }
    /// Turns, scales and moves the present layer around its middle. The mask stays where it is.
    pub fn transform(&mut self, t: &Turn) { let Some(l) = self.layers.get_mut(self.cur) else { return }; if matches!(l.kind, Kind::Adjust(_)) { return; } let src = l.px.clone(); let Some(sb) = src.bounds() else { return }; let c = [(sb[0] + sb[2]) as f32 / 2.0, (sb[1] + sb[3]) as f32 / 2.0]; let q = t.corners([(sb[2] - sb[0]) as f32, (sb[3] - sb[1]) as f32], [c[0] + l.x as f32, c[1] + l.y as f32]); let f = |i: usize, m: bool| q.iter().map(|p| p[i]).fold(if m { f32::MIN } else { f32::MAX }, |a, b| if m { a.max(b) } else { a.min(b) }); let (x0, y0, x1, y1) = (f(0, false).floor() as isize - 1, f(1, false).floor() as isize - 1, f(0, true).ceil() as isize + 1, f(1, true).ceil() as isize + 1); let (w, h) = ((x1 - x0).clamp(1, 60000) as usize, (y1 - y0).clamp(1, 60000) as usize); if w * h > 400_000_000 { return; }
        let (sn, cs) = t.angle.to_radians().sin_cos(); let (sx, sy) = (if t.sx == 0.0 { 0.001 } else { t.sx }, if t.sy == 0.0 { 0.001 } else { t.sy }); let mid = [c[0] + l.x as f32 + t.dx, c[1] + l.y as f32 + t.dy]; let lv = (1.0 / sx.abs().max(sy.abs())).log2().floor().clamp(0.0, LEVELS as f32) as usize; let k = 1.0 / (1 << lv) as f32; let small = if lv > 0 { let (a, b) = ((src.w >> lv).max(1), (src.h >> lv).max(1)); let mut p = Pic { w: a, h: b, px: vec![0; a * b * 4] }; p.px.par_chunks_mut(a * 4).enumerate().for_each(|(y, r)| src.row(lv, 0, y as isize, r)); Colours::from_pic(&p) } else { src };
        l.px = Grid::from_fn(w, h, |x, y| { let (px, py) = (x as f32 + 0.5 + x0 as f32 - mid[0], y as f32 + 0.5 + y0 as f32 - mid[1]); let (u, v) = ((px * cs + py * sn) / sx, (-px * sn + py * cs) / sy); let (u, v) = ((u + c[0]) * k - 0.5, (v + c[1]) * k - 0.5); let (i, j) = (u.floor(), v.floor()); let (fx, fy) = (u - i, v - j); let mut o = [0f32; 4]; for (dx, dy, m) in [(0, 0, (1.0 - fx) * (1.0 - fy)), (1, 0, fx * (1.0 - fy)), (0, 1, (1.0 - fx) * fy), (1, 1, fx * fy)] { let p = small.at(i as isize + dx, j as isize + dy); let a = p[3] as f32 * m; for n in 0..3 { o[n] += p[n] as f32 * a; } o[3] += a; } if o[3] < 0.5 { [0; 4] } else { [(o[0] / o[3] + 0.5) as u8, (o[1] / o[3] + 0.5) as u8, (o[2] / o[3] + 0.5) as u8, (o[3] + 0.5) as u8] } }); l.x = x0; l.y = y0; if matches!(l.kind, Kind::Text(_)) && (t.angle != 0.0 || t.sx != 1.0 || t.sy != 1.0) { l.kind = Kind::Pixels; } }
}
/// Move, size and turn of a layer that is being transformed.
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Turn { pub dx: f32, pub dy: f32, pub sx: f32, pub sy: f32, pub angle: f32 }
impl Default for Turn { fn default() -> Self { Turn { dx: 0.0, dy: 0.0, sx: 1.0, sy: 1.0, angle: 0.0 } } }
impl Turn { /// The corners of a box of this size around a middle, after the change.
    pub fn corners(&self, s: [f32; 2], c: [f32; 2]) -> [[f32; 2]; 4] { let (sn, cs) = self.angle.to_radians().sin_cos(); [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(a, b)| { let (x, y) = (a * s[0] * self.sx, b * s[1] * self.sy); [c[0] + self.dx + x * cs - y * sn, c[1] + self.dy + x * sn + y * cs] }) } }
fn same(a: &Option<Arc<Tile>>, b: &Option<Arc<Tile>>) -> bool { match (a, b) { (None, None) => true, (Some(a), Some(b)) => Arc::ptr_eq(a, b), _ => false } }
/// A mask seen from another corner.
pub fn shifted(m: &Soft, w: usize, h: usize, dx: isize, dy: isize) -> Soft { let e = m.empty; let mut g = Soft::new(w, h, e); let all = g.whole(); g.change(all, |x, y, p| p[0] = m.at(x as isize + dx, y as isize + dy)[0]); g }

#[cfg(test)] pub mod tests {
    use super::*;
    pub fn photo(w: usize, h: usize) -> Pic { let mut p = Pic::new(w, h, [0, 0, 0, 255]); for y in 0..h { for x in 0..w { let i = (y * w + x) * 4; p.px[i] = (x * 255 / w) as u8; p.px[i + 1] = (y * 255 / h) as u8; p.px[i + 2] = 90; } } p }
    #[test] fn a_photo_comes_out_as_it_went_in() { let p = photo(700, 300); let d = Doc::new(&p, "a"); assert!(d.picture().px == p.px); let s = d.small(100); assert_eq!((s.w, s.h), (100, 43)); }
    #[test] fn layers_mix() { let mut d = Doc::new(&Pic::new(300, 300, [200, 100, 50, 255]), "a"); d.add(Layer { alpha: 0.5, ..Layer::pixels("b", Colours::from_pic(&Pic::new(300, 300, [0, 0, 0, 255]))) }); assert_eq!(d.picture().at(10, 10), [100, 50, 25, 255]); d.layers[1].blend = Blend::Multiply; d.layers[1].alpha = 1.0; assert_eq!(d.picture().at(299, 299), [0, 0, 0, 255]); d.layers[1].on = false; assert_eq!(d.picture().at(5, 5), [200, 100, 50, 255]); }
    #[test] fn clip_and_mask() { let mut d = Doc::new(&Pic::new(300, 40, [10, 10, 10, 255]), "a"); d.add(Layer::pixels("half", Grid::from_fn(300, 40, |x, _| if x < 150 { [200, 0, 0, 255] } else { [0; 4] }))); d.add(Layer { clip: true, ..Layer::pixels("c", Colours::from_pic(&Pic::new(300, 40, [0, 250, 0, 255]))) }); let p = d.picture(); assert_eq!((p.at(10, 10), p.at(200, 10)), ([0, 250, 0, 255], [10, 10, 10, 255])); d.layers[2].mask = Some(Soft::from_fn(300, 40, |x, _| [if x < 50 { 255 } else { 0 }])); let p = d.picture(); assert_eq!((p.at(10, 10), p.at(100, 10)), ([0, 250, 0, 255], [200, 0, 0, 255])); }
    #[test] fn adjustments() { let mut d = Doc::new(&photo(300, 300), "a"); let old = d.picture(); for (a, n) in Adj::all() { let same = !matches!(a, Adj::Invert | Adj::BlackWhite(_)); d.add(Layer::adjust(n, a)); let p = d.picture(); let far = p.px.iter().zip(&old.px).map(|(a, b)| a.abs_diff(*b)).max().unwrap(); if same { assert!(far <= 2, "{n} at zero changes the picture: {far}"); } else { assert!(far > 50); } d.remove(); } d.add(Layer::adjust("i", Adj::Invert)); assert_eq!(d.picture().at(0, 0), [255, 255, 165, 255]); d.add(Layer::adjust("i", Adj::Invert)); assert!(d.picture().px == old.px); }
    #[test] fn only_changed_squares_are_new() { let mut d = Doc::new(&photo(2000, 1500), "a"); let old = d.clone(); assert!(d.changed(&old).unwrap().is_empty()); d.layers[0].px.change([300, 300, 310, 310], |_, _, p| p[0] = 7); assert_eq!(d.changed(&old).unwrap(), vec![[256, 256, 512, 512]]); d.layers[0].alpha = 0.4; assert!(d.changed(&old).is_none()); }
    #[test] fn turning_and_merging() { let mut d = Doc::new(&Pic::new(400, 400, [0, 0, 0, 255]), "a"); d.add(Layer { x: 100, y: 100, ..Layer::pixels("b", Colours::from_pic(&Pic::new(100, 50, [255, 255, 255, 255]))) }); let mut e = d.clone(); e.transform(&Turn { angle: 90.0, ..Default::default() }); let p = e.picture(); assert!(p.at(150, 85)[0] > 250 && p.at(110, 125)[0] < 5); let mut e = d.clone(); e.transform(&Turn { sx: 2.0, sy: 2.0, dx: 20.0, ..Default::default() }); let p = e.picture(); assert!(p.at(265, 125)[0] > 250 && p.at(275, 125)[0] < 5 && p.at(75, 125)[0] > 250); let a = d.picture(); assert!(d.merge_down() && d.layers.len() == 1); assert!(d.picture().px == a.px); d.crop([90, 90, 210, 160]); let p = d.picture(); assert_eq!((p.w, p.h, p.at(10, 10)[0], p.at(9, 9)[0]), (120, 70, 255, 0)); }
}

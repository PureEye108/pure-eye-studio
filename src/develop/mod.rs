//! The RAW editor. This folder needs only the shared parts of Pure Photo Viewer (decode, meta, raw, save, store, subject, know, focus, edit, lang, ui::style), so it can be put into the viewer as it is.
pub mod ai; pub mod auto; pub mod colour; pub mod edited; pub mod export; pub mod fetch; pub mod geo; pub mod lut; pub mod maps; pub mod mask; pub mod pipe; pub mod presets; pub mod repair; pub mod sensor; pub mod settings; pub mod words; pub mod xmp; pub mod ui;
use colour::Space; use pipe::{Job, Out, View}; use sensor::{Level, Photo}; use settings::{Mask, Settings, Spot};
use std::{path::Path, sync::Arc};

/// An opened photo with everything that is worked out only once.
pub struct Doc { pub photo: Photo, pub levels: Vec<Level>, spots: Vec<Spot>, pub maps: maps::Maps, pub finder: mask::Finder, masks: Vec<(Mask, Arc<Vec<f32>>)>, ready: Vec<Vec<f32>>, lut: Option<(String, Result<lut::Lut, String>)> }
impl Doc {
    pub fn open(p: &Path) -> Result<Doc, String> {
        let photo = sensor::open(p)?; let levels = photo.levels.clone(); let maps = maps::Maps::new(&photo, &levels); let s = Settings::default(); let (w, h) = (maps.w, maps.h);
        let pic = pipe::render(&Job { photo: &photo, levels: &levels, maps: &maps, set: &s, masks: &[], lut: None, space: Space::Srgb }, View::all(w, h)).pic(); let af = photo.is_raw.then(|| crate::focus::read(p).spots.first().copied()).flatten();
        Ok(Doc { finder: mask::Finder::new(&maps, pic, af), photo, levels, spots: vec![], maps, masks: vec![], ready: vec![], lut: None })
    }
    /// Works out repairs, masks and colour table for these settings. Quick when nothing of them has changed.
    pub fn prepare(&mut self, s: &Settings) {
        if self.spots != s.spots { self.levels = if s.spots.is_empty() { self.photo.levels.clone() } else { use rayon::prelude::*; self.photo.levels.par_iter().map(|l| repair::repaired(l, &s.spots)).collect() }; self.spots = s.spots.clone(); let look = self.maps.look.clone(); self.maps = maps::Maps::new(&self.photo, &self.levels); self.maps.look = look; }
        // the strength of a mask's adjustments does not change its shape
        let shape = |m: &Mask| { let mut m = m.clone(); m.adj = Default::default(); m.on = true; m.name.clear(); m };
        let mut new = vec![]; for m in &s.masks { let k = shape(m); let v = self.masks.iter().find(|x| x.0 == k).map(|x| x.1.clone()).unwrap_or_else(|| Arc::new(self.finder.mask(&k))); new.push((k, v)); }
        let same = new.len() == self.ready.len() && new.len() == self.masks.len() && new.iter().zip(&self.masks).all(|(a, b)| Arc::ptr_eq(&a.1, &b.1)); self.masks = new; if !same { self.ready = self.masks.iter().map(|m| m.1.to_vec()).collect(); }
        if s.lut.is_empty() { self.lut = None; } else if self.lut.as_ref().is_none_or(|l| l.0 != s.lut) { self.lut = Some((s.lut.clone(), lut::Lut::read(Path::new(&s.lut)))); }
    }
    pub fn lut_error(&self) -> Option<&str> { self.lut.as_ref().and_then(|l| l.1.as_ref().err()).map(|s| s.as_str()) }
    pub fn mask_map(&self, i: usize) -> Option<&[f32]> { self.ready.get(i).map(|v| v.as_slice()) }
    pub fn job<'a>(&'a self, s: &'a Settings, space: Space) -> Job<'a> { Job { photo: &self.photo, levels: &self.levels, maps: &self.maps, set: s, masks: &self.ready, lut: self.lut.as_ref().and_then(|l| l.1.as_ref().ok()), space } }
    pub fn render(&mut self, s: &Settings, v: View) -> Out { self.prepare(s); pipe::render(&self.job(s, Space::Srgb), v) }
    /// The whole picture with a long side of `long` pixels.
    pub fn small(&mut self, s: &Settings, long: usize) -> Out { let (w, h) = self.size(s); let k = long as f32 / w.max(h) as f32; self.render(s, View::all(((w as f32 * k) as usize).max(2), ((h as f32 * k) as usize).max(2))) }
    /// The finished picture in full size, as the detail editor gets it.
    pub fn whole(&mut self, s: &Settings) -> crate::decode::Pic { use rayon::prelude::*; self.prepare(s); let (w, h) = self.size(s); let j = self.job(s, Space::Srgb); let mut px = vec![255u8; w * h * 4]; pipe::full(&j, w, h, |_| true, |y, r| { px[y * w * 4..][..r.len() * 4].par_chunks_exact_mut(4).zip(r).for_each(|(o, c)| for i in 0..3 { o[i] = (c[i] * 255.0 + 0.5) as u8; }); }); crate::decode::Pic { w, h, px } }
    /// Size of the finished picture in pixels.
    pub fn size(&self, s: &Settings) -> (usize, usize) { let z = geo::Geo::new(s, self.photo.w(), self.photo.h()).size(); ((z.0.round() as usize).max(1), (z.1.round() as usize).max(1)) }
}
impl Doc { /// Middle of what the subject network found, or of the photo.
    pub fn finder_middle(&self) -> (f32, f32) { let v = self.finder.subject(); let (mut x, mut y, mut n) = (0.0f64, 0.0, 0.0); for (i, m) in v.iter().enumerate() { if *m > 0.5 { x += (i % self.maps.w) as f64; y += (i / self.maps.w) as f64; n += 1.0; } } if n < 20.0 { (0.5, 0.5) } else { ((x / n) as f32 / self.maps.w as f32, (y / n) as f32 / self.maps.h as f32) } } }

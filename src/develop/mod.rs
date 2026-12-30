//! The RAW editor. This folder needs only the shared parts of Pure Photo Viewer (decode, meta, raw, save, store, subject, know, focus, edit, lang, ui::style), so it can be put into the viewer as it is.
pub mod ai; pub mod auto; pub mod clean; pub mod colour; pub mod edited; pub mod export; pub mod fetch; pub mod geo; pub mod lut; pub mod maps; pub mod mask; pub mod pipe; pub mod films; pub mod presets; pub mod repair; pub mod sensor; pub mod settings; pub mod skin; pub mod words; pub mod xmp; pub mod ui;
use colour::Space; use pipe::{Job, Out, View}; use sensor::{Level, Photo}; use settings::{Mask, Settings, Spot};
use std::{path::Path, sync::Arc};

/// An opened photo with everything that is worked out only once.
pub struct Doc { pub photo: Photo, pub levels: Vec<Level>, spots: Vec<Spot>, pub maps: maps::Maps, pub finder: mask::Finder, masks: Vec<(Mask, Arc<Vec<f32>>)>, ready: Vec<Vec<f32>>, lut: Option<(String, Result<lut::Lut, String>)>, path: std::path::PathBuf, /// without noise: as it came from the network, and with the repairs
    clean: Option<(u8, Vec<Level>, clean::Area)>, cleaned: Vec<Level>, bird: Option<Arc<Vec<f32>>>, clean_bad: Option<String>, even: Option<Vec<[f32; 3]>>, soft: Option<skin::Soft>, /// may the network be waited for (export), or is it asked from outside (window)?
    pub wait: bool }
impl Doc {
    pub fn open(p: &Path) -> Result<Doc, String> {
        let photo = sensor::open(p)?; let levels = photo.levels.clone(); let maps = maps::Maps::new(&photo, &levels); let s = Settings::default(); let (w, h) = (maps.w, maps.h);
        let pic = pipe::render(&Job { photo: &photo, levels: &levels, maps: &maps, set: &s, masks: &[], clean: None, lut: None, space: Space::Srgb, even: None, soft: None }, View::all(w, h)).pic(); let af = photo.is_raw.then(|| crate::focus::read(p).spots.first().copied()).flatten();
        Ok(Doc { finder: mask::Finder::new(&maps, pic, af), photo, levels, spots: vec![], maps, masks: vec![], ready: vec![], lut: None, path: p.into(), clean: None, cleaned: vec![], bird: None, clean_bad: None, even: None, soft: None, wait: true })
    }
    /// Works out repairs, masks and colour table for these settings. Quick when nothing of them has changed.
    pub fn prepare(&mut self, s: &Settings) {
        if self.spots != s.spots { self.levels = if s.spots.is_empty() { self.photo.levels.clone() } else { use rayon::prelude::*; self.photo.levels.par_iter().map(|l| repair::repaired(l, &s.spots)).collect() }; self.spots = s.spots.clone(); self.cleaned.clear(); let look = self.maps.look.clone(); self.maps = maps::Maps::new(&self.photo, &self.levels); self.maps.look = look; self.even = None; self.soft = None; }
        if s.cleans() {
            if self.bird.is_none() && s.clean[0] != s.clean[1] { self.bird = Some(Arc::new(self.finder.mask(&Mask::new("", settings::Kind::Subject)))); }
            if self.needs_clean(s) && self.clean_bad.is_none() { let all = [0, 0, self.photo.w(), self.photo.h()]; if let Some(l) = clean::kept(&self.path, s.clean_net).filter(|l| (l.w, l.h) == (self.photo.w(), self.photo.h())) { self.put_clean(s.clean_net, clean::pyramid(l), all); } else if self.wait { let a = self.clean_area(s); match clean::runs(&self.photo.levels[0], &self.photo.matrix, self.iso(), s.clean_net, &[a], &|_| true, &mut |_, _| ()) { Ok(l) => { if a == all { clean::keep(&self.path, s.clean_net, &l); } self.put_clean(s.clean_net, clean::pyramid(l), a); } Err(e) => { crate::store::log(&format!("noise: {e}")); self.clean_bad = Some(e); } } } }
            if self.cleaned.is_empty() { if let Some((_, l, _)) = &self.clean { self.cleaned = if self.spots.is_empty() { l.clone() } else { use rayon::prelude::*; l.par_iter().map(|l| repair::repaired(l, &self.spots)).collect() }; } }
        }
        // the strength of a mask's adjustments does not change its shape
        let shape = |m: &Mask| { let mut m = m.clone(); m.adj = Default::default(); m.on = true; m.name.clear(); m };
        let mut new = vec![]; for m in &s.masks { let k = shape(m); let v = self.masks.iter().find(|x| x.0 == k).map(|x| x.1.clone()).unwrap_or_else(|| Arc::new(self.finder.mask(&k))); new.push((k, v)); }
        let same = new.len() == self.ready.len() && new.len() == self.masks.len() && new.iter().zip(&self.masks).all(|(a, b)| Arc::ptr_eq(&a.1, &b.1)); self.masks = new; if !same { self.ready = self.masks.iter().map(|m| m.1.to_vec()).collect(); }
        let l = &self.levels[maps::level_for_maps(&self.levels)]; if self.even.is_none() && (s.adj.even > 0.0 || s.masks.iter().any(|m| m.on && m.adj.even > 0.0)) { self.even = Some(skin::even(l, &self.finder.skin(), self.finder.face_size())); }
        if s.bokeh > 0.0 { if self.soft.as_ref().is_none_or(|x| x.key != s.bokeh.to_bits()) { let m = match self.soft.take() { Some(x) => (x.mask, x.mix), None => self.finder.blurred() }; self.soft = Some(skin::soft(l, m, self.maps.w, self.maps.h, s.bokeh)); } }
        if s.lut.is_empty() { self.lut = None; } else if self.lut.as_ref().is_none_or(|l| l.0 != s.lut) { self.lut = Some((s.lut.clone(), lut::Lut::read(Path::new(&s.lut)))); }
    }
    pub fn iso(&self) -> f32 { if self.photo.info.iso > 0 { self.photo.info.iso as f32 } else { 1600.0 } }
    pub fn put_clean(&mut self, net: u8, l: Vec<Level>, a: clean::Area) { self.clean = Some((net, l, a)); self.cleaned.clear(); }
    /// Which part of the photo must go through the network: only the surroundings of the subject when nothing else is wanted.
    pub fn clean_area(&self, s: &Settings) -> clean::Area { let (w, h) = (self.photo.w(), self.photo.h()); match &self.bird { Some(b) if s.clean[0] <= 0.0 => clean::around(b, self.maps.w, self.maps.h, w, h), _ => [0, 0, w, h] } }
    /// The settings want the network, but its work is not here yet.
    pub fn needs_clean(&self, s: &Settings) -> bool { s.cleans() && self.clean.as_ref().is_none_or(|c| c.0 != s.clean_net || !clean::covers(&c.2, &self.clean_area(s))) }
    /// Why the noise could not be removed; an export must not go on silently then.
    pub fn clean_error(&self, s: &Settings) -> Result<(), String> { if self.needs_clean(s) { Err(format!("{} {}", crate::lang::t("The noise could not be removed."), self.clean_bad.as_deref().unwrap_or(""))) } else { Ok(()) } }
    /// Self-test: removes the noise only in the background and measures what changed there and on the subject.
    pub fn clean_test(&mut self, net: u8, seen: &dyn Fn(f32) -> bool) -> Result<String, String> {
        use rayon::prelude::*; let t = std::time::Instant::now(); let (w, h) = (self.photo.w(), self.photo.h()); self.bird = Some(Arc::new(self.finder.mask(&Mask::new("", settings::Kind::Subject)))); let b = clean::around(self.bird.as_ref().unwrap(), self.maps.w, self.maps.h, w, h); let c = if clean::size(&b) == 0 { [w / 2, h / 2, w / 2, h / 2] } else { b }; let area = [c[0].saturating_sub(500), c[1].saturating_sub(500), (c[2] + 500).min(w), (c[3] + 500).min(h)]; let l = clean::runs(&self.photo.levels[0], &self.photo.matrix, self.iso(), net, &[area], seen, &mut |_, _| ())?; let secs = t.elapsed().as_secs_f32(); let (a, b) = (maps::noise(&clean::cut(&self.photo.levels[0], &area)), maps::noise(&clean::cut(&l, &area))); if !(b < a * 0.6) { return Err(format!("the noise is still there: {a:.5} -> {b:.5}")); }
        self.put_clean(net, clean::pyramid(l), [0, 0, self.photo.w(), self.photo.h()]); let mut s = Settings { sharp: 0.0, clean_net: net, ..Default::default() }; let was = self.whole(&s); s.clean = [100.0, 0.0]; let now = self.whole(&s); let Some(m) = self.bird.clone() else { return Err("no mask".into()) }; let (mw, mh) = (self.maps.w, self.maps.h);
        let d: [(f64, u64); 2] = (0..was.h).into_par_iter().step_by(3).map(|y| { let mut d = [(0f64, 0u64); 2]; if y * h / was.h < area[1] + 8 || y * h / was.h + 8 > area[3] { return d; } for x in (0..was.w).step_by(3) { if x * w / was.w < area[0] + 8 || x * w / was.w + 8 > area[2] { continue; } let k = m[(y * mh / was.h).min(mh - 1) * mw + (x * mw / was.w).min(mw - 1)]; let i = (y * was.w + x) * 4; let e = (0..3).map(|c| was.px[i + c].abs_diff(now.px[i + c]) as f64).sum::<f64>(); if k < 0.02 { d[0].0 += e; d[0].1 += 1; } else if k > 0.98 { d[1].0 += e; d[1].1 += 1; } } d }).reduce(|| [(0.0, 0); 2], |a, b| [(a[0].0 + b[0].0, a[0].1 + b[0].1), (a[1].0 + b[1].0, a[1].1 + b[1].1)]);
        let (bg, su) = (d[0].0 / d[0].1.max(1) as f64, d[1].0 / d[1].1.max(1) as f64); if bg < 0.2 || (d[1].1 > 0 && su > bg * 0.2) { return Err(format!("only the background: changed {bg:.2} there and {su:.2} on the subject")); }
        Ok(format!("{} {secs:.0} s for {} x {} ({}), noise {a:.5} -> {b:.5}, only background: changed {bg:.2} there, {su:.2} on the subject", clean::NETS[net as usize], area[2] - area[0], area[3] - area[1], clean::WHO.lock().map(|s| s.clone()).unwrap_or_default()))
    }
    pub fn lut_error(&self) -> Option<&str> { self.lut.as_ref().and_then(|l| l.1.as_ref().err()).map(|s| s.as_str()) }
    pub fn mask_map(&self, i: usize) -> Option<&[f32]> { self.ready.get(i).map(|v| v.as_slice()) }
    pub fn job<'a>(&'a self, s: &'a Settings, space: Space) -> Job<'a> { Job { photo: &self.photo, levels: &self.levels, maps: &self.maps, set: s, masks: &self.ready, clean: if s.cleans() && self.clean.as_ref().is_some_and(|c| c.0 == s.clean_net) && self.cleaned.len() == self.levels.len() { Some((&self.cleaned[..], self.bird.as_ref().map(|b| b.as_slice()))) } else { None }, lut: self.lut.as_ref().and_then(|l| l.1.as_ref().ok()), space, even: self.even.as_deref(), soft: self.soft.as_ref().filter(|_| s.bokeh > 0.0) } }
    pub fn render(&mut self, s: &Settings, v: View) -> Out { self.prepare(s); pipe::render(&self.job(s, Space::Srgb), v) }
    /// The whole picture with a long side of `long` pixels.
    pub fn small(&mut self, s: &Settings, long: usize) -> Out { let (w, h) = self.size(s); let k = long as f32 / w.max(h) as f32; self.render(s, View::all(((w as f32 * k) as usize).max(2), ((h as f32 * k) as usize).max(2))) }
    /// The finished picture in full size, as the detail editor gets it.
    pub fn whole(&mut self, s: &Settings) -> crate::decode::Pic { use rayon::prelude::*; self.prepare(s); let (w, h) = self.size(s); let j = self.job(s, Space::Srgb); let mut px = vec![255u8; w * h * 4]; pipe::full(&j, w, h, |_| true, |y, r| { px[y * w * 4..][..r.len() * 4].par_chunks_exact_mut(4).zip(r).for_each(|(o, c)| for i in 0..3 { o[i] = (c[i] * 255.0 + 0.5) as u8; }); }); crate::decode::Pic { w, h, px } }
    /// Size of the finished picture in pixels.
    pub fn size(&self, s: &Settings) -> (usize, usize) { let z = geo::Geo::new(s, self.photo.w(), self.photo.h()).size(); ((z.0.round() as usize).max(1), (z.1.round() as usize).max(1)) }
}
impl Doc {
    /// A part of the photo with the bird or the largest face, in the shape of the photo; None when it fills the photo anyway.
    pub fn close_to(&self, face: bool) -> Option<[f32; 4]> {
        let (cx, cy, k) = if let Some(f) = self.finder.faces().iter().filter(|_| face).max_by(|a, b| a.b[2].total_cmp(&b.b[2])) { (f.b[0] + f.b[2] / 2.0, f.b[1] + f.b[3] * 0.6, f.b[2].max(f.b[3]) * 2.2) } else { let m = self.finder.subject(); let (w, h) = (self.maps.w, self.maps.h); let (mut a, mut b) = ([w, h], [0usize, 0]); for y in 0..h { for x in 0..w { if m[y * w + x] > 0.5 { a = [a[0].min(x), a[1].min(y)]; b = [b[0].max(x), b[1].max(y)]; } } } if a[0] > b[0] { return None; } let (x0, y0, x1, y1) = (a[0] as f32 / w as f32, a[1] as f32 / h as f32, (b[0] + 1) as f32 / w as f32, (b[1] + 1) as f32 / h as f32); ((x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0).max(y1 - y0) * 1.7) };
        let k = k.max(0.06); if k > 0.85 { return None; } let (x, y) = ((cx - k / 2.0).clamp(0.0, 1.0 - k), (cy - k / 2.0).clamp(0.0, 1.0 - k)); Some([x, y, x + k, y + k])
    }
    /// Middle of what the subject network found, or of the photo.
    pub fn finder_middle(&self) -> (f32, f32) { let v = self.finder.subject(); let (mut x, mut y, mut n) = (0.0f64, 0.0, 0.0); for (i, m) in v.iter().enumerate() { if *m > 0.5 { x += (i % self.maps.w) as f64; y += (i / self.maps.w) as f64; n += 1.0; } } if n < 20.0 { (0.5, 0.5) } else { ((x / n) as f32 / self.maps.w as f32, (y / n) as f32 / self.maps.h as f32) } } }

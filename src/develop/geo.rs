//! From a point of the finished picture back to a point of the photo: crop, straighten, perspective, turning and lens.
use super::settings::Settings;
#[derive(Clone)]
pub struct Geo { pub w: f32, pub h: f32, pub fw: f32, pub fh: f32, crop: [f32; 4], sin: f32, cos: f32, tall: f32, wide: f32, turns: u8, flip: bool, flop: bool, bend: f32, zoom: f32 }
impl Geo {
    /// w, h: size of the photo in pixels
    pub fn new(s: &Settings, w: usize, h: usize) -> Geo { let (w, h) = (w as f32, h as f32); let t = s.turns % 4; let (fw, fh) = if t % 2 == 1 { (h, w) } else { (w, h) }; let a = s.angle.to_radians(); let bend = s.lens_bend / 100.0 * 0.12; Geo { w, h, fw, fh, crop: s.crop, sin: a.sin(), cos: a.cos(), tall: s.tall / 100.0 * 0.6, wide: s.wide / 100.0 * 0.6, turns: t, flip: s.flip, flop: s.flop, bend, zoom: if bend > 0.0 { 1.0 / (1.0 + bend) } else { 1.0 } } }
    /// Size of the finished picture in pixels.
    pub fn size(&self) -> (f32, f32) { (((self.crop[2] - self.crop[0]) * self.fw).max(1.0), ((self.crop[3] - self.crop[1]) * self.fh).max(1.0)) }
    /// A point of the finished picture (0 to 1) to the photo (0 to 1, outside when there is nothing).
    #[inline(always)] pub fn back(&self, u: f32, v: f32) -> [f32; 2] { self.frame(self.crop[0] + u * (self.crop[2] - self.crop[0]), self.crop[1] + v * (self.crop[3] - self.crop[1])) }
    /// The same from the whole straightened frame, without the crop.
    #[inline(always)] pub fn frame(&self, u: f32, v: f32) -> [f32; 2] {
        let (mut x, mut y) = ((u - 0.5) * self.fw, (v - 0.5) * self.fh);
        if self.tall != 0.0 || self.wide != 0.0 { let d = 1.0 + self.tall * y / self.fh + self.wide * x / self.fw; x /= d; y /= d; }
        let (a, b) = (x * self.cos + y * self.sin, -x * self.sin + y * self.cos); (x, y) = (a, b);
        if self.flip { x = -x; } if self.flop { y = -y; }
        let (mut x, mut y) = match self.turns { 1 => (y, -x), 2 => (-x, -y), 3 => (-y, x), _ => (x, y) };
        if self.bend != 0.0 { let r = (x * x + y * y) / (self.w * self.w + self.h * self.h) * 4.0; let k = (1.0 + self.bend * r) * self.zoom; x *= k; y *= k; }
        [x / self.w + 0.5, y / self.h + 0.5]
    }
    /// From the photo to the finished picture (0 to 1), found step by step.
    pub fn forth(&self, p: [f32; 2]) -> [f32; 2] { let mut q = [0.5f32, 0.5]; for _ in 0..12 { let e = 1e-3; let a = self.back(q[0], q[1]); let (b, c) = (self.back(q[0] + e, q[1]), self.back(q[0], q[1] + e)); let (m, n, o, r) = ((b[0] - a[0]) / e, (c[0] - a[0]) / e, (b[1] - a[1]) / e, (c[1] - a[1]) / e); let det = m * r - n * o; if det.abs() < 1e-9 { break; } let (dx, dy) = (p[0] - a[0], p[1] - a[1]); q[0] += (dx * r - dy * n) / det; q[1] += (dy * m - dx * o) / det; if dx.abs() + dy.abs() < 1e-6 { break; } } q }
    fn inside(&self, c: [f32; 4]) -> bool { (0..=8).all(|i| { let t = i as f32 / 8.0; let (x, y) = (c[0] + t * (c[2] - c[0]), c[1] + t * (c[3] - c[1])); [(x, c[1]), (x, c[3]), (c[0], y), (c[2], y)].iter().all(|p| { let q = self.frame(p.0, p.1); q.iter().all(|v| (-1e-4..=1.0001).contains(v)) }) }) }
}
/// Makes the crop smaller around its middle until no empty corner is left.
pub fn fit_crop(s: &mut Settings, w: usize, h: usize) {
    let g = Geo::new(s, w, h); if g.inside(s.crop) { return; } let c = s.crop; let m = [(c[0] + c[2]) / 2.0, (c[1] + c[3]) / 2.0];
    let at = |k: f32, m: [f32; 2]| [m[0] + (c[0] - (c[0] + c[2]) / 2.0) * k, m[1] + (c[1] - (c[1] + c[3]) / 2.0) * k, m[0] + (c[2] - (c[0] + c[2]) / 2.0) * k, m[1] + (c[3] - (c[1] + c[3]) / 2.0) * k];
    let mut best = (0.0, m); for t in 0..=4 { let t = t as f32 / 4.0; let n = [m[0] + (0.5 - m[0]) * t, m[1] + (0.5 - m[1]) * t]; let (mut a, mut b) = (0.0f32, 1.0f32); for _ in 0..18 { let k = (a + b) / 2.0; if g.inside(at(k, n)) { a = k; } else { b = k; } } if a > best.0 + 0.02 { best = (a, n); } }
    if best.0 > 0.05 { s.crop = at(best.0 * 0.999, best.1); }
}
/// The largest crop with this shape (width divided by height) around the middle of the present one.
pub fn with_shape(s: &mut Settings, shape: f32, w: usize, h: usize) { let g = Geo::new(s, w, h); let k = shape * g.fh / g.fw; let c = s.crop; let m = [(c[0] + c[2]) / 2.0, (c[1] + c[3]) / 2.0]; let (mut cw, mut ch) = (1.0f32, 1.0 / k); if ch > 1.0 { ch = 1.0; cw = k; } let x = (m[0] - cw / 2.0).clamp(0.0, 1.0 - cw); let y = (m[1] - ch / 2.0).clamp(0.0, 1.0 - ch); s.crop = [x, y, x + cw, y + ch]; fit_crop(s, w, h); }
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn there_and_back() { for t in 0..4 { let s = Settings { angle: 3.0, turns: t, flip: t == 1, tall: 20.0, wide: -10.0, lens_bend: 30.0, crop: [0.1, 0.2, 0.8, 0.9], ..Default::default() }; let g = Geo::new(&s, 600, 400); for p in [[0.3, 0.4], [0.6, 0.5], [0.45, 0.62]] { let q = g.forth(p); let r = g.back(q[0], q[1]); assert!((r[0] - p[0]).abs() < 1e-3 && (r[1] - p[1]).abs() < 1e-3, "{p:?} {q:?} {r:?}"); } } }
    #[test] fn no_empty_corners() { for a in [-12.0, 2.0, 30.0] { let mut s = Settings { angle: a, ..Default::default() }; fit_crop(&mut s, 8256, 5504); let g = Geo::new(&s, 8256, 5504); assert!(g.inside(s.crop)); assert!(s.crop[2] - s.crop[0] > 0.4); } let mut s = Settings::default(); with_shape(&mut s, 1.0, 8256, 5504); let z = Geo::new(&s, 8256, 5504).size(); assert!((z.0 / z.1 - 1.0).abs() < 0.01); }
    #[test] fn quarter_turn_goes_right() { let s = Settings { turns: 1, ..Default::default() }; let g = Geo::new(&s, 600, 400); let p = g.back(1.0, 0.0); assert!(p[0].abs() < 1e-4 && p[1].abs() < 1e-4, "{p:?}"); assert_eq!(g.size(), (400.0, 600.0)); }
}

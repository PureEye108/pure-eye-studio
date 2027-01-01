//! Colour mathematics: matrices, white balance, OKLab, curves. The work is done in linear Rec. 2020.
pub type M3 = [[f32; 3]; 3];
pub fn mul(a: &M3, b: &M3) -> M3 { let mut o = [[0.0; 3]; 3]; for i in 0..3 { for j in 0..3 { o[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum(); } } o }
#[inline(always)] pub fn app(m: &M3, v: [f32; 3]) -> [f32; 3] { [m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2], m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2], m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2]] }
pub fn inv(m: &M3) -> M3 {
    let c = |a: usize, b: usize, d: usize, e: usize| m[a][b] as f64 * m[d][e] as f64; let mut o = [[0f64; 3]; 3];
    for i in 0..3 { for j in 0..3 { let (a, b, d, e) = ((j + 1) % 3, (j + 2) % 3, (i + 1) % 3, (i + 2) % 3); o[i][j] = c(a, d, b, e) - c(a, e, b, d); } }
    let det: f64 = (0..3).map(|k| m[0][k] as f64 * o[k][0]).sum(); o.map(|r| r.map(|x| (x / det) as f32))
}
pub const SRGB_XYZ: M3 = [[0.4123908, 0.3575843, 0.1804808], [0.212639, 0.7151687, 0.0721923], [0.0193308, 0.1191948, 0.9505322]];
pub const R2020_XYZ: M3 = [[0.636958, 0.1446169, 0.168881], [0.2627002, 0.6779981, 0.0593017], [0.0, 0.0280727, 1.0609851]];
const P3_XYZ: M3 = [[0.4865709, 0.2656677, 0.1982173], [0.2289746, 0.6917385, 0.0792869], [0.0, 0.0451134, 1.0439444]];
const ADOBE_XYZ: M3 = [[0.5766690, 0.1855582, 0.1882286], [0.2973450, 0.6273636, 0.0752915], [0.0270314, 0.0706889, 0.9913375]];
/// brightness of a linear Rec. 2020 colour
pub const LUMA: [f32; 3] = [0.2627, 0.678, 0.0593];
#[inline(always)] pub fn luma(c: [f32; 3]) -> f32 { LUMA[0] * c[0] + LUMA[1] * c[1] + LUMA[2] * c[2] }

#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize, Default)]
pub enum Space { #[default] Srgb, P3, Adobe }
impl Space {
    pub fn from_work(self) -> M3 { mul(&inv(match self { Space::Srgb => &SRGB_XYZ, Space::P3 => &P3_XYZ, Space::Adobe => &ADOBE_XYZ }), &R2020_XYZ) }
    #[inline(always)] pub fn encode(self, x: f32) -> f32 { if self == Space::Adobe { x.max(0.0).powf(256.0 / 563.0) } else { oetf(x) } }
    #[inline(always)] pub fn decode(self, x: f32) -> f32 { if self == Space::Adobe { x.max(0.0).powf(563.0 / 256.0) } else { eotf(x) } }
    pub fn icc(self) -> Option<Vec<u8>> { match self { Space::Srgb => moxcms::ColorProfile::new_srgb(), Space::P3 => moxcms::ColorProfile::new_display_p3(), Space::Adobe => moxcms::ColorProfile::new_adobe_rgb() }.encode().ok() }
}
#[inline(always)] pub fn oetf(x: f32) -> f32 { if x <= 0.0031308 { x.max(0.0) * 12.92 } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 } }
#[inline(always)] pub fn eotf(x: f32) -> f32 { if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) } }

/// A curve stored as a table over the square root of the input, which is close to what the eye sees.
pub struct Table { t: Vec<f32>, k: f32 }
impl Table {
    pub fn new(max: f32, f: impl Fn(f32) -> f32) -> Table { const N: usize = 4096; let k = (N - 1) as f32 / max.sqrt(); Table { t: (0..=N).map(|i| { let s = i as f32 / k; f(s * s) }).collect(), k } }
    #[inline(always)] pub fn at(&self, x: f32) -> f32 { let p = x.max(0.0).sqrt() * self.k; let i = (p as usize).min(self.t.len() - 2); let f = (p - i as f32).min(1.0); self.t[i] + (self.t[i + 1] - self.t[i]) * f }
}

// OKLab (Björn Ottosson, public domain), taken from linear Rec. 2020
const XYZ_LMS: M3 = [[0.8189330101, 0.3618667424, -0.1288597137], [0.0329845436, 0.9293118715, 0.0361456387], [0.0482003018, 0.2643662691, 0.6338517070]];
const LMS_LAB: M3 = [[0.2104542553, 0.7936177850, -0.0040720468], [1.9779984951, -2.4285922050, 0.4505937099], [0.0259040371, 0.7827717662, -0.8086757660]];
pub struct Lab { to: M3, back: M3, lab_lms: M3 }
impl Lab {
    pub fn new() -> Lab { let to = mul(&XYZ_LMS, &R2020_XYZ); Lab { back: inv(&to), to, lab_lms: inv(&LMS_LAB) } }
    #[inline(always)] pub fn from(&self, c: [f32; 3]) -> [f32; 3] { let l = app(&self.to, c); app(&LMS_LAB, [cbrt(l[0]), cbrt(l[1]), cbrt(l[2])]) }
    #[inline(always)] pub fn back(&self, l: [f32; 3]) -> [f32; 3] { let q = app(&self.lab_lms, l); app(&self.back, [q[0] * q[0] * q[0], q[1] * q[1] * q[1], q[2] * q[2] * q[2]]) }
}
/// Fast cube root: a guess from the bits, then two steps of Newton.
#[inline(always)] fn cbrt(x: f32) -> f32 { if x.abs() < 1e-9 { return 0.0; } let a = x.abs(); let mut y = f32::from_bits(a.to_bits() / 3 + 709921077); y -= (y - a / (y * y)) / 3.0; y -= (y - a / (y * y)) / 3.0; y.copysign(x) }

/// XYZ of light with this colour temperature (daylight above 4000 K, a lamp below), brightness 1.
pub fn light(k: f32) -> [f32; 3] {
    let t = k.clamp(1667.0, 50000.0) as f64; let lamp = |t: f64| { let x = if t < 4000.0 { -0.2661239e9 / t.powi(3) - 0.2343589e6 / t.powi(2) + 0.8776956e3 / t + 0.179910 } else { -3.0258469e9 / t.powi(3) + 2.1070379e6 / t.powi(2) + 0.2226347e3 / t + 0.240390 }; let y = if t < 2222.0 { -1.1063814 * x.powi(3) - 1.34811020 * x * x + 2.18555832 * x - 0.20219683 } else if t < 4000.0 { -0.9549476 * x.powi(3) - 1.37418593 * x * x + 2.09137015 * x - 0.16748867 } else { 3.0817580 * x.powi(3) - 5.87338670 * x * x + 3.75112997 * x - 0.37001483 }; (x, y) };
    let day = |t: f64| { let t = t.min(25000.0); let x = if t <= 7000.0 { -4.6070e9 / t.powi(3) + 2.9678e6 / t.powi(2) + 0.09911e3 / t + 0.244063 } else { -2.0064e9 / t.powi(3) + 1.9018e6 / t.powi(2) + 0.24748e3 / t + 0.237040 }; (x, -3.0 * x * x + 2.870 * x - 0.275) };
    let (x, y) = if t < 4000.0 { lamp(t) } else if t > 5000.0 { day(t) } else { let (a, b, f) = (lamp(t), day(t), (t - 4000.0) / 1000.0); (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f) };
    [(x / y) as f32, 1.0, ((1.0 - x - y) / y) as f32]
}
/// How the camera has to strengthen red, green and blue for this light, so that grey is grey.
pub fn gains(cam: &M3, k: f32, tint: f32) -> [f32; 3] { let n = app(cam, light(k)).map(|x| x.max(1e-4)); let g = n[1] * 2f32.powf(tint / 150.0); [g / n[0], 1.0, g / n[2]] }
/// The other way round: temperature and tint for the camera's own white balance.
pub fn kelvin(cam: &M3, m: [f32; 3]) -> [f32; 2] {
    let want = (m[0] / m[2]).ln(); let (mut a, mut b) = (1700f32, 25000f32); let f = |k: f32| { let g = gains(cam, k, 0.0); (g[0] / g[2]).ln() };
    let up = f(b) > f(a); for _ in 0..40 { let c = (a * b).sqrt(); if (f(c) < want) == up { a = c; } else { b = c; } }
    let k = (a * b).sqrt(); let g = gains(cam, k, 0.0); [k, 75.0 * ((m[0] / m[1]) / g[0] * ((m[2] / m[1]) / g[2])).log2()]
}
/// A smooth curve through points (never swings beyond them), as a function.
pub fn spline(p: &[[f32; 2]]) -> impl Fn(f32) -> f32 {
    let mut p: Vec<[f32; 2]> = p.to_vec(); p.sort_by(|a, b| a[0].total_cmp(&b[0])); p.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-4); let n = p.len();
    let d: Vec<f32> = p.windows(2).map(|w| (w[1][1] - w[0][1]) / (w[1][0] - w[0][0])).collect();
    let m: Vec<f32> = (0..n).map(|i| if n < 2 { 0.0 } else if i == 0 { d[0] } else if i == n - 1 { d[n - 2] } else if d[i - 1] * d[i] <= 0.0 { 0.0 } else { 2.0 * d[i - 1] * d[i] / (d[i - 1] + d[i]) }).collect();
    move |x| { if n == 0 { return x; } if x <= p[0][0] { return p[0][1]; } if x >= p[n - 1][0] { return p[n - 1][1]; } let i = p.partition_point(|q| q[0] <= x) - 1; let h = p[i + 1][0] - p[i][0]; let t = (x - p[i][0]) / h; let (t2, t3) = (t * t, t * t * t); (2.0 * t3 - 3.0 * t2 + 1.0) * p[i][1] + (t3 - 2.0 * t2 + t) * h * m[i] + (3.0 * t2 - 2.0 * t3) * p[i + 1][1] + (t3 - t2) * h * m[i + 1] }
}
#[inline(always)] pub fn step(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn lab_goes_there_and_back() { let l = Lab::new(); for c in [[0.2, 0.5, 0.1], [1.0, 1.0, 1.0], [0.001, 0.0, 0.3]] { let b = l.back(l.from(c)); for i in 0..3 { assert!((b[i] - c[i]).abs() < 1e-3, "{b:?} {c:?}"); } } let w = l.from([1.0; 3]); assert!((w[0] - 1.0).abs() < 2e-3 && w[1].abs() < 2e-3 && w[2].abs() < 2e-3, "{w:?}"); }
    #[test] fn white_balance_is_found_again() { let cam = inv(&SRGB_XYZ); for (k, t) in [(2900.0, 5.0), (5200.0, -8.0), (6500.0, 0.0), (9000.0, 20.0)] { let r = kelvin(&cam, gains(&cam, k, t)); assert!((r[0] / k - 1.0).abs() < 0.01 && (r[1] - t).abs() < 0.5, "{k} {t} {r:?}"); } let g = gains(&cam, 6504.0, 0.0); assert!((g[0] - 1.0).abs() < 0.03 && (g[2] - 1.0).abs() < 0.03, "{g:?}"); }
    #[test] fn curve_goes_through_its_points() { let f = spline(&[[0.0, 0.0], [0.3, 0.2], [0.7, 0.8], [1.0, 1.0]]); assert!((f(0.3) - 0.2).abs() < 1e-5 && (f(0.7) - 0.8).abs() < 1e-5); let mut b = 0.0; for i in 0..=100 { let v = f(i as f32 / 100.0); assert!(v >= b - 1e-5); b = v; } }
    #[test] fn white_stays_white() { for s in [Space::Srgb, Space::P3, Space::Adobe] { let w = app(&s.from_work(), [1.0; 3]); for x in w { assert!((x - 1.0).abs() < 2e-3, "{s:?} {w:?}"); } } }
}

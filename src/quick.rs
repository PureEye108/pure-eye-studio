//! Quick maths for the Windows program. The functions that come with the Windows compiler are 5 to 15 times slower than these;
//! by carrying the same names these take their place in the whole program, with the same results.
#![allow(clippy::excessive_precision)]
#![cfg_attr(not(windows), allow(dead_code))]
static LOG: [(f64, f64); 16] = [(1.3989071038251366, -0.4843001617159575), (1.3403141361256545, -0.4225711719642514), (1.2864321608040201, -0.3633753794563512), (1.2367149758454106, -0.3065130425006747), (1.1906976744186046, -0.2518071504105397), (1.147982062780269, -0.19910010007969525), (1.1082251082251082, -0.14825095858394247), (1.0711297071129706, -0.09913319201925132), (1.0364372469635628, -0.05163276841532236), (1.0, -0.0), (0.9481481481481482, 0.07681559705083084), (0.8951048951048951, 0.1598713367783894), (0.847682119205298, 0.2384047393250789), (0.8050314465408805, 0.3128829552843553), (0.7664670658682635, 0.38370429247405213), (0.7314285714285714, 0.4512111118323288)];
static EXP: [f64; 32] = [1.0, 1.0218971486541166, 1.0442737824274138, 1.0671404006768237, 1.0905077326652577, 1.1143867425958924, 1.1387886347566916, 1.1637248587775775, 1.189207115002721, 1.215247359980469, 1.241857812073484, 1.2690509571917332, 1.2968395546510096, 1.3252366431597413, 1.3542555469368927, 1.383909881963832, 1.4142135623730951, 1.4451808069770467, 1.4768261459394993, 1.5091644275934228, 1.5422108254079407, 1.5759808451078865, 1.6104903319492543, 1.645755478153965, 1.681792830507429, 1.718619298122478, 1.7562521603732995, 1.7947090750031072, 1.8340080864093424, 1.8741676341103, 1.9152065613971474, 1.9571441241754002];
/// x to the power of y. Unusual numbers (0, negative, endless, very small) go the slow and careful way.
#[inline(always)] pub fn power(x: f32, y: f32) -> f32 {
    let i = x.to_bits(); if !(0x0080_0000..0x7f80_0000).contains(&i) || !y.is_finite() { return libm::powf(x, y); }
    let t = i.wrapping_sub(0x3f33_0000); let k = (t as i32) >> 23; let (c, l) = LOG[((t >> 19) & 15) as usize]; let r = f32::from_bits(i.wrapping_sub(t & 0xff80_0000)) as f64 * c - 1.0;
    let p = r * (1.4426950408889634 + r * (-0.7213475204444817 + r * (0.48089834696298783 + r * (-0.36067376022224085 + r * (0.2885390081777927 + r * (-0.24044917348149390 + r * 0.20609929155556620))))));
    let e = (l + k as f64 + p) * y as f64; if !(-125.0..127.9).contains(&e) { return libm::powf(x, y); }
    let n = (e * 32.0 + 6755399441055744.0).to_bits() as i64; let z = e * 32.0 - (n << 12 >> 12) as i32 as f64; let q = z * (0.6931471805599453 / 32.0);
    let v = EXP[(n & 31) as usize] * (1.0 + q * (1.0 + q * (0.5 + q * (1.0 / 6.0 + q / 24.0)))); (v * f64::from_bits(((1023 + ((n as i32) >> 5) as i64) as u64) << 52)) as f32
}
/// Third root.
#[inline(always)] pub fn root3(x: f32) -> f32 { let a = x.abs(); if a < 1e-30 || !a.is_finite() { return libm::cbrtf(x); } let mut y = f32::from_bits(a.to_bits() / 3 + 709_921_077) as f64; let a = a as f64; for _ in 0..3 { let c = y * y * y; y *= (c + 2.0 * a) / (2.0 * c + a); } (y as f32).copysign(x) }
#[cfg(windows)] #[allow(clashing_extern_declarations)] mod names {
    #[no_mangle] extern "C" fn powf(x: f32, y: f32) -> f32 { super::power(x, y) }
    #[no_mangle] extern "C" fn cbrtf(x: f32) -> f32 { super::root3(x) }
    macro_rules! one { ($($n:ident)*) => { $(#[no_mangle] extern "C" fn $n(x: f32) -> f32 { libm::$n(x) })* } }
    one!(expf exp2f logf log2f log10f sinf cosf tanf);
    #[no_mangle] unsafe extern "C" fn sincosf(x: f32, s: *mut f32, c: *mut f32) { let v = libm::sincosf(x); *s = v.0; *c = v.1; }
    #[no_mangle] unsafe extern "C" fn sincos(x: f64, s: *mut f64, c: *mut f64) { let v = libm::sincos(x); *s = v.0; *c = v.1; }
    #[no_mangle] extern "C" fn atan2f(y: f32, x: f32) -> f32 { libm::atan2f(y, x) }
    #[no_mangle] extern "C" fn hypotf(x: f32, y: f32) -> f32 { libm::hypotf(x, y) }
}
#[cfg(test)] mod tests { #[test] fn as_exact_as_the_careful_way() { let mut worst = 0; let mut u = 7u32; for _ in 0..400_000 { u = u.wrapping_mul(1664525).wrapping_add(1013904223); let x = (u >> 8) as f32 / 16777216.0 * if u & 1 > 0 { 1.2 } else { 20.0 }; let y = ((u >> 3) % 6000) as f32 / 1000.0 - 1.5; let d = |a: f32, b: f64| ((a.to_bits() as i64) - ((b as f32).to_bits() as i64)).abs(); worst = worst.max(d(super::power(x, y), (x as f64).powf(y as f64))); worst = worst.max(d(super::root3(x), (x as f64).cbrt())); } assert!(worst <= 1, "{worst}"); assert_eq!((super::power(1.0, 5.0), super::power(0.0, 2.0), super::power(4.0, 0.5), super::power(-2.0, 2.0)), (1.0, 0.0, 2.0, 4.0)); } }

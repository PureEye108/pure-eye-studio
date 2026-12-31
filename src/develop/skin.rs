//! Even skin and a blurred background. Both are worked out once in the size of the maps and are mixed into the photo afterwards, so fine detail stays.
use super::{colour::step, maps::boxed, sensor::{Level, ONE}};
use rayon::prelude::*;

/// What must be added to the light of every place (log2 for each colour) so that spots and red patches disappear. Pores are finer than this and stay; the shape of the face is coarser and stays too.
/// The idea of working on one band of sizes only: "FabSoften" (Velusamy and others, 2020); the code is new.
pub fn even(l: &Level, skin: &[f32], face: f32) -> Vec<[f32; 3]> {
    let (w, h) = (l.w, l.h); let fine = ((face * 0.006) as usize).max(1); let r = ((face * 0.032) as usize).max(3); let mut o = vec![[0f32; 3]; w * h]; if skin.len() != w * h { return o; }
    let n0 = boxed(skin, w, h, fine); let mean = |v: &[f32], n: &[f32], r: usize| -> Vec<f32> { let t: Vec<f32> = v.par_iter().zip(n).map(|(a, b)| a * b).collect(); boxed(&t, w, h, r) }; let _ = n0;
    for c in 0..3 {
        let y: Vec<f32> = l.px.par_iter().map(|p| (p[c] as f32 / ONE).max(1e-5).log2()).collect();
        // twice, the second time without the spots found first: they do not pull their surroundings along
        let mut n = skin.to_vec(); let mut far = vec![]; for t in 0..2 { let (a, k) = (mean(&y, &n, r), boxed(&n, w, h, r)); far = a.par_iter().zip(&k).zip(&y).map(|((a, k), y)| if *k > 0.02 { a / k } else { *y }).collect::<Vec<f32>>(); let far2 = boxed(&far, w, h, r / 2); far = far2; if t == 0 { n = skin.par_iter().zip(&y).zip(&far).map(|((s, y), f)| s * (1.0 - step(0.06, 0.3, (f - y).abs()))).collect(); } }
        let near = { let (a, k) = (mean(&y, skin, fine), boxed(skin, w, h, fine)); a.par_iter().zip(&k).zip(&y).map(|((a, k), y)| if *k > 0.02 { a / k } else { *y }).collect::<Vec<f32>>() };
        o.par_iter_mut().enumerate().for_each(|(i, o)| { let d = far[i] - near[i]; let d = if d > 0.0 { d } else { d * 0.75 }; o[c] = d * skin[i]; });
    }
    // one limit for all colours, so that a dark mole becomes lighter without getting a colour of its own; close to hair and brows less is done
    let deep = boxed(skin, w, h, (r / 2).max(1)); o.par_iter_mut().zip(&deep).for_each(|(o, k)| { let m = o[0].abs().max(o[1].abs()).max(o[2].abs()); let f = (1.0 - step(1.3, 2.4, m)) * step(0.45, 0.9, *k); for c in o { *c *= f; } }); o
}
pub struct Soft { pub w: usize, pub h: usize, pub px: Vec<[f32; 3]>, /// how much every place is blurred, 0 to 1, as large as the maps
    pub mask: Vec<f32>, /// how much of it is mixed into the photo
    pub mix: Vec<f32>, pub key: u32 }
const STEPS: [f32; 5] = [0.12, 0.28, 0.5, 0.75, 1.0];
/// The surroundings as a fast lens would show them: bright points become round discs, and what is farther away becomes softer. What is sharper does not run into what is softer.
pub fn soft(l: &Level, (mask, mix): (Vec<f32>, Vec<f32>), mw: usize, mh: usize, k: f32) -> Soft {
    // half the size is enough, everything here is blurred
    let f = (l.w.max(l.h) / 1100).max(1); let (w, h) = ((l.w / f).max(2), (l.h / f).max(2)); let mut v = vec![[0f32; 4]; w * h];
    v.par_chunks_mut(w).enumerate().for_each(|(y, o)| for (x, o) in o.iter_mut().enumerate() { let mut a = [0f32; 3]; for j in 0..f { for i in 0..f { let p = l.px[(y * f + j).min(l.h - 1) * l.w + (x * f + i).min(l.w - 1)]; for c in 0..3 { a[c] += p[c] as f32; } } } for c in 0..3 { o[c] = a[c] / (f * f) as f32 / ONE; } o[3] = mask[((y * mh) / h).min(mh - 1) * mw + ((x * mw) / w).min(mw - 1)]; });
    let r = w.max(h) as f32 * 0.036 * (k / 100.0).clamp(0.0, 1.0); let all: Vec<Vec<[f32; 3]>> = STEPS.iter().map(|s| disc(&v, w, h, (r * s).max(0.5), s * 0.45)).collect(); let mut px = vec![[0f32; 3]; w * h];
    px.par_iter_mut().enumerate().for_each(|(i, o)| { let m = v[i][3]; let j = STEPS.iter().position(|s| *s >= m).unwrap_or(4); if j == 0 { *o = all[0][i]; return; } let t = ((m - STEPS[j - 1]) / (STEPS[j] - STEPS[j - 1])).clamp(0.0, 1.0); let (a, b) = (all[j - 1][i], all[j][i]); *o = [0, 1, 2].map(|c| a[c] + (b[c] - a[c]) * t); });
    Soft { w, h, px, mask, mix, key: k.to_bits() }
}
/// One round disc for every point; only places that are blurred at least `from` give their light away.
fn disc(v: &[[f32; 4]], w: usize, h: usize, r: f32, from: f32) -> Vec<[f32; 3]> {
    let ri = r.ceil() as usize; let sums: Vec<Vec<[f32; 4]>> = v.par_chunks(w).map(|l| { let mut a = [0f32; 4]; let mut o = Vec::with_capacity(w + 1); o.push(a); for c in l { let m = step(from * 0.5, from * 1.1, c[3]).max(2e-4); for i in 0..3 { a[i] += c[i] * m; } a[3] += m; o.push(a); } o }).collect();
    let half: Vec<f32> = (0..=ri).map(|d| (r * r - (d * d) as f32).max(0.0).sqrt()).collect(); let mut px = vec![[0f32; 3]; w * h];
    px.par_chunks_mut(w).enumerate().for_each(|(y, o)| for (x, o) in o.iter_mut().enumerate() { let mut a = [0f32; 4]; for d in -(ri as isize)..=ri as isize { let j = y as isize + d; if j < 0 || j >= h as isize { continue; } let q = half[d.unsigned_abs()]; if d != 0 && q <= 0.0 { continue; } let (x0, x1) = (x.saturating_sub(q as usize), (x + q as usize + 1).min(w)); let s = &sums[j as usize]; for i in 0..4 { a[i] += s[x1][i] - s[x0][i]; } } let n = a[3].max(1e-7); *o = [a[0] / n, a[1] / n, a[2] / n]; }); px
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn a_spot_disappears_and_the_rest_stays() { let (w, h) = (120, 120); let mut px = vec![[20000u16; 3]; w * h]; for y in 58..62 { for x in 58..62 { px[y * w + x] = [14000, 11000, 11000]; } } let l = Level { w, h, px: std::sync::Arc::new(px) }; let e = even(&l, &vec![1.0; w * h], 160.0); let m = e[60 * w + 60]; assert!(m[1] > 0.5 && m[0] > 0.3, "{m:?}"); assert!(e[20 * w + 20].iter().all(|x| x.abs() < 0.02), "{:?}", e[20 * w + 20]); }
    #[test] fn only_the_background_is_blurred() { let (w, h) = (200, 100); let px: Vec<[u16; 3]> = (0..w * h).map(|i| if i % w < 100 { [30000; 3] } else { [2000; 3] }).collect(); let mask: Vec<f32> = (0..w * h).map(|i| (i % w >= 100) as u8 as f32).collect(); let s = soft(&Level { w, h, px: std::sync::Arc::new(px) }, (mask.clone(), mask), w, h, 100.0); let c = s.px[50 * w + 104][0]; assert!((c - 2000.0 / ONE).abs() < 0.002, "the bright subject does not run into it: {c}"); }
}

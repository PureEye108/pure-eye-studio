//! Takes spots, branches and other small things away, or copies one place to another.
use super::{maps::level_for_maps, sensor::Level, settings::{Fix, Spot}};
use rayon::prelude::*;
use std::sync::Arc;

/// Distance to one or more lines of points; a place left of everything is the break between two lines.
pub fn far(p: [f32; 2], l: &[[f32; 2]]) -> f32 { let gap = |q: &[f32; 2]| q[0] < -1.0; if l.len() < 3 && !l.iter().any(gap) && l.len() == 1 { return (p[0] - l[0][0]).hypot(p[1] - l[0][1]); } let mut m = f32::MAX; for (i, a) in l.iter().enumerate() { if gap(a) { continue; } let b = l.get(i + 1).filter(|b| !gap(b)).unwrap_or(a); let (dx, dy) = (b[0] - a[0], b[1] - a[1]); let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0); m = m.min((p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy)); } m }
struct Area { x0: usize, y0: usize, w: usize, h: usize, a: Vec<f32> }
fn area(s: &Spot, w: usize, h: usize, border: f32) -> Option<Area> {
    let long = w.max(h) as f32; let r = (s.size * long).max(1.0); let l: Vec<[f32; 2]> = s.pts.iter().map(|p| [p[0] * w as f32, p[1] * h as f32]).collect(); if l.is_empty() { return None; } let m = r * (1.0 + border) + 2.0;
    let b = |i: usize, n: usize| { let (a, z) = l.iter().filter(|p| p[0] > -1.0).fold((f32::MAX, f32::MIN), |(a, z), p| (a.min(p[i]), z.max(p[i]))); (((a - m).max(0.0) as usize).min(n), ((z + m).max(0.0) as usize + 1).min(n)) }; let ((x0, x1), (y0, y1)) = (b(0, w), b(1, h)); if x1 < x0 + 3 || y1 < y0 + 3 { return None; } let (aw, ah) = (x1 - x0, y1 - y0); let inner = r * (1.0 - s.soft.clamp(0.02, 0.98) * 0.6);
    let mut a = vec![0f32; aw * ah]; a.par_chunks_mut(aw).enumerate().for_each(|(y, o)| for (x, o) in o.iter_mut().enumerate() { let d = far([(x0 + x) as f32 + 0.5, (y0 + y) as f32 + 0.5], &l); *o = 1.0 - super::colour::step(inner, r, d); }); Some(Area { x0, y0, w: aw, h: ah, a })
}
/// Looks for a place near the spot whose surroundings fit best. Done on the small level, the answer is a shift in parts of the photo.
pub fn find(levels: &[Level], s: &Spot) -> [f32; 2] {
    let l = &levels[level_for_maps(levels)]; let Some(a) = area(s, l.w, l.h, 0.8) else { return [0.05, 0.0] }; search(l, &a)
}
fn search(l: &Level, a: &Area) -> [f32; 2] { let (w, h) = (l.w as isize, l.h as isize);
    let g = |i: usize| l.px[i].map(|v| (v as f32).sqrt()); let mut ring = vec![]; let n = (a.w * a.h / 500).max(1); for (k, m) in a.a.iter().enumerate() { if *m == 0.0 && (k * 7919) % n == 0 { ring.push(((a.x0 + k % a.w) as isize, (a.y0 + k / a.w) as isize)); } } if ring.is_empty() { return [0.05, 0.0]; }
    let small = a.w.min(a.h) as f32; let long = w.max(h) as f32; let mut try_: Vec<(isize, isize)> = vec![]; for r in 0..9 { let d = small * 0.75 + (small * 0.35 + long * 0.012) * r as f32; let m = 12 + r * 5; for k in 0..m { let t = k as f32 * std::f32::consts::TAU / m as f32; try_.push(((t.cos() * d) as isize, (t.sin() * d) as isize)); } }
    // the new place must lie inside the photo and not touch the spot itself
    let hit: Vec<(isize, isize)> = a.a.iter().enumerate().filter(|(k, m)| **m > 0.5 && k % 13 == 0).map(|(k, _)| ((a.x0 + k % a.w) as isize, (a.y0 + k / a.w) as isize)).collect(); let on = |x: isize, y: isize| { let (x, y) = (x - a.x0 as isize, y - a.y0 as isize); x >= 0 && y >= 0 && x < a.w as isize && y < a.h as isize && a.a[(y * a.w as isize + x) as usize] > 0.0 };
    let score = |d: &(isize, isize)| -> f32 { let mut e = 0.0; let mut n = 0.0; for (x, y) in &ring { let (u, v) = (x + d.0, y + d.1); if u < 0 || v < 0 || u >= w || v >= h { return f32::MAX; } let (p, q) = (g((y * w + x) as usize), g((v * w + u) as usize)); e += (0..3).map(|i| (p[i] - q[i]).powi(2)).sum::<f32>().min(900.0); n += 1.0; } for (x, y) in &hit { let (u, v) = (x + d.0, y + d.1); if u < 0 || v < 0 || u >= w || v >= h || on(u, v) { return f32::MAX; } } e / n * (1.0 + 0.15 * (d.0 as f32).hypot(d.1 as f32) / long * 10.0) };
    let b = try_.par_iter().map(|d| (score(d), *d)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap(); let mut b = if b.0 == f32::MAX { (f32::MAX, (small as isize, 0)) } else { b }; for st in [4isize, 2, 1] { for _ in 0..4 { let c = [(st, 0), (-st, 0), (0, st), (0, -st)].map(|o| { let d = (b.1.0 + o.0, b.1.1 + o.1); (score(&d), d) }); if let Some(c) = c.iter().min_by(|a, b| a.0.total_cmp(&b.0)).filter(|c| c.0 < b.0) { b = *c; } else { break; } } }
    [b.1.0 as f32 / w as f32, b.1.1 as f32 / h as f32]
}
/// Fills the unknown places (weight 0) smoothly from their surroundings.
fn fill(v: &mut Vec<[f32; 4]>, w: usize, h: usize) {
    if w <= 1 && h <= 1 { return; } let (nw, nh) = (w.div_ceil(2), h.div_ceil(2)); let mut s = vec![[0f32; 4]; nw * nh]; for y in 0..h { for x in 0..w { let p = v[y * w + x]; let o = &mut s[y / 2 * nw + x / 2]; for i in 0..3 { o[i] += p[i] * p[3]; } o[3] += p[3]; } } for o in &mut s { if o[3] > 0.0 { for i in 0..3 { o[i] /= o[3]; } o[3] = o[3].min(1.0); } }
    if s.iter().any(|o| o[3] == 0.0) || nw * nh > 1 { fill(&mut s, nw, nh); }
    for y in 0..h { for x in 0..w { let k = v[y * w + x][3]; if k >= 1.0 { continue; } let (fx, fy) = ((x as f32 - 0.5) / 2.0, (y as f32 - 0.5) / 2.0); let (i, j) = (fx.floor(), fy.floor()); let (a, b) = (fx - i, fy - j); let g = |i: f32, j: f32| s[(j.clamp(0.0, nh as f32 - 1.0) as usize) * nw + i.clamp(0.0, nw as f32 - 1.0) as usize]; let (p, q, r, t) = (g(i, j), g(i + 1.0, j), g(i, j + 1.0), g(i + 1.0, j + 1.0)); let o = &mut v[y * w + x]; for c in 0..3 { let e = (p[c] * (1.0 - a) + q[c] * a) * (1.0 - b) + (r[c] * (1.0 - a) + t[c] * a) * b; o[c] = o[c] * k + e * (1.0 - k); } o[3] = 1.0; } }
}
/// A copy of the level with all repairs.
/// `drawn`: what a network has painted, for the places that want it; without it such a place is filled from its surroundings.
pub fn repaired(l: &Level, spots: &[Spot], drawn: &[Option<Arc<super::nets::Patch>>]) -> Level {
    if spots.is_empty() { return l.clone(); } let mut px = l.px.as_ref().clone(); let (w, h) = (l.w, l.h);
    for (i, s) in spots.iter().enumerate() { if s.kind == Fix::Ai { if let Some(Some(d)) = drawn.get(i) { draw(&mut px, w, h, s, d); continue; } } let Some(a) = area(s, w, h, 0.25) else { continue }; put(&mut px, w, h, &a, s.from.unwrap_or([0.05, 0.0]), s.kind == Fix::Clone); } Level { w, h, px: Arc::new(px) }
}
/// Puts in what the network has painted. It is coarser than a large photo, so fine grain and texture come from the place that fits best.
fn draw(px: &mut [[u16; 3]], w: usize, h: usize, s: &Spot, d: &super::nets::Patch) {
    let Some(a) = area(&Spot { size: s.size * 1.12, soft: 0.18, ..s.clone() }, w, h, 0.05) else { return }; let k = d.coarse(w); let r = ((k * 0.7).round() as isize).clamp(1, 7); let f = s.from.unwrap_or_else(|| search(&Level { w, h, px: Arc::new(px.to_vec()) }, &a)); let (dx, dy) = ((f[0] * w as f32).round() as isize, (f[1] * h as f32).round() as isize); let at = |x: isize, y: isize| px[y.clamp(0, h as isize - 1) as usize * w + x.clamp(0, w as isize - 1) as usize]; let grain = if k > 0.8 { 1.0 } else { 0.4 };
    // only as strong as the calm places around: edges of other things are not copied
    let mut n: Vec<f32> = (0..a.w * a.h).step_by((a.w * a.h / 4000).max(1)).filter(|i| a.a[*i] == 0.0).map(|i| { let (x, y) = ((a.x0 + i % a.w) as isize, (a.y0 + i / a.w) as isize); let g = |x, y| (at(x, y)[1] as f32).sqrt(); (g(x, y) - (g(x - 1, y) + g(x + 1, y) + g(x, y - 1) + g(x, y + 1)) / 4.0).abs() }).collect(); let most = if n.len() < 8 { 0.0 } else { let k = n.len() * 2 / 5; (*n.select_nth_unstable_by(k, |a, b| a.total_cmp(b)).1 * 4.0).min(7.0) };
    let new: Vec<[f32; 3]> = (0..a.w * a.h).into_par_iter().map(|i| { if a.a[i] == 0.0 { return [0.0; 3]; } let (x, y) = (a.x0 + i % a.w, a.y0 + i / a.w); let c = d.get((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32); let (u, v) = (x as isize + dx, y as isize + dy); let mut m = [0f32; 3]; for j in -r..=r { for i in -r..=r { let q = at(u + i, v + j); for n in 0..3 { m[n] += (q[n] as f32).sqrt(); } } } let n = ((2 * r + 1) * (2 * r + 1)) as f32; let q = at(u, v); [0, 1, 2].map(|i| { let e = ((q[i] as f32).sqrt() - m[i] / n).clamp(-most, most) * grain; (c[i].sqrt() + e).max(0.0).powi(2) }) }).collect();
    for y in 0..a.h { for x in 0..a.w { let i = y * a.w + x; let m = a.a[i]; if m > 0.0 { let o = &mut px[(a.y0 + y) * w + a.x0 + x]; for c in 0..3 { o[c] = (o[c] as f32 * (1.0 - m) + new[i][c] * m).clamp(0.0, 65535.0) as u16; } } } }
}
fn put(px: &mut [[u16; 3]], w: usize, h: usize, a: &Area, d: [f32; 2], exact: bool) {
        let (dx, dy) = ((d[0] * w as f32).round() as isize, (d[1] * h as f32).round() as isize);
        let src: Vec<[f32; 3]> = (0..a.w * a.h).into_par_iter().map(|k| { let (x, y) = (((a.x0 + k % a.w) as isize + dx).clamp(0, w as isize - 1) as usize, ((a.y0 + k / a.w) as isize + dy).clamp(0, h as isize - 1) as usize); px[y * w + x].map(|v| (v as f32).sqrt()) }).collect();
        let mut diff: Vec<[f32; 4]> = vec![]; if !exact { diff = (0..a.w * a.h).map(|k| { let p = px[(a.y0 + k / a.w) * w + a.x0 + k % a.w].map(|v| (v as f32).sqrt()); if a.a[k] == 0.0 { [p[0] - src[k][0], p[1] - src[k][1], p[2] - src[k][2], 1.0] } else { [0.0; 4] } }).collect(); if diff.iter().any(|d| d[3] > 0.0) { fill(&mut diff, a.w, a.h); } }
        for y in 0..a.h { for x in 0..a.w { let k = y * a.w + x; let m = a.a[k]; if m == 0.0 { continue; } let o = &mut px[(a.y0 + y) * w + a.x0 + x]; for c in 0..3 { let n = (src[k][c] + if diff.is_empty() { 0.0 } else { diff[k][c] }).max(0.0).powi(2); o[c] = (o[c] as f32 * (1.0 - m) + n * m).clamp(0.0, 65535.0) as u16; } } }
}
/// Where an area of any shape finds what fits, as a shift in parts of the picture.
pub fn shift(l: &Level, m: Vec<f32>) -> [f32; 2] { let (mut b, w) = ([usize::MAX, usize::MAX, 0, 0], l.w); for (i, v) in m.iter().enumerate() { if *v > 0.0 { let (x, y) = (i % w, i / w); b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)]; } } if b[2] == 0 { return [0.05, 0.0]; } let n = ((b[2] - b[0]).max(b[3] - b[1]) / 3).max(4); let (x0, y0, x1, y1) = (b[0].saturating_sub(n), b[1].saturating_sub(n), (b[2] + n).min(w), (b[3] + n).min(l.h)); let a = (y0..y1).flat_map(|y| m[y * w + x0..y * w + x1].to_vec()).collect(); search(l, &Area { x0, y0, w: x1 - x0, h: y1 - y0, a }) }
/// Fills a painted area of any shape (0 to 1, as large as the level) from a place that fits, or from the given shift in pixels. Used by the detail editor.
pub fn filled(l: &Level, m: Vec<f32>, from: Option<[f32; 2]>) -> Level { let a = Area { x0: 0, y0: 0, w: l.w, h: l.h, a: m }; let d = from.map(|d| [d[0] / l.w as f32, d[1] / l.h as f32]).unwrap_or_else(|| search(l, &a)); let mut px = l.px.as_ref().clone(); put(&mut px, l.w, l.h, &a, d, false); Level { w: l.w, h: l.h, px: Arc::new(px) } }
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn two_strokes_stay_apart() { let l = [[1.0, 1.0], [3.0, 1.0], [-9.0, -9.0], [3.0, 9.0], [1.0, 9.0]]; assert_eq!(far([2.0, 1.0], &l), 0.0); assert_eq!(far([2.0, 9.0], &l), 0.0); assert_eq!(far([2.0, 5.0], &l), 4.0); assert_eq!(far([3.0, 5.0], &l), 4.0); }
    #[test] fn a_spot_disappears() {
        let (w, h) = (400, 300); let back = |x: usize, y: usize| [(4000 + x * 12) as u16, (5000 + y * 9) as u16, 6000]; let mut v: Vec<[u16; 3]> = (0..w * h).map(|i| back(i % w, i / w)).collect(); for y in 140..152 { for x in 200..212 { v[y * w + x] = [100, 200, 60000]; } } let l = Level { w, h, px: Arc::new(v) };
        let mut s = Spot { kind: Fix::Remove, pts: vec![[206.0 / 400.0, 146.0 / 300.0]], size: 14.0 / 400.0, soft: 0.3, from: None }; s.from = Some(find(&[l.clone()], &s)); let o = repaired(&l, &[s], &[]); let mut worst = 0; for y in 130..162 { for x in 190..222 { for c in 0..3 { worst = worst.max(o.px[y * w + x][c].abs_diff(back(x, y)[c])); } } } assert!(worst < 260, "{worst}"); assert_eq!(o.px[10], l.px[10]);
    }
}

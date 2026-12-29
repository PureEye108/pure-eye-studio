//! Strong noise removal with a network trained on real camera noise. It works on the light of the sensor, before all other settings.
//! Networks: "Okeinla 1.2 Linear" (GPL-3.0, A. Okambawa, after RawNIND) and "TreeNet Denoise Heavy" (MIT, R. Mueller, RawForge).
use super::{colour::{app, inv, step, M3}, sensor::{half, Level, ONE}};
use crate::{brain, store};
use rayon::prelude::*;
use std::{io::{Read, Write}, path::{Path, PathBuf}, sync::{atomic::{AtomicBool, AtomicU32}, Arc, Mutex}};

pub const NETS: [&str; 2] = ["noise-strong.onnx", "noise-fine.onnx"];
/// How far the work is, in thousandths; 0 = nothing runs.
pub static FAR: AtomicU32 = AtomicU32::new(0); pub static STOP: AtomicBool = AtomicBool::new(false);
pub fn there(net: u8) -> bool { brain::file(NETS[net.min(1) as usize]).is_some() }
const T: usize = 512; const OVER: usize = 64;

fn starts(n: usize) -> Vec<usize> { if n <= T { return vec![0]; } let mut v: Vec<usize> = (0..n - T).step_by(T - OVER).collect(); v.push(n - T); v }
fn window() -> Vec<f32> { (0..T).map(|i| ((i + 1).min(T - i) as f32 / 48.0).min(1.0)).collect() }
/// `tell` hears the finished share and may say stop. `m`: camera colours to linear Rec. 2020.
pub fn run(l: &Level, m: &M3, iso: f32, net: u8, tell: &dyn Fn(f32) -> bool) -> Result<Level, String> {
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(()); let _g = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner()); let name = NETS[net.min(1) as usize]; let mut n = brain::Cleaner::open(name, true)?;
    work(l, m, tell, &mut |d| { let t = std::time::Instant::now(); let r = match n.run(&d, iso) { Err(e) if n.gpu() => { store::log(&format!("noise on the graphics card: {e}")); n = brain::Cleaner::open(name, false)?; n.run(&d, iso) } r => r }; n.took(t.elapsed().as_secs_f32()); if n.too_slow() { store::log("noise: the graphics card is full, the processor goes on"); n = brain::Cleaner::open(name, false)?; } r })
}
fn work(l: &Level, m: &M3, tell: &dyn Fn(f32) -> bool, net: &mut dyn FnMut(Vec<f32>) -> Result<Vec<f32>, String>) -> Result<Level, String> {
    let (w, h) = (l.w, l.h); let back = inv(m); let win = window(); let (xs, ys) = (starts(w), starts(h)); let mut out = vec![[0u16; 3]; w * h]; let (mut sum, mut wt) = (vec![[0f32; 3]; w * T], vec![0f32; w * T]); let mir = |i: usize, n: usize| if n == 1 { 0 } else { let k = i % (2 * n - 2); if k < n { k } else { 2 * n - 2 - k } }; let mut gain = 1.0f32; let all = (xs.len() * ys.len()) as f32; let mut done = 0.0;
    for (j, y0) in ys.iter().enumerate() {
        for x0 in &xs {
            if !tell(done / all) { return Err("stopped".into()); } let mut d = vec![0f32; 3 * T * T]; { let (a, r) = d.split_at_mut(T * T); let (b, c) = r.split_at_mut(T * T); a.par_chunks_mut(T).zip(b.par_chunks_mut(T)).zip(c.par_chunks_mut(T)).enumerate().for_each(|(y, ((a, b), c))| { let r = mir(y0 + y, h) * w; for x in 0..T { let p = l.px[r + mir(x0 + x, w)]; let q = app(m, p.map(|v| v as f32 / ONE)); a[x] = q[0]; b[x] = q[1]; c[x] = q[2]; } }); }
            let mean = d.iter().sum::<f32>() / d.len() as f32; let o = net(d)?; if o.len() != 3 * T * T || o.iter().any(|v| !v.is_finite()) { return Err("the network gave no picture".into()); }
            // one of the networks answers in a scale of its own: the brightness is brought back
            let k = o.iter().sum::<f32>() / o.len() as f32; if k.abs() > 1e-12 && mean > 2e-5 { let g = mean / k; if g.is_finite() { gain = g; } }
            sum.par_chunks_mut(w).zip(wt.par_chunks_mut(w)).enumerate().for_each(|(y, (s, q))| for x in 0..T.min(w) { let k = win[x] * win[y]; let i = y * T + x; for c in 0..3 { s[x0 + x][c] += o[c * T * T + i] * gain * k; } q[x0 + x] += k; }); done += 1.0;
        }
        let next = ys.get(j + 1).copied().unwrap_or(h); let rows = (next - y0).min(T);
        out[y0 * w..(y0 + rows) * w].par_chunks_mut(w).enumerate().for_each(|(y, o)| for (x, o) in o.iter_mut().enumerate() { let i = y * w + x; let p = l.px[y0 * w + i].map(|v| v as f32); let q = app(&back, sum[i].map(|v| v / wt[i].max(1e-9))).map(|v| v * ONE); /* the brightest places have hardly any noise and stay as they are */ let hi = step(0.82, 0.97, p[0].max(p[1]).max(p[2]) / ONE); *o = [0, 1, 2].map(|c| (q[c] + (p[c] - q[c]) * hi).clamp(0.0, 65535.0) as u16); });
        if rows < T { sum.copy_within(rows * w.., 0); wt.copy_within(rows * w.., 0); let k = (T - rows) * w; sum[k..].fill([0.0; 3]); wt[k..].fill(0.0); }
    } tell(1.0); Ok(Level { w, h, px: Arc::new(out) })
}
pub fn pyramid(l: Level) -> Vec<Level> { let mut v = vec![l]; while v.last().is_some_and(|l| l.w.min(l.h) > 300) { v.push(half(v.last().unwrap())); } v }

// ---------- kept on the disk, because the work takes time ----------
const ROOM: u64 = 6 << 30;
fn place(p: &Path, net: u8) -> Option<PathBuf> { use sha2::Digest; let m = std::fs::metadata(p).ok()?; let t = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs(); let h = sha2::Sha256::digest(format!("clean1|{}|{}|{t}|{net}", p.display(), m.len())); Some(store::data_dir().join("noise").join(h.iter().take(12).map(|b| format!("{b:02x}")).collect::<String>())) }
pub fn kept(p: &Path, net: u8) -> Option<Level> {
    let f = place(p, net)?; let d = std::fs::read(&f).ok()?; let n = |i: usize| Some(u32::from_le_bytes(d.get(i..i + 4)?.try_into().ok()?) as usize); let (w, h, k) = (n(0)?, n(4)?, n(8)?); if w == 0 || h == 0 || w * h > 400_000_000 || k != h.div_ceil(64) { return None; }
    let mut at = 12 + 4 * k; let mut parts = vec![]; for i in 0..k { let z = n(12 + 4 * i)?; parts.push(d.get(at..at + z)?); at += z; } let mut px = vec![[0u16; 3]; w * h];
    let ok = px.par_chunks_mut(w * 64).zip(&parts).all(|(o, z)| { let mut b = Vec::with_capacity(o.len() * 6); if flate2::read::DeflateDecoder::new(*z).take(o.len() as u64 * 6 + 1).read_to_end(&mut b).is_err() || b.len() != o.len() * 6 { return false; } let q = o.len() * 3; for (r, row) in o.chunks_mut(w).enumerate() { let mut a = [0u16; 3]; for (x, c) in row.iter_mut().enumerate() { let i = (r * w + x) * 3; for k in 0..3 { a[k] = a[k].wrapping_add(u16::from_le_bytes([b[i + k], b[q + i + k]])); } *c = a; } } true });
    if !ok { return None; } let _ = std::fs::File::options().append(true).open(&f).and_then(|f| f.set_modified(std::time::SystemTime::now())); Some(Level { w, h, px: Arc::new(px) })
}
pub fn keep(p: &Path, net: u8, l: &Level) {
    let Some(f) = place(p, net) else { return }; let dir = f.parent().unwrap(); let _ = std::fs::create_dir_all(dir); let w = l.w;
    let parts: Vec<Vec<u8>> = l.px.par_chunks(w * 64).map(|o| { let q = o.len() * 3; let mut b = vec![0u8; q * 2]; for (r, row) in o.chunks(w).enumerate() { let mut a = [0u16; 3]; for (x, c) in row.iter().enumerate() { let i = (r * w + x) * 3; for k in 0..3 { let v = c[k].wrapping_sub(a[k]).to_le_bytes(); b[i + k] = v[0]; b[q + i + k] = v[1]; } a = *c; } } let mut e = flate2::write::DeflateEncoder::new(vec![], flate2::Compression::fast()); let _ = e.write_all(&b); e.finish().unwrap_or_default() }).collect();
    let mut d = vec![]; for v in [l.w, l.h, parts.len()].into_iter().chain(parts.iter().map(|p| p.len())) { d.extend((v as u32).to_le_bytes()); } for p in &parts { d.extend(p); } let t = f.with_extension("part"); if std::fs::write(&t, &d).is_ok() { let _ = std::fs::rename(&t, &f); }
    // the oldest go when there are too many
    let mut l: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| { let m = e.metadata().ok()?; Some((m.modified().ok()?, m.len(), e.path())) }).collect(); l.sort(); let mut all: u64 = l.iter().map(|x| x.1).sum(); for x in l { if all <= ROOM { break; } if x.2 != f { let _ = std::fs::remove_file(&x.2); all -= x.1; } }
}
#[cfg(test)] mod tests { use super::*;
    fn pic(w: usize, h: usize) -> Level { Level { w, h, px: Arc::new((0..w * h).map(|i| { let (x, y) = (i % w, i / w); [(x * 9 % 9000) as u16, (y * 7 % 9000 + 200) as u16, ((x + y) * 5 % 12000) as u16] }).collect()) } }
    #[test] fn tiles_fit_together() { let m = [[0.7, 0.2, 0.1], [0.1, 0.8, 0.1], [0.0, 0.1, 0.9]]; for (w, h) in [(1200, 700), (300, 900), (512, 512)] { let l = pic(w, h); let o = work(&l, &m, &|_| true, &mut |d| Ok(d.iter().map(|v| v * -4.0e6).collect())).unwrap(); let e = l.px.iter().zip(o.px.iter()).map(|(a, b)| (0..3).map(|k| (a[k] as i32 - b[k] as i32).abs()).max().unwrap()).max().unwrap(); assert!(e <= 3, "{w}x{h}: {e}"); } assert!(work(&pic(600, 600), &m, &|_| false, &mut Ok).is_err()); }
    #[test] fn kept_on_the_disk() { let p = std::env::temp_dir().join("clean-test.nef"); std::fs::write(&p, b"x").unwrap(); let l = pic(333, 150); keep(&p, 1, &l); let k = kept(&p, 1).unwrap(); assert!(k.w == 333 && *k.px == *l.px); assert!(kept(&p, 0).is_none()); let _ = std::fs::remove_file(place(&p, 1).unwrap()); let _ = std::fs::remove_file(p); }
}

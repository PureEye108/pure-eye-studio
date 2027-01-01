//! The large detail editor of step 4: tools, menus and layers as in Photoshop. It is made from the open source code of PhotoCraft (MIT or Apache-2.0)
//! and lies as a library beside this program. It works on a thread of its own: mouse and keys go to it, the finished picture of its surface comes back.
//! The photo goes to it as `name.NEF.psd` with 16 bit; what is saved there is the finished picture here.
use crate::{decode::{self, Pic, Shot}, develop::{self, colour::Space, pipe, settings as ds}, lang::t, meta, retouch::{file, psd}, save, store};
use eframe::egui::{self, ColorImage};
use std::{ffi::c_void, path::{Path, PathBuf}, sync::{mpsc, Arc, Mutex}, time::Duration};

// ---------- the library ----------
const TALK: u32 = 2; const NAME: &str = if cfg!(windows) { "pure_eye_details.dll" } else if cfg!(target_os = "macos") { "libpure_eye_details.dylib" } else { "libpure_eye_details.so" };
pub fn find() -> Option<PathBuf> { let mut v: Vec<PathBuf> = std::env::var_os("PVAI_DETAILS").map(PathBuf::from).into_iter().collect(); if let Some(d) = store::home() { v.push(d.join(NAME)); v.push(d.join("parts").join(NAME)); } v.into_iter().find(|p| p.is_file()) }
pub fn able() -> bool { static A: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *A.get_or_init(|| find().is_some()) }

#[derive(serde::Serialize, Clone, Debug)] pub enum Ev { Move(f32, f32), Press(f32, f32, u8, bool, u8), Wheel(f32, f32, bool, u8), Zoom(f32), Gone, Key(String, bool, bool, u8), Text(String), Paste(String), Copy, Cut }
#[derive(serde::Serialize, Clone, Default)] pub struct In { pub w: u32, pub h: u32, pub ppp: f32, pub time: f64, pub mods: u8, pub focused: bool, pub events: Vec<Ev>, pub open: Vec<String> }
#[derive(serde::Deserialize, Clone, Default)] #[serde(default)] pub struct Out { pub cursor: String, pub copied: Option<String>, pub url: Option<String>, pub again: u64, pub leave: bool, pub unsaved: bool, pub typing: bool, pub new: bool, pub gpu: String }
#[repr(C)] struct Answer { px: *const u8, px_len: usize, text: *const u8, text_len: usize }
/// What the thread of the editor hands to the window.
#[derive(Default)] pub struct Seen { pub image: Option<ColorImage>, pub last: Out, pub copied: Option<String>, pub url: Option<String>, pub leave: bool, pub error: Option<String>, pub ready: bool }
pub struct Editor { to: mpsc::Sender<In>, pub seen: Arc<Mutex<Seen>> }
impl Editor {
    pub fn start(ctx: egui::Context) -> Editor {
        let (to, from) = mpsc::channel::<In>(); let seen: Arc<Mutex<Seen>> = Default::default(); let s = seen.clone();
        let r = std::thread::Builder::new().name("details".into()).stack_size(64 << 20).spawn(move || { let e = work(from, &s, &ctx); if let Err(e) = e { store::log(&format!("detail editor: {e}")); s.lock().unwrap_or_else(|e| e.into_inner()).error = Some(e); ctx.request_repaint(); } });
        if let Err(e) = r { seen.lock().unwrap_or_else(|e| e.into_inner()).error = Some(e.to_string()); } Editor { to, seen }
    }
    pub fn send(&self, i: In) { let _ = self.to.send(i); }
}
fn work(from: mpsc::Receiver<In>, seen: &Mutex<Seen>, ctx: &egui::Context) -> Result<(), String> {
    let f = find().ok_or("the file of the detail editor is not there")?; let settings = store::data_dir().join("details"); let l = match crate::lang::english_name() { "Chinese (simplified)" => "zh-Hans", "Chinese (traditional)" => "zh-Hant", _ => crate::lang::code() };
    // SAFETY: our own library; the number of the agreement is compared before anything else is called, and all calls come from this thread
    unsafe {
        /* never unloaded: threads of the library may still be at work */ let lib: &'static libloading::Library = Box::leak(Box::new(libloading::Library::new(&f).map_err(|e| { let mut t = e.to_string(); let mut s = std::error::Error::source(&e); while let Some(x) = s { t += &format!(": {x}"); s = x.source(); } t })?)); let e = |e: libloading::Error| e.to_string();
        let talk: libloading::Symbol<extern "C" fn() -> u32> = lib.get(b"details_talk").map_err(e)?; if talk() != TALK { return Err("the detail editor belongs to another version of the program".into()); }
        let begin: libloading::Symbol<extern "C" fn(*const u8, usize) -> *mut c_void> = lib.get(b"details_start").map_err(e)?; let step: libloading::Symbol<extern "C" fn(*mut c_void, *const u8, usize) -> Answer> = lib.get(b"details_step").map_err(e)?; let end: libloading::Symbol<extern "C" fn(*mut c_void)> = lib.get(b"details_end").map_err(e)?; let wrong: libloading::Symbol<extern "C" fn(*mut usize) -> *const u8> = lib.get(b"details_wrong").map_err(e)?;
        let bytes = |p: *const u8, n: usize| if p.is_null() { &[][..] } else { std::slice::from_raw_parts(p, n) }; let why = || { let mut n = 0; let p = wrong(&mut n); String::from_utf8_lossy(bytes(p, n)).into_owned() };
        let j = serde_json::json!({ "settings": settings, "language": l, "dark": ctx.style().visuals.dark_mode }).to_string(); let ed = begin(j.as_ptr(), j.len()); if ed.is_null() { return Err(why()); }
        let mut now = In::default(); let mut wait = Duration::from_secs(60); let mut bad = 0;
        loop {
            let mut i = match from.recv_timeout(wait) { Ok(i) => i, Err(mpsc::RecvTimeoutError::Timeout) => In { time: now.time + wait.as_secs_f64(), ..now.clone() }, Err(_) => break };
            // everything that waits belongs to one step; only a press or a release keeps a step of its own, so that nothing is swallowed
            let presses = |i: &In| i.events.iter().any(|e| matches!(e, Ev::Press(..))); while !presses(&i) { match from.try_recv() { Ok(n) => { let mut ev = std::mem::take(&mut i.events); ev.extend(n.events.iter().cloned()); let mut op = std::mem::take(&mut i.open); op.extend(n.open.iter().cloned()); i = In { events: ev, open: op, ..n }; } Err(_) => break } }
            if i.w == 0 { continue; } let j = serde_json::to_vec(&i).map_err(|e| e.to_string())?; let a = step(ed, j.as_ptr(), j.len()); now = In { events: vec![], open: vec![], ..i };
            if a.text.is_null() { let e = why(); store::log(&format!("detail editor: {e}")); bad += 1; if bad > 3 { return Err(e); } wait = Duration::from_millis(100); continue; } bad = 0;
            let o: Out = serde_json::from_slice(bytes(a.text, a.text_len)).map_err(|e| e.to_string())?; wait = Duration::from_millis(o.again.clamp(1, 60_000)); let (w, h) = (now.w as usize, now.h as usize); let px = bytes(a.px, a.px_len);
            let image = (o.new && px.len() == w.max(16) * h.max(16) * 4).then(|| ColorImage::new([w.max(16), h.max(16)], bytemuck::cast_slice::<u8, egui::Color32>(px).to_vec()));
            let mut s = seen.lock().unwrap_or_else(|e| e.into_inner()); s.ready = true; if image.is_some() { s.image = image; } if o.copied.is_some() { s.copied = o.copied.clone(); } if o.url.is_some() { s.url = o.url.clone(); } s.leave |= o.leave; let new = o.new; s.last = o; drop(s); if new { ctx.request_repaint(); }
        }
        end(ed);
    } Ok(())
}

/// For the self-test: opens the photo in the large editor, makes a layer, saves it with Ctrl+S and looks at what came back.
pub fn try_it(f: &Path) -> Result<String, String> {
    if !able() { return Ok("is not in this package".into()); } let t0 = std::time::Instant::now(); let e = Editor::start(egui::Context::default()); let w = crate::develop::edited::to_craft(f, true)?; let made = crate::develop::edited::when(&w); let key = |k: &str, m: u8| vec![Ev::Key(k.into(), true, false, m), Ev::Key(k.into(), false, false, m)]; let base = In { w: 1280, h: 800, ppp: 1.0, focused: true, ..Default::default() };
    let look = |s: &str| -> Result<(bool, bool, usize), String> { let x = e.seen.lock().unwrap_or_else(|e| e.into_inner()); if let Some(w) = &x.error { return Err(format!("{s}: {w}")); } let n = x.image.as_ref().map(|i| i.pixels.iter().step_by(97).collect::<std::collections::HashSet<_>>().len()).unwrap_or(0); Ok((x.ready, x.last.unsaved, n)) };
    let wait = |s: &str, sec: u64, ok: &dyn Fn(bool, bool, usize) -> bool| -> Result<(), String> { let t = std::time::Instant::now(); loop { let (a, b, c) = look(s)?; if ok(a, b, c) { return Ok(()); } if t.elapsed().as_secs() > sec { return Err(format!("{s}: nothing happened ({a} {b} {c})")); } std::thread::sleep(Duration::from_millis(100)); } };
    e.send(In { open: vec![w.to_string_lossy().into_owned()], ..base.clone() }); wait("open", 180, &|a, _, n| a && n > 300)?; let opened = t0.elapsed().as_millis();
    // Ctrl+J: a layer with a copy of the photo
    e.send(In { events: key("J", 2), ..base.clone() }); wait("new layer", 60, &|_, u, _| u)?; e.send(In { events: key("S", 2), ..base }); wait("save", 240, &|_, u, _| !u && crate::develop::edited::when(&w) != made)?; let p = shot(f).ok_or("the saved picture cannot be read")?; let gpu = e.seen.lock().unwrap_or_else(|e| e.into_inner()).last.gpu.clone(); let _ = std::fs::remove_file(&w);
    Ok(format!("open {opened} ms, with saving {} ms, {}x{}, {gpu}", t0.elapsed().as_millis(), p.full.0, p.full.1))
}

// ---------- the file between the two ----------
pub fn beside(p: &Path) -> PathBuf { let mut n = p.file_name().unwrap_or_default().to_os_string(); n.push(".psd"); p.with_file_name(n) }
/// Is this the working file of a photo that lies beside it? Such files are not photos of their own.
/// The names of the files with layers of a photo that are there.
pub fn files_of(p: &Path) -> Vec<String> { let mut l = p.file_name().unwrap_or_default().to_os_string(); l.push(".layers"); [p.with_file_name(l), beside(p)].into_iter().filter(|f| f.is_file()).map(|f| f.file_name().unwrap_or_default().to_string_lossy().into_owned()).collect() }
pub fn is_work(p: &Path) -> bool { decode::ext(p) == "psd" && { let q = p.with_extension(""); decode::is_picture(&q) && q.is_file() } }
/// Makes the working file: the layers of the small editor when there are any, otherwise the developed photo with 16 bit.
pub fn make(p: &Path) -> Result<PathBuf, String> {
    let to = beside(p); let l = file::beside(p); if l.exists() { let (d, _) = file::load(&l)?; meta::replace_file(&to, &psd::write(&d)?, false)?; return Ok(to); }
    let mut d = develop::Doc::open(p)?; let s = ds::load_sure(p)?.map(|s| s.versions[s.now].1.clone()).unwrap_or_default(); d.prepare(&s); d.clean_error(&s)?; let (w, h) = d.size(&s); if w.max(h) > 30_000 { return Err(t("This picture is too large for a Photoshop file.").into()); }
    let mut px = vec![0u16; w * h * 3]; { let j = d.job(&s, Space::Srgb); pipe::full(&j, w, h, |_| true, |y, r| { for (i, c) in r.iter().enumerate() { for k in 0..3 { px[(y * w + i) * 3 + k] = (c[k] * 65535.0 + 0.5) as u16; } } }); } drop(d);
    meta::replace_file(&to, &flat16(&px, w, h, Space::Srgb.icc(), save::exif_for(p)), false)?; Ok(to)
}
/// A file for Photoshop with two layers: the photo as it came from the camera and, above it, the finished picture. It lies in the folder "Finished".
pub fn two(p: &Path) -> Result<PathBuf, String> {
    let mut d = develop::Doc::open(p)?; let s = ds::load_sure(p)?.map(|s| s.versions[s.now].1.clone()).unwrap_or_default(); d.prepare(&s); d.clean_error(&s)?; let (w, h) = d.size(&s); if w.max(h) > 30_000 { return Err(t("This picture is too large for a Photoshop file.").into()); } let plain = ds::Settings { crop: s.crop, angle: s.angle, turns: s.turns, flip: s.flip, flop: s.flop, tall: s.tall, wide: s.wide, lens_bend: s.lens_bend, old: s.old.clone(), ..Default::default() };
    let done = d.whole(&s); let first = d.whole(&ds::Settings { old: Default::default(), ..plain }); drop(d); let mut l = crate::retouch::Doc::new(&first, t("Photo")); drop(first); l.add(crate::retouch::Layer::pixels(t("Result"), crate::retouch::Colours::from_pic(&done))); let dir = p.parent().unwrap_or(Path::new(".")).join("Finished"); std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?; let to = save::free_name(&dir.join(format!("{}.psd", p.file_stem().unwrap_or_default().to_string_lossy()))); meta::replace_file(&to, &psd::write(&l)?, false)?; Ok(to)
}
fn flat16(px: &[u16], w: usize, h: usize, icc: Option<Vec<u8>>, exif: Option<Vec<u8>>) -> Vec<u8> {
    let mut b = Vec::with_capacity(px.len() * 2 + 100_000); b.extend(b"8BPS\0\x01\0\0\0\0\0\0\0\x03"); for v in [h, w] { b.extend((v as u32).to_be_bytes()); } b.extend([0, 16, 0, 3]); b.extend([0; 4]);
    let mut r = vec![]; let mut add = |id: u16, d: &[u8]| { r.extend(b"8BIM"); r.extend(id.to_be_bytes()); r.extend([0, 0]); r.extend((d.len() as u32).to_be_bytes()); r.extend(d); if d.len() % 2 == 1 { r.push(0); } }; add(1005, &[1, 44, 0, 0, 0, 1, 0, 2, 1, 44, 0, 0, 0, 1, 0, 2]); if let Some(i) = icc { add(1039, &i); } if let Some(e) = exif { add(1058, e.strip_prefix(b"Exif\0\0").unwrap_or(&e)); } /* no finished picture beside the layer: it is a white sheet */ add(1057, &[0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
    b.extend((r.len() as u32).to_be_bytes()); b.extend(r);
    // one real layer in the place where Photoshop keeps layers with 16 bit; a program can read it in strips and needs little memory
    let plane = w * h * 2 + 2; let mut l = vec![0u8, 1]; for v in [0, 0, h, w] { l.extend((v as u32).to_be_bytes()); } l.extend([0, 3]); for k in 0..3u16 { l.extend(k.to_be_bytes()); l.extend((plane as u32).to_be_bytes()); } l.extend(b"8BIMnorm"); l.extend([255, 0, 0, 0]); let mut x = vec![0u8; 8]; x.extend(b"\x0aBackground\0"); l.extend((x.len() as u32).to_be_bytes()); l.extend(x);
    let li = l.len() + 3 * plane; let pad = (4 - li % 4) % 4; let li = li + pad; b.extend((4 + 4 + 12 + li as u32).to_be_bytes()); b.extend([0; 8]); b.extend(b"8BIMLr16"); b.extend((li as u32).to_be_bytes()); b.extend(l);
    for k in 0..3 { b.extend([0, 0]); b.extend(px.iter().skip(k).step_by(3).flat_map(|v| v.to_be_bytes())); } b.resize(b.len() + pad, 0);
    let mut row = vec![]; let mut n = w * 2; while n > 0 { let m = n.min(128); row.extend([(1 - m as i32) as i8 as u8, 255]); n -= m; } b.extend([0, 1]); for _ in 0..3 * h { b.extend((row.len() as u16).to_be_bytes()); } for _ in 0..3 * h { b.extend(&row); } b
}
/// The finished picture that a Photoshop file carries beside its layers.
pub fn merged(d: &[u8]) -> Result<Pic, String> {
    let e = || "the Photoshop file has no finished picture".to_string(); let n = |i: usize, k: usize| d.get(i..i + k).map(|b| b.iter().fold(0usize, |a, x| a << 8 | *x as usize)).ok_or_else(e);
    if !d.starts_with(b"8BPS") { return Err(e()); } let big = n(4, 2)? == 2; let (ch, h, w, depth, mode) = (n(12, 2)?, n(14, 4)?, n(18, 4)?, n(22, 2)?, n(24, 2)?); if mode != 3 || ch < 3 || !matches!(depth, 8 | 16) || w * h == 0 || w.max(h) > 300_000 { return Err("only RGB with 8 or 16 bit".into()); }
    let mut i = 26; i += 4 + n(i, 4)?; let end = i + 4 + n(i, 4)?; let mut r = i + 4; let mut icc = None; while r + 12 <= end { let id = n(r + 4, 2)?; let mut q = r + 6; q += (n(q, 1)? + 2) & !1; let l = n(q, 4)?; let b = d.get(q + 4..q + 4 + l).ok_or_else(e)?; if id == 1039 { icc = Some(b); } if id == 1057 && b.get(4) == Some(&0) { return Err(e()); } r = q + 4 + ((l + 1) & !1); }
    i = end; let k = if big { 8 } else { 4 }; let ll = n(i, k)?; let clear = ll > 6 && { let a = i + k; let li = n(a, k)?; if li >= 2 { (n(a + k, 2)? as u16 as i16) < 0 } else {
        // layers with 16 bit lie in a block of their own after the common mask
        let end = a + ll; let mut q = a + k + li; q += 4 + n(q, 4)?; let mut neg = false; while q + 12 <= end { let key = d.get(q + 4..q + 8).ok_or_else(e)?; let wide = big && matches!(key, b"Lr16" | b"Lr32" | b"Layr" | b"LMsk" | b"Mt16" | b"Mt32" | b"Mtrn" | b"Alph" | b"FMsk" | b"lnk2" | b"FEid" | b"FXid" | b"PxSD"); let s = if wide { 8 } else { 4 }; let l = n(q + 8, s)?; if key == b"Lr16" { neg = (n(q + 8 + s, 2)? as u16 as i16) < 0; break; } q += 8 + s + ((l + 3) & !3); } neg } }; i += k + ll; let how = n(i, 2)?; i += 2; let by = depth / 8; let row = w * by; let use_ = if ch > 3 && clear { 4 } else { 3 };
    let mut px = vec![255u8; w * h * 4]; use rayon::prelude::*;
    match how { 0 => { if d.len() < i + row * h * use_ { return Err(e()); } px.par_chunks_mut(w * 4).enumerate().for_each(|(y, o)| for c in 0..use_ { let s = &d[i + (c * h + y) * row..][..row]; for x in 0..w { o[x * 4 + c] = s[x * by]; } }); }
        1 => { let k = if big { 4 } else { 2 }; let mut at = Vec::with_capacity(ch * h); let mut a = i + ch * h * k; for j in 0..ch * h { let l = n(i + j * k, k)?; at.push((a, l)); a += l; } if a > d.len() { return Err(e()); }
            px.par_chunks_mut(w * 4).enumerate().for_each(|(y, o)| for c in 0..use_ { let (a, l) = at[c * h + y]; let s = &d[a..a + l]; let mut b = Vec::with_capacity(row); let mut j = 0; while j < s.len() && b.len() < row { let v = s[j] as i8; j += 1; if v >= 0 { let m = v as usize + 1; b.extend_from_slice(&s[j..(j + m).min(s.len())]); j += m; } else if v != -128 { if let Some(q) = s.get(j) { b.resize(b.len() + 1 + (-(v as isize)) as usize, *q); } j += 1; } } b.resize(row, 0); for x in 0..w { o[x * 4 + c] = b[x * by]; } }); }
        _ => return Err(e()) }
    if let Some(i) = icc { decode::to_srgb(&mut px, i); } Ok(Pic { w, h, px })
}
/// The picture as PhotoCraft saved it last. None: there is no such file, or the small editor was used after it.
pub fn shot(p: &Path) -> Option<Shot> { let f = beside(p); let d = decode::map(&f).ok()?; match std::panic::catch_unwind(|| merged(&d)) { Ok(Ok(pic)) => Some(Shot { full: (pic.w, pic.h), pic, frames: vec![], developed: true }), Ok(Err(e)) => { store::log(&format!("{}: {e}", f.display())); None } Err(_) => None } }
#[cfg(test)] mod tests { use super::*;
    #[test] fn sixteen_bits_go_over() { let (w, h) = (300, 21); let px: Vec<u16> = (0..w * h * 3).map(|i| (i * 83 % 65536) as u16).collect(); let b = flat16(&px, w, h, Space::Srgb.icc(), Some(vec![1, 2, 3]));
        // the layer holds every value, and the white sheet is not taken for the picture
        let red: Vec<u8> = px.iter().step_by(3).flat_map(|v| v.to_be_bytes()).collect(); assert!(b.windows(red.len()).any(|x| x == red)); assert!(merged(&b).is_err()); assert!(merged(b"8BPS").is_err());
        let mut p = Pic::new(w, h, [0, 0, 0, 255]); for i in 0..w * h { for k in 0..3 { p.px[i * 4 + k] = (px[i * 3 + k] >> 8) as u8; } }
        // the small editor's own Photoshop file is read too
        let d = crate::retouch::Doc::new(&p, "a"); let q = merged(&psd::write(&d).unwrap()).unwrap(); assert_eq!(q.px, p.px); }
}

//! More jobs with many files: photos from a memory card, a slide show as a web page, files with several pages, small copies for e-mail.
use crate::{batch::{new_name, Progress}, decode::{self, Pic}, meta, save};
use std::{collections::HashMap, path::{Path, PathBuf}, sync::atomic::Ordering::SeqCst};

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Import { pub to: Option<PathBuf>, /// folders that are made inside, may contain /, {bird} and {trip}
    pub order: String, pub name: String, pub start: usize, pub raw: bool, pub jpeg: bool, pub videos: bool, pub open: bool, pub trip: String, /// look at the birds before copying
    pub check: bool, /// write the names as keywords into the copies
    pub words: bool, /// language of the folder names: 0 that of the app, 1 English, 2 Vietnamese, 3 Latin
    pub tongue: u8 }
impl Default for Import { fn default() -> Self { Import { to: None, order: "{year}/{month}/{bird} - {trip}".into(), name: "{name}".into(), start: 1, raw: true, jpeg: true, videos: true, open: true, trip: String::new(), check: true, words: true, tongue: 0 } } }
impl Import { pub fn wants(&self, p: &Path) -> bool { [self.raw, self.jpeg, self.videos][kind(p)] } }
/// What is written for {bird}, other names of it, and the keywords for the copy.
#[derive(Clone, Default, Debug)]
pub struct Label { pub name: String, pub also: Vec<String>, pub words: Vec<String> }
const VIDEO: [&str; 9] = ["mov", "mp4", "avi", "mts", "m2ts", "m4v", "mxf", "nev", "3gp"];
/// 0 RAW, 1 another picture, 2 a film.
pub fn kind(p: &Path) -> usize { if VIDEO.contains(&decode::ext(p).as_str()) { 2 } else if decode::is_raw(p) { 0 } else { 1 } }
/// The folder for a file. A folder that already has another name of the same bird is used again.
pub fn folder(o: &Import, f: &Path, n: usize, i: &meta::Info, b: Option<&Label>, seen: &mut HashMap<(PathBuf, String), String>) -> PathBuf {
    let safe = |s: &str| s.replace(['/', '\\'], "-").replace('{', "(").replace('}', ")"); let trip = safe(o.trip.trim()); let mut d = o.to.clone().unwrap_or_default();
    for part in o.order.split(['/', '\\']).filter(|s| !s.trim().is_empty()) {
        let make = |bird: &str| -> String { let s = part.replace("{trip}", &trip).replace("{bird}", &safe(bird)); if s == part { return new_name(part, f, n, i); } let s = s.trim_matches(|c: char| c.is_whitespace() || "-_,".contains(c)); if s.is_empty() { String::new() } else { new_name(s, f, n, i) } };
        let mut s = make(b.map(|b| b.name.as_str()).unwrap_or_default()); if s.is_empty() { continue; }
        if let (true, Some(b)) = (part.contains("{bird}"), b) { s = seen.entry((d.clone(), s.clone())).or_insert_with(|| { if d.join(&s).is_dir() { return s.clone(); } /* in a folder for each bird, also names like "Duck - Indian Spot-billed Duck" */ let own = part.trim() == "{bird}"; let want: Vec<String> = b.also.iter().filter(|a| !a.is_empty()).map(|a| crate::know::plain(&make(a))).collect(); std::fs::read_dir(&d).ok().and_then(|r| r.flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned()).filter(|x| { let x = format!(" {} ", crate::know::plain(x)); want.iter().any(|w| x.trim() == w || (own && x.contains(&format!(" {w} ")))) }).min_by_key(|x| x.chars().count())).unwrap_or(s.clone()) }).clone(); }
        d.push(s);
    }
    d
}

/// All photos (and films) below a folder. Small preview files of the camera are left out.
#[cfg(test)] pub fn on_card(d: &Path, videos: bool) -> Vec<PathBuf> { read_card(d, videos, |_, _| true) }
/// The same, and tells the kind and size of every file as soon as it is found. Stops when `f` says no.
pub fn read_card(d: &Path, videos: bool, mut f: impl FnMut(usize, u64) -> bool) -> Vec<PathBuf> {
    let mut v = vec![]; let mut todo = vec![d.to_path_buf()];
    // a card, or a hard disk with photos of a camera: only the folders that cameras make, not everything else on the disk
    if crate::sys::CARD[..5].iter().any(|n| d.join(n).is_dir()) { todo = crate::sys::CARD.iter().map(|n| d.join(n)).filter(|p| p.is_dir()).collect(); }
    while let Some(d) = todo.pop() {
        let Ok(r) = std::fs::read_dir(&d) else { continue };
        for e in r.flatten() {
            let n = e.file_name().to_string_lossy().to_lowercase(); if n.starts_with('.') || n.starts_with('$') || n == "system volume information" { continue; }
            let Ok(k) = e.file_type() else { continue }; let p = e.path();
            if k.is_dir() { todo.push(p); } else if k.is_file() && (decode::is_picture(&p) || videos && VIDEO.contains(&decode::ext(&p).as_str())) { /* the size comes with the list of the folder, so the file is not opened */ if !f(kind(&p), e.metadata().map(|m| m.len()).unwrap_or(0)) { return v; } v.push(p); }
        }
        if v.len() > 200_000 { break; }
    }
    v.sort(); v
}
/// Photos on cards that were copied before. They are known by name, size and date, so the letter of the card does not matter.
static COPIED: std::sync::RwLock<Option<std::collections::HashSet<String>>> = std::sync::RwLock::new(None); static FRESH: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
fn copied_key(p: &Path, size: u64, date: i64) -> String { format!("{}|{size}|{}", p.file_name().unwrap_or_default().to_string_lossy().to_lowercase(), date / 2) }
/// Does the file lie on a card (or in a copy of its folders, as cameras make them)?
pub fn on_a_card(p: &Path) -> bool { p.components().any(|c| { let c = c.as_os_str(); crate::sys::CARD[..5].iter().any(|n| c.eq_ignore_ascii_case(n)) }) }
pub fn know_copied(v: Vec<String>) { *COPIED.write().unwrap_or_else(|e| e.into_inner()) = Some(v.into_iter().collect()); }
pub fn was_copied(p: &Path, size: u64, date: i64) -> bool { if !on_a_card(p) { return false; } COPIED.read().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|c| c.contains(&copied_key(p, size, date))) }
/// Remembers that this photo of a card has a copy now.
pub fn mark_copied(p: &Path) { if !on_a_card(p) { return; } let Ok(m) = std::fs::metadata(p) else { return }; let d = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64).unwrap_or(0); let k = copied_key(p, m.len(), d); if COPIED.write().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).insert(k.clone()) { FRESH.lock().unwrap_or_else(|e| e.into_inner()).push(k); } }
/// What has to be written down.
pub fn fresh_copied() -> Vec<String> { std::mem::take(&mut *FRESH.lock().unwrap_or_else(|e| e.into_inner())) }
/// Takes the protection of a file away or gives it back (a photo that was protected in the camera).
#[allow(clippy::permissions_set_readonly_false)] fn protect(p: &Path, on: bool) -> std::io::Result<()> { let mut q = std::fs::metadata(p)?.permissions(); if q.readonly() == on { return Ok(()); } q.set_readonly(on); std::fs::set_permissions(p, q) }
/// Removes a half copy, also when it is protected already.
fn away(p: &Path) { if std::fs::remove_file(p).is_err() { let _ = protect(p, false); let _ = std::fs::remove_file(p); } }
/// Waits until a file is really on the disk, not only in the memory of the system. A few network drives cannot be asked; then it counts as done.
fn on_disk(p: &Path) -> std::io::Result<()> {
    match std::fs::File::options().write(true).open(p).and_then(|f| f.sync_all()) { Err(e) if matches!(e.kind(), std::io::ErrorKind::Unsupported | std::io::ErrorKind::InvalidInput) || cfg!(windows) && e.raw_os_error() == Some(1) => Ok(()), r => r }
}
/// Moves a file. On the same disk it only gets another name. On another disk it is copied, and the old one goes only when the whole copy is surely on the disk; if anything fails before that, the old one stays.
pub fn move_file(f: &Path, t: &Path) -> Result<(), String> {
    if std::fs::rename(f, t).is_ok() { return Ok(()); }
    copy(f, t, true)?; if std::fs::remove_file(f).is_ok() { return Ok(()); }
    // Windows does not delete a protected file; its copy is safe now and has the same protection
    let was = std::fs::metadata(f).is_ok_and(|m| m.permissions().readonly()); if was { let _ = protect(f, false); } std::fs::remove_file(f).map_err(|e| { if was { let _ = protect(f, true); } e.to_string() })
}
/// Copies a file completely or not at all, and keeps its date. Makes the folder.
pub fn copy_file(f: &Path, t: &Path) -> Result<(), String> { copy(f, t, false) }
fn copy(f: &Path, t: &Path, sure: bool) -> Result<(), String> {
    let e = |x: std::io::Error| x.to_string(); let m = std::fs::metadata(f).map_err(e)?; if let Some(d) = t.parent() { std::fs::create_dir_all(d).map_err(e)?; }
    let part = t.with_file_name(format!("{}.part", t.file_name().unwrap_or_default().to_string_lossy()));
    // a half copy may still be there from the last time
    if part.exists() { away(&part); }
    let done = std::fs::copy(f, &part).and_then(|_| std::fs::metadata(&part)).map_err(e).and_then(|k| if k.len() == m.len() { Ok(()) } else { Err("the copy is not complete".to_string()) });
    if let Err(x) = done { away(&part); return Err(x); }
    // Windows only opens a file for writing that is not protected; the copy gets the protection of the original at the end
    let closed = m.permissions().readonly(); if closed { let _ = protect(&part, false); }
    if let Ok(q) = m.modified() { let _ = std::fs::File::options().write(true).open(&part).and_then(|f| f.set_modified(q)); }
    let r = (if sure { on_disk(&part) } else { Ok(()) }).and_then(|_| if closed { protect(&part, true) } else { Ok(()) }).and_then(|_| std::fs::rename(&part, t)).map_err(e); if r.is_err() { away(&part); return r; }
    // on Linux and Mac the new name has to reach the disk too
    #[cfg(unix)] if sure { if let Some(d) = t.parent().and_then(|d| std::fs::File::open(d).ok()) { let _ = d.sync_all(); } }
    mark_copied(f); Ok(())
}
/// Was this file copied before? A copy that got stars or keywords later has another size, but the same date of the picture.
fn same_file(a: &Path, b: &Path, m: &std::fs::Metadata) -> bool { let Ok(x) = std::fs::metadata(b) else { return false }; x.len() == m.len() || (kind(a) == 1 && x.len().abs_diff(m.len()) < 200_000 && { let (i, j) = (meta::read(a), meta::read(b)); i.taken != 0 && i.taken == j.taken && i.model == j.model && (i.w, i.h) == (j.w, j.h) }) }
/// What is known about a file; without a date inside, the date of the file is used.
pub fn dated(f: &Path) -> meta::Info { let mut i = if decode::is_picture(f) { meta::read(f) } else { Default::default() }; if i.taken == 0 { i.taken = std::fs::metadata(f).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| meta::local_time(d.as_secs() as i64)).unwrap_or(0); } i }
/// Copies photos from a card. The card is never changed. Files that are already there with the same name and size are skipped. Returns old and new names and the number of skipped ones.
pub fn import(files: &[PathBuf], o: &Import, birds: &HashMap<PathBuf, Label>, inside: bool, pr: &Progress) -> Result<(Vec<(PathBuf, PathBuf)>, usize), String> {
    if o.to.is_none() { return Err("no folder".into()); } let mut seen = HashMap::new(); pr.all.store(files.len(), SeqCst); let (mut new, mut same) = (vec![], 0);
    for (n, f) in files.iter().enumerate() {
        if pr.stop.load(SeqCst) { break; }
        *pr.note.lock().unwrap() = f.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let r = (|| -> Result<Option<PathBuf>, String> {
            let e = |x: std::io::Error| x.to_string(); let m = std::fs::metadata(f).map_err(e)?;
            let i = dated(f);
            let bird = birds.get(f); let d = folder(o, f, n + o.start, &i, bird, &mut seen); let name = o.name.replace("{trip}", &o.trip).replace("{bird}", bird.map(|b| b.name.as_str()).unwrap_or_default());
            let ext = f.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default(); let mut t = d.join(format!("{}{ext}", new_name(&name, f, n + o.start, &i)));
            if same_file(f, &t, &m) { mark_copied(f); return Ok(None); }
            t = save::free_name(&t); copy_file(f, &t)?;
            if decode::is_raw(f) { for (s, q) in meta::sidecars(f).into_iter().zip(meta::sidecars(&t)) { if s.exists() && !q.exists() { let _ = std::fs::copy(&s, &q); } } }
            if let Some(b) = bird.filter(|b| !b.words.is_empty() && kind(f) < 2) { let mut w = meta::read(&t).words; for x in &b.words { if !w.iter().any(|k| k.to_lowercase() == x.to_lowercase()) { w.push(x.clone()); } } if let Err(x) = meta::write_words(&t, &w, inside) { pr.errors.lock().unwrap().push(format!("{}: {x}", t.display())); } }
            Ok(Some(t))
        })();
        match r { Ok(Some(t)) => new.push((f.clone(), t)), Ok(None) => same += 1, Err(x) => pr.errors.lock().unwrap().push(format!("{}: {x}", f.display())) }
        pr.done.fetch_add(1, SeqCst);
    }
    Ok((new, same))
}

fn small(f: &Path, side: usize) -> Result<Pic, String> { let s = crate::develop::edited::open(f, side, false)?.pic; let (w, h) = s.fit(side, side); Ok(if w < s.w { s.resized(w, h) } else { s }) }
/// Small JPEG copies in a new folder, for e-mail and chat.
pub fn small_copies(files: &[PathBuf], side: usize, dir: &Path, pr: &Progress) -> Result<u64, String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?; pr.all.store(files.len(), SeqCst); let mut all = 0;
    for f in files { if pr.stop.load(SeqCst) { break; } match small(f, side).and_then(|p| save::jpeg(&p, 86)) { Ok(j) => { all += j.len() as u64; std::fs::write(save::free_name(&dir.join(format!("{}.jpg", f.file_stem().unwrap_or_default().to_string_lossy()))), j).map_err(|e| e.to_string())?; } Err(e) => pr.errors.lock().unwrap().push(format!("{}: {e}", f.display())) } pr.done.fetch_add(1, SeqCst); }
    Ok(all)
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Show { pub title: String, pub side: usize, pub secs: f32, pub names: bool, pub again: bool, pub walk: bool }
impl Default for Show { fn default() -> Self { Show { title: String::new(), side: 1920, secs: 5.0, names: false, again: true, walk: false } } }
/// A slide show in one file that every web browser can play, without the internet.
pub fn web_show(files: &[PathBuf], music: &[PathBuf], o: &Show, to: &Path, pr: &Progress) -> Result<(), String> {
    use base64::{engine::general_purpose::STANDARD, Engine}; use std::io::Write;
    pr.all.store(files.len(), SeqCst); let html = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;");
    let tmp = to.with_extension("part"); let e = |x: std::io::Error| x.to_string(); let mut w = std::io::BufWriter::new(std::fs::File::create(&tmp).map_err(e)?);
    let r = (|| -> Result<(), String> {
        let (a, b) = include_str!("../assets/show.html").split_once("<!--PICTURES-->").ok_or("page")?;
        let opt = serde_json::json!({ "secs": o.secs, "names": o.names, "again": o.again, "walk": o.walk });
        let fill = |s: &str| s.replace("{TITLE}", &html(&o.title)).replace("{OPTIONS}", &opt.to_string());
        w.write_all(fill(a).as_bytes()).map_err(e)?;
        let mut n = 0;
        for f in files {
            if pr.stop.load(SeqCst) { return Err(crate::lang::t("Stopped").into()); }
            match small(f, o.side).and_then(|p| save::jpeg(&p, 88)) { Ok(j) => { n += 1; writeln!(w, "<figure><img alt=\"\" src=\"data:image/jpeg;base64,{}\"><figcaption>{}</figcaption></figure>", STANDARD.encode(j), html(&f.file_stem().unwrap_or_default().to_string_lossy())).map_err(e)?; } Err(x) => pr.errors.lock().unwrap().push(format!("{}: {x}", f.display())) }
            pr.done.fetch_add(1, SeqCst);
        }
        if n == 0 { return Err("no picture could be opened".into()); }
        for m in music { let d = std::fs::read(m).map_err(e)?; let k = match decode::ext(m).as_str() { "wav" => "wav", "flac" => "flac", "ogg" => "ogg", _ => "mpeg" }; writeln!(w, "<audio src=\"data:audio/{k};base64,{}\"></audio>", STANDARD.encode(d)).map_err(e)?; }
        w.write_all(fill(b).as_bytes()).map_err(e)?; w.flush().map_err(e)
    })();
    drop(w); if r.is_err() { let _ = std::fs::remove_file(&tmp); } r?; std::fs::rename(&tmp, to).map_err(e)
}

/// One moving GIF from several pictures. All are fitted into the size of the first.
pub fn make_gif(files: &[PathBuf], side: usize, ms: u32, pr: &Progress) -> Result<Vec<u8>, String> {
    use rayon::prelude::*; pr.all.store(files.len() * 2, SeqCst);
    let v: Vec<Pic> = files.par_iter().filter_map(|f| { let r = small(f, side); pr.done.fetch_add(1, SeqCst); r.map_err(|e| pr.errors.lock().unwrap().push(format!("{}: {e}", f.display()))).ok() }).collect();
    let Some(a) = v.first() else { return Err("no picture could be opened".into()) }; let (w, h) = (a.w, a.h); let mut b = vec![];
    { let mut g = image::codecs::gif::GifEncoder::new_with_speed(&mut b, 10); g.set_repeat(image::codecs::gif::Repeat::Infinite).map_err(|e| e.to_string())?;
      for p in &v { if pr.stop.load(SeqCst) { return Err(crate::lang::t("Stopped").into()); } let q = if (p.w, p.h) == (w, h) { p.clone() } else { let (a, b) = p.fit(w, h); let mut q = Pic::new(w, h, [0, 0, 0, 255]); crate::edit::paste(&mut q, &p.resized(a, b), ((w - a) / 2) as isize, ((h - b) / 2) as isize, 1.0); q }; let i = image::RgbaImage::from_raw(w as u32, h as u32, q.px).ok_or("size")?; g.encode_frame(image::Frame::from_parts(i, 0, 0, image::Delay::from_numer_denom_ms(ms, 1))).map_err(|e| e.to_string())?; pr.done.fetch_add(1, SeqCst); } }
    Ok(b)
}
/// One TIFF file with a page for every picture.
pub fn make_tiff(files: &[PathBuf], side: usize, pr: &Progress) -> Result<Vec<u8>, String> {
    pr.all.store(files.len(), SeqCst); let mut b = std::io::Cursor::new(vec![]); let mut n = 0;
    { let mut t = tiff::encoder::TiffEncoder::new(&mut b).map_err(|e| e.to_string())?.with_compression(tiff::encoder::Compression::Lzw).with_predictor(tiff::encoder::Predictor::Horizontal);
      for f in files { if pr.stop.load(SeqCst) { return Err(crate::lang::t("Stopped").into()); } match small(f, side) { Ok(p) => { let v: Vec<u8> = p.px.chunks_exact(4).flat_map(|c| [c[0], c[1], c[2]]).collect(); t.write_image::<tiff::encoder::colortype::RGB8>(p.w as u32, p.h as u32, &v).map_err(|e| e.to_string())?; n += 1; } Err(e) => pr.errors.lock().unwrap().push(format!("{}: {e}", f.display())) } pr.done.fetch_add(1, SeqCst); } }
    if n == 0 { return Err("no picture could be opened".into()); } Ok(b.into_inner())
}
/// The pages of a TIFF file.
pub fn tiff_pages(d: &[u8]) -> Result<Vec<Pic>, String> {
    use tiff::{decoder::{Decoder, DecodingResult as R}, ColorType as C}; let e = |x: tiff::TiffError| x.to_string();
    let mut t = Decoder::new(std::io::Cursor::new(d)).map_err(e)?; let mut v = vec![];
    loop {
        let (w, h) = t.dimensions().map_err(e)?; let c = t.colortype().map_err(e)?; let b: Vec<u8> = match t.read_image().map_err(e)? { R::U8(v) => v, R::U16(v) => v.into_iter().map(|x| (x >> 8) as u8).collect(), _ => return Err("this kind of TIFF page is not known".into()) };
        let n = match c { C::Gray(8 | 16) => 1, C::RGB(8 | 16) => 3, C::RGBA(8 | 16) => 4, _ => return Err("this kind of TIFF page is not known".into()) };
        if b.len() < w as usize * h as usize * n { return Err("the file is damaged".into()); }
        v.push(Pic { w: w as usize, h: h as usize, px: b.chunks_exact(n).take(w as usize * h as usize).flat_map(|c| match n { 1 => [c[0], c[0], c[0], 255], 3 => [c[0], c[1], c[2], 255], _ => [c[0], c[1], c[2], c[3]] }).collect() });
        if !t.more_images() || v.len() > 2000 { return Ok(v); } t.next_image().map_err(e)?;
    }
}
/// Saves every page or moving picture of a file as its own PNG file, in a folder beside it.
pub fn split(f: &Path, pr: &Progress) -> Result<(PathBuf, usize), String> {
    let v = if matches!(decode::ext(f).as_str(), "tif" | "tiff") { tiff_pages(&std::fs::read(f).map_err(|e| e.to_string())?)? } else { decode::open(f, 0, false)?.frames.into_iter().map(|x| x.0).collect() };
    if v.len() < 2 { return Err(crate::lang::t("This file has only one page.").into()); }
    let s = f.file_stem().unwrap_or_default().to_string_lossy().into_owned(); let d = save::free_name(&f.with_file_name(format!("{s} pages"))); std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    pr.all.store(v.len(), SeqCst); let o = save::SaveOpt { format: "png".into(), ..Default::default() };
    for (i, p) in v.iter().enumerate() { if pr.stop.load(SeqCst) { break; } save::write(p, &d.join(format!("{s} {:03}.png", i + 1)), &o, None)?; pr.done.fetch_add(1, SeqCst); }
    Ok((d, v.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn moving_keeps_one_whole_photo() {
        let d = std::env::temp_dir().join(format!("pes-move-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); let (a, b) = (d.join("a.nef"), d.join("x/b.nef")); let there = |p: &Path| std::fs::read(p).ok();
        // the way for another disk, with a photo that is protected in the camera
        std::fs::write(&a, b"photo").unwrap(); let when = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_600_000_000); std::fs::File::options().write(true).open(&a).unwrap().set_modified(when).unwrap(); let mut q = std::fs::metadata(&a).unwrap().permissions(); q.set_readonly(true); std::fs::set_permissions(&a, q).unwrap();
        copy(&a, &b, true).unwrap(); let m = std::fs::metadata(&b).unwrap(); assert!(m.permissions().readonly()); assert_eq!(m.modified().unwrap(), when); assert_eq!((there(&a), there(&b)), (Some(b"photo".to_vec()), Some(b"photo".to_vec()))); assert!(!d.join("x/b.nef.part").exists());
        // it cannot arrive: the photo stays where it is and nothing half is left
        std::fs::create_dir_all(d.join("full/c.nef/in")).unwrap(); assert!(move_file(&a, &d.join("full/c.nef")).is_err()); assert_eq!(there(&a), Some(b"photo".to_vec())); assert!(!d.join("full/c.nef.part").exists());
        // a protected photo really goes to the other disk
        { let z = d.join("z.nef"); copy(&a, &z, true).unwrap(); let _ = protect(&a, false); protect(&a, true).unwrap(); assert!(std::fs::remove_file(&z).is_ok() || { protect(&z, false).unwrap(); std::fs::remove_file(&z).is_ok() }); }
        move_file(&a, &d.join("c.nef")).unwrap(); assert_eq!((there(&a), there(&d.join("c.nef"))), (None, Some(b"photo".to_vec())));
        #[cfg(target_os = "linux")] { let far = PathBuf::from(format!("/dev/shm/pes-move-{}.nef", std::process::id())); if Path::new("/dev/shm").is_dir() { assert!(std::fs::rename(d.join("c.nef"), &far).is_err(), "this should be another disk"); move_file(&d.join("c.nef"), &far).unwrap(); assert_eq!((there(&d.join("c.nef")), there(&far)), (None, Some(b"photo".to_vec()))); let _ = std::fs::remove_file(far); } }
        let _ = std::fs::remove_dir_all(&d);
    }
    fn dir(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("pvai-{n}-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d }
    fn pic(p: &Path, c: u8) { std::fs::write(p, save::jpeg(&Pic::new(64, 48, [c, 90, 30, 255]), 90).unwrap()).unwrap(); }
    #[test] fn copied_photos_are_known() {
        let d = std::env::temp_dir().join(format!("pes-copied-{}", std::process::id())); let c = d.join("DCIM").join("100TEST"); std::fs::create_dir_all(&c).unwrap(); let f = c.join("A1.NEF"); std::fs::write(&f, b"abc").unwrap(); let m = std::fs::metadata(&f).unwrap(); let t = m.modified().unwrap().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
        assert!(!was_copied(&f, 3, t)); copy_file(&f, &d.join("out").join("A1.NEF")).unwrap(); assert!(was_copied(&f, 3, t)); assert!(!was_copied(&d.join("out").join("A1.NEF"), 3, t)); assert!(!was_copied(&f, 4, t)); std::fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn card_is_copied_once() {
        let d = dir("card"); let c = d.join("card/DCIM/100"); std::fs::create_dir_all(&c).unwrap(); pic(&c.join("a.jpg"), 10); pic(&c.join("b.jpg"), 200); std::fs::write(c.join("film.mp4"), "x").unwrap(); std::fs::write(c.join("note.txt"), "x").unwrap();
        std::fs::create_dir_all(d.join("card/Holiday")).unwrap(); pic(&d.join("card/Holiday/x.jpg"), 5);
        let v = on_card(&d.join("card"), true); assert_eq!(v.len(), 3); assert_eq!(on_card(&d.join("card"), false).len(), 2);
        let o = Import { to: Some(d.join("new")), order: "{year}/{date}".into(), ..Default::default() }; let no = HashMap::new(); let go = |v: &[PathBuf], o: &Import, b: &HashMap<PathBuf, Label>| { let (n, s) = import(v, o, b, true, &Default::default()).unwrap(); (n.into_iter().map(|x| x.1).collect::<Vec<_>>(), s) };
        let (n, s) = go(&v, &o, &no); assert_eq!((n.len(), s), (3, 0)); assert!(n[0].exists()); assert_eq!(n[0].strip_prefix(d.join("new")).unwrap().components().count(), 3);
        let (n, s) = go(&v, &o, &no); assert_eq!((n.len(), s), (0, 3)); assert_eq!(on_card(&d.join("card"), true).len(), 3);
        // the same name with other contents must not be lost
        pic(&c.join("a.jpg"), 11); std::fs::write(c.join("a.jpg"), [std::fs::read(c.join("a.jpg")).unwrap(), vec![0]].concat()).unwrap(); let (n, s) = go(&v, &o, &no); assert_eq!((n.len(), s), (1, 2)); assert!(n[0].to_string_lossy().contains("a (2)"));
        // folders with the name of the bird; a folder with another name of the same bird is found again
        let o = Import { order: "{bird} - {trip}".into(), trip: "Đà Nẵng 12/2026".into(), ..o }; std::fs::create_dir_all(d.join("new/common kingfisher - Đà Nẵng 12-2026")).unwrap();
        let b: HashMap<PathBuf, Label> = [(v[0].clone(), Label { name: "Bồng chanh".into(), also: vec!["Common Kingfisher".into()], words: vec!["Bồng chanh".into()] }), (v[1].clone(), Label { name: "Sả đầu nâu".into(), ..Default::default() })].into();
        let (n, _) = go(&v, &o, &b); let f = |i: usize| n[i].parent().unwrap().file_name().unwrap().to_string_lossy().into_owned(); assert_eq!([f(0), f(1), f(2)], ["common kingfisher - Đà Nẵng 12-2026", "Sả đầu nâu - Đà Nẵng 12-2026", "Đà Nẵng 12-2026"].map(String::from)); assert_eq!(meta::read(&n[0]).words, ["Bồng chanh"]); assert!(meta::read(&v[0]).words.is_empty());
        let o = Import { order: "{bird}".into(), ..o }; for x in ["Kingfisher - Common Kingfisher young", "Kingfisher - Common Kingfisher"] { std::fs::create_dir_all(d.join("new").join(x)).unwrap(); } assert!(folder(&o, &v[0], 1, &dated(&v[0]), b.get(&v[0]), &mut HashMap::new()).ends_with("Kingfisher - Common Kingfisher"));
        let mut o = Import { order: "{year}/{bird}/{trip}".into(), trip: String::new(), ..o }; assert_eq!(folder(&o, &v[0], 1, &dated(&v[0]), None, &mut HashMap::new()).strip_prefix(d.join("new")).unwrap().components().count(), 1); o.raw = false; assert!(!o.wants(Path::new("a.NEF")) && o.wants(Path::new("a.jpg")) && o.wants(Path::new("a.MOV")));
        std::fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn pages_come_back() {
        let d = dir("pages"); let v: Vec<PathBuf> = (0..3).map(|i| { let p = d.join(format!("{i}.jpg")); pic(&p, i as u8 * 100); p }).collect();
        for (n, b) in [("x.tif", make_tiff(&v, 800, &Default::default()).unwrap()), ("x.gif", make_gif(&v, 800, 200, &Default::default()).unwrap())] { let f = d.join(n); std::fs::write(&f, b).unwrap(); let (o, k) = split(&f, &Default::default()).unwrap(); assert_eq!(k, 3, "{n}"); let q = decode::open(&o.join("x 003.png"), 0, false).unwrap().pic; assert_eq!((q.w, q.h), (64, 48)); assert!(q.at(20, 20)[0].abs_diff(200) < 12); }
        assert!(split(&v[0], &Default::default()).is_err());
        web_show(&v, &[], &Show { title: "A <b>".into(), ..Default::default() }, &d.join("s.html"), &Default::default()).unwrap(); let s = std::fs::read_to_string(d.join("s.html")).unwrap(); assert_eq!(s.matches("<figure>").count(), 3); assert!(s.contains("A &lt;b>") && !s.contains("{TITLE}") && !s.contains("{OPTIONS}"));
        assert!(small_copies(&v, 32, &d.join("m"), &Default::default()).unwrap() > 100);
        std::fs::remove_dir_all(d).unwrap();
    }
}

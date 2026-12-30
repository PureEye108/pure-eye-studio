//! Photos that were worked on look worked on everywhere in the program: thumbnails, large view, slide show, converting.
use super::{settings, Doc}; use crate::retouch::file;
use crate::{decode::{self, Pic, Shot}, store};
use std::path::{Path, PathBuf};
pub const SIDE: usize = 2560;
fn time(p: &Path) -> Option<u128> { std::fs::metadata(p).and_then(|m| m.modified()).ok()?.duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_millis()) }
/// The key for the thumbnail store changes with every change of the settings.
pub fn key(p: &Path, k: &str) -> String { let k = match time(&file::beside(p)) { Some(t) => format!("{k}|lay {t}"), None => k.to_string() }; let k = k.as_str(); match time(&settings::sidecar(p)) { Some(t) => format!("{k}|dev {t}"), None => k.into() } }
fn place(p: &Path) -> PathBuf { use sha2::Digest; let h = sha2::Sha256::digest(p.to_string_lossy().as_bytes()); store::data_dir().join("edited").join(format!("{}.jpg", h.iter().take(12).map(|b| format!("{b:02x}")).collect::<String>())) }
/// Keeps a finished picture for quick viewing.
pub fn keep(p: &Path, pic: &Pic, full: (usize, usize)) { let f = place(p); let _ = std::fs::create_dir_all(f.parent().unwrap()); if let (Ok(j), Some(t)) = (crate::save::jpeg(pic, 92), time(&settings::sidecar(p))) { let mut d = format!("{t} {} {}\n", full.0, full.1).into_bytes(); d.extend(j); let _ = std::fs::write(&f, d); } }
fn kept(p: &Path) -> Option<Shot> { let t = time(&settings::sidecar(p))?; let d = std::fs::read(place(p)).ok()?; let i = d.iter().position(|b| *b == b'\n')?; let h = String::from_utf8_lossy(&d[..i]).into_owned(); let mut w = h.split(' '); if w.next()?.parse::<u128>().ok()? != t { return None; } let full = (w.next()?.parse().ok()?, w.next()?.parse().ok()?); let s = decode::open_bytes(&d[i + 1..], "jpg", 0, false).ok()?; Some(Shot { full, developed: true, ..s }) }
fn make(p: &Path, want: usize) -> Option<Shot> {
    // one after the other: every photo needs about one GB of memory while it is worked out
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(()); let _g = ONE.lock().unwrap_or_else(|e| e.into_inner()); if (1..=SIDE).contains(&want) { if let Some(s) = kept(p) { return Some(s); } }
    let s = settings::load(p)?; let s = &s.versions[s.now].1; let mut d = Doc::open(p).ok()?; d.wait = !(1..=SIDE).contains(&want); let full = d.size(s); let pic = if (1..=SIDE).contains(&want) { let q = d.small(s, SIDE.min(full.0.max(full.1))).pic(); keep(p, &q, full); q } else { d.whole(s) };
    Some(Shot { pic, full, frames: vec![], developed: true })
}
/// Like `decode::open`, but with the user's work on the photo.
pub fn open(p: &Path, want: usize, develop: bool) -> Result<Shot, String> {
    if crate::video::is_video(p) { return crate::video::poster(p, want); }
    // the detail editor comes last, so its picture is the finished one
    let l = file::beside(p); if l.exists() { if (1..=SIDE).contains(&want) { if let Some((j, full)) = file::quick(&l) { if let Ok(s) = decode::open_bytes(&j, "jpg", 0, false) { return Ok(Shot { full, developed: true, ..s }); } } } else if let Ok((d, _)) = file::load(&l) { let pic = d.picture(); return Ok(Shot { full: (pic.w, pic.h), pic, frames: vec![], developed: true }); } } developed(p, want, develop)
}
/// The photo with its RAW settings, without the layers of the detail editor.
pub fn developed(p: &Path, want: usize, develop: bool) -> Result<Shot, String> { if settings::sidecar(p).exists() { if let Some(s) = (1..=SIDE).contains(&want).then(|| kept(p)).flatten().or_else(|| std::panic::catch_unwind(|| make(p, want)).ok().flatten()) { return Ok(s); } } decode::open(p, want, develop) }
pub fn thumbnail(p: &Path, size: usize) -> Result<(Pic, (usize, usize)), String> { if crate::video::is_video(p) { let mut s = crate::video::poster(p, size).unwrap_or_else(|_| Shot { pic: Pic::new(320, 180, [44, 47, 50, 255]), full: (0, 0), frames: vec![], developed: false }); crate::video::sign(&mut s.pic); return Ok((s.pic, s.full)); } if !settings::sidecar(p).exists() && !file::beside(p).exists() { return decode::thumbnail(p, size); } let s = open(p, size, false)?; let (w, h) = s.pic.fit(size, size); Ok((s.pic.resized_with(w, h, fast_image_resize::FilterType::CatmullRom), s.full)) }
/// Tells apart the RAW settings that a picture was made with.
pub fn stamp(p: &Path) -> u64 { time(&settings::sidecar(p)).map(|t| t as u64).unwrap_or(0) }

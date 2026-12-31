//! Photos that were worked on look worked on everywhere in the program: thumbnails, large view, slide show, converting.
use super::{settings, Doc}; use crate::retouch::file;
use crate::{decode::{self, Pic, Shot}, store};
use std::path::{Path, PathBuf};
pub const SIDE: usize = 2560;
fn time(p: &Path) -> Option<u128> { std::fs::metadata(p).and_then(|m| m.modified()).ok()?.duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_millis()) }
/// The key for the thumbnail store changes with every change of the settings.
pub fn key(p: &Path, k: &str) -> String { let k = match time(&crate::craft::beside(p)) { Some(t) => format!("{k}|psd {t}"), None => k.to_string() }; let k = k.as_str(); let k = match time(&file::beside(p)) { Some(t) => format!("{k}|lay {t}"), None => k.to_string() }; let k = k.as_str(); match time(&settings::sidecar(p)) { Some(t) => format!("{k}|dev {t}"), None => k.into() } }
fn place(p: &Path) -> PathBuf { use sha2::Digest; let h = sha2::Sha256::digest(p.to_string_lossy().as_bytes()); store::data_dir().join("edited").join(format!("{}.jpg", h.iter().take(12).map(|b| format!("{b:02x}")).collect::<String>())) }
/// Keeps a finished picture for quick viewing.
pub fn keep(p: &Path, pic: &Pic, full: (usize, usize)) { let f = place(p); let _ = std::fs::create_dir_all(f.parent().unwrap()); if let (Ok(j), Some(t)) = (crate::save::jpeg(pic, 92), time(&settings::sidecar(p))) { let mut d = format!("{t} {} {}\n", full.0, full.1).into_bytes(); d.extend(j); let _ = std::fs::write(&f, d); } }
fn kept(p: &Path) -> Option<Shot> { let t = time(&settings::sidecar(p))?; let d = std::fs::read(place(p)).ok()?; let i = d.iter().position(|b| *b == b'\n')?; let h = String::from_utf8_lossy(&d[..i]).into_owned(); let mut w = h.split(' '); if w.next()?.parse::<u128>().ok()? != t { return None; } let full = (w.next()?.parse().ok()?, w.next()?.parse().ok()?); let s = decode::open_bytes(&d[i + 1..], "jpg", 0, false).ok()?; Some(Shot { full, developed: true, ..s }) }
pub fn when(p: &Path) -> u128 { time(p).unwrap_or(0) }
fn note(p: &Path) -> std::path::PathBuf { place(p).with_extension("craft.txt") }
/// time of the working file when it was made, and of the settings it was made from
fn noted(p: &Path) -> Option<(u128, u128)> { let s = std::fs::read_to_string(note(p)).ok()?; let mut w = s.split_whitespace(); Some((w.next()?.parse().ok()?, w.next()?.parse().ok()?)) }
fn source(p: &Path) -> u128 { when(&settings::sidecar(p)).max(when(&file::beside(p))) }
/// The working file for PhotoCraft was saved there since it was made.
pub fn touched(p: &Path) -> bool { time(&crate::craft::beside(p)).is_some_and(|t| noted(p).is_none_or(|n| n.0 != t)) }
/// The work in PhotoCraft is the newest: the finished picture is there.
pub fn craft_wins(p: &Path) -> bool { touched(p) && when(&crate::craft::beside(p)) >= when(&file::beside(p)) }
/// The photo was developed again, or worked on in the quick editor, after it went over.
pub fn craft_old(p: &Path) -> bool { touched(p) && noted(p).is_some_and(|n| n.1 != source(p)) }
/// The working file for PhotoCraft. Work that is in it stays, unless `renew`: then it goes to the recycle bin.
pub fn to_craft(p: &Path, renew: bool) -> Result<std::path::PathBuf, String> {
    let f = crate::craft::beside(p); if touched(p) { if !renew { return Ok(f); } trash::delete(&f).map_err(|e| e.to_string())?; } else if !renew && f.exists() && noted(p).is_some_and(|n| n.1 == source(p)) { return Ok(f); }
    let s = source(p); let f = crate::craft::make(p)?; let n = note(p); if let Some(d) = n.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; } std::fs::write(n, format!("{} {s}", when(&f))).map_err(|e| e.to_string())?; Ok(f)
}
/// Takes the working file away (about half a GB) when nothing was ever saved in it: the program can make the same one again. A file with work in it, or one that the program did not make itself, stays. True: it is gone.
pub fn tidy(p: &Path) -> bool {
    let f = crate::craft::beside(p); let Some(n) = noted(p) else { return false }; if time(&f) != Some(n.0) { return false; }
    match std::fs::remove_file(&f) { Ok(()) => { let _ = std::fs::remove_file(note(p)); true } Err(e) => { store::log(&format!("{}: {e}", f.display())); false } }
}
/// The picture that the large editor saved, when that is the newest work on this photo.
fn craft(p: &Path, want: usize) -> Option<Shot> {
    let t = time(&crate::craft::beside(p))?; if !craft_wins(p) { return None; } let small = (1..=SIDE).contains(&want); let f = place(p).with_extension("craft.jpg");
    if small { if let Some(s) = std::fs::read(&f).ok().and_then(|d| { let i = d.iter().position(|b| *b == b'\n')?; let h = String::from_utf8_lossy(&d[..i]).into_owned(); let mut w = h.split(' '); if w.next()?.parse::<u128>().ok()? != t { return None; } let full = (w.next()?.parse().ok()?, w.next()?.parse().ok()?); Some(Shot { full, developed: true, ..decode::open_bytes(&d[i + 1..], "jpg", 0, false).ok()? }) }) { return Some(s); } }
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(()); let _g = ONE.lock().unwrap_or_else(|e| e.into_inner()); let s = crate::craft::shot(p)?; if !small { return Some(s); } let (w, h) = s.pic.fit(SIDE, SIDE); let q = if w < s.pic.w { s.pic.resized_with(w, h, fast_image_resize::FilterType::CatmullRom) } else { s.pic }; let _ = std::fs::create_dir_all(f.parent()?); if let Ok(j) = crate::save::jpeg(&q, 92) { let mut d = format!("{t} {} {}\n", s.full.0, s.full.1).into_bytes(); d.extend(j); let _ = std::fs::write(&f, d); } Some(Shot { pic: q, ..s })
}
fn make(p: &Path, want: usize) -> Option<Shot> {
    // one after the other: every photo needs about one GB of memory while it is worked out
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(()); let _g = ONE.lock().unwrap_or_else(|e| e.into_inner()); if (1..=SIDE).contains(&want) { if let Some(s) = kept(p) { return Some(s); } }
    let s = settings::load(p)?; let s = &s.versions[s.now].1; let mut d = Doc::open(p).ok()?; d.wait = !(1..=SIDE).contains(&want); let full = d.size(s); let pic = if (1..=SIDE).contains(&want) { let q = d.small(s, SIDE.min(full.0.max(full.1))).pic(); keep(p, &q, full); q } else { d.whole(s) };
    Some(Shot { pic, full, frames: vec![], developed: true })
}
/// Like `decode::open`, but with the user's work on the photo.
pub fn open(p: &Path, want: usize, develop: bool) -> Result<Shot, String> {
    if crate::video::is_video(p) { return crate::video::poster(p, want); }
    if let Some(s) = craft(p, want) { return Ok(s); }
    // the detail editor comes last, so its picture is the finished one
    let l = file::beside(p); if l.exists() { if (1..=SIDE).contains(&want) { if let Some((j, full)) = file::quick(&l) { if let Ok(s) = decode::open_bytes(&j, "jpg", 0, false) { return Ok(Shot { full, developed: true, ..s }); } } } else if let Ok((d, _)) = file::load(&l) { let pic = d.picture(); return Ok(Shot { full: (pic.w, pic.h), pic, frames: vec![], developed: true }); } } developed(p, want, develop)
}
/// The photo with its RAW settings, without the layers of the detail editor.
pub fn developed(p: &Path, want: usize, develop: bool) -> Result<Shot, String> { if settings::sidecar(p).exists() { if let Some(s) = (1..=SIDE).contains(&want).then(|| kept(p)).flatten().or_else(|| std::panic::catch_unwind(|| make(p, want)).ok().flatten()) { return Ok(s); } } decode::open(p, want, develop) }
pub fn thumbnail(p: &Path, size: usize) -> Result<(Pic, (usize, usize)), String> { if crate::video::is_video(p) { let mut s = crate::video::poster(p, size).unwrap_or_else(|_| Shot { pic: Pic::new(320, 180, [44, 47, 50, 255]), full: (0, 0), frames: vec![], developed: false }); crate::video::sign(&mut s.pic); return Ok((s.pic, s.full)); } if !settings::sidecar(p).exists() && !file::beside(p).exists() && !crate::craft::beside(p).exists() { return decode::thumbnail(p, size); } let s = open(p, size, false)?; let (w, h) = s.pic.fit(size, size); Ok((s.pic.resized_with(w, h, fast_image_resize::FilterType::CatmullRom), s.full)) }
/// Tells apart the RAW settings that a picture was made with.
pub fn stamp(p: &Path) -> u64 { time(&settings::sidecar(p)).map(|t| t as u64).unwrap_or(0) }
#[cfg(test)] mod craft_tests { use super::*;
    /// The whole way: hand over, untouched, saved over there, developed again.
    #[test] fn to_photocraft_and_back() {
        let d = std::env::temp_dir().join(format!("pes-craft-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); let p = d.join("a.png"); crate::save::write(&Pic::new(64, 48, [200, 40, 20, 255]), &p, &crate::save::SaveOpt { format: "png".into(), quality: 90, keep_info: false }, None).unwrap(); let before = std::fs::read(&p).unwrap();
        let f = to_craft(&p, false).unwrap(); assert!(f.ends_with("a.png.psd") && crate::craft::is_work(&f) && !crate::video::is_shown(&f)); assert!(!touched(&p) && !craft_wins(&p)); assert!(crate::craft::shot(&p).is_none()); assert_eq!(open(&p, 0, false).unwrap().pic.px[..3], [200, 40, 20]);
        std::thread::sleep(std::time::Duration::from_millis(20)); std::fs::write(&f, crate::retouch::psd::write(&crate::retouch::Doc::new(&Pic::new(64, 48, [0, 0, 250, 255]), "x")).unwrap()).unwrap();
        assert!(touched(&p) && craft_wins(&p) && !craft_old(&p)); assert_eq!(open(&p, 0, false).unwrap().pic.px[2], 250); assert!(thumbnail(&p, 32).unwrap().0.px[2] > 240); let kept = std::fs::read(&f).unwrap(); assert_eq!(to_craft(&p, false).unwrap(), f); assert_eq!(std::fs::read(&f).unwrap(), kept); assert_eq!(std::fs::read(&p).unwrap(), before);
        let s = settings::Saved { app: "t".into(), now: 0, versions: vec![(String::new(), settings::Settings { profile_amount: 0.5, ..Default::default() })] }; settings::save(&p, &s).unwrap(); assert!(craft_old(&p) && craft_wins(&p)); let _ = std::fs::remove_dir_all(&d);
    }
    /// Only a working file without any work in it goes away; the photo and saved layers never do.
    #[test] fn only_untouched_files_go() {
        let d = std::env::temp_dir().join(format!("pes-tidy-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); let p = d.join("a.png"); crate::save::write(&Pic::new(64, 48, [200, 40, 20, 255]), &p, &crate::save::SaveOpt { format: "png".into(), quality: 90, keep_info: false }, None).unwrap(); let before = std::fs::read(&p).unwrap();
        let f = to_craft(&p, false).unwrap(); assert!(tidy(&p) && !f.exists() && !tidy(&p)); assert_eq!(std::fs::read(&p).unwrap(), before);
        // made again, and this time something is saved in it
        let f = to_craft(&p, false).unwrap(); std::thread::sleep(std::time::Duration::from_millis(20)); std::fs::write(&f, b"saved work").unwrap(); assert!(!tidy(&p)); assert_eq!(std::fs::read(&f).unwrap(), b"saved work");
        // a Photoshop file that the user put there himself
        let q = d.join("b.png"); std::fs::copy(&p, &q).unwrap(); let g = crate::craft::beside(&q); std::fs::write(&g, b"my own").unwrap(); assert!(!tidy(&q) && g.exists()); let _ = std::fs::remove_dir_all(&d);
    }
}

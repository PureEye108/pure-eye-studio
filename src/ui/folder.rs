//! Another name for a folder, and "done": the word and the day at the end of its name.
use super::{style::ic, App};
use crate::lang::t;
use eframe::egui::{self, Align2, Color32, RichText};
use std::{path::{Path, PathBuf}, time::{Duration, Instant}};

/// The name without the mark, when a folder is marked: "107BIRDN done 2026-12-31" or "107BIRDN done 2026-12-31 (2)".
pub fn unmarked(n: &str) -> Option<&str> {
    let s = n.strip_suffix(')').and_then(|s| s.rsplit_once(" (")).filter(|s| !s.1.is_empty() && s.1.bytes().all(|b| b.is_ascii_digit())).map(|s| s.0).unwrap_or(n);
    let (a, d) = s.rsplit_once(" done ")?; let b = d.as_bytes(); (!a.trim().is_empty() && b.len() == 10 && b.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() })).then_some(a)
}
pub fn today() -> String { chrono::Local::now().format("%Y-%m-%d").to_string() }
/// Year, month and day, so that the folders sort by themselves. The sign / cannot be used in a name.
fn marked(p: &Path, day: &str) -> PathBuf { let n = p.file_name().unwrap_or_default().to_string_lossy().into_owned(); (1..999).map(|k| p.with_file_name(if k == 1 { format!("{n} done {day}") } else { format!("{n} done {day} ({k})") })).find(|q| !q.exists()).unwrap_or_else(|| p.into()) }
/// A folder that a camera made on its card: 107BIRDN in DCIM. The camera finds its photos only under this name.
fn of_camera(p: &Path) -> bool { let n = p.file_name().unwrap_or_default().to_string_lossy().into_owned(); n.len() == 8 && n.bytes().take(3).all(|b| b.is_ascii_digit()) && p.parent().and_then(|u| u.file_name()).is_some_and(|u| u.eq_ignore_ascii_case("DCIM")) }
fn other(x: &Path, a: &Path, b: &Path) -> PathBuf { match x.strip_prefix(a) { Ok(s) if s.as_os_str().is_empty() => b.into(), Ok(s) => b.join(s), Err(_) => x.into() } }
fn again(a: &Path, b: &Path, tries: usize) -> std::io::Result<()> { let mut n = 0; loop { match std::fs::rename(a, b) { Ok(()) => return Ok(()), Err(e) if n >= tries || !a.exists() || (b.exists() && a.to_string_lossy().to_lowercase() != b.to_string_lossy().to_lowercase()) => return Err(e), Err(_) => { n += 1; std::thread::sleep(Duration::from_millis(200)); } } } }
/// Our own background work lets go of its files first. Virus scanners hold files for a moment, so a refusal is tried again.
/// Windows also refuses when a window of File Explorer shows a folder inside: then the content moves into a new folder with the new name.
fn rename(a: &Path, b: &Path) -> Result<(), String> {
    use std::sync::atomic::Ordering::SeqCst; struct Free; impl Drop for Free { fn drop(&mut self) { crate::decode::HOLD.store(false, SeqCst); } } let _f = Free; crate::decode::HOLD.store(true, SeqCst); let t = Instant::now();
    while t.elapsed().as_secs() < 8 && (crate::decode::open_in(a) || super::work::AT_WORK.load(SeqCst) > 0) { std::thread::sleep(Duration::from_millis(20)); }
    let e = match again(a, b, if cfg!(windows) { 6 } else { 2 }) { Ok(()) => return Ok(()), Err(e) => e }; if !cfg!(windows) || !matches!(e.raw_os_error(), Some(5 | 32)) || b.exists() { return Err(e.to_string()); }
    crate::store::log(&format!("rename a folder: {e}, moving what is in it")); pour(a, b).map_err(|x| { let who = holders(a); if who.is_empty() { x.to_string() } else { format!("{} ({})", who.join(", "), x) } })
}
/// Moves everything in `a` into the new folder `b`, on the same drive, so nothing is copied. If one thing refuses, all goes back.
fn pour(a: &Path, b: &Path) -> std::io::Result<()> {
    let mut done = vec![]; let mut made = vec![]; let r = pour_in(a, b, &mut done, &mut made);
    if r.is_err() { for (x, y) in done.iter().rev() { if let Some(u) = x.parent() { let _ = std::fs::create_dir_all(u); } if let Err(e) = again(y, x, 10) { crate::store::log(&format!("not put back: {e}")); } } for m in made.iter().rev() { let _ = std::fs::remove_dir(m); } } r
}
fn pour_in(a: &Path, b: &Path, done: &mut Vec<(PathBuf, PathBuf)>, made: &mut Vec<PathBuf>) -> std::io::Result<()> {
    std::fs::create_dir(b)?; made.push(b.into()); let mut l = std::fs::read_dir(a)?.collect::<Result<Vec<_>, _>>()?; l.sort_by_key(|e| e.file_name());
    for e in l { let (x, y) = (e.path(), b.join(e.file_name())); let dir = e.file_type()?.is_dir(); match again(&x, &y, if dir { 1 } else { 8 }) { Ok(()) => done.push((x, y)), Err(_) if dir && !y.exists() => pour_in(&x, &y, done, made)?, Err(e) => return Err(e) } }
    // the empty folder: a window that still shows it may keep it for a moment
    for k in 0..10 { match std::fs::remove_dir(a) { Ok(()) => break, Err(_) if k < 9 => std::thread::sleep(Duration::from_millis(100)), Err(e) => crate::store::log(&format!("an empty folder stays: {e}")) } } Ok(())
}
/// For the self-test: a folder gets another name while a window looks into a folder inside it, as File Explorer does.
pub fn try_it() -> Result<String, String> {
    let d = crate::store::data_dir().join("rename-test"); let _ = std::fs::remove_dir_all(&d); let (a, b) = (d.join("569BIRDV"), d.join("569BIRDV done")); let e = |e: std::io::Error| e.to_string(); std::fs::create_dir_all(a.join("Finished")).map_err(e)?; for n in ["1.txt", "2.txt", "Finished/3.txt"] { std::fs::write(a.join(n), n).map_err(e)?; }
    #[cfg(windows)] let look = { use std::os::windows::fs::OpenOptionsExt; std::fs::OpenOptions::new().access_mode(1).share_mode(7).custom_flags(0x0200_0000).open(a.join("Finished")).map_err(e)? };
    let plain = std::fs::rename(&a, &b); let how = match &plain { Ok(()) => { std::fs::rename(&b, &a).map_err(e)?; "allowed at once".to_string() } Err(x) => format!("Windows says {}, done in pieces", x.raw_os_error().unwrap_or(0)) }; let r = rename(&a, &b);
    #[cfg(windows)] drop(look); r?; for n in ["1.txt", "2.txt", "Finished/3.txt"] { if std::fs::read_to_string(b.join(n)).map_err(e)? != n { return Err(format!("{n} is wrong")); } } let left = a.join("Finished/3.txt").exists() || a.join("1.txt").exists(); let _ = std::fs::remove_dir_all(&d); if left { Err("something is still in the old folder".into()) } else { Ok(how) }
}
/// The names of the programs that have a file in this folder open.
#[cfg(not(windows))] fn holders(_: &Path) -> Vec<String> { vec![] }
#[cfg(windows)]
fn holders(d: &Path) -> Vec<String> {
    use std::os::windows::ffi::OsStrExt; #[repr(C)] #[derive(Clone, Copy)] struct Info { id: u32, low: u32, high: u32, app: [u16; 256], service: [u16; 64], kind: u32, status: u32, session: u32, restart: i32 }
    #[link(name = "rstrtmgr")] extern "system" { fn RmStartSession(h: *mut u32, f: u32, k: *mut u16) -> u32; fn RmRegisterResources(h: u32, n: u32, f: *const *const u16, a: u32, p: *const u8, s: u32, w: *const u8) -> u32; fn RmGetList(h: u32, need: *mut u32, n: *mut u32, l: *mut Info, why: *mut u32) -> u32; fn RmEndSession(h: u32) -> u32; }
    let (mut todo, mut l) = (vec![d.to_path_buf()], vec![]); while let Some(x) = todo.pop() { for e in std::fs::read_dir(&x).into_iter().flatten().flatten() { let p = e.path(); if p.is_dir() { todo.push(p); } else if l.len() < 5000 { l.push(p.as_os_str().encode_wide().chain([0]).collect::<Vec<u16>>()); } } } let f: Vec<*const u16> = l.iter().map(|x| x.as_ptr()).collect(); if f.is_empty() { return vec![]; }
    // SAFETY: the names end with a zero and live until the end; the list has the length that is given.
    unsafe {
        let (mut h, mut k) = (0u32, [0u16; 64]); if RmStartSession(&mut h, 0, k.as_mut_ptr()) != 0 { return vec![]; } let mut v = vec![Info { id: 0, low: 0, high: 0, app: [0; 256], service: [0; 64], kind: 0, status: 0, session: 0, restart: 0 }; 16]; let (mut need, mut n, mut why) = (0u32, 16u32, 0u32);
        let ok = RmRegisterResources(h, f.len() as u32, f.as_ptr(), 0, std::ptr::null(), 0, std::ptr::null()) == 0 && RmGetList(h, &mut need, &mut n, v.as_mut_ptr(), &mut why) == 0; RmEndSession(h); if !ok { return vec![]; }
        let mut o: Vec<String> = v.iter().take(n as usize).map(|i| String::from_utf16_lossy(&i.app[..i.app.iter().position(|c| *c == 0).unwrap_or(256)])).collect(); o.sort(); o.dedup(); o
    }
}

/// What can be taken back: when, the words, the name now and the name before.
pub struct Undo { at: Instant, say: String, now: PathBuf, was: PathBuf }
impl App {
    pub fn folder_done(&mut self, p: &Path) {
        let n = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if let Some(a) = unmarked(&n) { let q = p.with_file_name(a); if q.exists() { self.fail(t("Marked names are used twice or exist already.")); return; } self.folder_to(p.into(), q, Some(t("The mark is gone").into())); return; }
        let mut s = t("Marked as done").to_string(); if of_camera(p) { s += "\n"; s += t("This is the folder of a camera: the camera itself does not show its photos under the new name."); } self.folder_to(p.into(), marked(p, &today()), Some(s));
    }
    /// Gives a folder another name and keeps everything that is known about its photos: names, tags, places, order.
    pub fn folder_to(&mut self, a: PathBuf, b: PathBuf, say: Option<String>) {
        if a == b { return; } if self.busy.is_some() { self.say(t("Please wait until the other work is done.")); return; }
        if self.craft_unsaved() { self.say(t("Step 4 has changes that are not saved yet: go there and press Ctrl+S.")); return; }
        if self.player.is_some() { self.player = None; } let (st, p, q) = (self.work.store.clone(), a.clone(), b.clone());
        self.long(t("Rename the folder"), move |_| rename(&p, &q).map(|_| st.folder_moved(&p, &q)), move |s, r| {
            if let Err(e) = r { s.fail(format!("{} {e}", t("The folder could not be renamed. Perhaps another program uses it."))); return; }
            let r = |x: &PathBuf| other(x, &a, &b); let c = &mut s.cfg; for l in [&mut c.favs, &mut c.targets, &mut c.history, &mut s.back, &mut s.fwd] { for x in l.iter_mut() { *x = r(x); } } c.start = c.start.as_ref().map(r); c.places = std::mem::take(&mut c.places).into_iter().map(|(k, v)| (r(&k), v)).collect();
            s.tags = s.tags.iter().map(r).collect(); s.open = s.open.iter().map(r).collect(); s.covers.retain(|k, _| !k.starts_with(&a)); s.tree.retain(|k, _| !k.starts_with(&a)); for w in &mut s.craft_watch { w.0 = r(&w.0); } s.geo_moved(&a, &b); s.groups.read = false; s.groups.forget_birds();
            if let Some(u) = b.parent() { s.tree.remove(u); s.need_tree(u); } if let Some(d) = s.dir.clone() { let n = r(&d); if n != d { let f = s.current().map(|p| r(&p)); s.dir = None; s.go_to(n, f); } else if a.parent() == Some(&d) { s.refresh(); } }
            if let Some(w) = say { s.folder_undo = Some(Undo { at: Instant::now(), say: w, now: b, was: a }); } else { s.folder_undo = None; }
        });
    }
    pub fn folder_line(&mut self, ctx: &egui::Context) {
        let Some(u) = &self.folder_undo else { return }; if u.at.elapsed().as_secs() > 25 { self.folder_undo = None; return; } ctx.request_repaint_after(Duration::from_secs(1)); let (mut back, mut shut) = (false, false); let mut l = u.say.lines(); let s = format!("{}  {}:  {}", ic::CHECK_CIRCLE, l.next().unwrap_or(""), u.now.file_name().unwrap_or_default().to_string_lossy()); let more = l.next().map(str::to_string);
        egui::Area::new(egui::Id::new("folder-undo")).anchor(Align2::CENTER_TOP, [0.0, 96.0]).order(egui::Order::Tooltip).show(ctx, |ui| { egui::Frame::new().fill(Color32::from_rgb(24, 72, 70)).corner_radius(10).inner_margin(egui::Margin::symmetric(16, 9)).show(ui, |ui| { ui.horizontal(|ui| { ui.label(RichText::new(s).color(Color32::WHITE).size(15.5)); if ui.button(format!("{}  {}", ic::ARROW_U_UP_LEFT, t("Take back"))).clicked() { back = true; } if ui.add(egui::Button::new(RichText::new(ic::X).color(Color32::WHITE)).frame(false)).clicked() { shut = true; } }); if let Some(m) = more { ui.label(RichText::new(m).color(Color32::WHITE).size(13.0)); } }); });
        if back { if let Some(u) = self.folder_undo.take() { self.folder_to(u.now, u.was, None); } } else if shut { self.folder_undo = None; }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn the_mark() {
        assert_eq!(unmarked("107BIRDN done 2026-12-31"), Some("107BIRDN")); assert_eq!(unmarked("Lake (2) done 2026-01-05 (3)"), Some("Lake (2)")); for s in ["107BIRDN", "done 2026-12-31", "Well done", "a done 2026-1-3", "a done 20261231xx"] { assert_eq!(unmarked(s), None, "{s}"); }
        let d = std::env::temp_dir().join(format!("pr-done-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); let a = d.join("DCIM").join("107BIRDN"); std::fs::create_dir_all(&a).unwrap(); assert!(of_camera(&a) && !of_camera(&d)); let b = marked(&a, "2026-12-31"); assert_eq!(b.file_name().unwrap(), "107BIRDN done 2026-12-31"); rename(&a, &b).unwrap(); std::fs::create_dir_all(&a).unwrap(); assert_eq!(marked(&a, "2026-12-31").file_name().unwrap(), "107BIRDN done 2026-12-31 (2)"); assert!(rename(&d.join("none"), &d.join("x")).is_err());
        assert_eq!(other(&a.join("x.NEF"), &a, &b), b.join("x.NEF")); assert_eq!(other(&d.join("DCIM").join("107BIRDNX"), &a, &b), d.join("DCIM").join("107BIRDNX")); std::fs::remove_dir_all(d).unwrap();
    }
    #[test] fn piece_by_piece() {
        let d = std::env::temp_dir().join(format!("pr-pour-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); let (a, b) = (d.join("569BIRDV"), d.join("569BIRDV done")); std::fs::create_dir_all(a.join("Finished").join("x")).unwrap(); for n in ["1.NEF", "2.NEF", "Finished/1.jpg", "Finished/x/2.jpg"] { std::fs::write(a.join(n), n).unwrap(); }
        pour(&a, &b).unwrap(); assert!(!a.exists()); for n in ["1.NEF", "2.NEF", "Finished/1.jpg", "Finished/x/2.jpg"] { assert_eq!(std::fs::read_to_string(b.join(n)).unwrap(), n); }
        // something refuses in the middle: everything stands where it was
        let c = d.join("c"); let (mut done, mut made) = (vec![], vec![]); pour_in(&b.join("Finished"), &c, &mut done, &mut made).unwrap(); assert_eq!((done.len(), made.len()), (2, 1)); std::fs::rename(&c, b.join("Finished")).unwrap(); std::fs::create_dir(&c).unwrap(); assert!(pour(&b, &c).is_err()); assert!(b.join("1.NEF").exists() && b.join("Finished/x/2.jpg").exists());
        let m = crate::decode::map(&b.join("1.NEF")).unwrap(); assert!(crate::decode::open_in(&b) && !crate::decode::open_in(&a)); drop(m); assert!(!crate::decode::open_in(&b)); std::fs::remove_dir_all(d).unwrap();
    }
}

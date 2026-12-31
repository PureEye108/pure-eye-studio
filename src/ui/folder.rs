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
/// Virus scanners and the preview hold files for a moment, so a refusal is tried again for a while.
fn rename(a: &Path, b: &Path) -> Result<(), String> { let mut n = 0; loop { match std::fs::rename(a, b) { Ok(()) => return Ok(()), Err(e) if n >= 14 || !a.exists() || (b.exists() && a.to_string_lossy().to_lowercase() != b.to_string_lossy().to_lowercase()) => return Err(e.to_string()), Err(_) => { n += 1; std::thread::sleep(Duration::from_millis(200)); } } } }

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
        let (st, p, q) = (self.work.store.clone(), a.clone(), b.clone());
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
}

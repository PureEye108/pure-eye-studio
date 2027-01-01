//! The windows of "Group copy": what belongs to the photos, where to, and afterwards the list of all copies.
use super::{dialogs::{title, Dialog}, more::More, style::{self, ic}, App};
use crate::{batch::Progress, deep::{self, Done, Fate, Set, KINDS}, lang::t, sys};
use eframe::egui::{self, vec2, Color32, RichText};
use std::{collections::{HashMap, HashSet}, path::{Path, PathBuf}, sync::{atomic::Ordering::SeqCst, Arc}};

#[derive(Default)]
pub struct Deep { photos: Vec<PathBuf>, sets: Option<Vec<Set>>, asked: Option<bool>, pr: Arc<Progress>, kinds: Option<[bool; KINDS]>, near: bool, pub out: super::out::Out }
impl Drop for Deep { fn drop(&mut self) { self.pr.stop.store(true, SeqCst); } }
pub struct Result_ { done: Vec<Done>, unsure: Vec<PathBuf>, to: PathBuf, stopped: bool }
fn kinds() -> [(&'static str, &'static str); KINDS] { [(ic::APERTURE, "RAW"), (ic::IMAGE, "JPEG"), (ic::SLIDERS, t("Edited and exported versions")), (ic::STAR, t("Stars, keywords and edit settings")), (ic::FILM_STRIP, t("Films and sound"))] }

impl App {
    pub fn copy_deep(&mut self) { let v = self.targets(); if v.is_empty() { return; } let mut d = Deep::default(); d.photos = v; d.near = true; self.dlg = Some(Dialog::More(More::Deep(Box::new(d)))); }
    pub fn deep_window(&mut self, ui: &mut egui::Ui, d: &mut Deep, high: f32, keep: &mut bool) {
        title(ui, t("Group copy")); ui.add(egui::Label::new(RichText::new(t("Copies the photos with everything that belongs to them: RAW, JPEG, edited versions, stars, keywords and settings.")).weak()).wrap()); ui.add_space(6.0);
        if d.asked != Some(d.near) {
            d.pr.stop.store(true, SeqCst); d.pr = Arc::default(); d.asked = Some(d.near); d.sets = None; d.out.forget(); let (v, near, pr) = (d.photos.clone(), d.near, d.pr.clone()); let me = d.pr.clone();
            self.work.later(move || std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| deep::find(&v, near, &pr))).unwrap_or_default(), move |a, r| if let Some(Dialog::More(More::Deep(d))) = &mut a.dlg { if Arc::ptr_eq(&d.pr, &me) { d.sets = Some(r); } });
        }
        let mut on = d.kinds.unwrap_or([true; KINDS]); let mut n = [0usize; KINDS];
        egui::ScrollArea::vertical().max_height((high - 130.0).max(120.0)).auto_shrink([false, true]).show(ui, |ui| {
        let mut unsure = 0;
        if let Some(s) = &d.sets { for s in s { unsure += s.unsure.len(); for f in &s.files { n[f.kind] += 1; } } }
        match &d.sets {
            None => { ui.horizontal(|ui| { ui.spinner(); ui.label(t("Looking for the files that belong together ...")); }); ui.ctx().request_repaint_after(std::time::Duration::from_millis(200)); }
            Some(s) => {
                ui.label(style::bold(format!("{} {}   {}  {} {}", s.len(), if s.len() == 1 { t("photo") } else { t("photos") }, ic::ARROW_RIGHT, n.iter().sum::<usize>(), if n.iter().sum::<usize>() == 1 { t("file") } else { t("files") })).size(16.0)); ui.add_space(4.0);
                for (i, (c, name)) in kinds().into_iter().enumerate() { if n[i] > 0 { ui.checkbox(&mut on[i], RichText::new(format!("{c}   {name}   {}", n[i])).size(15.0)); } }
            }
        }
        if let Some(s) = &d.sets {
                egui::CollapsingHeader::new(t("Show the files")).show(ui, |ui| egui::ScrollArea::vertical().max_height((high * 0.3).max(110.0)).auto_shrink([false, true]).show(ui, |ui| for s in s.iter().take(300) { ui.label(style::bold(&s.base)); for f in &s.files { ui.add(egui::Label::new(RichText::new(format!("      {}   {}", kinds()[f.kind].0, f.from.display())).small()).truncate()).on_hover_text(f.from.display().to_string()); } }));
                if unsure > 0 { ui.label(RichText::new(format!("{}  {} {unsure}", ic::INFO, t("Same name but another photo, not copied:"))).small().weak()).on_hover_text(s.iter().flat_map(|s| &s.unsure).take(25).map(|p| p.display().to_string()).collect::<Vec<_>>().join("\n")); }
        }
        ui.checkbox(&mut d.near, t("Also look in the folders beside this one")).on_hover_text(t("There a file is only taken when it was photographed at the same moment"));
        ui.add_space(6.0); ui.separator(); if let Some(s) = d.sets.take() { self.out_box(ui, &mut d.out, &s, &d.photos, false); d.sets = Some(s); }
        });
        d.kinds = Some(on); let m: usize = (0..KINDS).filter(|i| on[*i]).map(|i| n[i]).sum(); let ready = d.sets.is_some() && m > 0 && self.busy.is_none() && !d.out.busy() && d.out.to.is_some();
        self.busy_note(ui); let mut go = false; ui.add_space(8.0); ui.allocate_ui_with_layout(vec2(ui.available_width(), 38.0), egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.add_enabled_ui(ready, |ui| go = style::primary(ui, &format!("{}  {}  ({m})", ic::COPY_SIMPLE, t("Copy"))).clicked()); if ui.add(egui::Button::new(t("Cancel")).min_size(vec2(90.0, 36.0))).clicked() { *keep = false; } });
        let Some(to) = d.out.to.clone().filter(|_| go) else { return };
        if self.cfg.out_order.is_empty() && d.sets.iter().flatten().any(|s| s.files.iter().any(|f| d.photos.contains(&f.from) && f.from.parent() == Some(to.as_path()))) { self.fail(t("The photos are already in this folder.").to_string()); return; } let Some(sets) = d.sets.take() else { return }; *keep = false;
        let (words, inside) = (self.cfg.out_words && self.cfg.out_order.contains("{bird}"), self.cfg.jpeg_inside); self.out_used(&to); let plan = self.out_plan(&d.out, &to, sets.len()); let (st, tags, photos) = (self.work.store.clone(), self.tags.clone(), d.photos.iter().cloned().collect::<HashSet<PathBuf>>());
        self.long(t("Copying"), move |p| {
            let mut seen = HashMap::new(); let subs: Vec<PathBuf> = sets.iter().enumerate().map(|(i, s)| { let f = s.files.iter().find(|f| photos.contains(&f.from)).or(s.files.first()).map(|f| f.from.clone()).unwrap_or_default(); let q = plan.dir(i, &f, &mut seen); q.strip_prefix(&to).map(Path::to_path_buf).unwrap_or_default() }).collect();
            let r = deep::copy(&sets, on, &to, &subs, p);
            // the name of the bird or of the subject also becomes a keyword of the copies
            if words { let of: HashMap<&PathBuf, usize> = sets.iter().enumerate().flat_map(|(i, s)| s.files.iter().map(move |f| (&f.from, i))).collect(); for x in r.iter().filter(|x| x.fate == Fate::Copied && x.kind < 3 && crate::extra::kind(&x.to) < 2) { let w = of.get(&x.from).map(|i| plan.words(*i)).unwrap_or_default(); if w.is_empty() { continue; } let mut have = crate::meta::read(&x.to).words; let n = have.len(); for k in w { if !have.iter().any(|h| h.to_lowercase() == k.to_lowercase()) { have.push(k); } } if have.len() > n { if let Err(e) = crate::meta::write_words(&x.to, &have, inside) { p.errors.lock().unwrap().push(format!("{}: {e}", x.to.display())); } } } }
            // marks, names of birds and faces that only this app knows
            let new: HashMap<&PathBuf, &PathBuf> = r.iter().filter(|x| x.fate == Fate::Copied && x.kind < 3).map(|x| (&x.from, &x.to)).collect(); let mut marks = vec![]; let birds = st.my_birds();
            for (a, b) in &new { if tags.contains(*a) { st.set_tag(b, true); marks.push((*b).clone()); } if let Some(i) = birds.get(*a) { st.set_bird(b, Some(*i)); } }
            let faces: Vec<_> = st.my_faces().into_iter().filter_map(|(p, n, s, v)| Some(((*new.get(&p)?).clone(), n, Some(s), v))).collect(); if !faces.is_empty() { st.set_faces(&faces); }
            let unsure = sets.iter().flat_map(|s| s.unsure.iter().cloned()).collect(); (Result_ { done: r, unsure, to, stopped: p.stop.load(SeqCst) }, marks)
        }, |a, (r, marks)| { a.tags.extend(marks); a.groups.read = false; a.covers.remove(&r.to); if a.tree.remove(&r.to).is_some() { a.need_tree(&r.to); } if a.dir.as_ref() == Some(&r.to) { a.refresh(); } a.dlg = Some(Dialog::More(More::DeepDone(Box::new(r)))); });
    }
    /// The list: which files were copied, and where they are now.
    pub fn deep_done(&mut self, ui: &mut egui::Ui, r: &mut Result_, high: f32, keep: &mut bool) {
        let n = |f: Fate| r.done.iter().filter(|x| x.fate == f).count(); let (ok, there, bad) = (n(Fate::Copied), n(Fate::There), n(Fate::Failed)); let red = Color32::from_rgb(235, 100, 100);
        title(ui, if r.stopped { t("Copying was stopped") } else if bad > 0 { t("Some files could not be copied") } else { t("Everything is copied") });
        ui.horizontal_wrapped(|ui| { ui.label(style::bold(format!("{}  {} {ok}", ic::CHECK_CIRCLE, t("Copied:"))).size(15.0)); if there > 0 { ui.label(RichText::new(format!("     {} {there}", t("Already there:"))).size(15.0)); } if bad > 0 { ui.label(RichText::new(format!("     {}  {} {bad}", ic::WARNING, t("Not copied:"))).size(15.0).color(red)); } });
        ui.horizontal(|ui| { ui.label(t("To")); ui.add(egui::Label::new(style::bold(r.to.display().to_string())).truncate()); }); ui.add_space(4.0);
        egui::Frame::new().fill(ui.visuals().extreme_bg_color).corner_radius(8).inner_margin(8).show(ui, |ui| { ui.set_width(ui.available_width()); let row = 40.0;
            egui::ScrollArea::vertical().max_height((high - 230.0).max(150.0)).auto_shrink([false, true]).show_rows(ui, row, r.done.len(), |ui, rows| for x in &r.done[rows] {
                ui.allocate_ui(vec2(ui.available_width(), row), |ui| { ui.set_min_height(row); ui.horizontal(|ui| {
                    let (c, col) = match x.fate { Fate::Copied => (ic::CHECK_CIRCLE, ui.visuals().hyperlink_color), Fate::There => (ic::EQUALS, style::soft(ui)), Fate::Failed => (ic::WARNING, red) }; ui.label(RichText::new(c).size(18.0).color(col)).on_hover_text(match x.fate { Fate::Copied => t("Copied"), Fate::There => t("Already there, not copied again"), Fate::Failed => t("Not copied") });
                    ui.vertical(|ui| { ui.spacing_mut().item_spacing.y = 1.0; ui.horizontal(|ui| { ui.label(kinds()[x.kind].0).on_hover_text(kinds()[x.kind].1); ui.add(egui::Label::new(style::bold(x.from.file_name().unwrap_or_default().to_string_lossy())).truncate()).on_hover_text(x.from.display().to_string()); });
                        ui.add(egui::Label::new(if x.fate == Fate::Failed { RichText::new(&x.why).small().color(red) } else { RichText::new(format!("{}   {}   {}", x.from.parent().unwrap_or(Path::new("")).display(), ic::ARROW_RIGHT, x.to.display())).small().weak() }).truncate()).on_hover_text(x.to.display().to_string()); });
                }); });
            });
        });
        if !r.unsure.is_empty() { ui.label(RichText::new(format!("{}  {} {}", ic::INFO, t("Same name but another photo, not copied:"), r.unsure.len())).small().weak()).on_hover_text(r.unsure.iter().take(25).map(|p| p.display().to_string()).collect::<Vec<_>>().join("\n")); }
        ui.add_space(10.0); ui.horizontal_wrapped(|ui| {
            if ui.add(egui::Button::new(style::bold(format!("{}  {}", ic::FOLDER_OPEN, t("Open the folder"))).color(Color32::WHITE)).fill(style::accent(ui)).min_size(vec2(0.0, 36.0))).clicked() { let d = r.done.first().filter(|_| r.done.iter().all(|x| x.to.parent() == r.done[0].to.parent())).and_then(|x| x.to.parent().map(Path::to_path_buf)).unwrap_or(r.to.clone()); self.go(d); *keep = false; }
            if ui.add(egui::Button::new(format!("{}  {}", ic::FOLDER_SIMPLE, t("Show in the file manager"))).min_size(vec2(0.0, 36.0))).clicked() { if let Err(e) = sys::reveal(r.done.first().map(|x| x.to.as_path()).unwrap_or(&r.to)) { self.fail(e); } }
            if ui.add(egui::Button::new(format!("{}  {}", ic::CLIPBOARD_TEXT, t("Copy the list"))).min_size(vec2(0.0, 36.0))).clicked() { let s = r.done.iter().map(|x| format!("{}\t{}\t{}", match x.fate { Fate::Copied => t("Copied"), Fate::There => t("Already there"), Fate::Failed => t("Not copied") }, x.from.display(), x.to.display())).collect::<Vec<_>>().join("\r\n"); ui.ctx().copy_text(s); self.say(t("The list is copied as text.")); }
            if ui.add(egui::Button::new(t("Close")).min_size(vec2(90.0, 36.0))).clicked() { *keep = false; }
        });
    }
}

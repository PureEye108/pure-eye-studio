//! The windows of "Group copy": what belongs to the photos, where to, and afterwards the list of all copies.
use super::{dialogs::{title, Dialog}, groups::{look_at, month, SURE}, more::More, names::{judge, Shot, NO_BIRD}, style::{self, ic}, App};
use crate::{batch::Progress, deep::{self, Done, Fate, Set, KINDS}, know::{self, Seen, Verdict}, lang::t, sys};
use eframe::egui::{self, vec2, Color32, RichText};
use std::{collections::{BTreeMap, HashMap, HashSet}, path::{Path, PathBuf}, sync::{atomic::Ordering::SeqCst, Arc}};

#[derive(Default)]
pub struct Deep { photos: Vec<PathBuf>, sets: Option<Vec<Set>>, asked: Option<bool>, pr: Arc<Progress>, kinds: Option<[bool; KINDS]>, near: bool, /// folders named after the subject; photos nobody has looked at; the work of looking
    rows: Option<Vec<Row>>, unseen: Vec<PathBuf>, looking: Option<Arc<Progress>>, tried: bool }
/// One subject: its name, which the user can change, whether the name is sure, and the photos (numbers of the sets).
struct Row { name: String, sure: bool, guess: bool, sets: Vec<usize> }
struct One { p: PathBuf, time: i64, gps: Option<(f64, f64)>, seen: Option<Arc<Seen>> }
impl Drop for Deep { fn drop(&mut self) { self.pr.stop.store(true, SeqCst); if let Some(l) = &self.looking { l.stop.store(true, SeqCst); } } }
pub struct Result_ { done: Vec<Done>, unsure: Vec<PathBuf>, to: PathBuf, stopped: bool }
fn kinds() -> [(&'static str, &'static str); KINDS] { [(ic::APERTURE, "RAW"), (ic::IMAGE, "JPEG"), (ic::SLIDERS, t("Edited and exported versions")), (ic::STAR, t("Stars, keywords and edit settings")), (ic::FILM_STRIP, t("Films and sound"))] }

impl App {
    pub fn copy_deep(&mut self) { let v = self.targets(); if v.is_empty() { return; } let mut d = Deep::default(); d.photos = v; d.near = true; self.dlg = Some(Dialog::More(More::Deep(Box::new(d)))); }
    /// The names of the subjects of all sets, from what is known: first what the user said, then what the program found before. Photos that nobody has looked at are only counted.
    fn deep_rows(&mut self, sets: &[Set], photos: &[PathBuf]) -> (Vec<Row>, Vec<PathBuf>) {
        if !self.groups.read { self.read_mine(); } let b = know::names(); let c = self.country(); let mut unseen = vec![]; let mut known: Vec<Option<(String, bool)>> = vec![]; let mut open: Vec<(usize, One)> = vec![];
        let mut people: HashMap<PathBuf, Vec<String>> = HashMap::new(); for (p, _, n, _) in self.work.store.my_faces() { if !n.is_empty() && !n.starts_with('!') { let v = people.entry(p).or_default(); if !v.contains(&n) { v.push(n); } } }
        for (i, s) in sets.iter().enumerate() {
            let files: Vec<&PathBuf> = s.files.iter().map(|f| &f.from).collect(); let label = |id: u32| b.as_ref().map(|b| self.label(&b.name(id, &c)).name).filter(|n| !n.is_empty());
            let mine = files.iter().find_map(|p| self.groups.my_birds.get(*p).copied()); let face = files.iter().find_map(|p| people.get(*p)).map(|v| { let mut v = v.clone(); v.sort(); v.truncate(3); v.join(", ") });
            if let Some(n) = mine.filter(|i| *i != NO_BIRD).and_then(label).or(face) { known.push(Some((n, true))); continue; } known.push(None);
            let Some(p) = photos.iter().find(|p| files.contains(p)).or(files.first().copied()) else { continue }; if mine.is_some() || b.is_none() || crate::video::is_video(p) { continue; }
            let Some(f) = self.file(p).cloned().or_else(|| super::work::File::read(p)) else { continue }; let seen = files.iter().find_map(|p| self.groups.birds.get(*p).cloned().flatten()).or_else(|| self.work.store.bird(&f.key()).map(Arc::new));
            if seen.is_none() { unseen.push(p.clone()); } open.push((i, One { p: p.clone(), time: f.info.as_ref().map(|i| i.taken).unwrap_or(0), gps: f.info.as_ref().and_then(|i| i.gps), seen }));
        }
        if let Some(b) = &b {
            let l: Vec<Shot> = open.iter().map(|(_, o)| Shot { path: &o.p, time: o.time, gps: o.gps, seen: o.seen.as_ref(), mine: None }).collect(); let told = judge(b, &l, &c);
            for (i, o) in &open {
                let r = match told.get(&o.p) { Some(r) => match r.v { Verdict::Sure => Some((r.id, true)), Verdict::Probably => Some((r.id, false)), _ => None }, None => o.seen.as_ref().filter(|s| s.animal).and_then(|s| b.rank(s, &c, month(o.time)).first().copied()).filter(|x| x.1 >= 0.3).map(|x| (x.0, x.1 >= SURE)) };
                if let Some((id, sure)) = r { known[*i] = Some((self.label(&b.name(id, &c)).name, sure)); }
            }
        }
        let mut m: BTreeMap<(String, bool), Vec<usize>> = BTreeMap::new(); for (i, k) in known.into_iter().enumerate() { m.entry(k.unwrap_or_default()).or_default().push(i); }
        let mut v: Vec<Row> = m.into_iter().map(|((name, sure), sets)| Row { guess: !name.is_empty() && !sure, name, sure, sets }).collect(); v.sort_by_key(|r| (r.name.is_empty(), std::cmp::Reverse(r.sets.len()))); (v, unseen)
    }
    /// Looks at the photos without a name. Only after a click, because it is work for the computer.
    fn deep_look(&mut self, d: &mut Deep) {
        let pr: Arc<Progress> = Arc::default(); d.looking = Some(pr.clone()); let me = pr.clone(); let s = self.work.store.clone(); let l: Vec<(PathBuf, String)> = d.unseen.iter().filter_map(|p| Some((p.clone(), super::work::File::read(p)?.key()))).collect(); pr.all.store(l.len(), SeqCst);
        self.work.later(move || { let mut o = vec![]; for (p, k) in l { if pr.stop.load(SeqCst) { break; } let r = look_at(&s, &p, &k, 0); if let Err(e) = &r { crate::store::log(&format!("{}: {e}", p.display())); } o.push((p, r.ok().map(|x| Arc::new(x.0)))); pr.done.fetch_add(1, SeqCst); } o },
            move |a, r| { a.groups.birds.extend(r); a.groups.renew(); if let Some(Dialog::More(More::Deep(d))) = &mut a.dlg { if d.looking.as_ref().is_some_and(|x| Arc::ptr_eq(x, &me)) { d.looking = None; d.rows = None; d.tried = true; } } });
    }
    /// Which folder below the target every photo gets.
    fn deep_sub(&mut self, ui: &mut egui::Ui, d: &mut Deep) {
        ui.add_space(6.0); ui.label(style::bold(t("Folder inside the target")));
        ui.horizontal_wrapped(|ui| for (i, c, n) in [(0u8, ic::FOLDER, t("No folder")), (1, ic::PAW_PRINT, t("Name of the subject")), (2, ic::PENCIL_SIMPLE, t("My own name"))] { let on = self.cfg.copy_sub == i; let s = format!("{c}  {n}"); if ui.add(egui::Button::new(if on { style::bold(s).color(Color32::WHITE) } else { RichText::new(s) }).fill(if on { style::accent(ui) } else { ui.visuals().widgets.inactive.weak_bg_fill }).min_size(vec2(0.0, 32.0))).clicked() { self.cfg.copy_sub = i; } });
        fn edit<'a>(n: &'a mut String, hint: &'static str) -> egui::TextEdit<'a> { egui::TextEdit::singleline(n).hint_text(hint).desired_width(310.0).margin(egui::Margin::symmetric(8, 6)).char_limit(200) }
        if self.cfg.copy_sub == 2 { ui.add(edit(&mut self.cfg.copy_name, t("Write the name of the folder"))); } if self.cfg.copy_sub != 1 { return; }
        if d.rows.is_none() { if let Some(s) = d.sets.take() { let (r, u) = self.deep_rows(&s, &d.photos); d.sets = Some(s); d.rows = Some(r); d.unseen = u; } }
        if let Some(p) = &d.looking { ui.horizontal(|ui| { ui.spinner(); ui.label(format!("{} {} / {}", t("Looking at the pictures ..."), p.done.load(SeqCst), p.all.load(SeqCst))); if ui.button(t("Stop")).clicked() { p.stop.store(true, SeqCst); } }); ui.ctx().request_repaint_after(std::time::Duration::from_millis(250)); }
        else if !d.unseen.is_empty() && !d.tried && know::have_birds() && ui.button(format!("{}  {} ({})", ic::MAGNIFYING_GLASS, t("Let the app look what it is"), d.unseen.len())).on_hover_text(t("This can make the computer slow for a while. Nothing starts without your yes.")).clicked() { self.deep_look(d); }
        if let Some(l) = &mut d.rows { for (k, r) in l.iter_mut().enumerate() { ui.horizontal(|ui| {
            let (i, n) = if r.sure { (ic::CHECK_CIRCLE, t("The name is known")) } else if r.guess { (ic::QUESTION, t("Probably, please check")) } else { (ic::MINUS_CIRCLE, t("No name yet: write one")) }; ui.label(RichText::new(i).size(17.0)).on_hover_text(n);
            ui.add(edit(&mut r.name, t("No name: stays in the target folder")).id_salt(("deep-name", k))); ui.label(RichText::new(format!("{} {}", r.sets.len(), if r.sets.len() == 1 { t("photo") } else { t("photos") })).weak());
        }); } }
    }
    fn deep_subs(&self, d: &Deep) -> Vec<PathBuf> { let n = d.sets.as_ref().map(Vec::len).unwrap_or(0); match self.cfg.copy_sub { 2 => vec![deep::folder_name(&self.cfg.copy_name); n], 1 => { let mut v = vec![PathBuf::new(); n]; for r in d.rows.iter().flatten() { for i in &r.sets { v[*i] = deep::folder_name(&r.name); } } v } _ => vec![] } }
    pub fn deep_window(&mut self, ui: &mut egui::Ui, d: &mut Deep, high: f32, keep: &mut bool) {
        title(ui, t("Group copy")); ui.add(egui::Label::new(RichText::new(t("Copies the photos with everything that belongs to them: RAW, JPEG, edited versions, stars, keywords and settings.")).weak()).wrap()); ui.add_space(6.0);
        if d.asked != Some(d.near) {
            d.pr.stop.store(true, SeqCst); d.pr = Arc::default(); d.asked = Some(d.near); d.sets = None; d.rows = None; let (v, near, pr) = (d.photos.clone(), d.near, d.pr.clone()); let me = d.pr.clone();
            self.work.later(move || std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| deep::find(&v, near, &pr))).unwrap_or_default(), move |a, r| if let Some(Dialog::More(More::Deep(d))) = &mut a.dlg { if Arc::ptr_eq(&d.pr, &me) { d.sets = Some(r); } });
        }
        let mut to = None; let mut on = d.kinds.unwrap_or([true; KINDS]); let mut n = [0usize; KINDS];
        let show = if high < 450.0 { 2 } else { 6 }; let homes: HashSet<PathBuf> = d.photos.iter().filter_map(|p| p.parent().map(Path::to_path_buf)).collect(); let mut l: Vec<PathBuf> = vec![]; for f in self.cfg.targets.iter().chain(self.cfg.favs.iter()) { if !l.contains(f) && (!homes.contains(f) || self.cfg.copy_sub > 0) && l.len() < show { l.push(f.clone()); } }
        egui::ScrollArea::vertical().max_height((high - 190.0 - 40.0 * l.len() as f32).max(90.0)).auto_shrink([false, true]).show(ui, |ui| {
        let mut unsure = 0;
        if let Some(s) = &d.sets { for s in s { unsure += s.unsure.len(); for f in &s.files { n[f.kind] += 1; } } }
        match &d.sets {
            None => { ui.horizontal(|ui| { ui.spinner(); ui.label(t("Looking for the files that belong together ...")); }); ui.ctx().request_repaint_after(std::time::Duration::from_millis(200)); }
            Some(s) => {
                ui.label(style::bold(format!("{} {}   {}  {} {}", s.len(), if s.len() == 1 { t("photo") } else { t("photos") }, ic::ARROW_RIGHT, n.iter().sum::<usize>(), if n.iter().sum::<usize>() == 1 { t("file") } else { t("files") })).size(16.0)); ui.add_space(4.0);
                for (i, (c, name)) in kinds().into_iter().enumerate() { if n[i] > 0 { ui.checkbox(&mut on[i], RichText::new(format!("{c}   {name}   {}", n[i])).size(15.0)); } }
            }
        }
        if d.sets.is_some() { self.deep_sub(ui, d); ui.add_space(6.0); }
        if let Some(s) = &d.sets {
                egui::CollapsingHeader::new(t("Show the files")).show(ui, |ui| egui::ScrollArea::vertical().max_height((high * 0.3).max(110.0)).auto_shrink([false, true]).show(ui, |ui| for s in s.iter().take(300) { ui.label(style::bold(&s.base)); for f in &s.files { ui.add(egui::Label::new(RichText::new(format!("      {}   {}", kinds()[f.kind].0, f.from.display())).small()).truncate()).on_hover_text(f.from.display().to_string()); } }));
                if unsure > 0 { ui.label(RichText::new(format!("{}  {} {unsure}", ic::INFO, t("Same name but another photo, not copied:"))).small().weak()).on_hover_text(s.iter().flat_map(|s| &s.unsure).take(25).map(|p| p.display().to_string()).collect::<Vec<_>>().join("\n")); }
        }
        ui.checkbox(&mut d.near, t("Also look in the folders beside this one")).on_hover_text(t("There a file is only taken when it was photographed at the same moment"));
        });
        d.kinds = Some(on); ui.add_space(6.0); ui.separator(); ui.label(style::bold(t("Where to?"))); let ready = d.sets.is_some() && (0..KINDS).any(|i| on[i] && n[i] > 0) && self.busy.is_none() && d.looking.is_none() && (self.cfg.copy_sub != 2 || !deep::folder_name(&self.cfg.copy_name).as_os_str().is_empty()); let subs = self.deep_subs(d);
        let more = { let mut n: Vec<&PathBuf> = subs.iter().filter(|s| !s.as_os_str().is_empty()).collect(); n.sort(); n.dedup(); match n.len() { 0 => String::new(), 1 => format!("   {}   {}", ic::CARET_RIGHT, n[0].display()), k => format!("   {}   {k} {}", ic::CARET_RIGHT, t("folders")) } };
        ui.add_enabled_ui(ready, |ui| {
            for f in l { if ui.add(egui::Button::new(format!("{}   {}{more}", ic::FOLDER, f.display())).truncate().min_size(vec2(ui.available_width(), 32.0))).clicked() { to = Some(f); } }
            if ui.add(egui::Button::new(format!("{}   {}{more}", ic::FOLDER_OPEN, t("Another folder"))).min_size(vec2(ui.available_width(), 34.0))).clicked() { let mut w = rfd::FileDialog::new(); if let Some(x) = self.cfg.targets.first().filter(|x| x.is_dir()) { w = w.set_directory(x); } to = w.pick_folder(); }
        });
        ui.add_space(8.0); if ui.add(egui::Button::new(t("Cancel")).min_size(vec2(90.0, 34.0))).clicked() { *keep = false; }
        let Some(to) = to else { return }; if d.sets.iter().flatten().enumerate().any(|(i, s)| { let q = subs.get(i).map(|x| to.join(x)).unwrap_or_else(|| to.clone()); s.files.iter().any(|f| d.photos.contains(&f.from) && f.from.parent().is_some_and(|x| x.components().eq(q.components()))) }) { self.fail(t("The photos are already in this folder.").to_string()); return; } let Some(sets) = d.sets.take() else { return }; *keep = false;
        self.cfg.targets.retain(|x| *x != to); self.cfg.targets.insert(0, to.clone()); self.cfg.targets.truncate(8); let (st, tags) = (self.work.store.clone(), self.tags.clone());
        self.long(t("Copying"), move |p| {
            let r = deep::copy(&sets, on, &to, &subs, p);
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

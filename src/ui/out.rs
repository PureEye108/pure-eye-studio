//! "Where to?" for everything that copies or moves: the folder, the name of the trip, and the folders that are made inside, by date or by the name of the bird.
use super::{dialogs::Dialog, groups::{look_at, month, SURE}, import::{order_text, ORDERS}, more::More, names::{judge, Shot, NO_BIRD}, style::{self, ic}, App};
use crate::{batch::Progress, deep::{self, Piece, Set}, extra::{self, Import, Label}, know::{self, Seen, Verdict}, lang::t, meta::Info};
use eframe::egui::{self, RichText};
use std::{collections::{BTreeMap, HashMap}, path::{Path, PathBuf}, sync::{atomic::Ordering::SeqCst, Arc}};

/// What the window knows: the target, the subjects of the photos, photos nobody has looked at, and the work of looking.
#[derive(Default)]
pub struct Out { pub to: Option<PathBuf>, asked: bool, rows: Option<Vec<Row>>, unseen: Vec<PathBuf>, looking: Option<Arc<Progress>>, tried: bool, first: Option<Info>, pub sets: Vec<Set> }
/// One subject: its name, which the user can change, whether the name is sure, and the photos (numbers of the sets).
struct Row { name: String, label: Label, sure: bool, guess: bool, sets: Vec<usize> }
struct One { p: PathBuf, time: i64, gps: Option<(f64, f64)>, seen: Option<Arc<Seen>> }
impl Drop for Out { fn drop(&mut self) { if let Some(l) = &self.looking { l.stop.store(true, SeqCst); } } }
impl Out { pub fn forget(&mut self) { self.rows = None; } pub fn busy(&self) -> bool { self.looking.is_some() } }

/// Stands for the sign / in a name such as "Dog/Snoopy", which makes a folder in a folder.
const CUT: char = '\u{2044}';
/// The folders for every set. It is worked out while copying, because the date stands in the photos.
#[derive(Clone)]
pub struct Plan { o: Import, names: Vec<Option<Label>> }
impl Plan {
    /// The keywords for a set: the names of the bird in the chosen languages, or what was written by hand.
    pub fn words(&self, i: usize) -> Vec<String> { match self.names.get(i).and_then(Option::as_ref) { Some(l) if !l.words.is_empty() => l.words.clone(), Some(l) => l.name.split([CUT, ',']).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(), None => vec![] } }
    pub fn dir(&self, i: usize, f: &Path, seen: &mut HashMap<(PathBuf, String), String>) -> PathBuf { let need = ["{year}", "{month}", "{day}", "{date}", "{time}", "{camera}"].iter().any(|k| self.o.order.contains(k)); let i_ = if need { extra::dated(f) } else { Info::default() }; self.with(i, f, &i_, seen) }
    fn with(&self, i: usize, f: &Path, x: &Info, seen: &mut HashMap<(PathBuf, String), String>) -> PathBuf {
        let to = self.o.to.clone().unwrap_or_default(); let d = extra::folder(&self.o, f, i + 1, x, self.names.get(i).and_then(Option::as_ref), seen); let Ok(r) = d.strip_prefix(&to) else { return d };
        to.join(r.components().map(|c| deep::folder_name(&c.as_os_str().to_string_lossy().replace(CUT, "/"))).collect::<PathBuf>())
    }
}
/// Files with the same name in the same folder belong together: they get the same folder.
pub fn sets_of(v: &[PathBuf]) -> Vec<Set> {
    let mut at: HashMap<(PathBuf, String), usize> = HashMap::new(); let mut o: Vec<Set> = vec![];
    for p in v { let s = p.file_stem().unwrap_or_default().to_string_lossy().into_owned(); let k = (p.parent().unwrap_or(Path::new("")).to_path_buf(), s.to_lowercase()); let i = *at.entry(k).or_insert_with(|| { o.push(Set { base: s, ..Default::default() }); o.len() - 1 }); o[i].files.push(Piece { from: p.clone(), kind: 0, sub: PathBuf::new() }); } o
}

impl App {
    /// The part of the open window that asks where to.
    fn out_now(&mut self) -> Option<&mut Out> { match &mut self.dlg { Some(Dialog::Send(_, _, o)) => Some(o), Some(Dialog::More(More::Deep(d))) => Some(&mut d.out), Some(Dialog::More(More::Drop(_, _, o))) => Some(o), _ => None } }
    /// The names of the subjects of all sets, from what is known: first what the user said, then what the program found before. Photos that nobody has looked at are only counted.
    fn out_rows(&mut self, sets: &[Set], photos: &[PathBuf]) -> (Vec<Row>, Vec<PathBuf>) {
        if !self.groups.read { self.read_mine(); } let b = know::names(); let c = self.country(); let mut unseen = vec![]; let mut known: Vec<Option<(Label, bool)>> = vec![]; let mut open: Vec<(usize, One)> = vec![]; let asked: std::collections::HashSet<&PathBuf> = photos.iter().collect();
        let mut people: HashMap<PathBuf, Vec<String>> = HashMap::new(); for (p, _, n, _) in self.work.store.my_faces() { if !n.is_empty() && !n.starts_with('!') { let v = people.entry(p).or_default(); if !v.contains(&n) { v.push(n); } } }
        for (i, s) in sets.iter().enumerate() {
            let files: Vec<&PathBuf> = s.files.iter().map(|f| &f.from).collect(); let label = |id: u32| b.as_ref().map(|b| self.label(&b.name(id, &c))).filter(|n| !n.name.is_empty());
            let mine = files.iter().find_map(|p| self.groups.my_birds.get(*p).copied()); let face = files.iter().find_map(|p| people.get(*p)).map(|v| { let mut v = v.clone(); v.sort(); v.truncate(3); Label { name: v.join(", "), ..Default::default() } });
            if let Some(n) = mine.filter(|i| *i != NO_BIRD).and_then(label).or(face) { known.push(Some((n, true))); continue; } known.push(None);
            let Some(p) = files.iter().find(|p| asked.contains(*p)).or(files.first()).copied() else { continue }; if mine.is_some() || b.is_none() || crate::video::is_video(p) { continue; }
            let Some(f) = self.file(p).cloned().or_else(|| super::work::File::read(p)) else { continue }; let seen = files.iter().find_map(|p| self.groups.birds.get(*p).cloned().flatten()).or_else(|| self.work.store.bird(&f.key()).map(Arc::new));
            if seen.is_none() { unseen.push(p.clone()); } open.push((i, One { p: p.clone(), time: f.info.as_ref().map(|i| i.taken).unwrap_or(0), gps: f.info.as_ref().and_then(|i| i.gps), seen }));
        }
        if let Some(b) = &b {
            let l: Vec<Shot> = open.iter().map(|(_, o)| Shot { path: &o.p, time: o.time, gps: o.gps, seen: o.seen.as_ref(), mine: None }).collect(); let told = judge(b, &l, &c);
            for (i, o) in &open {
                let r = match told.get(&o.p) { Some(r) => match r.v { Verdict::Sure => Some((r.id, true)), Verdict::Probably | Verdict::Two => Some((r.id, false)), _ => None }, None => o.seen.as_ref().filter(|s| s.animal).and_then(|s| b.rank(s, &c, month(o.time)).first().copied()).filter(|x| x.1 >= 0.3).map(|x| (x.0, x.1 >= SURE)) };
                if let Some((id, sure)) = r { known[*i] = Some((self.label(&b.name(id, &c)), sure)); }
            }
        }
        let mut m: BTreeMap<(String, bool), (Label, Vec<usize>)> = BTreeMap::new(); for (i, k) in known.into_iter().enumerate() { let (l, s) = k.unwrap_or_default(); m.entry((l.name.clone(), s)).or_insert_with(|| (l, vec![])).1.push(i); }
        let mut v: Vec<Row> = m.into_iter().map(|((name, sure), (label, sets))| Row { guess: !name.is_empty() && !sure, name, label, sure, sets }).collect(); v.sort_by_key(|r| (r.name.is_empty(), std::cmp::Reverse(r.sets.len()))); (v, unseen)
    }
    /// Looks at the photos without a name. Only after a click, because it is work for the computer.
    fn out_look(&mut self, d: &mut Out) {
        let pr: Arc<Progress> = Arc::default(); d.looking = Some(pr.clone()); let me = pr.clone(); let s = self.work.store.clone(); let l: Vec<(PathBuf, String)> = d.unseen.iter().filter_map(|p| Some((p.clone(), super::work::File::read(p)?.key()))).collect(); pr.all.store(l.len(), SeqCst);
        self.work.later(move || { let mut o = vec![]; for (p, k) in l { if pr.stop.load(SeqCst) { break; } let r = look_at(&s, &p, &k, 0); if let Err(e) = &r { crate::store::log(&format!("{}: {e}", p.display())); } o.push((p, r.ok().map(|x| Arc::new(x.0)))); pr.done.fetch_add(1, SeqCst); } o },
            move |a, r| { a.groups.birds.extend(r); a.groups.renew(); if let Some(d) = a.out_now() { if d.looking.as_ref().is_some_and(|x| Arc::ptr_eq(x, &me)) { d.looking = None; d.rows = None; d.tried = true; } } });
    }
    /// The box: folder, trip name, folders inside, and the names of the subjects when they are used. `fixed`: the folder is known already.
    pub fn out_box(&mut self, ui: &mut egui::Ui, d: &mut Out, sets: &[Set], photos: &[PathBuf], fixed: bool) {
        if !d.asked { d.asked = true; if d.to.is_none() { d.to = self.cfg.targets.iter().chain(self.cfg.import.to.iter()).find(|x| x.is_dir()).cloned(); } }
        ui.label(style::bold(t("Where to?")).size(16.0)); ui.add_space(2.0);
        ui.horizontal(|ui| { if fixed { ui.label(ic::ARROW_RIGHT); } else if ui.button(format!("{}  {}", ic::FOLDER_OPEN, t("Choose folder"))).clicked() { let mut w = rfd::FileDialog::new(); if let Some(x) = d.to.as_ref().filter(|x| x.is_dir()) { w = w.set_directory(x); } if let Some(x) = w.pick_folder() { d.to = Some(x); } } match &d.to { Some(x) => { ui.add(egui::Label::new(style::bold(x.display().to_string())).truncate()).on_hover_text(x.display().to_string()); } None => { ui.label(RichText::new(t("Choose where the photos are kept.")).color(ui.visuals().warn_fg_color)); } } });
        if !fixed { let mut l: Vec<PathBuf> = vec![]; for f in self.cfg.targets.iter().chain(self.cfg.favs.iter()) { if !l.contains(f) && Some(f) != d.to.as_ref() && l.len() < 5 { l.push(f.clone()); } }
            if !l.is_empty() { ui.horizontal_wrapped(|ui| for f in l { let n = f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| f.display().to_string()); if ui.button(format!("{}  {n}", ic::FOLDER)).on_hover_text(f.display().to_string()).clicked() { d.to = Some(f); } }); } }
        ui.add_space(2.0); egui::Grid::new("out-to").num_columns(2).spacing([14.0, 8.0]).show(ui, |ui| {
            ui.label(t("Trip name")); ui.add(egui::TextEdit::singleline(&mut self.cfg.out_trip).hint_text(t("Place or trip, may stay empty")).desired_width(330.0).char_limit(100).margin(egui::Margin::symmetric(8, 6))); ui.end_row();
            ui.label(t("Folders")); egui::ComboBox::from_id_salt("out-order").width(330.0).height(420.0).selected_text(order_text(&self.cfg.out_order)).show_ui(ui, |ui| { let o = &mut self.cfg.out_order; ui.selectable_value(o, String::new(), order_text("")); for s in ORDERS.iter().filter(|s| !s.is_empty()) { ui.selectable_value(o, s.to_string(), order_text(s)); } }); ui.end_row();
        });
        if self.cfg.out_order.contains("{bird}") {
            if d.rows.is_none() { let (r, u) = self.out_rows(sets, photos); d.rows = Some(r); d.unseen = u; }
            if let Some(p) = &d.looking { ui.horizontal(|ui| { ui.spinner(); ui.label(format!("{} {} / {}", t("Looking at the pictures ..."), p.done.load(SeqCst), p.all.load(SeqCst))); if ui.button(t("Stop")).clicked() { p.stop.store(true, SeqCst); } }); ui.ctx().request_repaint_after(std::time::Duration::from_millis(250)); }
            else if !d.unseen.is_empty() && !d.tried && know::have_birds() && ui.button(format!("{}  {} ({})", ic::MAGNIFYING_GLASS, t("Let the app look what it is"), d.unseen.len())).on_hover_text(t("This can make the computer slow for a while. Nothing starts without your yes.")).clicked() { self.out_look(d); }
            let twice: Vec<String> = { let l: Vec<String> = d.rows.iter().flatten().map(|r| know::plain(r.name.trim())).collect(); l.iter().enumerate().filter(|(i, x)| !x.is_empty() && l[..*i].contains(x)).map(|(_, x)| x.clone()).collect() };
            if let Some(l) = &mut d.rows { egui::ScrollArea::vertical().id_salt("out-rows").max_height(220.0).auto_shrink([false, true]).show(ui, |ui| for (k, r) in l.iter_mut().enumerate() { ui.horizontal(|ui| {
                let (i, n) = if r.sure { (ic::CHECK_CIRCLE, t("The name is known")) } else if r.guess { (ic::QUESTION, t("Probably, please check")) } else { (ic::MINUS_CIRCLE, t("No name yet: write one")) }; ui.label(RichText::new(i).size(17.0)).on_hover_text(n);
                ui.add(egui::TextEdit::singleline(&mut r.name).hint_text(t("No name: without a folder for it")).desired_width(310.0).margin(egui::Margin::symmetric(8, 6)).char_limit(200).id_salt(("out-name", k))); ui.label(RichText::new(format!("{} {}", r.sets.len(), if r.sets.len() == 1 { t("photo") } else { t("photos") })).weak()); if twice.contains(&know::plain(r.name.trim())) { ui.label(RichText::new(format!("{}  {}", ic::FOLDER, t("same folder"))).weak()); }
            }); }); }
        }
        if self.cfg.out_order.contains("{bird}") { ui.checkbox(&mut self.cfg.out_words, t("Write the names as keywords into the copies")); }
        if let (Some(p), Some(to), false) = (photos.first(), d.to.clone(), self.cfg.out_order.is_empty()) { if d.first.is_none() { d.first = Some(extra::dated(p)); } let i = sets.iter().position(|s| s.files.iter().any(|f| f.from == *p)).unwrap_or(0); let q = self.out_plan(d, &to, sets.len()).with(i, p, d.first.as_ref().unwrap(), &mut HashMap::new()); ui.add(egui::Label::new(RichText::new(format!("{}: {}", t("For example"), q.join(p.file_name().unwrap_or_default()).display())).small()).wrap()); }
    }
    /// What was chosen, for the work.
    pub fn out_plan(&self, d: &Out, to: &Path, n: usize) -> Plan {
        // the same name two times is one folder, also when it was written by hand
        let same = |x: &str| d.rows.iter().flatten().find(|r| !r.label.name.is_empty() && r.name == r.label.name && know::plain(r.name.trim()) == know::plain(x.trim())).map(|r| r.label.clone());
        let mut names = vec![None; n]; for r in d.rows.iter().flatten() { let l = if r.name.trim().is_empty() { None } else if r.name == r.label.name { Some(r.label.clone()) } else if let Some(l) = same(&r.name) { Some(l) } else { Some(Label { name: r.name.trim().replace(['/', '\\'], &CUT.to_string()), ..Default::default() }) }; for i in &r.sets { if let Some(x) = names.get_mut(*i) { *x = l.clone(); } } }
        Plan { o: Import { to: Some(to.into()), order: self.cfg.out_order.clone(), trip: self.cfg.out_trip.clone(), ..Default::default() }, names }
    }
    /// Remembers the folder for the next time.
    pub fn out_used(&mut self, to: &Path) { self.cfg.targets.retain(|x| x != to); self.cfg.targets.insert(0, to.into()); self.cfg.targets.truncate(8); }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn folders_by_date_and_name() {
        let d = std::env::temp_dir().join(format!("pr-out-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(d.join("2026").join("12").join("Little Egret - random")).unwrap(); let x = Info { taken: 1_798_675_200, ..Default::default() };
        let l = |n: &str| Some(Label { name: n.into(), ..Default::default() }); let p = |o: &str, trip: &str, n: Vec<Option<Label>>| Plan { o: Import { to: Some(d.clone()), order: o.into(), trip: trip.into(), ..Default::default() }, names: n }; let f = Path::new("/a/_BIR1.NEF");
        let q = p("{year}/{month}/{bird} - {trip}", "random", vec![l("Little Egret"), None, l("Dog\u{2044}Snoopy"), l("What: a \"bird\"?")]); let mut s = HashMap::new(); let at = |i, s: &mut HashMap<_, _>| q.with(i, f, &x, s).strip_prefix(&d).unwrap().to_string_lossy().replace('\\', "/");
        let a = at(0, &mut s); assert!(a.ends_with("/Little Egret - random") && a.starts_with("2026/"), "{a}"); assert!(at(1, &mut s).ends_with("/random")); assert!(at(2, &mut s).ends_with("/Dog/Snoopy - random")); let b = at(3, &mut s); assert!(!b.contains(['"', '?', ':']), "{b}");
        assert_eq!(p("", "x", vec![l("Egret")]).with(0, f, &x, &mut s), d); assert_eq!(p("{trip}", " Sơn Trà ", vec![None]).with(0, f, &x, &mut s), d.join("Sơn Trà")); assert_eq!(p("{bird}", "", vec![None]).with(0, f, &x, &mut s), d);
        let v: Vec<PathBuf> = ["/a/1.NEF", "/a/1.jpg", "/a/2.NEF", "/b/1.NEF"].iter().map(PathBuf::from).collect(); let g = sets_of(&v); assert_eq!(g.iter().map(|s| s.files.len()).collect::<Vec<_>>(), [2, 1, 1]); std::fs::remove_dir_all(d).unwrap();
    }
}

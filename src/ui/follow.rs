//! One photo gets a name ("dog", "Snoopy") and the photos that look like it get the same name.
use super::{names::NO_BIRD, style::{self, ic}, App};
use crate::{decode, focus, know, lang::t, subject};
use eframe::egui::{self, Align2, Color32, RichText};
use std::{collections::HashMap, path::{Path, PathBuf}, time::{Duration, Instant}};

/// How a photo looks: what is in it, the subject alone, the whole photo.
#[derive(Clone, Default, Debug, serde::Serialize, serde::Deserialize)] pub struct Print { kind: Option<subject::Kind>, own: Vec<i8>, all: Vec<i8> }
/// Within half an hour photos belong to one occasion.
const ONE_TIME: i64 = 1800; const NEAR: f32 = 0.55; const FAR: f32 = 0.74;
pub struct Shot { pub p: PathBuf, pub time: i64, pub print: Option<Print>, /// the name the user gave this photo himself
    pub name: Option<u32>, /// a name that must not be changed
    pub fixed: bool }
fn stem(p: &Path) -> PathBuf { p.with_extension("") }
fn close(a: &Print, b: &Print) -> f32 { know::similar(&a.own, &b.own).max(know::similar(&a.all, &b.all) - 0.08) }
/// Which photos get the name `id`. Photos of the same occasion pass it on to each other; from other days only a very similar subject does. The most similar photo with a name decides.
pub fn followers(l: &[Shot], id: u32) -> Vec<PathBuf> {
    let mut name: Vec<Option<u32>> = l.iter().map(|s| s.name).collect(); let kinds: Vec<subject::Kind> = l.iter().filter(|s| s.name == Some(id)).filter_map(|s| s.print.as_ref()?.kind).collect();
    // the JPEG and the RAW file of the same moment are one photo
    let mut by: HashMap<PathBuf, Vec<usize>> = HashMap::new(); for (i, s) in l.iter().enumerate() { by.entry(stem(&s.p)).or_default().push(i); }
    let same = |name: &mut Vec<Option<u32>>, i: usize, n: u32| { for k in &by[&stem(&l[i].p)] { if name[*k].is_none() && !l[*k].fixed { name[*k] = Some(n); } } };
    for i in 0..l.len() { if let Some(n) = l[i].name { same(&mut name, i, n); } }
    let mut order: Vec<usize> = (0..l.len()).filter(|i| name[*i].is_none() && !l[*i].fixed && l[*i].print.is_some()).collect(); let mut best: Vec<(f32, u32)> = vec![(0.0, 0); l.len()]; let mut fresh: Vec<usize> = (0..l.len()).filter(|i| name[*i].is_some() && l[*i].print.is_some()).collect();
    // like water: always the most similar photo next
    loop { for a in fresh.drain(..) { let (x, n) = (l[a].print.as_ref().unwrap(), name[a].unwrap()); for b in &order { let y = l[*b].print.as_ref().unwrap(); let first = l[a].name.is_some(); let near = l[a].time != 0 && l[*b].time != 0 && (l[a].time - l[*b].time).abs() <= ONE_TIME && l[a].p.parent() == l[*b].p.parent(); if !near && !first { continue; } let s = close(x, y); let s = if near { s } else { s - (FAR - NEAR) }; if s > best[*b].0 { best[*b] = (s, n); } } }
        let Some((k, b)) = order.iter().enumerate().map(|(k, b)| (k, *b)).max_by(|a, b| best[a.1].0.total_cmp(&best[b.1].0)) else { break }; if best[b].0 < NEAR { break; } order.swap_remove(k); let n = best[b].1;
        // a bird does not follow a dog
        let kind = l[b].print.as_ref().unwrap().kind; if n == id && !kinds.is_empty() && kind.is_some_and(|k| !kinds.contains(&k)) { continue; } name[b] = Some(n); let was = name.clone(); same(&mut name, b, n); fresh.push(b); for i in &by[&stem(&l[b].p)] { if was[*i].is_none() { order.retain(|x| x != i); if l[*i].print.is_some() { fresh.push(*i); } } } }
    l.iter().zip(&name).filter(|(s, n)| s.name.is_none() && **n == Some(id)).map(|(s, _)| s.p.clone()).collect()
}
/// Looks at a photo; the result is kept.
pub fn print(p: &Path) -> Option<Print> { let (r, pic) = focus::look(p).ok()?; print_of(&pic, r.subject.or_else(|| subject::small_bird(&pic, r.af.spots.first().copied()))) }
fn print_of(pic: &decode::Pic, s: Option<subject::Subject>) -> Option<Print> { let all = know::alike(pic)?; let own = s.and_then(|s| { let (w, h) = (pic.w as f32, pic.h as f32); let side = (s.w * w).max(s.h * h) * 1.08; let (cw, ch) = (side.min(w).max(16.0), side.min(h).max(16.0)); let x = (s.x * w - cw / 2.0).clamp(0.0, w - cw); let y = (s.y * h - ch / 2.0).clamp(0.0, h - ch); know::alike(&crate::edit::crop(pic, x as usize, y as usize, cw as usize, ch as usize)) }).unwrap_or_else(|| all.clone()); Some(Print { kind: s.map(|s| s.kind), own, all }) }
/// What can be taken back: name, photos, keywords, when.
pub struct Undo { id: u32, v: Vec<PathBuf>, words: Vec<String>, at: Instant }
impl App {
    /// Asks first: looking at a whole folder is work for the computer.
    pub fn follow_question(&mut self, ctx: &egui::Context) {
        let Some((v, id, write, dir)) = self.follow_ask.clone() else { return }; if dir != self.dir || v.iter().all(|p| self.file(p).is_none()) { self.follow_ask = None; return; } if self.dlg.is_some() { return; }
        let name = know::names().map(|b| super::groups::names(&b.name(id, &self.country())).0).unwrap_or_default(); let n = self.files.len(); let (mut yes, mut no) = (false, false);
        egui::Area::new(egui::Id::new("follow-ask")).anchor(Align2::CENTER_TOP, [0.0, 96.0]).order(egui::Order::Foreground).show(ctx, |ui| egui::Frame::popup(ui.style()).inner_margin(16).show(ui, |ui| { ui.set_max_width(460.0);
            ui.label(style::bold(t("Look for similar photos in this folder?")).size(16.5)); ui.add(egui::Label::new(RichText::new(format!("{} “{name}”. {n} {}. {}", t("They get the same name:"), t("photos"), t("This can take some minutes and make the computer slower."))).weak()).wrap()); ui.add_space(6.0);
            ui.horizontal(|ui| { if style::primary(ui, t("Yes, look")).clicked() { yes = true; } if ui.add(egui::Button::new(t("No")).min_size(egui::vec2(80.0, 36.0))).clicked() { no = true; } if ui.add(egui::Button::new(t("No, do not ask again")).min_size(egui::vec2(0.0, 36.0))).clicked() { no = true; self.cfg.follow = false; self.no_more(); } }); }));
        if yes { self.follow_ask = None; if self.busy.is_some() { self.say(t("Please wait until the other work is done.")); return; } self.follow_now(&v, id, write); } else if no { self.follow_ask = None; }
    }
    pub fn follow(&mut self, v: &[PathBuf], id: u32, write: bool) { if self.cfg.follow && id != NO_BIRD && crate::brain::file("likeness.onnx").is_some() && !self.simple() && self.files.len() > v.len() { self.follow_ask = Some((v.to_vec(), id, write, self.dir.clone())); } }
    /// The photos of the folder that look like `v` get the name of `v`.
    fn follow_now(&mut self, v: &[PathBuf], id: u32, write: bool) {
        if !self.cfg.follow || id == NO_BIRD || crate::brain::file("likeness.onnx").is_none() || self.simple() { return; } if self.busy.is_some() { return; }
        let own = &self.groups.my_birds; let list: Vec<(PathBuf, i64, Option<u32>, bool, String)> = self.files.iter().filter(|f| !crate::video::is_video(&f.path)).map(|f| { let n = if v.contains(&f.path) { Some(id) } else { own.get(&f.path).copied() }; let sure = self.groups.told.get(&f.path).is_some_and(|r| !r.mine && r.v == know::Verdict::Sure); (f.path.clone(), f.when(), n.filter(|n| *n != NO_BIRD), n == Some(NO_BIRD) || sure, f.key()) }).collect(); if list.iter().all(|x| x.2.is_some() || x.3) { return; }
        let st = self.work.store.clone(); self.long(t("Finding similar photos"), move |pr| { use std::sync::atomic::Ordering::SeqCst; pr.all.store(list.len(), SeqCst); let mut l = vec![]; for (p, time, name, fixed, k) in list { if pr.stop.load(SeqCst) { return None; } let k = format!("print1|{k}"); let print = if fixed { None } else { st.thumb(&k).and_then(|b| serde_json::from_slice(&b).ok()).or_else(|| { let r = std::panic::catch_unwind(|| print(&p)).ok().flatten()?; if let Ok(j) = serde_json::to_vec(&r) { st.put_thumb(&k, &j); } Some(r) }) }; pr.done.fetch_add(1, SeqCst); l.push(Shot { p, time, print, name, fixed }); } Some(followers(&l, id)) }, move |a, r| {
            let Some(v) = r else { return }; if v.is_empty() { a.say(t("No other photo here looks similar.")); return; } for p in &v { a.groups.my_birds.insert(p.clone(), id); a.work.store.set_bird(p, Some(id)); } let words = know::names().map(|b| a.bird_words(&b, id)).unwrap_or_default(); if write { a.change_words(&v, &words, &[]); } a.groups.renew(); a.followed = Some(Undo { id, v, words: if write { words } else { vec![] }, at: Instant::now() }); });
    }
    /// Tells how many photos followed, with a way back.
    pub fn follow_line(&mut self, ctx: &egui::Context) {
        let Some(u) = &self.followed else { return }; if u.at.elapsed().as_secs() > 20 { self.followed = None; return; } ctx.request_repaint_after(Duration::from_secs(1)); let name = know::names().map(|b| super::groups::names(&b.name(u.id, &self.country())).0).unwrap_or_default(); let s = format!("{name}:  {} {}", u.v.len(), t("similar photos got the same name")); let (mut back, mut shut) = (false, false);
        egui::Area::new(egui::Id::new("follow-undo")).anchor(Align2::CENTER_TOP, [0.0, 96.0]).order(egui::Order::Tooltip).show(ctx, |ui| { egui::Frame::new().fill(Color32::from_rgb(24, 72, 70)).corner_radius(10).inner_margin(egui::Margin::symmetric(16, 9)).show(ui, |ui| ui.horizontal(|ui| { ui.label(RichText::new(format!("{}  {s}", ic::COPY)).color(Color32::WHITE).size(15.5)); if ui.button(format!("{}  {}", ic::ARROW_U_UP_LEFT, t("Take back"))).clicked() { back = true; } if ui.add(egui::Button::new(RichText::new(ic::X).color(Color32::WHITE)).frame(false)).clicked() { shut = true; } })); }); let _ = style::STAR;
        if back { if let Some(u) = self.followed.take() { for p in &u.v { self.groups.my_birds.remove(p); self.work.store.set_bird(p, None); } self.change_words(&u.v, &[], &u.words); self.groups.renew(); } } else if shut { self.followed = None; }
    }
    /// The number of a name of the user's own; a new one is remembered.
    pub fn own_name(&mut self, s: &str) -> u32 { let s = s.trim(); let i = self.cfg.own_names.iter().position(|x| x.to_lowercase() == s.to_lowercase()).unwrap_or_else(|| { self.cfg.own_names.push(s.into()); know::set_own_names(self.cfg.own_names.clone()); self.save_cfg(); self.cfg.own_names.len() - 1 }); know::OWN + i as u32 }
}
#[cfg(test)] mod tests { use super::*;
    fn s(p: &str, time: i64, own: [i8; 3], name: Option<u32>) -> Shot { Shot { p: p.into(), time, print: Some(Print { kind: Some(subject::Kind::Animal), own: own.to_vec(), all: vec![] }), name, fixed: false } }
    #[test] fn the_rest_follows() {
        let l = vec![s("a/1.jpg", 100, [100, 0, 0], Some(7)), s("a/1.nef", 100, [0, 0, 100], None), s("a/2.jpg", 160, [80, 60, 0], None), s("a/3.jpg", 200, [30, 100, 0], None), s("a/4.jpg", 210, [0, 0, 100], None), s("b/5.jpg", 900_000, [98, 10, 0], None), s("b/6.jpg", 900_010, [70, 70, 0], None), s("c/7.jpg", 5_000_000, [70, 80, 0], None)];
        let v = followers(&l, 7); let n: Vec<String> = v.iter().map(|p| p.to_string_lossy().into_owned()).collect();
        // the RAW file beside it, the similar one, the one similar to that; 4 looks like the RAW file of 1; another day only when very similar
        assert_eq!(n, ["a/1.nef", "a/2.jpg", "a/3.jpg", "a/4.jpg", "b/5.jpg", "b/6.jpg"]);
        let mut l = l; l[1].name = None; l.remove(1); l[3].name = Some(9); assert!(!followers(&l, 7).contains(&PathBuf::from("a/4.jpg"))); let mut b = s("a/7.jpg", 170, [100, 0, 0], None); b.print.as_mut().unwrap().kind = Some(subject::Kind::Bird); l.push(b); assert!(!followers(&l, 7).contains(&PathBuf::from("a/7.jpg")));
    }
}

//! The window part of the editor: `Editor::show` draws tools, picture and settings. The program around it (list of files, menus) stays outside, so it also fits into the photo viewer.
use super::{clean, ai, colour, geo::{self, Geo}, mask, pipe::View, presets, settings::{self, *}, words, Doc};
use crate::{decode::Pic, lang::{self, t}, ui::style::{self, ic}};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Key, Modifiers, Pos2, Rect, Sense, Stroke as Line, TextureHandle, Ui};
use std::{path::{Path, PathBuf}, sync::{atomic::{AtomicU64, Ordering::SeqCst}, mpsc, Arc}, time::{Duration, Instant}};
#[path = "ui_panels.rs"] mod panels; #[path = "ui_canvas.rs"] mod canvas; #[path = "ui_work.rs"] mod work; #[path = "ui_people.rs"] mod people; #[path = "ui_scene.rs"] mod scene;
use work::{Ask, Tell}; pub use panels::{bar, curve_box, groups};

#[derive(Clone, Copy, PartialEq, Debug)] pub enum Tab { Light, Portrait, Crop, Masks, Repair, Talk }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Tool { None, Grey, Brush, Rect, Circle, Linear, Object, Colour, Repair, Level, Sample, Push }
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)] pub enum Scope { Histogram, Wave, Parade, Vector }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Compare { Off, Split, Beside, Before }
/// What the user likes, kept for the next start by the program around.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)] #[serde(default)]
pub struct Likes { pub use_ai: Option<bool>, pub model: String, pub scope: Scope, pub warn: bool, pub grid: bool, pub left: bool, pub big_net: bool, pub brush: f32, pub soft: f32, pub groups: [bool; 9], pub overlay: u8, /// which parts of the panel are open
    pub open: u16, /// the open group of looks
    pub look_group: u8, pub film_part: u8, /// the most careful network for cutting out
    pub finest: bool, /// the open parts of the panel for people; size and strength of the push brush
    pub open_people: u32, pub push_size: f32, pub push_k: f32, /// photo for papers: size, and paper for printing
    pub id_size: u8, pub paper: u8 }
impl Likes { pub fn net(&self) -> u8 { if self.finest && mask::fine_file().is_some() { 2 } else { (self.big_net && mask::big_file().is_some()) as u8 } } }
impl Default for Likes { fn default() -> Self { Likes { use_ai: None, model: String::new(), scope: Scope::Histogram, warn: false, grid: true, left: true, big_net: true, brush: 0.03, soft: 0.5, groups: [true, true, true, true, true, true, false, true, false], overlay: 1, open: 0b111, look_group: 0, film_part: 0, finest: false, open_people: 0b11, push_size: 0.074, push_k: 60.0, id_size: 1, paper: 0 } } }
struct Photo { w: usize, h: usize, wb: [f32; 2], learned: bool, info: String, fringe: [f32; 2] }
struct Shown { tex: TextureHandle, at: [f32; 4], whole: bool }
#[derive(Clone)] struct Line_ { me: bool, text: String }
pub struct Editor {
    pub likes: Likes, pub path: Option<PathBuf>, photo: Option<Photo>, pub error: Option<String>, pub set: Settings, saved: Saved, dirty: Option<Instant>, /// (name of the step, settings after it)
    past: Vec<(String, Settings)>, at: usize, last: Settings, step: String,
    ask: mpsc::Sender<Ask>, tell: mpsc::Receiver<Tell>, serial: Arc<AtomicU64>, pub tab: Tab, tool: Tool, zoom: Option<f32>, mid: [f32; 2], shown: Option<Shown>, base: Option<Shown>, before: Option<Shown>, first: Option<TextureHandle>, compare: Compare, split: f32,
    scope: Option<TextureHandle>, sent: Option<(Settings, View, bool, Vec<[f32; 2]>, bool)>, sent_before: Option<(Settings, View)>, asked: Option<Instant>, mask: usize, map: Option<(TextureHandle, usize)>, map_for: Option<Mask>, part_join: Join, line: Vec<[f32; 2]>, grab: Option<canvas::Grab>, spot: Option<usize>, fix: Fix,
    curve: usize, hsl: usize, looks: Vec<(String, Settings, Option<TextureHandle>)>, preview: Option<Settings>, tiles: Vec<Option<TextureHandle>>, tiles_for: String, tiles_no: u64, own: Vec<(String, PathBuf, Settings)>, strength: f32, name: String, pub clip: Option<Settings>, chat: Vec<Line_>,  models: Option<Result<Vec<ai::Model>, String>>, busy_ai: Option<Instant>, busy: Option<&'static str>, pub notes: Vec<(String, bool)>, pub fetch: Option<Arc<super::fetch::Progress>>, pub want_export: bool, pub small: Option<(PathBuf, Pic)>, menu_name: Option<(usize, String)>, ms: u64, part: Option<&'static str>, /// the settings when the photo was opened, and those of the photo before
    opened: Settings, pub previous: Option<Settings>, samples: Vec<[f32; 2]>, sampled: Vec<[u8; 3]>, /// the user wants an AI on this computer; the program around gets it and tells how far it is (step, share)
    pub want_ai: bool, /// the user wants to talk: the program shows its AI panel
    pub want_talk: bool, /// a finished larger picture of this photo was put away for quick looking
    pub fresh: Vec<PathBuf>, /// the group of looks was chosen by the user for this photo
    by_hand: bool, /// film, black and white, everyday or his own looks: the group stays for the next photos
    stick: bool, pub leave: bool, worked: bool, next: Option<PathBuf>, opened_at: Instant, ctx: egui::Context, /// people in the photo, the chosen one, and pictures of the make-up looks
    faces: Option<Vec<people::Who>>, who: Option<usize>, make: Vec<Option<TextureHandle>>, make_for: (String, u64), push: super::portrait::PushKind, pushing: Option<Instant>, lamp: usize, thing: usize, /// the photo goes to Photoshop as a file with two layers
    pub want_hand: bool, /// when Shift was held, and when settings were copied or pasted with the keys
    ask_back: bool, steps_new: bool, steps_size: usize, /// the mouse was pressed since the last step; when that was, and what it was about
    pressed: bool, stepped: Instant, last_what: String, shifted: Option<Instant>, pasted: Option<Instant>, /// what is painted over and waits for the AI
    marked: Vec<[f32; 2]>, seek: String, warp: Option<Arc<super::portrait::Warp>>,
}
impl Editor {
    pub fn new(ctx: &egui::Context, likes: Likes) -> Editor {
        let (ask, rx) = mpsc::channel(); let (tx, tell) = mpsc::channel(); let serial = Arc::new(AtomicU64::new(0)); work::start(rx, tx, ctx.clone(), serial.clone()); std::thread::spawn(settings::tidy_steps); mask::use_net(likes.net());
        Editor { by_hand: false, stick: false, likes, path: None, photo: None, error: None, set: Settings::default(), saved: Saved { app: String::new(), now: 0, versions: vec![] }, dirty: None, past: vec![], at: 0, last: Settings::default(), step: String::new(), ask, tell, serial, tab: Tab::Light, tool: Tool::None, zoom: None, mid: [0.5; 2], shown: None, base: None, before: None, first: None, compare: Compare::Off, split: 0.5, scope: None, sent: None, sent_before: None, asked: None, mask: 0, map: None, map_for: None, part_join: Join::Add, line: vec![], grab: None, spot: None, fix: if people::can_remove() { Fix::Ai } else { Fix::Remove }, curve: 0, hsl: 0, looks: vec![], preview: None, tiles: vec![], tiles_for: String::new(), tiles_no: 0, own: presets::own(), strength: 100.0, name: String::new(), clip: None, chat: vec![], models: None, busy_ai: None, busy: None, notes: vec![], fetch: None, want_export: false, small: None, menu_name: None, ms: 0, part: None, opened: Settings::default(), previous: None, samples: vec![], sampled: vec![], want_ai: false, want_talk: false, fresh: vec![], leave: false, worked: false, next: None, opened_at: Instant::now(), ctx: ctx.clone(), faces: None, who: None, make: vec![], make_for: Default::default(), push: super::portrait::PushKind::Move, pushing: None, lamp: 0, thing: 0, want_hand: false, ask_back: false, steps_new: false, steps_size: 0, pressed: false, stepped: Instant::now(), last_what: String::new(), shifted: None, pasted: None, marked: vec![], seek: String::new(), warp: None }
    }
    /// The AI takes away everything that was painted over since the last time.
    fn remove_marked(&mut self) { if self.busy.is_some() || self.marked.is_empty() { return; } let s = Spot { kind: Fix::Ai, pts: std::mem::take(&mut self.marked), size: self.likes.brush, soft: self.likes.soft, from: None }; self.spot = None; self.start(t("The AI paints what is behind it"), Ask::Find(self.set.clone(), s)); }
    pub fn note(&mut self, s: impl Into<String>, bad: bool) { self.notes.push((s.into(), bad)); }
    /// Opens a photo. The one before is saved first.
    pub fn open(&mut self, p: &Path) {
        if self.path.as_deref() == Some(p) && self.error.is_none() { return; } self.keep_all(); ai::STOP.store(true, SeqCst); self.busy_ai = None; if self.path.is_some() && self.set != Settings::default() { self.previous = Some(self.set.clone()); } let old = self.for_later();
        self.saved = match settings::work(p) { settings::Work::Here(s) => Some(s), settings::Work::None => None, settings::Work::Unreadable(e) => { crate::store::log(&format!("{}: {e}", p.display())); self.note(t("The saved edits of this photo cannot be read: the file is damaged or was made by a newer version. If you edit the photo now, the old file is kept beside it with the ending .old."), true); None } }.unwrap_or(Saved { app: String::new(), now: 0, versions: vec![(String::new(), Settings::default())] }); self.set = self.saved.versions[self.saved.now].1.clone(); self.last = self.set.clone(); self.opened = self.set.clone(); self.worked = false; self.samples.clear(); self.sampled.clear(); (self.past, self.at) = settings::read_steps(p, self.saved.now, &self.set, t("Changed elsewhere")).unwrap_or((vec![(t("Opened").into(), self.set.clone())], 0)); self.steps_new = false; self.steps_size = 0; self.ask_back = false; self.dirty = None;
        self.path = Some(p.into()); self.by_hand = false; self.faces = None; self.who = None; self.make.clear(); self.make_for = Default::default(); self.pushing = None; self.marked.clear(); self.warp = None; self.photo = None; self.error = None; self.shown = None; self.base = None; self.before = None; self.first = None; self.scope = None; self.sent = None; self.sent_before = None; self.map = None; self.map_for = None; self.zoom = None; self.mid = [0.5; 2]; self.mask = 0; self.spot = None; self.line.clear(); self.grab = None; self.looks.clear(); self.preview = None; self.chat.clear(); self.busy = None; self.tool = Tool::None; if self.compare != Compare::Off { self.compare = Compare::Off; }
        self.serial.fetch_add(1, SeqCst); self.asked = None; let _ = self.ask.send(Ask::Open(p.into(), old));
    }
    /// Leaves the photo: everything is saved and the memory is given back.
    fn set_net(&mut self, n: u8) { self.likes.big_net = n > 0; self.likes.finest = n == 2; mask::use_net(n); let _ = self.ask.send(Ask::Forget); self.sent = None; self.map_for = None; self.tiles_for.clear(); }
    pub fn show_looks(&mut self, group: u8) { self.likes.left = true; self.likes.look_group = group; self.by_hand = true; }
    pub fn close(&mut self) { self.keep_all(); self.ask_back = false; ai::STOP.store(true, SeqCst); if self.path.is_some() && self.set != Settings::default() { self.previous = Some(self.set.clone()); } let old = self.for_later(); self.serial.fetch_add(1, SeqCst); let _ = self.ask.send(Ask::Close(old)); self.path = None; self.photo = None; self.shown = None; self.base = None; self.before = None; self.first = None; self.scope = None; self.map = None; }
    fn for_later(&mut self) -> Option<Settings> { (std::mem::take(&mut self.worked) && self.photo.is_some() && self.set != Settings::default()).then(|| self.set.clone()) }
    /// Something to look at until the photo is opened.
    pub fn stand_in(&mut self, t: TextureHandle) { if self.photo.is_none() && self.first.is_none() { self.first = Some(t); } }
    /// Prepares the photo that probably comes next, once for every photo.
    pub fn ahead(&mut self, p: &Path) { if self.photo.is_some() && self.next.as_deref() != Some(p) && self.opened_at.elapsed() > Duration::from_millis(700) { self.next = Some(p.into()); let _ = self.ask.send(Ask::Ahead(p.into())); } }
    /// The program around has set up an AI.
    pub fn ai_is_there(&mut self) { self.likes.use_ai = Some(true); self.models = None; let _ = self.ask.send(Ask::Models); }
    /// Writes the settings beside the photo.
    pub fn keep(&mut self) { if self.dirty.take().is_none() { return; } self.worked = true; let Some(p) = self.path.clone() else { return }; self.saved.app = format!("Pure Eye Studio {}", env!("CARGO_PKG_VERSION")); let n = self.saved.now; self.saved.versions[n].1 = self.set.clone(); if let Err(e) = settings::save(&p, &self.saved) { self.note(format!("{}: {e}", t("The settings could not be saved")), true); } if let Some(s) = &self.base { let _ = s; let _ = self.ask.send(Ask::Small(self.set.clone())); } }
    /// A finished step: goes into the list for undo. Every move of a slider is a step of its own.
    fn done(&mut self, what: &str) { self.step_done(what, false); }
    /// `more`: the same movement goes on (arrow keys, the wheel), so it stays one step.
    fn step_done(&mut self, what: &str, more: bool) {
        if self.set == self.last { return; } self.past.truncate(self.at + 1); let name = panels::named(what, &self.last, &self.set);
        if more && self.past.len() > 1 { let old = self.past[self.past.len() - 2].1.clone(); let l = self.past.last_mut().unwrap(); *l = (panels::named(what, &old, &self.set), self.set.clone()); } else { self.past.push((name, self.set.clone())); if self.past.len() > 201 { self.past.remove(0); } }
        self.at = self.past.len() - 1; self.last = self.set.clone(); self.step = what.into(); self.dirty = Some(Instant::now()); self.steps_new = true; self.pressed = false; self.stepped = Instant::now();
    }
    fn go(&mut self, i: usize) { if let Some(p) = self.past.get(i) { self.at = i; self.set = p.1.clone(); self.last = self.set.clone(); self.step.clear(); self.steps_new = true; self.dirty = Some(Instant::now()); self.mask = self.mask.min(self.set.masks.len().saturating_sub(1)); self.spot = None; } }
    /// The settings and the steps.
    pub fn keep_all(&mut self) { self.keep(); self.keep_steps(); }
    fn keep_steps(&mut self) { if std::mem::take(&mut self.steps_new) { if let Some(p) = &self.path { self.steps_size = settings::keep_steps(p, self.saved.now, self.at, &self.past); } } }
    /// A question is open: the keys belong to it.
    pub fn asks(&self) -> bool { self.ask_back }
    /// Everything that was done to this photo goes, the crop too. It is one step and can be undone.
    fn original(&mut self) { self.use_settings(Settings::default(), t("Back to original")); self.compare = Compare::Off; self.spot = None; self.grab = None; let kept = self.path.as_deref().map(crate::craft::files_of).unwrap_or_default(); self.note(t("This is the original photo again. Ctrl+Z takes this step back."), false); if !kept.is_empty() { self.note(format!("{} {}", t("The layers from Detail editing stay:"), kept.join(", ")), false); } }
    fn back_question(&mut self, ctx: &egui::Context) {
        if !self.ask_back { return; } let (mut yes, mut no) = ctx.input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::Escape))); let others = self.saved.versions.len() - 1; let kept = self.path.as_deref().map(crate::craft::files_of).unwrap_or_default();
        let m = egui::Modal::new(egui::Id::new("dev-back")).frame(egui::Frame::popup(&ctx.style()).inner_margin(22)).show(ctx, |ui| { ui.set_width(440.0); back_text(ui, &kept); if others > 0 { ui.label(t("Your other versions of this photo stay.")); } ui.add_space(14.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| { if style::primary(ui, t("Back to original")).clicked() { yes = true; } if ui.add(egui::Button::new(t("Cancel")).min_size(vec2(90.0, 36.0))).clicked() { no = true; } }); });
        if yes { self.ask_back = false; self.original(); } else if no || m.should_close() { self.ask_back = false; }
    }
    pub fn undo(&mut self) { if self.at > 0 { self.go(self.at - 1); } } pub fn redo(&mut self) { if self.at + 1 < self.past.len() { self.go(self.at + 1); } }
    pub fn use_settings(&mut self, s: Settings, what: &str) { self.set = s; self.step.clear(); self.done(what); }
    pub fn copy(&mut self) { self.clip = Some(self.set.clone()); self.note(t("Settings copied"), false); }
    pub fn paste(&mut self) { if let Some(c) = self.clip.clone() { let mut s = self.set.clone(); s.take(&c, &self.likes.groups); self.use_settings(s, t("Settings pasted")); } }
    fn version(&mut self, n: usize) { if n == self.saved.now || n >= self.saved.versions.len() { return; } let o = self.saved.now; self.saved.versions[o].1 = self.set.clone(); self.saved.now = n; self.set = self.saved.versions[n].1.clone(); self.last = self.set.clone(); self.past = vec![(t("Opened").into(), self.set.clone())]; self.at = 0; self.steps_new = true; self.dirty = Some(Instant::now()); }
    fn start(&mut self, what: &'static str, a: Ask) { self.busy = Some(what); let _ = self.ask.send(a); }
    fn listen(&mut self) {
        while let Ok(m) = self.tell.try_recv() { match m {
            Tell::First(n, p) if n == self.serial.load(SeqCst) => { self.first = Some(tex(&self.ctx, "first", &p)); }
            Tell::Group(n, g) if n == self.serial.load(SeqCst) => { if !self.by_hand && !self.stick { self.likes.look_group = g; } }
            Tell::Opened(n, r) if n == self.serial.load(SeqCst) => match r { Ok(o) => { self.opened_at = Instant::now(); self.photo = Some(Photo { w: o.w, h: o.h, wb: o.wb, learned: o.learned, info: o.info, fringe: o.fringe }); } Err(e) => self.error = Some(e) },
            Tell::Faces(n, l) if n == self.serial.load(SeqCst) => { self.busy = None; self.faces = Some(l); }
            Tell::Shown { n, pic, view, kind, scope, ms, points, warp } if n == self.serial.load(SeqCst) => { if kind == 0 { self.asked = None; self.warp = warp; } let s = Shown { tex: tex(&self.ctx, "photo", &pic), at: view.at, whole: view.whole }; if kind == 1 { self.before = Some(s); } else { self.ms = ms; if !points.is_empty() { self.sampled = points; } if view.at == [0.0, 0.0, 1.0, 1.0] { self.base = Some(Shown { tex: s.tex.clone(), at: s.at, whole: s.whole }); } self.shown = Some(s); if let Some(p) = scope { self.scope = Some(tex(&self.ctx, "scope", &p)); } } }
            Tell::Note(n, s, bad) if n == self.serial.load(SeqCst) => { if s.is_empty() { self.own = presets::own(); } else { self.note(s, bad); } if self.busy.is_some() && bad { self.busy = None; } }
            Tell::Map(n, i, p) if n == self.serial.load(SeqCst) => self.map = Some((tex(&self.ctx, "mask", &p), i)),
            Tell::New(n, r, what) if n == self.serial.load(SeqCst) => { self.busy = None; match r { Ok(s) => self.use_settings(*s, what), Err(e) => self.note(e, true) } }
            Tell::Tile(n, i, p) if n == self.tiles_no => { let x = tex(&self.ctx, "tile", &p); if i >= 1000 { if let Some(q) = self.make.get_mut(i - 1000) { *q = Some(x); } } else if let Some(q) = self.tiles.get_mut(i) { *q = Some(x); } }
            Tell::Looks(n, l) if n == self.serial.load(SeqCst) => { self.busy = None; self.looks = l.into_iter().map(|(a, s, p)| { let x = tex(&self.ctx, "look", &p); (a, s, Some(x)) }).collect(); }
            Tell::Picture(n, j, wish) if n == self.serial.load(SeqCst) => self.talk_now(j, wish),
            Tell::Reply(n, r) if n == self.serial.load(SeqCst) => { self.busy_ai = None; match r { Ok(r) => { self.chat.push(Line_ { me: false, text: if r.say.is_empty() { t("Done.").into() } else { r.say } }); let asked = self.chat.iter().rev().find(|c| c.me).is_some_and(|c| c.text.contains('?') && c.text != t("Look at the photo. What could be better? Improve it gently.")); if r.changed && !asked { self.use_settings(r.set, t("AI helper")); } } Err(e) if e == "stopped" => {} Err(e) => self.chat.push(Line_ { me: false, text: format!("{} {e}", t("The AI could not answer:")) }) } }
            Tell::Clean(n, net, r) => { let mine = n == self.serial.load(SeqCst); match r { Ok(l) => if mine { let _ = self.ask.send(Ask::Clean(n, net, Ok(l))); }, Err(e) => if mine && e == "stopped" { self.set.clean = [0.0; 2]; self.done(t("AI noise removal")); } else if mine { self.set.clean = [0.0; 2]; self.last = self.set.clone(); self.note(format!("{} {e}", t("The noise could not be removed.")), true); } } self.sent = None; }
            Tell::Models(r) => { if let Ok(l) = &r { if !l.iter().any(|m| m.name == self.likes.model) { self.likes.model = l.first().map(|m| m.name.clone()).unwrap_or_default(); } } self.models = Some(r); }
            Tell::Fresh(p) => self.fresh.push(p), Tell::Small(p, pic) => self.small = Some((p, pic)), Tell::Cube(r) => match r { Ok(p) => self.note(format!("{} {p}", t("Saved:")), false), Err(e) => self.note(e, true) },
            _ => {} } }
        if self.fetch.as_ref().is_some_and(|f| f.ended()) { let f = self.fetch.take().unwrap(); match f.result() { Ok(()) if f.what == 1 => { self.note(t("The strongest noise removal is ready."), false); self.sent = None; } Ok(()) if f.what >= 3 => { self.note(t("It is ready now."), false); } Ok(()) => { self.note(t("The better subject finder is ready."), false); self.set_net(if f.what == 2 { 2 } else { 1 }); self.map_for = None; } Err(e) => self.note(e, true) } }
    }
    /// A wish of the user in words.
    pub fn tell_it(&mut self, s: String) { let s = s.trim().to_string(); if self.photo.is_some() && self.free() && !s.is_empty() { self.wish(s); } }
    pub fn free(&self) -> bool { self.busy_ai.is_none() }
    pub fn talk_empty(&self) -> bool { self.chat.is_empty() && self.busy_ai.is_none() }
    pub fn new_talk(&mut self) { if self.busy_ai.take().is_some() { ai::STOP.store(true, SeqCst); } self.chat.clear(); }
    /// Strong noise removal: strength for background and subject.
    pub fn clean(&mut self, b: f32, s: f32) { if self.photo.is_none() { return; } self.set.clean = [b, s]; if !clean::there(self.set.clean_net) { self.set.clean_net = self.set.clean_net.min(1); if clean::there(1 - self.set.clean_net) { self.set.clean_net = 1 - self.set.clean_net; } else if self.fetch.is_none() { self.fetch = Some(super::fetch::start(1)); } } self.done(t("AI noise removal")); }
    pub fn measure(&mut self) { if self.photo.is_some() { self.start(t("Measuring the photo"), Ask::Auto(self.set.clone())); } }
    fn wish(&mut self, text: String) {
        let vi = lang::is_vi(); self.chat.push(Line_ { me: true, text: text.clone() }); let say = |e: &mut Editor, s: String| e.chat.push(Line_ { me: false, text: s });
        match words::understand(&text, &self.set, vi) {
            words::Wish::Set(s, l) => { self.use_settings(*s, t("Your wish")); say(self, format!("{} {}", t("Done:"), l.join(", "))); }
            words::Wish::Undo => { self.undo(); say(self, t("One step back.").into()); } words::Wish::Reset => { self.original(); say(self, t("All settings are back to the start.").into()); }
            words::Wish::Auto if self.likes.use_ai != Some(true) => { self.start(t("Measuring the photo"), Ask::Auto(self.set.clone())); say(self, t("I measured the photo and set light and colour.").into()); }
            words::Wish::Level => { self.start(t("Looking for the horizon"), Ask::Level(self.set.clone())); say(self, t("I look for the horizon.").into()); } words::Wish::Three => { self.start(t("Making three looks"), Ask::Three(self.set.clone())); say(self, t("Three looks are shown at the left. Click one.").into()); self.likes.left = true; } words::Wish::Export => { self.want_export = true; say(self, t("The export window is open.").into()); }
            _ => if self.likes.use_ai == Some(true) { self.busy_ai = Some(Instant::now()); let _ = self.ask.send(Ask::Picture(self.set.clone(), text)); } else { say(self, t("I did not understand. Try for example: “sky darker”, “bird a little brighter”, “warmer”, “less noise”, “straighten”, “auto”.").into()); } }
    }
    fn talk_now(&mut self, j: Vec<u8>, wish: String) {
        let m = match &self.models { Some(Ok(l)) => l.iter().find(|m| m.name == self.likes.model).cloned(), _ => None }; let Some(m) = m else { self.busy_ai = None; self.chat.push(Line_ { me: false, text: t("There is no AI on this computer yet. Click “Install the AI” above.").into() }); return };
        let past: Vec<(bool, String)> = self.chat[..self.chat.len().saturating_sub(1)].iter().map(|c| (c.me, c.text.clone())).collect(); let (s, vi) = (self.set.clone(), lang::is_vi()); work::talk(self.serial.load(SeqCst), m, j, wish, past, s, vi, self.ask.clone());
    }
    fn keys(&mut self, ctx: &egui::Context) {
        if ctx.wants_keyboard_input() || self.ask_back { return; } let hit = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_key(m, k)); let (n, c, s) = (Modifiers::NONE, Modifiers::COMMAND, Modifiers::SHIFT);
        if hit(c | s, Key::Z) || hit(c, Key::Y) { self.redo(); } if hit(c, Key::Z) { self.undo(); } if hit(c, Key::R) && self.photo.is_some() { if self.set == Settings::default() { self.note(t("This photo has no changes."), false); } else { self.ask_back = true; } } if hit(n, Key::H) { self.zoom = if self.zoom == Some(0.5) { None } else { Some(0.5) }; }
        // the window system makes "copy" and "paste" of Ctrl with C and V, also with Shift, and keeps the key itself back: only letting it go is told
        let (shift, copy, paste) = ctx.input(|i| { let (mut c, mut v) = (false, false); let held = i.modifiers.shift || self.shifted.is_some_and(|x| x.elapsed() < Duration::from_millis(400)); for e in &i.events { match e { egui::Event::Copy => c |= held, egui::Event::Paste(_) => v |= held, egui::Event::Key { key, pressed: false, modifiers: m, .. } if m.command && m.shift || held && m.command => { c |= *key == Key::C; v |= *key == Key::V; } _ => {} } } (i.modifiers.shift, c, v) });
        // pressing and letting go are one wish
        if shift { self.shifted = Some(Instant::now()); } let new = self.pasted.is_none_or(|x| x.elapsed() > Duration::from_millis(500)); if (copy || paste) && new { self.pasted = Some(Instant::now()); if copy { self.copy(); } else { self.paste(); } } if hit(c | s, Key::E) || hit(c, Key::E) { self.want_export = true; }
        if hit(n, Key::Backslash) { self.compare = if self.compare == Compare::Split { Compare::Off } else { Compare::Split }; } if hit(n, Key::Y) { self.compare = if self.compare == Compare::Beside { Compare::Off } else { Compare::Beside }; } if hit(n, Key::J) { self.likes.warn = !self.likes.warn; } if hit(n, Key::O) { self.likes.grid = !self.likes.grid; } if hit(n, Key::M) { self.likes.overlay = (self.likes.overlay + 1) % 3; }
        if hit(n, Key::R) || hit(n, Key::C) { self.tab = if self.tab == Tab::Crop { Tab::Light } else { Tab::Crop }; self.tool = Tool::None; self.zoom = None; } if hit(n, Key::Z) || hit(n, Key::Space) { self.zoom = if self.zoom.is_some() { None } else { Some(1.0) }; } if hit(n, Key::F5) { self.look_at_it(); } if hit(n, Key::W) { self.tool = if self.tool == Tool::Grey { Tool::None } else { Tool::Grey }; }
        if hit(n, Key::OpenBracket) { self.likes.brush = (self.likes.brush / 1.2).max(0.002); } if hit(n, Key::CloseBracket) { self.likes.brush = (self.likes.brush * 1.2).min(0.3); } if !self.marked.is_empty() && hit(n, Key::Enter) { self.remove_marked(); } if hit(n, Key::Enter) && self.tab == Tab::Crop { self.tab = Tab::Light; } if hit(n, Key::V) || hit(n, Key::Backspace) { self.leave = true; } if hit(n, Key::Escape) { if !self.marked.is_empty() { self.marked.clear(); } else if self.tool != Tool::None { self.tool = Tool::None; self.line.clear(); } else if self.tab == Tab::Crop { self.tab = Tab::Light; } else if self.zoom.is_some() || self.compare != Compare::Off { self.zoom = None; self.compare = Compare::Off; } else { self.leave = true; } } if hit(n, Key::Delete) && self.tab == Tab::Repair { if let Some(i) = self.spot.take().filter(|i| *i < self.set.spots.len()) { self.set.spots.remove(i); self.done(t("Repairs")); } }
    }
    /// The whole photo is looked at by the AI, or measured when there is none.
    pub fn look_at_it(&mut self) { if self.photo.is_none() || self.busy_ai.is_some() { return; } if self.likes.use_ai == Some(true) { self.want_talk = true; let w = t("Look at the photo. What could be better? Improve it gently.").to_string(); self.chat.push(Line_ { me: true, text: w.clone() }); self.busy_ai = Some(Instant::now()); let _ = self.ask.send(Ask::Picture(self.set.clone(), w)); } else { self.start(t("Measuring the photo"), Ask::Auto(self.set.clone())); } }
    pub fn show(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.pointer.any_pressed()) { self.pressed = true; } self.back_question(ctx); self.listen(); self.keys(ctx); self.preview = None; let on = self.photo.is_some();
        egui::TopBottomPanel::top("dev-top").exact_height(44.0).show(ctx, |ui| { ui.add_enabled_ui(on, |ui| self.bar(ui)); });
        egui::SidePanel::right("dev-right").exact_width(348.0).resizable(false).show(ctx, |ui| { ui.add_enabled_ui(on, |ui| self.right(ui)); });
        if self.likes.left { egui::SidePanel::left("dev-left").exact_width(268.0).resizable(false).show(ctx, |ui| { ui.add_enabled_ui(on, |ui| self.left(ui)); }); }
        egui::CentralPanel::default().frame(egui::Frame::new().fill(Color32::from_gray(if ctx.style().visuals.dark_mode { 20 } else { 118 }))).show(ctx, |ui| self.canvas(ui));
        if !ctx.input(|i| i.pointer.any_down()) && !ctx.wants_keyboard_input() && self.set != self.last { let s = if self.step.is_empty() { t("Changed").to_string() } else { self.step.clone() }; let more = !self.pressed && self.past.len() > 1 && self.at + 1 == self.past.len() && self.stepped.elapsed() < Duration::from_millis(900) && s == self.last_what; self.last_what = s.clone(); self.step_done(&s, more); }
        if self.dirty.is_some_and(|d| d.elapsed() > Duration::from_millis(1500)) { self.keep(); /* many painted strokes take a moment to write: then only when the photo is left */ if self.steps_size < 2_000_000 { self.keep_steps(); } } else if self.dirty.is_some() { ctx.request_repaint_after(Duration::from_millis(400)); }
        if self.busy.is_some() || self.busy_ai.is_some() || (self.photo.is_none() && self.path.is_some() && self.error.is_none()) || self.fetch.is_some() { ctx.request_repaint_after(Duration::from_millis(120)); }
    }
}
/// What "Back to original" does, in words. The same text in the editor and in the list of photos.
pub fn back_text(ui: &mut Ui, kept: &[String]) { ui.label(style::bold(t("Back to original?")).size(21.0)); ui.add_space(6.0); ui.label(t("All RAW changes are taken away, the crop too. The photo itself is never changed. You can take this step back with Ctrl+Z.")); if !kept.is_empty() { ui.add_space(6.0); ui.label(format!("{} {}", t("The layers from Detail editing stay:"), kept.iter().take(6).cloned().collect::<Vec<_>>().join(", "))); } }
fn tex(ctx: &egui::Context, n: &str, p: &Pic) -> TextureHandle { ctx.load_texture(n, egui::ColorImage::from_rgba_unmultiplied([p.w, p.h], &p.px), egui::TextureOptions::LINEAR) }
impl Drop for Editor { fn drop(&mut self) { self.keep_all(); } }

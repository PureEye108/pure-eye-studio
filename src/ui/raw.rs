//! The RAW editor inside the program: the editor itself is `develop::ui`, this file joins it with the list of photos, the stars, the export and the AI of the program.
use super::{style::{self, ic}, work, App, Mode};
use crate::{batch::Progress, develop::{auto, colour::Space, export, settings::{self, Saved, Settings}, ui::{Editor, Likes}, Doc}, lang::t};
use eframe::egui::{self, vec2, Align2, Color32, Key, Modifiers, RichText};
use std::{path::{Path, PathBuf}, sync::{atomic::Ordering::SeqCst, Arc}};

#[derive(Clone, Copy, PartialEq)] enum Box_ { Export, Together }
#[derive(Default)] pub struct Raw { pub ed: Option<Editor>, dlg: Option<Box_>, made: Option<(Vec<PathBuf>, usize)>, pub had_ai: bool, /// photos of this folder with settings of their own
    done: std::collections::HashSet<PathBuf>, seen: Option<(PathBuf, std::time::Instant)> }
#[derive(Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)] #[serde(default)]
pub struct Cfg { pub likes: Likes, pub export: export::Options }

impl App {
    /// Opens the photo that is looked at (or the first chosen one) in the RAW editor.
    pub fn start_raw(&mut self) {
        let Some(p) = self.targets().first().cloned() else { return }; if let Some(i) = self.shown.iter().position(|i| self.files[*i].path == p) { self.cur = i; } let many = self.sel.len() > 1 && self.sel.contains(&p); if !many { self.sel = [p.clone()].into(); }
        if self.raw.ed.is_none() { self.raw.ed = Some(Editor::new(&self.work.ctx, self.cfg.raw.likes.clone())); } self.raw.dlg = None; self.set_mode(Mode::Develop); self.raw_open(&p); self.scroll_to = true;
    }
    /// Looks now and then which photos of the folder were worked on.
    pub fn raw_marks(&mut self) { let Some(d) = self.dir.clone().filter(|d| d.is_dir()) else { return }; if self.raw.seen.as_ref().is_some_and(|s| s.0 == d && s.1.elapsed().as_millis() < 3000) { return; } self.raw.seen = Some((d.clone(), std::time::Instant::now())); self.work.later(move || std::fs::read_dir(d).map(|l| l.flatten().filter_map(|e| { let p = e.path(); (p.extension()? == "develop" || p.extension()? == "layers").then(|| p.with_extension("")) }).collect()).unwrap_or_default(), |a, l| a.raw.done = l); }
    pub fn raw_look_again(&mut self) { self.raw.seen = None; }
    pub fn raw_mark(&self, p: &egui::Painter, f: &Path, at: egui::Pos2) { if self.raw.done.contains(f) { p.circle_filled(at, 10.0, Color32::from_rgb(23, 145, 143)); p.text(at, Align2::CENTER_CENTER, ic::SLIDERS_HORIZONTAL, egui::FontId::proportional(12.5), Color32::WHITE); } }
    /// Back to where the editor was opened. The work is saved already.
    pub fn leave_raw(&mut self) { if let Some(e) = &mut self.raw.ed { e.close(); } let to = if self.came_from == Mode::Full { Mode::Full } else { Mode::Browse }; self.raw.dlg = None; self.set_mode(to); if to == Mode::Browse { self.scroll_to = true; } }
    /// Writes what is not written yet, before the program ends.
    pub fn keep_raw(&mut self) { if let Some(e) = &mut self.raw.ed { e.keep(); self.cfg.raw.likes = e.likes.clone(); } }
    fn raw_go(&mut self, i: usize) { let Some(p) = self.at(i).map(|f| f.path.clone()) else { return }; self.full.dir = if i < self.cur { -1 } else { 1 }; self.cur = i; self.scroll_to = true; self.raw_open(&p); }
    fn raw_open(&mut self, p: &Path) { let x = self.thumb(p); if let Some(e) = &mut self.raw.ed { e.open(p); if let Some(x) = x { e.stand_in(x); } } }
    /// The chosen photos, at least the one in the editor.
    fn raw_chosen(&self) -> Vec<PathBuf> { let v: Vec<PathBuf> = self.shown.iter().map(|i| &self.files[*i].path).filter(|p| self.sel.contains(*p)).cloned().collect(); if v.len() > 1 { v } else { self.current().into_iter().collect() } }
    /// The program tells the editor how far the AI is, and gets one when the user wants it.
    fn raw_ai(&mut self) {
        self.same_ai(); let e = self.raw.ed.as_mut().unwrap(); if std::mem::take(&mut e.want_ai) { self.chat.setup = false; self.show_chat(true); }
    }
    pub fn raw_view(&mut self, ctx: &egui::Context) {
        if self.raw.ed.is_none() || self.shown.is_empty() { self.mode = Mode::Browse; return; } self.raw_ai();
        let free = self.dlg.is_none() && self.raw.dlg.is_none() && self.raw.made.is_none(); let n = self.shown.len();
        if free && !ctx.wants_keyboard_input() {
            let k = |k: Key| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, k)); if k(Key::ArrowRight) || k(Key::PageDown) { if self.cur + 1 < n { self.raw_go(self.cur + 1); } else { self.say(t("This is the last picture.")); } } if k(Key::ArrowLeft) || k(Key::PageUp) { if self.cur > 0 { self.raw_go(self.cur - 1); } else { self.say(t("This is the first picture.")); } }
            for (i, x) in [Key::Num0, Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5].into_iter().enumerate() { if k(x) { let v = self.raw_chosen(); self.rate_these(v, i as i8); } } if k(Key::F1) { self.dlg = Some(super::dialogs::Dialog::Help); }
            if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::A)) { self.sel = self.shown.iter().map(|i| self.files[*i].path.clone()).collect(); } if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::S)) { self.raw.dlg = Some(Box_::Together); }
        }
        egui::TopBottomPanel::top("raw-line").exact_height(38.0).show(ctx, |ui| ui.horizontal_centered(|ui| {
            if style::icon_sized(ui, ic::CARET_LEFT, t("Previous picture"), false, 28.0).clicked() && self.cur > 0 { self.raw_go(self.cur - 1); } if style::icon_sized(ui, ic::CARET_RIGHT, t("Next picture"), false, 28.0).clicked() && self.cur + 1 < n { self.raw_go(self.cur + 1); }
            let f = self.at(self.cur).cloned(); if let Some(f) = f { ui.label(style::bold(&f.name)); if let Some(s) = style::stars(ui, f.stars(), 18.0) { self.rate_these(vec![f.path.clone()], s); } } ui.label(RichText::new(format!("{} / {n}", self.cur + 1)).color(style::soft(ui)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { let v = self.raw_chosen(); if let Some((what, p)) = self.busy.clone() { if style::icon_sized(ui, ic::X, t("Stop"), false, 26.0).clicked() { p.stop.store(true, SeqCst); } let (a, b) = (p.done.load(SeqCst), p.all.load(SeqCst).max(1)); ui.add(egui::ProgressBar::new(a as f32 / b as f32).desired_width(220.0).text(format!("{what} {} / {b}", (a + 1).min(b)))); ctx.request_repaint_after(std::time::Duration::from_millis(200)); }
                else if v.len() > 1 { if ui.button(format!("{}  {} ({})", ic::COPY, t("Same settings for all chosen"), v.len())).on_hover_text("Ctrl+Shift+S").clicked() { self.raw.dlg = Some(Box_::Together); } if ui.button(format!("{}  {}", ic::MAGIC_WAND, t("Automatic for all"))).clicked() { self.raw_many(t("Automatic"), v, true, |d, s| auto::light(d.unwrap(), s)); } } else { ui.label(RichText::new(t("Ctrl or Shift and click below: choose several photos")).size(12.5).color(style::soft(ui))); } });
        }));
        if self.mode != Mode::Develop { return; }
        egui::TopBottomPanel::bottom("raw-film").exact_height(112.0).show(ctx, |ui| { ui.add_space(5.0); let old = (self.cur, self.current()); self.film(ui, 94.0, false); if self.mode == Mode::Full { self.mode = Mode::Develop; } if self.current() != old.1 { let m = ui.input(|i| i.modifiers); if m.command || m.shift { /* only the choice changes, the photo in the editor stays */ self.cur = old.0; } else { self.raw_go(self.cur); } } });
        let mut e = self.raw.ed.take().unwrap(); if !free { ctx.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Key { key: Key::Escape | Key::V, .. }) || self.dlg.is_some() || self.raw.dlg.is_some() || self.raw.made.is_some())); } let esc = ctx.input(|i| i.key_pressed(Key::Escape)); if !free && esc && self.dlg.is_none() { self.raw.dlg = None; self.raw.made = None; ctx.input_mut(|i| { i.consume_key(Modifiers::NONE, Key::Escape); }); }
        // with enough memory the next photo is opened already
        if self.busy.is_none() && crate::brain::memory() > 14.0 { let i = if self.full.dir < 0 { self.cur.checked_sub(1) } else { Some(self.cur + 1) }; if let Some(f) = i.and_then(|i| self.at(i)).filter(|f| crate::decode::is_raw(&f.path)) { let p = f.path.clone(); e.ahead(&p); } }
        e.show(ctx); for (s, bad) in std::mem::take(&mut e.notes) { if bad { self.fail(s); } else { self.say(s); } }
        if let Some((p, pic)) = e.small.take() { let x = ctx.load_texture("th", egui::ColorImage::from_rgba_unmultiplied([pic.w, pic.h], &pic.px), super::view::smooth()); self.thumbs.insert(p.clone(), (Some(x), self.frame)); self.views.forget(&p); if let Some(k) = self.file(&p).map(|f| f.key()) { let w = self.work.clone(); std::thread::spawn(move || if let Ok(j) = crate::save::jpeg(&pic, 88) { w.store.put_thumb(&crate::develop::edited::key(&p, &k), &j); }); } } for p in std::mem::take(&mut e.fresh) { self.views.forget(&p); }
        if std::mem::take(&mut e.want_export) { e.keep(); self.raw.dlg = Some(Box_::Export); } let leave = std::mem::take(&mut e.leave) && free; if self.cfg.raw.likes != e.likes { self.cfg.raw.likes = e.likes.clone(); } self.raw.ed = Some(e); if leave { self.leave_raw(); return; }
        self.raw_boxes(ctx);
    }
    fn raw_boxes(&mut self, ctx: &egui::Context) {
        if let Some((v, bad)) = self.raw.made.take() { let mut open = true; let mut end = false; egui::Window::new(style::bold(t("Finished")).size(18.0)).id("raw-made".into()).open(&mut open).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0)).show(ctx, |ui| { ui.set_width(430.0); ui.label(format!("{} {}", v.len(), t("photos written"))); if bad > 0 { ui.label(format!("{bad} {}", t("did not work"))); } if let Some(d) = v.first().and_then(|p| p.parent()) { ui.add(egui::Label::new(RichText::new(d.display().to_string()).size(13.0)).wrap()); } ui.add_space(8.0); ui.horizontal(|ui| { if style::primary(ui, t("Show the folder")).clicked() { if let Some(p) = v.first() { if let Err(e) = crate::sys::reveal(p) { self.fail(e); } } end = true; } if ui.button(t("Close")).clicked() { end = true; } }); }); if open && !end { self.raw.made = Some((v, bad)); } }
        let Some(b) = self.raw.dlg else { return }; let (mut open, mut stay) = (true, true); let title = match b { Box_::Export => t("Export"), Box_::Together => t("Same settings for all chosen") };
        egui::Area::new("raw-shade".into()).order(egui::Order::Middle).fixed_pos([0.0, 0.0]).show(ctx, |ui| { let r = ctx.screen_rect(); ui.allocate_response(r.size(), egui::Sense::click_and_drag()); ui.painter().rect_filled(r, 0.0, Color32::from_black_alpha(120)); });
        egui::Window::new(style::bold(title).size(18.0)).id("raw-box".into()).order(egui::Order::Foreground).open(&mut open).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0)).show(ctx, |ui| { ui.add_space(4.0); stay = match b { Box_::Export => self.raw_export(ui), Box_::Together => self.raw_together(ui) } });
        if !(open && stay) { self.raw.dlg = None; }
    }
    fn raw_together(&mut self, ui: &mut egui::Ui) -> bool {
        ui.set_width(430.0); let v = self.raw_chosen(); let mut stay = true; ui.label(if v.len() > 1 { format!("{} {}", v.len(), t("photos get the settings of the photo in the editor.")) } else { t("Choose several photos in the strip below first: Ctrl or Shift and click.").into() }); ui.add_space(6.0); ui.label(t("What is copied:")); let Some(e) = &mut self.raw.ed else { return false };
        for (i, n) in crate::develop::ui::groups().iter().enumerate() { ui.checkbox(&mut e.likes.groups[i], *n); } ui.horizontal(|ui| { if ui.button(t("All")).clicked() { e.likes.groups = [true; 9]; } if ui.button(t("Nothing")).clicked() { e.likes.groups = [false; 9]; } }); ui.add_space(8.0); let (s, g) = (e.set.clone(), e.likes.groups); let ok = v.len() > 1 && g.iter().any(|x| *x) && self.busy.is_none();
        ui.horizontal(|ui| { ui.add_enabled_ui(ok, |ui| if style::primary(ui, t("Give them all")).clicked() { let now = self.current(); let v = v.into_iter().filter(|p| Some(p) != now.as_ref()).collect(); self.raw_many(t("Settings pasted"), v, false, move |_, o| { let mut n = o.clone(); n.take(&s, &g); n }); stay = false; }); if ui.button(t("Cancel")).clicked() { stay = false; } }); stay
    }
    /// New settings for many photos in the background.
    fn raw_many(&mut self, what: &str, v: Vec<PathBuf>, measure: bool, f: impl Fn(Option<&mut Doc>, &Settings) -> Settings + Send + 'static) {
        if self.busy.is_some() || v.is_empty() { return; } self.keep_raw(); let pr = Arc::new(Progress::default()); pr.all.store(v.len(), SeqCst); self.busy = Some((what.into(), pr.clone())); let what = what.to_string();
        heavy(&self.work, move || { let (mut ok, mut bad) = (vec![], vec![]); for p in v { if pr.stop.load(SeqCst) { break; } let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<(), String> { let mut s = settings::load(&p).unwrap_or(Saved { app: "Pure Eye Studio".into(), now: 0, versions: vec![(String::new(), Settings::default())] }); let n = s.now; let mut d = if measure { Some(Doc::open(&p)?) } else { None }; s.versions[n].1 = f(d.as_mut(), &s.versions[n].1); settings::save(&p, &s) })).unwrap_or_else(|_| Err("stopped at an error".into())); match r { Ok(()) => ok.push(p), Err(e) => bad.push(format!("{}: {e}", p.file_name().unwrap_or_default().to_string_lossy())) } pr.done.fetch_add(1, SeqCst); } (ok, bad) },
            move |a, (ok, bad): (Vec<PathBuf>, Vec<String>)| { a.busy = None; for p in &ok { a.thumbs.remove(p); a.views.forget(p); } a.forget_wanted(); let now = a.raw.ed.as_ref().and_then(|e| e.path.clone()); if let Some(p) = now.filter(|p| ok.contains(p)) { if let (Some(s), Some(e)) = (settings::load(&p), a.raw.ed.as_mut()) { let s = s.versions[s.now].1.clone(); e.use_settings(s, &what); } } a.say(format!("{} {}", ok.len(), t("photos changed"))); for b in bad.into_iter().take(3) { a.fail(b); } });
    }
    fn raw_write(&mut self, v: Vec<PathBuf>) {
        if self.busy.is_some() || v.is_empty() { return; } self.keep_raw(); let o = self.cfg.raw.export.clone(); let pr = Arc::new(Progress::default()); pr.all.store(v.len(), SeqCst); self.busy = Some((t("Export").into(), pr.clone()));
        heavy(&self.work, move || { let (mut ok, mut bad) = (vec![], vec![]); for (i, p) in v.iter().enumerate() { if pr.stop.load(SeqCst) { break; } let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| write_one(p, &o, i, &|| pr.stop.load(SeqCst)))).unwrap_or_else(|_| Err("stopped at an error".into())); match r { Ok(p) => ok.push(p), Err(e) if e == "stopped" => break, Err(e) => bad.push(format!("{}: {e}", p.file_name().unwrap_or_default().to_string_lossy())) } pr.done.fetch_add(1, SeqCst); } (ok, bad) },
            |a, (ok, bad): (Vec<PathBuf>, Vec<String>)| { a.busy = None; let n = bad.len(); for b in bad.into_iter().take(3) { a.fail(b); } if !ok.is_empty() { a.raw.made = Some((ok, n)); } });
    }
    fn raw_export(&mut self, ui: &mut egui::Ui) -> bool {
        let l = self.raw_chosen(); let free = self.busy.is_none(); let o = &mut self.cfg.raw.export; ui.set_width(560.0); ui.label(if l.len() == 1 { l[0].file_name().unwrap_or_default().to_string_lossy().into_owned() } else { format!("{} {}", l.len(), t("photos")) }); ui.add_space(6.0);
        egui::Grid::new("ex").num_columns(2).spacing(vec2(16.0, 9.0)).show(ui, |ui| {
            ui.label(t("Kind")); ui.horizontal(|ui| for (k, n) in export::FORMATS { if ui.selectable_label(o.format == k, n).clicked() { o.format = k.into(); if k == "webp" { o.space = Space::Srgb; } } }); ui.end_row();
            if o.format == "jpg" || o.format == "webp" { ui.label(t("Quality")); let mut q = o.quality as f32; ui.horizontal(|ui| { ui.add(egui::Slider::new(&mut q, 40.0..=100.0).step_by(1.0)); }); o.quality = q as u8; ui.end_row(); }
            if o.format == "jpg" { ui.label(t("Largest file")); ui.horizontal(|ui| { let mut on = o.limit > 0; if ui.checkbox(&mut on, "").changed() { o.limit = if on { 2000 } else { 0 }; } if on { ui.add(egui::DragValue::new(&mut o.limit).range(50..=100_000).speed(20.0).suffix(" KB")); } else { ui.label(t("no limit")); } }); ui.end_row(); }
            ui.label(t("Long side")); ui.horizontal(|ui| { if ui.selectable_label(o.long == 0, t("Full size")).clicked() { o.long = 0; } for k in [4096usize, 2048, 1080] { if ui.selectable_label(o.long == k, k.to_string()).clicked() { o.long = k; } } if o.long > 0 { ui.add(egui::DragValue::new(&mut o.long).range(64..=30000).suffix(" px")); } }); ui.end_row();
            if o.format != "webp" { ui.label(t("Colour space")); ui.horizontal(|ui| for (k, n) in [(Space::Srgb, "sRGB"), (Space::P3, "Display P3"), (Space::Adobe, "Adobe RGB")] { ui.selectable_value(&mut o.space, k, n); }); ui.end_row(); }
            ui.label(t("Folder")); ui.horizontal(|ui| { let s = if o.folder.is_empty() { format!("{} \"Finished\"", t("beside the photo:")) } else { o.folder.clone() }; ui.add_sized([250.0, 24.0], egui::Label::new(s).truncate()); if ui.button(t("Choose")).clicked() { if let Some(p) = rfd::FileDialog::new().pick_folder() { o.folder = p.display().to_string(); } } if !o.folder.is_empty() && style::icon_sized(ui, ic::X, t("Beside the photo again"), false, 24.0).clicked() { o.folder.clear(); } }); ui.end_row();
            ui.label(t("File name")); ui.horizontal(|ui| { ui.add(egui::TextEdit::singleline(&mut o.name).desired_width(170.0)); ui.label(RichText::new("{name} {n} {date}").size(12.5).color(style::soft(ui))); }); ui.end_row();
            ui.label(t("Your name on it")); ui.horizontal(|ui| { ui.add(egui::TextEdit::singleline(&mut o.mark).hint_text("© ...").desired_width(150.0)); if ui.button(if o.logo.is_empty() { t("Logo") } else { t("Logo chosen") }).clicked() { if o.logo.is_empty() { if let Some(p) = rfd::FileDialog::new().add_filter("PNG", &["png", "webp", "svg", "jpg"]).pick_file() { o.logo = p.display().to_string(); } } else { o.logo.clear(); } } }); ui.end_row();
            if !o.mark.is_empty() || !o.logo.is_empty() { ui.label(t("Where")); ui.horizontal(|ui| { let n = [t("top left"), t("top"), t("top right"), t("left"), t("middle"), t("right"), t("bottom left"), t("bottom"), t("bottom right")]; egui::ComboBox::from_id_salt("place").selected_text(n[o.mark_place.min(8)]).show_ui(ui, |ui| for (i, x) in n.iter().enumerate() { ui.selectable_value(&mut o.mark_place, i, *x); }); ui.add(egui::DragValue::new(&mut o.mark_size).range(1.0..=15.0).speed(0.05).suffix(" %")); ui.add(egui::DragValue::new(&mut o.mark_strength).range(10.0..=100.0).suffix(" %")); }); ui.end_row(); }
            ui.label(""); ui.vertical(|ui| { if o.format == "jpg" { ui.checkbox(&mut o.info, t("Keep camera and date in the file")); } ui.checkbox(&mut o.crisp, t("A little sharper when made smaller")); }); ui.end_row();
        });
        ui.add_space(8.0); let mut stay = true; ui.horizontal(|ui| { ui.add_enabled_ui(free, |ui| if style::primary(ui, t("Export")).clicked() { stay = false; self.raw_write(l); }); if ui.button(t("Cancel")).clicked() { stay = false; } }); stay
    }
}
fn write_one(p: &Path, o: &export::Options, i: usize, stop: &dyn Fn() -> bool) -> Result<PathBuf, String> { let mut d = Doc::open(p)?; let s = settings::load(p).map(|s| s.versions[s.now].1.clone()).unwrap_or_default(); export::one(&mut d, &s, p, o, i, |_| !stop()) }
/// Work that needs a thread of its own with a large stack.
pub fn heavy<T: Send + 'static>(w: &Arc<work::Work>, f: impl FnOnce() -> T + Send + 'static, then: impl FnOnce(&mut App, T) + Send + 'static) { let w = w.clone(); std::thread::Builder::new().name("raw-many".into()).stack_size(16 << 20).spawn(move || { let r = f(); w.send(work::Msg::Call(Box::new(move |a: &mut App| then(a, r)))); }).expect("thread"); }

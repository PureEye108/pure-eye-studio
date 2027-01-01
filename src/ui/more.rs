//! More windows: first start, about, photos from a card, slide show as a web page, printing and others.
use super::{dialogs::{count, title}, style::{self, ic}, App};
use crate::{batch, decode, extra, lang::{self, t}, save, sys};
use eframe::egui::{self, vec2, RichText, ScrollArea};
use std::{path::{Path, PathBuf}, sync::atomic::Ordering::SeqCst};

pub enum More {
    Welcome, About, Import(Box<super::import::Card>), Mail(Vec<PathBuf>, usize), Show(Vec<PathBuf>), Pages(Vec<PathBuf>, bool, usize, u32), Wall(PathBuf), Drop(Vec<PathBuf>, PathBuf, Box<super::out::Out>), FolderName(PathBuf, String), FolderDelete(PathBuf), Print(Vec<PathBuf>), Reset,
    /// keywords of these files, and what is being typed
    Words(Vec<PathBuf>, String), Bird(Box<super::groups::Ask>), Deep(Box<super::deep::Deep>), DeepDone(Box<super::deep::Result_>), ForgetPeople, Check(Box<super::names::Check>), Life(Box<super::names::Life>), Sort(Box<super::names::Sort>), Level(Option<Result<crate::brain::Test, ()>>), AllNames(Vec<(u32, Vec<PathBuf>)>), /// simple and offline, or with AI?
    Kind, Quick, City(String, Vec<crate::place::Town>), Place(Box<super::places::Ask>), /// may names and errors be sent?
    Share, /// a message to the maker, with the last lines of the log
    Problem(String, bool, Option<Vec<String>>), /// what the user would like the program to do; his e-mail address if he wants an answer
    Wish(String, String), /// these photos back to the original: the photos, and the files with layers that stay
    Original(Vec<PathBuf>, Vec<String>), Cloud(Box<super::cloud::Up>),
}
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Paper { pub size: usize, pub each: usize, pub names: bool, pub margin: f32 }
impl Default for Paper { fn default() -> Self { Paper { size: 0, each: 1, names: false, margin: 8.0 } } }
/// Name, width and height in millimetres.
const PAPER: [(&str, f32, f32); 7] = [("A4", 210.0, 297.0), ("A3", 297.0, 420.0), ("A5", 148.0, 210.0), ("Letter", 215.9, 279.4), ("10 × 15", 102.0, 152.0), ("13 × 18", 127.0, 178.0), ("20 × 30", 203.0, 305.0)];

/// Cancel and the main button. True when the main button (or Enter) was pressed.
/// Enter belongs to the text here, so only the button sends.
fn wish_buttons(ui: &mut egui::Ui, ok: &str, on: bool, keep: &mut bool) -> bool { two(ui, ok, on, keep, false) }
pub fn buttons(ui: &mut egui::Ui, ok: &str, on: bool, keep: &mut bool) -> bool { two(ui, ok, on, keep, true) }
fn two(ui: &mut egui::Ui, ok: &str, on: bool, keep: &mut bool, by_key: bool) -> bool {
    ui.add_space(12.0); let enter = by_key && ui.input(|i| i.key_pressed(egui::Key::Enter)); let mut r = false;
    ui.allocate_ui_with_layout(vec2(ui.available_width(), 38.0), egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.add_enabled_ui(on, |ui| if style::primary(ui, ok).clicked() || (enter && on) { r = true; }); if ui.add(egui::Button::new(t("Cancel")).min_size(vec2(90.0, 36.0))).clicked() { *keep = false; } });
    if r { *keep = false; } r
}
fn logo(ui: &mut egui::Ui, size: f32) {
    let c = ui.ctx().clone(); let id = egui::Id::new("logo"); let tx: egui::TextureHandle = c.data(|d| d.get_temp(id)).unwrap_or_else(|| { let s = decode::open_bytes(if crate::store::VIEWER { &include_bytes!("../../assets/viewer.png")[..] } else { include_bytes!("../../assets/icon.png") }, "png", 0, false).unwrap(); let tx = super::view::texture(&c, &s.pic, super::view::smooth()); c.data_mut(|d| d.insert_temp(id, tx.clone())); tx }); ui.image((tx.id(), vec2(size, size)));
}
/// All languages in one list, with a field to search.
pub fn language_box(ui: &mut egui::Ui, now: &mut usize) {
    let id = egui::Id::new("language search"); let l = lang::LIST[(*now).min(lang::LIST.len() - 1)];
    egui::ComboBox::from_id_salt("languages").selected_text(format!("{}   {}", l[1], if l[1] == l[2] { "" } else { l[2] })).width(290.0).height(420.0).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show_ui(ui, |ui| {
        let mut q: String = ui.data(|d| d.get_temp(id)).unwrap_or_default(); if ui.add(egui::TextEdit::singleline(&mut q).hint_text(t("Search a language")).desired_width(f32::INFINITY)).changed() { ui.data_mut(|d| d.insert_temp(id, q.clone())); } let w = crate::know::plain(&q);
        for i in lang::there() { let l = lang::LIST[i]; if !w.is_empty() && !l.iter().any(|x| crate::know::plain(x).contains(&w) || x.to_lowercase().contains(&q.to_lowercase())) { continue; } if ui.selectable_label(i == *now, if l[1] == l[2] { l[1].to_string() } else { format!("{}  ·  {}", l[1], l[2]) }).clicked() { *now = i; ui.data_mut(|d| d.remove::<String>(id)); ui.close(); } }
    });
}
/// A web address that opens in the browser.
fn link(ui: &mut egui::Ui, i: &str, text: &str, url: &str) { if ui.add(egui::Button::new(RichText::new(format!("{i}   {text}")).color(ui.visuals().hyperlink_color)).frame(false)).on_hover_text(url).clicked() { let _ = sys::open(url.as_ref()); } }
pub const SITE: &str = "https://pureeye.art";

impl App {
    /// Changes the language of everything, also the letters that come first (Japanese and Chinese share signs).
    pub fn speak(&mut self, c: &egui::Context, n: usize) { self.cfg.lang = n; lang::set(n); style::fonts(c); self.groups.renew(); }
    /// With AI, or only the simple viewer.
    pub fn set_kind(&mut self, ai: bool) { self.cfg.kind_asked = true; self.cfg.ai_choice = true; self.cfg.simple = !ai; crate::store::set_simple(!ai); self.choose = Default::default(); if !ai { self.chat.hush(); if self.cards() { self.toggle_groups(); } } self.groups.renew(); }
    pub fn more_wide(m: &More) -> f32 { match m { More::Welcome => 520.0, More::Kind => 760.0, More::Quick => 760.0, More::City(..) => 520.0, More::Place(_) => 640.0, More::Share | More::Problem(..) | More::Wish(..) => 600.0, More::About => 620.0, More::Import(_) => 800.0, More::Drop(..) => 620.0, More::Bird(_) | More::Deep(_) => 700.0, More::DeepDone(_) => 860.0, More::Check(_) => 1180.0, More::Life(_) => 860.0, More::Sort(_) | More::Level(_) => 640.0, _ => 500.0 } }
    pub fn more(&mut self, ui: &mut egui::Ui, d: &mut More, high: f32) -> bool {
        let mut keep = true;
        match d {
            More::Welcome => {
                let high = high + 60.0; ui.set_max_height(high); ScrollArea::vertical().max_height((high - 60.0).max(140.0)).auto_shrink([false, true]).show(ui, |ui| ui.vertical_centered(|ui| {
                    let tall = high > 480.0; ui.add_space(4.0); if tall { logo(ui, 80.0); ui.label(style::bold(crate::store::NAME).size(24.0)); ui.add_space(6.0); }
                    ui.label(RichText::new(format!("{}   Choose your language   ·   Chọn ngôn ngữ", ic::TRANSLATE)).size(16.0)); ui.add_space(8.0);
                    let mut pick = |ui: &mut egui::Ui, i: usize, big: bool| { let on = self.cfg.lang == i; let s = if big { vec2(200.0, 58.0) } else { vec2(126.0, 34.0) }; let x = style::bold(lang::LIST[i][1]).size(if big { 19.0 } else { 14.0 }); let b = if on { egui::Button::new(x.color(egui::Color32::WHITE)).fill(style::accent(ui)) } else { egui::Button::new(x) }; if ui.add_sized(s, b).clicked() { self.speak(ui.ctx(), i); } };
                    ui.horizontal(|ui| { ui.add_space((ui.available_width() - 408.0) / 2.0); pick(ui, 1, true); pick(ui, 0, true); });
                    let _ = &mut pick; ui.add_space(6.0); let mut n = self.cfg.lang; ui.horizontal(|ui| { ui.add_space((ui.available_width() - 300.0) / 2.0); language_box(ui, &mut n); }); if n != self.cfg.lang { self.speak(ui.ctx(), n); } if lang::auto() { ui.label(RichText::new(t("Translated by a computer, not checked by a person. English is shown where a text is missing.")).small().weak()); }
                    ui.add_space(12.0); ui.label(RichText::new(format!("{}   {}", ic::TEXT_AA, t("Size of text and icons"))).size(16.0)); ui.add_space(4.0);
                    let mut new = None;
                    ui.horizontal(|ui| { ui.add_space((ui.available_width() - 440.0) / 2.0); for (i, k) in [1usize, 3, 4, 5].into_iter().enumerate() {
                        let (n, x) = style::sizes()[k]; let on = (self.cfg.scale - x).abs() < 0.03; let (r, e) = ui.allocate_exact_size(vec2(104.0, 70.0), egui::Sense::click()); let v = ui.visuals(); let col = if on { egui::Color32::WHITE } else { v.text_color() };
                        ui.painter().rect_filled(r, 8.0, if on { style::accent(ui) } else if e.hovered() { v.widgets.hovered.bg_fill } else { v.widgets.inactive.weak_bg_fill }); ui.painter().text(r.center_top() + vec2(0.0, 28.0), egui::Align2::CENTER_CENTER, "A", egui::FontId::new(17.0 + i as f32 * 7.0, egui::FontFamily::Name("bold".into())), col); ui.painter().text(r.center_bottom() - vec2(0.0, 12.0), egui::Align2::CENTER_CENTER, n, egui::FontId::proportional(12.5), col);
                        e.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, on, n)); if e.clicked() { new = Some(x); }
                    } });
                    if let Some(x) = new { self.cfg.scale = x; style::apply(ui.ctx(), self.cfg.theme, x); }
                    ui.add_space(8.0); ui.label(RichText::new(t("You can change both later in the settings.")).weak()); ui.add_space(6.0);
                }));
                ui.vertical_centered(|ui| {
                    if ui.add_sized(vec2(200.0, 42.0), egui::Button::new(style::bold(t("Start")).color(egui::Color32::WHITE)).fill(style::accent(ui))).clicked() || ui.input(|i| i.key_pressed(egui::Key::Enter)) { keep = false; }
                    ui.add_space(4.0);
                });
                if !keep || ui.input(|i| i.key_pressed(egui::Key::Escape)) { self.cfg.asked = true; self.cfg.picked = true; if crate::store::VIEWER { if crate::link::able() { for d in [false, true] { if !crate::link::there(d) { let _ = crate::link::set(d, true); } } } } else if !crate::brain::there() && !crate::brain::joining() { self.set_kind(false); } else if !self.cfg.kind_asked { self.dlg = Some(super::dialogs::Dialog::More(More::Kind)); } ui.ctx().request_repaint_after(std::time::Duration::from_millis(2100)); }
            }
            More::City(q, h) => return self.new_city(ui, q, h),
            More::Place(k) => return self.place_window(ui, k, high),
            More::Kind => {
                title(ui, t("Shall the program use AI?")); let there = crate::brain::there() || crate::brain::joining(); let mut said = None; let w = (ui.available_width() - 14.0) / 2.0; let (mem, card) = (crate::brain::memory(), crate::brain::card()); let strong = mem >= 15.0 || mem >= 7.5 && card.as_ref().is_some_and(|c| c.2 >= 3500);
                ui.horizontal_top(|ui| { ui.label(ic::WARNING); ui.add(egui::Label::new(style::bold(t("AI needs a more powerful computer: best 16 GB of memory and a graphics card with 4 GB or more. On a weaker computer it is slow."))).wrap()); }); ui.horizontal_top(|ui| { ui.label(ic::CPU); ui.add(egui::Label::new(format!("{} {:.0} GB{}.  {}", t("This computer:"), mem.ceil(), card.as_ref().map(|c| format!(", {}", c.1)).unwrap_or_default(), if strong { t("It is strong enough for AI.") } else { t("Better without AI.") })).wrap()); }); ui.add_space(8.0);
                ScrollArea::vertical().max_height((high - 90.0).max(160.0)).auto_shrink([false, true]).show(ui, |ui| { ui.horizontal_top(|ui| for (ai, i, n, l) in [(false, ic::FEATHER, t("Without AI: fast on every computer"), [t("Look at photos and videos, stars, compare, choose, edit RAW, convert"), t("Photo map, city folders and films with music"), t("No bird names, simpler masks. It never goes to the internet.")]), (true, ic::ROBOT, t("With AI"), [t("Everything of the other one, and better masks and blur"), t("Names of birds and animals, and a guess of the city"), t("An AI helper you can ask. News and search use the internet.")])] {
                    ui.vertical(|ui| { ui.set_width(w); egui::Frame::new().fill(ui.visuals().widgets.inactive.weak_bg_fill).corner_radius(12).inner_margin(16).show(ui, |ui| { ui.set_width(w - 32.0); ui.set_min_height(270.0); ui.vertical_centered(|ui| { ui.label(RichText::new(i).size(42.0).color(ui.visuals().hyperlink_color)); ui.label(style::bold(n).size(19.0)); }); ui.add_space(6.0); for x in l { ui.horizontal_top(|ui| { ui.label(ic::CHECK); ui.add(egui::Label::new(x).wrap()); }); } ui.add_space(10.0);
                        ui.vertical_centered(|ui| if ai && !there { ui.add(egui::Label::new(RichText::new(t("This is the small download without AI. The full program with AI is on the web page.")).small().weak()).wrap()); if ui.button(format!("{}  {}", ic::GLOBE, t("Open the web page"))).clicked() { let _ = sys::open("https://github.com/PureEye108/pure-eye-studio/releases/latest".as_ref()); } } else if { if ai == strong { ui.label(RichText::new(format!("{} {}", ic::THUMBS_UP, t("Recommended for this computer"))).strong()); } style::primary(ui, if ai { t("Turn AI on") } else { t("Leave AI off") }).clicked() } { said = Some(ai); }); }); });
                }); });
                if crate::link::able() { let id = egui::Id::new("links"); let mut l = ui.data(|d| d.get_temp::<[bool; 2]>(id)).unwrap_or([true, true]); ui.add_space(8.0); ui.horizontal_wrapped(|ui| { ui.label(style::bold(t("Find the program again:"))); ui.checkbox(&mut l[0], t("Start menu and Windows search")); ui.checkbox(&mut l[1], t("Icon on the desktop")); }); ui.data_mut(|d| d.insert_temp(id, l)); if let Some(_) = said { for (i, on) in l.into_iter().enumerate() { if on && !crate::link::there(i == 1) { if let Err(e) = crate::link::set(i == 1, true) { crate::store::log(&format!("shortcut: {e}")); } } } } ui.label(RichText::new(t("For the taskbar: right click the icon of the running program there, then “Pin to taskbar”.")).small().weak()); }
                ui.add_space(8.0); ui.label(RichText::new(t("You can change this at any time in the settings.")).weak());
                if said.is_none() && ui.input(|i| i.key_pressed(egui::Key::Escape)) { self.cfg.ai_choice = true; keep = false; }
                if let Some(ai) = said { self.set_kind(ai); keep = false; if ai && !self.cfg.level_asked { self.dlg = Some(super::dialogs::Dialog::More(More::Level(None))); } }
            }
            More::Quick => {
                title(ui, t("Quick start")); let w = ui.available_width();
                ScrollArea::vertical().max_height((high - 100.0).max(180.0)).auto_shrink([false, true]).show(ui, |ui| { ui.label(RichText::new(t("Your photos go from left to right through these five steps, at the top of the window:")).weak()); ui.add_space(6.0);
                    for (i, (g, n, s)) in [(ic::IMAGES, t("Photos"), t("Open a folder or import from the camera. Click a photo twice to see it large. Videos play here too.")), (ic::CHECKS, t("Choose"), t("Finds birds, animals and people, puts similar photos into folders and shows the sharpest. Give stars to the good ones.")), (ic::SLIDERS_HORIZONTAL, t("Develop RAW"), t("Light and colour. Start with a look at the left: birds, people, landscapes, 50 film styles.")), (ic::STACK, t("Detail editing"), t("Layers, brushes, repairs, text.")), (ic::MAP_TRIFOLD, t("Map"), t("All photos with a place on the world map. Turn the wheel to come closer."))].into_iter().enumerate() {
                        egui::Frame::new().fill(ui.visuals().faint_bg_color).corner_radius(9).inner_margin(egui::Margin::symmetric(12, 7)).show(ui, |ui| { ui.set_width(w - 40.0); ui.horizontal(|ui| { ui.label(RichText::new(g).size(26.0).color(ui.visuals().hyperlink_color)); ui.vertical(|ui| { ui.label(style::bold(format!("{}  {n}", i + 1)).size(15.0)); ui.add(egui::Label::new(s).wrap()); }); }); }); }
                    ui.add_space(8.0); ui.label(style::bold(t("The most useful keys")).size(16.0)); ui.add_space(2.0);
                    let l: [(&str, &str); 12] = [("← →", t("Next and previous photo")), ("1 – 5   0", t("Give stars, remove stars")), ("Enter", t("Large and back")), ("X", t("Rejected")), ("F3", t("Choose")), ("E", t("Develop RAW")), ("F4", t("Detail editing")), ("M", t("Map")), ("C", t("Compare")), ("N", t("Name of the bird or animal")), (t("Space"), t("Video: play or pause")), ("F1", t("All keys"))];
                    ui.columns(2, |c| for (i, (k, n)) in l.iter().enumerate() { let ui = &mut c[i / 6]; ui.horizontal(|ui| { let (r, _) = ui.allocate_exact_size(vec2(86.0, 24.0), egui::Sense::hover()); ui.painter().rect_filled(r.shrink(1.0), 5.0, ui.visuals().widgets.inactive.weak_bg_fill); ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, k, egui::FontId::new(13.0, egui::FontFamily::Name("bold".into())), ui.visuals().text_color()); ui.add(egui::Label::new(*n).truncate()); }); });
                });
                ui.add_space(8.0); ui.horizontal(|ui| { if style::primary(ui, t("Start")).clicked() || ui.input(|i| i.key_pressed(egui::Key::Enter)) { keep = false; } if ui.add(egui::Button::new(t("All keys")).min_size(vec2(100.0, 34.0))).clicked() { self.dlg = Some(super::dialogs::Dialog::Help); keep = false; } ui.checkbox(&mut self.cfg.guide_again, t("Show this at every start")); });
            }
            More::Share => {
                title(ui, t("Will you help to make the names better?")); ui.add(egui::Label::new(t("When you correct a bird name, the program can send it to the maker. With many corrections the AI learns to name birds better, for everybody.")).wrap()); ui.add_space(6.0);
                for (i, s) in [(ic::CHECK, t("Sent: the small cut-out picture of the bird, the wrong and the right name, country and month.")), (ic::CHECK, t("When the program has an error: the error text, without file names.")), (ic::PROHIBIT, t("Never sent: whole photos, file names, folder names, GPS places, your name.")), (ic::INFO, t("The pictures are used only to train and check this free program. They are not shown in public. You can stop at any time in the settings and have everything deleted."))] { ui.horizontal_top(|ui| { ui.label(i); ui.add(egui::Label::new(s).wrap()); }); ui.add_space(2.0); }
                if ui.link(t("Read more about this")).clicked() { let _ = sys::open(format!("{}/privacy", crate::report::SITE).as_ref()); } ui.add_space(12.0); let mut said = None;
                ui.horizontal(|ui| { if style::primary(ui, t("Yes, I help")).clicked() { said = Some(true); } if ui.add(egui::Button::new(t("No, thank you")).min_size(vec2(130.0, 36.0))).clicked() { said = Some(false); } });
                if let Some(y) = said { let r = &mut self.cfg.report; r.asked = true; r.names = y; r.errors = y; if y { r.number(); } keep = false; if !self.cfg.ai_shown { self.cfg.ai_shown = true; if !self.chat.open { self.toggle_chat(); } } }
            }
            More::Problem(s, lines, l) => {
                title(ui, t("Report a problem")); ui.label(t("What did not work? English or Vietnamese is best. If you want an answer, write your e-mail address too.")); ui.add_space(4.0); ui.add(egui::TextEdit::multiline(s).desired_rows(6).desired_width(f32::INFINITY));
                ui.checkbox(lines, t("Also send the error log and the kind of computer. No photos, no file names.")); let l = l.get_or_insert_with(crate::report::log_text); if *lines { ScrollArea::vertical().max_height(150.0).auto_shrink([false, true]).show(ui, |ui| ui.add(egui::Label::new(RichText::new(if l.is_empty() { "-".into() } else { l.join("\n") }).monospace().small().weak()).wrap())); }
                ui.add_space(4.0); if ui.button(format!("{}  {}", ic::FILE_TEXT, t("Save as a text file"))).on_hover_text(t("For sending it yourself, for example with WhatsApp")).clicked() { if let Some(p) = rfd::FileDialog::new().set_file_name("Pure Eye Studio report.txt").add_filter("Text", &["txt"]).save_file() { let x = crate::report::as_file(s, if *lines { l } else { &[] }); match std::fs::write(&p, x) { Ok(()) => { let q = p.display().to_string(); self.say(format!("{} {q}", t("Saved:"))); } Err(e) => self.fail(e.to_string()) } } }
                if buttons(ui, t("Send"), !s.trim().is_empty(), &mut keep) { self.cfg.report.number(); let (id, s, b) = (self.cfg.report.id.clone(), s.clone(), if *lines { l.clone() } else { vec![] }); self.work.later(move || crate::report::message(&id, &s, &b), |a, r| match r { Ok(()) => a.say(t("Thank you, your message was sent.")), Err(e) => a.fail(format!("{} {e}", t("The message could not be sent."))) }); }
            }
            More::Wish(s, m) => {
                title(ui, t("What should the program do next?")); ui.add(egui::Label::new(t("A new function, a better way to do something, or a thing that bothers you. Your wishes help to decide what comes in the next version.")).wrap()); ui.add_space(6.0);
                let e = ui.add(egui::TextEdit::multiline(s).desired_rows(6).desired_width(f32::INFINITY).hint_text(t("Your wish, in any language"))); if ui.memory(|m| m.focused().is_none()) { e.request_focus(); } ui.add_space(6.0); ui.label(t("E-mail, if you would like an answer (you can leave it empty)")); ui.add(egui::TextEdit::singleline(m).desired_width(f32::INFINITY));
                ui.add_space(4.0); ui.label(RichText::new(t("Sent: what you write here, the version of the program and the kind of system. Nothing else.")).small().weak());
                if s.chars().count() > 2500 { *s = s.chars().take(2500).collect(); }
                if wish_buttons(ui, t("Send my wish"), s.trim().chars().count() >= 5, &mut keep) { self.cfg.report.number(); let (id, x) = (self.cfg.report.id.clone(), format!("WISH: {}{}", s.trim(), if m.trim().is_empty() { String::new() } else { format!("\n\nE-mail: {}", m.trim().chars().take(120).collect::<String>()) })); let (s, m) = (s.clone(), m.clone());
                    self.work.later(move || crate::report::message(&id, &x, &[]), |a, r| match r { Ok(()) => a.say(t("Thank you. Your wish has arrived.")), Err(e) => { crate::store::log(&format!("wish: {e}")); a.fail(t("The wish could not be sent. Your text is still there; please try again later.")); if a.dlg.is_none() { a.dlg = Some(super::dialogs::Dialog::More(More::Wish(s, m))); } } }); }
            }
            More::About => {
                let mut wish = false; ScrollArea::vertical().max_height((high - 60.0).max(200.0)).auto_shrink([false, true]).show(ui, |ui| {
                    ui.horizontal(|ui| { logo(ui, 84.0); ui.add_space(8.0); ui.vertical(|ui| { ui.label(style::bold(crate::store::NAME).size(24.0)); ui.label(format!("{} {}", t("Version"), env!("CARGO_PKG_VERSION"))); ui.label(t("Free, not for selling. It names birds without the internet.")); }); });
                    ui.add_space(8.0); ui.add(egui::Label::new(if crate::store::VIEWER { t("A small, quick viewer for photos, RAW files and videos. It names birds without the internet. For developing RAW files and editing details take its big sister, Pure Eye Studio.") } else { t("A quick photo viewer and RAW editor in five steps: look, choose the sharp ones, develop, edit details with layers, and see them on the map. With names of birds, noise removal and an AI helper on your own computer.") }).wrap());
                    ui.add_space(6.0); ui.horizontal_wrapped(|ui| { if crate::update::kind().is_some() && ui.button(format!("{}  {}", ic::ARROWS_CLOCKWISE, t("Look for a new version"))).clicked() { self.look_new(); } if ui.button(format!("{}  {}", ic::LIGHTBULB, t("Send a wish"))).clicked() { wish = true; } });
                    ui.separator(); ui.label(style::bold(t("Who made it")).size(16.0));
                    ui.label(style::bold("Phùng Quang Hưng")); ui.label(t("Wildlife and documentary photographer in Da Nang, Vietnam")); ui.add_space(4.0);
                    link(ui, ic::GLOBE, "pureeye.art", SITE); link(ui, ic::WHATSAPP_LOGO, "+84 948 546 920 (WhatsApp)", "https://wa.me/84948546920"); link(ui, ic::GITHUB_LOGO, "github.com/PureEye108/pure-eye-studio", "https://github.com/PureEye108/pure-eye-studio"); link(ui, ic::MUSIC_NOTES, "pureeye.bandcamp.com", "https://pureeye.bandcamp.com/");
                    ui.separator(); ui.label(style::bold(t("The program")).size(16.0));
                    ui.add(egui::Label::new(t("Noise removal: Okeinla 1.2 (GPL-3.0), TreeNet of RawForge (MIT). The bird models: BirdTrace (CC BY-NC 4.0, only for programs that earn no money), OSEA (GPL-3.0), BioCLIP 2.5 (MIT), YOLOX (Apache-2.0). Names: AviList 2026. Places and months: GBIF. Example photos: iNaturalist, the photographers are named under every photo.")).wrap()); ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new(format!("{} LibRaw, libjpeg-turbo, egui, resvg, jxl-oxide, heifer, moxcms, SQLite, tract, ONNX Runtime, DirectML, YOLOX, Be Vietnam Pro, Phosphor Icons", t("Made with:"))).small().weak()).wrap());
                    ui.horizontal_wrapped(|ui| { ui.label(RichText::new(format!("{}: {}", t("Settings and saved thumbnails"), crate::store::data_dir().display())).small().weak()); if ui.small_button(t("Open")).clicked() { let _ = sys::open(crate::store::data_dir().as_os_str()); } });
                });
                ui.add_space(8.0); if ui.button(t("Close")).clicked() || ui.input(|i| i.key_pressed(egui::Key::Enter)) { keep = false; } if wish { *d = More::Wish(String::new(), String::new()); }
            }
            More::Import(c) => self.import_window(ui, c, high, &mut keep),
            More::Mail(v, side) => {
                title(ui, t("Small copies for e-mail")); ui.label(count(v)); ui.horizontal(|ui| { ui.label(t("Long side")); for s in [1024, 1600, 2048, 3000] { ui.selectable_value(side, s, format!("{s} px")); } });
                ui.add(egui::Label::new(RichText::new(t("The app makes small JPEG copies, opens their folder and a new e-mail. Drag the pictures from the folder into the e-mail or a chat.")).weak()).wrap());
                if buttons(ui, t("Create"), !v.is_empty(), &mut keep) { let (v, s) = (std::mem::take(v), *side); let d = std::env::temp_dir().join(format!("pure-eye-studio-mail-{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0))); let q = d.clone(); self.long(t("Small copies for e-mail"), move |p| extra::small_copies(&v, s, &d, p), move |a, r| match r { Ok(n) => { a.say(format!("{}: {}", t("Saved"), style::bytes(n))); let _ = sys::open("mailto:".as_ref()); if let Err(e) = sys::open(q.as_os_str()) { a.fail(e); } } Err(e) => a.fail(e) }); }
            }
            More::Show(v) => {
                title(ui, t("Slide show as a file")); ui.label(count(v)); let o = &mut self.cfg.show;
                egui::Grid::new("shw").num_columns(2).spacing([16.0, 9.0]).show(ui, |ui| { ui.label(t("Title")); ui.add(egui::TextEdit::singleline(&mut o.title)); ui.end_row(); ui.label(t("Seconds for each picture")); ui.add(egui::Slider::new(&mut o.secs, 1.0..=60.0).logarithmic(true)); ui.end_row(); ui.label(t("Size")); ui.horizontal(|ui| for (s, n) in [(1280, "HD"), (1920, "Full HD"), (2560, "2K"), (3840, "4K")] { ui.selectable_value(&mut o.side, s, n); }); ui.end_row(); });
                ui.checkbox(&mut o.names, t("Show names")); ui.checkbox(&mut o.again, t("Start again after the last picture")); ui.checkbox(&mut o.walk, t("Slow walk through the picture"));
                let m = self.cfg.music.len(); ui.label(if m > 0 { format!("{}: {m}", t("Music")) } else { format!("{}: –   ({})", t("Music"), t("Slide show settings")) });
                ui.add(egui::Label::new(RichText::new(t("The result is one file that plays in every web browser, on a computer or phone, also without the internet.")).weak()).wrap());
                if buttons(ui, t("Create"), !v.is_empty(), &mut keep) { let (v, o, m) = (std::mem::take(v), self.cfg.show.clone(), self.cfg.music.clone()); let n = if o.title.trim().is_empty() { t("Slide show").to_string() } else { batch::new_name(&o.title, Path::new("a"), 1, &Default::default()) }; let to = save::free_name(&v[0].with_file_name(format!("{n}.html"))); self.long(t("Slide show as a file"), move |p| extra::web_show(&v, &m, &o, &to, p).map(|_| to), |a, r| match r { Ok(p) => { a.say(format!("{}: {}", t("Saved"), p.display())); let _ = sys::open(p.as_os_str()); } Err(e) => a.fail(e) }); }
            }
            More::Pages(v, gif, side, ms) => {
                title(ui, t("One file from many pictures")); ui.label(count(v)); ui.horizontal(|ui| { ui.selectable_value(gif, true, t("Moving GIF")); ui.selectable_value(gif, false, t("TIFF with pages")); });
                if *gif { *side = (*side).min(1920); } ui.horizontal(|ui| { ui.label(t("Long side")); ui.add(egui::DragValue::new(side).range(64..=if *gif { 1920 } else { 12000 }).suffix(" px")); if *gif { ui.label(t("Time for each picture")); let mut s = *ms as f32 / 1000.0; ui.add(egui::DragValue::new(&mut s).range(0.02..=10.0).speed(0.02).max_decimals(2).suffix(" s")); *ms = (s * 1000.0).round() as u32; } });
                if v.len() < 2 { ui.label(RichText::new(t("Select more than one picture first.")).weak()); }
                if buttons(ui, t("Create"), v.len() > 1, &mut keep) { let (v, g, s, m) = (std::mem::take(v), *gif, *side, *ms); let to = save::free_name(&v[0].with_file_name(format!("{}.{}", t("Pictures"), if g { "gif" } else { "tif" }))); self.long(t("One file from many pictures"), move |p| -> Result<PathBuf, String> { let d = if g { extra::make_gif(&v, s, m, p) } else { extra::make_tiff(&v, s, p) }?; std::fs::write(&to, d).map_err(|e| e.to_string())?; Ok(to) }, |a, r| a.made(r)); }
            }
            More::Wall(p) => {
                title(ui, t("Desktop background")); ui.label(count(std::slice::from_ref(p))); ui.horizontal(|ui| for (i, n) in [t("Fill"), t("Whole picture"), t("Stretch"), t("Middle"), t("Tiles")].into_iter().enumerate() { ui.selectable_value(&mut self.cfg.wall_how, i as u8, n); });
                if ui.button(t("Remove the present background picture")).clicked() { keep = false; if let Err(e) = sys::wallpaper(None, 0) { self.fail(e); } }
                if buttons(ui, t("Use as desktop background"), true, &mut keep) { self.set_wallpaper(p.clone()); }
            }
            More::Drop(v, d, o) => {
                title(ui, &count(v)); if o.sets.is_empty() { o.sets = super::out::sets_of(v); o.to = Some(d.clone()); } let s = std::mem::take(&mut o.sets); egui::ScrollArea::vertical().max_height((high - 110.0).max(120.0)).auto_shrink([false, true]).show(ui, |ui| self.out_box(ui, o, &s, v, true)); o.sets = s; ui.add_space(12.0); let mut go = None;
                ui.horizontal(|ui| { ui.add_enabled_ui(!o.busy(), |ui| { if style::primary(ui, t("Move")).clicked() { go = Some(true); } if ui.add(egui::Button::new(t("Copy")).min_size(vec2(110.0, 36.0))).clicked() { go = Some(false); } }); if ui.add(egui::Button::new(t("Cancel")).min_size(vec2(90.0, 36.0))).clicked() { keep = false; } });
                if let Some(mv) = go { let plan = self.out_plan(o, d, o.sets.len()); let by = (!self.cfg.out_order.is_empty()).then(|| (std::mem::take(&mut o.sets), plan)); self.send_by(std::mem::take(v), d.clone(), mv, by); keep = false; }
            }
            More::FolderName(p, n) => {
                title(ui, t("Rename the folder")); let e = ui.add(egui::TextEdit::singleline(n).desired_width(f32::INFINITY)); if !e.has_focus() && !ui.input(|i| i.key_pressed(egui::Key::Enter)) { e.request_focus(); }
                let ok = !n.trim().is_empty() && !n.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']);
                if buttons(ui, t("Rename"), ok, &mut keep) { let to = p.with_file_name(n.trim()); if to != *p { if to.exists() && to.to_string_lossy().to_lowercase() != p.to_string_lossy().to_lowercase() { self.fail(t("Marked names are used twice or exist already.")); } else { self.folder_to(p.clone(), to, None); } } }
            }
            More::Original(v, kept) => { ui.set_max_width(480.0); crate::develop::ui::back_text(ui, kept); ui.add_space(4.0); ui.label(style::bold(super::dialogs::count(v))); if buttons(ui, t("Back to original"), true, &mut keep) { self.raw_original(std::mem::take(v)); } }
            More::Cloud(d) => self.cloud_window(ui, d, high, &mut keep),
            More::FolderDelete(p) => {
                title(ui, t("Delete the folder?")); ui.add(egui::Label::new(style::bold(p.display().to_string())).wrap()); ui.label(RichText::new(t("The folder goes to the recycle bin with everything in it.")).weak());
                if buttons(ui, t("Delete"), true, &mut keep) { let (p, q) = (p.clone(), p.clone()); self.work.later(move || trash::delete(&p).map_err(|e| e.to_string()), move |a, r| match r { Ok(()) => { a.say(format!("{}: {}", t("Moved to the recycle bin"), q.file_name().unwrap_or_default().to_string_lossy())); a.cfg.favs.retain(|x| !x.starts_with(&q)); a.cfg.history.retain(|x| !x.starts_with(&q)); a.covers.remove(&q); if let Some(u) = q.parent().map(|u| u.to_path_buf()) { a.tree.remove(&u); a.need_tree(&u); if a.dir.as_ref().is_some_and(|d| d.starts_with(&q)) { a.go(u); } } } Err(e) => a.fail(format!("{} {e}", t("Could not delete."))) }); }
            }
            More::Print(v) => {
                if v.is_empty() { return false; } title(ui, t("Print")); ui.label(count(v)); let o = &mut self.cfg.paper;
                egui::Grid::new("prn").num_columns(2).spacing([16.0, 9.0]).show(ui, |ui| { ui.label(t("Paper")); egui::ComboBox::from_id_salt("pap").width(200.0).selected_text(PAPER[o.size.min(PAPER.len() - 1)].0).show_ui(ui, |ui| for (i, p) in PAPER.iter().enumerate() { ui.selectable_value(&mut o.size, i, format!("{}   ({:.0} × {:.0} mm)", p.0, p.1, p.2)); }); ui.end_row(); ui.label(t("Pictures on a page")); ui.horizontal(|ui| for n in [1, 2, 4, 6, 9, 12] { ui.selectable_value(&mut o.each, n, n.to_string()); }); ui.end_row(); ui.label(t("Margin")); ui.add(egui::Slider::new(&mut o.margin, 0.0..=30.0).suffix(" mm").fixed_decimals(0)); ui.end_row(); });
                if o.each > 1 { ui.checkbox(&mut o.names, t("File names")); } let n = v.len().div_ceil(o.each.max(1)); ui.label(format!("{}: {n}", t("Pages")));
                ui.add(egui::Label::new(RichText::new(t("The app makes a PDF and opens it. Print it from there.")).weak()).wrap());
                if buttons(ui, t("Print"), true, &mut keep) { let (v, o) = (std::mem::take(v), self.cfg.paper.clone()); self.long(t("Print"), move |p| -> Result<PathBuf, String> { let d = pages(&v, &o, p)?; let f = std::env::temp_dir().join("pure-eye-studio-print.pdf"); std::fs::write(&f, d).map_err(|e| e.to_string())?; Ok(f) }, |a, r| if let Err(e) = r.and_then(|f| sys::open(f.as_os_str())) { a.fail(e) }); }
            }
            More::Words(v, new) => {
                title(ui, t("Keywords")); let one = v.len() == 1;
                ui.horizontal(|ui| { if one { if let Some(x) = self.thumb(&v[0]) { let s = x.size_vec2(); let k = (150.0 / s.x).min(104.0 / s.y); ui.image((x.id(), s * k)); } } ui.vertical(|ui| { ui.add(egui::Label::new(style::bold(count(v))).truncate()); if one { ui.label(RichText::new(format!("{} / {}", self.shown.iter().position(|i| self.files[*i].path == v[0]).map(|i| i + 1).unwrap_or(0), self.shown.len())).weak()); } }); });
                ui.add_space(4.0); let id = egui::Id::new("word-field"); let (enter, tab) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.modifiers.command));
                let e = ui.add(egui::TextEdit::singleline(new).id(id).hint_text(t("Write a word, then Enter. Several: with commas.")).desired_width(f32::INFINITY).margin(egui::Margin::symmetric(10, 8)));
                let (mut add, mut drop, mut step): (Vec<String>, Vec<String>, isize) = (vec![], vec![], 0);
                if enter && !tab { if new.trim().is_empty() { if one { step = 1; } else { keep = false; } } else { add = new.split(',').map(|w| w.trim().trim_start_matches('#').trim().to_string()).filter(|w| !w.is_empty()).collect(); new.clear(); } }
                if !e.has_focus() || enter { e.request_focus(); }
                // what the files have now
                let mut have: Vec<(String, usize)> = vec![]; for p in v.iter() { if let Some(i) = self.file(p).and_then(|f| f.info.as_ref()) { for w in &i.words { match have.iter_mut().find(|x| x.0 == *w) { Some(x) => x.1 += 1, None => have.push((w.clone(), 1)) } } } }
                ui.add_space(4.0); ui.horizontal_wrapped(|ui| { if have.is_empty() { ui.label(RichText::new(t("No keywords yet")).weak()); } for (w, n) in &have { let s = if one { format!("#{w}  {}", ic::X) } else { format!("#{w} ({n})  {}", ic::X) }; let b = ui.add(egui::Button::new(style::bold(s).color(egui::Color32::WHITE)).fill(style::accent(ui))).on_hover_text(t("Click to take it away")); if b.clicked() { drop.push(w.clone()); } b.context_menu(|ui| { if ui.button(format!("{}  {} “{w}”", ic::COPY, t("Copy"))).clicked() { ui.ctx().copy_text(w.clone()); ui.close(); } }); } if !have.is_empty() && ui.button(format!("{}  {}", ic::COPY, if have.len() > 1 { t("Copy all") } else { t("Copy") })).on_hover_text(t("Copies the keywords with commas, for a website or another program. One word alone: right click on it.")).clicked() { ui.ctx().copy_text(have.iter().map(|h| h.0.as_str()).collect::<Vec<_>>().join(", ")); self.say(t("Keywords copied")); } });
                // words that were used before, one click adds them
                let q = new.trim().to_lowercase(); let mut more: Vec<String> = self.cfg.words.clone(); for (w, _) in self.words_here() { if !more.contains(&w) { more.push(w); } } more.retain(|w| !have.iter().any(|h| h.0 == *w && h.1 == v.len()) && (q.is_empty() || w.to_lowercase().contains(&q)));
                if !more.is_empty() { ui.separator(); ui.label(RichText::new(t("Used before")).small().weak()); ScrollArea::vertical().max_height(150.0).auto_shrink([false, true]).show(ui, |ui| ui.horizontal_wrapped(|ui| for w in more.iter().take(60) { if ui.button(format!("#{w}")).clicked() { add.push(w.clone()); new.clear(); } })); }
                if !add.is_empty() || !drop.is_empty() { self.change_words(v, &add, &drop); }
                ui.add_space(8.0); ui.horizontal(|ui| { if one { if style::icon(ui, ic::ARROW_LEFT, t("Previous picture"), false).clicked() { step = -1; } if style::icon(ui, ic::ARROW_RIGHT, t("Next picture"), false).clicked() { step = 1; } ui.label(RichText::new(t("Enter without a word: next picture")).small().weak()); } if style::primary(ui, t("Done")).clicked() { keep = false; } });
                if step != 0 { let a = self.cfg.around; self.cfg.around = false; self.step(step); self.cfg.around = a; if let Some(p) = self.current() { *v = vec![p]; } }
            }
            More::Deep(d) => self.deep_window(ui, d, high, &mut keep), More::DeepDone(d) => self.deep_done(ui, d, high, &mut keep),
            More::Bird(d) => self.bird_window(ui, d, &mut keep), More::Check(d) => self.check_window(ui, d, high, &mut keep), More::Life(d) => self.life_window(ui, d, high, &mut keep), More::Sort(d) => self.sort_window(ui, d, high, &mut keep), More::Level(d) => self.level_window(ui, d, &mut keep),
            More::AllNames(l) => { title(ui, t("Write all names as keywords")); let n: usize = l.iter().map(|x| x.1.len()).sum(); ui.label(style::bold(format!("{n} {}", t("pictures")))); ui.add(egui::Label::new(t("The names go into the files (JPEG) or into a small .xmp file beside them (RAW). Some names can be wrong. Pictures under Not sure get no name.")).wrap()); if buttons(ui, t("Write"), true, &mut keep) { self.write_names(std::mem::take(l)); } }
            More::ForgetPeople => { title(ui, t("Forget all faces and names?")); ui.add(egui::Label::new(RichText::new(t("No photo is changed. Keywords that were written stay.")).weak()).wrap()); if buttons(ui, t("Forget"), true, &mut keep) { self.work.store.forget_people(); self.groups = Default::default(); self.say(t("Done")); } }
            More::Reset => {
                title(ui, t("All settings as at the first start?")); ui.add(egui::Label::new(RichText::new(t("Favorites, programs and your own presets stay. No photo is changed.")).weak()).wrap());
                if buttons(ui, t("Reset"), true, &mut keep) { let o = self.cfg.clone(); self.cfg = super::Cfg { lang: o.lang, asked: true, picked: true, names_ask: true, new_asked: o.new_asked, new_look: o.new_look, new_day: o.new_day, new_skip: o.new_skip, ran: o.ran, favs: o.favs, programs: o.programs, presets: o.presets, targets: o.targets, last: o.last, history: o.history, start: o.start, music: o.music, words: o.words, import: o.import, country: o.country, places: o.places, bird_words: o.bird_words, level: o.level, level_asked: o.level_asked, card: o.card, report: o.report, ai_shown: o.ai_shown, ..Default::default() }; style::apply(ui.ctx(), self.cfg.theme, self.cfg.scale); self.refilter(); self.scroll_to = true; }
            }
        }
        keep
    }
    /// Saves the pages of the marked file as single pictures.
    pub fn split_pages(&mut self) { let Some(p) = self.targets().first().cloned() else { return }; self.long(t("Take a file with pages apart"), move |pr| extra::split(&p, pr), |a, r| match r { Ok((d, n)) => { a.say(format!("{}: {n}", t("Saved"))); a.go(d); } Err(e) => a.fail(e) }); }
}
/// The pages for printing, as a PDF in the size of the paper.
fn pages(v: &[PathBuf], o: &Paper, pr: &batch::Progress) -> Result<Vec<u8>, String> {
    let (_, w, h) = PAPER[o.size.min(PAPER.len() - 1)]; let pt = |mm: f32| mm / 25.4 * 72.0;
    if o.each <= 1 { return batch::book_on(v, (pt(w), pt(h), pt(o.margin)), 4200, 93, pr); }
    let (c, r) = match o.each { 2 => (1, 2), 4 => (2, 2), 6 => (2, 3), 9 => (3, 3), _ => (3, 4) }; let px = |mm: f32| (mm / 25.4 * 300.0) as usize; let s = batch::Sheet { cols: c, rows: r, w: px(w), h: px(h), gap: px(o.margin.max(2.0)), names: o.names, ..Default::default() };
    let l = batch::sheets(v, &s, pr); if pr.stop.load(SeqCst) { return Err(t("Stopped").into()); } let j = l.iter().map(|q| Ok((save::jpeg(q, 92)?, q.w, q.h))).collect::<Result<Vec<_>, String>>()?; save::pdf(&j, Some((pt(w), pt(h), 0.0)))
}

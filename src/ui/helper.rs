//! The AI panel in every step: what can be done here (one click does it), which model answers, and the talk about the photo in the RAW editor.
use super::{chat::Chat, retouch, style::{self, ic}, App, Mode};
use crate::{ai::{self, Ready, SERVICES}, lang::t, own};
use eframe::egui::{self, vec2, Color32, RichText};
use std::sync::atomic::Ordering::SeqCst;

/// Something one click does. `Ask` is a question for the AI, `Wish` a wish for the RAW editor, `Run` is done by the program itself.
#[derive(Clone, PartialEq, Debug)] pub enum Can { Ask(String), Wish(&'static str), Run(&'static str) }
/// What the AI may do by itself in the step that is open: (name, step it belongs to, what it does).
pub const DEEDS: [(&str, Mode, &str); 23] = [("bird_names", Mode::Browse, "check bird names"), ("best_of_series", Mode::Choose, "mark the best photo of every series"), ("only_birds", Mode::Choose, "show photos with a bird"), ("only_sharp", Mode::Choose, "show sharp photos"), ("people", Mode::Choose, "look at the people: close-ups of faces, eyes, smile"), ("same_person", Mode::Choose, "group the photos by person"), ("eyes_open", Mode::Choose, "show photos of people with open eyes"), ("develop_chosen", Mode::Choose, "open the marked photos in the RAW editor"), ("auto_light", Mode::Develop, "automatic light and colour"), ("portrait_looks", Mode::Develop, "show the looks for portraits"), ("bird_looks", Mode::Develop, "show the looks for birds"), ("clean_noise", Mode::Develop, "strong AI noise removal in the whole photo"), ("clean_background", Mode::Develop, "AI noise removal only in the background"), ("clean_subject", Mode::Develop, "AI noise removal only on the subject"), ("select_bird", Mode::Retouch, "select the bird"), ("select_background", Mode::Retouch, "select the background"), ("select_sky", Mode::Retouch, "select the sky"), ("brighter_bird", Mode::Retouch, "make the bird brighter"), ("sharper_bird", Mode::Retouch, "make the bird sharper"), ("quiet_background", Mode::Retouch, "darker, quieter background"), ("undo", Mode::Retouch, "one step back"), ("save_layers", Mode::Retouch, "save the layers"), ("photoshop_file", Mode::Retouch, "write a PSD file")];

impl App {
    pub fn show_chat(&mut self, on: bool) { if self.chat.open != on { self.toggle_chat(); } }
    fn ai_ok(&self) -> bool { !self.cfg.ai.off && matches!(self.chat.ready.get(&self.cfg.ai.who.min(3)), Some(Ready::Yes(_))) }
    /// In the RAW editor words change the photo, unless the user wants to ask something else.
    pub fn talks_to_photo(&self) -> bool { self.mode == Mode::Develop && !self.chat.any && self.raw.ed.is_some() }
    fn can_do(&self) -> Vec<(&'static str, String, Can)> {
        let r = |i, s: &str, k| (i, s.to_string(), Can::Run(k)); let w = |i, k: &'static str| (i, t(k).to_string(), Can::Wish(k)); let a = |s: &str| (ic::CHAT_CIRCLE_TEXT, s.to_string(), Can::Ask(s.into())); let ok = self.ai_ok();
        let mut l = match self.mode {
            Mode::Choose => vec![r(ic::MAGIC_WAND, t("Choose the best of every series"), "best_of_series"), r(ic::BIRD, t("Only photos with a bird"), "only_birds"), r(ic::CHECK_CIRCLE, t("Only sharp photos"), "only_sharp"), r(ic::USERS, t("Look at the people: faces, eyes, smile"), "people"), r(ic::USER_FOCUS, t("Group by person"), "same_person"), r(ic::EYE, t("Only people with open eyes"), "eyes_open"), r(ic::IMAGES, t("Show all photos again"), "all"), r(ic::SLIDERS_HORIZONTAL, t("Develop the chosen ones"), "develop_chosen")],
            Mode::Develop => { let mut l = vec![r(ic::EYE, t("Look at the photo and improve it"), "look"), r(ic::MAGIC_WAND, t("Automatic light and colour"), "auto_light")]; if !ok { l.remove(0); } l.extend([r(ic::USER, t("Looks for portraits"), "portrait_looks"), r(ic::BIRD, t("Looks for birds"), "bird_looks"), w(ic::BIRD, "The bird brighter and sharper"), w(ic::CLOUD_SUN, "Sky a little darker"), w(ic::THERMOMETER, "Warmer"), r(ic::SPARKLE, t("Remove the noise (AI)"), "clean_noise"), r(ic::MOUNTAINS, t("Remove the noise only in the background (AI)"), "clean_background"), r(ic::BIRD, t("Remove the noise only on the bird (AI)"), "clean_subject"), w(ic::RULER, "Straighten the horizon"), w(ic::PALETTE, "Suggest three looks")]); l }
            /* the large editor has tools of its own for these */ Mode::Retouch if self.craft.is_some() => vec![],
            Mode::Retouch => vec![r(ic::BIRD, t("Select the bird"), "select_bird"), r(ic::MOUNTAINS, t("Select the background"), "select_background"), r(ic::SUN, t("Make the bird brighter"), "brighter_bird"), r(ic::DIAMONDS_FOUR, t("Make the bird sharper (own layer)"), "sharper_bird"), r(ic::MOON, t("Quiet and darker background"), "quiet_background"), r(ic::BANDAIDS, t("Take away a twig: paint over it"), "heal"), r(ic::EXPORT, t("Photoshop file (.psd) with layers"), "photoshop_file")],
            _ => { let mut l = vec![r(ic::SEAL_CHECK, t("Check the bird names"), "bird_names"), r(ic::BIRD, t("Choose the best photos"), "choose"), r(ic::SLIDERS_HORIZONTAL, t("Develop this photo"), "raw"), r(ic::DOWNLOAD_SIMPLE, t("Import from camera"), "import")]; if self.shown.is_empty() { l.drain(..3); } if ok { l.push(a(t("What bird is on this photo, and where does it live?"))); l.push(a(t("Which birds are in this folder?"))); } l } };
        if ok && !self.talks_to_photo() { l.push(a(t("What is new about birds? Tell me the news."))); l.push(a(t("Where can I photograph birds near Da Nang in January?"))); } l
    }
    /// Does it, or says why not. Used by the buttons and by the AI.
    pub fn do_here(&mut self, k: &str) -> String {
        if let Some(d) = DEEDS.iter().find(|d| d.0 == k) { if d.1 != self.mode && !(d.1 == Mode::Browse && self.mode == Mode::Compare) { return format!("This belongs to another step. Open it first with open_window: {}.", match d.1 { Mode::Choose => "step_choose", Mode::Develop => "step_raw", Mode::Retouch => "step_details", _ => "all_photos" }); } }
        match k {
            "bird_names" => self.start_check(), "choose" => self.start_choose(), "raw" => self.start_raw(), "import" => self.start_import(), "all" => self.choose.show = 0, "only_birds" => { self.choose_people(false); self.choose.show = 1; } "people" => self.choose_people(true), "same_person" => self.choose_by(1), "eyes_open" => { self.choose_people(true); self.choose.show = 4; } "portrait_looks" | "bird_looks" => if let Some(e) = &mut self.raw.ed { e.show_looks((k == "portrait_looks") as u8); }, "only_sharp" => self.choose.show = 2,
            "best_of_series" => return match self.choose_best() { Some(n) => format!("{n} photos are marked"), None => { let s = t("One moment: the subjects are still being detected."); self.say(s); s.into() } },
            "develop_chosen" => { if !self.files.iter().any(|f| self.is_chosen(&f.path)) { let s = t("No photo is chosen yet."); self.say(s); return s.into(); } self.develop_chosen(); }
            "auto_light" => if let Some(e) = &mut self.raw.ed { e.measure(); }, "clean_noise" | "clean_background" | "clean_subject" => if let Some(e) = &mut self.raw.ed { e.clean(if k == "clean_subject" { 0.0 } else { 100.0 }, if k == "clean_background" { 0.0 } else { 100.0 }); }, "look" => if let Some(e) = &mut self.raw.ed { e.look_at_it(); },
            _ if self.craft.is_some() => { let s = t("This works in the quick editor of step 4."); self.say(s); return "This works only in the quick editor. The user can open it with the button “Quick repairs” in step 4.".into(); }
            _ => { let Some(r) = self.retouch.as_mut().filter(|r| r.ready()) else { let s = t("One moment, the photo is still being opened."); self.say(s); return s.into(); }; if !r.wish(k) { return "There is no such action.".into(); } }
        } "done".into()
    }
    fn take_up(&mut self, c: Can) -> Option<String> { match c { Can::Ask(q) => return Some(q), Can::Wish(k) => if let Some(e) = &mut self.raw.ed { e.tell_it(t(k).into()); }, Can::Run(k) => { self.do_here(k); } } self.chat.down = true; None }
    /// Which model answers: always in sight, changed with one click.
    pub fn model_row(&mut self, ui: &mut egui::Ui) {
        let who = self.cfg.ai.who.min(3); let id = SERVICES[who].id; let ready = self.chat.ready.get(&who).cloned(); let now = self.cfg.ai.model.get(id).cloned().unwrap_or_default(); let (mut pick, mut more, mut off) = (None, false, self.cfg.ai.off);
        let name = |m: &str| own::model(m).map(|x| x.name.to_string()).unwrap_or_else(|| m.to_string()); let text = if off { t("Without AI").to_string() } else { match &ready { Some(Ready::Yes(_)) => format!("{}{}", name(&now), if who > 0 { format!(" · {}", SERVICES[who].name) } else { String::new() }), None => t("Looking for the AI ...").into(), _ => t("No AI yet").into() } };
        ui.horizontal(|ui| { ui.label(t("Model")); egui::ComboBox::from_id_salt("ai-pick").width(ui.available_width() - 8.0).truncate().selected_text(text).show_ui(ui, |ui| {
            if let Some(Ready::Yes(l)) = &ready { for m in l { let good = own::MODELS.iter().find(|x| x.id == *m).map(|x| t(x.about)).unwrap_or(""); let e = ui.selectable_label(!off && *m == now, name(m)); if (if good.is_empty() { e } else { e.on_hover_text(good) }).clicked() { pick = Some(m.clone()); } } }
            if ui.selectable_label(off, t("Without AI: simple wishes and the guide")).clicked() { off = true; } ui.separator(); if ui.button(format!("{}  {}", ic::DOWNLOAD_SIMPLE, t("Get another model, or an AI on the internet"))).clicked() { more = true; } }); });
        if let Some(m) = pick { off = false; self.cfg.ai.model.insert(id.into(), m); if !self.cfg.ai.picked.iter().any(|x| x == id) { self.cfg.ai.picked.push(id.into()); } } self.cfg.ai.off = off; if more { self.cfg.ai.off = false; self.chat.setup = true; self.chat.news = false; }
        if self.cfg.ai.off { return; }
        // nothing there yet: one click gets the program and the model that fits this computer
        if let Some(p) = self.chat.pull.clone() { let x = p.load(SeqCst); ui.label(RichText::new(if x < 10_000 { t("Step 1 of 2: getting the free program Ollama") } else { t("Step 2 of 2: getting the AI model") }).small()); ui.horizontal(|ui| { let w = ui.available_width() - 84.0; ui.add(egui::ProgressBar::new((x % 10_000) as f32 / 1000.0).desired_width(w).show_percentage()); if ui.button(t("Stop")).clicked() { self.chat.pull_stop.store(true, SeqCst); } }); ui.label(RichText::new(t("You can go on working.")).small().weak()); ui.ctx().request_repaint_after(std::time::Duration::from_millis(400)); return; }
        if who == 0 && matches!(ready, Some(Ready::Install | Ready::NoModel | Ready::Bad(_))) && (cfg!(windows) || own::engine().is_some()) {
            let best = self.chat.fits(); let Some(m) = best else { ui.add(egui::Label::new(RichText::new(t("This computer has too little memory or disk space for an AI of its own.")).small()).wrap()); return };
            if ui.add(egui::Button::new(style::bold(format!("{}  {}", ic::DOWNLOAD_SIMPLE, t("Install the AI"))).color(Color32::WHITE)).fill(style::accent(ui)).min_size(vec2(ui.available_width(), 42.0))).clicked() { self.get_model(m.id.into()); }
            ui.add(egui::Label::new(RichText::new(format!("{} · {:.1} GB · {}", m.name, m.size + own::extra(), t("free, chosen for this computer. Your photos stay here."))).small().weak()).wrap());
        } else if who == 0 && ai::weak(&now) && self.ai_ok() { ui.label(RichText::new(t("This model is weak and often invents things.")).small().weak()); }
    }
    /// The list of things that one click does in this step.
    pub fn ideas(&mut self, ui: &mut egui::Ui, open: bool) -> Option<String> {
        let l = self.can_do(); if l.is_empty() { return None; } let mut go = None; egui::CollapsingHeader::new(style::bold(format!("{}  {}", ic::LIGHTBULB, t("What I can do here")))).id_salt(("ai-can", open)).default_open(open).show_unindented(ui, |ui| { let w = ui.available_width(); for (i, s, c) in l { let b = egui::Button::new(RichText::new(format!("{i}  {s}")).size(14.0)).wrap().min_size(vec2(w, 30.0)); if ui.add(b).clicked() { go = Some(c); } } }); go.and_then(|c| self.take_up(c))
    }
    /// The RAW editor uses the same AI and the same model as the panel.
    pub fn same_ai(&mut self) {
        if self.cfg.ai.who == 0 && !self.chat.ready.contains_key(&0) { self.look_ai(false); } let on = !self.cfg.ai.off && matches!(self.chat.ready.get(&0), Some(Ready::Yes(l)) if !l.is_empty()); let m = self.cfg.ai.model.get("local").cloned().unwrap_or_default(); let Some(e) = &mut self.raw.ed else { return };
        if e.likes.use_ai != Some(on) || (on && !self.raw.had_ai) { if on { e.ai_is_there(); } else { e.likes.use_ai = Some(false); } } self.raw.had_ai = on; if on && !m.is_empty() && e.likes.model != m { e.likes.model = m; }
        if std::mem::take(&mut e.want_talk) { self.chat.any = false; self.chat.news = false; self.chat.setup = false; self.show_chat(true); self.chat.focus = true; }
    }
}
impl Chat { fn fits(&mut self) -> Option<&'static own::Model> { self.this_pc().best() } }
impl retouch::Retouch { fn wish(&mut self, k: &str) -> bool { match retouch::deed(k) { Some(a) => { self.todo = Some(a); true } None => { if k == "heal" { self.heal_tool(); } k == "heal" } } } }
#[cfg(test)] mod tests { use super::*; #[test] fn every_deed_exists() { for (k, m, _) in DEEDS { if m == Mode::Retouch { assert!(retouch::deed(k).is_some(), "{k}"); } } assert!(retouch::deed("nonsense").is_none()); } }

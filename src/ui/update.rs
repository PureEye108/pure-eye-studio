//! The small card about a new version: the question at the beginning, what is new, the download, and starting again.
use super::{style::{self, ic}, App, Mode};
use crate::{lang::t, store, sys, update::{self, State}};
use eframe::egui::{self, vec2, RichText};
use std::time::Instant;

fn today() -> String { chrono::Local::now().format("%Y-%m-%d").to_string() }
fn page(l: usize) -> &'static str { match (store::VIEWER, l == 1) { (false, false) => "https://pureeye.art/software/pure-eye-studio", (false, true) => "https://pureeye.art/software/pure-eye-studio-vi", (true, false) => "https://pureeye.art/software/pure-eye-viewer", (true, true) => "https://pureeye.art/software/pure-eye-viewer-vi" } }
impl App {
    /// The user asks himself.
    pub fn look_new(&mut self) { self.new_later = false; self.cfg.new_skip.clear(); self.cfg.new_day = today(); if matches!(update::state(), State::Failed(_)) { update::rest(); } update::look(false); }
    pub(super) fn new_version(&mut self, ctx: &egui::Context) {
        if update::kind().is_none() { return; }
        if self.shown_frames == 3 { update::tidy(); let old = std::mem::replace(&mut self.cfg.ran, update::HERE.into()); if update::newer(update::HERE, &old) { self.say(format!("{} {} {}", store::NAME, update::HERE, t("is here. Your photos and settings are as they were."))); } }
        let s = update::state(); if s == State::Newest { update::rest(); self.say(format!("{} ({})", t("This is the newest version."), update::HERE)); return; }
        if s == State::Idle && self.cfg.new_look && self.cfg.new_day != today() && self.shown_frames > 20 { self.cfg.new_day = today(); update::look(true); }
        if update::busy() { ctx.request_repaint_after(std::time::Duration::from_millis(300)); }
        if self.dlg.is_some() || self.card.is_some() || !matches!(self.mode, Mode::Browse | Mode::Choose) || self.new_later && !matches!(s, State::Failed(_)) { return; }
        // the question comes when the first windows are done and the user has looked around for a moment
        let ask = !self.cfg.new_asked && self.cfg.asked && self.cfg.guided && s == State::Idle; if ask { let id = egui::Id::new("new-ask"); let now = ctx.input(|i| i.time); let t0 = ctx.data_mut(|d| *d.get_temp_mut_or(id, now)); if now - t0 < 12.0 { ctx.request_repaint_after(std::time::Duration::from_secs(1)); return; } }
        if !ask && matches!(s, State::Idle | State::Looking | State::Newest) { return; } if let State::New(l, _) = &s { if l.version == self.cfg.new_skip { return; } }
        #[derive(PartialEq)] enum Go { No, Look(bool), Get, Later, Skip, Stop, Again, Page } let mut go = Go::No; let up = if self.busy.is_some() || crate::fetch::busy() { -190.0 } else { -52.0 };
        egui::Area::new(egui::Id::new("new-version")).anchor(egui::Align2::RIGHT_BOTTOM, [-18.0, up]).order(egui::Order::Foreground).show(ctx, |ui| egui::Frame::popup(ui.style()).inner_margin(16).stroke(egui::Stroke::new(1.5_f32, ui.visuals().hyperlink_color)).show(ui, |ui| {
            ui.set_width(350.0); let head = |ui: &mut egui::Ui, s: String| { ui.horizontal_top(|ui| { ui.label(RichText::new(ic::ARROWS_CLOCKWISE).size(22.0).color(ui.visuals().hyperlink_color)); ui.add(egui::Label::new(style::bold(s).size(16.5)).wrap()); }); ui.add_space(6.0); };
            let wide = |ui: &mut egui::Ui, s: &str| ui.add(egui::Button::new(s).min_size(vec2(80.0, 36.0))).clicked();
            match &s {
                State::New(l, n) => {
                    head(ui, format!("{} {} {}", store::NAME, l.version, t("is ready for you"))); for w in l.words().iter().take(6) { ui.horizontal_top(|ui| { ui.label("•"); ui.add(egui::Label::new(w).wrap()); }); } ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new(format!("{} {:.0} MB. {}", t("Download:"), (*n as f64 / 1e6).max(1.0), t("Your photos, edits and settings stay as they are."))).weak()).wrap()); ui.add_space(8.0);
                    ui.horizontal(|ui| { if style::primary(ui, t("Update")).clicked() { go = Go::Get; } if wide(ui, t("Later")) { go = Go::Later; } if ui.link(t("Not this version")).clicked() { go = Go::Skip; } });
                }
                State::Loading(x) => { head(ui, t("The new version is being fetched").into()); ui.add(egui::ProgressBar::new(*x).show_percentage()); ui.add_space(4.0); ui.label(RichText::new(t("You can go on working.")).weak()); ui.add_space(4.0); if wide(ui, t("Stop")) { go = Go::Stop; } }
                State::Ready(l) => { head(ui, format!("{} {}", l.version, t("is checked and ready"))); ui.add(egui::Label::new(t("It goes into its place when the program closes. That takes a few seconds.")).wrap()); ui.add_space(8.0); ui.horizontal(|ui| { if style::primary(ui, t("Start again now")).clicked() { go = Go::Again; } if wide(ui, t("When I close it")) { go = Go::Later; } }); }
                State::Failed(e) => { head(ui, t("The update did not work").into()); ui.add(egui::Label::new(e).wrap()); ui.add_space(8.0); ui.horizontal(|ui| { if style::primary(ui, t("Open the web page")).clicked() { go = Go::Page; } if wide(ui, t("Close")) { go = Go::Later; } }); }
                _ => { head(ui, t("Shall the program look for new versions?").into()); ui.add(egui::Label::new(t("Once a day it asks GitHub whether there is a new one. Nothing about you or your photos is sent, and nothing is loaded without your yes.")).wrap()); ui.add_space(8.0); ui.horizontal(|ui| { if style::primary(ui, t("Yes, please")).clicked() { go = Go::Look(true); } if wide(ui, t("No")) { go = Go::Look(false); } }); }
            }
        }));
        match go {
            Go::No => {} Go::Look(y) => { self.cfg.new_asked = true; self.cfg.new_look = y; self.cfg.new_day.clear(); } Go::Get => if let State::New(l, _) = s { update::start(l); }
            Go::Later => { if matches!(s, State::Failed(_)) { update::rest(); } self.new_later = true; } Go::Skip => { if let State::New(l, _) = s { self.cfg.new_skip = l.version; } } Go::Stop => { update::stop(); self.new_later = true; }
            Go::Again => { self.new_again = Some(Instant::now()); ctx.send_viewport_cmd(egui::ViewportCommand::Close); } Go::Page => { let _ = sys::open(page(self.cfg.lang).as_ref()); update::rest(); self.new_later = true; }
        }
    }
}

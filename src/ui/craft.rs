//! Step 4 with the large editor: it fills the window below the steps. See `crate::craft`.
use super::{style::{self, ic}, App, Mode};
use crate::{craft::{self, Editor, Ev, In}, decode, develop::edited, lang::t, save};
use eframe::egui::{self, vec2, Color32, CursorIcon, Event, PointerButton, Rect, RichText, Sense, TextureHandle, Ui};
use std::path::{Path, PathBuf};

/// The photo that is open here.
pub struct Page { path: PathBuf, busy: Option<&'static str>, error: Option<String>, sure: bool, open: Vec<String> }
/// The editor stays there until the program ends, with all photos that are open in it.
#[derive(Default)] pub struct Details { ed: Option<Editor>, tex: Option<TextureHandle>, size: [u32; 2], was_in: bool, down: u8, told: bool }
/// Which editor opens in step 4: the large one, or the quick one.
pub const FULL: u8 = 1; pub const QUICK: u8 = 2;

impl App {
    /// The answer is true when the large editor takes the photo.
    pub fn craft_first(&mut self, p: &Path) -> bool {
        if self.cfg.big_editor == QUICK || !craft::able() { self.craft = None; return false; } if !self.keep_retouch(true) { return false; } self.retouch = None; self.set_mode(Mode::Retouch);
        if self.craft.as_ref().is_none_or(|c| c.path != p) { self.craft = Some(Page { path: p.to_path_buf(), busy: None, error: None, sure: false, open: vec![] }); } self.craft_open(false); true
    }
    /// Changes between the two editors.
    pub fn craft_switch(&mut self, to: u8) { if !self.keep_retouch(true) { return; } self.cfg.big_editor = to; let p = self.craft.as_ref().map(|c| c.path.clone()).or_else(|| self.retouch.as_ref().map(|r| r.path().to_path_buf())); self.craft = None; self.retouch = None; self.mode = Mode::Browse; if let Some(p) = p { self.sel = [p].into_iter().collect(); } self.start_retouch(); }
    fn craft_open(&mut self, renew: bool) {
        let Some(c) = self.craft.as_mut().filter(|c| c.busy.is_none()) else { return }; let p = c.path.clone(); let q = p.clone(); c.busy = Some(t("The photo is being prepared with 16 bit")); c.error = None; c.sure = false; if self.details.ed.is_none() { self.details.ed = Some(Editor::start(self.work.ctx.clone())); }
        super::raw::heavy(&self.work, move || std::panic::catch_unwind(|| edited::to_craft(&p, renew)).unwrap_or_else(|_| Err("stopped at an error".to_string())), move |a, r: Result<PathBuf, String>| { let mut f = None; if let Some(c) = a.craft.as_mut().filter(|c| c.path == q) { c.busy = None; match &r { Err(e) => c.error = Some(e.clone()), Ok(x) => { c.open.push(x.to_string_lossy().into_owned()); f = Some(x.clone()); } } } if let Some(f) = f { let now = edited::when(&f); a.craft_watch.retain(|w| w.0 != q); a.craft_watch.push((q.clone(), now)); a.craft_news(&q); } });
    }
    fn craft_news(&mut self, p: &Path) { self.thumbs.remove(p); self.views.forget(p); self.forget_wanted(); self.raw_look_again(); }
    /// Changes in the large editor that are not saved yet.
    pub fn craft_unsaved(&self) -> bool { self.details.ed.as_ref().is_some_and(|e| e.seen.lock().unwrap_or_else(|e| e.into_inner()).last.unsaved) }
    /// When the program ends: working files in which nothing was saved go away. Not while the editor still has unsaved changes or a file is being made.
    pub fn craft_tidy(&mut self) { if self.craft_unsaved() || self.craft.as_ref().is_some_and(|c| c.busy.is_some()) { return; } for w in std::mem::take(&mut self.craft_watch) { edited::tidy(&w.0); } }
    /// Looks every second whether one of the photos was saved in the large editor, also when another step is open.
    pub fn craft_look(&mut self, ctx: &egui::Context) {
        if self.craft_watch.is_empty() { return; } ctx.request_repaint_after(std::time::Duration::from_secs(1)); let id = egui::Id::new("craft-look"); let now = ctx.input(|i| i.time); if now - ctx.data(|d| d.get_temp::<f64>(id)).unwrap_or(-9.0) < 0.9 { return; } ctx.data_mut(|d| d.insert_temp(id, now));
        if self.mode == Mode::Retouch { self.details.told = false; } else if !std::mem::replace(&mut self.details.told, true) && self.craft_unsaved() { self.say(t("Step 4 has changes that are not saved yet: go there and press Ctrl+S.")); }
        let mut news = vec![]; for w in &mut self.craft_watch { let n = edited::when(&craft::beside(&w.0)); if n != w.1 && n != 0 { w.1 = n; news.push(w.0.clone()); } } for p in news { self.craft_news(&p); let n = p.file_name().unwrap_or_default().to_string_lossy().into_owned(); self.say(format!("{n}: {}", t("saved, the new picture is in all steps"))); }
    }
    /// The buttons beside the name of the photo, in the row of the steps.
    pub fn craft_bar(&mut self, ui: &mut Ui) {
        let Some(c) = &mut self.craft else { return }; let (made, free) = (edited::touched(&c.path), c.busy.is_none()); let mut act = 0;
        if let Some(b) = c.busy { ui.spinner(); ui.label(b); }
        if c.sure { ui.label(RichText::new(t("The saved work goes to the recycle bin.")).color(ui.visuals().warn_fg_color)); if ui.button(t("Start again")).clicked() { act = 1; } if ui.button(t("Cancel")).clicked() { c.sure = false; } }
        else { if edited::craft_old(&c.path) { ui.label(RichText::new(ic::WARNING).color(ui.visuals().warn_fg_color)).on_hover_text(t("The photo was changed in another step after it was opened here. “Start again” takes the changes over.")); }
            ui.add_enabled_ui(free, |ui| { if style::icon_sized(ui, ic::ARROW_COUNTER_CLOCKWISE, t("Start again from the developed photo"), false, 28.0).clicked() { if made { c.sure = true; } else { act = 1; } } if style::icon_sized(ui, ic::EXPORT, t("Finished picture as JPEG"), false, 28.0).clicked() { act = 2; } if ui.button(format!("{}  {}", ic::BANDAIDS, t("Quick repairs"))).on_hover_text(t("The small editor: it selects the bird by itself, removes spots and twigs, makes light and dark by brush.")).clicked() { act = 3; } }); }
        let p = c.path.clone(); match act { 1 => self.craft_open(true), 3 => self.craft_switch(QUICK),
            2 => { c.busy = Some(t("Writing the file")); let q = self.cfg.retouch.jpg; super::raw::heavy(&self.work, move || -> Result<PathBuf, String> { let dir = p.parent().unwrap_or(Path::new(".")).join("Finished"); std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?; let to = save::free_name(&dir.join(format!("{}.jpg", p.file_stem().unwrap_or_default().to_string_lossy()))); let s = edited::open(&p, 0, decode::is_raw(&p))?; save::write(&s.pic, &to, &save::SaveOpt { format: "jpg".into(), quality: q, keep_info: true }, Some(&p))?; Ok(to) }, |a, r| { if let Some(c) = &mut a.craft { c.busy = None; } match r { Ok(p) => a.say(format!("{} {}", t("Saved:"), p.display())), Err(e) => a.fail(e) } }); } _ => {} }
    }
    pub fn craft_view(&mut self, ctx: &egui::Context) {
        let Some(mut c) = self.craft.take() else { return }; let mut d = std::mem::take(&mut self.details); let mut leave = false; let mut quick = false;
        egui::CentralPanel::default().frame(egui::Frame::new().fill(Color32::from_gray(40))).show(ctx, |ui| {
            let r = ui.available_rect_before_wrap(); let Some(ed) = &d.ed else { return }; let ppp = ctx.pixels_per_point(); let size = [(r.width() * ppp).round().max(16.0) as u32, (r.height() * ppp).round().max(16.0) as u32];
            let (copied, url, error, ready, last) = { let mut s = ed.seen.lock().unwrap_or_else(|e| e.into_inner()); if let Some(i) = s.image.take() { match &mut d.tex { Some(t) => t.set(i, egui::TextureOptions::NEAREST), None => d.tex = Some(ctx.load_texture("details", i, egui::TextureOptions::NEAREST)) } } leave = std::mem::take(&mut s.leave); (s.copied.take(), s.url.take(), s.error.clone(), s.ready, s.last.clone()) };
            if let Some(e) = error.or(c.error.clone()) { ui.centered_and_justified(|ui| ui.vertical_centered(|ui| { ui.add_space(r.height() * 0.4); ui.label(RichText::new(t("The detail editor could not be opened.")).size(18.0)); ui.label(RichText::new(e).weak()); if ui.button(t("Use the quick editor")).clicked() { quick = true; } })); return; }
            if let Some(x) = copied { ctx.copy_text(x); } if let Some(u) = url { crate::film::util::open_url(&u); }
            let id = ui.id().with("details"); let a = ui.interact(r, id, Sense::click_and_drag()); if let Some(x) = &d.tex { ui.painter().image(x.id(), Rect::from_min_size(r.min, vec2(size[0] as f32, size[1] as f32) / ppp), Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE); }
            if !ready || d.tex.is_none() { ui.put(Rect::from_center_size(r.center(), vec2(420.0, 60.0)), |ui: &mut Ui| ui.vertical_centered(|ui| { ui.spinner(); ui.label(t("The detail editor is starting")); }).response); }
            // keys belong to the editor while no other field and no question has them
            let other = self.dlg.is_some() || ctx.memory(|m| m.focused()).is_some_and(|f| f != id); if a.clicked() || a.drag_started() || !other && !a.has_focus() { a.request_focus(); } ctx.memory_mut(|m| m.set_focus_lock_filter(id, egui::EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true })); let keys = a.has_focus() && self.dlg.is_none(); let inside = a.contains_pointer() || d.down > 0;
            if let Some(k) = CursorIcon::ALL.iter().find(|k| inside && format!("{k:?}") == last.cursor) { ctx.set_cursor_icon(*k); } if keys && last.typing { let k = Rect::from_min_size(r.min, vec2(10.0, 20.0)); ctx.output_mut(|o| o.ime = Some(egui::output::IMEOutput { rect: r, cursor_rect: k })); }
            let bits = |m: &egui::Modifiers| m.alt as u8 | (m.command as u8) << 1 | (m.shift as u8) << 2; let mut ev = vec![]; let at = |p: egui::Pos2| (p.x - r.min.x, p.y - r.min.y); let (time, m, focused) = ctx.input(|i| (i.time, i.modifiers, i.focused));
            ctx.input(|i| for e in &i.events { match e {
                Event::PointerMoved(p) if inside => { let p = at(*p); ev.push(Ev::Move(p.0, p.1)); } Event::PointerGone if d.down == 0 => ev.push(Ev::Gone),
                Event::PointerButton { pos, button, pressed, modifiers } if inside => { let b = match button { PointerButton::Primary => 0, PointerButton::Secondary => 1, PointerButton::Middle => 2, PointerButton::Extra1 => 3, PointerButton::Extra2 => 4 }; if *pressed { d.down |= 1 << b; } else { d.down &= !(1 << b); } let p = at(*pos); ev.push(Ev::Press(p.0, p.1, b, *pressed, bits(modifiers))); }
                Event::MouseWheel { unit, delta, modifiers } if inside => ev.push(Ev::Wheel(delta.x, delta.y, *unit != egui::MouseWheelUnit::Point, bits(modifiers))), Event::Zoom(z) if inside => ev.push(Ev::Zoom(*z)),
                Event::Key { key, pressed, repeat, modifiers, .. } if keys || !*pressed => ev.push(Ev::Key(format!("{key:?}"), *pressed, *repeat, bits(modifiers))), Event::Text(x) if keys => ev.push(Ev::Text(x.clone())), Event::Ime(egui::ImeEvent::Commit(x)) if keys => ev.push(Ev::Text(x.clone())), Event::Paste(x) if keys => ev.push(Ev::Paste(x.clone())), Event::Copy if keys => ev.push(Ev::Copy), Event::Cut if keys => ev.push(Ev::Cut), _ => {} } });
            if d.was_in && !inside { ev.push(Ev::Gone); } d.was_in = inside; let open = std::mem::take(&mut c.open); let mods = bits(&m);
            if !ev.is_empty() || !open.is_empty() || size != d.size { d.size = size; ed.send(In { w: size[0], h: size[1], ppp, time, mods, focused: focused && keys, events: ev, open }); }
        });
        self.details = d; self.craft = Some(c); if quick { self.craft_switch(QUICK); } else if leave { self.set_mode(Mode::Browse); self.scroll_to = true; }
    }
}

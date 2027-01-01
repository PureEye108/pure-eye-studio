//! The window "Upload to the cloud", and taking a memory card out safely.
use super::{dialogs::{count, title, Dialog}, more::{buttons, More}, style::{self, ic}, App};
use crate::{batch, cloud::{self, Cloud}, lang::t, save::SaveOpt, sys};
use eframe::egui::{self, RichText};
use std::{path::{Path, PathBuf}, sync::atomic::Ordering::SeqCst};

pub struct Up { files: Vec<PathBuf>, pick: usize, sub: String, done: bool }
impl App {
    /// Looks which clouds have a program on this computer.
    pub fn find_clouds(&mut self) { self.work.later(cloud::find, |a, v| a.clouds = Some(v)); }
    pub fn start_cloud(&mut self) { let files: Vec<PathBuf> = self.targets(); self.find_clouds(); let d = crate::meta::date_parts(chrono::Local::now().timestamp()); let sub = if self.cfg.cloud_sub.is_empty() { format!("{}/{}-{:02}", t("Photos"), d[0], d[1]) } else { self.cfg.cloud_sub.clone() }; let pick = self.clouds.as_ref().and_then(|l| l.iter().position(|c| c.dir == self.cfg.cloud_dir)).unwrap_or(0); self.dlg = Some(Dialog::More(More::Cloud(Box::new(Up { files, pick, sub, done: false })))); }
    pub fn cloud_window(&mut self, ui: &mut egui::Ui, d: &mut Up, high: f32, keep: &mut bool) {
        title(ui, t("Upload to the cloud")); if d.files.is_empty() { ui.label(t("Choose one or more photos first.")); } else { ui.label(style::bold(count(&d.files))); } ui.add_space(4.0);
        let list: Vec<Cloud> = self.clouds.clone().unwrap_or_default(); let mut go = None; let link = |ui: &mut egui::Ui, i: &str, n: &str, u: &str| if ui.button(format!("{i}  {n}")).on_hover_text(u).clicked() { let _ = sys::open(u.as_ref()); };
        egui::ScrollArea::vertical().max_height((high - 150.0).max(160.0)).auto_shrink([false, true]).show(ui, |ui| {
            if self.clouds.is_none() { ui.horizontal(|ui| { ui.spinner(); ui.label(t("Looking for cloud storage on this computer ...")); }); }
            else if list.is_empty() { ui.add(egui::Label::new(t("No cloud program was found on this computer. Get the free program of your cloud below and sign in there. Then your cloud is shown here by itself.")).wrap()); }
            else {
                ui.label(style::bold(t("Where to?")).size(16.0)); d.pick = d.pick.min(list.len() - 1); for (i, c) in list.iter().enumerate() { if ui.add(egui::Button::selectable(d.pick == i, RichText::new(format!("{}  {}  {}", if d.pick == i { ic::RADIO_BUTTON } else { ic::CIRCLE }, ic::CLOUD, c.name)).size(15.5)).min_size(egui::vec2(ui.available_width(), 34.0))).on_hover_text(c.dir.display().to_string()).clicked() { d.pick = i; } }
                ui.add_space(4.0); ui.horizontal(|ui| { ui.label(t("Folder")); ui.add(egui::TextEdit::singleline(&mut d.sub).desired_width(300.0).char_limit(160).margin(egui::Margin::symmetric(8, 6))); });
                ui.add_space(4.0); ui.radio_value(&mut self.cfg.cloud_jpeg, true, t("Finished picture as JPEG, with your changes")); ui.radio_value(&mut self.cfg.cloud_jpeg, false, t("The file as it is (RAW stays RAW)"));
                ui.add_space(4.0); ui.add(egui::Label::new(RichText::new(format!("{}  {}", ic::INFO, t("The photos are copied into the folder of your cloud. Its own program then sends them to the internet. Your photos here stay as they are."))).weak()).wrap());
            }
            ui.add_space(8.0); ui.separator(); egui::CollapsingHeader::new(t("Other clouds: open in the browser, or get the program")).default_open(self.clouds.is_some() && list.is_empty()).show(ui, |ui| { egui::Grid::new("clouds").num_columns(3).spacing([12.0, 6.0]).show(ui, |ui| for (n, web, get) in cloud::PAGES { ui.label(style::bold(n)); link(ui, ic::GLOBE, t("In the browser"), web); link(ui, ic::DOWNLOAD_SIMPLE, t("Get the program"), get); ui.end_row(); }); });
            if ui.button(format!("{}  {}", ic::FOLDER_OPEN, t("Use another folder as my cloud"))).on_hover_text(t("For a cloud that is not in the list: choose its folder on this computer")).clicked() { if let Some(p) = rfd::FileDialog::new().pick_folder() { let c = Cloud { name: p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.display().to_string()), dir: p.clone() }; let l = self.clouds.get_or_insert_with(Vec::new); if !l.iter().any(|x| x.dir == p) { l.push(c); } d.pick = l.iter().position(|x| x.dir == p).unwrap_or(0); } }
        });
        self.busy_note(ui); let ready = !list.is_empty() && !d.files.is_empty() && self.busy.is_none() && !d.done; if buttons(ui, &format!("{}  {} ({})", ic::CLOUD_ARROW_UP, t("Upload"), d.files.len()), ready, keep) { go = list.get(d.pick).cloned(); }
        if let Some(c) = go { self.cfg.cloud_dir = c.dir.clone(); self.cfg.cloud_sub = d.sub.trim().to_string(); let (v, to, jpeg, dev) = (std::mem::take(&mut d.files), c.dir.join(cloud::clean(&d.sub)), self.cfg.cloud_jpeg, self.cfg.develop); self.send_up(v, to, jpeg, dev, c.name); }
    }
    fn send_up(&mut self, v: Vec<PathBuf>, to: PathBuf, jpeg: bool, dev: bool, name: String) {
        let show = to.clone(); self.long(t("Upload to the cloud"), move |p| { if jpeg { let (v, as_is): (Vec<_>, Vec<_>) = v.into_iter().partition(|f| !crate::video::is_video(f)); let j = batch::Job { folder: Some(to.clone()), save: SaveOpt { format: "jpg".into(), quality: 92, keep_info: true }, develop: dev, ..Default::default() }; let mut n = batch::convert(&v, &j, p).len(); for f in as_is { if cloud::put(&f, &to).is_ok() { n += 1; } } return (n, 0); }
            p.all.store(v.len(), SeqCst); let (mut n, mut had) = (0, 0); for f in v { if p.stop.load(SeqCst) { break; } match cloud::put(&f, &to) { Ok(Some(_)) => n += 1, Ok(None) => had += 1, Err(e) => p.errors.lock().unwrap().push(format!("{}: {e}", f.display())) } p.done.fetch_add(1, SeqCst); } (n, had) },
            move |a, (n, had)| { a.say(format!("{} {n}", format_args!("{name}: {}", t("photos put into the cloud folder:")))); if had > 0 { a.say(format!("{had} {}", t("were there already"))); } if a.tree.remove(&show).is_some() { a.need_tree(&show); } if let Some(u) = show.parent().map(Path::to_path_buf) { a.tree.remove(&u); } });
    }
    /// Says which work is going on and why a button is grey, with a button to stop it.
    pub fn busy_note(&mut self, ui: &mut egui::Ui) { let Some((what, p)) = self.busy.clone() else { return }; ui.add_space(6.0); ui.horizontal_wrapped(|ui| { ui.spinner(); ui.label(format!("{} {what} {} / {}", t("Please wait, other work is going on:"), p.done.load(SeqCst), p.all.load(SeqCst))); if ui.button(t("Stop it")).clicked() { p.stop.store(true, SeqCst); } }); ui.ctx().request_repaint_after(std::time::Duration::from_millis(300)); }

    // ---------- memory card ----------
    /// Which drives can be taken out now.
    pub fn look_cards(&mut self) { self.work.later(sys::removable, |a, v| a.cards_in = v); }
    /// Takes the card out safely. The program lets go of it first.
    pub fn eject(&mut self, p: PathBuf) {
        if self.busy.is_some() { self.say(t("Please wait until the other work is done.")); return; } if self.edit.is_some() && self.edit.as_ref().is_some_and(|e| e.path.starts_with(&p)) || self.mode == super::Mode::Develop || self.mode == super::Mode::Retouch { self.say(t("Please close the photo first.")); return; }
        if self.dir.as_ref().is_some_and(|d| d.starts_with(&p)) { let to = self.places.iter().map(|x| x.1.clone()).find(|d| !d.starts_with(&p) && d.is_dir()); if let Some(d) = to { self.go(d); } } for k in self.files.iter().map(|f| f.path.clone()).filter(|f| f.starts_with(&p)).collect::<Vec<_>>() { self.views.forget(&k); } self.tree.retain(|k, _| !k.starts_with(&p)); self.covers.retain(|k, _| !k.starts_with(&p)); self.card = None; if self.newest.as_ref() == Some(&p) { self.newest = None; }
        let q = p.clone(); self.say(t("Taking the card out ...")); self.work.later(move || { std::thread::sleep(std::time::Duration::from_millis(500)); sys::eject(&p) }, move |a, r| { match r { Ok(()) => { a.cards_in.retain(|x| x.0 != q); a.say(format!("{}  {}", ic::CHECK_CIRCLE, t("You can take the card out now."))); } Err(e) => { crate::store::log(&format!("eject {}: {e}", q.display())); a.fail(t("The card is still in use. Close other programs that use it, wait a moment and try again.").to_string()); } } });
    }
    /// The buttons at the right edge, below the AI: cloud, and a card when one is in.
    pub fn side_buttons(&mut self, ui: &mut egui::Ui) {
        let square = |ui: &mut egui::Ui, i: &str, tip: String| { ui.add_space(8.0); let y = ui.cursor().top(); let r = egui::Rect::from_min_size(egui::pos2(ui.ctx().screen_rect().right() - 43.0, y), egui::vec2(40.0, 40.0)); ui.put(r, egui::Button::new(RichText::new(i).size(21.0)).min_size(r.size())).on_hover_text(tip).clicked() };
        if square(ui, ic::CLOUD_ARROW_UP, t("Upload to the cloud").into()) { self.start_cloud(); }
        for (p, n) in self.cards_in.iter().take(4).cloned().collect::<Vec<_>>() { if square(ui, ic::EJECT, format!("{}: {n}", t("Take the card out safely"))) { self.eject(p); } }
    }
}

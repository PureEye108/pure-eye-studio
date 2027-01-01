//! Cloud storage without a sign-in: the program of the cloud (pCloud, OneDrive, Google Drive, Dropbox ...) is on this computer and has a folder. What is copied there, it sends to the internet by itself.
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)] pub struct Cloud { pub name: String, pub dir: PathBuf }
/// Clouds many people use: name, page with the photos in the browser, page with the program for the computer.
pub const PAGES: [(&str, &str, &str); 9] = [
    ("pCloud", "https://my.pcloud.com", "https://www.pcloud.com/download-free-online-cloud-file-storage.html"), ("Google Drive", "https://drive.google.com", "https://www.google.com/drive/download/"), ("OneDrive", "https://onedrive.live.com", "https://www.microsoft.com/microsoft-365/onedrive/download"),
    ("Dropbox", "https://www.dropbox.com/home", "https://www.dropbox.com/install"), ("iCloud", "https://www.icloud.com/iclouddrive", "https://support.apple.com/103232"), ("MEGA", "https://mega.io", "https://mega.io/desktop"), ("Box", "https://app.box.com", "https://www.box.com/resources/downloads"),
    ("Proton Drive", "https://drive.proton.me", "https://proton.me/drive/download"), ("Nextcloud", "https://nextcloud.com", "https://nextcloud.com/install/#install-clients")];
/// Google names its folder in the language of the user.
const MINE: [&str; 9] = ["My Drive", "Drive của tôi", "Mon Drive", "Mi unidad", "Meine Ablage", "Meu Drive", "Il mio Drive", "Mijn Drive", "マイドライブ"];
fn add(v: &mut Vec<Cloud>, n: &str, d: PathBuf) { if d.is_dir() && !v.iter().any(|c| c.dir == d) { v.push(Cloud { name: n.into(), dir: d }); } }
/// Folders of cloud programs in the home folder.
fn in_home(v: &mut Vec<Cloud>, h: &Path) {
    for (n, d) in [("Dropbox", "Dropbox"), ("OneDrive", "OneDrive"), ("iCloud Drive", "iCloudDrive"), ("iCloud Drive", "Library/Mobile Documents/com~apple~CloudDocs"), ("pCloud", "pCloudDrive"), ("pCloud", "pCloud Drive"), ("Box", "Box"), ("MEGA", "MEGA"), ("Nextcloud", "Nextcloud"), ("ownCloud", "ownCloud"), ("Synology Drive", "SynologyDrive"), ("Yandex Disk", "YandexDisk"), ("kDrive", "kDrive")] { add(v, n, h.join(d)); }
    for m in MINE { add(v, "Google Drive", h.join("Google Drive").join(m)); }
    if let Ok(l) = std::fs::read_dir(h.join("Proton Drive")) { for e in l.flatten() { add(v, "Proton Drive", e.path().join("My files")); } }
    // the folder where a Mac keeps all of them
    if let Ok(l) = std::fs::read_dir(h.join("Library/CloudStorage")) { for e in l.flatten() { let n = e.file_name().to_string_lossy().into_owned(); let s = n.split('-').next().unwrap_or(&n).to_string(); let d = MINE.iter().map(|m| e.path().join(m)).find(|d| d.is_dir()).unwrap_or(e.path()); add(v, &s.replace("GoogleDrive", "Google Drive").replace("ProtonDrive", "Proton Drive"), d); } }
}
/// The folders that Dropbox writes down itself.
fn dropbox(json: &str) -> Vec<PathBuf> { serde_json::from_str::<serde_json::Value>(json).ok().and_then(|j| Some(j.as_object()?.values().filter_map(|x| x["path"].as_str().map(PathBuf::from)).collect())).unwrap_or_default() }
/// All clouds on this computer. It asks the drives for their names, which can take a moment: call it in a thread.
pub fn find() -> Vec<Cloud> {
    let mut v = vec![]; let env = |n: &str| std::env::var_os(n).map(PathBuf::from);
    for (n, k) in [("OneDrive", "OneDriveConsumer"), ("OneDrive", "OneDrive"), ("OneDrive (work)", "OneDriveCommercial")] { if let Some(d) = env(k) { add(&mut v, n, d); } }
    for d in [env("APPDATA"), env("LOCALAPPDATA"), env("HOME").map(|h| h.join(".dropbox")).filter(|_| !cfg!(windows))].into_iter().flatten() { for f in [d.join("Dropbox").join("info.json"), d.join("info.json")] { if let Ok(s) = std::fs::read_to_string(f) { for p in dropbox(&s) { add(&mut v, "Dropbox", p); } } } }
    if let Some(h) = env(if cfg!(windows) { "USERPROFILE" } else { "HOME" }) { in_home(&mut v, &h); }
    for (_, d) in crate::sys::places().into_iter().filter(|p| crate::sys::is_drive(&p.1)) {
        for m in MINE { add(&mut v, "Google Drive", d.join(m)); } let n = crate::sys::drive_name(&d).unwrap_or_default().to_lowercase(); if n.contains("pcloud") { add(&mut v, "pCloud", d); } else if n.contains("icedrive") { add(&mut v, "Icedrive", d); } else if n.contains("koofr") { add(&mut v, "Koofr", d); }
    }
    v
}
/// A name for a folder in the cloud without signs that are not allowed.
pub fn clean(s: &str) -> PathBuf { s.split(['/', '\\']).map(|x| x.trim()).filter(|x| !x.is_empty() && !x.chars().all(|c| c == '.')).map(crate::deep::folder_name).collect() }
/// Copies one photo. The same photo is not copied twice; another one with the same name gets a number.
pub fn put(f: &Path, dir: &Path) -> Result<Option<PathBuf>, String> {
    let n = f.file_name().ok_or("name")?; let t = dir.join(n); let size = |p: &Path| std::fs::metadata(p).map(|m| m.len()).ok(); if size(&t).is_some() && size(&t) == size(f) { return Ok(None); }
    let t = crate::save::free_name(&t); crate::extra::copy_file(f, &t)?; Ok(Some(t))
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn clouds_are_found_and_photos_go_there_once() {
        let d = std::env::temp_dir().join(format!("pes-cloud-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); for x in ["Dropbox", "Google Drive/My Drive", "Library/CloudStorage/GoogleDrive-me@x.y/Mon Drive", "Library/CloudStorage/Box-Box"] { std::fs::create_dir_all(d.join(x)).unwrap(); }
        let mut v = vec![]; in_home(&mut v, &d); let n: Vec<&str> = v.iter().map(|c| c.name.as_str()).collect(); assert!(n.contains(&"Dropbox") && n.contains(&"Box") && n.iter().filter(|x| **x == "Google Drive").count() == 2, "{n:?}"); assert!(v.iter().any(|c| c.dir.ends_with("Mon Drive")));
        assert_eq!(dropbox(r#"{"personal":{"path":"/a/Dropbox","host":1},"business":{"path":"/b"}}"#).len(), 2); assert!(dropbox("x").is_empty());
        let f = d.join("1.jpg"); std::fs::write(&f, b"one").unwrap(); let to = d.join("Dropbox").join(clean("Photos/2027: a?")); assert!(!to.to_string_lossy()[d.to_string_lossy().len()..].contains(['?', ':'])); assert!(put(&f, &to).unwrap().is_some()); assert!(put(&f, &to).unwrap().is_none()); std::fs::write(&f, b"another").unwrap(); let p = put(&f, &to).unwrap().unwrap(); assert_ne!(p.file_name(), f.file_name()); assert_eq!(std::fs::read_dir(&to).unwrap().count(), 2); std::fs::remove_dir_all(d).unwrap();
    }
}

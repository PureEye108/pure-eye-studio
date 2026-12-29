//! Gets the better subject finder, only when the user presses the button. It uses the download program of the system (curl).
use std::{path::Path, process::{Command, Stdio}, sync::{atomic::{AtomicBool, AtomicU64, Ordering::SeqCst}, Arc, Mutex}, time::Duration};
const FROM: &str = "https://github.com/danielgatis/rembg/releases/download/v0.0.0/isnet-general-use.onnx";
const SIZE: u64 = 178_648_008; const SUM: &str = "60920e99c45464f2ba57bee2ad08c919a52bbf852739e96947fbb4358c0d964a";
#[derive(Default)] pub struct Progress { done: AtomicU64, end: AtomicBool, pub stop: AtomicBool, err: Mutex<Option<String>> }
impl Progress { pub fn share(&self) -> f32 { self.done.load(SeqCst) as f32 / SIZE as f32 } pub fn ended(&self) -> bool { self.end.load(SeqCst) } pub fn result(&self) -> Result<(), String> { match self.err.lock().unwrap().clone() { Some(e) => Err(e), None => Ok(()) } } }
pub fn start() -> Arc<Progress> { let p = Arc::new(Progress::default()); let q = p.clone(); std::thread::spawn(move || { if let Err(e) = get(&q) { *q.err.lock().unwrap() = Some(e); } q.end.store(true, SeqCst); }); p }
fn get(p: &Progress) -> Result<(), String> {
    let dir = crate::store::data_dir(); std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?; let part = dir.join("subject-large.part"); let mut c = Command::new(if cfg!(windows) { "curl.exe" } else { "curl" }); c.args(["-L", "--fail", "--silent", "--retry", "3", "-C", "-", "-o"]).arg(&part).arg(FROM).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)] { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); } let mut c = c.spawn().map_err(|e| e.to_string())?; let len = |f: &Path| std::fs::metadata(f).map(|m| m.len()).unwrap_or(0);
    while c.try_wait().map_err(|e| e.to_string())?.is_none() { p.done.store(len(&part), SeqCst); if p.stop.load(SeqCst) { let _ = c.kill(); let _ = c.wait(); return Err(crate::lang::t("Stopped. It goes on from here next time.").into()); } std::thread::sleep(Duration::from_millis(200)); }
    use sha2::Digest; let d = std::fs::read(&part).map_err(|_| crate::lang::t("The download did not work. Is there internet?"))?; if sha2::Sha256::digest(&d).iter().map(|b| format!("{b:02x}")).collect::<String>() != SUM { if d.len() as u64 >= SIZE { let _ = std::fs::remove_file(&part); } return Err(crate::lang::t("The download did not work. Is there internet?").into()); } std::fs::rename(&part, dir.join(super::mask::BIG)).map_err(|e| e.to_string())
}

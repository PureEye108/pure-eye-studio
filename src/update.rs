//! New versions of the program. Only after a yes it asks once a day whether there is one; it is fetched after a second yes, checked file by file,
//! and put in the place of the old one when the program closes. If one step fails, the old files come back. Photos, settings and edits lie elsewhere and are not touched.
use crate::{fetch, lang, lang::t, store};
use serde::Deserialize;
use std::{collections::BTreeMap, io::{Read, Write}, path::{Component, Path, PathBuf}, sync::{atomic::{AtomicBool, Ordering::SeqCst}, Mutex}, time::Duration};

/// The public keys of the maker, one in every line. Only a list that was signed with one of the secret keys is used, so nobody else can send a program to the users, also not somebody who got into the GitHub account.
/// A second, spare key is there for the day when the first one is lost. The secret keys are never in this repository. See make/sign.py.
const KEYS: &str = include_str!("../assets/update-keys.txt");
fn keys(s: &str) -> Vec<ed25519_dalek::VerifyingKey> { s.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).filter_map(|l| ed25519_dalek::VerifyingKey::from_bytes(&bytes(l)?).ok()).collect() }
fn bytes<const N: usize>(s: &str) -> Option<[u8; N]> { let s = s.trim(); if s.len() != N * 2 || !s.is_ascii() { return None; } let mut o = [0; N]; for (i, b) in o.iter_mut().enumerate() { *b = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()?; } Some(o) }
/// Is this list signed by the maker, and for this build? The name of the build is part of what is signed, so a list for the Viewer cannot be given to the Studio.
fn signed(keys: &[ed25519_dalek::VerifyingKey], kind: &str, list: &[u8], sig: &str) -> bool {
    let Some(s) = bytes::<64>(sig) else { return false }; let s = ed25519_dalek::Signature::from_bytes(&s); let mut m = format!("pure-eye-update {kind}\n").into_bytes(); m.extend(list); keys.iter().any(|k| k.verify_strict(&m, &s).is_ok())
}
const FROM: &str = "https://github.com/PureEye108/pure-eye-studio/releases/latest/download/";
/// Files that wait to be deleted have this ending: a program that runs can be renamed, not deleted.
const OLD: &str = ".before-update";
pub const HERE: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Deserialize, Debug, PartialEq)]
pub struct One { /// the path below the folder of the program, with /
    pub path: String, pub sum: String, pub pack: String, #[serde(default)] pub run: bool }
#[derive(Clone, Deserialize, Debug, PartialEq)]
pub struct Pack { pub url: String, pub size: u64, pub sum: String }
/// What a release says about itself: its files, and the packs they come in. A pack that did not change keeps its old address.
#[derive(Clone, Deserialize, Debug, PartialEq)]
pub struct List { pub version: String, pub files: Vec<One>, pub packs: BTreeMap<String, Pack>, #[serde(default)] pub news: BTreeMap<String, Vec<String>> }
impl List {
    /// What is new, in the language of the program if it is there.
    pub fn words(&self) -> Vec<String> { self.news.get(lang::code()).or_else(|| self.news.get("en")).cloned().unwrap_or_default() }
}
#[derive(Clone, Debug, PartialEq)]
pub enum State { Idle, Looking, /// this is the newest version
    Newest, /// a new version, and how many bytes have to be fetched
    New(List, u64), Loading(f32), Ready(List), Failed(String) }
static NOW: Mutex<State> = Mutex::new(State::Idle);
static HALT: AtomicBool = AtomicBool::new(false);
/// While files change places nothing may end the program.
pub static AT_WORK: AtomicBool = AtomicBool::new(false);
pub fn state() -> State { NOW.lock().unwrap_or_else(|e| e.into_inner()).clone() }
fn set(s: State) { *NOW.lock().unwrap_or_else(|e| e.into_inner()) = s; }
pub fn rest() { if !busy() { set(State::Idle); } }
pub fn busy() -> bool { matches!(state(), State::Looking | State::Loading(_)) }
pub fn stop() { HALT.store(true, SeqCst); }

/// Which build this is. None: there are no updates for it (the Store brings its own).
pub fn kind() -> Option<String> {
    if crate::link::in_store() || keys(KEYS).is_empty() { return None; }
    let s = match (std::env::consts::OS, std::env::consts::ARCH) { ("windows", "x86_64") => "windows-x64", ("linux", "x86_64") => "linux-x64", ("linux", "aarch64") => "linux-arm64", ("macos", "aarch64") => "mac-apple", ("macos", "x86_64") => "mac-intel", _ => return None };
    Some(format!("{}-{s}", if store::VIEWER { "Viewer" } else { "Studio" }))
}
/// The folder whose files are replaced: that of the program, on a Mac "Contents" of the app.
fn root() -> Option<PathBuf> { if let Some(d) = std::env::var_os("PVAI_UPDATE_ROOT") { return Some(d.into()); } if store::lent().is_some() { return None; } let d = store::home()?; if cfg!(target_os = "macos") && d.ends_with("Resources") { return d.parent().map(Path::to_path_buf); } Some(d) }
fn tub(root: &Path) -> PathBuf { root.join(".update") }

fn numbers(v: &str) -> Option<[u32; 3]> { let mut p = v.trim().trim_start_matches('v').split('.'); let r = [p.next()?.parse().ok()?, p.next()?.parse().ok()?, p.next()?.parse().ok()?]; p.next().is_none().then_some(r) }
pub fn newer(a: &str, b: &str) -> bool { matches!((numbers(a), numbers(b)), (Some(a), Some(b)) if a > b) }
/// Only plain names below the folder: no "..", no drive, no beginning with a slash.
fn plain(p: &str) -> bool { !p.is_empty() && !p.contains(['\\', ':', '\0']) && !p.ends_with(OLD) && Path::new(p).components().all(|c| matches!(c, Component::Normal(_))) && !p.starts_with(".update") }
fn hex(s: &str) -> bool { s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) }
fn sound(l: &List) -> bool { numbers(&l.version).is_some() && !l.files.is_empty() && l.files.iter().all(|f| plain(&f.path) && hex(&f.sum) && l.packs.contains_key(&f.pack)) && l.packs.iter().all(|(n, p)| n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') && hex(&p.sum) && p.size > 0 && p.size < 4_000_000_000 && (p.url.starts_with("https://github.com/PureEye108/") || std::env::var_os("PVAI_UPDATE").is_some())) }
pub fn sum(p: &Path) -> Option<String> { use sha2::Digest; let mut f = std::fs::File::open(p).ok()?; let mut h = sha2::Sha256::new(); let mut b = vec![0u8; 1 << 20]; loop { let n = f.read(&mut b).ok()?; if n == 0 { break; } h.update(&b[..n]); } Some(h.finalize().iter().map(|x| format!("{x:02x}")).collect()) }
/// The files that are not here yet, or are different.
fn lacking<'a>(l: &'a List, root: &Path) -> Vec<&'a One> { l.files.iter().filter(|f| sum(&root.join(&f.path)).as_deref() != Some(&f.sum)).collect() }
fn need(l: &List, root: &Path) -> Vec<String> { let mut v: Vec<String> = lacking(l, root).into_iter().map(|f| f.pack.clone()).collect(); v.sort(); v.dedup(); v }

/// Fetches a small file. By way of a file, with the same call as the packs: GitHub answers with a new address, and that has to be followed.
fn small(url: &str) -> Result<Vec<u8>, String> {
    let f = store::data_dir().join("update-list.json"); let _ = std::fs::remove_file(&f); let mut c = fetch::load(url, &f).map_err(|e| e.to_string())?; let mut ok = None;
    for _ in 0..450 { if let Some(s) = c.try_wait().map_err(|e| e.to_string())? { ok = Some(s); break; } std::thread::sleep(Duration::from_millis(100)); } if ok.is_none() { let _ = c.kill(); let _ = c.wait(); }
    let s = std::fs::read(&f); let _ = std::fs::remove_file(&f); if !ok.is_some_and(|s| s.success()) { return Err("no answer".into()); } s.map_err(|e| e.to_string())
}
fn list() -> Result<List, String> {
    let k = kind().ok_or("no updates for this build")?; let from = std::env::var("PVAI_UPDATE").unwrap_or_else(|_| FROM.into());
    let ks = keys(KEYS); if ks.is_empty() { return Err("this build has no key for updates".into()); }
    let s = small(&format!("{from}update-{k}.json"))?; let g = small(&format!("{from}update-{k}.json.sig"))?; if !signed(&ks, &k, &s, &String::from_utf8_lossy(&g)) { return Err("the list of the update is not signed by the maker".into()); }
    let l: List = serde_json::from_slice(&s).map_err(|e| e.to_string())?; if !sound(&l) { return Err("the list of the update is not in order".into()); } Ok(l)
}
/// Is there a new version? `quiet`: nothing is said when the question cannot be asked.
pub fn look(quiet: bool) {
    { let mut n = NOW.lock().unwrap_or_else(|e| e.into_inner()); if matches!(*n, State::Looking | State::Loading(_) | State::Ready(_)) { return; } *n = State::Looking; }
    std::thread::spawn(move || set(match list() {
        Ok(l) if newer(&l.version, HERE) => { let n = root().map(|r| need(&l, &r).iter().filter_map(|p| l.packs.get(p)).map(|p| p.size).sum()).unwrap_or(0); State::New(l, n) }
        Ok(_) => if quiet { State::Idle } else { State::Newest },
        Err(e) => { store::log(&format!("looking for a new version: {e}")); if quiet { State::Idle } else { State::Failed(t("The program could not ask for a new version. Check the internet connection.").into()) } }
    }));
}
pub fn start(l: List) {
    { let mut n = NOW.lock().unwrap_or_else(|e| e.into_inner()); if matches!(*n, State::Looking | State::Loading(_)) { return; } *n = State::Loading(0.0); } HALT.store(false, SeqCst);
    std::thread::spawn(move || set(match root().ok_or_else(|| "no folder".to_string()).and_then(|r| get(&l, &r)) { Ok(true) => State::Ready(l), Ok(false) => State::Idle, Err(e) => { store::log(&format!("update: {e}")); State::Failed(e) } }));
}
/// Fetches what is missing, checks it and lays it ready. false: stopped by the user.
fn get(l: &List, root: &Path) -> Result<bool, String> {
    let no = || t("The download did not work. Check the internet connection and the free space on the disk, then try again.").to_string();
    if plan_file(root).exists() { return Err("the last change was cut off; close the program and start it again".into()); } let d = tub(root); let full = d.join("new"); let _ = std::fs::remove_dir_all(&full);
    std::fs::create_dir_all(&full).and_then(|_| std::fs::write(d.join("try"), b"x")).map_err(|e| format!("{} ({e})", t("The program may not change its own folder. Please get the new version from the web page.")))?; let _ = std::fs::remove_file(d.join("try"));
    let miss = lacking(l, root); let packs = need(l, root); let all: u64 = packs.iter().map(|p| l.packs[p].size).sum::<u64>().max(1); let mut done = 0u64;
    for n in &packs {
        let p = &l.packs[n]; let f = d.join(format!("{n}-{}.zip", &p.sum[..12])); let len = || std::fs::metadata(&f).map(|m| m.len()).unwrap_or(0); if len() > p.size { let _ = std::fs::remove_file(&f); }
        for turn in 0..3 {
            if len() == p.size { break; } let mut c = fetch::load(&p.url, &f).map_err(|_| no())?;
            loop { if HALT.load(SeqCst) { let _ = c.kill(); let _ = c.wait(); return Ok(false); } set(State::Loading((done + len().min(p.size)) as f32 / all as f32 * 0.96)); if c.try_wait().map_err(|e| e.to_string())?.is_some() { break; } std::thread::sleep(Duration::from_millis(200)); }
            if len() != p.size { if turn == 2 { return Err(no()); } std::thread::sleep(Duration::from_secs(2)); }
        }
        if sum(&f).as_deref() != Some(&p.sum) { let _ = std::fs::remove_file(&f); return Err(t("The download was damaged. Please try again.").into()); } done += p.size; if HALT.load(SeqCst) { return Ok(false); }
        unpack(&f, &miss.iter().filter(|x| &x.pack == n).copied().collect::<Vec<_>>(), &full)?; set(State::Loading(done as f32 / all as f32 * 0.96));
    }
    for f in &miss { if sum(&full.join(&f.path)).as_deref() != Some(&f.sum) { return Err(t("The download was damaged. Please try again.").into()); } }
    // the new program must be able to start on this computer, otherwise the old one stays
    if let Some(f) = miss.iter().find(|f| f.run) { let r = says(&full.join(&f.path)); if r.as_deref() != Some(&l.version) { return Err(format!("{} ({})", t("The new version does not start on this computer. The old one stays."), r.unwrap_or_else(|| "-".into()))); } }
    Ok(true)
}
/// Takes only the files that are wanted out of a pack.
fn unpack(z: &Path, want: &[&One], to: &Path) -> Result<(), String> {
    let mut z = zip::ZipArchive::new(std::fs::File::open(z).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    for f in want {
        let mut r = z.by_name(&f.path).map_err(|e| format!("{}: {e}", f.path))?; let p = to.join(&f.path); if let Some(d) = p.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
        let mut o = std::fs::File::create(&p).map_err(|e| e.to_string())?; std::io::copy(&mut r, &mut o).and_then(|_| o.flush()).map_err(|e| format!("{}: {e}", f.path))?;
        #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; let old = r.unix_mode().unwrap_or(0o644); let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(if f.run { 0o755 } else { 0o644 | (old & 0o111) })); }
    }
    Ok(())
}
/// Starts a program with --version and reads the answer. It gets ten seconds.
fn says(p: &Path) -> Option<String> {
    let mut c = std::process::Command::new(p); c.arg("--version").stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()); let mut c = crate::film::util::quiet(c).spawn().map_err(|e| store::log(&format!("the new version: {e}"))).ok()?;
    for _ in 0..100 { if c.try_wait().ok()?.is_some() { let mut s = String::new(); c.stdout.take()?.read_to_string(&mut s).ok()?; return Some(s.trim().to_string()); } std::thread::sleep(Duration::from_millis(100)); } let _ = c.kill(); let _ = c.wait(); None
}
// ---------- changing places ----------
// A computer can stop at any moment. So: first everything is checked and the plan is written down; then the files only get other names, the program itself as the last one.
// When a plan is still there at the next start, the change was cut off: if the old program is running, all old files come back; if the new one is running, everything was done.
#[derive(Clone, serde::Serialize, Deserialize, Debug)]
struct Plan { version: String, /// (path below the folder of the program, there was an old file)
    files: Vec<(String, bool)> }
fn plan_file(root: &Path) -> PathBuf { tub(root).join("plan.json") }
fn aside(p: &Path) -> PathBuf { let mut s = p.as_os_str().to_owned(); s.push(OLD); PathBuf::from(s) }
/// Only one window at a time may touch the files. The system opens the lock by itself when a program ends, in whatever way.
fn lock(root: &Path) -> Option<std::fs::File> { let f = std::fs::File::options().create(true).truncate(false).write(true).open(root.join(".update-lock")).ok()?; f.try_lock().ok()?; Some(f) }
fn to_disk(p: &Path) { if let Ok(f) = std::fs::File::options().write(true).open(p) { let _ = f.sync_all(); } #[cfg(unix)] if let Some(d) = p.parent().and_then(|d| std::fs::File::open(d).ok()) { let _ = d.sync_all(); } }
/// Gives every file its old place again. Can be done twice, and after any step.
fn back(p: &Plan, root: &Path) -> bool {
    let new = tub(root).join("new"); let mut good = true;
    for (f, was) in p.files.iter().rev() { let to = root.join(f); let a = aside(&to);
        if *was { if a.exists() { if to.exists() && std::fs::remove_file(&to).is_err() { good = false; continue; } good &= std::fs::rename(&a, &to).is_ok(); } }
        else if to.exists() && !new.join(f).exists() { good &= std::fs::remove_file(&to).is_ok(); } }
    good
}
/// Puts the files that lie ready into their places. The old ones are only renamed; when one step fails, everything goes back.
fn swap(l: &List, root: &Path) -> Result<(), String> {
    let _lock = lock(root).ok_or("another window of the program is changing the files")?; let new = tub(root).join("new"); let mut files = vec![];
    let mut all: Vec<&One> = l.files.iter().collect(); all.sort_by_key(|f| f.run);
    for f in all { let from = new.join(&f.path); if !from.is_file() { continue; } if sum(&from).as_deref() != Some(&f.sum) { return Err(format!("{} is damaged", f.path)); } to_disk(&from); let to = root.join(&f.path); let was = to.exists(); if was { let _ = std::fs::remove_file(aside(&to)); } files.push((f.path.clone(), was)); }
    let p = Plan { version: l.version.clone(), files }; let t = tub(root).join("plan.new"); std::fs::write(&t, serde_json::to_vec(&p).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?; to_disk(&t); std::fs::rename(&t, plan_file(root)).map_err(|e| e.to_string())?; to_disk(&plan_file(root));
    let r = (|| -> Result<(), String> {
        for (f, was) in &p.files {
            let (from, to) = (new.join(f), root.join(f)); if let Some(d) = to.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
            if *was { std::fs::rename(&to, aside(&to)).map_err(|e| format!("{f}: {e}"))?; } std::fs::rename(&from, &to).map_err(|e| format!("{f}: {e}"))?;
        }
        Ok(())
    })();
    if let Err(e) = r { if back(&p, root) { let _ = std::fs::remove_file(plan_file(root)); } return Err(e); }
    // a Mac wants a new seal after files of an app were changed
    #[cfg(target_os = "macos")] if root.ends_with("Contents") { if let Some(a) = root.parent() { let ok = std::process::Command::new("codesign").args(["--force", "-s", "-"]).arg(a).status().is_ok_and(|s| s.success()); if !ok { store::log("update: the app could not be sealed again"); } } }
    let _ = std::fs::remove_file(plan_file(root)); let _ = std::fs::remove_dir_all(tub(root)); Ok(())
}
/// At the very beginning, before any library is loaded: was the last change cut off?
pub fn mend() { if let Some(r) = root() { mend_in(&r, HERE); } }
fn mend_in(root: &Path, here: &str) {
    let f = plan_file(root); if !f.is_file() { return; } let Some(_lock) = lock(root) else { return };
    let p = std::fs::read(&f).ok().and_then(|d| serde_json::from_slice::<Plan>(&d).ok()).filter(|p| p.files.iter().all(|x| plain(&x.0))); let Some(p) = p else { let _ = std::fs::remove_file(&f); return };
    if p.version == here { store::log("the update was cut off at its end; it is complete"); } else if back(&p, root) { store::log("the update was cut off; the old version is complete again"); } else { store::log("the update was cut off, and not every old file could come back; the next start tries again"); return; }
    let _ = std::fs::remove_file(&f); let _ = std::fs::remove_dir_all(tub(root));
}
/// When the program closes: the new version goes into its place. `again`: it starts at once.
pub fn finish(again: bool) {
    let State::Ready(l) = state() else { return }; let Some(r) = root() else { return };
    AT_WORK.store(true, SeqCst); let s = swap(&l, &r); AT_WORK.store(false, SeqCst);
    match s { Ok(()) => { store::log(&format!("updated from {HERE} to {}", l.version)); set(State::Idle); } Err(e) => { store::log(&format!("update not done, the old version stays: {e}")); return; } }
    // not current_exe(): on Linux that is the old file under its new name
    if again { let p = l.files.iter().find(|f| f.run).map(|f| r.join(&f.path)).filter(|p| p.is_file()).or_else(|| std::env::current_exe().ok()); if let Some(p) = p { if let Err(e) = std::process::Command::new(p).spawn() { store::log(&format!("the new version could not be started: {e}")); } } }
}
/// At the start: takes the old files away, which could not be deleted while they were running.
pub fn tidy() {
    let Some(r) = root() else { return }; if plan_file(&r).exists() { return; } std::thread::spawn(move || {
        fn go(d: &Path, deep: u8, l: &mut Vec<PathBuf>) { if let Ok(r) = std::fs::read_dir(d) { for e in r.flatten() { let p = e.path(); if e.file_type().is_ok_and(|t| t.is_dir()) { if deep > 0 { go(&p, deep - 1, l); } } else if p.to_string_lossy().ends_with(OLD) { l.push(p); } } } }
        let mut l = vec![]; go(&r, 3, &mut l); for _ in 0..20 { if l.is_empty() { break; } if let Some(_lock) = lock(&r).filter(|_| !plan_file(&r).exists()) { l.retain(|p| std::fs::remove_file(p).is_err() && p.exists()); } std::thread::sleep(Duration::from_secs(1)); }
    });
}
/// For tests without a window.
pub fn by_hand() -> Result<String, String> {
    look(false); loop { match state() { State::New(l, n) => { println!("new {} {n}", l.version); start(l); } State::Ready(l) => { finish(false); return Ok(if state() == State::Idle { format!("updated to {}", l.version) } else { return Err("the old version stays".into()) }); } State::Newest => return Ok("this is the newest version".into()), State::Failed(e) => return Err(e), _ => std::thread::sleep(Duration::from_millis(100)) } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};
    fn two(d: &Path) -> List { let _ = std::fs::remove_dir_all(d); let new = d.join(".update/new"); put(&d.join("prog"), "old"); put(&d.join("big.dll"), "old dll"); put(&new.join("prog"), "new"); put(&new.join("big.dll"), "new dll"); put(&new.join("more.txt"), "more"); let mut l = List { version: "9.0.0".into(), files: vec![of("prog", &new, "a"), of("big.dll", &new, "a"), of("more.txt", &new, "a")], packs: Default::default(), news: Default::default() }; l.files[0].run = true; l }
    #[test] fn this_build_can_update() { assert_eq!(keys(KEYS).len(), 2, "assets/update-keys.txt: the main and the spare key"); }
    #[test] fn only_the_maker_can_sign() {
        let (me, spare, thief) = (SigningKey::from_bytes(&[7; 32]), SigningKey::from_bytes(&[8; 32]), SigningKey::from_bytes(&[9; 32])); let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>(); let ks = keys(&format!("# a note\n{}\n\n {} \nnonsense", hex(me.verifying_key().as_bytes()), hex(spare.verifying_key().as_bytes()))); assert_eq!(ks.len(), 2);
        let sign = |k: &SigningKey, kind: &str, l: &[u8]| hex(&k.sign(&[format!("pure-eye-update {kind}\n").as_bytes(), l].concat()).to_bytes()); let l = b"{}"; let good = sign(&me, "Studio-windows-x64", l);
        assert!(signed(&ks, "Studio-windows-x64", l, &(good.clone() + "\n")) && signed(&ks, "Studio-windows-x64", l, &sign(&spare, "Studio-windows-x64", l)));
        assert!(!signed(&ks, "Studio-windows-x64", b"{ }", &good) && !signed(&ks, "Viewer-windows-x64", l, &good) && !signed(&ks, "Studio-windows-x64", l, &sign(&thief, "Studio-windows-x64", l)) && !signed(&ks, "Studio-windows-x64", l, "") && !signed(&[], "Studio-windows-x64", l, &good));
    }
    /// The computer stops after every single step of the change, one after the other; the next start must always find a whole program.
    #[test] fn a_power_cut_at_any_step() {
        let d = std::env::temp_dir().join(format!("pes-cut-{}", std::process::id())); let rd = |p: &str| std::fs::read_to_string(d.join(p)).unwrap_or_default();
        for cut in 0..=5 {
            let l = two(&d); let new = d.join(".update/new"); let p = Plan { version: l.version.clone(), files: vec![("big.dll".into(), true), ("more.txt".into(), false), ("prog".into(), true)] }; std::fs::write(plan_file(&d), serde_json::to_vec(&p).unwrap()).unwrap();
            let mut steps: Vec<(PathBuf, PathBuf)> = vec![]; for (f, was) in &p.files { let to = d.join(f); if *was { steps.push((to.clone(), aside(&to))); } steps.push((new.join(f), to)); } assert_eq!(steps.len(), 5);
            for (a, b) in &steps[..cut] { std::fs::rename(a, b).unwrap(); }
            // what is running at the next start: the new program only after the last step. (After step 4 the program has no name for a moment; the old one lies beside it.)
            let here = if cut == 5 { "9.0.0" } else { "1.0.0" }; mend_in(&d, here); mend_in(&d, here);
            if cut == 5 { assert_eq!((rd("prog"), rd("big.dll"), rd("more.txt")), ("new".into(), "new dll".into(), "more".into())); } else { assert_eq!((rd("prog"), rd("big.dll"), rd("more.txt")), ("old".into(), "old dll".into(), String::new()), "cut {cut}"); } assert!(!d.join(".update").exists());
        }
        // the program itself is the last one, and nobody else may come in between
        let l = two(&d); { let _k = lock(&d).unwrap(); assert!(swap(&l, &d).is_err() && rd("prog") == "old"); } swap(&l, &d).unwrap(); assert_eq!((rd("prog"), rd("big.dll")), ("new".into(), "new dll".into())); let _ = std::fs::remove_dir_all(&d);
    }
    fn put(p: &Path, s: &str) { std::fs::create_dir_all(p.parent().unwrap()).unwrap(); std::fs::write(p, s).unwrap(); }
    fn of(p: &str, d: &Path, pack: &str) -> One { One { path: p.into(), sum: sum(&d.join(p)).unwrap(), pack: pack.into(), run: false } }
    #[test] fn versions() { assert!(newer("1.10.0", "1.9.9") && newer("2.0.0", "1.99.99") && !newer("1.7.0", "1.7.0") && !newer("1.6.9", "1.7.0") && !newer("abc", "1.0.0") && !newer("1.8", "1.0.0")); }
    #[test] fn only_plain_names() { for p in ["a.exe", "languages/vi.txt", "film/tools/ffmpeg"] { assert!(plain(p), "{p}"); } for p in ["", "../a", "/etc/x", "a/../../b", "C:/x", "a\\b", ".update/new/a", "x.before-update"] { assert!(!plain(p), "{p}"); } }
    #[test] fn puts_new_files_in_place_and_goes_back() {
        let d = std::env::temp_dir().join(format!("pes-update-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); let new = d.join(".update/new");
        put(&d.join("prog"), "old"); put(&d.join("languages/vi.txt"), "cu"); put(&d.join("photo.NEF.develop"), "mine"); put(&new.join("prog"), "new"); put(&new.join("languages/vi.txt"), "moi"); put(&new.join("languages/xx.txt"), "more");
        let mut l = List { version: "9.0.0".into(), files: vec![of("prog", &new, "a"), of("languages/vi.txt", &new, "a"), of("languages/xx.txt", &new, "a")], packs: Default::default(), news: Default::default() }; assert_eq!(lacking(&l, &d).len(), 3);
        // the last file is damaged: everything stays as it was
        let good = l.files[2].sum.clone(); l.files[2].sum = "0".repeat(64); assert!(swap(&l, &d).is_err()); let rd = |p: &str| std::fs::read_to_string(d.join(p)).unwrap(); assert_eq!((rd("prog").as_str(), rd("languages/vi.txt").as_str()), ("old", "cu")); assert!(!d.join("languages/xx.txt").exists());
        l.files[2].sum = good; put(&new.join("prog"), "new"); put(&new.join("languages/vi.txt"), "moi"); swap(&l, &d).unwrap(); assert_eq!((rd("prog").as_str(), rd("languages/vi.txt").as_str(), rd("languages/xx.txt").as_str(), rd("photo.NEF.develop").as_str()), ("new", "moi", "more", "mine"));
        assert!(d.join("prog.before-update").exists() && !d.join(".update").exists() && lacking(&l, &d).is_empty()); let _ = std::fs::remove_dir_all(&d);
    }
}

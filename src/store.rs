//! Remembers thumbnails, file information, tags and settings between starts.
use crate::meta::Info;
use rusqlite::{params, Connection, OptionalExtension};
use std::{collections::HashSet, path::{Path, PathBuf}, sync::Mutex};

/// When the old folder cannot be moved (a program has it open), the files in it are copied; larger folders such as the AI stay.
fn copy_small(a: &std::path::Path, b: &std::path::Path) -> std::io::Result<()> { std::fs::create_dir_all(b)?; for f in std::fs::read_dir(a)?.flatten() { if f.path().is_file() { std::fs::copy(f.path(), b.join(f.file_name()))?; } } Ok(()) }
/// The small sister program: it looks at photos and names birds. No chat, no RAW editor, no layers, no films.
pub const VIEWER: bool = cfg!(feature = "viewer");
pub const NAME: &str = if VIEWER { "Pure Eye Viewer" } else { "Pure Eye Studio" };
/// The name without spaces, for the system.
pub const ID: &str = if VIEWER { "PureEyeViewer" } else { "PureEyeStudio" };
pub const LOW: &str = if VIEWER { "pure-eye-viewer" } else { "pure-eye-studio" };
/// Where the app keeps its own files. A folder "data" beside the program makes it portable.
pub fn data_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("PVAI_DATA") { return d.into(); }
    if let Some(d) = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join("data"))) { if d.is_dir() { return d; } }
    let h = |k: &str| std::env::var_os(k).map(PathBuf::from);
    let d = if cfg!(windows) { h("LOCALAPPDATA").map(|d| d.join(NAME)) } else if cfg!(target_os = "macos") { h("HOME").map(|d| d.join("Library/Application Support").join(NAME)) } else { h("XDG_DATA_HOME").or_else(|| h("HOME").map(|d| d.join(".local/share"))).map(|d| d.join(LOW)) };
    if let Some(d) = &d { // until 1.2.0 the program was called Pure Raw: its settings, names and AI move with it
        static ONCE: std::sync::Once = std::sync::Once::new(); ONCE.call_once(|| if !VIEWER && !d.exists() { let o = d.with_file_name(if cfg!(any(windows, target_os = "macos")) { "Pure Raw" } else { "pure-raw" }); if o.is_dir() && std::fs::rename(&o, d).is_err() { let _ = copy_small(&o, d); } }); }
    d.unwrap_or_else(std::env::temp_dir)
}
static SIMPLE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The user wants only the simple viewer: no AI, no bird names, no internet.
pub fn simple() -> bool { SIMPLE.load(std::sync::atomic::Ordering::Relaxed) }
/// A test version in the folder `test/next` of the program uses the large files of the program above it, so they are not copied. Such a version does not update itself and changes no links.
pub fn lent() -> Option<PathBuf> {
    static L: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    L.get_or_init(|| { let d = std::env::current_exe().ok()?.parent()?.to_path_buf(); if !d.ends_with("test/next") || d.join("models").is_dir() { return None; } let up = d.parent()?.parent()?.to_path_buf(); up.join("models").join("birds.dat").is_file().then_some(up) }).clone()
}
/// Where the parts of the program lie: beside it, or in the folder Resources of a Mac app.
pub fn home() -> Option<PathBuf> { if let Some(d) = lent() { return Some(d); } let d = { let e = std::env::current_exe().ok()?; /* a link to the program counts as the program itself */ let e = if cfg!(windows) { e } else { e.canonicalize().unwrap_or(e) }; e.parent()?.to_path_buf() }; let r = d.join("../Resources"); Some(if cfg!(target_os = "macos") && r.join("languages").is_dir() { r.canonicalize().unwrap_or(r) } else { d }) }
pub fn set_simple(on: bool) { SIMPLE.store(on, std::sync::atomic::Ordering::Relaxed); }
pub fn log(t: &str) {
    use std::io::Write;
    let f = data_dir().join("log.txt");
    if std::fs::metadata(&f).is_ok_and(|m| m.len() > 500_000) { let _ = std::fs::remove_file(&f); }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(f) { let _ = writeln!(f, "{t}"); }
}

/// One line of the life list.
#[derive(Clone, Debug, PartialEq)]
pub struct Found { pub path: PathBuf, pub id: u32, pub mine: bool, pub taken: i64, pub gps: Option<(f64, f64)> }
pub struct Store { db: Mutex<Connection>, mine: Mutex<Connection> }

/// Name, size and date of a file: if one changes, the thumbnail is made again.
pub fn key(p: &Path, size: u64, date: i64) -> String { format!("{}|{size}|{date}", p.display()) }

impl Store {
    pub fn open() -> Store {
        let d = data_dir(); let _ = std::fs::create_dir_all(&d);
        let f = d.join("cache-1.db");
        let make = |c: Connection| -> rusqlite::Result<Connection> {
            c.busy_timeout(std::time::Duration::from_secs(4))?;
            c.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=OFF;
                CREATE TABLE IF NOT EXISTS thumb(k TEXT PRIMARY KEY, j BLOB, used INTEGER);
                DROP TABLE IF EXISTS info; DROP TABLE IF EXISTS info2; DROP TABLE IF EXISTS bird1; CREATE TABLE IF NOT EXISTS info3(k TEXT PRIMARY KEY, j TEXT);
                CREATE TABLE IF NOT EXISTS sharp1(k TEXT PRIMARY KEY, j TEXT);
                CREATE TABLE IF NOT EXISTS tag(p TEXT PRIMARY KEY);
                CREATE TABLE IF NOT EXISTS own(d TEXT PRIMARY KEY, j TEXT);
                CREATE TABLE IF NOT EXISTS kind1(k TEXT PRIMARY KEY, j TEXT, pic BLOB); CREATE TABLE IF NOT EXISTS face1(k TEXT PRIMARY KEY, j TEXT);
                CREATE TABLE IF NOT EXISTS facepic(k TEXT, n INTEGER, pic BLOB, PRIMARY KEY(k, n));")?;
            Ok(c)
        };
        // what the user has written himself is kept in its own file, which is never thrown away
        let mine = |c: Connection| -> rusqlite::Result<Connection> {
            c.busy_timeout(std::time::Duration::from_secs(4))?;
            c.execute_batch("PRAGMA journal_mode=WAL; CREATE TABLE IF NOT EXISTS bird(p TEXT PRIMARY KEY, id INTEGER); CREATE TABLE IF NOT EXISTS copied(k TEXT PRIMARY KEY);
                CREATE TABLE IF NOT EXISTS face(p TEXT, n INTEGER, name TEXT, v BLOB, PRIMARY KEY(p, n)); CREATE INDEX IF NOT EXISTS face_name ON face(name);
                CREATE TABLE IF NOT EXISTS learn(p TEXT PRIMARY KEY, id INTEGER, v BLOB, at INTEGER); CREATE TABLE IF NOT EXISTS found(p TEXT PRIMARY KEY, id INTEGER, mine INTEGER, taken INTEGER, lat REAL, lon REAL);
                CREATE TABLE IF NOT EXISTS place(p TEXT PRIMARY KEY, city TEXT, land TEXT, lat REAL, lon REAL, hand INTEGER, taken INTEGER); CREATE TABLE IF NOT EXISTS city(name TEXT, land TEXT, lat REAL, lon REAL, PRIMARY KEY(name, land));")?;
            Ok(c)
        };
        // a damaged store is simply made new
        let c = Connection::open(&f).and_then(make).or_else(|_| { let _ = std::fs::remove_file(&f); Connection::open(&f).and_then(make) }).or_else(|_| Connection::open_in_memory().and_then(make)).expect("sqlite");
        let m = Connection::open(d.join("names-1.db")).and_then(mine).or_else(|e| { log(&format!("names-1.db: {e}")); Connection::open_in_memory().and_then(mine) }).expect("sqlite");
        Store { db: Mutex::new(c), mine: Mutex::new(m) }
    }
    fn db(&self) -> std::sync::MutexGuard<'_, Connection> { self.db.lock().unwrap_or_else(|e| e.into_inner()) }
    pub fn thumb(&self, k: &str) -> Option<Vec<u8>> { self.db().prepare_cached("SELECT j FROM thumb WHERE k=?").ok()?.query_row([k], |r| r.get(0)).optional().ok()? }
    pub fn put_thumb(&self, k: &str, j: &[u8]) { let _ = self.db().execute("INSERT OR REPLACE INTO thumb VALUES(?,?,strftime('%s','now'))", params![k, j]); }
    pub fn info(&self, k: &str) -> Option<Info> { let t: String = self.db().prepare_cached("SELECT j FROM info3 WHERE k=?").ok()?.query_row([k], |r| r.get(0)).optional().ok()??; serde_json::from_str(&t).ok() }
    pub fn put_info(&self, k: &str, i: &Info) { let _ = self.db().execute("INSERT OR REPLACE INTO info3 VALUES(?,?)", params![k, serde_json::to_string(i).unwrap_or_default()]); }
    /// Result of the focus check, made once for every file.
    pub fn sharp(&self, k: &str) -> Option<crate::focus::Short> { let t: String = self.db().prepare_cached("SELECT j FROM sharp1 WHERE k=?").ok()?.query_row([k], |r| r.get(0)).optional().ok()??; serde_json::from_str(&t).ok() }
    pub fn put_sharp(&self, k: &str, s: &crate::focus::Short) { let _ = self.db().execute("INSERT OR REPLACE INTO sharp1 VALUES(?,?)", params![k, serde_json::to_string(s).unwrap_or_default()]); }
    fn json<T: serde::de::DeserializeOwned>(&self, q: &str, k: &str) -> Option<T> { let t: String = self.db().prepare_cached(q).ok()?.query_row([k], |r| r.get(0)).optional().ok()??; serde_json::from_str(&t).ok() }
    pub fn bird(&self, k: &str) -> Option<crate::know::Seen> { self.json("SELECT j FROM kind1 WHERE k=?", k) }
    pub fn put_bird(&self, k: &str, s: &crate::know::Seen, pic: &[u8]) { let _ = self.db().execute("INSERT OR REPLACE INTO kind1 VALUES(?,?,?)", params![k, serde_json::to_string(s).unwrap_or_default(), pic]); }
    pub fn bird_pic(&self, k: &str) -> Option<Vec<u8>> { self.db().query_row("SELECT pic FROM kind1 WHERE k=?", [k], |r| r.get(0)).optional().ok()? }
    pub fn faces(&self, k: &str) -> Option<Vec<crate::know::Face>> { self.json("SELECT j FROM face1 WHERE k=?", k) }
    pub fn put_faces(&self, k: &str, v: &[(crate::know::Face, Vec<u8>)]) { let f: Vec<_> = v.iter().map(|x| &x.0).collect(); let c = self.db(); let _ = c.execute("INSERT OR REPLACE INTO face1 VALUES(?,?)", params![k, serde_json::to_string(&f).unwrap_or_default()]); for (n, x) in v.iter().enumerate() { let _ = c.execute("INSERT OR REPLACE INTO facepic VALUES(?,?,?)", params![k, n as i64, x.1]); } }
    pub fn face_pic(&self, k: &str, n: usize) -> Option<Vec<u8>> { self.db().query_row("SELECT pic FROM facepic WHERE k=? AND n=?", params![k, n as i64], |r| r.get(0)).optional().ok()? }
    /// A file was changed by this app, but its picture is the same: what is known about it stays.
    pub fn same_picture(&self, old: &str, new: &str) { let c = self.db(); for t in ["sharp1", "kind1", "face1", "facepic"] { let _ = c.execute(&format!("UPDATE OR REPLACE {t} SET k=? WHERE k=?"), [new, old]); } }
    fn my(&self) -> std::sync::MutexGuard<'_, Connection> { self.mine.lock().unwrap_or_else(|e| e.into_inner()) }
    /// Birds that the user has named himself.
    pub fn copied(&self) -> Vec<String> { let c = self.my(); let Ok(mut s) = c.prepare("SELECT k FROM copied") else { return vec![] }; let v = s.query_map([], |r| r.get::<_, String>(0)).map(|r| r.flatten().collect()).unwrap_or_default(); v }
    pub fn add_copied(&self, v: &[String]) { let c = self.my(); for k in v { let _ = c.execute("INSERT OR IGNORE INTO copied VALUES(?)", [k]); } }
    pub fn my_birds(&self) -> std::collections::HashMap<PathBuf, u32> { let c = self.my(); let Ok(mut s) = c.prepare("SELECT p, id FROM bird") else { return Default::default() }; let v = s.query_map([], |r| Ok((PathBuf::from(r.get::<_, String>(0)?), r.get::<_, i64>(1)? as u32))).map(|r| r.flatten().collect()).unwrap_or_default(); v }
    pub fn set_bird(&self, p: &Path, id: Option<u32>) { let p = p.to_string_lossy(); let _ = match id { Some(i) => self.my().execute("INSERT OR REPLACE INTO bird VALUES(?,?)", params![p, i as i64]), None => self.my().execute("DELETE FROM bird WHERE p=?", [p]) }; }
    /// How a bird looks that the user has named: the app learns from it.
    pub fn learn(&self, p: &Path, id: u32, v: &[u8]) { let _ = self.my().execute("INSERT OR REPLACE INTO learn VALUES(?,?,?,strftime('%s','now'))", params![p.to_string_lossy(), id as i64, v]); }
    pub fn unlearn(&self, p: &Path) { let _ = self.my().execute("DELETE FROM learn WHERE p=?", [p.to_string_lossy()]); }
    /// The newest pictures of every bird that was named, at most 10 for one bird.
    pub fn learned(&self) -> Vec<(u32, Vec<i8>)> { let c = self.my(); let Ok(mut s) = c.prepare("SELECT id, v FROM (SELECT id, v, row_number() OVER (PARTITION BY id ORDER BY at DESC, rowid DESC) AS n FROM learn) WHERE n <= 10 LIMIT 4000") else { return vec![] }; let v = s.query_map([], |r| Ok((r.get::<_, i64>(0)? as u32, r.get::<_, Vec<u8>>(1)?.into_iter().map(|b| b as i8).collect()))).map(|r| r.flatten().collect()).unwrap_or_default(); v }
    /// The life list: every picture with a sure name. `id` u32::MAX takes the picture off the list.
    pub fn put_found(&self, l: &[Found]) { let mut c = self.my(); let Ok(t) = c.transaction() else { return }; for f in l { let p = f.path.to_string_lossy(); let _ = if f.id == u32::MAX { t.execute("DELETE FROM found WHERE p=?", [p]) } else { t.execute("INSERT OR REPLACE INTO found VALUES(?,?,?,?,?,?)", params![p, f.id as i64, f.mine, f.taken, f.gps.map(|g| g.0), f.gps.map(|g| g.1)]) }; } let _ = t.commit(); }
    pub fn found(&self) -> Vec<Found> { let c = self.my(); let Ok(mut s) = c.prepare("SELECT p, id, mine, taken, lat, lon FROM found") else { return vec![] }; let v = s.query_map([], |r| Ok(Found { path: PathBuf::from(r.get::<_, String>(0)?), id: r.get::<_, i64>(1)? as u32, mine: r.get(2)?, taken: r.get(3)?, gps: r.get::<_, Option<f64>>(4)?.zip(r.get::<_, Option<f64>>(5)?) })).map(|r| r.flatten().collect()).unwrap_or_default(); v }
    /// Faces that the user has named: file, number of the face, name ("" is nobody he wants to see), numbers of the face.
    pub fn my_faces(&self) -> Vec<(PathBuf, usize, String, Vec<i8>)> { let c = self.my(); let Ok(mut s) = c.prepare("SELECT p, n, name, v FROM face") else { return vec![] }; let v = s.query_map([], |r| Ok((PathBuf::from(r.get::<_, String>(0)?), r.get::<_, i64>(1)? as usize, r.get(2)?, r.get::<_, Vec<u8>>(3)?.into_iter().map(|b| b as i8).collect()))).map(|r| r.flatten().collect()).unwrap_or_default(); v }
    pub fn set_faces(&self, l: &[(PathBuf, usize, Option<String>, Vec<i8>)]) { let mut c = self.my(); let Ok(t) = c.transaction() else { return }; for (p, n, name, v) in l { let p = p.to_string_lossy(); let _ = match name { Some(x) => t.execute("INSERT OR REPLACE INTO face VALUES(?,?,?,?)", params![p, *n as i64, x, v.iter().map(|b| *b as u8).collect::<Vec<u8>>()]), None => t.execute("DELETE FROM face WHERE p=? AND n=?", params![p, *n as i64]) }; } let _ = t.commit(); }
    pub fn rename_person(&self, old: &str, new: &str) { let _ = self.my().execute("UPDATE face SET name=? WHERE name=?", [new, old]); }
    pub fn forget_people(&self) { let _ = self.my().execute_batch("DELETE FROM face; VACUUM;"); let _ = self.db().execute_batch("DELETE FROM face1; DELETE FROM facepic;"); }
    /// Where every photo was taken that the program has seen.
    pub fn places(&self) -> Vec<(PathBuf, crate::place::Spot)> { let c = self.my(); let Ok(mut s) = c.prepare("SELECT p, city, land, lat, lon, hand, taken FROM place") else { return vec![] }; let v = s.query_map([], |r| Ok((PathBuf::from(r.get::<_, String>(0)?), crate::place::Spot { city: r.get(1)?, land: r.get(2)?, at: r.get::<_, Option<f64>>(3)?.zip(r.get::<_, Option<f64>>(4)?), hand: r.get(5)?, taken: r.get(6)? }))).map(|r| r.flatten().collect()).unwrap_or_default(); v }
    pub fn put_places(&self, l: &[(PathBuf, Option<crate::place::Spot>)]) { let mut c = self.my(); let Ok(t) = c.transaction() else { return }; for (p, s) in l { let p = p.to_string_lossy(); let _ = match s { None => t.execute("DELETE FROM place WHERE p=?", [p]), Some(s) => t.execute("INSERT OR REPLACE INTO place VALUES(?,?,?,?,?,?,?)", params![p, s.city, s.land, s.at.map(|a| a.0), s.at.map(|a| a.1), s.hand, s.taken]) }; } let _ = t.commit(); }
    /// City folders that the user has made himself.
    pub fn cities(&self) -> Vec<crate::place::Town> { let c = self.my(); let Ok(mut s) = c.prepare("SELECT name, land, lat, lon FROM city") else { return vec![] }; let v = s.query_map([], |r| Ok(crate::place::Town { name: r.get(0)?, other: String::new(), land: r.get(1)?, at: r.get::<_, Option<f64>>(2)?.zip(r.get::<_, Option<f64>>(3)?) })).map(|r| r.flatten().collect()).unwrap_or_default(); v }
    pub fn put_city(&self, t: &crate::place::Town, keep: bool) { let _ = if keep { self.my().execute("INSERT OR REPLACE INTO city VALUES(?,?,?,?)", params![t.name, t.land, t.at.map(|a| a.0), t.at.map(|a| a.1)]) } else { self.my().execute("DELETE FROM city WHERE name=? AND land=?", params![t.name, t.land]) }; }
    /// Files that got another name or place.
    pub fn file_moved(&self, a: &Path, b: &Path) { let c = self.my(); for t in ["bird", "face", "learn", "found", "place"] { let _ = c.execute(&format!("UPDATE OR REPLACE {t} SET p=? WHERE p=?"), [b.to_string_lossy(), a.to_string_lossy()]); } }
    /// A folder got another name: everything about the files in it goes along, also the small pictures.
    pub fn folder_moved(&self, a: &Path, b: &Path) {
        let sep = std::path::MAIN_SEPARATOR; let (old, new) = (format!("{}{sep}", a.display()), format!("{}{sep}", b.display())); let end = format!("{}{}", a.display(), (sep as u8 + 1) as char); let n = old.chars().count() as i64 + 1;
        let go = |c: &Connection, l: &[(&str, &str)]| { for (t, k) in l { if let Err(e) = c.execute(&format!("UPDATE OR REPLACE {t} SET {k} = ?1 || substr({k}, ?2) WHERE {k} >= ?3 AND {k} < ?4"), params![new, n, old, end]) { log(&format!("folder {t}: {e}")); } } };
        go(&self.my(), &[("bird", "p"), ("face", "p"), ("learn", "p"), ("found", "p"), ("place", "p")]); let c = self.db(); go(&c, &[("tag", "p"), ("own", "d"), ("thumb", "k"), ("info3", "k"), ("sharp1", "k"), ("kind1", "k"), ("face1", "k"), ("facepic", "k")]); let _ = c.execute("UPDATE OR REPLACE own SET d=? WHERE d=?", [b.to_string_lossy(), a.to_string_lossy()]);
    }
    pub fn tags(&self) -> HashSet<PathBuf> { let c = self.db(); let Ok(mut s) = c.prepare("SELECT p FROM tag") else { return Default::default() }; let v = s.query_map([], |r| r.get::<_, String>(0)).map(|r| r.flatten().map(PathBuf::from).collect()).unwrap_or_default(); v }
    pub fn set_tag(&self, p: &Path, on: bool) { let _ = self.db().execute(if on { "INSERT OR IGNORE INTO tag VALUES(?)" } else { "DELETE FROM tag WHERE p=?" }, [p.to_string_lossy()]); }
    /// The user's own order of the files in a folder.
    pub fn own(&self, d: &Path) -> Option<Vec<String>> { let t: String = self.db().query_row("SELECT j FROM own WHERE d=?", [d.to_string_lossy()], |r| r.get(0)).optional().ok()??; serde_json::from_str(&t).ok() }
    pub fn put_own(&self, d: &Path, v: Option<&[String]>) { let _ = match v { Some(v) => self.db().execute("INSERT OR REPLACE INTO own VALUES(?,?)", params![d.to_string_lossy(), serde_json::to_string(v).unwrap_or_default()]), None => self.db().execute("DELETE FROM own WHERE d=?", [d.to_string_lossy()]) }; }
    pub fn size(&self) -> u64 { ["cache-1.db", "cache-1.db-wal"].iter().filter_map(|f| std::fs::metadata(data_dir().join(f)).ok()).map(|m| m.len()).sum() }
    pub fn clear(&self) { let _ = self.db().execute_batch("DELETE FROM thumb; DELETE FROM info3; DELETE FROM sharp1; DELETE FROM kind1; DELETE FROM face1; DELETE FROM facepic; VACUUM; PRAGMA wal_checkpoint(TRUNCATE);"); }
    /// Keeps the store below about 1 GB by dropping the oldest thumbnails.
    pub fn trim(&self) { if self.size() > 1_000_000_000 { let _ = self.db().execute_batch("DELETE FROM thumb WHERE rowid IN (SELECT rowid FROM thumb ORDER BY used LIMIT (SELECT count(*)/3 FROM thumb)); VACUUM;"); } }
}

/// The data folder of Pure View with Ai on this computer, if it was used here.
pub fn sister() -> Option<PathBuf> { if std::env::var_os("PVAI_DATA").is_some() { return None; } let d = data_dir().with_file_name(if cfg!(windows) || cfg!(target_os = "macos") { "Pure View with Ai" } else { "pure-view-with-ai" }); d.is_dir().then_some(d) }

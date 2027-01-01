//! Everything that can be set for one photo. Only these numbers are saved; the photo itself is never changed.
use serde::{Deserialize, Serialize};
use super::{light::Light, old::Old, portrait::Portrait, scene::{Backdrop, Thing}};

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize, Default)]
pub enum Profile { #[default] Camera, Natural, Vivid, Portrait, Landscape, Flat, Mono }
pub const PROFILES: [Profile; 7] = [Profile::Camera, Profile::Natural, Profile::Vivid, Profile::Portrait, Profile::Landscape, Profile::Flat, Profile::Mono];

/// The adjustments that also exist for a part of the picture. Exposure is in stops, all others go from -100 to 100.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Adj { pub exposure: f32, pub contrast: f32, pub highlights: f32, pub shadows: f32, pub whites: f32, pub blacks: f32, pub temp: f32, pub tint: f32, pub saturation: f32, pub vibrance: f32, pub hue: f32, pub texture: f32, pub clarity: f32, pub dehaze: f32, pub sharp: f32, pub noise: f32, pub smooth: f32, /// spots and red patches of the skin go, its pores stay
    pub even: f32 }
pub const ADJ: usize = 18;
impl Adj {
    pub fn list(&self) -> [f32; ADJ] { let a = self; [a.exposure, a.contrast, a.highlights, a.shadows, a.whites, a.blacks, a.temp, a.tint, a.saturation, a.vibrance, a.hue, a.texture, a.clarity, a.dehaze, a.sharp, a.noise, a.smooth, a.even] }
    pub fn from_list(v: &[f32; ADJ]) -> Adj { let [exposure, contrast, highlights, shadows, whites, blacks, temp, tint, saturation, vibrance, hue, texture, clarity, dehaze, sharp, noise, smooth, even] = *v; Adj { exposure, contrast, highlights, shadows, whites, blacks, temp, tint, saturation, vibrance, hue, texture, clarity, dehaze, sharp, noise, smooth, even } }
    pub fn is_zero(&self) -> bool { self.list().iter().all(|x| *x == 0.0) }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Stroke { /// parts of the width and height of the photo
    pub pts: Vec<[f32; 2]>, /// radius as a part of the long side
    pub size: f32, pub soft: f32, pub erase: bool }
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Kind {
    Subject, Background, Sky, Skin, Eyes,
    /// parts of people
    Face, UnderEyes, Teeth, Lips, Hair, Clothes,
    /// What lies in this box, cut out by the network: x0 y0 x1 y1
    Object([f32; 4]),
    Rect([f32; 4], f32),
    /// middle x y, half width and half height as parts of the long side, turn in degrees, softness
    Circle([f32; 2], [f32; 2], f32, f32),
    /// full strength at the first point, nothing at the second
    Linear([f32; 2], [f32; 2]),
    Brush(Vec<Stroke>),
    /// brightness from, to, softness (0 to 1)
    Luma(f32, f32, f32),
    /// a colour (OKLab a, b) and how far away others may be
    Color([f32; 2], f32),
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Join { Add, Subtract, Overlap }
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Part { pub kind: Kind, pub join: Join, pub invert: bool }
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Mask { pub name: String, pub on: bool, pub invert: bool, pub amount: f32, /// follow the edges in the photo
    pub edges: bool, pub parts: Vec<Part>, pub adj: Adj }
impl Mask { pub fn new(name: &str, kind: Kind) -> Mask { let edges = !matches!(kind, Kind::Circle(..) | Kind::Linear(..) | Kind::Rect(..) | Kind::Skin | Kind::Eyes | Kind::Face | Kind::UnderEyes | Kind::Teeth | Kind::Lips | Kind::Hair | Kind::Clothes | Kind::Luma(..) | Kind::Color(..)); Mask { name: name.into(), on: true, invert: false, amount: 100.0, edges, parts: vec![Part { kind, join: Join::Add, invert: false }], adj: Adj::default() } } }

/// A break between two strokes of the same repair.
pub const GAP: [f32; 2] = [-9.0, -9.0];
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Fix { Remove, Heal, Clone, /// a network paints what could be behind it
    Ai }
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Spot { pub kind: Fix, pub pts: Vec<[f32; 2]>, pub size: f32, pub soft: f32, /// where the new pixels come from, as a shift
    pub from: Option<[f32; 2]> }

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub profile: Profile, pub profile_amount: f32,
    /// Kelvin and tint; none = as the camera measured
    pub wb: Option<[f32; 2]>,
    pub adj: Adj,
    /// all colours, red, green, blue; points from 0 to 1. Empty = straight.
    pub curve: [Vec<[f32; 2]>; 4],
    /// shadows, darks, lights, highlights
    pub zones: [f32; 4], /// where these four parts of the curve meet, 0 to 1
    pub splits: [f32; 3],
    /// hue, saturation, brightness for red orange yellow green aqua blue purple magenta
    pub hsl: [[f32; 3]; 8],
    pub mono: bool, pub mix: [f32; 8],
    /// shadows, middle, highlights, all: hue 0-360, strength 0-100, brightness
    pub grade: [[f32; 3]; 4], pub grade_blend: f32, pub grade_balance: f32,
    pub sharp: f32, pub sharp_radius: f32, pub sharp_edges: f32,
    pub noise: f32, pub noise_colour: f32, pub noise_detail: f32, /// keep larger light and dark patches; detail and evenness of the colour noise
    pub noise_contrast: f32, pub noise_colour_detail: f32, pub noise_colour_smooth: f32,
    /// noise removal by a network: strength for the background and for the subject; 0 the strongest network, 1 the one that keeps the finest detail
    pub clean: [f32; 2], pub clean_net: u8, /// the softness of lens and sensor is taken back before everything else (deconvolution); its size in pixels
    pub crisp: f32, pub crisp_radius: f32,
    pub vignette: f32, pub vignette_mid: f32, pub vignette_soft: f32, pub vignette_round: f32, /// 0 keeps bright places, 1 keeps colours, 2 paints over; how much bright places are left alone
    pub vignette_style: u8, pub vignette_high: f32,
    pub grain: f32, pub grain_size: f32, pub grain_rough: f32, pub glow: f32, /// the background gets blurred like by a fast lens
    pub bokeh: f32,
    pub lens_bend: f32, pub lens_corner: f32, /// colour fringes of the lens are measured and taken away
    pub ca_auto: bool, pub ca_red: f32, pub ca_blue: f32, pub defringe: f32,
    pub crop: [f32; 4], pub angle: f32, pub turns: u8, pub flip: bool, pub flop: bool, pub tall: f32, pub wide: f32,
    /// tint of the shadows, then hue and saturation of red, green and blue of the camera
    pub calib: [f32; 7],
    pub lut: String, pub lut_amount: f32,
    pub masks: Vec<Mask>, pub spots: Vec<Spot>, /// people: skin, make-up, clothes, shape; light and weather that were not there
    pub portrait: Portrait, pub lights: Vec<Light>, /// another background; pictures put in; old photographs
    pub backdrop: Backdrop, pub things: Vec<Thing>, pub old: Old,
}
impl Default for Settings {
    fn default() -> Self {
        Settings { profile: Profile::Camera, profile_amount: 100.0, wb: None, adj: Adj::default(), curve: Default::default(), zones: [0.0; 4], splits: [0.25, 0.5, 0.75], hsl: [[0.0; 3]; 8], mono: false, mix: [0.0; 8], grade: [[0.0; 3]; 4], grade_blend: 50.0, grade_balance: 0.0,
            sharp: 40.0, sharp_radius: 1.0, sharp_edges: 20.0, noise: 0.0, noise_colour: 25.0, noise_detail: 50.0, noise_contrast: 0.0, noise_colour_detail: 50.0, noise_colour_smooth: 50.0, clean: [0.0; 2], clean_net: 0, crisp: 0.0, crisp_radius: 0.8, vignette: 0.0, vignette_mid: 50.0, vignette_soft: 50.0, vignette_round: 0.0, vignette_style: 0, vignette_high: 0.0, grain: 0.0, grain_size: 25.0, grain_rough: 50.0, glow: 0.0, bokeh: 0.0,
            lens_bend: 0.0, lens_corner: 0.0, ca_auto: true, ca_red: 0.0, ca_blue: 0.0, defringe: 0.0, crop: [0.0, 0.0, 1.0, 1.0], angle: 0.0, turns: 0, flip: false, flop: false, tall: 0.0, wide: 0.0, calib: [0.0; 7], lut: String::new(), lut_amount: 100.0, masks: vec![], spots: vec![], portrait: Portrait::default(), lights: vec![], backdrop: Backdrop::default(), things: vec![], old: Old::default() }
    }
}
/// Is this a part that is found in every photo again, so that it can belong to a look?
impl Kind { pub fn found(&self) -> bool { !matches!(self, Kind::Object(_) | Kind::Rect(..) | Kind::Circle(..) | Kind::Linear(..) | Kind::Brush(_) | Kind::Color(..)) } }
/// Groups for copying only a part of the settings to other photos.
impl Settings {
    /// Another background or a thing in the picture.
    pub fn composes(&self) -> bool { self.backdrop.kind > 0 || self.things.iter().any(|t| t.k > 0.0) }
    pub fn cleans(&self) -> bool { self.clean[0] > 0.0 || self.clean[1] > 0.0 }
    /// Takes the chosen groups from `o`.
    pub fn take(&mut self, o: &Settings, g: &[bool; 9]) {
        if g[0] { let (t, i) = (o.adj, (self.adj.temp, self.adj.tint)); self.adj = t; (self.adj.temp, self.adj.tint) = i; self.profile = o.profile; self.profile_amount = o.profile_amount; }
        if g[1] { self.wb = o.wb; self.adj.temp = o.adj.temp; self.adj.tint = o.adj.tint; }
        if g[2] { self.curve = o.curve.clone(); self.zones = o.zones; self.splits = o.splits; }
        if g[3] { self.hsl = o.hsl; self.mono = o.mono; self.mix = o.mix; self.grade = o.grade; self.grade_blend = o.grade_blend; self.grade_balance = o.grade_balance; self.lut = o.lut.clone(); self.lut_amount = o.lut_amount; self.calib = o.calib; }
        if g[4] { self.crisp = o.crisp; self.crisp_radius = o.crisp_radius; self.sharp = o.sharp; self.sharp_radius = o.sharp_radius; self.sharp_edges = o.sharp_edges; self.noise = o.noise; self.noise_colour = o.noise_colour; self.noise_detail = o.noise_detail; self.noise_contrast = o.noise_contrast; self.noise_colour_detail = o.noise_colour_detail; self.noise_colour_smooth = o.noise_colour_smooth; self.clean = o.clean; self.clean_net = o.clean_net; }
        if g[5] { self.vignette = o.vignette; self.vignette_mid = o.vignette_mid; self.vignette_soft = o.vignette_soft; self.vignette_round = o.vignette_round; self.grain = o.grain; self.grain_size = o.grain_size; self.grain_rough = o.grain_rough; self.vignette_style = o.vignette_style; self.vignette_high = o.vignette_high; self.glow = o.glow; self.bokeh = o.bokeh; self.lights = o.lights.clone(); self.backdrop = o.backdrop.clone(); self.things = o.things.clone(); self.old.colour = o.old.colour; }
        if g[6] { self.crop = o.crop; self.angle = o.angle; self.turns = o.turns; self.flip = o.flip; self.flop = o.flop; self.tall = o.tall; self.wide = o.wide; self.lens_bend = o.lens_bend; self.lens_corner = o.lens_corner; self.ca_auto = o.ca_auto; self.ca_red = o.ca_red; self.ca_blue = o.ca_blue; self.defringe = o.defringe; }
        if g[7] { self.masks = o.masks.clone(); if self.portrait != o.portrait { let mut p = o.portrait.general(); p.each = std::mem::take(&mut self.portrait.each); p.push = std::mem::take(&mut self.portrait.push); self.portrait = p; } }
        if g[8] { self.spots = o.spots.clone(); self.old.scratches = o.old.scratches; }
    }
    /// The same look at another strength: 0 = nothing, 1 = as saved, 2 = double.
    pub fn at_strength(&self, k: f32) -> Settings {
        let d = Settings::default(); let mut s = self.clone(); let m = |a: f32, b: f32, lo: f32, hi: f32| (b + (a - b) * k).clamp(lo, hi);
        let mut l = s.adj.list(); for (i, x) in l.iter_mut().enumerate() { *x = m(*x, 0.0, if i == 0 { -5.0 } else { -100.0 }, if i == 0 { 5.0 } else { 100.0 }); } s.adj = Adj::from_list(&l);
        for c in &mut s.calib { *c = m(*c, 0.0, -100.0, 100.0); } for z in &mut s.zones { *z = m(*z, 0.0, -100.0, 100.0); } for h in s.hsl.iter_mut().flatten() { *h = m(*h, 0.0, -100.0, 100.0); }
        for g in &mut s.grade { g[1] = m(g[1], 0.0, 0.0, 100.0); g[2] = m(g[2], 0.0, -100.0, 100.0); }
        for c in &mut s.curve { for p in c.iter_mut() { p[1] = (p[0] + (p[1] - p[0]) * k).clamp(0.0, 1.0); } }
        s.vignette = m(s.vignette, 0.0, -100.0, 100.0); s.grain = m(s.grain, 0.0, 0.0, 100.0); s.glow = m(s.glow, 0.0, 0.0, 100.0); s.bokeh = m(s.bokeh, 0.0, 0.0, 100.0); s.crisp = m(s.crisp, 0.0, 0.0, 100.0); s.lut_amount = m(s.lut_amount, 0.0, 0.0, 100.0); s.sharp = m(s.sharp, d.sharp, 0.0, 150.0); for l in &mut s.lights { l.k = m(l.k, 0.0, 0.0, 100.0); } s
    }
}

/// The file beside the photo that keeps the work: several versions of the same photo, one of them shown.
#[derive(Clone, PartialEq, Debug)]
pub struct Saved { pub app: String, pub now: usize, pub versions: Vec<(String, Settings)> }
pub fn sidecar(p: &std::path::Path) -> std::path::PathBuf { let mut n = p.file_name().unwrap_or_default().to_os_string(); n.push(".develop"); p.with_file_name(n) }
/// Where the work is kept when the folder of the photo cannot be written (a card, a read-only disk).
fn second(p: &std::path::Path) -> std::path::PathBuf { use sha2::Digest; let h = sha2::Sha256::digest(p.to_string_lossy().as_bytes()); crate::store::data_dir().join("develop").join(format!("{}.develop", h.iter().take(12).map(|b| format!("{b:02x}")).collect::<String>())) }
/// What is known about the work on a photo. "Not readable" is never the same as "no work": a newer version of the program, a damaged file, a file that is locked or a network drive that is away.
pub enum Work { None, Here(Saved), Unreadable(String) }
fn read_one(f: &std::path::Path) -> Work {
    let d = match std::fs::read(f) { Ok(d) => d, Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Work::None, Err(e) => return Work::Unreadable(e.to_string()) };
    match from_bytes(&d) { Ok(s) if !s.versions.is_empty() && s.now < s.versions.len() => Work::Here(s), Ok(_) => Work::Unreadable("empty".into()), Err(e) => Work::Unreadable(e) }
}
/// Tools that came with 1.8.0. Version 1.7.0 and older do not know them and would throw them away without a word when they save.
fn since_180(s: &Settings) -> bool { let n = Settings::default(); s.backdrop != n.backdrop || s.things != n.things || s.old != n.old || s.lights.iter().any(|l| l.kind > 12) }
/// What is written into the file. `by` is the version that wrote it. Work with tools of 1.8.0 has "at" instead of "now": an older version then says that it cannot read the file, and keeps it, instead of losing a part of it.
fn to_bytes(s: &Saved) -> Result<Vec<u8>, String> {
    let mut v = serde_json::json!({ "app": s.app, "by": env!("CARGO_PKG_VERSION"), "versions": s.versions });
    v[if s.versions.iter().any(|x| since_180(&x.1)) { "at" } else { "now" }] = s.now.into(); serde_json::to_vec_pretty(&v).map_err(|e| e.to_string())
}
/// A file that a newer version wrote, with something in it that this one does not know, counts as not readable: saving it here would lose that part.
fn from_bytes(d: &[u8]) -> Result<Saved, String> {
    let v: serde_json::Value = serde_json::from_slice(d).map_err(|e| e.to_string())?; let now = v["now"].as_u64().or(v["at"].as_u64()).ok_or("no version is chosen")? as usize;
    let versions: Vec<(String, Settings)> = serde_json::from_value(v["versions"].clone()).map_err(|e| e.to_string())?;
    if crate::update::newer(v["by"].as_str().unwrap_or(""), env!("CARGO_PKG_VERSION")) && loses(&v["versions"], &serde_json::to_value(&versions).map_err(|e| e.to_string())?) { return Err("made by a newer version, with something that this one does not know".into()); }
    Ok(Saved { app: v["app"].as_str().ok_or("no name of the program")?.into(), now, versions })
}
/// Is there a name in `a` that is missing in `b`?
fn loses(a: &serde_json::Value, b: &serde_json::Value) -> bool { use serde_json::Value::*; match (a, b) { (Object(a), Object(b)) => a.iter().any(|(k, x)| b.get(k).is_none_or(|y| loses(x, y))), (Array(a), Array(b)) => a.len() != b.len() || a.iter().zip(b).any(|(x, y)| loses(x, y)), _ => false } }
pub fn work(p: &std::path::Path) -> Work { match read_one(&sidecar(p)) { Work::None => read_one(&second(p)), w => w } }
pub fn load(p: &std::path::Path) -> Option<Saved> { match work(p) { Work::Here(s) => Some(s), _ => None } }
/// For everything that writes a finished photo or new settings: no work is fine, work that cannot be read is an error.
pub fn load_sure(p: &std::path::Path) -> Result<Option<Saved>, String> { match work(p) { Work::None => Ok(None), Work::Here(s) => Ok(Some(s)), Work::Unreadable(e) => { crate::store::log(&format!("{}: settings not readable: {e}", p.display())); Err(crate::lang::t("The saved edits of this photo cannot be read (damaged, or made by a newer version). Nothing was changed.").into()) } } }
/// Work that cannot be read is put aside under another name before something new is written there.
fn put_aside(f: &std::path::Path) -> Result<(), String> { if !matches!(read_one(f), Work::Unreadable(_)) { return Ok(()); } let mut n = f.file_name().unwrap_or_default().to_os_string(); n.push(".old"); let to = crate::save::free_name(&f.with_file_name(n)); std::fs::rename(f, &to).map_err(|e| e.to_string())?; crate::store::log(&format!("kept as {}", to.display())); Ok(()) }
pub fn save(p: &std::path::Path, s: &Saved) -> Result<(), String> {
    let plain = s.versions.len() == 1 && s.versions[0].1 == Settings::default(); let d = to_bytes(s)?; let (a, b) = (sidecar(p), second(p)); put_aside(&a)?; put_aside(&b)?;
    if plain { for f in [a, b] { if f.exists() { let _ = std::fs::remove_file(f); } } return Ok(()); }
    if crate::meta::replace_file(&a, &d, false).is_ok() { let _ = std::fs::remove_file(&b); return Ok(()); }
    // the folder cannot be written: an older file there would hide the new one
    if a.exists() { return Err(crate::lang::t("the file with the settings is write-protected").into()); }
    std::fs::create_dir_all(b.parent().unwrap()).map_err(|e| e.to_string())?; crate::meta::replace_file(&b, &d, false)
}

/// Is there work on this photo?
pub fn edited(p: &std::path::Path) -> bool { sidecar(p).is_file() || second(p).is_file() }
/// The names in the second place, to look at a whole folder at once.
pub fn second_names() -> std::collections::HashSet<std::ffi::OsString> { std::fs::read_dir(crate::store::data_dir().join("develop")).map(|l| l.flatten().map(|e| e.file_name()).collect()).unwrap_or_default() }
pub fn second_name(p: &std::path::Path) -> std::ffi::OsString { second(p).file_name().unwrap_or_default().to_os_string() }
/// The steps of a photo for undo, so that they are still there when it is opened again. They lie in the folder of the program, never beside the photo.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
pub struct Steps { /// size and time of the photo: another photo with the same name does not get them
    pub size: u64, pub time: u64, pub now: usize, pub at: usize, pub past: Vec<(String, Settings)> }
fn steps_dir() -> std::path::PathBuf { crate::store::data_dir().join("steps") }
fn steps_file(p: &std::path::Path) -> std::path::PathBuf { steps_dir().join(second_name(p)).with_extension("steps") }
fn stamp(p: &std::path::Path) -> (u64, u64) { std::fs::metadata(p).map(|m| (m.len(), m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0))).unwrap_or_default() }
pub fn keep_steps(p: &std::path::Path, now: usize, at: usize, past: &[(String, Settings)]) -> usize {
    let f = steps_file(p); if past.len() < 2 { let _ = std::fs::remove_file(f); return 0; } let (size, time) = stamp(p); let mut from = past.len().saturating_sub(200).min(at);
    loop { let s = Steps { size, time, now, at: at - from, past: past[from..].to_vec() }; let Ok(d) = serde_json::to_vec(&s) else { return 0 }; let all = d.len(); if d.len() > 12_000_000 && at > from + 1 { from += (at - from).div_ceil(2); continue; }
        let mut z = flate2::write::GzEncoder::new(vec![], flate2::Compression::fast()); if std::io::Write::write_all(&mut z, &d).is_err() { return 0; } let Ok(d) = z.finish() else { return 0 }; let _ = std::fs::create_dir_all(steps_dir()); let t = f.with_extension("new"); if std::fs::write(&t, d).is_ok() { let _ = std::fs::rename(&t, &f); } return all; }
}
/// The steps of a photo whose settings are `set` now. When they were changed somewhere else, for many photos at once, this is one more step with the name `else_`.
pub fn read_steps(p: &std::path::Path, now: usize, set: &Settings, else_: &str) -> Option<(Vec<(String, Settings)>, usize)> {
    let f = std::fs::File::open(steps_file(p)).ok()?; let mut d = vec![]; std::io::Read::read_to_end(&mut std::io::Read::take(flate2::read::GzDecoder::new(f), 64_000_000), &mut d).ok()?; let s: Steps = serde_json::from_slice(&d).ok()?; let same = (s.size, s.time) == stamp(p); let (mut past, mut at) = (s.past, s.at); let last = &past.get(at)?.1;
    if s.now != now { return None; } if last == set { return (same || *set != Settings::default()).then_some((past, at)); } if !same { return None; } past.truncate(at + 1); past.push((else_.into(), set.clone())); at += 1; Some((past, at))
}
/// Takes all RAW changes of a photo away, in every version. Only the file with the settings goes, never the photo. What was there is returned, and it is also one step back in the editor.
pub fn to_original(p: &std::path::Path, what: &str, first: &str) -> Result<Option<(Saved, Saved)>, String> {
    let Some(old) = load_sure(p)? else { return Ok(None) }; let new = Saved { app: old.app.clone(), now: 0, versions: vec![(String::new(), Settings::default())] }; let was = &old.versions[old.now].1;
    let (mut past, at) = read_steps(p, old.now, was, first).unwrap_or((vec![(first.into(), was.clone())], 0)); save(p, &new)?; if *was != Settings::default() { past.truncate(at + 1); past.push((what.into(), Settings::default())); } keep_steps(p, 0, past.len() - 1, &past); Ok(Some((old, new)))
}
/// Steps of photos that were not touched for a long time go, so that the folder stays small.
pub fn tidy_steps() { let Ok(l) = std::fs::read_dir(steps_dir()) else { return }; let mut v: Vec<(std::time::SystemTime, std::path::PathBuf)> = l.flatten().filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect(); if v.len() <= 3000 { return; } v.sort(); for (_, p) in v.iter().take(v.len() - 2000) { let _ = std::fs::remove_file(p); } }

#[cfg(test)] mod tests {
    use super::*;
    /// The steps come back, "Back to original" removes only the settings, and it can be undone also after the photo was closed.
    #[test] fn steps_and_back_to_original() {
        let p = std::env::temp_dir().join(format!("pes-steps-{}.nef", std::process::id())); std::fs::write(&p, b"the photo").unwrap(); let v = |e: f32| { let mut s = Settings::default(); s.adj.exposure = e; s }; let mut c = v(2.0); c.crop = [0.1, 0.1, 0.9, 0.9];
        let past = vec![("Opened".to_string(), v(0.0)), ("Exposure".into(), v(1.0)), ("Exposure".into(), v(2.0)), ("Crop".into(), c.clone())]; let one = |s: &Settings| Saved { app: "t".into(), now: 0, versions: vec![(String::new(), s.clone())] };
        save(&p, &one(&c)).unwrap(); keep_steps(&p, 0, 3, &past); assert_eq!(read_steps(&p, 0, &c, "x").unwrap(), (past.clone(), 3)); assert!(edited(&p));
        let (old, _) = to_original(&p, "Back", "Opened").unwrap().unwrap(); assert_eq!(old, one(&c)); assert!(!edited(&p) && load(&p).is_none()); assert_eq!(std::fs::read(&p).unwrap(), b"the photo");
        let (l, at) = read_steps(&p, 0, &Settings::default(), "x").unwrap(); assert_eq!((l.len(), at), (5, 4)); assert_eq!(l[3].1, c); assert!(to_original(&p, "Back", "Opened").unwrap().is_none());
        // changed somewhere else: one more step. Another photo with the same name: no steps
        save(&p, &one(&v(3.0))).unwrap(); let (l, at) = read_steps(&p, 0, &v(3.0), "elsewhere").unwrap(); assert_eq!((l.len(), at, l[5].0.as_str()), (6, 5, "elsewhere")); std::fs::write(&p, b"another photo").unwrap(); assert!(read_steps(&p, 0, &Settings::default(), "x").is_none());
        // work from before there were steps
        keep_steps(&p, 0, 0, &past[..1]); to_original(&p, "Back", "Opened").unwrap().unwrap(); let (l, at) = read_steps(&p, 0, &Settings::default(), "x").unwrap(); assert_eq!((l[0].1.clone(), at), (v(3.0), 1)); keep_steps(&p, 0, 0, &[]); let _ = std::fs::remove_file(&p);
    }
    #[test] fn old_files_can_be_read() { let s: Settings = serde_json::from_str(r#"{"adj":{"exposure":1.5},"unknown":3}"#).unwrap(); assert_eq!(s.adj.exposure, 1.5); assert_eq!(s.sharp, 40.0); }
    #[test] fn saving_and_loading() {
        let p = std::env::temp_dir().join(format!("pd-{}.nef", std::process::id())); let mut s = Settings::default(); s.adj.exposure = 0.7; s.masks.push(Mask::new("a", Kind::Circle([0.5, 0.5], [0.1, 0.2], 3.0, 0.5)));
        let v = Saved { app: "t".into(), now: 1, versions: vec![("1".into(), Settings::default()), ("2".into(), s)] }; save(&p, &v).unwrap(); assert_eq!(load(&p).unwrap(), v);
        save(&p, &Saved { app: "t".into(), now: 0, versions: vec![("1".into(), Settings::default())] }).unwrap(); assert!(load(&p).is_none() && !sidecar(&p).exists());
    }
    #[test] fn strength() { let mut s = Settings::default(); s.adj.exposure = 1.0; s.hsl[2][1] = 40.0; assert_eq!(s.at_strength(0.0).adj.exposure, 0.0); assert_eq!(s.at_strength(2.0).hsl[2][1], 80.0); assert_eq!(s.at_strength(1.0), s); }
    #[test] fn only_chosen_groups() { let mut a = Settings::default(); let mut b = Settings::default(); b.adj.exposure = 1.0; b.adj.temp = 9.0; b.angle = 3.0; a.take(&b, &[true, false, false, false, false, false, false, false, false]); assert_eq!((a.adj.exposure, a.adj.temp, a.angle), (1.0, 0.0, 0.0)); a.take(&b, &[true; 9]); assert_eq!(a, b); }
    /// The same form of the file as in version 1.7.0: "now" must be there, unknown names are left out without a word.
    #[derive(Deserialize)] #[allow(dead_code)] struct Of170 { app: String, now: usize, versions: Vec<(String, serde_json::Value)> }
    #[test] fn versions_do_not_lose_the_work_of_each_other() {
        let one = |s: Settings| Saved { app: "t".into(), now: 0, versions: vec![(String::new(), s)] }; let mut plain = Settings::default(); plain.adj.exposure = 1.0;
        // ordinary work can still be opened by 1.7.0
        let d = to_bytes(&one(plain.clone())).unwrap(); assert!(serde_json::from_slice::<Of170>(&d).is_ok()); assert_eq!(from_bytes(&d).unwrap(), one(plain.clone()));
        // work with the new tools is refused there, and comes back whole here
        let mut a = plain.clone(); a.things.push(Default::default()); let mut b = plain.clone(); b.lights.push(super::super::light::Light::new(13)); let mut c = plain.clone(); c.lights.push(super::super::light::Light::new(12));
        for (s, old) in [(a, false), (b, false), (c, true)] { let d = to_bytes(&one(s.clone())).unwrap(); assert_eq!(serde_json::from_slice::<Of170>(&d).is_ok(), old); assert_eq!(from_bytes(&d).unwrap(), one(s)); }
        // a later version: refused only when it holds something unknown, at any depth
        let file = |by: &str, more: &str| format!(r#"{{"app":"x","by":"{by}","now":0,"versions":[["",{{"adj":{{"exposure":1.0{more}}}}}]]}}"#); let ok = |by: &str, more: &str| from_bytes(file(by, more).as_bytes()).is_ok();
        assert!(ok("99.0.0", "") && !ok("99.0.0", r#","magic":3"#)); assert!(ok("1.0.0", r#","gone":3"#) && ok("", r#","gone":3"#), "names that were given up long ago do no harm");
    }
    #[test] fn work_that_cannot_be_read_is_never_lost() {
        let d = std::env::temp_dir().join(format!("pes-safe-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); let p = d.join("a.nef"); let f = sidecar(&p);
        let new = r#"{"app":"Pure Eye Studio 9","now":0,"versions":[["",{"masks":[{"name":"x","on":true,"invert":false,"amount":100.0,"edges":true,"parts":[{"kind":"FromTheFuture","join":"Add","invert":false}],"adj":{}}]}]]}"#;
        assert!(matches!(work(&p), Work::None) && load_sure(&p).unwrap().is_none());
        for bad in [new, "", "{\"app\":"] { std::fs::write(&f, bad).unwrap(); assert!(matches!(work(&p), Work::Unreadable(_)), "{bad}"); assert!(load_sure(&p).is_err()); let mut s = Settings::default(); s.adj.exposure = 1.0; save(&p, &Saved { app: "t".into(), now: 0, versions: vec![(String::new(), s)] }).unwrap(); assert_eq!(load(&p).unwrap().versions[0].1.adj.exposure, 1.0); let kept: Vec<String> = std::fs::read_dir(&d).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().contains(".old")).map(|e| std::fs::read_to_string(e.path()).unwrap()).collect(); assert!(kept.iter().any(|k| k == bad)); }
        // also when the new settings are "nothing"
        std::fs::write(&f, new).unwrap(); save(&p, &Saved { app: "t".into(), now: 0, versions: vec![(String::new(), Settings::default())] }).unwrap(); assert!(!f.exists()); assert_eq!(std::fs::read_dir(&d).unwrap().count(), 4); let _ = std::fs::remove_dir_all(&d);
    }
}

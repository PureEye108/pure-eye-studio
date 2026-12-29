//! Looks that come with the program, and the user's own ones in the folder "presets".
use super::settings::*;
use std::path::PathBuf;
pub fn folder() -> PathBuf { crate::store::data_dir().join("presets") }
pub fn built_in() -> Vec<(&'static str, Settings)> {
    let m = |f: &dyn Fn(&mut Settings)| { let mut s = Settings::default(); f(&mut s); s };
    vec![
        ("Bird: clear feathers", m(&|s| { s.adj.texture = 28.0; s.adj.clarity = 10.0; s.adj.vibrance = 14.0; s.adj.highlights = -25.0; s.adj.shadows = 18.0; s.sharp = 65.0; s.sharp_edges = 35.0; })),
        ("Bird: quiet background", m(&|s| { s.adj.vibrance = 10.0; s.adj.highlights = -15.0; let mut b = Mask::new("Background", Kind::Background); b.adj.exposure = -0.35; b.adj.saturation = -14.0; b.adj.noise = 60.0; b.adj.sharp = -60.0; b.adj.clarity = -12.0; let mut a = Mask::new("Subject", Kind::Subject); a.adj.exposure = 0.15; a.adj.texture = 22.0; a.adj.contrast = 8.0; s.masks = vec![b, a]; })),
        ("Bird against the light", m(&|s| { s.adj.highlights = -40.0; s.adj.shadows = 35.0; let mut a = Mask::new("Subject", Kind::Subject); a.adj.exposure = 0.7; a.adj.shadows = 25.0; a.adj.vibrance = 15.0; s.masks = vec![a]; })),
        ("High ISO", m(&|s| { s.noise = 55.0; s.noise_colour = 50.0; s.sharp = 35.0; s.sharp_edges = 55.0; })),
        ("Landscape", m(&|s| { s.profile = Profile::Landscape; s.adj.dehaze = 10.0; s.adj.clarity = 12.0; s.adj.highlights = -30.0; s.adj.shadows = 20.0; })),
        ("Portrait, soft skin", m(&|s| { s.profile = Profile::Portrait; s.adj.exposure = 0.15; let mut a = Mask::new("Skin", Kind::Skin); a.adj.smooth = 55.0; a.adj.exposure = 0.12; let mut e = Mask::new("Eyes", Kind::Eyes); e.adj.exposure = 0.3; e.adj.clarity = 15.0; e.adj.sharp = 20.0; s.masks = vec![a, e]; })),
        ("Golden evening", m(&|s| { s.adj.temp = 18.0; s.adj.vibrance = 10.0; s.grade[2] = [75.0, 26.0, 0.0]; s.grade[0] = [250.0, 10.0, 0.0]; s.adj.highlights = -15.0; })),
        ("Cool morning", m(&|s| { s.adj.temp = -14.0; s.grade[0] = [235.0, 20.0, 0.0]; s.adj.contrast = -6.0; s.adj.shadows = 12.0; })),
        ("Soft film", m(&|s| { s.adj.contrast = -10.0; s.curve[0] = vec![[0.0, 0.06], [0.25, 0.255], [0.75, 0.765], [1.0, 0.96]]; s.adj.saturation = -8.0; s.grade[0] = [205.0, 12.0, 0.0]; s.grade[2] = [70.0, 12.0, 0.0]; s.grain = 18.0; })),
        ("Black and white", m(&|s| { s.mono = true; s.adj.contrast = 14.0; s.adj.clarity = 8.0; s.mix = [10.0, 14.0, 12.0, 0.0, -10.0, -25.0, -10.0, 0.0]; })),
        ("Black and white, dark sky", m(&|s| { s.mono = true; s.adj.contrast = 22.0; s.adj.clarity = 14.0; s.mix = [15.0, 25.0, 20.0, 5.0, -40.0, -65.0, -30.0, 0.0]; s.grain = 12.0; })),
    ]
}
/// The user's own looks: name, file, settings. Lightroom presets in the folder count too.
pub fn own() -> Vec<(String, PathBuf, Settings)> { let mut l: Vec<_> = std::fs::read_dir(folder()).into_iter().flatten().flatten().map(|e| e.path()).filter_map(|p| { let e = crate::decode::ext(&p); let s = match e.as_str() { "develop" => serde_json::from_slice(&std::fs::read(&p).ok()?).ok()?, "xmp" => super::xmp::read(&std::fs::read_to_string(&p).ok()?).ok()?, _ => return None }; Some((p.file_stem()?.to_string_lossy().into_owned(), p, s)) }).collect(); l.sort_by_key(|x| x.0.to_lowercase()); l }
pub fn clean(n: &str) -> String { let s: String = n.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { ' ' } else { c }).collect(); s.trim().trim_end_matches('.').chars().take(80).collect() }
pub fn keep(name: &str, s: &Settings) -> Result<(), String> { let n = clean(name); if n.is_empty() { return Err("a name is needed".into()); } let mut s = s.clone(); s.crop = [0.0, 0.0, 1.0, 1.0]; s.angle = 0.0; s.turns = 0; s.flip = false; s.flop = false; s.tall = 0.0; s.wide = 0.0; s.spots.clear(); s.masks.retain(|m| m.parts.iter().all(|p| matches!(p.kind, Kind::Subject | Kind::Background | Kind::Sky | Kind::Skin | Kind::Eyes | Kind::Luma(..)))); std::fs::create_dir_all(folder()).map_err(|e| e.to_string())?; crate::meta::replace_file(&folder().join(format!("{n}.develop")), &serde_json::to_vec_pretty(&s).map_err(|e| e.to_string())?, false) }
/// Puts a look on a photo; crop and repairs of the photo stay.
pub fn put(now: &Settings, look: &Settings, k: f32) -> Settings { let mut s = now.clone(); let mut l = look.at_strength(k); if l.wb.is_none() { l.wb = now.wb; } if look.masks.is_empty() { l.masks = now.masks.clone(); } else { for m in &mut l.masks { m.amount = (m.amount * k).clamp(0.0, 200.0); } } s.take(&l, &[true, true, true, true, true, true, false, true, false]); s.lens_bend = now.lens_bend; s }

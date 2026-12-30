//! Looks that come with the program, and the user's own ones in the folder "presets".
use super::settings::*;
use std::path::PathBuf;
pub fn folder() -> PathBuf { crate::store::data_dir().join("presets") }
/// One look of the program: icon, name, settings.
pub struct Look { pub icon: &'static str, pub name: &'static str, pub s: Settings }
/// Looks that belong together: icon, name, looks. They are made once.
pub struct Group { pub icon: &'static str, pub name: &'static str, pub looks: Vec<Look> }
pub fn all() -> &'static [Group] { static G: std::sync::OnceLock<Vec<Group>> = std::sync::OnceLock::new(); G.get_or_init(make) }
pub fn built_in() -> Vec<(&'static str, Settings)> { all().iter().flat_map(|g| g.looks.iter().map(|l| (l.name, l.s.clone()))).collect() }
fn part(s: &mut Settings, name: &str, k: Kind, f: impl Fn(&mut Adj)) { let mut m = Mask::new(name, k); f(&mut m.adj); s.masks.push(m); }
/// Spots away, eyes a little clearer: the base of the looks for people. 1 = as much as "Natural skin".
fn person(s: &mut Settings, even: f32, smooth: f32, eyes: f32) {
    s.profile = Profile::Portrait; s.sharp = 35.0; s.sharp_edges = 45.0; part(s, "Skin", Kind::Skin, |a| { a.even = even; a.smooth = smooth; });
    part(s, "Under the eyes", Kind::UnderEyes, |a| { a.exposure = 0.22 * eyes; a.saturation = -8.0 * eyes; a.smooth = 20.0 * eyes; }); part(s, "Eyes", Kind::Eyes, |a| { a.exposure = 0.22 * eyes; a.clarity = 14.0 * eyes; a.sharp = 22.0 * eyes; a.vibrance = 8.0 * eyes; });
}
fn make() -> Vec<Group> {
    use egui_phosphor::regular as ic; let l = |icon: &'static str, name: &'static str, f: &dyn Fn(&mut Settings)| { let mut s = Settings::default(); f(&mut s); Look { icon, name, s } };
    vec![
        Group { icon: ic::BIRD, name: "Birds", looks: vec![
            l(ic::FEATHER, "Bird: clear feathers", &|s| { s.adj.texture = 28.0; s.adj.clarity = 10.0; s.adj.vibrance = 14.0; s.adj.highlights = -25.0; s.adj.shadows = 18.0; s.sharp = 50.0; s.sharp_edges = 35.0; s.crisp = 65.0; }),
            l(ic::LEAF, "Bird: quiet background", &|s| { s.adj.vibrance = 10.0; s.adj.highlights = -15.0; part(s, "Background", Kind::Background, |a| { a.exposure = -0.35; a.saturation = -14.0; a.noise = 60.0; a.sharp = -60.0; a.clarity = -12.0; }); part(s, "Subject", Kind::Subject, |a| { a.exposure = 0.12; a.texture = 18.0; a.sharp = 20.0; }); }),
            l(ic::APERTURE, "Bird: soft background", &|s| { s.bokeh = 55.0; s.crisp = 45.0; s.adj.vibrance = 10.0; s.adj.highlights = -15.0; part(s, "Subject", Kind::Subject, |a| { a.exposure = 0.15; a.texture = 20.0; a.sharp = 15.0; }); }),
            l(ic::SUN_HORIZON, "Bird against the light", &|s| { s.adj.highlights = -40.0; s.adj.shadows = 35.0; part(s, "Subject", Kind::Subject, |a| { a.exposure = 0.7; a.shadows = 25.0; a.vibrance = 15.0; }); }),
            l(ic::CLOUD_SUN, "Bird in the sky", &|s| { s.adj.highlights = -30.0; s.adj.vibrance = 12.0; s.adj.dehaze = 6.0; part(s, "Sky", Kind::Sky, |a| { a.exposure = -0.15; a.saturation = 8.0; a.noise = 70.0; a.sharp = -80.0; }); part(s, "Subject", Kind::Subject, |a| { a.exposure = 0.4; a.shadows = 35.0; a.texture = 18.0; a.clarity = 8.0; }); }),
            l(ic::TREE, "Bird in the forest", &|s| { s.adj.highlights = -20.0; s.adj.shadows = 12.0; s.hsl[2][1] = -14.0; s.hsl[3][0] = -6.0; s.hsl[3][1] = -22.0; s.hsl[3][2] = -12.0; part(s, "Background", Kind::Background, |a| { a.exposure = -0.3; a.clarity = -10.0; a.noise = 50.0; }); part(s, "Subject", Kind::Subject, |a| { a.exposure = 0.3; a.texture = 20.0; a.vibrance = 14.0; a.temp = 4.0; }); }),
            l(ic::PALETTE, "Colourful bird", &|s| { s.adj.highlights = -20.0; part(s, "Subject", Kind::Subject, |a| { a.vibrance = 34.0; a.saturation = 6.0; a.texture = 16.0; a.contrast = 8.0; a.exposure = 0.1; }); part(s, "Background", Kind::Background, |a| { a.saturation = -12.0; }); }),
            l(ic::SNOWFLAKE, "White bird", &|s| { s.crisp = 50.0; s.adj.highlights = -55.0; s.adj.whites = -12.0; s.adj.exposure = -0.12; part(s, "Subject", Kind::Subject, |a| { a.highlights = -30.0; a.texture = 30.0; a.clarity = 14.0; a.saturation = -8.0; }); part(s, "Background", Kind::Background, |a| { a.exposure = -0.2; }); }),
            l(ic::MOON, "Dark bird", &|s| { s.crisp = 40.0; s.adj.highlights = -20.0; part(s, "Subject", Kind::Subject, |a| { a.exposure = 0.45; a.shadows = 45.0; a.blacks = 12.0; a.texture = 26.0; a.clarity = 8.0; a.vibrance = 10.0; }); }),
            l(ic::WAVES, "Bird on the water", &|s| { s.adj.highlights = -35.0; s.adj.shadows = 14.0; s.adj.dehaze = 8.0; s.grade[0] = [215.0, 8.0, 0.0]; part(s, "Background", Kind::Background, |a| { a.clarity = -14.0; a.exposure = -0.15; }); part(s, "Subject", Kind::Subject, |a| { a.exposure = 0.18; a.texture = 22.0; a.temp = 5.0; a.vibrance = 12.0; }); }),
        ] },
        Group { icon: ic::USER, name: "People", looks: vec![
            l(ic::USER, "Natural skin", &|s| person(s, 45.0, 14.0, 0.7)),
            l(ic::DROP, "Portrait, soft skin", &|s| { person(s, 75.0, 45.0, 1.0); s.adj.exposure = 0.12; }),
            l(ic::SPARKLE, "Studio, beauty", &|s| { person(s, 90.0, 50.0, 1.35); s.adj.contrast = 8.0; s.adj.highlights = -12.0; part(s, "Teeth", Kind::Teeth, |a| { a.exposure = 0.2; a.saturation = -45.0; }); part(s, "Lips", Kind::Lips, |a| { a.saturation = 14.0; a.contrast = 8.0; }); part(s, "Hair", Kind::Hair, |a| { a.clarity = 12.0; a.texture = 14.0; a.highlights = 10.0; }); }),
            l(ic::SMILEY, "Bright eyes and teeth", &|s| { s.profile = Profile::Portrait; part(s, "Eyes", Kind::Eyes, |a| { a.exposure = 0.38; a.clarity = 20.0; a.sharp = 28.0; a.vibrance = 14.0; }); part(s, "Under the eyes", Kind::UnderEyes, |a| { a.exposure = 0.25; a.saturation = -8.0; }); part(s, "Teeth", Kind::Teeth, |a| { a.exposure = 0.25; a.saturation = -50.0; }); }),
            l(ic::APERTURE, "Portrait, soft background", &|s| { person(s, 50.0, 18.0, 0.8); s.bokeh = 60.0; part(s, "Background", Kind::Background, |a| { a.exposure = -0.15; a.saturation = -6.0; }); }),
            l(ic::USERS, "Faces lighter", &|s| { s.profile = Profile::Portrait; s.adj.highlights = -25.0; s.adj.shadows = 18.0; part(s, "Skin", Kind::Skin, |a| { a.exposure = 0.45; a.shadows = 20.0; a.even = 30.0; }); part(s, "Hair", Kind::Hair, |a| { a.exposure = 0.2; a.shadows = 20.0; }); part(s, "Eyes", Kind::Eyes, |a| { a.exposure = 0.3; }); }),
            l(ic::SUN, "Light and airy", &|s| { person(s, 60.0, 25.0, 0.8); s.adj.exposure = 0.5; s.adj.contrast = -10.0; s.adj.highlights = -8.0; s.adj.shadows = 28.0; s.adj.whites = 8.0; s.adj.blacks = 14.0; s.adj.saturation = -6.0; s.adj.temp = 4.0; }),
            l(ic::SUN_HORIZON, "Warm portrait", &|s| { person(s, 50.0, 20.0, 0.8); s.adj.temp = 12.0; s.adj.vibrance = 6.0; s.grade[2] = [48.0, 16.0, 0.0]; s.grade[0] = [25.0, 8.0, 0.0]; s.glow = 14.0; }),
            l(ic::HEART, "Wedding", &|s| { person(s, 55.0, 24.0, 0.8); s.adj.exposure = 0.32; s.adj.highlights = -22.0; s.adj.shadows = 18.0; s.adj.contrast = -4.0; s.grade[2] = [44.0, 10.0, 0.0]; s.glow = 10.0; }),
            l(ic::BABY, "Children", &|s| { person(s, 25.0, 10.0, 0.7); s.adj.exposure = 0.2; s.adj.contrast = -8.0; s.adj.shadows = 16.0; s.adj.vibrance = 12.0; s.adj.temp = 5.0; }),
            l(ic::IDENTIFICATION_CARD, "Strong character", &|s| { s.profile = Profile::Portrait; s.adj.contrast = 10.0; s.adj.saturation = -14.0; s.adj.shadows = 10.0; s.vignette = -18.0; s.sharp = 55.0; part(s, "Skin", Kind::Skin, |a| { a.clarity = 22.0; a.texture = 24.0; }); part(s, "Eyes", Kind::Eyes, |a| { a.exposure = 0.3; a.clarity = 20.0; a.sharp = 25.0; }); }),
            l(ic::MOON, "Dramatic portrait", &|s| { person(s, 45.0, 14.0, 1.0); s.adj.contrast = 16.0; s.adj.highlights = -18.0; s.vignette = -22.0; part(s, "Background", Kind::Background, |a| { a.exposure = -0.9; a.saturation = -20.0; a.clarity = -10.0; }); }),
            l(ic::CIRCLE_HALF, "Black and white portrait", &|s| { person(s, 50.0, 14.0, 1.1); s.mono = true; s.adj.contrast = 14.0; s.mix = [16.0, 20.0, 10.0, -6.0, -12.0, -20.0, -8.0, 6.0]; s.grain = 4.0; }),
        ] },
        Group { icon: ic::MOUNTAINS, name: "Landscapes", looks: vec![
            l(ic::MOUNTAINS, "Landscape", &|s| { s.profile = Profile::Landscape; s.adj.dehaze = 10.0; s.adj.clarity = 12.0; s.adj.highlights = -30.0; s.adj.shadows = 20.0; }),
            l(ic::SUN_HORIZON, "Golden evening", &|s| { s.adj.temp = 18.0; s.adj.vibrance = 10.0; s.grade[2] = [75.0, 26.0, 0.0]; s.grade[0] = [250.0, 10.0, 0.0]; s.adj.highlights = -15.0; }),
            l(ic::SNOWFLAKE, "Cool morning", &|s| { s.adj.temp = -14.0; s.grade[0] = [235.0, 20.0, 0.0]; s.adj.contrast = -6.0; s.adj.shadows = 12.0; }),
            l(ic::CLOUD_SUN, "Deep blue sky", &|s| { s.profile = Profile::Landscape; s.adj.highlights = -20.0; part(s, "Sky", Kind::Sky, |a| { a.exposure = -0.45; a.contrast = 12.0; a.dehaze = 14.0; a.saturation = 12.0; }); }),
            l(ic::CLOUD_FOG, "Haze away", &|s| { s.adj.dehaze = 38.0; s.adj.contrast = 6.0; s.adj.vibrance = 8.0; s.adj.shadows = 14.0; }),
            l(ic::TREE_EVERGREEN, "Forest", &|s| { s.adj.highlights = -28.0; s.adj.shadows = 16.0; s.adj.clarity = 8.0; s.hsl[2][1] = -12.0; s.hsl[3][0] = 6.0; s.hsl[3][1] = -14.0; s.hsl[3][2] = -10.0; s.grade[2] = [58.0, 10.0, 0.0]; }),
        ] },
        Group { icon: ic::SUN, name: "Every day", looks: vec![
            l(ic::SPARKLE, "Clear and fresh", &|s| { s.adj.contrast = 8.0; s.adj.highlights = -18.0; s.adj.shadows = 14.0; s.adj.clarity = 7.0; s.adj.vibrance = 12.0; s.adj.dehaze = 4.0; }),
            l(ic::SUN, "Lighter", &|s| { s.adj.exposure = 0.4; s.adj.highlights = -28.0; s.adj.shadows = 26.0; }),
            l(ic::LAMP, "Evening light indoors", &|s| { s.adj.temp = -10.0; s.adj.shadows = 20.0; s.adj.highlights = -22.0; s.noise = 30.0; s.noise_colour = 40.0; }),
            l(ic::DROP, "High ISO", &|s| { s.noise = 55.0; s.noise_colour = 50.0; s.sharp = 35.0; s.sharp_edges = 55.0; }),
        ] },
        Group { icon: ic::FILM_STRIP, name: "Film", looks: vec![
            l(ic::FILM_STRIP, "Soft film", &|s| { s.adj.contrast = -10.0; s.curve[0] = vec![[0.0, 0.06], [0.25, 0.255], [0.75, 0.765], [1.0, 0.96]]; s.adj.saturation = -8.0; s.grade[0] = [205.0, 12.0, 0.0]; s.grade[2] = [70.0, 12.0, 0.0]; s.grain = 18.0; }),
            l(ic::SUN, "Warm film", &|s| { s.adj.temp = 8.0; s.curve[0] = vec![[0.0, 0.045], [0.25, 0.24], [0.75, 0.775], [1.0, 0.975]]; s.hsl[3][0] = -10.0; s.hsl[3][1] = -18.0; s.grade[2] = [50.0, 16.0, 0.0]; s.grain = 14.0; }),
            l(ic::FILM_SLATE, "Cinema", &|s| { s.adj.contrast = 8.0; s.adj.saturation = -10.0; s.grade[0] = [200.0, 22.0, 0.0]; s.grade[2] = [40.0, 18.0, 0.0]; s.adj.highlights = -18.0; s.curve[0] = vec![[0.0, 0.03], [0.5, 0.5], [1.0, 0.97]]; }),
            l(ic::HOURGLASS, "Old photo", &|s| { s.mono = true; s.adj.contrast = -6.0; s.grade[3] = [38.0, 26.0, 0.0]; s.curve[0] = vec![[0.0, 0.08], [0.5, 0.52], [1.0, 0.94]]; s.grain = 26.0; s.vignette = -16.0; }),
        ] },
        Group { icon: ic::CIRCLE_HALF, name: "B & W", looks: vec![
            l(ic::CIRCLE_HALF, "Black and white", &|s| { s.mono = true; s.adj.contrast = 14.0; s.adj.clarity = 8.0; s.mix = [10.0, 14.0, 12.0, 0.0, -10.0, -25.0, -10.0, 0.0]; }),
            l(ic::CLOUD_MOON, "Black and white, dark sky", &|s| { s.mono = true; s.adj.contrast = 22.0; s.adj.clarity = 14.0; s.mix = [15.0, 25.0, 20.0, 5.0, -40.0, -65.0, -30.0, 0.0]; s.grain = 12.0; }),
            l(ic::BIRD, "Black and white bird", &|s| { s.mono = true; s.adj.contrast = 10.0; s.adj.highlights = -25.0; s.mix = [8.0, 14.0, 6.0, -20.0, -15.0, -25.0, 0.0, 0.0]; part(s, "Background", Kind::Background, |a| { a.exposure = -0.5; a.clarity = -10.0; }); part(s, "Subject", Kind::Subject, |a| { a.exposure = 0.2; a.texture = 26.0; a.clarity = 10.0; }); }),
            l(ic::FEATHER, "Soft grey", &|s| { s.mono = true; s.adj.contrast = -12.0; s.adj.shadows = 18.0; s.curve[0] = vec![[0.0, 0.05], [0.5, 0.52], [1.0, 0.96]]; s.grain = 10.0; }),
        ] },
    ]
}
/// The user's own looks: name, file, settings. Lightroom presets in the folder count too.
pub fn own() -> Vec<(String, PathBuf, Settings)> { let mut l: Vec<_> = std::fs::read_dir(folder()).into_iter().flatten().flatten().map(|e| e.path()).filter_map(|p| { let e = crate::decode::ext(&p); let s = match e.as_str() { "develop" => serde_json::from_slice(&std::fs::read(&p).ok()?).ok()?, "xmp" => super::xmp::read(&std::fs::read_to_string(&p).ok()?).ok()?, _ => return None }; Some((p.file_stem()?.to_string_lossy().into_owned(), p, s)) }).collect(); l.sort_by_key(|x| x.0.to_lowercase()); l }
pub fn clean(n: &str) -> String { let s: String = n.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { ' ' } else { c }).collect(); s.trim().trim_end_matches('.').chars().take(80).collect() }
pub fn keep(name: &str, s: &Settings) -> Result<(), String> { let n = clean(name); if n.is_empty() { return Err("a name is needed".into()); } let mut s = s.clone(); s.crop = [0.0, 0.0, 1.0, 1.0]; s.angle = 0.0; s.turns = 0; s.flip = false; s.flop = false; s.tall = 0.0; s.wide = 0.0; s.spots.clear(); s.masks.retain(|m| m.parts.iter().all(|p| p.kind.found())); std::fs::create_dir_all(folder()).map_err(|e| e.to_string())?; crate::meta::replace_file(&folder().join(format!("{n}.develop")), &serde_json::to_vec_pretty(&s).map_err(|e| e.to_string())?, false) }
/// Puts a look on a photo; crop and repairs of the photo stay.
pub fn put(now: &Settings, look: &Settings, k: f32) -> Settings { let mut s = now.clone(); let mut l = look.at_strength(k); if l.wb.is_none() { l.wb = now.wb; } if look.masks.is_empty() { l.masks = now.masks.clone(); } else { for m in &mut l.masks { m.amount = (m.amount * k).clamp(0.0, 200.0); } } s.take(&l, &[true, true, true, true, true, true, false, true, false]); s.lens_bend = now.lens_bend; s }

//! Understands simple wishes in English and Vietnamese without any AI: "a little brighter", "trời tối hơn một chút", "blur-free background darker".
use super::settings::*;
/// Small letters without Vietnamese marks.
pub fn plain(s: &str) -> String { crate::know::plain(s) }
#[derive(Debug, PartialEq, Clone)]
pub enum Wish { /// changes to the settings, and a short report
    Set(Box<Settings>, Vec<String>), Auto, Reset, Undo, Level, Three, Export, None }
/// (words, number in Adj::list, normal step). The direction is part of the words.
const WORDS: &[(&[&str], usize, f32)] = &[
    (&["brighter", "lighter", "sang hon", "sang len", "lam sang", "tang sang", "too dark", "toi qua", "brighten", "sang"], 0, 0.5), (&["darker", "toi hon", "toi di", "lam toi", "giam sang", "too bright", "sang qua", "darken", "toi"], 0, -0.5),
    (&["less contrast", "giam tuong phan", "bot tuong phan", "softer", "diu hon"], 1, -20.0), (&["contrast", "tuong phan"], 1, 20.0),
    (&["highlights down", "recover highlights", "chay sang", "giam vung sang", "blown", "clouds back"], 2, -45.0), (&["lift shadows", "open shadows", "shadows up", "vung toi", "keo vung toi", "backlit", "nguoc sang"], 3, 40.0),
    (&["warmer", "am hon", "am len", "too cold", "lanh qua", "vang hon"], 6, 22.0), (&["cooler", "colder", "lanh hon", "mat hon", "too warm", "vang qua", "am qua", "xanh hon"], 6, -22.0), (&["too green", "xanh la qua", "more magenta"], 7, 15.0), (&["too pink", "hong qua", "more green"], 7, -15.0),
    (&["less colour", "less color", "less saturated", "nhat mau", "bot mau", "giam mau", "too colourful", "too colorful", "mau gat"], 9, -25.0), (&["more colour", "more color", "colourful", "colorful", "vivid", "ruc ro", "tuoi hon", "tuoi mau", "dam mau", "them mau", "saturated"], 9, 28.0),
    (&["feather detail", "more detail", "texture", "chi tiet", "long chim ro"], 11, 25.0), (&["clarity", "do trong", "ro net", "noi khoi", "pop"], 12, 20.0), (&["dehaze", "haze", "fog", "suong", "mu", "duc"], 13, 28.0),
    (&["sharper", "sharpen", "sharp", "net hon", "tang net", "lam net", "sac net"], 14, 30.0), (&["noise", "grainy", "nhieu hat", "khu nhieu", "giam nhieu", "bot nhieu", "hat"], 15, 40.0), (&["smooth skin", "smoother", "min da", "da min", "lam min"], 16, 45.0),
];
pub fn understand(text: &str, now: &Settings, vi: bool) -> Wish {
    let t = format!(" {} ", plain(text).replace([',', '.', '!', '?', ';'], " , ")); let has = |w: &str| find(&t, w).is_some();
    if ["undo", "go back", "hoan tac", "quay lai", "tro lai"].iter().any(|w| has(w)) { return Wish::Undo; }
    if ["reset", "original", "start again", "ve goc", "lam lai", "xoa het", "ban dau"].iter().any(|w| has(w)) { return Wish::Reset; }
    if ["three styles", "3 styles", "ba kieu", "3 kieu", "goi y mau", "suggest", "goi y"].iter().any(|w| has(w)) { return Wish::Three; }
    if ["straighten", "horizon", "can ngang", "nghieng", "chan troi", "thang lai"].iter().any(|w| has(w)) { return Wish::Level; }
    if ["export", "save as jpeg", "xuat anh", "xuat file", "luu anh"].iter().any(|w| has(w)) { return Wish::Export; }
    let mut s = now.clone(); let mut said = vec![]; let mut any = false;
    // every part between "and", "but", commas may speak about another place
    let parts = { let mut p = t.clone(); for w in [" and ", " but ", " then ", " va ", " nhung ", " roi ", " con "] { p = p.replace(w, " , "); } p.split(',').map(|x| format!(" {} ", x.trim())).filter(|x| x.len() > 3).collect::<Vec<_>>() }; let mut place: Option<Kind> = None;
    for p in &parts {
        let mut p = p.clone(); let mut spot = None; for (w, k) in [("background", Kind::Background), ("hau canh", Kind::Background), ("phong nen", Kind::Background), ("phia sau", Kind::Background), ("nen", Kind::Background), ("bau troi", Kind::Sky), ("sky", Kind::Sky), ("troi", Kind::Sky), ("chu the", Kind::Subject), ("subject", Kind::Subject), ("con chim", Kind::Subject), ("chim", Kind::Subject), ("bird", Kind::Subject), ("animal", Kind::Subject), ("con vat", Kind::Subject), ("person", Kind::Subject), ("nguoi", Kind::Subject), ("under the eyes", Kind::UnderEyes), ("duoi mat", Kind::UnderEyes), ("quang mat", Kind::UnderEyes), ("eyes", Kind::Eyes), ("eye", Kind::Eyes), ("mat", Kind::Eyes), ("face", Kind::Face), ("skin", Kind::Skin), ("teeth", Kind::Teeth), ("rang", Kind::Teeth), ("lips", Kind::Lips), ("doi moi", Kind::Lips), ("hair", Kind::Hair), ("mai toc", Kind::Hair), ("toc", Kind::Hair), ("clothes", Kind::Clothes), ("quan ao", Kind::Clothes), ("khuon mat", Kind::Face), ("lan da", Kind::Skin)] { if let Some(i) = find(&p, w) { if w == "mat" && (find(&p, "mat hon").is_some() || find(&p, "khuon mat").is_some()) { continue; } spot = Some(k); p.replace_range(i..i + w.len(), " "); break; } }
        if spot.is_some() { place = spot; } if ["whole", "everything", "toan bo", "ca anh", "ca buc", "all of it"].iter().any(|w| find(&p, w).is_some()) { place = None; }
        let k = if ["a little", "slightly", "a bit", "a touch", "mot chut", "mot it", "hoi", "ti xiu", "chut"].iter().any(|w| find(&p, w).is_some()) { 0.5 } else if ["much", "very", "a lot", "strong", "way", "nhieu hon", "rat", "manh", "that", "qua nhieu"].iter().any(|w| find(&p, w).is_some()) { 1.7 } else { 1.0 };
        if ["black and white", "monochrome", "b&w", "den trang"].iter().any(|w| find(&p, w).is_some()) { s.mono = true; any = true; said.push(if vi { "đen trắng" } else { "black and white" }.into()); p = p.replace("den trang", " ").replace("black and white", " "); }
        if ["vignette", "toi goc", "vien toi", "goc toi"].iter().any(|w| find(&p, w).is_some()) { s.vignette = (s.vignette - 25.0 * k).max(-100.0); any = true; said.push(format!("{} {:.0}", if vi { "tối góc" } else { "vignette" }, s.vignette)); continue; }
        let mut used: Vec<usize> = vec![]; let mut q = p.clone();
        for (w, n, st) in WORDS { let Some((i, len)) = w.iter().filter_map(|w| find(&q, w).map(|i| (i, w.len()))).max_by_key(|x| x.1) else { continue }; if used.contains(n) { continue; } q.replace_range(i..i + len, " "); used.push(*n);
            let less = *n > 0 && *st > 0.0 && ["less", "bot", "giam", "reduce", "lower"].iter().any(|w| find(&q, w).is_some()) && !matches!(n, 13 | 15); let d = st * k * if less { -1.0 } else { 1.0 };
            let name = [("exposure", "độ sáng"), ("contrast", "tương phản"), ("highlights", "vùng sáng"), ("shadows", "vùng tối"), ("whites", "trắng"), ("blacks", "đen"), ("warmth", "độ ấm"), ("tint", "sắc hồng/xanh"), ("saturation", "bão hòa"), ("vibrance", "màu tươi"), ("hue", "sắc màu"), ("texture", "chi tiết nhỏ"), ("clarity", "độ nổi khối"), ("dehaze", "khử mù"), ("sharpness", "độ nét"), ("noise reduction", "khử nhiễu"), ("smoothness", "độ mịn")][*n];
            let adj = match &place { None => &mut s.adj, Some(k) => { let i = match s.masks.iter().position(|m| m.parts.len() == 1 && m.parts[0].kind == *k && !m.invert && !m.parts[0].invert) { Some(i) => i, None => { s.masks.push(Mask::new(&place_name(k, vi), k.clone())); s.masks.len() - 1 } }; &mut s.masks[i].adj } };
            let mut l = adj.list(); let lim = if *n == 0 { 4.0 } else { 100.0 }; l[*n] = (l[*n] + d).clamp(-lim, lim); *adj = Adj::from_list(&l); any = true; let shown = if *n == 0 { format!("{:+.2}", d) } else { format!("{:+.0}", d) };
            said.push(match &place { None => format!("{} {shown}", if vi { name.1 } else { name.0 }), Some(k) => format!("{}: {} {shown}", place_name(k, vi), if vi { name.1 } else { name.0 }) });
        }
    }
    if any { return Wish::Set(Box::new(s), said); } if ["auto", "improve", "better", "fix it", "tu dong", "dep hon", "lam dep", "chinh giup", "sua giup"].iter().any(|w| has(w)) { return Wish::Auto; } Wish::None
}
pub fn place_name(k: &Kind, vi: bool) -> String { let (e, v) = match k { Kind::Subject => ("Subject", "Chủ thể"), Kind::Background => ("Background", "Hậu cảnh"), Kind::Sky => ("Sky", "Bầu trời"), Kind::Skin => ("Skin", "Da"), Kind::Eyes => ("Eyes", "Mắt"), Kind::Face => ("Face", "Khuôn mặt"), Kind::UnderEyes => ("Under the eyes", "Dưới mắt"), Kind::Teeth => ("Teeth", "Răng"), Kind::Lips => ("Lips", "Môi"), Kind::Hair => ("Hair", "Tóc"), Kind::Clothes => ("Clothes", "Quần áo"), Kind::Object(_) => ("Object", "Vật trong khung"), Kind::Rect(..) => ("Box", "Khung"), Kind::Circle(..) => ("Circle", "Vòng tròn"), Kind::Linear(..) => ("Gradient", "Dải chuyển"), Kind::Brush(_) => ("Brush", "Cọ vẽ"), Kind::Luma(..) => ("Brightness", "Theo độ sáng"), Kind::Color(..) => ("Colour", "Theo màu") }; if vi { v } else { e }.into() }
/// Whole words only.
fn find(t: &str, w: &str) -> Option<usize> { let b = t.as_bytes(); t.match_indices(w).map(|m| m.0).find(|i| { let e = i + w.len(); (*i == 0 || !b[i - 1].is_ascii_alphanumeric()) && (e >= b.len() || !b[e].is_ascii_alphanumeric()) }) }
#[cfg(test)] mod tests {
    use super::*;
    fn set(t: &str) -> Settings { match understand(t, &Settings::default(), false) { Wish::Set(s, _) => *s, o => panic!("{t}: {o:?}") } }
    #[test] fn simple_wishes() {
        assert_eq!(set("make it a little brighter").adj.exposure, 0.25); assert_eq!(set("tối hơn một chút").adj.exposure, -0.25); assert!(set("ấm hơn").adj.temp > 0.0); assert!(set("ảnh mát hơn").adj.temp < 0.0 && set("ảnh mát hơn").masks.is_empty());
        let s = set("Bầu trời tối hơn, con chim sáng lên và nét hơn"); assert_eq!(s.masks.len(), 2); assert!(s.masks[0].parts[0].kind == Kind::Sky && s.masks[0].adj.exposure < 0.0); assert!(s.masks[1].parts[0].kind == Kind::Subject && s.masks[1].adj.exposure > 0.0 && s.masks[1].adj.sharp > 0.0); assert_eq!(s.adj.exposure, 0.0);
        let s = set("darker background and more contrast on the bird"); assert!(s.masks[0].adj.exposure < 0.0 && s.masks[1].adj.contrast > 0.0); assert!(set("đen trắng").mono); assert!(set("less contrast").adj.contrast < 0.0); assert!(set("giảm nhiễu").adj.noise > 0.0); assert!(set("reduce noise a lot").adj.noise > 60.0);
        for (t, w) in [("undo", Wish::Undo), ("về gốc", Wish::Reset), ("tự động", Wish::Auto), ("cân ngang giúp tôi", Wish::Level), ("what is the time", Wish::None), ("gợi ý màu", Wish::Three)] { assert_eq!(understand(t, &Settings::default(), true), w, "{t}"); }
    }
}

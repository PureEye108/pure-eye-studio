//! Videos: a still for the lists, and frames and sound in step for the player. The work is done by ffmpeg, which comes along for the films.
use crate::{decode::{self, Pic, Shot}, film::util::tool};
use std::{io::Read, path::{Path, PathBuf}, process::{Child, Stdio}, sync::{atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::SeqCst}, mpsc, Arc, Mutex}, time::Duration};

pub const VIDEO: &[&str] = &["mp4", "mov", "m4v", "avi", "mkv", "mts", "m2ts", "ts", "3gp", "3g2", "webm", "wmv", "asf", "mpg", "mpeg", "m2v", "mxf", "flv", "f4v", "vob", "ogv", "divx", "lrv", "insv", "360", "nev", "braw", "r3d", "crm", "rmf", "mlv"];
/// RAW videos of cameras. Most of them can only be decoded by programs of the makers.
pub const RAW_VIDEO: &[&str] = &["nev", "braw", "r3d", "crm", "rmf", "mlv"];
pub fn is_video(p: &Path) -> bool { VIDEO.contains(&decode::ext(p).as_str()) }
/// Everything that is shown in the lists.
pub fn is_shown(p: &Path) -> bool { decode::is_picture(p) && !crate::craft::is_work(p) || is_video(p) }

#[derive(Clone, Debug, Default)]
pub struct Facts { pub w: usize, pub h: usize, pub fps: f64, pub secs: f64, pub sound: bool, pub codec: String, /// linear light of a sensor; bright HDR
    pub bayer: bool, pub hdr: bool }
fn facts_of(t: &str) -> Option<Facts> {
    let v = t.lines().find(|l| l.contains("Stream #") && l.contains("Video:") && !l.contains("attached pic"))?; let codec = v.split("Video:").nth(1)?.trim().split([' ', ',']).next().unwrap_or("").to_string();
    let (mut w, mut h) = v.split([',', ' ']).find_map(|s| { let (a, b) = s.split_once('x')?; let (a, b) = (a.parse::<usize>().ok()?, b.parse::<usize>().ok()?); (a > 15 && b > 15).then_some((a, b)) })?;
    let turned = t.lines().filter(|l| l.contains("rotation of")).any(|l| l.split("rotation of").nth(1).and_then(|x| x.trim().split(' ').next()?.parse::<f32>().ok()).is_some_and(|d| (d.abs() - 90.0).abs() < 2.0 || (d.abs() - 270.0).abs() < 2.0)); if turned { std::mem::swap(&mut w, &mut h); }
    let fps = v.split(',').find_map(|s| s.trim().strip_suffix(" fps")?.parse::<f64>().ok()).or_else(|| v.split(',').find_map(|s| s.trim().split(" fps").next()?.parse::<f64>().ok().filter(|_| s.contains(" fps")))).or_else(|| v.split(',').find_map(|s| s.trim().strip_suffix(" tbr")?.parse().ok())).filter(|f| (1.0..=1000.0).contains(f)).unwrap_or(25.0);
    let secs = t.split("Duration: ").nth(1).and_then(|d| { let f: Vec<f64> = d.split(',').next()?.trim().split(':').map(|x| x.parse().ok()).collect::<Option<_>>()?; (f.len() == 3).then(|| f[0] * 3600.0 + f[1] * 60.0 + f[2]) }).unwrap_or(0.0);
    Some(Facts { w, h, fps, secs, sound: t.contains("Audio:"), bayer: v.contains("bayer"), hdr: v.contains("smpte2084"), codec })
}
pub fn facts(p: &Path) -> Option<Facts> { let o = tool("ffmpeg").arg("-hide_banner").arg("-i").arg(p).stdin(Stdio::null()).output().ok()?; facts_of(&String::from_utf8_lossy(&o.stderr)) }
/// The small copy that cameras write beside a RAW video, with the same name.
pub fn copy_of(p: &Path) -> Option<PathBuf> { let s = p.file_stem()?.to_string_lossy().to_lowercase(); let mut v: Vec<PathBuf> = std::fs::read_dir(p.parent()?).ok()?.flatten().map(|e| e.path()).filter(|q| q != p && matches!(decode::ext(q).as_str(), "mp4" | "mov" | "m4v" | "lrv" | "mxf") && q.file_stem().is_some_and(|n| { let n = n.to_string_lossy().to_lowercase(); n == s || n == format!("{s}_proxy") })).collect(); v.sort(); v.into_iter().next() }
/// What is really played for this file: itself, or its small copy.
pub fn playable(p: &Path) -> Result<(PathBuf, Facts, bool), String> {
    let own = facts(p).filter(|f| !f.codec.is_empty() && f.codec != "none" && !f.codec.contains("unknown")); if let Some(f) = own { if !RAW_VIDEO.contains(&decode::ext(p).as_str()) || still(p, 0.0, 64, &f).is_ok() { return Ok((p.into(), f, false)); } }
    if let Some(c) = copy_of(p) { if let Some(f) = facts(&c) { return Ok((c, f, true)); } }
    Err(crate::lang::t(if RAW_VIDEO.contains(&decode::ext(p).as_str()) { "This RAW video can only be decoded by the program of its maker. If the camera also wrote a small MP4 with the same name, put it beside this file and it is played here." } else { "This video cannot be decoded." }).into())
}
fn look(f: &Facts) -> &'static str { if f.bayer { ",format=rgb48le,lutrgb=r='65535*pow(val/65535\\,0.45)':g='65535*pow(val/65535\\,0.45)':b='65535*pow(val/65535\\,0.45)'" } else if f.hdr { ",zscale=t=linear:npl=203,format=gbrpf32le,tonemap=hable:desat=0,zscale=p=bt709:t=bt709:m=bt709:r=tv" } else { "" } }
/// One picture of the video.
pub fn still(p: &Path, at: f64, side: usize, f: &Facts) -> Result<Pic, String> {
    let (w, h) = fit(f, side); let mut c = tool("ffmpeg"); c.args(["-v", "error"]); if at > 0.0 { c.args(["-ss", &format!("{at:.3}")]); } let o = c.arg("-i").arg(p).args(["-frames:v", "1", "-an", "-sn", "-vf", &format!("scale={w}:{h}{},format=rgba", look(f)), "-f", "rawvideo", "-"]).stdin(Stdio::null()).output().map_err(|e| e.to_string())?;
    if o.stdout.len() < w * h * 4 && at > 0.0 { return still_slow(p, at, w, h, f); }
    if o.stdout.len() < w * h * 4 { return Err(String::from_utf8_lossy(&o.stderr).lines().next().unwrap_or("no picture").to_string()); } let mut px = o.stdout; px.truncate(w * h * 4); px.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255); Ok(Pic { w, h, px })
}
/// The same when a jump finds no whole picture: read from the beginning.
fn still_slow(p: &Path, at: f64, w: usize, h: usize, f: &Facts) -> Result<Pic, String> { let o = tool("ffmpeg").args(["-v", "error", "-an", "-i"]).arg(p).args(["-frames:v", "1", "-an", "-sn", "-vf", &format!("trim=start={at:.3},scale={w}:{h}{},format=rgba", look(f)), "-f", "rawvideo", "-"]).stdin(Stdio::null()).output().map_err(|e| e.to_string())?; if o.stdout.len() < w * h * 4 { return Err("no picture".into()); } let mut px = o.stdout; px.truncate(w * h * 4); px.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255); Ok(Pic { w, h, px }) }
fn fit(f: &Facts, side: usize) -> (usize, usize) { let k = (side as f64 / f.w.max(f.h) as f64).min(1.0); let e = |x: usize| (((x as f64 * k / 2.0).round() as usize) * 2).max(2); (e(f.w), e(f.h)) }
/// The largest JPEG at the beginning or the end of a file: many cameras put a picture into their RAW videos.
fn inside(p: &Path) -> Option<Pic> {
    use std::io::{Seek, SeekFrom}; let mut f = std::fs::File::open(p).ok()?; let n = f.metadata().ok()?.len(); let part = 12u64 << 20; let mut best: Option<Pic> = None;
    for from in [0, n.saturating_sub(part)] { let mut d = vec![]; f.seek(SeekFrom::Start(from)).ok()?; (&mut f).take(part).read_to_end(&mut d).ok()?; let mut i = 0; let mut seen = 0; while let Some(k) = d[i..].windows(4).position(|w| w[0] == 0xff && w[1] == 0xd8 && w[2] == 0xff && w[3] >= 0xc0) { i += k; if let Ok(s) = decode::open_bytes(&d[i..], "jpg", 0, false) { if s.pic.w >= 160 && best.as_ref().is_none_or(|b| s.pic.w > b.w) { best = Some(s.pic); } } i += 4; seen += 1; if seen > 12 { break; } } if n <= part { break; } } best
}
/// The still of a video for lists and the preview.
pub fn poster(p: &Path, side: usize) -> Result<Shot, String> {
    let side = if side == 0 { 3840 } else { side }; let (pic, full) = match playable(p) { Ok((q, f, _)) => { let at = (f.secs * 0.1).min(2.0); (still(&q, at, side, &f).or_else(|_| still(&q, 0.0, side, &f))?, (f.w, f.h)) } Err(e) => { let q = inside(p).ok_or(e)?; let s = (q.w, q.h); let (w, h) = q.fit(side, side); (if w < q.w { q.resized(w, h) } else { q }, s) } }; Ok(Shot { pic, full, frames: vec![], developed: false })
}
/// A round sign in the middle, so that a video is known in every list.
pub fn sign(p: &mut Pic) {
    let r = p.w.min(p.h) as f32 * 0.16; let (cx, cy) = (p.w as f32 / 2.0, p.h as f32 / 2.0);
    for y in (cy - r - 1.0).max(0.0) as usize..((cy + r + 2.0) as usize).min(p.h) { for x in (cx - r - 1.0).max(0.0) as usize..((cx + r + 2.0) as usize).min(p.w) { let (u, v) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy); let round = (r - u.hypot(v)).clamp(0.0, 1.0); if round <= 0.0 { continue; } let (a, b) = (u + r * 0.32, v.abs()); let tri = (a.min((r * 0.86 - a) * 0.5 - b * 0.9) + 0.5).clamp(0.0, 1.0); let o = &mut p.px[(y * p.w + x) * 4..][..3]; for c in o { let d = *c as f32 * (1.0 - 0.6 * round); *c = (d + (255.0 - d) * tri * round) as u8; } } }
}

// ---------- playing ----------
pub struct Frame { pub at: f64, pub w: usize, pub h: usize, pub px: Vec<u8> }
/// Stops the program behind it when it is not needed any more.
struct Kid(Arc<Mutex<Option<Child>>>);
impl Drop for Kid { fn drop(&mut self) { if let Some(mut c) = self.0.lock().unwrap_or_else(|e| e.into_inner()).take() { let _ = c.kill(); let _ = c.wait(); } } }
/// Pictures and sound from one place on.
pub struct Run { pub frames: mpsc::Receiver<Frame>, pub done: Arc<AtomicBool>, pub from: f64, pub sound: Option<Sound>, _v: Kid }
pub struct Sound { played: Arc<AtomicU64>, go: Arc<AtomicBool>, stop: Arc<AtomicBool>, volume: Arc<AtomicU32>, pub ended: Arc<AtomicBool>, _k: Kid }
impl Drop for Sound { fn drop(&mut self) { self.stop.store(true, SeqCst); } }
impl Sound {
    pub fn go(&self, on: bool) { self.go.store(on, SeqCst); }
    pub fn volume(&self, v: f32) { self.volume.store(v.to_bits(), SeqCst); }
    /// Seconds that were really heard.
    pub fn heard(&self) -> f64 { self.played.load(SeqCst) as f64 / 96_000.0 }
}
struct Pcm { rx: mpsc::Receiver<Vec<i16>>, now: std::vec::IntoIter<i16>, played: Arc<AtomicU64>, ended: Arc<AtomicBool>, n: u32 }
impl Iterator for Pcm { type Item = i16; fn next(&mut self) -> Option<i16> {
    loop { if let Some(s) = self.now.next() { self.n += 1; if self.n == 512 { self.n = 0; self.played.fetch_add(512, SeqCst); } return Some(s); }
        match self.rx.try_recv() { Ok(v) => self.now = v.into_iter(), Err(mpsc::TryRecvError::Empty) => return Some(0), Err(_) => { self.ended.store(true, SeqCst); return None; } } }
} }
impl rodio::Source for Pcm { fn current_frame_len(&self) -> Option<usize> { None } fn channels(&self) -> u16 { 2 } fn sample_rate(&self) -> u32 { 48_000 } fn total_duration(&self) -> Option<Duration> { None } }

fn tempo(s: f64) -> String { let mut v = vec![]; let mut s = s; while s < 0.5 { v.push("atempo=0.5".to_string()); s /= 0.5; } while s > 2.0 { v.push("atempo=2.0".to_string()); s /= 2.0; } v.push(format!("atempo={s:.4}")); v.join(",") }
fn sound(p: &Path, from: f64, speed: f64, volume: f32) -> Option<Sound> {
    let mut c = tool("ffmpeg"); c.args(["-v", "error", "-vn", "-ss", &format!("{from:.3}"), "-i"]).arg(p).args(["-vn", "-sn", "-af", &tempo(speed), "-ac", "2", "-ar", "48000", "-f", "s16le", "-"]).stdin(Stdio::null()).stderr(Stdio::null()).stdout(Stdio::piped()); let mut k = c.spawn().ok()?; let mut o = k.stdout.take()?; let kid = Arc::new(Mutex::new(Some(k)));
    let (tx, rx) = mpsc::sync_channel::<Vec<i16>>(24); std::thread::spawn(move || { let mut b = vec![0u8; 16384]; loop { let mut n = 0; while n < b.len() { match o.read(&mut b[n..]) { Ok(0) | Err(_) => break, Ok(k) => n += k } } if n < 4 { return; } if tx.send(b[..n / 4 * 4].chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect()).is_err() { return; } } });
    let s = Sound { played: Default::default(), go: Default::default(), stop: Default::default(), volume: Arc::new(AtomicU32::new(volume.to_bits())), ended: Default::default(), _k: Kid(kid) };
    let (played, go, stop, vol, ended) = (s.played.clone(), s.go.clone(), s.stop.clone(), s.volume.clone(), s.ended.clone());
    // the sound device belongs to one thread
    std::thread::spawn(move || { let e2 = ended.clone(); let Some((_o, sink)) = rodio::OutputStream::try_default().ok().and_then(|(o, h)| Some((o, rodio::Sink::try_new(&h).ok()?))) else { e2.store(true, SeqCst); return }; sink.pause(); sink.append(Pcm { rx, now: vec![].into_iter(), played, ended, n: 0 }); while !stop.load(SeqCst) { sink.set_volume(f32::from_bits(vol.load(SeqCst))); if go.load(SeqCst) { if sink.is_paused() { sink.play(); } } else if !sink.is_paused() { sink.pause(); } std::thread::sleep(Duration::from_millis(8)); } sink.stop(); });
    Some(s)
}
/// Starts at `from` seconds. `side`: the longest side the pictures need. `with`: sound too.
pub fn run(p: &Path, f: &Facts, from: f64, speed: f64, side: usize, with: bool, volume: f32, wake: impl Fn() + Send + 'static) -> Result<Run, String> {
    let (w, h) = fit(f, side); let fps = f.fps.min(60.0); let tail = format!("fps={fps},scale={w}:{h}:flags=bilinear{},format=rgba", look(f)); let start = { let p = p.to_path_buf(); move |way: u8| { let mut c = tool("ffmpeg"); c.args(["-v", "error"]); if way == 0 { c.args(["-hwaccel", "auto"]); } c.arg("-an"); let vf = if way < 2 { c.args(["-ss", &format!("{from:.3}")]); format!("setpts=PTS/{speed},{tail}") } else { format!("trim=start={from:.3},setpts=(PTS-STARTPTS)/{speed},{tail}") }; c.arg("-i").arg(&p).args(["-an", "-sn", "-vf", &vf, "-f", "rawvideo", "-"]).stdin(Stdio::null()).stderr(Stdio::null()).stdout(Stdio::piped()).spawn() } };
    let k = start(0).map_err(|e| e.to_string())?; let kid = Arc::new(Mutex::new(Some(k))); let (tx, rx) = mpsc::sync_channel::<Frame>(5); let done = Arc::new(AtomicBool::new(false)); let (d, k2) = (done.clone(), kid.clone());
    std::thread::spawn(move || {
        let mut n = 0u64; for turn in 0..3u8 { let Some(mut o) = k2.lock().unwrap_or_else(|e| e.into_inner()).as_mut().and_then(|k| k.stdout.take()) else { return };
            loop { let mut px = vec![0u8; w * h * 4]; if o.read_exact(&mut px).is_err() { break; } if tx.send(Frame { at: from + n as f64 / fps * speed, w, h, px }).is_err() { return; } n += 1; wake(); }
            // the graphics card could not do it: once more with the processor; no whole picture after this place: from the beginning of the file
            if n > 0 || turn == 2 { break; } let mut g = k2.lock().unwrap_or_else(|e| e.into_inner()); if g.is_none() { return; } if let Some(mut k) = g.take() { let _ = k.kill(); let _ = k.wait(); } match start(turn + 1) { Ok(k) => *g = Some(k), Err(_) => break } }
        d.store(true, SeqCst); wake();
    });
    Ok(Run { frames: rx, done, from, sound: if with && f.sound { sound(p, from, speed, volume) } else { None }, _v: Kid(kid) })
}
pub fn clock(s: f64) -> String { let s = s.max(0.0) as u64; if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) } }

#[cfg(test)] mod tests { use super::*;
    #[test] fn facts_are_read() { let t = "  Duration: 00:01:02.50, start: 0.000000, bitrate: 1 kb/s\n  Stream #0:0[0x1](und): Video: hevc (Main 10) (hvc1 / 0x31637668), yuv420p10le(tv, bt2020nc/bt2020/smpte2084), 3840x2160 [SAR 1:1 DAR 16:9], 1 kb/s, 59.94 fps, 59.94 tbr, 60k tbn (default)\n      displaymatrix: rotation of -90.00 degrees\n  Stream #0:1: Audio: aac"; let f = facts_of(t).unwrap(); assert_eq!((f.w, f.h, f.sound, f.hdr, f.codec.as_str()), (2160, 3840, true, true, "hevc")); assert!((f.fps - 59.94).abs() < 0.01 && (f.secs - 62.5).abs() < 0.01); assert!(facts_of("nothing").is_none()); }
    #[test] fn speeds() { assert_eq!(tempo(0.25), "atempo=0.5,atempo=0.5000"); assert_eq!(tempo(1.0), "atempo=1.0000"); assert_eq!((clock(65.9), clock(3725.0)), ("1:05".into(), "1:02:05".into())); }
}

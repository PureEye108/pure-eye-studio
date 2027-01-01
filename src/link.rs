//! Shortcuts to the program: in the Start menu (so that the Windows search finds it) and on the desktop. Only for this user, nothing else is installed.
use std::path::PathBuf;
/// 0 Start menu, 1 desktop
#[cfg(windows)] const NAME: &str = if crate::store::VIEWER { "Pure Eye Viewer.lnk" } else { "Pure Eye Studio.lnk" };
/// Shortcuts make sense: Windows, and not the version of the Store, which has its own.
pub fn able() -> bool { cfg!(windows) && crate::store::lent().is_none() && !std::env::current_exe().map(|p| p.to_string_lossy().contains("WindowsApps")).unwrap_or(true) }
/// The version of the Microsoft Store: Windows keeps its folder closed for writing and knows its file types already.
pub fn in_store() -> bool { cfg!(windows) && std::env::current_exe().is_ok_and(|p| p.to_string_lossy().contains("WindowsApps")) }
/// The folder with pictures of this user.
#[cfg(windows)] pub fn pictures() -> Option<PathBuf> {
    use windows::Win32::{System::Com::CoTaskMemFree, UI::Shell::{FOLDERID_Pictures, SHGetKnownFolderPath, KNOWN_FOLDER_FLAG}};
    // SAFETY: the text is copied before its memory is given back
    unsafe { let p = SHGetKnownFolderPath(&FOLDERID_Pictures, KNOWN_FOLDER_FLAG(0), None).ok()?; let s = p.to_string().ok(); CoTaskMemFree(Some(p.0 as *const _)); Some(PathBuf::from(s?)) }
}
#[cfg(not(windows))] pub fn pictures() -> Option<PathBuf> { std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Pictures")).filter(|d| d.is_dir()) }
#[cfg(windows)] pub fn place(desktop: bool) -> Option<PathBuf> {
    use windows::Win32::{System::Com::CoTaskMemFree, UI::Shell::{FOLDERID_Desktop, FOLDERID_Programs, SHGetKnownFolderPath, KNOWN_FOLDER_FLAG}};
    // SAFETY: the text is copied before its memory is given back
    unsafe { let p = SHGetKnownFolderPath(if desktop { &FOLDERID_Desktop } else { &FOLDERID_Programs }, KNOWN_FOLDER_FLAG(0), None).ok()?; let s = p.to_string().ok(); CoTaskMemFree(Some(p.0 as *const _)); Some(PathBuf::from(s?).join(NAME)) }
}
#[cfg(not(windows))] pub fn place(_: bool) -> Option<PathBuf> { None }
pub fn there(desktop: bool) -> bool { place(desktop).is_some_and(|p| p.exists()) }
#[cfg(windows)] pub fn set(desktop: bool, on: bool) -> Result<(), String> {
    use windows::{core::{Interface, HSTRING}, Win32::{System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED}, UI::Shell::{IShellLinkW, ShellLink}}};
    let to = place(desktop).ok_or("no folder")?; if !on { return if to.exists() { std::fs::remove_file(&to).map_err(|e| e.to_string()) } else { Ok(()) }; }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?; if let Some(d) = to.parent() { let _ = std::fs::create_dir_all(d); }
    // a thread of its own: the window has its own rules for these calls
    std::thread::spawn(move || -> Result<(), String> { let e = |e: windows::core::Error| e.to_string();
        // SAFETY: ordinary calls to the shell; everything is freed when it goes out of scope, before CoUninitialize
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); let r = (|| { let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).map_err(e)?; l.SetPath(&HSTRING::from(exe.as_os_str())).map_err(e)?; if let Some(d) = exe.parent() { l.SetWorkingDirectory(&HSTRING::from(d.as_os_str())).map_err(e)?; } l.SetIconLocation(&HSTRING::from(exe.as_os_str()), 0).map_err(e)?; l.SetDescription(&HSTRING::from("Photo viewer and RAW editor")).map_err(e)?; let f: IPersistFile = l.cast().map_err(e)?; f.Save(&HSTRING::from(to.as_os_str()), true).map_err(e) })(); CoUninitialize(); r }
    }).join().unwrap_or_else(|_| Err("stopped".into()))
}
#[cfg(not(windows))] pub fn set(_: bool, _: bool) -> Result<(), String> { Err("only on Windows".into()) }
/// The program lies in another folder than before: the shortcuts that are there follow it.
pub fn renew(last: &mut String) { if !able() { return; } let Ok(e) = std::env::current_exe() else { return }; let e = e.to_string_lossy().into_owned(); if *last == e { return; } let had = !last.is_empty(); *last = e; if had { for d in [false, true] { if there(d) { let _ = set(d, true); } } } }

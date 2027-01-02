//! The drawing thread of `shell`, in C calls for the wallpaper extension in `../extension`. What each call does is written in `host.h` there.
#[path = "../../../adapter/memory.rs"]
mod memory;

use scenes_settings::{Chosen, Scene};
use shell::{abi::HDR, player::{Files, Look, Player}, window::Window};
use std::collections::HashMap;
use std::ffi::{c_char, c_void, CStr, CString};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// Safety: a text that ends in 0, or null.
unsafe fn text<'a>(s: *const c_char) -> &'a str { if s.is_null() { "" } else { CStr::from_ptr(s).to_str().unwrap_or("") } }
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(PoisonError::into_inner) }

/// How many copies of each scene are new to their extras, by the file that says so.
///
/// A graphics driver that fails at an extra can take the whole process with it, and macOS does not start the extension again by itself. So there is a file for as long as a scene has
/// not drawn for a while with its extras. If it is there when the process starts, the last one did not survive them, and they stay off until somebody saves the settings again.
static TRIALS: Mutex<Option<HashMap<PathBuf, u32>>> = Mutex::new(None);
/// So many frames have to be drawn.
const ENOUGH: u64 = 300;
#[derive(Clone, Copy, PartialEq)]
enum Trial { Not, Since(u64), Passed }

pub struct Host {
    player: Player,
    scene: Scene,
    /// What is chosen and the time of day as last heard.
    now: Mutex<(Chosen, f32)>,
    screen: Mutex<f32>,
    /// Its files begin with this. `.trial`: one of them is on trial. `.fell`: the extras have failed.
    files: PathBuf,
    trial: Mutex<Trial>,
}
impl Host {
    fn new(scene: Scene, files: PathBuf) -> Self {
        {
            let mut all = lock(&TRIALS);
            let all = all.get_or_insert_with(HashMap::new);
            // only the first copy can find what another process has left
            if all.insert(files.clone(), all.get(&files).copied().unwrap_or(0)).is_none() && files.with_extension("trial").exists() {
                let _ = std::fs::rename(files.with_extension("trial"), files.with_extension("fell"));
            }
        }
        let crash = CString::new(files.with_extension("crash").to_string_lossy().as_bytes()).unwrap_or_default();
        let player = Player::new(scene.library.to_string_lossy().into_owned(), scene.color, Files { crash, keep: CString::default() });
        player.still(Some(files.clone()));
        player.begins(scene.begins());
        let first = Chosen::first(&scene);
        player.look(Look { fps: first.rate, ..first.look });
        Host { player, scene, now: Mutex::new((first, 12.0)), screen: Mutex::new(60.0), files, trial: Mutex::new(Trial::Not) }
    }
    /// Goes by what this file says. True if that is another way than before.
    fn settings(&self, file: &Path) -> bool {
        let mut new = Chosen::load(&self.scene, file).unwrap_or_else(|| Chosen::first(&self.scene)).for_wallpaper();
        let age = |f: &Path| f.metadata().and_then(|m| m.modified()).ok();
        let fell = self.files.with_extension("fell");
        if let Some(when) = age(&fell) {
            if age(file).is_some_and(|saved| saved > when) { let _ = std::fs::remove_file(&fell); } else { new.look.extras = 0; }
        }
        let mut now = lock(&self.now);
        if new == now.0 { return false; }
        new.tell(&self.player, Some(&now.0), *lock(&self.screen), now.1);
        now.0 = new;
        drop(now);
        if let Trial::Since(_) = std::mem::replace(&mut *lock(&self.trial), Trial::Not) { self.count(-1); } // others begin anew
        true
    }
    fn pace(&self, screen: f32) {
        if screen < 1.0 { return; }
        *lock(&self.screen) = screen;
        self.player.screen(screen);
        self.player.look(lock(&self.now).0.look(screen)); // may want as many as the screen shows
    }
    fn clock(&self, hour: f32) {
        let mut now = lock(&self.now);
        now.1 = hour;
        // a day in ten minutes goes on by itself
        if now.0.day == scenes_settings::REAL { now.0.clock(&self.player, hour); }
    }
    /// The scene is about to draw, and is on trial if it has extras. True as long as it is.
    fn trial(&self, drawing: bool) -> bool {
        let (on, frames) = (drawing && lock(&self.now).0.look.extras & !HDR != 0, self.player.frames());
        let mut trial = lock(&self.trial);
        let was = *trial;
        *trial = match was {
            Trial::Passed => Trial::Passed, // until there are other settings
            _ if !on => Trial::Not,
            Trial::Not => Trial::Since(frames),
            Trial::Since(from) if frames >= from + ENOUGH => Trial::Passed,
            _ => was,
        };
        let (before, still) = (matches!(was, Trial::Since(_)), matches!(*trial, Trial::Since(_)));
        if before != still { self.count(if still { 1 } else { -1 }); }
        still
    }
    fn count(&self, by: i32) {
        let mut all = lock(&TRIALS);
        let n = all.get_or_insert_with(HashMap::new).entry(self.files.clone()).or_insert(0);
        let was = std::mem::replace(n, n.saturating_add_signed(by));
        let file = self.files.with_extension("trial");
        if was == 0 && *n > 0 { let _ = std::fs::File::create(&file).and_then(|f| f.sync_all()); }
        if was > 0 && *n == 0 { let _ = std::fs::remove_file(&file); }
    }
}
impl Drop for Host { fn drop(&mut self) { self.trial(false); } }
#[no_mangle]
pub unsafe extern "C" fn player_new(library: *const c_char, json: *const c_char, folder: *const c_char, id: *const c_char) -> *mut Host {
    let id = text(id);
    let scene = Scene::read(id, Path::new(text(json)), text(library).into()).unwrap_or_else(|_| Scene::new(id, Default::default(), text(library).into()));
    Box::into_raw(Box::new(Host::new(scene, Path::new(text(folder)).join(id))))
}
/// A layer and its size in pixels. The same as in `host.h`.
#[repr(C)]
pub struct Place { layer: *mut c_void, width: u32, height: u32, density: f32 }
#[no_mangle]
pub unsafe extern "C" fn player_windows(p: *const Host, places: *const Place, count: usize) {
    let mut all = (0..count).map(|i| &*places.add(i)).map(|w| Window { raw: w.layer, width: w.width, height: w.height, density: w.density });
    let first = all.next();
    (*p).trial(first.is_some());
    (*p).player.windows(first, all.collect());
}
#[no_mangle]
pub unsafe extern "C" fn player_settings(p: *const Host, file: *const c_char) -> bool { (*p).settings(Path::new(text(file))) }
#[no_mangle]
pub unsafe extern "C" fn player_trial(p: *const Host) -> bool { (*p).trial(true) }
#[no_mangle]
pub unsafe extern "C" fn player_clock(p: *const Host, hour: f32) { (*p).clock(hour) }
#[no_mangle]
pub unsafe extern "C" fn player_present(p: *const Host, moving: bool) { (*p).player.present(moving) }
#[no_mangle]
pub unsafe extern "C" fn player_hide(p: *const Host) { (*p).player.show(false) }
#[no_mangle]
pub unsafe extern "C" fn player_doze(p: *const Host) { (*p).trial(false); (*p).player.doze() }
#[no_mangle]
pub unsafe extern "C" fn player_wake(p: *const Host) { (*p).player.wake() }
#[no_mangle]
pub unsafe extern "C" fn player_rests(p: *const Host) -> bool { (*p).player.rests() }
#[no_mangle]
pub unsafe extern "C" fn player_pace(p: *const Host, screen: f32) { (*p).pace(screen) }
#[no_mangle]
pub unsafe extern "C" fn player_picture(p: *const Host, width: u32, height: u32, bgra: *mut u8, row: usize, patience: f32) -> bool {
    let Some(rgba) = (*p).player.picture(width, height, Duration::from_secs_f32(patience)) else { return false };
    for (y, line) in rgba.chunks_exact(width as usize * 4).enumerate() {
        let to = std::slice::from_raw_parts_mut(bgra.add(y * row), line.len());
        for (to, c) in to.chunks_exact_mut(4).zip(line.chunks_exact(4)) { to.copy_from_slice(&[c[2], c[1], c[0], 255]); }
    }
    true
}
#[no_mangle]
pub unsafe extern "C" fn player_frames(p: *const Host) -> u64 { (*p).player.frames() }
#[no_mangle]
pub unsafe extern "C" fn player_problem(p: *const Host, to: *mut c_char, size: usize) {
    let why = (*p).player.problem().unwrap_or_default();
    let n = why.len().min(size.saturating_sub(1));
    std::ptr::copy_nonoverlapping(why.as_ptr() as *const c_char, to, n);
    *to.add(n) = 0;
}
#[no_mangle]
pub unsafe extern "C" fn player_free(p: *mut Host) { drop(Box::from_raw(p)) }

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::SystemTime;
    /// A scene with no library: nothing is drawn, but its settings and files are the same.
    fn host(files: &Path) -> Host {
        Host::new(Scene::new("a", serde_json::json!({ "uses": ["rays"], "settings": [{ "id": "wind", "name": "Wind", "from": 0, "to": 1, "default": 0.5 }] }), PathBuf::from("/none.dylib")), files.into())
    }
    #[test]
    fn extras_that_ended_the_process_stay_off_until_it_is_saved_again() {
        let folder = std::env::temp_dir().join(format!("scenes-host-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let (saved, files) = (folder.join("saved.json"), folder.join("a"));
        std::fs::write(&saved, r#"{"values": {"rays": 1, "wind": 0.25}}"#).unwrap();
        // the last process ended while it was on trial
        std::fs::write(files.with_extension("trial"), "").unwrap();
        let h = host(&files);
        assert!(!files.with_extension("trial").exists() && files.with_extension("fell").exists());
        assert!(h.settings(&saved));
        let look = |h: &Host| lock(&h.now).0.look;
        assert_eq!((look(&h).extras, look(&h).settings[0]), (0, 0.25));
        assert!(!h.trial(true) && !h.settings(&saved));
        // saved once more
        let later = SystemTime::now() + Duration::from_secs(5);
        std::fs::File::options().append(true).open(&saved).unwrap().set_modified(later).unwrap();
        assert!(h.settings(&saved) && look(&h).extras != 0 && !files.with_extension("fell").exists());
        // two copies, as with the preview: the file stays until neither is on trial, and a second one finds nothing wrong
        assert!(h.trial(true) && files.with_extension("trial").exists());
        let other = host(&files);
        assert!(!files.with_extension("fell").exists() && other.settings(&saved) && other.trial(true));
        assert!(!h.trial(false) && files.with_extension("trial").exists());
        drop(other);
        assert!(!files.with_extension("trial").exists());
        // no file, no settings
        assert!(h.settings(&folder.join("none")) && look(&h).settings[0] == 0.5);
        drop(h);
        std::fs::remove_dir_all(folder).unwrap();
    }
}

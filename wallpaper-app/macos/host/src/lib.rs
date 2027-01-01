//! The drawing thread of `shell`, in C calls for the wallpaper extension in `../extension`. What each call does is written in `host.h` there.
#[path = "../../../adapter/memory.rs"]
mod memory;

use serde_json::Value;
use shell::{abi::MAX_SETTINGS, player::{Files, Look, Player}, window::Window};
use std::ffi::{c_char, c_void, CStr, CString};
use std::path::Path;
use std::time::Duration;

/// Safety: a text that ends in 0, or null.
unsafe fn text<'a>(s: *const c_char) -> &'a str { if s.is_null() { "" } else { CStr::from_ptr(s).to_str().unwrap_or("") } }

#[no_mangle]
pub unsafe extern "C" fn player_new(library: *const c_char, json: *const c_char, folder: *const c_char, id: *const c_char, fps: f32) -> *mut Player {
    let j: Value = std::fs::read_to_string(text(json)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let number = |v: &Value| v.as_f64().unwrap_or(0.0) as f32;
    let color = j["color"].as_str().and_then(|c| u32::from_str_radix(c.trim_start_matches('#'), 16).ok()).unwrap_or(0);
    let settings = std::array::from_fn::<_, MAX_SETTINGS, _>(|i| number(&j["settings"][i]["default"]));
    let (folder, id) = (Path::new(text(folder)), text(id));
    let crash = CString::new(folder.join(format!("{id}.crash")).to_string_lossy().as_bytes()).unwrap_or_default();
    let p = Player::new(text(library).into(), [16, 8, 0].map(|b| (color >> b & 255) as f32 / 255.0), Files { crash, keep: CString::default() });
    p.still(Some(folder.join(id)));
    p.look(Look { fps, settings, ..Default::default() });
    Box::into_raw(Box::new(p))
}
/// A layer and its size in pixels. The same as in `host.h`.
#[repr(C)]
pub struct Place { layer: *mut c_void, width: u32, height: u32, density: f32 }
#[no_mangle]
pub unsafe extern "C" fn player_windows(p: *const Player, places: *const Place, count: usize) {
    let mut all = (0..count).map(|i| &*places.add(i)).map(|w| Window { raw: w.layer, width: w.width, height: w.height, density: w.density });
    (*p).windows(all.next(), all.collect());
}
#[no_mangle]
pub unsafe extern "C" fn player_clock(p: *const Player, hour: f32) { (*p).clock(hour, 1.0 / 3600.0) }
#[no_mangle]
pub unsafe extern "C" fn player_present(p: *const Player, moving: bool) { (*p).present(moving) }
#[no_mangle]
pub unsafe extern "C" fn player_hide(p: *const Player) { (*p).show(false) }
#[no_mangle]
pub unsafe extern "C" fn player_doze(p: *const Player) { (*p).doze() }
#[no_mangle]
pub unsafe extern "C" fn player_wake(p: *const Player) { (*p).wake() }
#[no_mangle]
pub unsafe extern "C" fn player_pace(p: *const Player, screen: f32) { (*p).screen(screen) }
#[no_mangle]
pub unsafe extern "C" fn player_picture(p: *const Player, width: u32, height: u32, bgra: *mut u8, row: usize, patience: f32) -> bool {
    let Some(rgba) = (*p).picture(width, height, Duration::from_secs_f32(patience)) else { return false };
    for (y, line) in rgba.chunks_exact(width as usize * 4).enumerate() {
        let to = std::slice::from_raw_parts_mut(bgra.add(y * row), line.len());
        for (to, c) in to.chunks_exact_mut(4).zip(line.chunks_exact(4)) { to.copy_from_slice(&[c[2], c[1], c[0], 255]); }
    }
    true
}
#[no_mangle]
pub unsafe extern "C" fn player_frames(p: *const Player) -> u64 { (*p).frames() }
#[no_mangle]
pub unsafe extern "C" fn player_problem(p: *const Player, to: *mut c_char, size: usize) {
    let why = (*p).problem().unwrap_or_default();
    let n = why.len().min(size.saturating_sub(1));
    std::ptr::copy_nonoverlapping(why.as_ptr() as *const c_char, to, n);
    *to.add(n) = 0;
}
#[no_mangle]
pub unsafe extern "C" fn player_free(p: *mut Player) { drop(Box::from_raw(p)) }

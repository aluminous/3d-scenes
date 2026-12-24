//! The scene as an Android live wallpaper. Java owns the window and the settings; one thread here owns the graphics.
#![cfg(target_os = "android")]
mod bench;
mod play;

use jni::objects::{JClass, JObject, JString};
use jni::sys::{jfloat, jint, jlong, jstring};
use jni::JNIEnv;
use play::{Look, Player, Window};

fn text(env: &mut JNIEnv, s: &JString) -> String { env.get_string(s).map(Into::into).unwrap_or_default() }

/// Keeps the reason for a crash in a file, so the app can show it next time.
#[no_mangle]
extern "system" fn Java_app_archipelago_Native_init(mut env: JNIEnv, _: JClass, file: JString) {
    let file = text(&mut env, &file);
    std::panic::set_hook(Box::new(move |p| { let _ = std::fs::write(&file, p.to_string()); play::log(&p.to_string()); }));
}

#[no_mangle]
extern "system" fn Java_app_archipelago_Native_open(_: JNIEnv, _: JClass) -> jlong { Box::into_raw(Box::new(Player::new())) as jlong }

/// Safety, here and below: `p` comes from open, and Java stops using it after close.
unsafe fn player<'a>(p: jlong) -> &'a Player { &*(p as *const Player) }

#[no_mangle]
unsafe extern "system" fn Java_app_archipelago_Native_close(_: JNIEnv, _: JClass, p: jlong) { drop(Box::from_raw(p as *mut Player)); }

/// Hands over the window, or takes it away when `surface` is null: then it returns once the window is no longer in use.
#[no_mangle]
unsafe extern "system" fn Java_app_archipelago_Native_surface(env: JNIEnv, _: JClass, p: jlong, surface: JObject, w: jint, h: jint, density: jfloat) {
    let window = (!surface.is_null()).then(|| Window::new(env.get_raw() as _, surface.as_raw() as _, w as f64, h as f64, density as f64)).flatten();
    player(p).surface(window);
}

#[no_mangle]
unsafe extern "system" fn Java_app_archipelago_Native_show(_: JNIEnv, _: JClass, p: jlong, visible: jint, hour: jfloat) { player(p).show(visible != 0, hour as f64); }

/// `day`: seconds a whole day takes, or 0 to follow the clock.
#[no_mangle]
unsafe extern "system" fn Java_app_archipelago_Native_look(_: JNIEnv, _: JClass, p: jlong, detail: jint, fps: jint, squalls: jint, cover: jfloat, day: jint, seed: jint, hour: jfloat) {
    player(p).look(Look { detail: detail.clamp(0, 3) as usize, fps: fps.max(1) as f64, squalls: squalls.clamp(0, 2) as usize, cover: cover as f64, day: day as f64, seed: seed.max(1) as u32 }, hour as f64);
}

#[no_mangle]
unsafe extern "system" fn Java_app_archipelago_Native_turn(_: JNIEnv, _: JClass, p: jlong, yaw: jfloat) { player(p).turn(yaw as f64); }

/// Times the engine out of sight and writes the picture it drew to `file`, as raw red, green, blue, alpha.
#[no_mangle]
extern "system" fn Java_app_archipelago_Native_bench(mut env: JNIEnv, _: JClass, file: JString, at_once: jint) -> jstring {
    let file = text(&mut env, &file);
    let out = pollster::block_on(bench::run(&file, at_once.clamp(1, 4) as usize)).unwrap_or_else(|e| format!("The test could not run: {e}"));
    env.new_string(out).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
}

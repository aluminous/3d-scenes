//! The calls of Native.java. `p` comes from open, and Java stops using it after close.
use crate::abi::MAX_SETTINGS;
use crate::player::{Look, Player};
use crate::window::Window;
use jni::objects::{JClass, JFloatArray, JObject, JString};
use jni::sys::{jboolean, jfloat, jint, jlong, jstring};
use jni::JNIEnv;

fn text(env: &mut JNIEnv, s: &JString) -> String { env.get_string(s).map(Into::into).unwrap_or_default() }
unsafe fn player<'a>(p: jlong) -> &'a Player { &*(p as *const Player) }

#[no_mangle]
extern "system" fn Java_app_scenes_Native_open(mut env: JNIEnv, _: JClass, library: JString, color: jint, crash: JString) -> jlong {
    let color = [16, 8, 0].map(|shift| ((color >> shift) & 255) as f32 / 255.0);
    let crash = std::ffi::CString::new(text(&mut env, &crash)).unwrap_or_default();
    Box::into_raw(Box::new(Player::new(text(&mut env, &library), color, crash))) as jlong
}
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_close(_: JNIEnv, _: JClass, p: jlong) { drop(Box::from_raw(p as *mut Player)); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_window(env: JNIEnv, _: JClass, p: jlong, surface: JObject, width: jint, height: jint, density: jfloat) {
    let window = if surface.is_null() || width < 1 || height < 1 { None } else { Window::new(env.get_raw() as _, surface.as_raw() as _, width as u32, height as u32, density) };
    player(p).window(window);
}
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_show(_: JNIEnv, _: JClass, p: jlong, visible: jboolean) { player(p).show(visible != 0); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_look(env: JNIEnv, _: JClass, p: jlong, quality: jint, fps: jfloat, settings: JFloatArray) {
    let mut look = Look { quality: quality.clamp(0, 2) as u32, fps, settings: [0.0; MAX_SETTINGS] };
    let n = (env.get_array_length(&settings).unwrap_or(0) as usize).min(MAX_SETTINGS);
    let _ = env.get_float_array_region(&settings, 0, &mut look.settings[..n]);
    player(p).look(look);
}
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_clock(_: JNIEnv, _: JClass, p: jlong, hour: jfloat, rate: jfloat) { player(p).clock(hour, rate); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_sense(_: JNIEnv, _: JClass, p: jlong, right: jfloat, up: jfloat, out: jfloat) { player(p).sense([right, up, out]); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_touch(_: JNIEnv, _: JClass, p: jlong, x: jfloat, y: jfloat, down: jboolean) { player(p).touch(x, y, down != 0); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_page(_: JNIEnv, _: JClass, p: jlong, page: jfloat) { player(p).page(page); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_trim(_: JNIEnv, _: JClass, p: jlong) { player(p).trim(); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_frames(_: JNIEnv, _: JClass, p: jlong) -> jlong { player(p).frames() as jlong }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_problem(env: JNIEnv, _: JClass, p: jlong) -> jstring {
    player(p).problem().and_then(|s| env.new_string(s).ok()).map_or(std::ptr::null_mut(), |s| s.into_raw())
}

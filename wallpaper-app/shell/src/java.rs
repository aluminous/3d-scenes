//! The calls of Native.java. `p` comes from open, and Java stops using it after close.
use crate::abi::MAX_SETTINGS;
use crate::bench::{Bench, Case};
use crate::player::{Files, Look, Player};
use crate::window::Window;
use controls::{By, Phase};
use jni::objects::{JClass, JFloatArray, JObject, JString};
use jni::sys::{jboolean, jfloat, jfloatArray, jint, jlong, jstring};
use jni::JNIEnv;

fn text(env: &mut JNIEnv, s: &JString) -> String { env.get_string(s).map(Into::into).unwrap_or_default() }
fn files(env: &mut JNIEnv, crash: &JString, keep: &JString) -> Files {
    let mut path = |s| std::ffi::CString::new(text(env, s)).unwrap_or_default();
    Files { crash: path(crash), keep: path(keep) }
}
fn settings(env: &JNIEnv, from: &JFloatArray) -> [f32; MAX_SETTINGS] {
    let mut all = [0.0; MAX_SETTINGS];
    let n = (env.get_array_length(from).unwrap_or(0) as usize).min(MAX_SETTINGS);
    let _ = env.get_float_array_region(from, 0, &mut all[..n]);
    all
}
fn words(env: &JNIEnv, s: Option<String>) -> jstring { s.and_then(|s| env.new_string(s).ok()).map_or(std::ptr::null_mut(), |s| s.into_raw()) }
fn floats(env: &JNIEnv, v: &[f32]) -> jfloatArray {
    let Ok(a) = env.new_float_array(v.len() as i32) else { return std::ptr::null_mut() };
    let _ = env.set_float_array_region(&a, 0, v);
    a.into_raw()
}
fn fail(env: &mut JNIEnv, why: String) { let _ = env.throw_new("java/lang/IllegalStateException", why); }
unsafe fn player<'a>(p: jlong) -> &'a Player { &*(p as *const Player) }

#[no_mangle]
extern "system" fn Java_app_scenes_Native_open(mut env: JNIEnv, _: JClass, library: JString, color: jint, crash: JString, keep: JString) -> jlong {
    let color = [16, 8, 0].map(|shift| ((color >> shift) & 255) as f32 / 255.0);
    let files = files(&mut env, &crash, &keep);
    Box::into_raw(Box::new(Player::new(text(&mut env, &library), color, files))) as jlong
}
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_close(_: JNIEnv, _: JClass, p: jlong) { drop(Box::from_raw(p as *mut Player)); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_window(env: JNIEnv, _: JClass, p: jlong, surface: JObject, width: jint, height: jint, density: jfloat) {
    let window = if surface.is_null() || width < 1 || height < 1 { None } else { Window::new(env.get_raw() as _, surface.as_raw() as _, width as u32, height as u32, density) };
    player(p).window(window);
}
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_show(_: JNIEnv, _: JClass, p: jlong, visible: jboolean, at_once: jboolean) { player(p).show_as(visible != 0, at_once != 0); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_goOn(_: JNIEnv, _: JClass, p: jlong) { player(p).go_on(); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_cover(_: JNIEnv, _: JClass, p: jlong, covered: jboolean) { player(p).cover(covered != 0); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_still(mut env: JNIEnv, _: JClass, p: jlong, base: JString) { player(p).still(Some(text(&mut env, &base)).filter(|b| !b.is_empty()).map(Into::into)); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_look(env: JNIEnv, _: JClass, p: jlong, quality: jint, fps: jfloat, settings: JFloatArray, extras: jint, resolution: jfloat, most: jfloat) {
    player(p).look(Look { quality: quality.clamp(0, 2) as u32, fps, settings: self::settings(&env, &settings), extras: extras as u32, resolution, most });
}
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_clock(_: JNIEnv, _: JClass, p: jlong, hour: jfloat, rate: jfloat) { player(p).clock(hour, rate); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_sense(_: JNIEnv, _: JClass, p: jlong, right: jfloat, up: jfloat, out: jfloat) { player(p).sense([right, up, out]); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_touch(_: JNIEnv, _: JClass, p: jlong, x: jfloat, y: jfloat, down: jboolean) { player(p).touch(x, y, down != 0); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_screen(_: JNIEnv, _: JClass, p: jlong, rate: jfloat) { player(p).screen(rate); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_headroom(_: JNIEnv, _: JClass, p: jlong, times: jfloat) { player(p).headroom(times); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_control(_: JNIEnv, _: JClass, p: jlong, thumb: jboolean) { player(p).control(thumb != 0); }
/// All that a hand can do, by a number, as in Native.java.
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_finger(_: JNIEnv, _: JClass, p: jlong, id: jint, by: jint, phase: jint, x: jfloat, y: jfloat, ms: jlong) {
    player(p).hands(|h| h.finger(id as u32, By::from(by as u32), Phase::from(phase as u32), [x, y], ms as f64));
}
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_size(_: JNIEnv, _: JClass, p: jlong, width: jfloat, height: jfloat) { player(p).hands(|h| h.resize(width, height)); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_key(mut env: JNIEnv, _: JClass, p: jlong, code: JString, down: jboolean) -> jboolean {
    let code = text(&mut env, &code);
    player(p).hands(|h| h.key(&code, down != 0)).unwrap_or(false) as jboolean
}
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_wheel(_: JNIEnv, _: JClass, p: jlong, down: jfloat) { player(p).hands(|h| h.wheel(down)); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_lift(_: JNIEnv, _: JClass, p: jlong, by: jfloat) { player(p).hands(|h| h.lift(by)); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_sticks(_: JNIEnv, _: JClass, p: jlong, x: jfloat, y: jfloat, across: jfloat, down: jfloat, rise: jfloat) { player(p).hands(|h| h.sticks([x, y], [across, down], rise)); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_pause(_: JNIEnv, _: JClass, p: jlong) { player(p).hands(|h| h.pause = !h.pause); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_letGo(_: JNIEnv, _: JClass, p: jlong) { player(p).hands(|h| h.let_go()); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_thumb(env: JNIEnv, _: JClass, p: jlong) -> jfloatArray {
    player(p).hands(|h| h.stick()).flatten().map_or(std::ptr::null_mut(), |(at, by)| floats(&env, &[at[0], at[1], by[0], by[1]]))
}
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_page(_: JNIEnv, _: JClass, p: jlong, page: jfloat) { player(p).page(page); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_trim(_: JNIEnv, _: JClass, p: jlong) { player(p).trim(); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_frames(_: JNIEnv, _: JClass, p: jlong) -> jlong { player(p).frames() as jlong }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_problem(env: JNIEnv, _: JClass, p: jlong) -> jstring { words(&env, player(p).problem()) }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_loss(env: JNIEnv, _: JClass, p: jlong) -> jstring { words(&env, player(p).loss()) }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_extras(_: JNIEnv, _: JClass, p: jlong) -> jint { player(p).extras().map_or(-1, |e| e as jint) }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_watch(_: JNIEnv, _: JClass, p: jlong, on: jboolean) { player(p).watch(on != 0); }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_speed(env: JNIEnv, _: JClass, p: jlong) -> jfloatArray {
    let s = player(p).speed();
    floats(&env, &[s.fps, s.longest, s.cpu, s.gpu, s.width as f32, s.height as f32])
}

// `b` comes from benchOpen, and all calls with it from the same thread.
#[no_mangle]
extern "system" fn Java_app_scenes_Native_benchOpen(mut env: JNIEnv, _: JClass, library: JString, crash: JString, keep: JString, width: jint, height: jint, density: jfloat) -> jlong {
    let (name, files) = (text(&mut env, &library), files(&mut env, &crash, &keep));
    match Bench::open(&name, files, width.max(1) as u32, height.max(1) as u32, density) {
        Ok(b) => Box::into_raw(Box::new(b)) as jlong,
        Err(e) => { fail(&mut env, e); 0 }
    }
}
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_benchMeasure(mut env: JNIEnv, _: JClass, b: jlong, quality: jint, hour: jfloat, settings: JFloatArray, extras: jint, seconds: jfloat) -> jfloatArray {
    let case = Case { quality: quality.clamp(0, 2) as u32, hour, settings: self::settings(&env, &settings), extras: extras as u32 };
    match (*(b as *mut Bench)).measure(&case, seconds) {
        Ok(f) => floats(&env, &[f.frame, f.cpu, f.width as f32, f.height as f32, f.load]),
        Err(e) => { fail(&mut env, e); std::ptr::null_mut() }
    }
}
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_benchChip(env: JNIEnv, _: JClass, b: jlong) -> jstring { env.new_string((*(b as *const Bench)).chip()).map_or(std::ptr::null_mut(), |s| s.into_raw()) }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_benchNote(env: JNIEnv, _: JClass, b: jlong) -> jstring { env.new_string((*(b as *const Bench)).note()).map_or(std::ptr::null_mut(), |s| s.into_raw()) }
#[no_mangle]
unsafe extern "system" fn Java_app_scenes_Native_benchClose(_: JNIEnv, _: JClass, b: jlong) { drop(Box::from_raw(b as *mut Bench)); }

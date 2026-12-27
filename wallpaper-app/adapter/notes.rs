//! What goes wrong, in words: to the log, and kept for the app to show.
#[cfg(target_os = "android")]
use std::ffi::c_char;
use std::sync::{Mutex, MutexGuard};

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }

static NOTES: Mutex<String> = Mutex::new(String::new());
const MOST_NOTES: usize = 1500;
/// To the phone's log.
pub fn log(s: &str) {
    #[cfg(target_os = "android")]
    {
        #[link(name = "log")]
        extern "C" { fn __android_log_write(priority: i32, tag: *const c_char, text: *const c_char) -> i32; }
        if let Ok(s) = std::ffi::CString::new(s) { unsafe { __android_log_write(5, c"scenes".as_ptr(), s.as_ptr()); } }
    }
    #[cfg(not(target_os = "android"))]
    eprintln!("{s}");
}
/// To the log, and into what `why` tells. The first reasons are kept, as the rest mostly follows from them.
pub fn note(s: &str) {
    log(s);
    let mut n = lock(&NOTES);
    if n.len() + s.len() < MOST_NOTES && !n.contains(s) { if !n.is_empty() { n.push('\n'); } n.push_str(s); }
}
/// Everything noted since the last `begin`.
pub fn why() -> String { lock(&NOTES).clone() }
/// The scene runs all the same: only what is missing from it is worth telling.
pub fn runs() { let mut n = lock(&NOTES); *n = n.lines().filter(|l| l.starts_with(REFUSED)).collect::<Vec<_>>().join("\n"); }
pub const REFUSED: &str = "The graphics driver refused the shader";
pub fn begin() {
    struct Listen;
    impl ::log::Log for Listen {
        fn enabled(&self, m: &::log::Metadata) -> bool { m.level() <= ::log::Level::Warn }
        fn log(&self, r: &::log::Record) {
            if !self.enabled(r.metadata()) { return; }
            let s = r.args().to_string();
            if r.level() == ::log::Level::Error { note(&s) } else { log(&s) }
        }
        fn flush(&self) {}
    }
    if ::log::set_logger(&Listen).is_ok() { ::log::set_max_level(::log::LevelFilter::Warn); }
    lock(&NOTES).clear();
}

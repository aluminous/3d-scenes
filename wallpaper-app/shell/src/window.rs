//! An Android window, held for as long as something may draw to it. Elsewhere, only its size.
use std::ffi::c_void;

pub struct Window { pub raw: *mut c_void, pub width: u32, pub height: u32, pub density: f32 }
// An ANativeWindow may be used from any thread.
unsafe impl Send for Window {}
unsafe impl Sync for Window {}

#[cfg(target_os = "android")]
mod android {
    use super::*;
    #[link(name = "android")]
    extern "C" {
        fn ANativeWindow_fromSurface(env: *mut c_void, surface: *mut c_void) -> *mut c_void;
        fn ANativeWindow_release(window: *mut c_void);
    }
    #[link(name = "nativewindow")]
    extern "C" { fn ANativeWindow_setFrameRate(window: *mut c_void, rate: f32, compatibility: i8) -> i32; }

    impl Window {
        /// Safety: `env` and `surface` are this thread's JNIEnv and a live android.view.Surface.
        pub unsafe fn new(env: *mut c_void, surface: *mut c_void, width: u32, height: u32, density: f32) -> Option<Self> {
            let raw = ANativeWindow_fromSurface(env, surface);
            (!raw.is_null()).then_some(Window { raw, width, height, density })
        }
        /// Tells the display how often a new picture comes, so it can slow down too.
        pub fn rate(&self, fps: f32) { unsafe { ANativeWindow_setFrameRate(self.raw, fps, 0); } }
    }
    impl Drop for Window { fn drop(&mut self) { unsafe { ANativeWindow_release(self.raw) } } }
}
#[cfg(not(target_os = "android"))]
impl Window { pub fn rate(&self, _: f32) {} }

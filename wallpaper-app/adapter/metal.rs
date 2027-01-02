//! In place of driver.rs on a Mac: wgpu on Metal as it comes. Metal keeps compiled shaders itself, and so far has refused none.
pub use super::notes::*;

pub fn instance() -> Option<wgpu::Instance> {
    let mut how = wgpu::InstanceDescriptor::new_without_display_handle();
    how.backends = wgpu::Backends::METAL;
    how.flags = wgpu::InstanceFlags::empty();
    Some(wgpu::Instance::new(how))
}

/// Nothing to keep.
pub enum Kept {}
impl Kept {
    pub fn open(_: &wgpu::Device, _: &std::path::Path) -> Option<Self> { None }
    pub fn save(&mut self) {}
    pub fn forget(&self) {}
}

/// Setting up a layer begins a transaction of Core Animation's, which holds the layer and all its pictures until it is committed. A thread with no run loop, as a scene's, has to do that itself.
pub fn settle() {
    use std::ffi::{c_char, c_void};
    #[link(name = "objc")]
    extern "C" { fn objc_getClass(name: *const c_char) -> *mut c_void; fn sel_registerName(name: *const c_char) -> *mut c_void; fn objc_msgSend(); }
    // Safety: `+[CATransaction flush]` takes nothing, returns nothing and may be called on any thread. A class that is not there is null, and so is what comes of asking it.
    unsafe {
        let flush: unsafe extern "C" fn(*mut c_void, *mut c_void) = std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
        flush(objc_getClass(c"CATransaction".as_ptr()), sel_registerName(c"flush".as_ptr()));
    }
}

/// The system puts some things into a list, to let go of them later, now and then a layer with all its pictures too. A thread with no run loop never comes to that, so each call into a scene has such a list of its own (an autorelease pool), which goes with it.
pub struct Pool(*mut std::ffi::c_void);
#[link(name = "objc")]
extern "C" { fn objc_autoreleasePoolPush() -> *mut std::ffi::c_void; fn objc_autoreleasePoolPop(pool: *mut std::ffi::c_void); }
impl Pool {
    // Safety: may be called on any thread, and is taken back on the same one, as a raw pointer can't be sent to another.
    pub fn new() -> Self { Pool(unsafe { objc_autoreleasePoolPush() }) }
}
impl Drop for Pool { fn drop(&mut self) { unsafe { objc_autoreleasePoolPop(self.0) } } }

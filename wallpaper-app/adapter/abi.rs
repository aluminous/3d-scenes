//! What the shell and a scene library say to each other. Plain C types, so every scene can bring its own wgpu.
//! Both sides include this file; raise ABI when it changes.
#![allow(dead_code)]
use std::ffi::{c_char, c_void};
/// What hands do with the scene, where it can be controlled. The same in every scene, see controls/ at the top of the repository.
pub use controls::Moves;

pub const ABI: u32 = 10;
/// The one symbol a scene library exports: `extern "C" fn() -> *const Api`.
pub const ENTRY: &[u8] = b"scene_api\0";
pub const MAX_SETTINGS: usize = 16;

/// Extras: what some scenes can do on some graphics chips, if it is switched on. Each is a bit.
/// Tracing rays, to find out what is mirrored and where light comes from.
pub const RAYS: u32 = 1;
/// Drawing fewer pixels than are shown, and filling in the others with Qualcomm's GSR 2.
pub const GSR2: u32 = 2;
/// The same with Apple's MetalFX, on a Mac. With both of them, this one does it. Scenes that know how everything moves bring it themselves; for all others the adapter enlarges the finished picture.
pub const METALFX: u32 = 4;
/// A picture that can be brighter than a white page: on a Mac, and in Android's app but not in its wallpapers.
pub const HDR: u32 = 8;
/// Tracing rays once to find the light that stays for a while, and only looking it up after that. Nearly as quick as no rays at all. It makes way for RAYS.
pub const BAKED: u32 = 16;
/// Those that need a graphics device whose shaders can trace rays.
pub const TRACED: u32 = RAYS | BAKED;
/// From this bit on, each leaves out one part of what a scene does with its extras. Only the benchmark asks for that, to find out what a part costs. Which bit is which part
/// says `benchmark` in the `scene.json`, in the same order.
pub const PARTS: u32 = 8;
/// Their names in a `scene.json`.
pub const EXTRAS: [(&str, u32); 5] = [("rays", RAYS), ("gsr2", GSR2), ("metalfx", METALFX), ("hdr", HDR), ("baked", BAKED)];

/// Everything that can change from frame to frame. INTERFACE.md explains each field.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Input {
    pub dt: f32,
    pub hour: f32,
    pub page: f32,
    pub tilt: [f32; 2],
    pub down: [f32; 3],
    /// x, y, and 1 while a finger is down.
    pub touch: [f32; 3],
    pub settings: [f32; MAX_SETTINGS],
    /// The extras that are switched on. A scene is made for them: with others, `frame` answers RENEW.
    pub extras: u32,
    /// How much to draw: the share of the resolution, along an edge, that the scene has by itself at this quality.
    pub share: f32,
    /// It is a share of the window's resolution instead, as somebody chose it.
    pub native: bool,
    /// How many times brighter than a white page the screen can be just now, at least 1. Only the adapter looks at it: it fits the picture to that.
    pub headroom: f32,
    /// What was done by hand since the last frame that was drawn. `moves.on` is 0 behind the icons of a home screen: there the scene only plays.
    pub moves: Moves,
}
impl Default for Input {
    fn default() -> Self { Input { dt: 0.0, hour: 12.0, page: 0.5, tilt: [0.0; 2], down: [0.0, -1.0, 0.0], touch: [0.0; 3], settings: [0.0; MAX_SETTINGS], extras: 0, share: 1.0, native: false, headroom: 1.0, moves: Moves::default() } }
}

/// The answer to `frame`.
pub const DRAWN: u32 = 0;
/// Nothing drawn this time; ask again shortly.
pub const SKIPPED: u32 = 1;
/// The graphics device is gone: close the scene and open it again.
pub const LOST: u32 = 2;
/// Nothing is wrong, but the scene has to be made again for the quality or the extras now asked for.
pub const RENEW: u32 = 3;

/// What a frame costs, while `watch` is on. Times are in milliseconds, 0 when not known.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cost {
    /// The processor's time for the last frame, without waiting for the display.
    pub cpu: f32,
    /// The graphics chip's time for a frame shortly before, each told once. A chip with time to spare slows down, so this says more about the load than about the best it can do.
    pub gpu: f32,
    /// The size drawn at.
    pub width: u32,
    pub height: u32,
}

/// All calls for one scene come from one thread, in the order open, load, then attach, perhaps also, frame and detach as often as needed, perhaps leave, and close.
#[repr(C)]
pub struct Api {
    pub abi: u32,
    /// Opens the graphics device. Null if there is none. If the scene ever panics, the reason goes to the file `crash`. Compiled shaders are kept in the file `keep`, if one is named, for a quicker start. `extras`: those that are switched on, as the graphics device has to know.
    pub open: unsafe extern "C" fn(crash: *const c_char, keep: *const c_char, extras: u32) -> *mut c_void,
    /// Fills the window with one color (red, green, blue, 0 to 1), so there is something to see while the scene loads. Or with a picture of that shape, `across` * `down` * 4 bytes, if `rgba` is not null.
    pub cover: unsafe extern "C" fn(*mut c_void, window: *mut c_void, width: u32, height: u32, color: *const f32, rgba: *const u8, across: u32, down: u32),
    /// Makes the scene. May take seconds, and holds no window while it does.
    pub load: unsafe extern "C" fn(*mut c_void, quality: u32, first: *const Input) -> bool,
    /// Starts drawing to an ANativeWindow, on a Mac a CAMetalLayer, which must outlive the matching detach. With a null window, and anywhere else, the scene draws out of sight.
    pub attach: unsafe extern "C" fn(*mut c_void, window: *mut c_void, width: u32, height: u32, density: f32, quality: u32) -> bool,
    /// Right after attach, for each further window that is to show the same picture, cut to its shape. It is drawn only once. The window must outlive the matching detach, too. False if the system can't.
    pub also: unsafe extern "C" fn(*mut c_void, window: *mut c_void, width: u32, height: u32) -> bool,
    pub detach: unsafe extern "C" fn(*mut c_void),
    pub frame: unsafe extern "C" fn(*mut c_void, *const Input) -> u32,
    /// Draws one more frame out of sight and copies it to `rgba`, width * height * 4 bytes.
    pub picture: unsafe extern "C" fn(*mut c_void, *const Input, width: u32, height: u32, rgba: *mut u8) -> bool,
    /// Takes out of the scene what the next one that this thread loads is to go on with: where the camera is, what time has passed. Only `close` may follow.
    pub leave: unsafe extern "C" fn(*mut c_void),
    pub close: unsafe extern "C" fn(*mut c_void),
    /// Starts or stops measuring frames.
    pub watch: unsafe extern "C" fn(*mut c_void, on: bool),
    pub cost: unsafe extern "C" fn(*mut c_void, *mut Cost),
    /// Returns once everything asked of the graphics chip is done.
    pub wait: unsafe extern "C" fn(*mut c_void),
    /// The extras that this scene can do on this graphics chip, whether they are switched on or not.
    pub extras: unsafe extern "C" fn(*mut c_void) -> u32,
    /// The names of the graphics chip and its driver, as text ending in 0 of at most `size` bytes.
    pub chip: unsafe extern "C" fn(*mut c_void, text: *mut c_char, size: usize),
    /// What has gone wrong since the last `open`, whichever copy of the scene it was, as text like that of `chip`. Empty if nothing has. After a `load` that went well: what is missing from the picture, as the driver refused its shaders. Needs no open scene.
    pub why: unsafe extern "C" fn(text: *mut c_char, size: usize),
}
unsafe impl Sync for Api {}

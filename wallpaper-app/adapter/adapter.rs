//! Turns a scene core into a library the shell can load. Each library in scenes/ includes this file, so it is built against that scene's own wgpu.
//! Written for wgpu 31. The scene says how to drive its core by implementing `Core`, then calls `export_scene!(ItsType);`.
#[path = "abi.rs"]
pub mod abi;
pub use abi::{Input, RAYS};
#[path = "notes.rs"]
mod notes;
#[path = "finish.rs"]
mod finish;
#[cfg_attr(target_os = "macos", path = "metal.rs")]
#[cfg_attr(not(target_os = "macos"), path = "driver.rs")]
mod driver;
#[cfg(target_os = "macos")]
#[path = "memory.rs"]
mod memory;

use abi::*;
use driver::{note, Kept};
use finish::Finish;
use std::any::Any;
use std::cell::RefCell;
use std::ffi::{c_char, c_void, CStr};
use std::sync::{atomic::{AtomicBool, Ordering}, Arc, OnceLock};
use std::time::Instant;
use wgpu::*;

/// What a scene hands to the one that takes its place.
pub type Moment = Box<dyn Any>;
thread_local! { static MOMENT: RefCell<Option<Moment>> = const { RefCell::new(None) }; }

/// The calls of INTERFACE.md.
pub trait Core: Sized {
    /// Optional device features the core can use. It gets those that the phone has and must look at `device.features()`.
    const WANTED: Features = Features::empty();
    /// The extras that the core can do. Those that are switched on, and that the chip can do, come with every `Input`.
    /// With HDR it is made for `Rgba16Float` and may go beyond 1, see `metalfx::brighter`. METALFX is there for every core: one that names it does it itself, for the others the adapter does.
    const EXTRAS: u32 = 0;
    /// The core cannot change quality in `resize`: it is made again instead.
    const FIXED_QUALITY: bool = false;
    /// Optional, for a core that can do so only sometimes: whether `resize` brings this quality. Where it does not, the core is made again.
    fn takes(&self, _quality: u32) -> bool { !Self::FIXED_QUALITY }
    /// The limits the core needs, given what the phone has.
    fn limits(phone: Limits) -> Limits { Limits::downlevel_defaults().using_resolution(phone) }
    /// The same for tracing rays, given what it needs otherwise.
    fn limits_for_rays(usual: Limits) -> Limits { usual }
    fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, first: &Input) -> impl std::future::Future<Output = Self>;
    /// Optional. The scene is to be made again, with other extras or for another quality: what the new one needs to look as if nothing had happened, such as the camera.
    fn leave(self) -> Option<Moment> { None }
    /// Like `new`, but goes on from what `leave` gave.
    fn again(device: Device, queue: Queue, format: TextureFormat, quality: u32, first: &Input, moment: Moment) -> impl std::future::Future<Output = Self> {
        drop(moment);
        Self::new(device, queue, format, quality, first)
    }
    fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32);
    /// Draws at another resolution from now on, and returns the size to draw at. Called between two frames, only when it changes. See INTERFACE.md.
    fn scale(&mut self, share: f32, native: bool) -> (u32, u32);
    fn frame(&mut self, target: &TextureView, input: &Input);
    /// For how many seconds each picture may stay on screen before the next is drawn. Longer saves power. A hand on the controls does not have to wait.
    fn lasts(_: &Input) -> f32 { 0.0 }
}

// Every Android phone offers this one, and it needs no conversion of colors that are already display values.
#[cfg(not(target_os = "macos"))]
fn format() -> TextureFormat { TextureFormat::Rgba8Unorm }
/// What a Mac's windows take: 8 bits a color, or for trying them out 10. With HDR they take halves, see `Stage::formats`.
#[cfg(target_os = "macos")]
fn format() -> TextureFormat {
    match std::env::var("SCENES_FORMAT").as_deref() { Ok("rgb10") => TextureFormat::Rgb10a2Unorm, _ => TextureFormat::Bgra8Unorm }
}

/// What a window takes with HDR. On Android only the one with light in it, and not values of sRGB, has the white of a page as bright as that of other windows.
#[cfg(any(target_os = "android", target_os = "macos"))]
const BRIGHT: SurfaceColorSpace = if LIGHT { SurfaceColorSpace::ExtendedSrgbLinear } else { SurfaceColorSpace::ExtendedSrgb };
const LIGHT: bool = !cfg!(target_os = "macos");

#[allow(dead_code)] // a phone uses one, a computer the other
enum Target { Window(Surface<'static>, SurfaceConfiguration, *mut c_void), Hidden(Texture) }
/// A further window with the picture of the first, cut to its `shape`. `tired`: frames that it is left out of, as it kept the others waiting.
struct Twin { surface: Surface<'static>, config: SurfaceConfiguration, shape: (u32, u32), tired: u32 }
const TIRED: u32 = 60;
/// The largest part of a picture, in its middle, that has the shape of a window: where it begins, and its size.
fn cut((w, h): (u32, u32), shape: (u32, u32)) -> [u32; 4] {
    let (sw, sh) = (shape.0.max(1) as u64, shape.1.max(1) as u64);
    let part = |a: u32, by: u64, of: u64| (((a as u64 * by + of / 2) / of) as u32).max(1);
    let (a, b) = if w as u64 * sh > h as u64 * sw { (part(h, sw, sh).min(w), h) } else { (w, part(w, sh, sw).min(h)) };
    [(w - a) / 2, (h - b) / 2, a, b]
}

/// Reads the graphics chip's clock before and after a frame. The answers come some frames later, so a few are under way at once.
struct Timer { slots: Vec<Slot>, next: usize, period: f32, last: f32, between: bool }
struct Slot { marks: QuerySet, copy: Buffer, read: Buffer, step: Step, there: Arc<AtomicBool> }
/// What a slot is waiting for; `there` says that it has come. The marks are fetched only once the frame is done: Metal would do it before the last one is made.
#[derive(PartialEq)]
enum Step { Free, Frame, Marks }
impl Timer {
    const NEEDS: Features = Features::TIMESTAMP_QUERY;
    /// Reads the clock between two passes. Without that, as on a Mac, it can only be read where a pass ends.
    const BETWEEN: Features = Features::TIMESTAMP_QUERY_INSIDE_ENCODERS;
    fn new(device: &Device, queue: &Queue) -> Self {
        let buffer = |usage| device.create_buffer(&BufferDescriptor { label: None, size: 16, usage, mapped_at_creation: false });
        let slots = (0..6).map(|_| Slot {
            marks: device.create_query_set(&QuerySetDescriptor { label: None, ty: QueryType::Timestamp, count: 2 }),
            copy: buffer(BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC), read: buffer(BufferUsages::COPY_DST | BufferUsages::MAP_READ), step: Step::Free, there: Default::default(),
        }).collect();
        Timer { slots, next: 0, period: queue.get_timestamp_period(), last: 0.0, between: device.features().contains(Self::BETWEEN) }
    }
    /// Reads the clock. `touch`: after a pass that does nothing but touch the picture, and so waits for whatever draws it.
    fn read(&self, device: &Device, touch: Option<RenderPassColorAttachment>, mark: u32) -> CommandEncoder {
        let (s, mut e) = (&self.slots[self.next], device.create_command_encoder(&Default::default()));
        if touch.is_some() {
            let end = RenderPassTimestampWrites { query_set: &s.marks, beginning_of_pass_write_index: None, end_of_pass_write_index: Some(mark) };
            e.begin_render_pass(&RenderPassDescriptor { color_attachments: &[touch], timestamp_writes: (!self.between).then_some(end), ..Default::default() });
        }
        if self.between { e.write_timestamp(&s.marks, mark); }
        e
    }
    /// Takes in the answers that have come. False if there is no room to measure the next frame.
    fn begin(&mut self, device: &Device, queue: &Queue, target: &TextureView) -> bool {
        for s in &mut self.slots {
            if s.step == Step::Free || !s.there.swap(false, Ordering::Acquire) { continue; }
            if s.step == Step::Frame {
                let mut e = device.create_command_encoder(&Default::default());
                e.resolve_query_set(&s.marks, 0..2, &s.copy, 0);
                e.copy_buffer_to_buffer(&s.copy, 0, &s.read, 0, 16);
                queue.submit([e.finish()]);
                let there = s.there.clone();
                s.read.slice(..).map_async(MapMode::Read, move |r| there.store(r.is_ok(), Ordering::Release));
                s.step = Step::Marks;
                continue;
            }
            if let Ok(b) = s.read.slice(..).get_mapped_range() {
                let t = |i: usize| u64::from_le_bytes(b[i..i + 8].try_into().unwrap());
                let ms = t(8).saturating_sub(t(0)) as f32 * self.period * 1e-6;
                if ms > 0.0 && ms < 1e4 { self.last = ms; }
            }
            s.read.unmap();
            s.step = Step::Free;
        }
        if self.slots[self.next].step != Step::Free { return false; }
        // the first to touch the picture waits for the display to let go of it, and that must not count
        queue.submit([self.read(device, Some(clear(target, Color::BLACK)), 0).finish()]);
        true
    }
    fn end(&mut self, device: &Device, queue: &Queue, target: &TextureView) {
        let as_it_is = Operations { load: LoadOp::Load, store: StoreOp::Store };
        let touch = (!self.between).then(|| RenderPassColorAttachment { ops: as_it_is, ..clear(target, Color::BLACK) });
        queue.submit([self.read(device, touch, 1).finish()]);
        let s = &mut self.slots[self.next];
        let there = s.there.clone();
        queue.on_submitted_work_done(move || there.store(true, Ordering::Release));
        s.step = Step::Frame;
        self.next = (self.next + 1) % self.slots.len();
    }
}
/// A number of 16 bits.
fn half(h: u16) -> f32 {
    let (sign, e, m) = (if h >> 15 == 0 { 1.0 } else { -1.0 }, (h >> 10 & 31) as i32, (h & 1023) as f32);
    sign * match e { 0 => m * 2f32.powi(-24), 31 => if m == 0.0 { f32::INFINITY } else { f32::NAN }, _ => (1.0 + m / 1024.0) * 2f32.powi(e - 15) }
}
/// A picture out of sight.
fn texture(device: &Device, width: u32, height: u32, format: TextureFormat) -> Texture {
    device.create_texture(&TextureDescriptor {
        label: None, size: Extent3d { width, height, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2,
        format, usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC, view_formats: &[], texture_binding_view_dimension: None,
    })
}
fn clear(view: &TextureView, color: Color) -> RenderPassColorAttachment<'_> {
    RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Clear(color), store: StoreOp::Store } }
}

/// Shows the picture in the further windows. One that has no room for it keeps its last one, and the others don't wait for it again soon.
fn copy(device: &Device, queue: &Queue, picture: &Texture, twins: &mut [Twin]) {
    if twins.is_empty() { return; }
    let mut e = device.create_command_encoder(&Default::default());
    let mut ready = Vec::new();
    for w in twins {
        if w.tired > 0 { w.tired -= 1; continue; }
        match w.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(t) | CurrentSurfaceTexture::Suboptimal(t) => {
                let [x, y, width, height] = cut((picture.width(), picture.height()), w.shape);
                let size = Extent3d { width: width.min(t.texture.width()), height: height.min(t.texture.height()), depth_or_array_layers: 1 };
                e.copy_texture_to_texture(TexelCopyTextureInfo { origin: Origin3d { x, y, z: 0 }, ..picture.as_image_copy() }, t.texture.as_image_copy(), size);
                ready.push(t);
            }
            CurrentSurfaceTexture::Outdated | CurrentSurfaceTexture::Lost => w.surface.configure(device, &w.config),
            _ => w.tired = TIRED,
        }
    }
    queue.submit([e.finish()]);
    for t in ready { queue.present(t); }
}

#[allow(dead_code)]
pub struct Stage<C: Core> {
    core: Option<C>,
    target: Option<Target>,
    twins: Vec<Twin>,
    /// Stands between the core and the target, if there is anything left to do.
    finish: Option<Finish>,
    /// What the core was made for or last told, and what the app wants.
    quality: u32,
    asked: u32,
    /// How much was last to be drawn, and the window that it is for.
    scaled: (f32, bool),
    window: (u32, u32),
    density: f32,
    /// The extras that are switched on, those of them that are in use, and all that there could be.
    wanted: u32,
    extras: u32,
    offered: u32,
    /// Seconds since the picture on screen was drawn. None: there is none yet.
    shown: Option<f32>, glide: f32,
    /// Whether frames are measured, with what if the chip can tell the time, and the last result.
    watched: bool,
    timer: Option<Timer>,
    cpu: f32,
    kept: Option<Kept>, // before the device, which has to outlive it
    device: Device,
    queue: Queue,
    adapter: Adapter,
    instance: Instance,
    lost: Arc<AtomicBool>,
}

static CRASH: OnceLock<String> = OnceLock::new();
/// Notes what went wrong, for the log and for the app to show next time.
fn trouble(s: &str) {
    note(s);
    let mut all = driver::why(); // what came before it is most often the cause
    if !all.contains(s) { all = format!("{all}\n{s}"); }
    if let Some(file) = CRASH.get() { let _ = std::fs::write(file, all); }
}

impl<C: Core> Stage<C> {
    /// `keep`: the file for compiled shaders.
    pub fn open(keep: Option<&std::path::Path>, wanted: u32) -> Option<Self> {
        driver::begin();
        let instance = driver::instance()?;
        let opened = pollster::block_on(async {
            let adapter = instance.request_adapter(&RequestAdapterOptions::default()).await.map_err(|e| e.to_string())?;
            // small blocks take less memory, but an emulator's driver has been seen to fall over them when two scenes open and close side by side
            let software = adapter.get_info().device_type == DeviceType::Cpu;
            let usual = C::limits(adapter.limits());
            let for_rays = C::limits_for_rays(usual.clone());
            let mut offered = C::EXTRAS & if cfg!(target_os = "macos") { !0 } else { !METALFX };
            if !adapter.features().contains(Features::EXPERIMENTAL_RAY_QUERY) || !for_rays.check_limits(&adapter.limits()) { offered &= !TRACED; }
            let (device, queue) = loop {
                let rays = wanted & offered & TRACED != 0;
                let asked = adapter.request_device(&DeviceDescriptor {
                    required_features: (C::WANTED | Timer::NEEDS | Timer::BETWEEN | if rays { Features::EXPERIMENTAL_RAY_QUERY } else { Features::empty() }) & adapter.features(),
                    required_limits: if rays { for_rays.clone() } else { usual.clone() },
                    // Safety: asks for nothing of us. It says that wgpu may still have mistakes there, so rays are never on by themselves.
                    experimental_features: if rays { unsafe { ExperimentalFeatures::enabled() } } else { ExperimentalFeatures::disabled() },
                    memory_hints: if software { MemoryHints::Performance } else { MemoryHints::MemoryUsage },
                    ..Default::default()
                }).await;
                match asked {
                    Ok(both) => break both,
                    // better without rays than not at all
                    Err(e) if rays => { note(&format!("No graphics device that traces rays: {e}")); offered &= !TRACED; }
                    Err(e) => return Err(e.to_string()),
                }
            };
            Ok::<_, String>((adapter, device, queue, offered))
        });
        let (adapter, device, queue, offered) = opened.map_err(|e| note(&format!("No graphics device: {e}"))).ok()?;
        let offered = if metalfx::can(&device) { offered | METALFX } else { offered & !METALFX };
        let lost = Arc::new(AtomicBool::new(false));
        let l = lost.clone();
        device.set_device_lost_callback(move |why, text| if why != DeviceLostReason::Destroyed { l.store(true, Ordering::Relaxed); note(&format!("Graphics device lost: {text}")) });
        // Left alone, wgpu ends the app at the first late error, such as no memory left. Making the scene again gives it another chance.
        let l = lost.clone();
        device.on_uncaptured_error(Arc::new(move |e: Error| if !l.swap(true, Ordering::Relaxed) { trouble(&e.to_string()) }));
        let kept = keep.and_then(|f| Kept::open(&device, f));
        Some(Stage { core: None, target: None, twins: Vec::new(), finish: None, quality: 0, asked: 0, scaled: (1.0, false), window: (1, 1), density: 1.0, wanted, extras: wanted & offered, offered, shown: None, glide: 0.0, watched: false, timer: None, cpu: 0.0, kept, device, queue, adapter, instance, lost })
    }

    pub fn load(&mut self, quality: u32, first: &Input) -> bool {
        (self.quality, self.scaled) = (quality, (1.0, false));
        let first = &Input { extras: self.extras, ..*first };
        let (device, queue, format) = (self.device.clone(), self.queue.clone(), self.formats().0);
        self.core = Some(match MOMENT.take() {
            Some(moment) => pollster::block_on(C::again(device, queue, format, quality, first, moment)),
            None => pollster::block_on(C::new(device, queue, format, quality, first)),
        });
        let well = !self.lost.load(Ordering::Relaxed);
        if well { self.keep(); driver::runs(); }
        well
    }

    pub fn leave(&mut self) { MOMENT.set(self.core.take().and_then(C::leave)); }

    /// Whether the adapter has to make the picture larger.
    fn enlarges(&self) -> bool { self.extras & METALFX & !C::EXTRAS != 0 }
    /// What the core draws in, and what the window takes. MetalFX does not write to the latter.
    fn formats(&self) -> (TextureFormat, TextureFormat) {
        if self.extras & HDR != 0 { (TextureFormat::Rgba16Float, TextureFormat::Rgba16Float) } else { (if self.enlarges() { TextureFormat::Rgba8Unorm } else { format() }, format()) }
    }

    /// Fits the core to the window, if that is `new`, and to how much there is to draw, and makes what stands between the two. Returns the size that the window has to have.
    fn fit(&mut self, new: bool) -> Option<(u32, u32)> {
        let (enlarges, (width, height), density, quality, (share, native)) = (self.enlarges(), self.window, self.density, self.quality, self.scaled);
        let core = self.core.as_mut()?;
        let (w, h) = if enlarges {
            // most draw as many pixels as there are, and get a smaller window if MetalFX is to add the rest; some draw fewer anyway
            let part = if native { share.clamp(0.34, 1.0) } else { [0.5, 0.59, 0.67][quality.min(2) as usize] * share };
            // through `resize`, for most of these would give the window as many pixels as ever and draw fewer within
            core.scale(1.0, false);
            let own = core.resize(width, height, density, quality);
            if own.0 as f32 > width as f32 * part * 1.15 {
                let [a, b] = [width, height].map(|v| ((v as f32 * part).round() as u32).max(1));
                core.resize(a, b, density * part, quality)
            } else { core.scale(share, native) }
        } else if new { core.resize(width, height, density, quality) } else { core.scale(share, native) };
        let own = (w.clamp(1, width), h.clamp(1, height)); // smaller is fine: the display stretches it for free
        if !enlarges && self.extras & HDR == 0 { return Some(own); }
        let to = if enlarges { (width, height) } else { own };
        if new || self.finish.as_ref().is_none_or(|f| f.size() != [own.0, own.1]) {
            let (format, screen) = self.formats();
            self.finish = Some(Finish::new(&self.device, &self.queue, own.into(), to.into(), format, screen, LIGHT));
        }
        Some(to)
    }

    fn texture(&self, width: u32, height: u32) -> Texture { texture(&self.device, width, height, self.formats().1) }

    #[cfg(target_os = "android")]
    fn target(&self, window: *mut c_void, width: u32, height: u32, format: TextureFormat) -> Option<Target> {
        use raw_window_handle::*;
        if window.is_null() { return Some(Target::Hidden(self.texture(width, height))); }
        let raw = AndroidNdkWindowHandle::new(std::ptr::NonNull::new(window)?);
        // Safety: the shell keeps the window until after detach, which drops the surface.
        let surface = unsafe { self.instance.create_surface_unsafe(SurfaceTargetUnsafe::RawHandle {
            raw_display_handle: Some(RawDisplayHandle::Android(AndroidDisplayHandle::new())), raw_window_handle: RawWindowHandle::AndroidNdk(raw) }) };
        let surface = surface.map_err(|e| note(&format!("No surface: {e}"))).ok()?;
        let mut config = surface.get_default_config(&self.adapter, width, height)?;
        config.format = format;
        config.color_space = SurfaceColorSpace::Srgb;
        if format == TextureFormat::Rgba16Float {
            config.color_space = BRIGHT;
            if !surface.get_capabilities(&self.adapter).color_spaces(format).contains(SurfaceColorSpaces::EXTENDED_SRGB_LINEAR) {
                // it ends like any other extra that a driver can't do: the app switches it off again
                trouble("HDR: the graphics driver does not take a picture that is brighter than white for this window.");
                self.lost.store(true, Ordering::Relaxed);
                return None;
            }
        }
        config.present_mode = PresentMode::Fifo;
        surface.configure(&self.device, &config);
        Some(Target::Window(surface, config, window))
    }
    /// `window` is a CAMetalLayer.
    #[cfg(target_os = "macos")]
    fn target(&self, window: *mut c_void, width: u32, height: u32, format: TextureFormat) -> Option<Target> {
        if window.is_null() { return Some(Target::Hidden(self.texture(width, height))); }
        // Safety: the shell keeps the layer until after detach, which drops the surface.
        let surface = unsafe { self.instance.create_surface_unsafe(SurfaceTargetUnsafe::CoreAnimationLayer(window)) };
        let surface = surface.map_err(|e| note(&format!("No surface: {e}"))).ok()?;
        let mut config = surface.get_default_config(&self.adapter, width, height)?;
        config.format = format;
        config.present_mode = PresentMode::Fifo;
        // named, or a screen that can show more colors makes all of them too strong
        config.color_space = if format == TextureFormat::Rgba16Float { BRIGHT } else { SurfaceColorSpace::Srgb };
        surface.configure(&self.device, &config);
        Some(Target::Window(surface, config, window))
    }
    #[cfg(not(any(target_os = "android", target_os = "macos")))]
    fn target(&self, _: *mut c_void, width: u32, height: u32, _: TextureFormat) -> Option<Target> { Some(Target::Hidden(self.texture(width, height))) }

    /// Shows a picture in the window, which stretches it. False if this window can't take one.
    fn show(&mut self, window: *mut c_void, rgba: &[u8], width: u32, height: u32) -> bool {
        if format() != TextureFormat::Rgba8Unorm || width.max(height) > self.device.limits().max_texture_dimension_2d { return false; }
        let Some(Target::Window(s, mut config, _)) = self.target(window, width, height, format()) else { return false };
        if !s.get_capabilities(&self.adapter).usages.contains(TextureUsages::COPY_DST) { return false; }
        config.usage |= TextureUsages::COPY_DST;
        s.configure(&self.device, &config);
        let (CurrentSurfaceTexture::Success(t) | CurrentSurfaceTexture::Suboptimal(t)) = s.get_current_texture() else { return false };
        if (t.texture.width(), t.texture.height()) != (width, height) { return false; }
        self.queue.write_texture(t.texture.as_image_copy(), rgba, TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(width * 4), rows_per_image: None }, t.texture.size());
        self.queue.submit([]);
        self.queue.present(t);
        self.finish();
        true
    }
    pub fn cover(&mut self, window: *mut c_void, width: u32, height: u32, color: [f32; 3], picture: Option<(&[u8], u32, u32)>) {
        if picture.is_some_and(|(rgba, w, h)| self.show(window, rgba, w, h)) { return; }
        // Android holds the color of the app, which needs no HDR. A Mac's layer had better stay as it is
        let Some(target) = self.target(window, width, height, if LIGHT { format() } else { self.formats().1 }) else { return };
        let (view, shown) = match &target {
            Target::Hidden(t) => (t.create_view(&Default::default()), None),
            Target::Window(s, ..) => match s.get_current_texture() {
                CurrentSurfaceTexture::Success(t) | CurrentSurfaceTexture::Suboptimal(t) => (t.texture.create_view(&Default::default()), Some(t)),
                _ => return,
            },
        };
        let mut e = self.device.create_command_encoder(&Default::default());
        let [r, g, b] = color.map(f64::from);
        e.begin_render_pass(&RenderPassDescriptor {
            color_attachments: &[Some(clear(&view, Color { r, g, b, a: 1.0 }))],
            ..Default::default()
        });
        self.queue.submit([e.finish()]);
        if let Some(t) = shown { self.queue.present(t); }
        self.finish();
    }

    /// Waits for the graphics chip. Polling a lost device would end the app.
    fn finish(&self) { if !self.lost.load(Ordering::Relaxed) { let _ = self.device.poll(PollType::Wait { submission_index: None, timeout: None }); } }

    pub fn attach(&mut self, window: *mut c_void, width: u32, height: u32, density: f32, quality: u32) -> bool {
        self.twins.clear();
        (self.target, self.finish) = (None, None);
        (self.asked, self.window, self.density) = (quality, (width.max(1), height.max(1)), density);
        if self.core.as_ref().is_some_and(|c| c.takes(quality)) { self.quality = quality; } // else `frame` asks for another core
        let Some((w, h)) = self.fit(true) else { return false };
        self.shown = None;
        self.target = self.target(window, w, h, self.formats().1);
        self.target.is_some() || self.lost.load(Ordering::Relaxed) // then `frame` tells
    }

    pub fn also(&mut self, window: *mut c_void, width: u32, height: u32) -> bool {
        if window.is_null() { return false; }
        let Some(Target::Window(s, config, _)) = &mut self.target else { return false };
        if !s.get_capabilities(&self.adapter).usages.contains(TextureUsages::COPY_SRC | TextureUsages::COPY_DST) { return false; }
        if !config.usage.contains(TextureUsages::COPY_SRC) { config.usage |= TextureUsages::COPY_SRC; s.configure(&self.device, config); }
        let (shape, usage) = ((width.max(1), height.max(1)), TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_DST);
        let [_, _, w, h] = cut((config.width, config.height), shape);
        let Some(Target::Window(surface, mut config, _)) = self.target(window, w, h, self.formats().1) else { return false };
        config.usage = usage;
        surface.configure(&self.device, &config);
        self.twins.push(Twin { surface, config, shape, tired: 0 });
        true
    }

    pub fn detach(&mut self) {
        self.finish();
        self.twins.clear();
        (self.target, self.finish) = (None, None);
        #[cfg(target_os = "macos")]
        driver::settle();
        self.keep(); // some shaders are only made when they are first needed
    }
    fn is_lost(&self) -> bool {
        let lost = self.lost.load(Ordering::Relaxed);
        if let Some(k) = self.kept.as_ref().filter(|_| lost) { k.forget(); } // perhaps it was one of those shaders
        lost
    }
    fn keep(&mut self) { if let Some(k) = self.kept.as_mut().filter(|_| !self.lost.load(Ordering::Relaxed)) { k.save(); } }

    pub fn frame(&mut self, input: &Input) -> u32 {
        if self.is_lost() { return LOST; }
        if self.asked != self.quality || input.extras != self.wanted { return RENEW; }
        let (Some(_), Some(target)) = (&self.core, &self.target) else { return SKIPPED };
        // dt is 0 on the first frame after being hidden, which is always drawn; so is every one out of sight, where speed is measured
        let since = self.shown.take().filter(|_| input.dt > 0.0).map(|s| s + input.dt);
        // what a hand has set going takes a while to come to rest
        self.glide = if input.moves.busy() { 1.5 } else { (self.glide - input.dt).max(0.0) };
        if since.is_some_and(|s| s < C::lasts(input)) && self.glide == 0.0 && matches!(target, Target::Window(..)) {
            self.shown = since;
            return SKIPPED;
        }
        let input = &Input { dt: since.unwrap_or(input.dt), extras: self.extras, ..*input };
        if self.scaled != (input.share, input.native) {
            self.scaled = (input.share, input.native);
            let Some((w, h)) = self.fit(false) else { return SKIPPED };
            let format = self.formats().1;
            match &mut self.target {
                Some(Target::Window(s, config, _)) if (config.width, config.height) != (w, h) => {
                    (config.width, config.height) = (w, h);
                    s.configure(&self.device, config);
                    for t in &mut self.twins {
                        [_, _, t.config.width, t.config.height] = cut((w, h), t.shape);
                        t.surface.configure(&self.device, &t.config);
                    }
                }
                Some(Target::Hidden(t)) if (t.width(), t.height()) != (w, h) => *t = texture(&self.device, w, h, format),
                _ => {}
            }
        }
        let (Some(core), Some(target)) = (&mut self.core, &mut self.target) else { return SKIPPED };
        let finish = &mut self.finish;
        let (timer, watched, cpu, device, queue) = (&mut self.timer, self.watched, &mut self.cpu, &self.device, &self.queue);
        let mut draw = |view: &TextureView| {
            let mut draw = || match finish {
                Some(f) => { core.frame(&f.picture(), input); f.draw(device, queue, view, input.headroom, input.dt); }
                None => core.frame(view, input),
            };
            if !watched { return draw(); }
            let timed = timer.as_mut().and_then(|t| t.begin(device, queue, view).then_some(t));
            let start = Instant::now();
            draw();
            *cpu = start.elapsed().as_secs_f32() * 1e3;
            if let Some(t) = timed { t.end(device, queue, view); }
        };
        match target {
            Target::Hidden(t) => draw(&t.create_view(&Default::default())),
            Target::Window(s, config, window) => match s.get_current_texture() {
                CurrentSurfaceTexture::Success(t) | CurrentSurfaceTexture::Suboptimal(t) => {
                    draw(&t.texture.create_view(&Default::default()));
                    copy(&self.device, &self.queue, &t.texture, &mut self.twins);
                    self.queue.present(t);
                }
                CurrentSurfaceTexture::Outdated => { s.configure(&self.device, config); return SKIPPED; }
                CurrentSurfaceTexture::Lost => {
                    let (window, width, height, usage) = (*window, config.width, config.height, config.usage);
                    self.target = None; // the window takes a new surface only once the old one is gone
                    self.target = self.target(window, width, height, self.formats().1);
                    if let Some(Target::Window(s, config, _)) = self.target.as_mut().filter(|_| !self.twins.is_empty()) { config.usage = usage; s.configure(&self.device, config); }
                    return SKIPPED;
                }
                _ => return SKIPPED,
            },
        }
        if self.is_lost() { return LOST; }
        let _ = self.device.poll(PollType::Poll);
        self.shown = Some(0.0);
        DRAWN
    }

    pub fn watch(&mut self, on: bool) {
        self.watched = on;
        self.cpu = 0.0;
        let can = on && self.device.features().contains(Timer::NEEDS);
        self.timer = can.then(|| Timer::new(&self.device, &self.queue));
    }

    /// The size drawn at, or 0 without a target.
    fn drawn(&self) -> (u32, u32) {
        match &self.target { Some(Target::Window(_, c, _)) => (c.width, c.height), Some(Target::Hidden(t)) => (t.width(), t.height()), None => (0, 0) }
    }

    pub fn cost(&mut self) -> Cost {
        let (width, height) = self.drawn();
        // where MetalFX does the rest, what counts is how much the scene draws
        let [width, height] = self.finish.as_ref().map_or([width, height], Finish::size);
        Cost { cpu: self.cpu, gpu: self.timer.as_mut().map_or(0.0, |t| std::mem::take(&mut t.last)), width, height }
    }

    pub fn extras(&self) -> u32 { self.offered }

    pub fn chip(&self) -> String {
        let i = self.adapter.get_info();
        [i.name, i.driver_info].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ")
    }

    pub fn picture(&mut self, input: &Input, width: u32, height: u32) -> Option<Vec<u8>> {
        if self.is_lost() { return None; }
        let asked = (width, height);
        // at the scene's own size, which the display would stretch in the same way
        let (width, height) = match self.drawn() { (0, _) => asked, own => own };
        let t = self.texture(width, height);
        let (view, input) = (t.create_view(&Default::default()), &Input { extras: self.extras, ..*input });
        let core = self.core.as_mut()?;
        match &mut self.finish {
            Some(f) => { core.frame(&f.picture(), input); f.draw(&self.device, &self.queue, &view, input.headroom, 0.0); }
            None => core.frame(&view, input),
        }
        let size = t.format().block_copy_size(None)?;
        let row = (width * size).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&BufferDescriptor { label: None, size: (row * height) as u64, usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut e = self.device.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(t.as_image_copy(), TexelCopyBufferInfo { buffer: &buffer, layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, t.size());
        self.queue.submit([e.finish()]);
        buffer.slice(..).map_async(MapMode::Read, |_| {});
        self.device.poll(PollType::Wait { submission_index: None, timeout: None }).ok()?;
        let all = buffer.slice(..).get_mapped_range().ok()?;
        let pixels = all.chunks(row as usize).flat_map(|r| r[..(width * size) as usize].chunks_exact(size as usize));
        let mut most = 0.0f32;
        let rgba = pixels.flat_map(|p| match t.format() {
            TextureFormat::Bgra8Unorm => [p[2], p[1], p[0], p[3]],
            TextureFormat::Rgb10a2Unorm => { let v = u32::from_le_bytes([p[0], p[1], p[2], p[3]]); [(v >> 2) as u8, (v >> 12) as u8, (v >> 22) as u8, 255] }
            TextureFormat::Rgba16Float => {
                let c = [0, 2, 4].map(|i| half(u16::from_le_bytes([p[i], p[i + 1]]))).map(|v| if !LIGHT { v } else if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 });
                most = c.iter().fold(most, |m, v| m.max(*v));
                let [r, g, b] = c.map(|v| (v * 255.0).round() as u8);
                [r, g, b, 255]
            }
            _ => [p[0], p[1], p[2], p[3]],
        }).collect::<Vec<u8>>();
        if most > 0.0 { driver::log(&format!("The brightest value is {most:.2}, where 1 is white")); }
        if asked == (width, height) { return Some(rgba); }
        let (from, w) = (|at: u32, of: u32, own: u32| (at as u64 * own as u64 / of as u64) as usize, width as usize);
        Some((0..asked.1).flat_map(|y| (0..asked.0).map(move |x| (from(y, asked.1, height) * w + from(x, asked.0, width)) * 4)).flat_map(|at| [rgba[at], rgba[at + 1], rgba[at + 2], rgba[at + 3]]).collect())
    }
}

/// The C side of `Stage`. Safety: the shell keeps to the order written at `Api`, with pointers it got from `open`.
pub mod c {
    use super::*;
    #[cfg(target_os = "macos")]
    use driver::Pool;
    #[cfg(not(target_os = "macos"))]
    struct Pool;
    #[cfg(not(target_os = "macos"))]
    impl Pool { fn new() -> Self { Pool } }
    /// A stage for the time of one call. What the system leaves for later meanwhile goes when that is over.
    struct Held<'a, C: Core> { stage: &'a mut Stage<C>, _pool: Pool }
    impl<C: Core> std::ops::Deref for Held<'_, C> { type Target = Stage<C>; fn deref(&self) -> &Stage<C> { self.stage } }
    impl<C: Core> std::ops::DerefMut for Held<'_, C> { fn deref_mut(&mut self) -> &mut Stage<C> { self.stage } }
    unsafe fn stage<'a, C: Core>(p: *mut c_void) -> Held<'a, C> { Held { _pool: Pool::new(), stage: &mut *(p as *mut Stage<C>) } }
    pub unsafe extern "C" fn open<C: Core>(crash: *const c_char, keep: *const c_char, extras: u32) -> *mut c_void {
        let _pool = Pool::new();
        if !crash.is_null() && CRASH.set(CStr::from_ptr(crash).to_string_lossy().into_owned()).is_ok() {
            std::panic::set_hook(Box::new(|p| trouble(&p.to_string())));
        }
        let keep = (!keep.is_null()).then(|| CStr::from_ptr(keep).to_string_lossy().into_owned()).filter(|k| !k.is_empty());
        Stage::<C>::open(keep.as_deref().map(std::path::Path::new), extras).map_or(std::ptr::null_mut(), |s| Box::into_raw(Box::new(s)) as _)
    }
    pub unsafe extern "C" fn cover<C: Core>(p: *mut c_void, window: *mut c_void, w: u32, h: u32, color: *const f32, rgba: *const u8, across: u32, down: u32) {
        let picture = (!rgba.is_null()).then(|| (std::slice::from_raw_parts(rgba, across as usize * down as usize * 4), across, down));
        stage::<C>(p).cover(window, w, h, *(color as *const [f32; 3]), picture)
    }
    pub unsafe extern "C" fn load<C: Core>(p: *mut c_void, quality: u32, first: *const Input) -> bool { stage::<C>(p).load(quality, &*first) }
    pub unsafe extern "C" fn also<C: Core>(p: *mut c_void, window: *mut c_void, w: u32, h: u32) -> bool { stage::<C>(p).also(window, w, h) }
    pub unsafe extern "C" fn attach<C: Core>(p: *mut c_void, window: *mut c_void, w: u32, h: u32, density: f32, quality: u32) -> bool { stage::<C>(p).attach(window, w, h, density, quality) }
    pub unsafe extern "C" fn detach<C: Core>(p: *mut c_void) { stage::<C>(p).detach() }
    pub unsafe extern "C" fn frame<C: Core>(p: *mut c_void, input: *const Input) -> u32 { stage::<C>(p).frame(&*input) }
    pub unsafe extern "C" fn picture<C: Core>(p: *mut c_void, input: *const Input, w: u32, h: u32, rgba: *mut u8) -> bool {
        match stage::<C>(p).picture(&*input, w, h) { Some(v) => { std::ptr::copy_nonoverlapping(v.as_ptr(), rgba, v.len()); true } None => false }
    }
    pub unsafe extern "C" fn watch<C: Core>(p: *mut c_void, on: bool) { stage::<C>(p).watch(on) }
    pub unsafe extern "C" fn cost<C: Core>(p: *mut c_void, cost: *mut Cost) { *cost = stage::<C>(p).cost() }
    pub unsafe extern "C" fn wait<C: Core>(p: *mut c_void) { stage::<C>(p).finish() }
    pub unsafe extern "C" fn extras<C: Core>(p: *mut c_void) -> u32 { stage::<C>(p).extras() }
    pub unsafe extern "C" fn chip<C: Core>(p: *mut c_void, text: *mut c_char, size: usize) {
        tell(&stage::<C>(p).chip(), text, size)
    }
    pub unsafe extern "C" fn why(text: *mut c_char, size: usize) { tell(&driver::why(), text, size) }
    unsafe fn tell(s: &str, text: *mut c_char, size: usize) {
        if size == 0 { return; }
        let n = s.len().min(size - 1);
        std::ptr::copy_nonoverlapping(s.as_ptr(), text as *mut u8, n);
        *text.add(n) = 0;
    }
    pub unsafe extern "C" fn leave<C: Core>(p: *mut c_void) { stage::<C>(p).leave() }
    pub unsafe extern "C" fn close<C: Core>(p: *mut c_void) { let _pool = Pool::new(); drop(Box::from_raw(p as *mut Stage<C>)) }
}

#[macro_export]
macro_rules! export_scene {
    ($core:ty) => {
        #[no_mangle]
        pub extern "C" fn scene_api() -> *const adapter::abi::Api {
            use adapter::{abi::*, c};
            static API: Api = Api {
                abi: ABI, open: c::open::<$core>, cover: c::cover::<$core>, load: c::load::<$core>, attach: c::attach::<$core>, also: c::also::<$core>,
                detach: c::detach::<$core>, frame: c::frame::<$core>, picture: c::picture::<$core>, leave: c::leave::<$core>, close: c::close::<$core>,
                watch: c::watch::<$core>, cost: c::cost::<$core>, wait: c::wait::<$core>, extras: c::extras::<$core>, chip: c::chip::<$core>, why: c::why,
            };
            &API
        }
    };
}

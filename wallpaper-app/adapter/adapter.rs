//! Turns a scene core into a library the shell can load. Each library in scenes/ includes this file, so it is built against that scene's own wgpu.
//! Written for wgpu 31. The scene says how to drive its core by implementing `Core`, then calls `export_scene!(ItsType);`.
#[path = "abi.rs"]
pub mod abi;
pub use abi::Input;
#[path = "driver.rs"]
mod driver;

use abi::*;
use driver::{note, Kept};
use std::ffi::{c_char, c_void, CStr};
use std::sync::{atomic::{AtomicBool, Ordering}, Arc, OnceLock};
use std::time::Instant;
use wgpu::*;

/// The three calls of INTERFACE.md.
pub trait Core: Sized {
    /// Optional device features the core can use. It gets those that the phone has and must look at `device.features()`.
    const WANTED: Features = Features::empty();
    /// The core cannot change quality in `resize`: it is made again instead.
    const FIXED_QUALITY: bool = false;
    /// The limits the core needs, given what the phone has.
    fn limits(phone: Limits) -> Limits { Limits::downlevel_defaults().using_resolution(phone) }
    fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, first: &Input) -> impl std::future::Future<Output = Self>;
    fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32);
    fn frame(&mut self, target: &TextureView, input: &Input);
    /// For how many seconds each picture may stay on screen before the next is drawn. Longer saves power.
    fn lasts(_: &Input) -> f32 { 0.0 }
    /// Whether something in the input, a setting for example, asks for a picture of another size. If so, `resize` is called again before the frame.
    fn resizes(&mut self, _: &Input) -> bool { false }
}

// Every Android phone offers this one, and it needs no conversion of colors that are already display values.
const FORMAT: TextureFormat = TextureFormat::Rgba8Unorm;

#[allow(dead_code)] // a phone uses one, a computer the other
enum Target { Window(Surface<'static>, SurfaceConfiguration, *mut c_void), Hidden(Texture) }

/// Reads the graphics chip's clock before and after a frame. The answers come some frames later, so a few are under way at once.
struct Timer { slots: Vec<Slot>, next: usize, period: f32, last: f32 }
struct Slot { marks: QuerySet, copy: Buffer, read: Buffer, asked: bool, there: Arc<AtomicBool> }
impl Timer {
    const NEEDS: Features = Features::TIMESTAMP_QUERY.union(Features::TIMESTAMP_QUERY_INSIDE_ENCODERS);
    fn new(device: &Device, queue: &Queue) -> Self {
        let buffer = |usage| device.create_buffer(&BufferDescriptor { label: None, size: 16, usage, mapped_at_creation: false });
        let slots = (0..6).map(|_| Slot {
            marks: device.create_query_set(&QuerySetDescriptor { label: None, ty: QueryType::Timestamp, count: 2 }),
            copy: buffer(BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC), read: buffer(BufferUsages::COPY_DST | BufferUsages::MAP_READ), asked: false, there: Default::default(),
        }).collect();
        Timer { slots, next: 0, period: queue.get_timestamp_period(), last: 0.0 }
    }
    /// Takes in the answers that have come. False if there is no room to measure the next frame.
    fn begin(&mut self, device: &Device, queue: &Queue, target: &TextureView) -> bool {
        for s in &mut self.slots {
            if !s.asked || !s.there.swap(false, Ordering::Acquire) { continue; }
            if let Ok(b) = s.read.slice(..).get_mapped_range() {
                let t = |i: usize| u64::from_le_bytes(b[i..i + 8].try_into().unwrap());
                let ms = t(8).saturating_sub(t(0)) as f32 * self.period * 1e-6;
                if ms > 0.0 && ms < 1e4 { self.last = ms; }
            }
            s.read.unmap();
            s.asked = false;
        }
        let s = &self.slots[self.next];
        if s.asked { return false; }
        let mut e = device.create_command_encoder(&Default::default());
        // the first to touch the picture waits for the display to let go of it, and that must not count
        e.begin_render_pass(&RenderPassDescriptor { color_attachments: &[Some(clear(target, Color::BLACK))], ..Default::default() });
        e.write_timestamp(&s.marks, 0);
        queue.submit([e.finish()]);
        true
    }
    fn end(&mut self, device: &Device, queue: &Queue) {
        let s = &mut self.slots[self.next];
        let mut e = device.create_command_encoder(&Default::default());
        e.write_timestamp(&s.marks, 1);
        e.resolve_query_set(&s.marks, 0..2, &s.copy, 0);
        e.copy_buffer_to_buffer(&s.copy, 0, &s.read, 0, 16);
        queue.submit([e.finish()]);
        let there = s.there.clone();
        s.read.slice(..).map_async(MapMode::Read, move |r| there.store(r.is_ok(), Ordering::Release));
        s.asked = true;
        self.next = (self.next + 1) % self.slots.len();
    }
}
fn clear(view: &TextureView, color: Color) -> RenderPassColorAttachment<'_> {
    RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Clear(color), store: StoreOp::Store } }
}

#[allow(dead_code)]
pub struct Stage<C: Core> {
    core: Option<C>,
    target: Option<Target>,
    /// What the core was made for or last told, and what the app wants.
    quality: u32,
    asked: u32,
    /// The window's size in pixels, and how many of them go to a dp.
    window: (u32, u32, f32),
    /// Seconds since the picture on screen was drawn. None: there is none yet.
    shown: Option<f32>,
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
    pub fn open(keep: Option<&std::path::Path>) -> Option<Self> {
        driver::begin();
        let instance = driver::instance()?;
        let opened = pollster::block_on(async {
            let adapter = instance.request_adapter(&RequestAdapterOptions::default()).await.map_err(|e| e.to_string())?;
            // small blocks take less memory, but an emulator's driver has been seen to fall over them when two scenes open and close side by side
            let software = adapter.get_info().device_type == DeviceType::Cpu;
            let (device, queue) = adapter.request_device(&DeviceDescriptor {
                required_features: (C::WANTED | Timer::NEEDS) & adapter.features(),
                required_limits: C::limits(adapter.limits()),
                memory_hints: if software { MemoryHints::Performance } else { MemoryHints::MemoryUsage },
                ..Default::default()
            }).await.map_err(|e| e.to_string())?;
            Ok::<_, String>((adapter, device, queue))
        });
        let (adapter, device, queue) = opened.map_err(|e| note(&format!("No graphics device: {e}"))).ok()?;
        let lost = Arc::new(AtomicBool::new(false));
        let l = lost.clone();
        device.set_device_lost_callback(move |why, text| if why != DeviceLostReason::Destroyed { l.store(true, Ordering::Relaxed); note(&format!("Graphics device lost: {text}")) });
        // Left alone, wgpu ends the app at the first late error, such as no memory left. Making the scene again gives it another chance.
        let l = lost.clone();
        device.on_uncaptured_error(Arc::new(move |e: Error| if !l.swap(true, Ordering::Relaxed) { trouble(&e.to_string()) }));
        let kept = keep.and_then(|f| Kept::open(&device, f));
        Some(Stage { core: None, target: None, quality: 0, asked: 0, window: (1, 1, 1.0), shown: None, watched: false, timer: None, cpu: 0.0, kept, device, queue, adapter, instance, lost })
    }

    pub fn load(&mut self, quality: u32, first: &Input) -> bool {
        self.quality = quality;
        self.core = Some(pollster::block_on(C::new(self.device.clone(), self.queue.clone(), FORMAT, quality, first)));
        let well = !self.lost.load(Ordering::Relaxed);
        if well { self.keep(); driver::runs(); }
        well
    }

    fn texture(&self, width: u32, height: u32) -> Texture {
        self.device.create_texture(&TextureDescriptor {
            label: None, size: Extent3d { width, height, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2,
            format: FORMAT, usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC, view_formats: &[], texture_binding_view_dimension: None,
        })
    }

    #[cfg(target_os = "android")]
    fn target(&self, window: *mut c_void, width: u32, height: u32) -> Option<Target> {
        use raw_window_handle::*;
        if window.is_null() { return Some(Target::Hidden(self.texture(width, height))); }
        let raw = AndroidNdkWindowHandle::new(std::ptr::NonNull::new(window)?);
        // Safety: the shell keeps the window until after detach, which drops the surface.
        let surface = unsafe { self.instance.create_surface_unsafe(SurfaceTargetUnsafe::RawHandle {
            raw_display_handle: Some(RawDisplayHandle::Android(AndroidDisplayHandle::new())), raw_window_handle: RawWindowHandle::AndroidNdk(raw) }) };
        let surface = surface.map_err(|e| note(&format!("No surface: {e}"))).ok()?;
        let mut config = surface.get_default_config(&self.adapter, width, height)?;
        config.format = FORMAT;
        config.present_mode = PresentMode::Fifo;
        surface.configure(&self.device, &config);
        Some(Target::Window(surface, config, window))
    }
    #[cfg(not(target_os = "android"))]
    fn target(&self, _: *mut c_void, width: u32, height: u32) -> Option<Target> { Some(Target::Hidden(self.texture(width, height))) }

    pub fn cover(&mut self, window: *mut c_void, width: u32, height: u32, color: [f32; 3]) {
        let Some(target) = self.target(window, width, height) else { return };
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

    /// Asks the scene how large its picture should be. Smaller than the window is fine: the display stretches it for free.
    fn size(&mut self, quality: u32) -> Option<(u32, u32)> {
        let (width, height, density) = self.window;
        let (w, h) = self.core.as_mut()?.resize(width, height, density, quality);
        Some((w.clamp(1, width.max(1)), h.clamp(1, height.max(1))))
    }

    /// The same window, but a picture of another size.
    fn resize(&mut self) {
        let Some((w, h)) = self.size(self.quality) else { return };
        match &mut self.target {
            Some(Target::Window(s, config, _)) => { (config.width, config.height) = (w, h); s.configure(&self.device, config); }
            Some(Target::Hidden(_)) => self.target = Some(Target::Hidden(self.texture(w, h))),
            None => {}
        }
    }

    pub fn attach(&mut self, window: *mut c_void, width: u32, height: u32, density: f32, quality: u32) -> bool {
        self.target = None;
        self.window = (width, height, density);
        let Some((w, h)) = self.size(if C::FIXED_QUALITY { self.quality } else { quality }) else { return false };
        if !C::FIXED_QUALITY { self.quality = quality; }
        self.asked = quality;
        self.shown = None;
        self.target = self.target(window, w, h);
        self.target.is_some()
    }

    pub fn detach(&mut self) {
        self.finish();
        self.target = None;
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
        if self.asked != self.quality { return RENEW; }
        if self.target.is_some() && self.core.as_mut().is_some_and(|c| c.resizes(input)) { self.resize(); }
        let (Some(core), Some(target)) = (&mut self.core, &self.target) else { return SKIPPED };
        // dt is 0 on the first frame after being hidden, which is always drawn; so is every one out of sight, where speed is measured
        let since = self.shown.take().filter(|_| input.dt > 0.0).map(|s| s + input.dt);
        if since.is_some_and(|s| s < C::lasts(input)) && matches!(target, Target::Window(..)) {
            self.shown = since;
            return SKIPPED;
        }
        let input = &Input { dt: since.unwrap_or(input.dt), ..*input };
        let (timer, watched, cpu, device, queue) = (&mut self.timer, self.watched, &mut self.cpu, &self.device, &self.queue);
        let mut draw = |view: &TextureView| {
            if !watched { return core.frame(view, input); }
            let timed = timer.as_mut().and_then(|t| t.begin(device, queue, view).then_some(t));
            let start = Instant::now();
            core.frame(view, input);
            *cpu = start.elapsed().as_secs_f32() * 1e3;
            if let Some(t) = timed { t.end(device, queue); }
        };
        match target {
            Target::Hidden(t) => draw(&t.create_view(&Default::default())),
            Target::Window(s, config, window) => match s.get_current_texture() {
                CurrentSurfaceTexture::Success(t) | CurrentSurfaceTexture::Suboptimal(t) => { draw(&t.texture.create_view(&Default::default())); self.queue.present(t); }
                CurrentSurfaceTexture::Outdated => { s.configure(&self.device, config); return SKIPPED; }
                CurrentSurfaceTexture::Lost => {
                    let (window, width, height) = (*window, config.width, config.height);
                    self.target = None; // the window takes a new surface only once the old one is gone
                    self.target = self.target(window, width, height);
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

    pub fn cost(&mut self) -> Cost {
        let (width, height) = match &self.target { Some(Target::Window(_, c, _)) => (c.width, c.height), Some(Target::Hidden(t)) => (t.width(), t.height()), None => (0, 0) };
        Cost { cpu: self.cpu, gpu: self.timer.as_mut().map_or(0.0, |t| std::mem::take(&mut t.last)), width, height }
    }

    pub fn chip(&self) -> String {
        let i = self.adapter.get_info();
        [i.name, i.driver_info].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ")
    }

    pub fn picture(&mut self, input: &Input, width: u32, height: u32) -> Option<Vec<u8>> {
        let t = self.texture(width, height);
        self.core.as_mut()?.frame(&t.create_view(&Default::default()), input);
        let row = (width * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&BufferDescriptor { label: None, size: (row * height) as u64, usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut e = self.device.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(t.as_image_copy(), TexelCopyBufferInfo { buffer: &buffer, layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, t.size());
        self.queue.submit([e.finish()]);
        buffer.slice(..).map_async(MapMode::Read, |_| {});
        self.device.poll(PollType::Wait { submission_index: None, timeout: None }).ok()?;
        let all = buffer.slice(..).get_mapped_range().ok()?;
        Some(all.chunks(row as usize).flat_map(|r| &r[..width as usize * 4]).copied().collect())
    }
}

/// The C side of `Stage`. Safety: the shell keeps to the order written at `Api`, with pointers it got from `open`.
pub mod c {
    use super::*;
    unsafe fn stage<'a, C: Core>(p: *mut c_void) -> &'a mut Stage<C> { &mut *(p as *mut Stage<C>) }
    pub unsafe extern "C" fn open<C: Core>(crash: *const c_char, keep: *const c_char) -> *mut c_void {
        if !crash.is_null() && CRASH.set(CStr::from_ptr(crash).to_string_lossy().into_owned()).is_ok() {
            std::panic::set_hook(Box::new(|p| trouble(&p.to_string())));
        }
        let keep = (!keep.is_null()).then(|| CStr::from_ptr(keep).to_string_lossy().into_owned()).filter(|k| !k.is_empty());
        Stage::<C>::open(keep.as_deref().map(std::path::Path::new)).map_or(std::ptr::null_mut(), |s| Box::into_raw(Box::new(s)) as _)
    }
    pub unsafe extern "C" fn cover<C: Core>(p: *mut c_void, window: *mut c_void, w: u32, h: u32, color: *const f32) { stage::<C>(p).cover(window, w, h, *(color as *const [f32; 3])) }
    pub unsafe extern "C" fn load<C: Core>(p: *mut c_void, quality: u32, first: *const Input) -> bool { stage::<C>(p).load(quality, &*first) }
    pub unsafe extern "C" fn attach<C: Core>(p: *mut c_void, window: *mut c_void, w: u32, h: u32, density: f32, quality: u32) -> bool { stage::<C>(p).attach(window, w, h, density, quality) }
    pub unsafe extern "C" fn detach<C: Core>(p: *mut c_void) { stage::<C>(p).detach() }
    pub unsafe extern "C" fn frame<C: Core>(p: *mut c_void, input: *const Input) -> u32 { stage::<C>(p).frame(&*input) }
    pub unsafe extern "C" fn picture<C: Core>(p: *mut c_void, input: *const Input, w: u32, h: u32, rgba: *mut u8) -> bool {
        match stage::<C>(p).picture(&*input, w, h) { Some(v) => { std::ptr::copy_nonoverlapping(v.as_ptr(), rgba, v.len()); true } None => false }
    }
    pub unsafe extern "C" fn watch<C: Core>(p: *mut c_void, on: bool) { stage::<C>(p).watch(on) }
    pub unsafe extern "C" fn cost<C: Core>(p: *mut c_void, cost: *mut Cost) { *cost = stage::<C>(p).cost() }
    pub unsafe extern "C" fn wait<C: Core>(p: *mut c_void) { stage::<C>(p).finish() }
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
    pub unsafe extern "C" fn close<C: Core>(p: *mut c_void) { drop(Box::from_raw(p as *mut Stage<C>)) }
}

#[macro_export]
macro_rules! export_scene {
    ($core:ty) => {
        #[no_mangle]
        pub extern "C" fn scene_api() -> *const adapter::abi::Api {
            use adapter::{abi::*, c};
            static API: Api = Api {
                abi: ABI, open: c::open::<$core>, cover: c::cover::<$core>, load: c::load::<$core>, attach: c::attach::<$core>,
                detach: c::detach::<$core>, frame: c::frame::<$core>, picture: c::picture::<$core>, close: c::close::<$core>,
                watch: c::watch::<$core>, cost: c::cost::<$core>, wait: c::wait::<$core>, chip: c::chip::<$core>, why: c::why,
            };
            &API
        }
    };
}

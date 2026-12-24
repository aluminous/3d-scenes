//! Turns a scene core into a library the shell can load. Each library in scenes/ includes this file, so it is built against that scene's own wgpu.
//! Written for wgpu 31. The scene says how to drive its core by implementing `Core`, then calls `export_scene!(ItsType);`.
#[path = "abi.rs"]
pub mod abi;
pub use abi::Input;

use abi::*;
use std::ffi::{c_char, c_void, CStr};
use std::sync::{atomic::{AtomicBool, Ordering}, Arc, OnceLock};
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
}

// Every Android phone offers this one, and it needs no conversion of colors that are already display values.
const FORMAT: TextureFormat = TextureFormat::Rgba8Unorm;

#[allow(dead_code)] // a phone uses one, a computer the other
enum Target { Window(Surface<'static>, SurfaceConfiguration, *mut c_void), Hidden(Texture) }

#[allow(dead_code)]
pub struct Stage<C: Core> {
    core: Option<C>,
    target: Option<Target>,
    /// What the core was made for or last told, and what the app wants.
    quality: u32,
    asked: u32,
    /// Seconds since the picture on screen was drawn. None: there is none yet.
    shown: Option<f32>,
    device: Device,
    queue: Queue,
    adapter: Adapter,
    instance: Instance,
    lost: Arc<AtomicBool>,
}

static CRASH: OnceLock<String> = OnceLock::new();
/// Notes what went wrong, for the log and for the app to show next time.
fn trouble(s: &str) {
    log(s);
    if let Some(file) = CRASH.get() { let _ = std::fs::write(file, s); }
}
fn log(s: &str) {
    #[cfg(target_os = "android")]
    {
        #[link(name = "log")]
        extern "C" { fn __android_log_write(priority: i32, tag: *const std::ffi::c_char, text: *const std::ffi::c_char) -> i32; }
        if let Ok(s) = std::ffi::CString::new(s) { unsafe { __android_log_write(5, c"scenes".as_ptr(), s.as_ptr()); } }
    }
    #[cfg(not(target_os = "android"))]
    eprintln!("{s}");
}

impl<C: Core> Stage<C> {
    pub fn open() -> Option<Self> {
        let mut d = InstanceDescriptor::new_without_display_handle();
        d.backends = Backends::VULKAN;
        d.flags = InstanceFlags::empty();
        let instance = Instance::new(d);
        let opened = pollster::block_on(async {
            let adapter = instance.request_adapter(&RequestAdapterOptions::default()).await.map_err(|e| e.to_string())?;
            // small blocks take less memory, but an emulator's driver has been seen to fall over them when two scenes open and close side by side
            let software = adapter.get_info().device_type == DeviceType::Cpu;
            let (device, queue) = adapter.request_device(&DeviceDescriptor {
                required_features: C::WANTED & adapter.features(),
                required_limits: C::limits(adapter.limits()),
                memory_hints: if software { MemoryHints::Performance } else { MemoryHints::MemoryUsage },
                ..Default::default()
            }).await.map_err(|e| e.to_string())?;
            Ok::<_, String>((adapter, device, queue))
        });
        let (adapter, device, queue) = opened.map_err(|e| log(&format!("no graphics device: {e}"))).ok()?;
        let lost = Arc::new(AtomicBool::new(false));
        let l = lost.clone();
        device.set_device_lost_callback(move |why, text| if why != DeviceLostReason::Destroyed { l.store(true, Ordering::Relaxed); log(&format!("graphics device lost: {why:?} {text}")) });
        // Left alone, wgpu ends the app at the first late error, such as no memory left. Making the scene again gives it another chance.
        let l = lost.clone();
        device.on_uncaptured_error(Arc::new(move |e: Error| if !l.swap(true, Ordering::Relaxed) { trouble(&e.to_string()) }));
        Some(Stage { core: None, target: None, quality: 0, asked: 0, shown: None, device, queue, adapter, instance, lost })
    }

    pub fn load(&mut self, quality: u32, first: &Input) -> bool {
        self.quality = quality;
        self.core = Some(pollster::block_on(C::new(self.device.clone(), self.queue.clone(), FORMAT, quality, first)));
        !self.lost.load(Ordering::Relaxed)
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
        let raw = AndroidNdkWindowHandle::new(std::ptr::NonNull::new(window)?);
        // Safety: the shell keeps the window until after detach, which drops the surface.
        let surface = unsafe { self.instance.create_surface_unsafe(SurfaceTargetUnsafe::RawHandle {
            raw_display_handle: Some(RawDisplayHandle::Android(AndroidDisplayHandle::new())), raw_window_handle: RawWindowHandle::AndroidNdk(raw) }) };
        let surface = surface.map_err(|e| log(&format!("no surface: {e}"))).ok()?;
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
            color_attachments: &[Some(RenderPassColorAttachment { view: &view, depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Clear(Color { r, g, b, a: 1.0 }), store: StoreOp::Store } })],
            ..Default::default()
        });
        self.queue.submit([e.finish()]);
        if let Some(t) = shown { self.queue.present(t); }
        self.finish();
    }

    /// Waits for the graphics chip. Polling a lost device would end the app.
    fn finish(&self) { if !self.lost.load(Ordering::Relaxed) { let _ = self.device.poll(PollType::Wait { submission_index: None, timeout: None }); } }

    pub fn attach(&mut self, window: *mut c_void, width: u32, height: u32, density: f32, quality: u32) -> bool {
        self.target = None;
        let Some(core) = &mut self.core else { return false };
        let (w, h) = core.resize(width, height, density, if C::FIXED_QUALITY { self.quality } else { quality });
        let (w, h) = (w.clamp(1, width.max(1)), h.clamp(1, height.max(1))); // smaller is fine: the display stretches it for free
        if !C::FIXED_QUALITY { self.quality = quality; }
        self.asked = quality;
        self.shown = None;
        self.target = self.target(window, w, h);
        self.target.is_some()
    }

    pub fn detach(&mut self) {
        self.finish();
        self.target = None;
    }

    pub fn frame(&mut self, input: &Input) -> u32 {
        if self.lost.load(Ordering::Relaxed) { return LOST; }
        if self.asked != self.quality { return RENEW; }
        let (Some(core), Some(target)) = (&mut self.core, &self.target) else { return SKIPPED };
        // dt is 0 on the first frame after being hidden, which is always drawn
        let since = self.shown.take().filter(|_| input.dt > 0.0).map(|s| s + input.dt);
        if since.is_some_and(|s| s < C::lasts(input)) {
            self.shown = since;
            return SKIPPED;
        }
        let input = &Input { dt: since.unwrap_or(input.dt), ..*input };
        match target {
            Target::Hidden(t) => core.frame(&t.create_view(&Default::default()), input),
            Target::Window(s, config, window) => match s.get_current_texture() {
                CurrentSurfaceTexture::Success(t) | CurrentSurfaceTexture::Suboptimal(t) => { core.frame(&t.texture.create_view(&Default::default()), input); self.queue.present(t); }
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
        if self.lost.load(Ordering::Relaxed) { return LOST; }
        let _ = self.device.poll(PollType::Poll);
        self.shown = Some(0.0);
        DRAWN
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
    pub unsafe extern "C" fn open<C: Core>(crash: *const c_char) -> *mut c_void {
        if !crash.is_null() && CRASH.set(CStr::from_ptr(crash).to_string_lossy().into_owned()).is_ok() {
            std::panic::set_hook(Box::new(|p| trouble(&p.to_string())));
        }
        Stage::<C>::open().map_or(std::ptr::null_mut(), |s| Box::into_raw(Box::new(s)) as _)
    }
    pub unsafe extern "C" fn cover<C: Core>(p: *mut c_void, window: *mut c_void, w: u32, h: u32, color: *const f32) { stage::<C>(p).cover(window, w, h, *(color as *const [f32; 3])) }
    pub unsafe extern "C" fn load<C: Core>(p: *mut c_void, quality: u32, first: *const Input) -> bool { stage::<C>(p).load(quality, &*first) }
    pub unsafe extern "C" fn attach<C: Core>(p: *mut c_void, window: *mut c_void, w: u32, h: u32, density: f32, quality: u32) -> bool { stage::<C>(p).attach(window, w, h, density, quality) }
    pub unsafe extern "C" fn detach<C: Core>(p: *mut c_void) { stage::<C>(p).detach() }
    pub unsafe extern "C" fn frame<C: Core>(p: *mut c_void, input: *const Input) -> u32 { stage::<C>(p).frame(&*input) }
    pub unsafe extern "C" fn picture<C: Core>(p: *mut c_void, input: *const Input, w: u32, h: u32, rgba: *mut u8) -> bool {
        match stage::<C>(p).picture(&*input, w, h) { Some(v) => { std::ptr::copy_nonoverlapping(v.as_ptr(), rgba, v.len()); true } None => false }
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
            };
            &API
        }
    };
}

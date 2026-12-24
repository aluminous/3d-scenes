//! The drawing thread: waits while out of sight, else draws at a steady pace.
use archipelago::{Gpu, Scene, State};
use std::ffi::{c_char, c_int, c_void, CString};
use std::sync::{atomic::{AtomicBool, Ordering}, mpsc::*, Arc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use wgpu::*;

#[link(name = "android")]
extern "C" {
    fn ANativeWindow_fromSurface(env: *mut c_void, surface: *mut c_void) -> *mut c_void;
    fn ANativeWindow_release(w: *mut c_void);
}
#[link(name = "nativewindow")]
extern "C" { fn ANativeWindow_setFrameRate(w: *mut c_void, rate: f32, compatibility: i8) -> i32; }
#[link(name = "log")]
extern "C" { fn __android_log_write(priority: c_int, tag: *const c_char, text: *const c_char) -> c_int; }

pub fn log(s: &str) { if let Ok(s) = CString::new(s) { unsafe { __android_log_write(5, c"archipelago".as_ptr(), s.as_ptr()); } } }

pub struct Window { raw: *mut c_void, w: f64, h: f64, density: f64 }
unsafe impl Send for Window {} // an ANativeWindow may be used from any thread
impl Window {
    pub unsafe fn new(env: *mut c_void, surface: *mut c_void, w: f64, h: f64, density: f64) -> Option<Self> {
        let raw = ANativeWindow_fromSurface(env, surface);
        if raw.is_null() { return None; }
        let window = Window { raw, w, h, density };
        (w >= 1.0 && h >= 1.0).then_some(window)
    }
}
impl Drop for Window { fn drop(&mut self) { unsafe { ANativeWindow_release(self.raw) } } }

#[derive(Clone, Copy, PartialEq)]
pub struct Look { pub detail: usize, pub fps: f64, pub squalls: usize, pub cover: f64, pub day: f64, pub seed: u32 }

enum Msg { Surface(Option<Window>, Sender<()>), Show(bool, f64), Look(Look, f64), Turn(f64), Quit }

pub struct Player { tx: Sender<Msg>, thread: Option<JoinHandle<()>> }
impl Player {
    pub fn new() -> Self {
        let (tx, rx) = channel();
        Player { tx, thread: std::thread::Builder::new().name("archipelago".into()).spawn(move || run(rx)).ok() }
    }
    fn send(&self, m: Msg) { let _ = self.tx.send(m); }
    pub fn surface(&self, w: Option<Window>) {
        let (tx, rx) = channel();
        let gone = w.is_none();
        self.send(Msg::Surface(w, tx));
        if gone { let _ = rx.recv(); } // Android takes the window back as soon as this returns
    }
    pub fn show(&self, on: bool, hour: f64) { self.send(Msg::Show(on, hour)); }
    pub fn look(&self, l: Look, hour: f64) { self.send(Msg::Look(l, hour)); }
    pub fn turn(&self, yaw: f64) { self.send(Msg::Turn(yaw)); }
}
impl Drop for Player { fn drop(&mut self) { self.send(Msg::Quit); if let Some(t) = self.thread.take() { let _ = t.join(); } } }

pub fn instance() -> Instance {
    let mut d = InstanceDescriptor::new_without_display_handle();
    d.backends = Backends::VULKAN;
    d.flags = InstanceFlags::empty();
    Instance::new(d)
}
/// Opens the graphics chip. The flag turns true if the system takes it away again.
pub async fn open(instance: &Instance) -> Result<(Adapter, Gpu, Arc<AtomicBool>), String> {
    let adapter = instance.request_adapter(&RequestAdapterOptions::default()).await.map_err(|e| e.to_string())?;
    let limits = Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits());
    let (device, queue) = adapter.request_device(&DeviceDescriptor { required_limits: limits, memory_hints: MemoryHints::MemoryUsage, ..Default::default() }).await.map_err(|e| e.to_string())?;
    let lost = Arc::new(AtomicBool::new(false));
    let l = lost.clone();
    device.set_device_lost_callback(move |why, m| { l.store(true, Ordering::Relaxed); log(&format!("graphics device lost: {why:?} {m}")) });
    // instead of ending the process: the scene is made again
    let l = lost.clone();
    device.on_uncaptured_error(Arc::new(move |e| { l.store(true, Ordering::Relaxed); log(&e.to_string()) }));
    Ok((adapter, Gpu::new(device, queue), lost))
}

struct Screen { surface: Surface<'static>, config: Option<SurfaceConfiguration>, window: Window } // dropped in this order
struct Stage { adapter: Adapter, scene: Scene, lost: Arc<AtomicBool>, format: TextureFormat }

fn run(rx: Receiver<Msg>) {
    let instance = instance();
    let (mut stage, mut screen): (Option<Stage>, Option<Screen>) = (None, None);
    let mut look = Look { detail: 1, fps: 30.0, squalls: 0, cover: 0.5, day: 0.0, seed: 7 };
    let (mut visible, mut hour, mut yaw, mut refit) = (false, 12.0, 0.0, false);
    let (mut early, mut failed) = (None, 0); // a message that ended a pause, and how often in a row the scene could not be made
    let (mut last, mut next) = (Instant::now(), Instant::now());
    loop {
        // take in whatever has changed; with nothing to draw, sleep until something does
        loop {
            let idle = !visible || screen.is_none();
            let m = if let Some(m) = early.take() { Some(m) } else if idle { rx.recv().ok() } else { match rx.try_recv() { Ok(m) => Some(m), Err(TryRecvError::Empty) => break, Err(_) => None } };
            match m {
                None | Some(Msg::Quit) => return,
                Some(Msg::Surface(w, done)) => {
                    screen = None;
                    if let Some(window) = w { screen = attach(&instance, window); refit = true; }
                    let _ = done.send(());
                }
                Some(Msg::Show(on, h)) => {
                    if on && !visible {
                        (last, next) = (Instant::now(), Instant::now());
                        if let Some(s) = &mut stage { if s.scene.s.t > 2e4 { s.scene.restart(); } }
                    }
                    if look.day == 0.0 || !visible { hour = h; }
                    visible = on;
                }
                Some(Msg::Look(l, h)) => { if l.day != look.day { hour = h; } refit |= l.fps != look.fps || l.detail != look.detail; look = l; }
                Some(Msg::Turn(y)) => yaw = y,
            }
        }
        if stage.as_ref().is_some_and(|s| s.lost.load(Ordering::Relaxed)) { stage = None; refit = true; }
        let sc = screen.as_mut().unwrap();
        if stage.is_none() {
            stage = pollster::block_on(async {
                let (adapter, gpu, lost) = open(&instance).await.map_err(|e| log(&e)).ok()?;
                let format = sc.surface.get_capabilities(&adapter).formats.iter().copied().find(|f| matches!(f, TextureFormat::Rgba8Unorm | TextureFormat::Bgra8Unorm))?;
                let s = State { hour, seed: look.seed, squalls: look.squalls, cover: look.cover, yaw, ..Default::default() };
                let dice = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u32 % 2147483646 + 1);
                Some(Stage { scene: Scene::new(gpu, s, look.detail, format, dice).await, adapter, lost, format })
            });
            if stage.is_none() {
                failed += 1;
                log("no graphics here yet");
                early = rx.recv_timeout(Duration::from_secs(1 << failed.min(6))).ok();
            }
            refit = true;
            (last, next) = (Instant::now(), Instant::now());
            continue; // the window may be gone by now
        }
        let st = stage.as_mut().unwrap();
        let scene = &mut st.scene;
        if scene.s.seed != look.seed { scene.s.seed = look.seed; pollster::block_on(scene.build_land()); scene.restart(); }
        if refit {
            refit = false;
            scene.set_level(look.detail);
            let w = &sc.window;
            let [cw, ch] = scene.resize(w.w / w.density, w.h / w.density, w.density);
            sc.config = sc.surface.get_default_config(&st.adapter, cw, ch);
            if let Some(c) = &mut sc.config {
                // drawn at the scene's own size; the display hardware stretches it to fit
                c.format = st.format;
                c.present_mode = PresentMode::Fifo;
                sc.surface.configure(&scene.gpu.device, c);
                unsafe { ANativeWindow_setFrameRate(w.raw, look.fps as f32, 0); }
            }
        }
        if sc.config.is_none() || st.lost.load(Ordering::Relaxed) { failed += 1; refit = true; early = rx.recv_timeout(Duration::from_millis(50 << failed.min(6))).ok(); continue; }
        let now = Instant::now();
        let dt = (now - last).as_secs_f64().min(0.1);
        last = now;
        hour = (hour + dt * if look.day > 0.0 { 24.0 / look.day * if hour > 19.6 || hour < 4.8 { 1.9 } else { 0.8 } } else { 1.0 / 3600.0 }) % 24.0; // on a fast day, night passes sooner
        (scene.s.hour, scene.s.squalls, scene.s.cover, scene.s.yaw) = (hour, look.squalls, look.cover, yaw);
        match sc.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(t) | CurrentSurfaceTexture::Suboptimal(t) => { scene.render(&t.texture.create_view(&Default::default()), dt); scene.gpu.queue.present(t); failed = 0; }
            CurrentSurfaceTexture::Outdated => { refit = true; std::thread::sleep(Duration::from_millis(30)); }
            CurrentSurfaceTexture::Lost => { // the window needs a new surface
                let Screen { surface, window, .. } = screen.take().unwrap();
                drop(surface);
                screen = attach(&instance, window);
                refit = true;
                std::thread::sleep(Duration::from_millis(100));
            }
            _ => std::thread::sleep(Duration::from_millis(30)),
        }
        next += Duration::from_secs_f64(1.0 / look.fps);
        let now = Instant::now();
        if next > now { std::thread::sleep(next - now); } else { next = now; }
    }
}

fn attach(instance: &Instance, window: Window) -> Option<Screen> {
    let raw = raw_window_handle::AndroidNdkWindowHandle::new(std::ptr::NonNull::new(window.raw)?);
    // Safety: Screen drops the surface before the window it draws to.
    let surface = unsafe { instance.create_surface_unsafe(SurfaceTargetUnsafe::RawHandle {
        raw_display_handle: Some(raw_window_handle::RawDisplayHandle::Android(raw_window_handle::AndroidDisplayHandle::new())), raw_window_handle: raw_window_handle::RawWindowHandle::AndroidNdk(raw) }) };
    match surface { Ok(surface) => Some(Screen { surface, config: None, window }), Err(e) => { log(&e.to_string()); None } }
}

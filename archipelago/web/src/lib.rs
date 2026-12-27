//! The scene on a web canvas, through WebGPU or WebGL 2.
use archipelago::{controls::Moves, Gpu, Scene, State};
use std::sync::{atomic::{AtomicBool, Ordering}, Arc};
use wasm_bindgen::prelude::*;
use wgpu::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn error(s: &str);
}

/// Puts the reason for a crash in the browser's console.
#[wasm_bindgen(start)]
fn start() { std::panic::set_hook(Box::new(|p| error(&p.to_string()))); }

#[wasm_bindgen]
pub struct Engine { scene: Scene, surface: Surface<'static>, config: SurfaceConfiguration, adapter: String, hidden: Option<Texture>, lost: Arc<AtomicBool> }

fn fail(e: impl std::fmt::Display) -> JsValue { JsValue::from_str(&e.to_string()) }

#[wasm_bindgen]
impl Engine {
    /// Opens the canvas and builds the world. `webgpu`: use WebGPU, else WebGL 2. `view`: see `set`, then the time in seconds and the place, x and z,
    /// as `place` gives them.
    pub async fn create(canvas: web_sys::HtmlCanvasElement, webgpu: bool, level: usize, dice: u32, seed: u32, view: Vec<f64>) -> Result<Engine, JsValue> {
        let [hour, cover, squalls, yaw, pitch, alt, t, cx, cz] = view[..].try_into().map_err(fail)?;
        let state = State { hour, cover, squalls: squalls as usize, seed, yaw, pitch, alt, t, cx, cz, ..Default::default() };
        let mut d = InstanceDescriptor::new_without_display_handle();
        d.backends = if webgpu { Backends::BROWSER_WEBGPU } else { Backends::GL };
        let instance = Instance::new(d);
        let surface = instance.create_surface(SurfaceTarget::Canvas(canvas)).map_err(fail)?;
        let adapter = instance.request_adapter(&RequestAdapterOptions { power_preference: PowerPreference::HighPerformance, compatible_surface: Some(&surface), ..Default::default() }).await.map_err(fail)?;
        if !adapter.get_texture_format_features(TextureFormat::Rgba16Float).allowed_usages.contains(TextureUsages::RENDER_ATTACHMENT) { return Err(fail("no float render targets")); }
        let limits = Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits());
        let (device, queue) = adapter.request_device(&DeviceDescriptor { required_limits: limits, ..Default::default() }).await.map_err(fail)?;
        let lost = Arc::new(AtomicBool::new(false));
        let l = lost.clone();
        device.set_device_lost_callback(move |why, m| { l.store(true, Ordering::Relaxed); error(&format!("graphics device lost: {why:?} {m}")) });
        device.on_uncaptured_error(Arc::new(|e: wgpu::Error| error(&e.to_string())));
        let caps = surface.get_capabilities(&adapter);
        let format = caps.formats.iter().copied().find(|f| f.remove_srgb_suffix() == *f).ok_or_else(|| fail("no plain screen format"))?;
        let mut config = surface.get_default_config(&adapter, 16, 16).ok_or_else(|| fail("canvas not supported"))?;
        config.format = format;
        config.view_formats = vec![];
        config.alpha_mode = CompositeAlphaMode::Opaque;
        let info = adapter.get_info();
        let scene = Scene::new(Gpu::new(device, queue), state, level, format, dice).await;
        Ok(Engine { scene, surface, config, adapter: format!("{} {:?}", info.name, info.backend), hidden: None, lost })
    }
    /// True once the browser has taken the graphics device away; nothing is drawn after that.
    pub fn lost(&self) -> bool { self.lost.load(Ordering::Relaxed) }
    pub fn adapter(&self) -> String { self.adapter.clone() }
    /// Returns the canvas size, in pixels, packed as width * 65536 + height. The caller sets it on the canvas first.
    pub fn resize(&mut self, w: f64, h: f64, dpr: f64) -> u32 {
        let [w, h] = self.scene.resize(w, h, dpr);
        self.hidden = None;
        self.config.width = w;
        self.config.height = h;
        w << 16 | h
    }
    pub fn configure(&self) { self.surface.configure(&self.scene.gpu.device, &self.config); }
    /// What the viewer controls: the hour, how many clouds (0 to 1), squalls (0 to 2), where to look, and how high above the sea, in km.
    pub fn set(&mut self, hour: f64, cover: f64, squalls: usize, yaw: f64, pitch: f64, alt: f64) { self.scene.s = State { hour, cover, squalls, yaw, pitch, alt, ..self.scene.s }; }
    pub fn pause(&mut self, on: bool) { self.scene.paused = on; }
    /// No lightning.
    pub fn calm(&mut self, on: bool) { self.scene.calm = on; }
    /// 0 low to 3 ultra. Call `resize` and `configure` afterwards.
    pub fn level(&mut self, level: usize) { self.scene.set_level(level); }
    /// The time and the place, for `create`, then the course and the pace, for `head`.
    pub fn place(&self) -> Vec<f64> { let s = &self.scene.s; vec![s.t, s.cx, s.cz, s.course, s.pace] }
    pub fn head(&mut self, course: f64, pace: f64) { (self.scene.s.course, self.scene.s.pace) = (course, pace); }
    /// What the keys hold on to, each from -1 to 1: turn to the right, faster or slower, up or down. Call it after `set`. Returns the new altitude.
    pub fn steer(&mut self, right: f32, ahead: f32, rise: f32, run: bool, dt: f64) -> f64 {
        let m = Moves { on: 1, walk: [right, ahead], rise, run: run as u32, pause: self.scene.paused as u32, ..Default::default() };
        self.scene.s.follow(&m, 1.0, dt);
        self.scene.s.alt
    }
    /// Raises other islands. Nothing else may be called until it is done.
    pub async fn raise(&mut self, seed: u32) {
        let s = &mut self.scene.s;
        (s.seed, s.cx, s.cz) = (seed, 0.0, 0.0);
        self.scene.build_land().await;
    }
    /// For timing: see Scene::skip.
    pub fn skip(&mut self, steps: u32) { self.scene.skip = steps; }
    pub fn render(&mut self, dt: f64) {
        let t = match self.surface.get_current_texture() { CurrentSurfaceTexture::Success(t) | CurrentSurfaceTexture::Suboptimal(t) => t, _ => return };
        self.scene.render(&t.texture.create_view(&Default::default()), dt);
        self.scene.gpu.queue.present(t);
    }
    /// Draws a frame out of sight, at the screen's size.
    pub fn render_hidden(&mut self, dt: f64) {
        let t = self.hidden.get_or_insert_with(|| self.scene.gpu.device.create_texture(&TextureDescriptor { label: None, size: Extent3d { width: self.config.width, height: self.config.height, depth_or_array_layers: 1 }, mip_level_count: 1,
            sample_count: 1, dimension: TextureDimension::D2, format: self.config.format, usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC, view_formats: &[], texture_binding_view_dimension: None }));
        self.scene.render(&t.create_view(&Default::default()), dt);
    }
    /// The hidden frame's pixels, as red, green, blue, alpha.
    pub async fn pixels(&self) -> Vec<u8> {
        let mut px = self.scene.gpu.read(self.hidden.as_ref().expect("call render_hidden first")).await;
        if self.config.format == TextureFormat::Bgra8Unorm { px.chunks_mut(4).for_each(|p| p.swap(0, 2)); }
        px
    }
    /// Lets go of all graphics memory.
    pub fn close(self) { self.scene.gpu.device.destroy(); }
    /// Resolves when the GPU has finished everything sent so far (WebGPU only).
    pub fn done(&self) -> js_sys::Promise {
        let q = &self.scene.gpu.queue;
        js_sys::Promise::new(&mut |ok, _| q.on_submitted_work_done(move || { let _ = ok.call0(&JsValue::NULL); }))
    }
}

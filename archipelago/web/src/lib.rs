//! The scene on a web canvas, through WebGPU.
use archipelago::{Gpu, Scene, State};
use controls::{Beat, Change, Hands, Pace, Panel};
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

/// `day`: how many seconds a day takes, 0 to hold the sun. `resolution`: the share of the screen's pixels that somebody has chosen, 0 for what suits the
/// level. `size`: of the view, in points. `auto`: the card decides on level and resolution, by way of `pace`; else somebody has chosen the level.
#[wasm_bindgen]
pub struct Engine { scene: Scene, surface: Surface<'static>, config: SurfaceConfiguration, lost: Arc<AtomicBool>,
    hands: Hands, beat: Beat, pace: Pace, auto: bool, day: f64, resolution: f32, size: [f64; 2] }

fn fail(e: impl std::fmt::Display) -> JsValue { JsValue::from_str(&e.to_string()) }

#[wasm_bindgen]
impl Engine {
    /// Opens the canvas and builds the world. `level` and `auto`: as in `level`. `view`: as `state` gives it; its last two
    /// numbers can be left out.
    pub async fn create(canvas: web_sys::HtmlCanvasElement, level: usize, auto: bool, dice: u32, seed: u32, view: Vec<f64>) -> Result<Engine, JsValue> {
        let [hour, cover, squalls, yaw, pitch, alt, t, cx, cz] = view.get(..9).unwrap_or(&[]).try_into().map_err(fail)?;
        let (course, pace) = (view.get(9).copied().unwrap_or(0.0), view.get(10).copied().unwrap_or(1.0));
        let state = State { hour, cover, squalls: squalls as usize, seed, yaw, pitch, alt, t, cx, cz, course, pace, ..Default::default() };
        let mut d = InstanceDescriptor::new_without_display_handle();
        d.backends = Backends::BROWSER_WEBGPU;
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
        let scene = Scene::new(Gpu::new(device, queue), state, level, format, dice).await;
        let mut pace = Pace::new(level.min(RICHEST), (!auto).then_some(level.min(RICHEST)));
        pace.open(0.0); // with all its pixels, until frames turn out to be slow
        Ok(Engine { scene, surface, config, lost,
            hands: Hands::new(true), beat: Beat::new(60.0), pace, auto, day: 0.0, resolution: 0.0, size: [1280.0, 800.0] })
    }
    /// True once the browser has taken the graphics device away; nothing is drawn after that.
    pub fn lost(&self) -> bool { self.lost.load(Ordering::Relaxed) }
    /// Returns the canvas size, in pixels, packed as width * 65536 + height. The caller sets it on the canvas first.
    pub fn resize(&mut self, w: f64, h: f64, dpr: f64) -> u32 {
        self.size = [w, h];
        self.scene.resize(w, h, dpr.min(2.0));
        let [w, h] = self.sharpen();
        self.config.width = w;
        self.config.height = h;
        w << 16 | h
    }
    pub fn configure(&self) { self.surface.configure(&self.scene.gpu.device, &self.config); }
    /// No lightning.
    pub fn calm(&mut self, on: bool) { self.scene.calm = on; }
    /// 0 low to 3 ultra. `auto`: as the card manages, and at most this. Call `resize` and `configure` afterwards.
    pub fn level(&mut self, level: usize, auto: bool) {
        self.auto = auto;
        self.pace.choose(level.min(RICHEST), (!auto).then_some(level.min(RICHEST)));
        self.scene.set_level(if auto { self.pace.tier } else { level });
        self.sharpen();
    }
    /// The level that the card has come to.
    pub fn found(&self) -> usize { self.pace.tier }
    /// Judges how well the card keeps up: the last frame came `ms` after the one before. Returns true if level or resolution have changed. Call `resize` and
    /// `configure` then.
    pub fn judge(&mut self, ms: f32) -> bool {
        self.pace.aim(self.beat.goal());
        // a longer gap was no slow frame
        if !self.auto || ms >= 500.0 || self.pace.judge(ms, None) == Change::None { return false; }
        self.scene.set_level(self.pace.tier);
        self.sharpen();
        true
    }
    /// Draws at the resolution that somebody has chosen, or that suits the level and the card. Returns the size of the canvas.
    fn sharpen(&mut self) -> [u32; 2] {
        if self.resolution > 0.0 { return self.scene.scale(self.resolution as f64, true); }
        self.scene.scale(if self.auto { self.pace.scale() as f64 } else { 1.0 }, false)
    }
    /// What the viewer has chosen, where to look, how high above the sea in km, the time and the place, the course and the pace: all that `create` needs
    /// to go on from here.
    pub fn state(&self) -> Vec<f64> {
        let s = &self.scene.s;
        vec![s.hour, s.cover, s.squalls as f64, s.yaw, s.pitch, s.alt, s.t, s.cx, s.cz, s.course, s.pace]
    }
    /// The screen is about to show a picture at `now`, in milliseconds. If a frame is due, returns the time since the last one.
    pub fn due(&mut self, now: f64) -> Option<f32> { self.beat.due(now) }
    /// Nothing has been drawn for a while.
    pub fn rest(&mut self) { self.beat.rest(); self.pace.rest(45); }
    /// Lets the hands and the day have their way for `dt` seconds.
    fn go(&mut self, dt: f64) {
        let mut m = self.hands.next(dt as f32);
        let s = &mut self.scene.s;
        m.pause = self.scene.paused as u32;
        s.follow(&m, controls::drag_length(self.size[0], self.size[1]), dt);
        // night passes a little faster than day
        if !self.scene.paused && self.day > 0.0 { s.hour = (s.hour + dt * 24.0 / self.day * if s.hour > 19.6 || s.hour < 4.8 { 1.9 } else { 0.8 }) % 24.0; }
    }
    /// Raises other islands. Nothing else may be called until it is done.
    pub async fn raise(&mut self, seed: u32) {
        let s = &mut self.scene.s;
        (s.seed, s.cx, s.cz) = (seed, 0.0, 0.0);
        self.scene.build_land().await;
        self.rest(); // that took a while, and says nothing about how fast it draws
    }
    pub fn render(&mut self, dt: f64) {
        self.go(dt);
        let t = match self.surface.get_current_texture() { CurrentSurfaceTexture::Success(t) | CurrentSurfaceTexture::Suboptimal(t) => t, _ => return };
        self.scene.render(&t.texture.create_view(&Default::default()), dt);
        self.scene.gpu.queue.present(t);
    }
}
controls::page_hands!(Engine, hands);
controls::page_panel!(Engine);

/// The level that the page goes up to by itself. Ultra is for those who ask for it.
const RICHEST: usize = 2;
/// Where one looks to begin with, and up at the clouds and the sky.
const DOWN: f64 = -0.62;
const UP: f64 = 0.4;

/// The controls in `../wallpaper/scene.json`. Which islands there are and how much detail is up to the page: both take a while.
impl Panel for Engine {
    fn set(&mut self, id: &str, value: f32) {
        let (scene, v) = (&mut self.scene, value as f64);
        match id {
            "hour" => scene.s.hour = v.rem_euclid(24.0),
            "passes" => self.day = v.max(0.0),
            "still" => scene.paused = v > 0.5,
            "clouds" => scene.s.cover = v.clamp(0.0, 1.0),
            "squalls" => scene.s.squalls = v.clamp(0.0, 2.0) as usize,
            "gaze" => scene.s.pitch = if v > 0.5 { UP } else { DOWN },
            "rate" => self.beat.rate = value.max(0.0),
            "resolution" => { // counts for the canvas from the next `resize` on
                self.resolution = value.clamp(0.0, 1.0);
                self.pace.fix((value > 0.0).then_some(value));
                self.sharpen();
            }
            _ => {}
        }
    }
    fn get(&self, id: &str) -> Option<f32> {
        let (scene, s) = (&self.scene, &self.scene.s);
        Some(match id {
            "hour" => s.hour as f32,
            "passes" => self.day as f32,
            "still" => scene.paused as u32 as f32,
            "clouds" => s.cover as f32,
            "squalls" => s.squalls as f32,
            "gaze" => (s.pitch > -0.1) as u32 as f32,
            "rate" => self.beat.rate,
            "resolution" => self.resolution,
            _ => return None,
        })
    }
}

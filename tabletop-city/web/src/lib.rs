#![cfg(target_arch = "wasm32")]
//! Tabletop city on a canvas: gives the scene a graphics device, and passes on what the visitor does. `page.js` is the
//! other half.

use std::fmt::Display;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Arc;

use tabletop_city::camera::{Pose, Steer};
use tabletop_city::gen::city::PlaceId;
use tabletop_city::gen::world::World;
use tabletop_city::gpu::Gpu;
use tabletop_city::light::Hour;
use tabletop_city::scene::*;
use wasm_bindgen::prelude::*;
use wgpu::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn error(message: &str);
}

/// Puts the reason for a crash in the browser's console.
#[wasm_bindgen(start)]
fn start() {
    std::panic::set_hook(Box::new(|p| error(&p.to_string())));
}

fn fail(e: impl Display) -> JsValue {
    JsError::new(&e.to_string()).into()
}

/// What the browser has reported about the graphics device.
#[derive(Default)]
struct Reports {
    lost: AtomicBool,
    errors: AtomicBool,
}

/// A canvas with a graphics device, before there is a city.
#[wasm_bindgen]
pub struct Table {
    gpu: Gpu,
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    reports: Arc<Reports>,
}

#[wasm_bindgen]
impl Table {
    pub async fn open(canvas: web_sys::HtmlCanvasElement) -> Result<Table, JsValue> {
        let size = [canvas.width(), canvas.height()];
        let mut d = InstanceDescriptor::new_without_display_handle();
        d.backends = Backends::BROWSER_WEBGPU;
        let instance = Instance::new(d);
        let surface = instance.create_surface(SurfaceTarget::Canvas(canvas)).map_err(fail)?;
        let options = RequestAdapterOptions {
            power_preference: PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        };
        let adapter = instance.request_adapter(&options).await.map_err(fail)?;
        let limits = Limits::downlevel_defaults().using_resolution(adapter.limits());
        let wanted = DeviceDescriptor { required_limits: limits, ..Default::default() };
        let (device, queue) = adapter.request_device(&wanted).await.map_err(fail)?;
        let reports = Arc::new(Reports::default());
        let r = reports.clone();
        device.set_device_lost_callback(move |why, message| {
            r.lost.store(true, Relaxed);
            error(&format!("the graphics device is gone ({why:?}): {message}"));
        });
        let r = reports.clone();
        device.on_uncaptured_error(Arc::new(move |e: wgpu::Error| {
            r.errors.store(true, Relaxed);
            error(&e.to_string());
        }));

        // the scene writes colours as the screen wants them
        let formats = surface.get_capabilities(&adapter).formats;
        let plain = formats.into_iter().find(|f| f.remove_srgb_suffix() == *f);
        let mut config =
            surface.get_default_config(&adapter, size[0], size[1]).ok_or_else(|| fail("no canvas format"))?;
        config.format = plain.ok_or_else(|| fail("no plain canvas format"))?;
        config.view_formats = vec![];
        config.alpha_mode = CompositeAlphaMode::Opaque;
        surface.configure(&device, &config);
        Ok(Table { gpu: Gpu { device, queue, timer: None }, surface, config, reports })
    }

    /// Builds a city. Then call `load` until it returns 1. `phone`: with less detail.
    pub fn build(self, place: &str, seed: f64, light: &str, style: u8, phone: bool, calm: bool) -> City {
        let quality = if phone { Quality::SMALL } else { Quality::LARGE };
        let world = World::build(place_of(place), seed, quality.much);
        let size = [self.config.width, self.config.height];
        let mut scene = Scene::new(self.gpu, self.config.format, world, quality);
        scene.camera.calm = calm;
        scene.camera.drifts = !calm;
        scene.begin_at(hour_of(light));
        scene.set_style(style_of(style), true);
        scene.resize(size);
        scene.enter();
        City { scene, much: quality.much, surface: self.surface, config: self.config, reports: self.reports }
    }
}

fn place_of(name: &str) -> PlaceId {
    PlaceId::from_name(name).unwrap_or(PlaceId::River)
}
fn hour_of(name: &str) -> Hour {
    match name {
        "golden" => Hour::Golden,
        "night" => Hour::Night,
        _ => Hour::Day,
    }
}
fn style_of(number: u8) -> Style {
    if number > 0 {
        Style::Real
    } else {
        Style::Paper
    }
}

#[wasm_bindgen]
pub struct City {
    scene: Scene,
    much: tabletop_city::gen::world::Amount,
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    reports: Arc<Reports>,
}

#[wasm_bindgen]
impl City {
    /// Traces a part of the first clouds. Returns how much of them is there, from 0 to 1.
    pub fn load(&mut self) -> f64 {
        self.scene.load()
    }
    /// Resolves when the graphics card has done all it was given.
    pub fn settled(&self) -> js_sys::Promise {
        js_sys::Promise::new(&mut |done, _| {
            self.scene.gpu.queue.on_submitted_work_done(move || drop(done.call0(&JsValue::NULL)));
        })
    }
    /// The browser has taken the graphics device away. Nothing is drawn any more.
    pub fn lost(&self) -> bool {
        self.reports.lost.load(Relaxed)
    }
    /// The browser did not accept something: at least a part of the picture is missing.
    pub fn refused(&self) -> bool {
        self.reports.errors.load(Relaxed)
    }
    /// To be called after the canvas has changed its size.
    pub fn resize(&mut self, width: u32, height: u32) {
        (self.config.width, self.config.height) = (width, height);
        self.surface.configure(&self.scene.gpu.device, &self.config);
        self.scene.resize([width, height]);
    }
    /// Lets time pass and draws a picture.
    pub fn frame(&mut self, seconds: f64) {
        use CurrentSurfaceTexture::{Suboptimal, Success};
        if let Success(t) | Suboptimal(t) = self.surface.get_current_texture() {
            self.scene.frame(&t.texture.create_view(&Default::default()), seconds);
            self.scene.gpu.queue.present(t);
        }
    }
    /// The light is on its way to another hour: frames take longer than usual.
    pub fn busy(&self) -> bool {
        self.scene.tracing()
    }

    /// Another city.
    pub fn go(&mut self, place: &str, seed: f64) {
        self.scene.show(World::build(place_of(place), seed, self.much));
    }
    #[wasm_bindgen(getter)]
    pub fn place(&self) -> String {
        self.scene.world.city.place.name().to_owned()
    }
    #[wasm_bindgen(getter)]
    pub fn seed(&self) -> f64 {
        self.scene.world.city.seed
    }
    /// How many there are: buildings, trees, vehicles, people.
    pub fn counts(&self) -> Vec<u32> {
        self.scene.counts().to_vec()
    }
    /// The views that this city offers: name, label, name, label and so on.
    pub fn views(&self) -> Vec<String> {
        self.scene.views.iter().flat_map(|(k, v)| [k.clone(), v.label.clone()]).collect()
    }
    /// Flies to one of them.
    pub fn fly(&mut self, view: &str, seconds: f64) {
        if let Some(v) = self.scene.views.get(view) {
            self.scene.camera.fly(v, seconds);
        }
    }

    pub fn set_style(&mut self, style: u8) {
        self.scene.set_style(style_of(style), self.scene.camera.calm);
    }
    pub fn set_light(&mut self, name: &str) {
        self.scene.set_hour(hour_of(name));
    }
    pub fn set_map(&mut self, map: u32) {
        self.scene.map = map;
    }
    pub fn set_blur(&mut self, blur: f64) {
        self.scene.blur = blur;
    }
    /// Whether the camera drifts when it is left alone; begins at once.
    pub fn set_drift(&mut self, on: bool) {
        self.scene.camera.drifts = on;
        self.scene.camera.rest();
    }

    // Places in the picture go from 0 to 1 from the upper left, movements are parts of its height.
    /// Whether a finger or the mouse holds on to the picture.
    pub fn hold(&mut self, held: bool) {
        self.scene.camera.held = held;
    }
    pub fn orbit(&mut self, az: f64, el: f64) {
        self.scene.camera.orbit(&self.scene.world, az, el);
    }
    pub fn pan(&mut self, right: f64, down: f64) {
        self.scene.camera.pan(&self.scene.world, right, down);
    }
    pub fn zoom(&mut self, by: f64, x: f64, y: f64) {
        self.scene.camera.zoom(&self.scene.world, by, [x, y]);
    }
    /// Focuses on what is seen here. Returns whether there is anything.
    pub fn pick(&mut self, x: f64, y: f64) -> bool {
        let at = self.scene.camera.hit(&self.scene.world, [x, y]);
        self.scene.camera.pick = at.or(self.scene.camera.pick);
        at.is_some()
    }
    /// Flies to what is seen here.
    pub fn visit(&mut self, x: f64, y: f64) {
        self.scene.camera.visit(&self.scene.world, [x, y]);
    }
    /// Keys that are held down, each from -1 to 1. `fast`: 1 to hurry.
    pub fn steer(&mut self, ahead: f64, right: f64, turn: f64, back: f64, up: f64, fast: f64) {
        self.scene.camera.steer = Steer { ahead, right, turn, back, up, fast: fast > 0.0 };
    }
    /// Whether everything in the city stands still. The visitor can still look round.
    pub fn set_paused(&mut self, on: bool) {
        self.scene.paused = on;
    }

    /// For tests: where the camera is going. The spot it looks at, then direction, height and distance.
    pub fn pose(&self) -> Vec<f64> {
        let Pose { t, az, el, d } = self.scene.camera.goal;
        [&t[..], &[az, el, d]].concat()
    }
    /// For tests: stands here at once and follows without delay.
    pub fn stand(&mut self, x: f64, y: f64, z: f64, az: f64, el: f64, d: f64) {
        self.scene.camera.at_once = true;
        self.scene.camera.drifts = false;
        self.scene.camera.stand_at(Pose { t: [x, y, z], az, el, d });
    }
}

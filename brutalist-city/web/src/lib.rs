#![cfg(target_arch = "wasm32")]
//! The city on a canvas: gives the scene a graphics device, and passes on what the visitor does. `main.js` is the other half, and
//! `worker.js` calls `build` and `folk` out of the way.

use brutalist_city::env::Weather;
use brutalist_city::path::{self, Place};
use brutalist_city::pose::Pose;
use brutalist_city::render::{Gpu, Quality, Renderer};
use brutalist_city::resolution::Resolution;
use brutalist_city::scene::{FASTEST_FLIGHT, FASTEST_WALK, STOPS, Scene};
use brutalist_city::stretch::Key;
use brutalist_city::{body, builder::Chunk, parcel};
use controls::{Beat, Change, Hands, Pace, Panel, page_hands, page_panel};
use std::fmt::Display;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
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

fn key(far: bool, i: i32) -> Key {
    if far { Key::Far(i) } else { Key::Near(i) }
}

/// Builds a stretch of the city. Takes a while, so better call it in a worker.
#[wasm_bindgen]
pub fn build(far: bool, i: i32) -> Vec<u8> {
    key(far, i).build().pack()
}

/// Models all people. The same goes for this.
#[wasm_bindgen]
pub fn folk() -> Vec<u8> {
    parcel::pack_crowd(&body::crowd())
}

#[wasm_bindgen]
pub struct City {
    scene: Scene,
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    lost: Arc<AtomicBool>,
    hands: Hands,
    /// Which pictures of the screen get a frame, and with how many pixels.
    beat: Beat,
    pace: Pace,
    resolution: Resolution,
    /// How many pixels are drawn at most, and how much detail there is, unless somebody chooses.
    pixels: f64,
    detail: u32,
    /// 0 for little detail, 1 for more, 2 for all, 3 for what suits the device.
    chosen: u32,
    /// The place that the visitor has asked for last.
    stop: Option<usize>,
}

/// How much work goes into a picture.
fn quality(detail: u32) -> Quality {
    match detail {
        0 => Quality::LOW,
        1 => Quality::MEDIUM,
        _ => Quality::HIGH,
    }
}

page_hands!(City, hands);
page_panel!(City);

#[wasm_bindgen]
impl City {
    /// Opens the canvas and paints all textures. `phone`: takes less work. `calm`: nothing moves by itself. Fails if the browser
    /// cannot do what is needed.
    pub async fn open(canvas: web_sys::HtmlCanvasElement, phone: bool, calm: bool) -> Result<City, JsValue> {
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
        let required_limits = Limits::downlevel_defaults().using_resolution(adapter.limits());
        let wanted = DeviceDescriptor { required_limits, ..Default::default() };
        let (device, queue) = adapter.request_device(&wanted).await.map_err(fail)?;
        let lost = Arc::new(AtomicBool::new(false));
        let gone = lost.clone();
        device.set_device_lost_callback(move |why, message| {
            gone.store(true, Ordering::Relaxed);
            error(&format!("the graphics device is gone ({why:?}): {message}"));
        });
        device.on_uncaptured_error(Arc::new(|e: wgpu::Error| error(&e.to_string())));

        // the scene writes colors as the screen wants them
        let formats = surface.get_capabilities(&adapter).formats;
        let plain = formats.into_iter().find(|f| f.remove_srgb_suffix() == *f);
        let mut config =
            surface.get_default_config(&adapter, size[0], size[1]).ok_or_else(|| fail("no canvas format"))?;
        config.format = plain.ok_or_else(|| fail("no plain canvas format"))?;
        config.view_formats = vec![];
        config.alpha_mode = CompositeAlphaMode::Opaque;
        surface.configure(&device, &config);

        // a browser that refuses a shader or runs out of memory goes on without a word unless it is asked
        let kinds = [ErrorFilter::Validation, ErrorFilter::Internal, ErrorFilter::OutOfMemory];
        let watches = kinds.map(|kind| device.push_error_scope(kind));
        let gpu = Gpu { device, queue, timer: None, readable: false };
        let (detail, pixels) = if phone { (0, 0.8e6) } else { (2, 1.6e6) };
        let quality = quality(detail);
        let mut scene = Scene::new(Renderer::new(gpu, config.format, quality, size));
        let answers: Vec<_> = watches.into_iter().rev().map(|w| w.pop()).collect(); // the last one first
        for answer in answers {
            if let Some(e) = answer.await {
                return Err(fail(e));
            }
        }
        if calm {
            scene.calm = true;
            scene.hour_runs = false;
            (scene.speed, scene.wanted_speed, scene.pace) = (0., 0., 0.);
        }
        let resolution = Resolution::new(pixels, quality.pixels);
        // which detail it is has been decided: the pace is only asked for the number of pixels
        let mut pace = Pace::new(2, Some(2));
        pace.open(0.);
        let (hands, beat) = (Hands::new(true), Beat::new(60.));
        let (chosen, stop) = (3, None);
        Ok(City { scene, surface, config, lost, hands, beat, pace, resolution, pixels, detail, chosen, stop })
    }

    /// To be called when the canvas has another size.
    pub fn resize(&mut self, width: u32, height: u32) {
        self.set_canvas(width, height);
        self.resolution.set_window([width, height]);
        self.fit();
    }

    /// Draws as many pixels as the pace says, or as somebody has chosen.
    fn fit(&mut self) {
        self.resolution.scale(self.pace.scale(), self.pace.fixed().is_some());
        self.resolution.fit(&mut self.scene.renderer);
    }

    fn set_canvas(&mut self, width: u32, height: u32) {
        if (self.config.width, self.config.height) != (width, height) {
            (self.config.width, self.config.height) = (width, height);
            self.surface.configure(&self.scene.renderer.gpu.device, &self.config);
        }
    }

    /// The screen shows a picture at `now`, in milliseconds. If a frame is due, returns the milliseconds since the last one.
    /// Draws fewer pixels when they come too slowly, and more when there is time again.
    pub fn due(&mut self, now: f64) -> Option<f64> {
        let ms = self.beat.due(now)?;
        self.pace.aim(self.beat.goal());
        // a longer gap was no slow frame
        if ms < 250. && self.pace.judge(ms, None) != Change::None {
            self.fit();
        }
        Some(f64::from(ms))
    }

    /// Nothing was drawn for a while, or much else was done: that says nothing about how fast it is.
    pub fn rest(&mut self) {
        self.beat.rest();
        self.pace.rest(45);
    }

    /// The first picture took so many milliseconds.
    pub fn begin(&mut self, ms: f32) {
        self.pace.aim(self.beat.goal());
        self.pace.open(ms);
        self.fit();
    }

    /// Does what the visitor has done since the last frame, moves everything on by so many seconds and draws it.
    pub fn frame(&mut self, seconds: f64) {
        let moves = self.hands.next(seconds as f32);
        self.scene.obey(&moves, seconds);
        use CurrentSurfaceTexture::{Suboptimal, Success};
        if let Success(t) | Suboptimal(t) = self.surface.get_current_texture() {
            self.scene.frame(&t.texture.create_view(&Default::default()), seconds);
            self.scene.renderer.gpu.queue.present(t);
        }
    }

    /// Resolves when the graphics card has done all it was given.
    pub fn settled(&self) -> js_sys::Promise {
        js_sys::Promise::new(&mut |done, _| {
            self.scene.renderer.gpu.queue.on_submitted_work_done(move || drop(done.call0(&JsValue::NULL)));
        })
    }

    /// The browser has taken the graphics device away. Nothing is drawn any more.
    pub fn lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }

    /// Stretches of the city that are needed and not there yet, the most urgent first: for each whether it is one of the far
    /// ones, and its number.
    pub fn missing(&self) -> Vec<i32> {
        let pair = |k| match k {
            Key::Near(i) => [0, i],
            Key::Far(i) => [1, i],
        };
        self.scene.missing().flat_map(pair).collect()
    }

    /// Adds a stretch that `build` has made.
    pub fn add(&mut self, far: bool, i: i32, bytes: &[u8]) {
        self.scene.add(key(far, i), Chunk::unpack(bytes));
    }

    /// Adds the people that `folk` has made.
    pub fn add_folk(&mut self, bytes: &[u8]) {
        self.scene.renderer.add_folk(&parcel::unpack_crowd(bytes));
    }

    /// Shows whatever is there at once, without letting it appear bit by bit.
    pub fn show_all(&mut self) {
        self.scene.renderer.show_all();
    }

    #[wasm_bindgen(getter)]
    pub fn hour(&self) -> f64 {
        self.scene.hour
    }

    #[wasm_bindgen(setter)]
    pub fn set_hour(&mut self, hour: f64) {
        self.scene.hour = hour.rem_euclid(24.);
    }

    #[wasm_bindgen(getter)]
    pub fn hour_runs(&self) -> bool {
        self.scene.hour_runs
    }

    #[wasm_bindgen(setter)]
    pub fn set_hour_runs(&mut self, runs: bool) {
        self.scene.hour_runs = runs;
    }

    /// Which weather it is or will be soon.
    #[wasm_bindgen(getter)]
    pub fn weather(&self) -> usize {
        self.scene.climate.kind
    }

    #[wasm_bindgen(getter)]
    pub fn weather_changes(&self) -> bool {
        self.scene.climate.changes
    }

    /// Has this weather at once. It changes by itself later if `changes`.
    pub fn jump_to_weather(&mut self, kind: usize, changes: bool) {
        self.scene.climate.jump(kind.min(Weather::ALL.len() - 1));
        self.scene.climate.changes = changes;
    }

    /// Meters along the avenue.
    #[wasm_bindgen(getter)]
    pub fn along(&self) -> f64 {
        self.scene.z
    }

    #[wasm_bindgen(setter)]
    pub fn set_along(&mut self, z: f64) {
        self.scene.z = z;
    }

    /// The name of the part of the city that the camera is in.
    #[wasm_bindgen(getter)]
    pub fn place(&self) -> String {
        self.scene.place_name().to_owned()
    }

    /// What one hears: rain, snow, wind, how wet the road is, how fast the camera goes, how much of the day it is.
    pub fn heard(&self) -> Vec<f64> {
        let w = &self.scene.climate.now;
        vec![w.rain, w.snow, w.wind, w.wet, self.scene.speed, 1. - self.scene.night()]
    }

    /// Where one hears it: street, canal, hall or garden.
    pub fn heard_at(&self) -> String {
        let place = match path::place(path::chunk(self.scene.z)) {
            Place::Street => "street",
            Place::Canal => "canal",
            Place::Hall => "hall",
            Place::Garden => "garden",
        };
        place.to_owned()
    }

    /// How loud the thunder is that begins now, if there is any.
    pub fn thunder(&mut self) -> Option<f64> {
        self.scene.climate.lightning.thunder.take()
    }

    /// For tests: takes the scene to a line of tools/shots.txt.
    pub fn pose(&mut self, line: &str) {
        let pose = Pose::parse(line).expect("a line of tools/shots.txt");
        self.set_canvas(pose.size[0], pose.size[1]);
        pose.take(&mut self.scene);
    }
}

impl City {
    fn set_detail(&mut self, chosen: u32) {
        if chosen == self.chosen {
            return;
        }
        self.chosen = chosen;
        let quality = quality(if chosen > 2 { self.detail } else { chosen });
        self.scene.set_quality(quality);
        self.resolution.limit(self.pixels, quality.pixels);
        self.pace.rest(45);
        self.fit();
    }

    /// How fast the camera may go at most, in meters a second.
    fn fastest(&self) -> f64 {
        if self.scene.on_foot() { FASTEST_WALK } else { FASTEST_FLIGHT }
    }
}

/// The ids are those of `wallpaper/scene.json`. After `place`, `way` and `quality` much of the street is missing: the page
/// shows it once it is there.
impl Panel for City {
    fn set(&mut self, id: &str, value: f32) {
        let (on, number, value) = (value > 0.5, value.max(0.) as usize, f64::from(value));
        match id {
            "place" if number < STOPS.len() => {
                self.stop = Some(number);
                self.scene.visit(&STOPS[number]);
            }
            "way" if on != self.scene.on_foot() => {
                if on {
                    self.scene.land(None);
                } else {
                    self.scene.take_off();
                }
            }
            "travel" => {
                let pace = value.clamp(0., 1.) * self.fastest();
                if self.scene.on_foot() {
                    self.scene.pace = pace;
                } else {
                    self.scene.wanted_speed = pace;
                }
            }
            "hour" => {
                self.scene.hour_runs = false;
                self.scene.hour = value.rem_euclid(24.);
            }
            "passes" => self.scene.hour_runs = on,
            "weather" if number == 0 => self.scene.climate.let_go(),
            "weather" => {
                self.scene.climate.changes = false;
                self.scene.climate.kind = (number - 1).min(Weather::ALL.len() - 1);
            }
            "quality" => self.set_detail(number as u32),
            "resolution" => {
                if self.pace.fix((value > 0.).then_some(value as f32)) {
                    self.fit();
                }
            }
            "rate" => self.beat.rate = value.max(0.) as f32,
            _ => {}
        }
    }

    fn get(&self, id: &str) -> Option<f32> {
        let scene = &self.scene;
        Some(match id {
            // on the way one soon leaves it behind
            "place" => match self.stop {
                Some(stop) if (scene.z - STOPS[stop].z).abs() < 80. => stop as f32,
                _ => -1.,
            },
            "way" => f32::from(scene.on_foot()),
            "travel" => {
                let pace = if scene.on_foot() { scene.pace } else { scene.wanted_speed };
                (pace / self.fastest()) as f32
            }
            "hour" => scene.hour as f32,
            "passes" => f32::from(scene.hour_runs),
            "weather" if scene.climate.changes => 0.,
            "weather" => scene.climate.kind as f32 + 1.,
            "quality" => self.chosen as f32,
            "resolution" => self.pace.fixed().unwrap_or(0.),
            "rate" => self.beat.rate,
            _ => return None,
        })
    }
}

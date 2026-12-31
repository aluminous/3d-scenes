#![cfg(target_arch = "wasm32")]
//! Windy hill on a canvas: gives the scene a graphics device, and passes on what the visitor does. `page.js` is the other half.
use canvas::{Canvas, Reports};
use controls::{page_panel, Beat, Panel};
use std::fmt::Display;
use std::sync::Arc;
use wasm_bindgen::prelude::*;
use wgpu::*;
use windy_hill::views::VIEWS;
use windy_hill::wallpaper::{hour_of, light};
use windy_hill::{Effort, Gpu, Scene, Steps};

/// Puts the reason for a crash in the browser's console.
#[wasm_bindgen(start)]
fn start() {
    canvas::report_panics();
}

fn fail(e: impl Display) -> JsValue {
    JsError::new(&e.to_string()).into()
}

#[wasm_bindgen]
pub struct Hill {
    scene: Scene,
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    reports: Arc<Reports>,
    /// Which pictures of the screen get a frame.
    beat: Beat,
    /// The hour of the day that somebody has chosen: at night, many have the same light.
    chosen: f64,
    /// The share of the pixels along an edge, 0 for as many as there is time for. The page sees to it.
    resolution: f32,
}

page_panel!(Hill);

#[wasm_bindgen]
impl Hill {
    /// Opens the canvas and makes the world; then call `prepare` until it returns 1. `clouds`: pixels round the painted sky.
    /// `samples`: 1 or 4 to a pixel. `hour`: 0 noon, 1 night, 2 noon again; without one, the hour of
    /// that place.
    pub async fn open(
        canvas: web_sys::HtmlCanvasElement,
        clouds: u32,
        samples: u32,
        place: usize,
        hour: Option<f64>,
    ) -> Result<Hill, JsValue> {
        let size = [canvas.width(), canvas.height()];
        let canvas = Canvas::open(canvas, Limits::downlevel_defaults()).await.map_err(fail)?;
        canvas.configure();
        let Canvas { surface, config, device, queue, reports, .. } = canvas;

        let fine = clouds > 4096;
        let starlings = if fine { 8192 } else { 4096 };
        let effort = Effort { panorama: clouds, tiles: 120., blades: 0.8, samples, fine, starlings, extras: true };
        let gpu = Gpu { device, queue, brief: canvas::brief(), timer: None };
        let scene = Scene::new(gpu, config.format, effort, size, place.min(VIEWS.len() - 1), hour);
        Ok(Hill { scene, surface, config, reports, beat: Beat::new(60.), chosen: 0., resolution: 0. })
    }

    /// Paints a little of the first clouds. Returns how much of them is there, from 0 to 1.
    pub fn prepare(&mut self) -> f64 {
        self.scene.prepare()
    }

    /// Resolves when the graphics card has done all it was given.
    pub fn settled(&self) -> js_sys::Promise {
        js_sys::Promise::new(&mut |done, _| {
            self.scene.gpu.queue.on_submitted_work_done(move || drop(done.call0(&JsValue::NULL)));
        })
    }

    /// The browser has taken the graphics device away. Nothing is drawn any more.
    pub fn lost(&self) -> bool {
        self.reports.lost()
    }

    /// To be called after the canvas has changed its size.
    pub fn resize(&mut self, width: u32, height: u32) {
        (self.config.width, self.config.height) = (width, height);
        self.surface.configure(&self.scene.gpu.device, &self.config);
        self.scene.resize([width, height]);
    }

    /// The screen shows a picture at `now`, in milliseconds. If a frame is due, returns the milliseconds since the last one.
    pub fn due(&mut self, now: f64) -> Option<f32> {
        self.beat.due(now)
    }

    /// The page was out of sight.
    pub fn rest(&mut self) {
        self.beat.rest();
    }

    /// Lets time pass.
    pub fn step(&mut self, seconds: f64) {
        self.scene.step(seconds);
    }

    pub fn draw(&mut self) {
        use CurrentSurfaceTexture::{Suboptimal, Success};
        if let Success(t) | Suboptimal(t) = self.surface.get_current_texture() {
            self.scene.draw(&t.texture.create_view(&Default::default()));
            self.scene.gpu.queue.present(t);
        }
    }

    /// `tiles`: how many pieces of cloud to paint in a second. `blades`: the share of the grass to draw.
    pub fn effort(&mut self, tiles: f64, blades: f64) {
        self.scene.set_effort(Effort { tiles, blades, ..self.scene.effort() });
    }

    pub fn go(&mut self, place: usize) {
        self.scene.go(place);
    }

    #[wasm_bindgen(setter)]
    pub fn set_wind(&mut self, wind: f64) {
        self.scene.air.wind = wind;
    }

    #[wasm_bindgen(setter)]
    pub fn set_layer(&mut self, layer: u32) {
        self.scene.layer = layer;
    }

    #[wasm_bindgen(getter)]
    pub fn moves(&self) -> bool {
        self.scene.air.moves
    }

    #[wasm_bindgen(setter)]
    pub fn set_moves(&mut self, moves: bool) {
        self.scene.air.moves = moves;
    }

    /// Whether the camera sways a little.
    #[wasm_bindgen(setter)]
    pub fn set_sways(&mut self, sways: bool) {
        self.scene.air.sways = sways;
    }

    /// Whether the visitor goes on to the next place by itself. That ends when they walk.
    #[wasm_bindgen(getter)]
    pub fn tour(&self) -> bool {
        self.scene.visit.tour
    }

    #[wasm_bindgen(setter)]
    pub fn set_tour(&mut self, tour: bool) {
        self.scene.visit.tour = tour;
    }

    /// How strong the wind is where the visitor stands, 0 to 1.
    pub fn gust(&self) -> f64 {
        self.scene.gust()
    }

    /// Sends a gust over the hill, to the right and ahead as the visitor looks, with a strength from 0 to 1.
    pub fn blow(&mut self, right: f64, ahead: f64, strength: f64) {
        self.scene.blow([right, ahead], strength);
    }

    /// Which way the visitor walks or flies: ahead, to the right and up, from -1 to 1.
    pub fn walk(&mut self, ahead: f64, right: f64, rise: f64, run: bool) {
        self.scene.visit.steps = Steps { ahead, right, rise, run };
    }

    /// The view is dragged, by parts of the canvas's height.
    pub fn drag(&mut self, right: f64, down: f64) {
        self.scene.drag([right, down]);
    }

    pub fn zoom(&mut self, by: f64) {
        self.scene.visit.magnify(by);
    }

    /// The pointer is here, from 0 to 1 from the upper left.
    pub fn point(&mut self, x: f64, y: f64) {
        self.scene.pointer = Some([x, y]);
    }

    /// The pointer has left.
    pub fn unpoint(&mut self) {
        self.scene.pointer = None;
    }

    /// For tests: seconds since the beginning, and how far the wind has travelled and the sky has turned.
    pub fn at(&mut self, time: f64, travelled: f64, turned: f64) {
        let air = &mut self.scene.air;
        (air.time, air.travelled, air.turned) = (time, travelled, turned);
    }

    /// For tests: turns the head and zooms at once.
    pub fn pose(&mut self, yaw: f64, pitch: f64, zoom: f64) {
        let v = &mut self.scene.visit;
        (v.turned, v.turn_to) = ([yaw, pitch], [yaw, pitch]);
        (v.zoom, v.zoom_to) = (zoom, zoom);
    }
}

/// The ids are those of `wallpaper/scene.json`.
impl Panel for Hill {
    fn set(&mut self, id: &str, value: f32) {
        let (on, number) = (value > 0.5, value.max(0.) as usize);
        match id {
            "place" => {
                self.scene.visit.tour = false;
                self.scene.go(number.min(VIEWS.len() - 1));
            }
            "tour" => {
                if on && !self.scene.visit.tour {
                    self.scene.go((self.scene.visit.view + 1) % VIEWS.len());
                }
                self.scene.visit.tour = on;
            }
            "hour" => {
                self.chosen = f64::from(value).rem_euclid(24.);
                self.scene.pick_hour(light(self.chosen));
            }
            "wind" => self.scene.air.wind = f64::from(value),
            "still" => self.scene.air.moves = !on,
            "lines" => self.scene.layer = number as u32,
            "rate" => self.beat.rate = value.max(0.),
            "resolution" => self.resolution = value.max(0.),
            _ => {}
        }
    }

    fn get(&self, id: &str) -> Option<f32> {
        let scene = &self.scene;
        Some(match id {
            "place" => scene.visit.view as f32,
            "tour" => f32::from(scene.visit.tour),
            "hour" => {
                let now = scene.air.hour_to();
                // every place has an hour of its own, until somebody chooses one
                let same =
                    (light(self.chosen) - now).rem_euclid(2.).min((now - light(self.chosen)).rem_euclid(2.)) < 1e-6;
                (if same { self.chosen } else { hour_of(now) }) as f32
            }
            "wind" => scene.air.wind as f32,
            "still" => f32::from(!scene.air.moves),
            "lines" => scene.layer as f32,
            "rate" => self.beat.rate,
            "resolution" => self.resolution,
            _ => return None,
        })
    }
}

#![cfg(target_arch = "wasm32")]
//! Rolling dunes on a canvas: gives the scene a graphics device, and passes on what the visitor does. `page.js` is the other half.
use rolling_dunes::camera::Camera;
use rolling_dunes::film::{Film, Moves};
use rolling_dunes::places::PLACES;
use rolling_dunes::{Effort, Gpu, Now, Scene};
use std::fmt::Display;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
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

#[wasm_bindgen]
pub struct Dunes {
    scene: Scene,
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    lost: Arc<AtomicBool>,
    /// The first complaint of the graphics driver.
    wrong: Arc<OnceLock<String>>,
    now: Now,
    camera: Camera,
    film: Film,
}

#[wasm_bindgen]
impl Dunes {
    /// `fine`: how large a square of ground may be, against how far away it is.
    pub async fn open(canvas: web_sys::HtmlCanvasElement, fine: f32, place: usize) -> Result<Dunes, JsValue> {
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
        let lost = Arc::new(AtomicBool::new(false));
        let gone = lost.clone();
        device.set_device_lost_callback(move |why, message| {
            gone.store(true, Ordering::Relaxed);
            error(&format!("the graphics device is gone ({why:?}): {message}"));
        });
        let wrong = Arc::new(OnceLock::new());
        let first = wrong.clone();
        device.on_uncaptured_error(Arc::new(move |e: wgpu::Error| {
            error(&e.to_string());
            first.get_or_init(|| e.to_string());
        }));

        // the scene writes colors as the screen wants them
        let formats = surface.get_capabilities(&adapter).formats;
        let plain = formats.into_iter().find(|f| f.remove_srgb_suffix() == *f);
        let mut config =
            surface.get_default_config(&adapter, size[0], size[1]).ok_or_else(|| fail("no canvas format"))?;
        config.format = plain.ok_or_else(|| fail("no plain canvas format"))?;
        config.view_formats = vec![];
        config.alpha_mode = CompositeAlphaMode::Opaque;
        surface.configure(&device, &config);

        let gpu = Gpu { device, queue, timer: None };
        let place = place.min(PLACES.len() - 1);
        let scene = Scene::new(gpu, config.format, Effort { fine, samples: 4, upscale: 1., turn: 0. }, size, place);
        let camera = Camera::new(scene.as_it_is(), scene.land(), size.map(|n| n as f32));
        let now = Now {
            dt: 0.,
            hour: PLACES[place].hour,
            wind: 0.5,
            dust: 0.25,
            photo: 1.,
            aside: 0.,
            lean: [0.; 2],
            stand: None,
            // the furrow of a finger does not look like one yet
            touch: None,
            light: 1.,
        };
        Ok(Dunes { scene, surface, config, lost, wrong, now, camera, film: Film::default() })
    }

    /// Resolves when the graphics card has done all it was given.
    pub fn settled(&self) -> js_sys::Promise {
        js_sys::Promise::new(&mut |done, _| {
            self.scene.gpu.queue.on_submitted_work_done(move || drop(done.call0(&JsValue::NULL)));
        })
    }

    /// The browser has taken the graphics device away. Nothing is drawn any more.
    pub fn lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }

    /// What the graphics driver complained about first, if it did.
    pub fn wrong(&self) -> Option<String> {
        self.wrong.get().cloned()
    }

    /// To be called after the canvas has changed its size.
    pub fn resize(&mut self, width: u32, height: u32) {
        (self.config.width, self.config.height) = (width, height);
        self.surface.configure(&self.scene.gpu.device, &self.config);
        self.scene.resize([width, height]);
        self.camera.resize([width as f32, height as f32]);
    }

    /// How many times larger each way the canvas is than the land is drawn: GSR 2 makes the rest. 1: just as large.
    pub fn upscale(&mut self, by: f32) {
        self.scene.set_upscale(by);
    }

    /// Draws the scene `seconds` after the last time.
    pub fn draw(&mut self, seconds: f32) {
        use CurrentSurfaceTexture::{Suboptimal, Success};
        self.now.dt = seconds;
        if self.scene.work(seconds) {
            self.arrive();
        }
        self.run(seconds);
        self.now.stand = Some(self.camera.step(self.scene.land(), seconds));
        if let Success(t) | Suboptimal(t) = self.surface.get_current_texture() {
            self.scene.frame(&t.texture.create_view(&Default::default()), &self.now);
            self.scene.gpu.queue.present(t);
        }
    }

    /// How the camera moves by itself: 0 not at all, 1 through this place, 2 through one place after the other. A finger on the
    /// picture stops it.
    pub fn film(&mut self, moves: u32) {
        self.film.start([Moves::Not, Moves::Here, Moves::Tour][moves.min(2) as usize]);
        self.now.light = 1.;
        if moves > 0 {
            self.lead(0.);
        }
    }

    /// Whether it does.
    pub fn filming(&self) -> bool {
        self.film.moves != Moves::Not
    }

    /// Where we are, or will be as soon as the land there is made.
    pub fn place(&self) -> usize {
        self.scene.wanted()
    }

    /// Makes a new land from a number, and shows it from above meanwhile. 0: the one from the beginning.
    pub fn make(&mut self, seed: u32) {
        self.scene.make(seed, true);
        if self.scene.making().is_none() {
            self.arrive();
        }
    }

    /// How much of the land that we wait for is made, 0 to 1. Nothing: we are there.
    pub fn making(&self) -> Option<f32> {
        self.scene.making()
    }

    pub fn places() -> Vec<String> {
        PLACES.iter().map(|p| p.name.to_owned()).collect()
    }

    /// The hours that suit the places best.
    pub fn hours() -> Vec<f32> {
        PLACES.iter().map(|p| p.hour).collect()
    }

    /// To the viewpoint of a place. `glide`: whether to go back there bit by bit if we are at this place already. Whoever flies
    /// goes on to the next flight then.
    pub fn go(&mut self, place: usize, glide: bool) {
        let place = place.min(PLACES.len() - 1);
        if place == self.scene.wanted() && (self.scene.skip() || glide) {
            self.film.enter();
            if !self.filming() {
                self.camera.go_back();
            }
            return;
        }
        self.scene.visit(place);
        if self.scene.making().is_none() {
            self.arrive();
        }
    }

    /// From 0 to 24.
    #[wasm_bindgen(setter)]
    pub fn set_hour(&mut self, hour: f32) {
        self.now.hour = hour.rem_euclid(24.);
    }

    #[wasm_bindgen(setter)]
    pub fn set_wind(&mut self, wind: f32) {
        self.now.wind = wind;
    }

    #[wasm_bindgen(setter)]
    pub fn set_dust(&mut self, dust: f32) {
        self.now.dust = dust;
    }

    /// 1: as a photo shows it, 0: colors as they are.
    #[wasm_bindgen(setter)]
    pub fn set_photo(&mut self, photo: f32) {
        self.now.photo = photo;
    }

    // Drags are given in parts of the longer side of the canvas, right and down, points of it from 0 to 1 from the upper left.

    /// One finger goes on: we look round.
    pub fn turn(&mut self, x: f32, y: f32) {
        self.camera.turn(x, y);
    }

    /// Two fingers come down round this point, or the wheel turns there.
    pub fn grab(&mut self, x: f32, y: f32) {
        self.camera.grab(self.scene.land(), [x, y]);
    }

    /// They go on together: we move over the land.
    pub fn pull(&mut self, x: f32, y: f32) {
        self.camera.pull(self.scene.land(), x, y);
    }

    /// They go apart: we come this many times closer to what they hold.
    pub fn close_in(&mut self, by: f32) {
        self.camera.close_in(self.scene.land(), by);
    }

    /// Goes ahead, to the right and up, -1 to 1 each, for so many seconds.
    pub fn walk(&mut self, ahead: f32, right: f32, up: f32, seconds: f32) {
        self.camera.walk(self.scene.land(), ahead, right, up, seconds);
    }

    /// The fingers are gone. `glide`: whether what they did goes on for a moment.
    pub fn let_go(&mut self, glide: bool) {
        self.camera.let_go(glide);
    }

    /// Where we are, in meters to the east and north of the viewpoint and above the ground, and which way we look, in
    /// degrees. For tests.
    pub fn stand(&self) -> Vec<f32> {
        self.now.stand.map_or(vec![], |(s, _)| vec![s.at[0], s.at[1], s.up, s.to, s.pitch])
    }
}

impl Dunes {
    fn size(&self) -> [f32; 2] {
        self.scene.size().map(|n| n as f32)
    }

    /// We stand somewhere else now.
    fn arrive(&mut self) {
        self.camera = Camera::new(self.scene.as_it_is(), self.scene.land(), self.size());
        self.film.enter();
        if self.filming() {
            self.lead(0.);
        }
    }

    /// Lets the film run, if one does and nobody has taken over.
    fn run(&mut self, dt: f32) {
        if self.film.moves == Moves::Not || self.making().is_some() {
            return;
        }
        if !self.camera.led() {
            self.film(0);
            return;
        }
        if self.film.step(self.scene.place(), dt) {
            self.go((self.scene.place() + 1) % PLACES.len(), false);
        }
        self.lead(dt);
        self.now.light = self.film.light(self.scene.place());
    }

    fn lead(&mut self, dt: f32) {
        let place = self.scene.place();
        self.camera.lead(self.scene.land(), self.film.stand(self.scene.as_it_is(), place, self.size()), dt);
    }
}

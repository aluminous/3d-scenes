#![cfg(target_arch = "wasm32")]
//! Rolling dunes on a canvas: gives the scene a graphics device, and passes on what the visitor does. `page.js` is the other half.
use controls::{page_hands, Beat, Hands, Pace};
use rolling_dunes::camera::Camera;
use rolling_dunes::film::{Film, Ride, Shot};
use rolling_dunes::make::{Origin, Sand};
use rolling_dunes::places::PLACES;
use rolling_dunes::resolution::Resolution;
use rolling_dunes::{Effort, Gpu, Now, Scene, PAUSE};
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

/// Frames after a break or something else that takes time: they say nothing about how fast it is.
const REST: u32 = 45;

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
    hands: Hands,
    /// Somebody has tapped the picture.
    tapped: bool,
    /// Nothing moves on by itself after a hand has let go of it.
    calm: bool,
    /// Which pictures of the screen get a frame, and with how many pixels: `pace` finds out for how many there is time.
    beat: Beat,
    pace: Pace,
    resolution: Resolution,
    /// How many pixels there are has changed since the last frame. A canvas is empty after that, so it waits for the next one.
    other: bool,
}

page_hands!(Dunes, hands);

#[wasm_bindgen]
impl Dunes {
    /// `fine`: how large a square of ground may be, against how far away it is. `calm`: for visitors who like less motion.
    pub async fn open(
        canvas: web_sys::HtmlCanvasElement,
        fine: f32,
        place: usize,
        calm: bool,
    ) -> Result<Dunes, JsValue> {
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
        let (hands, beat, resolution) = (Hands::new(true), Beat::new(60.), Resolution::new(1., false));
        // there is only one kind of picture: the pace is asked for nothing but the number of pixels
        let mut pace = Pace::new(2, Some(2));
        pace.open(0.);
        let film = Film::default();
        Ok(Dunes {
            scene,
            surface,
            config,
            lost,
            wrong,
            now,
            camera,
            film,
            hands,
            tapped: false,
            calm,
            beat,
            pace,
            resolution,
            other: false,
        })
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

    /// The canvas is so large, in pixels of the screen, and gets `most` of them at most along an edge.
    pub fn resize(&mut self, width: u32, height: u32, most: f32) {
        self.resolution.limit([width, height], most);
        self.pace.rest(REST);
        self.other = true;
    }

    /// What the land is drawn at, and the picture that is made of that, in pixels.
    pub fn drawn(&self) -> Vec<u32> {
        [self.scene.drawn(), self.scene.size()].concat()
    }

    /// The frames that are wanted in a second, 0 for as many as the screen shows.
    pub fn set_rate(&mut self, fps: f32) {
        self.beat.rate = fps.max(0.);
    }

    /// The share of the canvas to draw at, along an edge, or 0 for as much as there is time for.
    pub fn set_resolution(&mut self, share: f32) {
        self.pace.fix((share > 0.).then_some(share));
        self.keep_pace();
    }

    /// Whether GSR 2 makes the picture larger than the land is drawn.
    pub fn upscale(&mut self, on: bool) {
        self.other |= self.resolution.upscale(on);
        self.pace.rest(REST);
    }

    /// The first picture, with all the pixels it may have, took so many milliseconds.
    pub fn begin(&mut self, ms: f32) {
        self.pace.aim(self.beat.goal());
        self.pace.open(ms);
        self.keep_pace();
        self.other = true;
    }

    /// The screen shows a picture at `now`, in milliseconds. If a frame is due, returns the milliseconds since the last one.
    /// Draws fewer pixels when they come too slowly, and more when there is time again.
    pub fn due(&mut self, now: f64) -> Option<f32> {
        let ms = self.beat.due(now)?;
        self.pace.aim(self.beat.goal());
        if self.making().is_some() {
            // that takes much of the time
            self.pace.rest(REST);
        }
        // a longer gap was no slow frame
        if ms < 400. {
            self.pace.judge(ms, None);
            self.keep_pace();
        }
        Some(ms)
    }

    /// Nothing was drawn for a while: that says nothing about how fast it is.
    pub fn rest(&mut self) {
        self.beat.rest();
        self.pace.rest(REST);
    }

    /// Everything stands still, or goes on. One can still look and walk around.
    pub fn pause(&mut self) -> bool {
        self.hands.pause = !self.hands.pause;
        self.hands.pause
    }

    /// Whether somebody has tapped the picture since the last call.
    pub fn tapped(&mut self) -> bool {
        std::mem::take(&mut self.tapped)
    }

    /// Does what a hand has done, and draws the scene `seconds` after the last time.
    pub fn draw(&mut self, seconds: f32) {
        use CurrentSurfaceTexture::{Suboptimal, Success};
        if self.scene.work(seconds) {
            self.arrive();
        }
        if std::mem::take(&mut self.other) {
            self.fit();
        }
        let moves = self.hands.next(seconds);
        self.tapped |= moves.tap[2] == 1.;
        self.scene.obey(&moves, &mut self.camera, seconds, !self.calm);
        self.now.dt = if moves.pause > 0 { PAUSE } else { seconds };
        self.run(self.now.dt);
        self.now.stand = Some(self.camera.step(self.scene.land(), seconds));
        if let Success(t) | Suboptimal(t) = self.surface.get_current_texture() {
            self.scene.frame(&t.texture.create_view(&Default::default()), &self.now);
            self.scene.gpu.queue.present(t);
        }
    }

    /// How the camera moves by itself: 0 not at all, 1 through this place, 2 through one place after the other. A hand that
    /// moves the view stops it.
    pub fn film(&mut self, ride: u32) {
        self.film.start([Ride::Not, Ride::Here, Ride::Tour][ride.min(2) as usize], true);
        self.now.light = 1.;
        if ride > 0 {
            self.lead(0.);
        }
    }

    /// Whether it does.
    pub fn filming(&self) -> bool {
        self.film.ride != Ride::Not
    }

    /// Where we are, or will be as soon as the land there is made.
    pub fn place(&self) -> usize {
        self.scene.wanted()
    }

    /// Makes a new land from a number, and shows it from above meanwhile. 0: the one from the beginning.
    /// `sand`: 0 so much that nothing else is to be seen, 1 and 2 less of it.
    pub fn make(&mut self, seed: u32, sand: usize) {
        self.scene.make(Origin { seed, sand: Sand::ALL[sand.min(2)] }, true);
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
        self.pace.rest(REST);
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

    /// As many pixels from now on as there is time for, or as somebody chose.
    fn keep_pace(&mut self) {
        self.other |= self.resolution.scale(self.pace.scale(), self.pace.fixed().is_some());
    }

    /// Has it drawn as large as there is time for.
    fn fit(&mut self) {
        self.resolution.fit(&mut self.scene);
        let [width, height] = self.scene.size();
        if [self.config.width, self.config.height] != [width, height] {
            // this sets the size of the canvas, too
            (self.config.width, self.config.height) = (width, height);
            self.surface.configure(&self.scene.gpu.device, &self.config);
        }
        self.camera.resize(self.size());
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
        if self.film.ride == Ride::Not || self.making().is_some() {
            return;
        }
        if !self.camera.led() {
            self.film(0);
            return;
        }
        if self.lead(dt) {
            self.go((self.scene.place() + 1) % PLACES.len(), false);
        }
    }

    /// Whether it is time to go on to the next place.
    fn lead(&mut self, dt: f32) -> bool {
        let (place, size) = (self.scene.place(), self.size());
        let shot = self.film.go_on(place, self.scene.as_it_is(), self.scene.land(), size, dt);
        self.camera.lead(self.scene.land(), shot, dt);
        self.now.light = self.film.light();
        matches!(shot, Shot::Over)
    }
}

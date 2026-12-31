#![cfg(target_arch = "wasm32")]
//! Rolling dunes on a canvas: gives the scene a graphics device, and passes on what the visitor does. `page.js` is the other half.
use controls::{page_hands, page_panel, Beat, Hands, Pace, Panel};
use rolling_dunes::camera::Camera;
use rolling_dunes::film::{self, Film, Ride, Shot};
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

/// The hour by the clock of whoever looks.
fn clock() -> f32 {
    let now = js_sys::Date::new_0();
    now.get_hours() as f32 + now.get_minutes() as f32 / 60. + now.get_seconds() as f32 / 3600.
}

/// One left to chance that is worth seeing at a place.
fn lucky(place: usize) -> f32 {
    rolling_dunes::lucky(Some(place), js_sys::Math::random() as f32)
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
    /// What was asked for. What is shown follows a little behind.
    asked: Asked,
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
    /// Pictures have been shown. Before that nothing has to come bit by bit.
    begun: bool,
    /// We have come to a place, and not only begun to load it.
    there: bool,
}

/// Where the hour comes from.
#[derive(Clone, Copy, PartialEq)]
enum Day {
    /// The clock of whoever looks.
    Real,
    /// Somebody has chosen it, or the place has.
    Fixed,
    /// The day passes in two minutes.
    Fast,
    /// It is left to chance, once for each place.
    Random,
}

/// How the controls stand.
struct Asked {
    hour: f32,
    wind: f32,
    dust: f32,
    photo: f32,
    day: Day,
    /// The number of the land, 0 is the one that the scene came with; and how much sand lies there: 0 hides all ground.
    seed: u32,
    sand: usize,
    /// One of these two has changed, and the land is not made yet.
    land: bool,
    /// The share of the canvas to draw at.
    share: f32,
    gsr2: bool,
}

page_hands!(Dunes, hands);
page_panel!(Dunes);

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
        let scene = Scene::new(
            gpu,
            config.format,
            Effort { fine, samples: 4, upscale: 1., metalfx: false, turn: 0. },
            size,
            place,
        );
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
        let asked = Asked {
            hour: now.hour,
            wind: now.wind,
            dust: now.dust,
            photo: now.photo,
            day: Day::Fixed,
            seed: 0,
            sand: 0,
            land: false,
            share: 0.,
            gsr2: false,
        };
        Ok(Dunes {
            scene,
            surface,
            config,
            lost,
            wrong,
            now,
            asked,
            camera,
            film,
            hands,
            tapped: false,
            calm,
            beat,
            pace,
            resolution,
            other: false,
            begun: false,
            there: false,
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

    /// The first picture, with all the pixels it may have, took so many milliseconds.
    pub fn begin(&mut self, ms: f32) {
        self.pace.aim(self.beat.goal());
        self.pace.open(ms);
        self.keep_pace();
        self.begun = true;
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
        if std::mem::take(&mut self.asked.land) {
            self.make();
        }
        // before the first picture nobody knew at which hour it would be
        if self.scene.work(seconds) | !std::mem::replace(&mut self.there, true) {
            self.arrive();
        }
        if std::mem::take(&mut self.other) {
            self.fit();
        }
        let moves = self.hands.next(seconds);
        self.tapped |= moves.tap[2] == 1.;
        self.scene.obey(&moves, &mut self.camera, seconds, !self.calm);
        self.now.dt = if moves.pause > 0 { PAUSE } else { seconds };
        self.follow(seconds, moves.pause > 0);
        self.run(self.now.dt);
        self.now.stand = Some(self.camera.step(self.scene.land(), seconds));
        if let Success(t) | Suboptimal(t) = self.surface.get_current_texture() {
            self.scene.frame(&t.texture.create_view(&Default::default()), &self.now);
            self.scene.gpu.queue.present(t);
        }
    }

    /// Where we are, in meters to the east and north of the viewpoint and above the ground, and which way we look, in
    /// degrees. For tests.
    pub fn stand(&self) -> Vec<f32> {
        self.now.stand.map_or(vec![], |(s, _)| vec![s.at[0], s.at[1], s.up, s.to, s.pitch])
    }
}

/// The ids are those of `wallpaper/scene.json`.
impl Panel for Dunes {
    fn set(&mut self, id: &str, value: f32) {
        if !value.is_finite() {
            return;
        }
        let a = &mut self.asked;
        match id {
            "place" => self.go(value as usize, !self.calm),
            "hour" => (a.hour, a.day) = (value.rem_euclid(24.), Day::Fixed),
            "day" => {
                a.day = [Day::Real, Day::Fixed, Day::Fast, Day::Random][(value as usize).min(3)];
                if a.day == Day::Random {
                    a.hour = lucky(self.scene.wanted());
                }
            }
            "wind" => a.wind = value.clamp(0., 1.),
            "dust" => a.dust = value.clamp(0., 1.),
            // 1: as a photo shows it, 0: colors as they are
            "look" => a.photo = if value < 0.5 { 1. } else { 0. },
            "camera" => self.film(value as u32),
            "land" => (a.land, a.seed) = (a.land || a.seed != value as u32, value as u32),
            "sand" => {
                let sand = (value as usize).min(2);
                (a.land, a.sand) = (a.land || a.sand != sand, sand);
            }
            "resolution" => {
                a.share = value;
                self.pace.fix((value > 0.).then_some(value));
                self.keep_pace();
            }
            "gsr2" => {
                a.gsr2 = value > 0.5;
                self.other |= self.resolution.upscale(value > 0.5);
                self.pace.rest(REST);
            }
            "rate" => self.beat.rate = value.max(0.),
            _ => {}
        }
    }

    fn act(&mut self, id: &str, luck: f32) {
        match id {
            "generate" => self.set("land", 1. + (luck * 9999.).floor().min(9998.)),
            "first" => self.set("land", 0.),
            _ => {}
        }
    }

    fn get(&self, id: &str) -> Option<f32> {
        let a = &self.asked;
        Some(match id {
            "place" => self.scene.wanted() as f32,
            "hour" => a.hour,
            "day" => a.day as u32 as f32,
            "wind" => a.wind,
            "dust" => a.dust,
            "look" => 1. - a.photo,
            "camera" => match self.film.ride {
                Ride::Not => 0.,
                Ride::Here => 1.,
                Ride::Tour => 2.,
            },
            "land" => a.seed as f32,
            "sand" => a.sand as f32,
            "generate" => 1.,
            "first" => (a.seed != 0) as u32 as f32,
            "resolution" => a.share,
            "gsr2" => a.gsr2 as u32 as f32,
            "rate" => self.beat.rate,
            _ => return None,
        })
    }

    fn news(&self) -> Option<String> {
        let done = (self.making()? * 100.).floor();
        let what = if self.asked.seed > 0 {
            format!("shapes land {}", self.asked.seed)
        } else {
            "blows the ground bare".into()
        };
        Some(format!("The wind {what}: {done}\u{a0}%"))
    }
}

impl Dunes {
    /// How the camera moves by itself: 0 not at all, 1 through this place, 2 through one place after the other. A hand that
    /// moves the view stops it.
    fn film(&mut self, ride: u32) {
        self.film.start([Ride::Not, Ride::Here, Ride::Tour][ride.min(2) as usize], true);
        self.now.light = 1.;
        if ride > 0 {
            self.lead(0.);
        }
    }

    /// Whether it does.
    fn filming(&self) -> bool {
        self.film.ride != Ride::Not
    }

    /// Makes the land that is asked for, and shows it from above meanwhile.
    fn make(&mut self) {
        self.scene.make(Origin { seed: self.asked.seed, sand: Sand::ALL[self.asked.sand] }, true);
        if self.scene.making().is_none() {
            self.arrive();
        }
    }

    /// How much of the land that we wait for is made, 0 to 1. Nothing: we are there.
    fn making(&self) -> Option<f32> {
        self.scene.making()
    }

    /// To the viewpoint of a place. `glide`: whether to go back there bit by bit if we are at this place already. Whoever flies
    /// goes on to the next flight then.
    fn go(&mut self, place: usize, glide: bool) {
        let place = place.min(PLACES.len() - 1);
        if place == self.scene.wanted() && (self.scene.skip() || glide) {
            self.film.enter();
            if self.filming() {
                return;
            }
            // at another hour than before that may be somewhere else
            if self.scene.look(self.asked.hour) {
                self.arrive();
            } else {
                self.camera.go_back();
            }
            return;
        }
        let elsewhere = self.scene.visit(place);
        match self.asked.day {
            // the hour that suits it best
            Day::Fixed => self.asked.hour = PLACES[place].hour,
            Day::Random => self.asked.hour = lucky(place),
            Day::Real | Day::Fast => {}
        }
        self.pace.rest(REST);
        if elsewhere || self.scene.making().is_none() {
            self.arrive();
        }
    }

    /// Brings what is shown closer to what is asked for.
    fn follow(&mut self, dt: f32, still: bool) {
        let a = &mut self.asked;
        match a.day {
            Day::Real => a.hour = clock(),
            Day::Fast if !still => a.hour = (a.hour + dt * 0.2) % 24.,
            _ => {}
        }
        let share = |rate: f32| if self.begun { 1. - (-dt * rate).exp() } else { 1. };
        // the short way round the clock
        let way = (a.hour - self.now.hour + 36.) % 24. - 12.;
        self.now.hour = (self.now.hour + way * share(3.)).rem_euclid(24.);
        for (is, to) in [(&mut self.now.wind, a.wind), (&mut self.now.dust, a.dust), (&mut self.now.photo, a.photo)] {
            *is += (to - *is) * share(2.);
        }
    }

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

    /// We stand somewhere else now, and see the place in its best light. Wide shots of a film find that on their own.
    fn arrive(&mut self) {
        if !self.filming() || !film::flown(self.scene.place()) {
            self.scene.look(self.asked.hour);
        }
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
        // the light that it will have soon, if somebody has just asked for another hour
        let hour = self.asked.hour;
        let shot = self.film.go_on(place, self.scene.as_it_is(), self.scene.land(), hour, size, dt);
        self.camera.lead(self.scene.land(), shot, dt);
        self.now.light = self.film.light();
        matches!(shot, Shot::Over)
    }
}

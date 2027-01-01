#![cfg(target_arch = "wasm32")]
//! Poolrooms on a canvas: gives the scene a graphics device, and passes on what the visitor does. `page.js` is the other half.
use canvas::{Canvas, Reports};
use controls::{guess, page_hands, page_panel, Beat, Change, Hands, Pace, Panel};
use poolrooms::bake::Care;
use poolrooms::gpu::Gpu;
use poolrooms::maze::LANDMARKS;
use poolrooms::scene::QUALITIES;
use poolrooms::stage::{Light, Now, Show, Stage, Stand};
use std::fmt::Display;
use std::sync::Arc;
use wasm_bindgen::prelude::*;
use wgpu::*;

/// Puts the reason for a crash in the browser's console.
#[wasm_bindgen(start)]
fn start() {
    canvas::report_panics();
}

/// Frames after a break or something else that takes time: they say nothing about how fast it is.
const REST: u32 = 45;

fn fail(e: impl Display) -> JsValue {
    JsError::new(&e.to_string()).into()
}

#[wasm_bindgen]
pub struct Pool {
    stage: Stage,
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    reports: Arc<Reports>,
    hands: Hands,
    /// Somebody has tapped the picture.
    tapped: bool,
    /// Which pictures of the screen get a frame, and with how many pixels: `pace` finds out for how many there is time.
    beat: Beat,
    pace: Pace,
    /// The canvas in pixels of the screen, and the share of them, along an edge, that is sharp enough.
    window: [u32; 2],
    most: f32,
    /// How many pixels there are has changed since the last frame. A canvas is empty after that, so it waits for the next one.
    other: bool,
}

page_hands!(Pool, hands);
page_panel!(Pool);

#[wasm_bindgen]
impl Pool {
    /// Opens the canvas; then call `load` until it returns 1. `quality`: 0 to 2, or -1 for what suits the `card`, which may be
    /// `small`, in a phone. `rough`: with little care for the light, for tests that have no time to wait for it. `at`: what
    /// `stand` returned, to go back there, or nothing.
    pub async fn open(
        canvas: web_sys::HtmlCanvasElement,
        card: String,
        small: bool,
        quality: i32,
        rough: bool,
        at: Vec<f64>,
    ) -> Result<Pool, JsValue> {
        let window = [canvas.width(), canvas.height()];
        let canvas = Canvas::open(canvas, Limits::downlevel_defaults()).await.map_err(fail)?;
        canvas.configure();
        let Canvas { surface, config, device, queue, reports, .. } = canvas;
        let gpu = Gpu { device, queue, brief: canvas::brief(), timer: None };
        let quality = usize::try_from(quality).unwrap_or_else(|_| guess(&card, small)).min(QUALITIES.len() - 1);
        let mut effort = QUALITIES[quality];
        if rough {
            effort.care = Care { side: 64, spacing: 6., rays: 8, spread: 2 };
            effort.pace /= 4.;
        }
        let mut stage = Stage::new(gpu, config.format, effort, window, 0, Light::Any, Show::Stroll);
        if let Some(stand) = Stand::read(&at) {
            stage.begin(stand);
        }
        // where there is not enough time walls no longer mirror the room; the other two cannot do that at all
        let pace = Pace::new(quality, (quality < 2).then_some(quality));
        let (hands, beat) = (Hands::new(true), Beat::new(60.));
        Ok(Pool { stage, surface, config, reports, hands, tapped: false, beat, pace, window, most: 1., other: true })
    }

    /// Works on the light of what is seen first. Returns how much of it there is, from 0 to 1. `rays`: how much to do at a time.
    pub fn load(&mut self, rays: f64) -> f64 {
        self.fit();
        self.stage.load(rays)
    }

    /// Resolves when the graphics card has done all it was given.
    pub fn settled(&self) -> js_sys::Promise {
        js_sys::Promise::new(&mut |done, _| {
            self.stage.scene.gpu.queue.on_submitted_work_done(move || drop(done.call0(&JsValue::NULL)));
        })
    }

    /// The browser has taken the graphics device away. Nothing is drawn any more.
    pub fn lost(&self) -> bool {
        self.reports.lost()
    }
    /// The graphics driver has turned something down. The console has its words.
    pub fn wrong(&self) -> bool {
        self.reports.errors()
    }

    /// The canvas is so large, in pixels of the screen, and gets `most` of them at most along an edge.
    pub fn resize(&mut self, width: u32, height: u32, most: f32) {
        (self.window, self.most) = ([width, height], most);
        self.pace.rest(REST);
        self.other = true;
    }
    /// What the maze is drawn at, in pixels.
    pub fn drawn(&self) -> Vec<u32> {
        self.stage.scene.size().to_vec()
    }

    /// The first picture, with all the pixels it may have, took so many milliseconds.
    pub fn begin(&mut self, ms: f32) {
        self.pace.aim(self.beat.goal());
        self.pace.open(ms);
        self.other = true;
    }
    /// The screen shows a picture at `now`, in milliseconds. If a frame is due, returns the milliseconds since the last one.
    /// Draws fewer pixels when they come too slowly, and more when there is time again.
    pub fn due(&mut self, now: f64) -> Option<f32> {
        let ms = self.beat.due(now)?;
        self.pace.aim(self.beat.goal());
        // a longer gap was no slow frame
        if ms < 400. {
            self.other |= self.pace.judge(ms, None) != Change::None;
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
        if std::mem::take(&mut self.other) {
            self.fit();
        }
        self.pass(seconds);
        if let Success(t) | Suboptimal(t) = self.surface.get_current_texture() {
            self.stage.draw(&t.texture.create_view(&Default::default()));
            self.stage.scene.gpu.queue.present(t);
        }
    }

    /// The same without the drawing, for tests that have no time to look at every picture.
    pub fn pass(&mut self, seconds: f32) {
        let moves = self.hands.next(seconds);
        self.tapped |= moves.tap[2] == 1.;
        self.stage.pass(&Now { dt: seconds.into(), moves: &moves, aside: [0.; 2], touch: None });
    }

    /// Where one is, for `open`: level, x, z, and which way one looks, to the right and up.
    pub fn stand(&self) -> Vec<f64> {
        self.stage.stand().write().to_vec()
    }
    /// The room and its light, in words. For tests.
    pub fn about(&self) -> String {
        self.stage.about()
    }
}

/// The ids are those of `wallpaper/scene.json`.
impl Panel for Pool {
    fn set(&mut self, id: &str, value: f32) {
        if !value.is_finite() {
            return;
        }
        let stage = &mut self.stage;
        match id {
            "show" => stage.pick([Show::Stroll, Show::Pictures, Show::Hand][value.clamp(0., 2.) as usize]),
            "every" => stage.wishes.every = f64::from(value.max(5.)),
            "light" => stage.prefer(Light::ALL[value.clamp(0., 2.) as usize]),
            "waves" => stage.wishes.waves = f64::from(value.clamp(0., 1.)),
            "haze" => stage.wishes.haze = f64::from(value.clamp(0., 1.)),
            "hall" if (0. ..LANDMARKS.len() as f32).contains(&value) => stage.visit(LANDMARKS[value as usize]),
            "resolution" => {
                self.pace.fix((value > 0.).then_some(value));
                self.other = true;
            }
            "rate" => self.beat.rate = value.max(0.),
            _ => {}
        }
    }

    fn act(&mut self, id: &str, _luck: f32) {
        match id {
            "elsewhere" => self.stage.elsewhere(0),
            "down" => self.stage.down(),
            _ => {}
        }
    }

    fn get(&self, id: &str) -> Option<f32> {
        let stage = &self.stage;
        Some(match id {
            "show" => match stage.show() {
                Show::Stroll => 0.,
                Show::Pictures => 1.,
                Show::Hand => 2.,
            },
            // only pictures wait for one another
            "every" if stage.show() != Show::Pictures => return None,
            "every" => stage.wishes.every as f32,
            "light" => Light::ALL.iter().position(|l| *l == stage.wishes.light)? as f32,
            "waves" => stage.wishes.waves as f32,
            "haze" => stage.wishes.haze as f32,
            // -1: in none of them
            "hall" => stage.hall().map_or(-1., |i| i as f32),
            "elsewhere" | "down" => f32::from(!stage.awaits()),
            "resolution" => self.pace.fixed().unwrap_or(0.),
            "rate" => self.beat.rate,
            _ => return None,
        })
    }

    fn news(&self) -> Option<String> {
        self.stage.awaits().then(|| "On the way".into())
    }
}

impl Pool {
    /// Has it drawn as large as there is time for, or as somebody chose. The canvas keeps its size: the last step fills it.
    fn fit(&mut self) {
        let chosen = self.pace.fixed();
        let most = chosen.map_or(self.most, |_| 1.).clamp(0.05, 1.);
        let sized = |share: f32| self.window.map(|n| (n as f32 * share).round().max(1.) as u32);
        let [width, height] = sized(most);
        if [self.config.width, self.config.height] != [width, height] {
            // this sets the size of the canvas, too
            (self.config.width, self.config.height) = (width, height);
            self.surface.configure(&self.stage.scene.gpu.device, &self.config);
        }
        self.stage.scene.mirrors = self.pace.tier == 2;
        self.stage.resize(sized(most * self.pace.scale()));
    }
}

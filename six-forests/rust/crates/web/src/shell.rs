//! The browser shell: a canvas on one side, the forest on the other, and what the page's controls may ask for in
//! between.
mod map;
mod status;
mod surface;

use controls::{Beat, Change, Hands, Pace};
use forest::{
    engine::Thunder,
    gpu::textures::{Atlas, BARK, GROUND, LEAF, Sources},
    scene::{Loader, Options, Scene, Stage},
    state::{Tier, Weather},
    visitor::steer,
};
use glam::dvec3;
use grow::world::{BIOMES, Grower, Progress, World};
use status::{MODES, Sounds, Status};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
};
use surface::Canvas;
use wasm_bindgen::prelude::*;
use web_sys::{HtmlCanvasElement, ImageBitmap};

/// What is being done, for the loading screen.
#[wasm_bindgen(getter_with_clone)]
pub struct Work {
    pub label: String,
    /// Share of all the work that is done, 0 to 1.
    pub share: f32,
}

enum Phase {
    Loading(Box<Loader>),
    Running(Box<Scene>),
    /// Another world is growing; the scene shows the old one until then.
    Replanting(Box<Scene>, Box<Grower>),
}

/// Texels across one cell of the smallest source pictures.
const SMALLEST: u32 = 512;

fn find_atlas(name: &str) -> Result<Atlas, JsError> {
    let mut all = [LEAF, BARK, GROUND].into_iter();
    all.find(|atlas| atlas.name == name).ok_or_else(|| JsError::new(&format!("there is no atlas called {name}")))
}

#[wasm_bindgen]
pub struct Forest {
    canvas: Canvas,
    /// Only empty while one phase turns into the next.
    phase: Option<Phase>,
    seed: u32,
    thunder: Option<Thunder>,
    /// The detail to begin with, and the most that the scene chooses by itself.
    tier: Tier,
    calm: bool,
    /// How the machine keeps up, and whether the scene draws as much as that allows. Else somebody has chosen the detail.
    pace: Pace,
    adapts: bool,
    /// Frames that the graphics device has not finished yet, and whether it is gone for good.
    pending: Arc<AtomicU32>,
    lost: Arc<AtomicBool>,
    hands: Hands,
    beat: Beat,
    still: bool,
    /// The share of the screen's pixels, along an edge, that somebody has chosen. 0: as many as go well.
    resolution: f64,
}
controls::page_hands!(Forest, hands);
controls::page_panel!(Forest);

#[wasm_bindgen]
impl Forest {
    /// Set up the graphics device. On a `phone`, or where `software` does the work of a graphics card, the forest starts
    /// with less detail; `calm` is for people who asked for less motion.
    pub async fn open(
        canvas: HtmlCanvasElement,
        seed: u32,
        phone: bool,
        software: bool,
        calm: bool,
    ) -> Result<Forest, JsError> {
        console_error_panic_hook::set_once();
        let (canvas, gpu) = Canvas::open(canvas, software).await?;
        let lost = Arc::new(AtomicBool::new(false));
        let tell = lost.clone();
        gpu.device.set_device_lost_callback(move |_, _| tell.store(true, Relaxed));
        let tier = if phone || software { Tier::Low } else { Tier::High };
        let chance = (js_sys::Math::random() * f64::from(u32::MAX)) as u32;
        let options = Options { seed, chance, tier, quality: tier.quality(), format: canvas.format(), squeeze: true };
        let phase = Some(Phase::Loading(Box::new(Loader::new(gpu, options))));
        let mut pace = Pace::new(tier as usize, None);
        pace.open(0.0); // with all its pixels, until frames turn out to be slow
        Ok(Forest {
            canvas,
            phase,
            seed,
            thunder: None,
            tier,
            calm,
            pace,
            adapts: true,
            pending: Default::default(),
            lost,
            hands: Hands::new(true),
            beat: Beat::new(60.0),
            still: false,
            resolution: 0.0,
        })
    }

    /// Whether the graphics device is gone. Only a reload brings the forest back then.
    pub fn lost(&self) -> bool {
        self.lost.load(Relaxed)
    }

    // ---- loading

    /// How wide the pictures of an atlas need to be, if that is less than they are.
    pub fn atlas_width(&self, name: &str) -> Result<Option<u32>, JsError> {
        let size = self.tier.quality().texture_size;
        Ok((size <= SMALLEST).then_some(find_atlas(name)?.columns * size))
    }

    /// Hand over the three pictures of an atlas: "leaf", "bark" or "ground".
    pub fn atlas(
        &mut self,
        name: &str,
        color: ImageBitmap,
        normal: ImageBitmap,
        mask: ImageBitmap,
    ) -> Result<(), JsError> {
        let atlas = find_atlas(name)?;
        if let Some(Phase::Loading(loader)) = &mut self.phase {
            let [color, normal, mask] = [color, normal, mask].map(|p| surface::upload(loader.gpu(), p));
            let sources = Sources { color, normal, mask };
            loader.atlas(atlas, &sources);
            // A browser frees a dropped texture whenever it next collects garbage, and it does not see how big they are
            for picture in [&sources.color, &sources.normal, &sources.mask] {
                picture.destroy();
            }
        }
        Ok(())
    }

    /// Hand over the text of models.json.
    pub fn models(&mut self, json: &str) -> Result<(), JsError> {
        match &mut self.phase {
            Some(Phase::Loading(loader)) => loader.models(json).map_err(|e| JsError::new(&e)),
            _ => Ok(()),
        }
    }

    /// Do the next piece of work towards a standing forest. Returns nothing while it waits for assets.
    pub fn grow(&mut self) -> Option<Work> {
        let phase = self.phase.take()?;
        let (phase, work) = match phase {
            Phase::Loading(mut loader) => match loader.step() {
                Stage::Working(label, share) => (Phase::Loading(loader), Some(Work { label, share })),
                Stage::Waiting => (Phase::Loading(loader), None),
                Stage::Ready => {
                    let mut scene = loader.finish();
                    scene.engine.s.calm = self.calm;
                    scene.engine.s.play = !self.calm;
                    (Phase::Running(Box::new(scene)), None)
                }
            },
            Phase::Replanting(mut scene, mut grower) => match grower.step() {
                Progress::Working(label) => (Phase::Replanting(scene, grower), Some(Work { label, share: 0.5 })),
                Progress::Done(world) => {
                    scene.set_world(Arc::new(*world));
                    self.pace.rest(45); // growing it says nothing about how fast it is drawn
                    (Phase::Running(scene), None)
                }
            },
            running => (running, None),
        };
        self.phase = Some(phase);
        work
    }

    /// The forest stands, and nothing is growing.
    pub fn ready(&self) -> bool {
        matches!(self.phase, Some(Phase::Running(_)))
    }

    pub fn has_world(&self) -> bool {
        self.world().is_some()
    }

    /// Start another world; call `grow` until `ready`.
    pub fn plant(&mut self, seed: u32) {
        self.seed = seed;
        self.phase = self.phase.take().map(|phase| match phase {
            Phase::Running(scene) | Phase::Replanting(scene, _) => {
                Phase::Replanting(scene, Box::new(Grower::new(seed)))
            }
            loading => loading,
        });
    }

    // ---- running

    /// The screen shows a picture at `now`, in milliseconds. Is one of ours due for it?
    pub fn due(&mut self, now: f64) -> bool {
        self.beat.due(now).is_some()
    }

    /// Let so many milliseconds pass, do what the hands want, and draw.
    pub fn frame(&mut self, ms: f64) {
        let Some(Phase::Running(scene)) = &mut self.phase else { return };
        let (width, height, dpr) = self.canvas.room();
        let mut moves = self.hands.next(ms as f32 / 1000.0);
        moves.pause = self.still.into();
        moves.tap = [0.0; 3]; // what a tap does depends on the controls: the page calls `focus_at`
        steer(&mut scene.engine, &moves, controls::drag_length(width, height));
        scene.engine.exact = self.resolution > 0.0;
        if self.adapts && !scene.engine.exact {
            let rate = if self.beat.rate > 0.0 { self.beat.rate } else { 60.0 };
            self.pace.aim(rate);
            // One long gap is a hitch, or a page that was hidden. Only many in a row are a slow machine
            let gap = (ms as f32).min(3000.0 / rate);
            if self.pace.judge(gap, None) == Change::Tier {
                scene.engine.set_tier(Tier::ALL[self.pace.tier]);
            }
        }
        scene.engine.share = if self.adapts { self.pace.scale().into() } else { 1.0 };
        scene.engine.dpr = if scene.engine.exact { dpr * self.resolution } else { dpr };
        let size = scene.engine.resolution(width, height);
        let Some(picture) = self.canvas.next(scene.gpu(), size) else { return };
        let view = picture.texture.create_view(&Default::default());
        let thunder = scene.frame(ms / 1000.0, &view);
        let queue = &scene.gpu().queue;
        queue.present(picture);
        self.pending.fetch_add(1, Relaxed);
        let pending = self.pending.clone();
        queue.on_submitted_work_done(move || {
            pending.fetch_sub(1, Relaxed);
        });
        self.thunder = thunder.or(self.thunder.take());
    }

    /// Whether everything drawn so far has reached the screen.
    pub fn drawn(&self) -> bool {
        self.pending.load(Relaxed) == 0
    }

    /// Thunder that has not been asked for yet: seconds until it is heard, and how near it is.
    pub fn thunder(&mut self) -> Option<Vec<f64>> {
        self.thunder.take().map(|t| vec![t.delay, t.near])
    }

    pub fn sounds(&self) -> Option<Sounds> {
        self.scene().map(|scene| scene.engine.sound().into())
    }

    pub fn status(&self) -> Option<Status> {
        self.scene().map(|scene| Status::of(&scene.engine))
    }

    // ---- the world

    pub fn seed(&self) -> u32 {
        self.seed
    }

    pub fn tree_count(&self) -> usize {
        self.world().map_or(0, |world| world.trees)
    }

    /// A painted map of the land, `size` pixels and `span` metres across, as red, green, blue, alpha.
    pub fn map(&self, size: usize, span: f64) -> Vec<u8> {
        self.world().map_or_else(Vec::new, |world| map::paint(world, size, span))
    }

    /// The trail as x and z in turn.
    pub fn trail(&self) -> Vec<f32> {
        self.world().map_or_else(Vec::new, |w| w.trail.iter().flat_map(|p| [p.x as f32, p.z as f32]).collect())
    }

    // ---- time and weather

    pub fn set_hour(&mut self, hour: f64) {
        self.change(|scene| scene.engine.s.hour = hour);
    }

    pub fn toggle_time(&mut self) {
        self.change(|scene| scene.engine.s.play = !scene.engine.s.play);
    }

    /// Hours that pass in a minute.
    pub fn set_rate(&mut self, rate: f64) {
        self.change(|scene| scene.engine.s.rate = rate);
    }

    /// Choose a weather by its place in `weather_names`.
    pub fn set_weather(&mut self, index: usize) {
        self.change(|scene| {
            scene.engine.s.weather = Weather::ALL[index.min(Weather::ALL.len() - 1)];
            scene.engine.s.auto = false;
        });
    }

    /// Have the chosen weather at once, not blowing in slowly, such as after a reload.
    pub fn settle(&mut self) {
        self.change(|scene| scene.engine.s.air = scene.engine.s.weather.air());
    }

    /// Let the weather change by itself, or stop that.
    pub fn toggle_changeable(&mut self) {
        self.change(|scene| scene.engine.s.auto = !scene.engine.s.auto);
    }

    // ---- camera

    /// Walk or fly on from an exact place, such as the one before a reload.
    pub fn resume(&mut self, mode: &str, x: f64, y: f64, z: f64, yaw: f64, pitch: f64) {
        let mode = status::mode_from(mode);
        self.change(|scene| {
            let rig = &mut scene.engine.rig;
            (rig.pos, rig.yaw, rig.pitch) = (dvec3(x, y, z), yaw, pitch);
            rig.take(mode);
        });
    }

    /// Go to a place on the map.
    pub fn jump(&mut self, x: f64, z: f64) {
        self.change(|scene| {
            scene.engine.rig.move_to(x, z);
            scene.engine.snap();
        });
    }

    /// Focus on a point of the picture, -1 to 1 with y up. Returns whether the lens took it.
    pub fn focus_at(&mut self, x: f64, y: f64) -> bool {
        self.scene_mut().is_some_and(|scene| scene.engine.focus_at(x, y).is_some())
    }

    /// Exposure in stops.
    pub fn set_exposure(&mut self, ev: f64) {
        self.change(|scene| scene.engine.s.ev = ev);
    }

    /// Whether the picture could show light brighter than white, on a screen that can.
    pub fn can_be_bright(&self) -> bool {
        self.canvas.can_be_bright()
    }

    pub fn bright(&self) -> bool {
        self.canvas.bright()
    }

    /// Show the sun, its glitter and lamps brighter than white, or not.
    pub fn set_bright(&mut self, on: bool) {
        let before = self.canvas.format();
        self.canvas.set_bright(on);
        let format = self.canvas.format();
        if format != before {
            self.change(|scene| scene.set_format(format));
        }
    }
}

impl Forest {
    fn scene(&self) -> Option<&Scene> {
        match self.phase.as_ref()? {
            Phase::Running(scene) | Phase::Replanting(scene, _) => Some(scene),
            Phase::Loading(_) => None,
        }
    }

    fn scene_mut(&mut self) -> Option<&mut Scene> {
        match self.phase.as_mut()? {
            Phase::Running(scene) | Phase::Replanting(scene, _) => Some(scene),
            Phase::Loading(_) => None,
        }
    }

    fn world(&self) -> Option<&World> {
        match self.phase.as_ref()? {
            Phase::Loading(loader) => loader.world().map(Arc::as_ref),
            Phase::Running(scene) | Phase::Replanting(scene, _) => Some(scene.engine.world()),
        }
    }

    fn change(&mut self, act: impl FnOnce(&mut Scene)) {
        if let Some(scene) = self.scene_mut() {
            act(scene);
        }
    }
}

/// The apertures to choose from.
const STOPS: [f64; 8] = [1.4, 2.0, 2.8, 4.0, 5.6, 8.0, 11.0, 16.0];

impl controls::Panel for Forest {
    fn set(&mut self, id: &str, value: f32) {
        let (number, value) = (value.max(0.0) as usize, f64::from(value));
        match id {
            "still" => self.still = number > 0,
            "rate" => self.beat.rate = value.max(0.0) as f32,
            "resolution" => self.resolution = value.clamp(0.0, 1.0),
            "quality" if self.scene().is_some() => {
                let pick = Some(number).filter(|tier| *tier < Tier::ALL.len());
                self.adapts = pick.is_none();
                self.pace.choose(self.tier as usize, pick);
            }
            _ => {}
        }
        let tier = Tier::ALL[self.pace.tier];
        self.change(|scene| {
            let engine = &mut scene.engine;
            match id {
                "forest" => {
                    let light = engine.light().dir;
                    engine.rig.go_to(number.clamp(1, BIOMES.len()) - 1, light);
                }
                "mode" => engine.rig.take(MODES[number.min(MODES.len() - 1)].1),
                "hour" => engine.s.hour = value.rem_euclid(24.0),
                "passes" => {
                    engine.s.play = value > 0.0;
                    if engine.s.play {
                        engine.s.rate = value;
                    }
                }
                "weather" => match number.checked_sub(1) {
                    None => engine.s.auto = true,
                    Some(i) => (engine.s.weather, engine.s.auto) = (Weather::ALL[i.min(Weather::ALL.len() - 1)], false),
                },
                "focal" => {
                    engine.rig.step_in();
                    engine.rig.lens.focal = value.clamp(14.0, 135.0);
                }
                "aperture" => {
                    engine.rig.step_in();
                    engine.rig.lens.f = value.clamp(1.4, 16.0);
                }
                "ev" => engine.s.ev = value,
                "quality" => engine.set_tier(tier),
                _ => {}
            }
        });
    }

    fn act(&mut self, id: &str, _luck: f32) {
        if id == "autofocus" {
            self.change(|scene| scene.engine.rig.manual_focus = None);
        }
    }

    fn get(&self, id: &str) -> Option<f32> {
        let engine = &self.scene()?.engine;
        let (s, rig) = (&engine.s, &engine.rig);
        Some(match id {
            "still" => self.still.into(),
            "rate" => self.beat.rate,
            "resolution" => self.resolution as f32,
            "forest" => s.biome as f32 + 1.0,
            "mode" => MODES.iter().position(|(_, mode)| *mode == rig.mode)? as f32,
            "hour" => s.hour as f32,
            "passes" => (if s.play { s.rate } else { 0.0 }) as f32,
            "weather" if s.auto => 0.0,
            "weather" => Weather::ALL.iter().position(|w| *w == s.weather)? as f32 + 1.0,
            "focal" => rig.focal.round() as f32,
            "aperture" => {
                let off = |f: &f64| (f / rig.f).ln().abs();
                STOPS.into_iter().min_by(|a, b| off(a).total_cmp(&off(b)))? as f32
            }
            "ev" => s.ev as f32,
            "quality" if self.adapts => 3.0,
            "quality" => Tier::ALL.iter().position(|tier| *tier == s.tier)? as f32,
            "autofocus" => rig.manual_focus.is_some().into(),
            _ => return None,
        })
    }
}

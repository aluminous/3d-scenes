//! The browser shell: a canvas on one side, the forest on the other, and what the page's controls may ask for in
//! between.
mod map;
mod status;
mod surface;

use crate::pace::Pace;
use forest::{
    camera::{Key, Mode},
    engine::Thunder,
    gpu::textures::{Atlas, BARK, GROUND, LEAF, Sources},
    scene::{Loader, Options, Scene, Stage},
    state::{Tier, Weather},
};
use glam::{dvec2, dvec3};
use grow::world::{BIOMES, Grower, Progress, World};
use status::{Sounds, Status};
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
    tier: Tier,
    calm: bool,
    /// How the machine keeps up, and whether the scene has to do less if it cannot. Else only its speed is measured.
    pace: Pace,
    adapts: bool,
    /// Frames that the graphics device has not finished yet, and whether it is gone for good.
    pending: Arc<AtomicU32>,
    lost: Arc<AtomicBool>,
}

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
        let (pace, pending) = Default::default();
        Ok(Forest { canvas, phase, seed, thunder: None, tier, calm, pace, adapts: true, pending, lost })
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

    /// Let so many milliseconds pass and draw.
    pub fn frame(&mut self, ms: f64) {
        let Some(Phase::Running(scene)) = &mut self.phase else { return };
        let too_slow = self.pace.tick(ms / 1000.0, self.adapts);
        if let Some(tier) = scene.engine.s.tier.lower().filter(|_| too_slow) {
            scene.engine.set_tier(tier);
            self.pace.scale = 1.0;
        }
        scene.engine.share = self.pace.scale;
        let (width, height, dpr) = self.canvas.room();
        scene.engine.dpr = dpr;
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
        self.scene().map(|scene| Status::of(&scene.engine, self.adapts, self.pace.frame_ms))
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

    pub fn weather_names(&self) -> Vec<String> {
        Weather::ALL.iter().map(|w| w.name().to_string()).collect()
    }

    pub fn biome_names(&self) -> Vec<String> {
        BIOMES.iter().map(|b| b.name.to_string()).collect()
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

    /// "tour", "walk" or "fly".
    pub fn take(&mut self, mode: &str) {
        let mode = status::mode_from(mode);
        self.change(|scene| scene.engine.rig.take(mode));
    }

    /// Walk or fly on from an exact place, such as the one before a reload.
    pub fn resume(&mut self, mode: &str, x: f64, y: f64, z: f64, yaw: f64, pitch: f64) {
        let mode = status::mode_from(mode);
        self.change(|scene| {
            let rig = &mut scene.engine.rig;
            (rig.pos, rig.yaw, rig.pitch) = (dvec3(x, y, z), yaw, pitch);
            rig.take(mode);
        });
    }

    /// Visit a country, by its place in `biome_names`.
    pub fn go_to(&mut self, biome: usize) {
        self.change(|scene| {
            let light = scene.engine.light().dir;
            scene.engine.rig.go_to(biome.min(BIOMES.len() - 1), light);
        });
    }

    /// Go to a place on the map.
    pub fn jump(&mut self, x: f64, z: f64) {
        self.change(|scene| {
            scene.engine.rig.move_to(x, z);
            scene.engine.snap();
        });
    }

    /// Press or release a key. Returns whether that changed the camera mode.
    pub fn key(&mut self, name: &str, down: bool) -> bool {
        let key = match name {
            "forward" => Key::Forward,
            "back" => Key::Back,
            "left" => Key::Left,
            "right" => Key::Right,
            "up" => Key::Up,
            "down" => Key::Down,
            "look-left" => Key::LookLeft,
            "look-right" => Key::LookRight,
            _ => Key::Fast,
        };
        self.steer(|scene| scene.engine.rig.press(key, down))
    }

    pub fn release_keys(&mut self) {
        self.change(|scene| scene.engine.rig.release_all());
    }

    /// The thumb stick: right and back, -1 to 1.
    pub fn stick(&mut self, x: f64, y: f64) {
        self.change(|scene| scene.engine.rig.stick = dvec2(x, y));
    }

    /// Look around by a drag of so many pixels. Returns whether that changed the camera mode.
    pub fn look(&mut self, dx: f64, dy: f64) -> bool {
        self.steer(|scene| scene.engine.rig.look(dx, dy))
    }

    /// Zoom by a turn of the wheel. Returns whether that changed the camera mode.
    pub fn zoom(&mut self, delta: f64) -> bool {
        self.steer(|scene| scene.engine.rig.zoom((-delta * 0.001).exp()))
    }

    /// Focus on a point of the picture, -1 to 1 with y up. Returns whether the lens took it.
    pub fn focus_at(&mut self, x: f64, y: f64) -> bool {
        self.scene_mut().is_some_and(|scene| scene.engine.focus_at(x, y).is_some())
    }

    pub fn autofocus(&mut self) {
        self.change(|scene| scene.engine.rig.manual_focus = None);
    }

    pub fn set_focal(&mut self, mm: f64) {
        self.change(|scene| {
            scene.engine.rig.end_tour(Mode::Walk);
            scene.engine.rig.lens.focal = mm;
        });
    }

    pub fn set_aperture(&mut self, f: f64) {
        self.change(|scene| {
            scene.engine.rig.end_tour(Mode::Walk);
            scene.engine.rig.lens.f = f;
        });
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

    /// "low", "medium", "high", or "auto" to follow the speed of the machine.
    pub fn set_detail(&mut self, name: &str) {
        let tier = status::tier_from(name);
        let Some(scene) = self.scene_mut() else { return };
        if let Some(tier) = tier {
            scene.engine.set_tier(tier);
            self.pace.scale = 1.0;
        }
        self.adapts = tier.is_none();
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

    /// Like `change`, and tells whether the camera mode is another one now.
    fn steer(&mut self, act: impl FnOnce(&mut Scene)) -> bool {
        let mode = |scene: &Scene| -> Mode { scene.engine.rig.mode };
        self.scene_mut().is_some_and(|scene| {
            let before = mode(scene);
            act(scene);
            before != mode(scene)
        })
    }
}

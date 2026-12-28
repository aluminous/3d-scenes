//! The forest as a live wallpaper: the calls that `wallpaper-app/INTERFACE.md` asks for. All assets are inside.
mod assets;

use controls::Moves;
use forest::{
    camera::{Key, Mode},
    engine::Engine,
    gpu::{kit::Gpu, squeeze::Squeezer},
    scene::{Loader, Options, Scene, Stage},
    state::{Tier, Weather},
};
use glam::dvec2;
use grow::world::{BIOMES, Grower, Progress, World};
use std::sync::Arc;

/// Device features that are used if the device has them.
pub const WANTED: wgpu::Features = Squeezer::FEATURES;

/// Pixels of a drag that keys and sticks stand for when they turn the view by 1. A drag over a large window turns it
/// much further than that, and keys would whirl one round.
const KEYS_TURN: f64 = 360.0;

/// Everything that can change from frame to frame, as in `INTERFACE.md`.
#[derive(Clone, Copy, Debug)]
pub struct Input<'a> {
    pub dt: f32,
    pub hour: f32,
    /// In the order of `wallpaper/scene.json`.
    pub settings: &'a [f32],
    pub page: f32,
    pub tilt: [f32; 2],
    /// What the visitor does, where there can be one.
    pub moves: Moves,
}

/// How the camera behaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum View {
    /// Another place each time the wallpaper comes into sight.
    Another,
    Same,
    /// A tour, one moving shot after another.
    Film,
}

/// What `Input::settings` stands for. Anything out of range counts as the first choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Settings {
    /// One of the six, or none for all in turn.
    forest: Option<usize>,
    view: View,
    /// None: it changes by itself.
    weather: Option<Weather>,
    seed: u32,
}

impl Settings {
    /// The worlds to choose from. The first is the one of the web page.
    const SEEDS: [u32; 5] = [42, 7, 1234, 2024, 99];

    fn read(settings: &[f32]) -> Self {
        let choice = |i: usize| settings.get(i).map_or(0, |&v| v as usize);
        Settings {
            forest: choice(0).checked_sub(1).filter(|&i| i < BIOMES.len()),
            view: [View::Another, View::Same, View::Film].get(choice(1)).copied().unwrap_or(View::Another),
            weather: choice(2).checked_sub(1).and_then(|i| Weather::ALL.get(i).copied()),
            seed: Self::SEEDS.get(choice(3)).copied().unwrap_or(Self::SEEDS[0]),
        }
    }
}

pub struct Wallpaper {
    scene: Scene,
    set: Settings,
    /// Size of the window in points.
    window: (f64, f64),
}

impl Wallpaper {
    /// Loads everything, which takes a second or a few. `quality` is 0, 1 or 2, and stays: maps and textures are made
    /// for it.
    pub fn new(
        device: wgpu::Device,
        queue: wgpu::Queue,
        format: wgpu::TextureFormat,
        quality: u32,
        first: &Input,
    ) -> Self {
        let set = Settings::read(first.settings);
        let tier = Tier::ALL[(quality as usize).min(2)];
        // There is no chance here, but the time of day differs from one start to the next
        let chance = first.hour.to_bits();
        // Compressed textures are for graphics chips. The Android emulator only pretends to know them, and falls over
        let squeeze = device.adapter_info().device_type != wgpu::DeviceType::Cpu;
        let options = Options { seed: set.seed, chance, tier, quality: tier.quality(), format, squeeze };
        let mut loader = Loader::new(Gpu::new(device, queue), options);
        for (atlas, files) in assets::ATLASES {
            let sources = assets::sources(loader.gpu(), files);
            loader.atlas(atlas, &sources);
        }
        loader.models(&assets::models()).expect("models.json is sound");
        while loader.step() != Stage::Ready {}

        let mut scene = loader.finish();
        let engine = &mut scene.engine;
        engine.s.play = false;
        engine.rig.tour.biome = chance as usize % BIOMES.len();
        let mut wallpaper = Wallpaper { scene, set, window: (400.0, 800.0) };
        wallpaper.set_view();
        wallpaper.set_weather();
        wallpaper.scene.engine.s.settle();
        wallpaper
    }

    /// Takes the size of the window and how many pixels it has for a point; returns the size to draw at.
    pub fn resize(&mut self, width: u32, height: u32, density: f32) -> (u32, u32) {
        let density = if density.is_finite() { f64::from(density).clamp(0.5, 8.0) } else { 1.0 };
        let (width, height) = (f64::from(width) / density, f64::from(height) / density);
        self.window = (width, height);
        self.scene.engine.dpr = density;
        self.scene.engine.resolution(width, height)
    }

    /// Draws at this share of the resolution from now on: of what the scene has by itself at this quality or, if `native`,
    /// of what the window has. Returns the size to draw at, which stays the same in most cases: only the scene in it gets
    /// fewer pixels, and the picture fills up over several frames.
    pub fn scale(&mut self, share: f32, native: bool) -> (u32, u32) {
        let engine = &mut self.scene.engine;
        (engine.share, engine.native) = (f64::from(share).clamp(0.2, 1.0), native);
        engine.resolution(self.window.0, self.window.1)
    }

    /// Points across the shorter side of the window, by which hands measure a drag.
    fn side(&self) -> f64 {
        self.window.1.min(self.window.0 * 1.2)
    }

    pub fn frame(&mut self, target: &wgpu::TextureView, input: &Input) {
        let appears = input.dt == 0.0;
        if input.moves.on == 0 {
            self.let_go();
        } else if !appears || self.by_hand() {
            // else nobody has seen yet where the camera is
            let side = self.side();
            steer(&mut self.scene.engine, &input.moves, side);
        }
        self.follow(Settings::read(input.settings));
        let engine = &mut self.scene.engine;
        engine.s.hour = f64::from(input.hour).rem_euclid(24.0);
        engine.page = f64::from(input.page);
        engine.tilt = input.tilt.map(f64::from);
        if appears {
            // Hours may have gone by out of sight
            engine.snap();
            if self.set.view == View::Another {
                engine.rig.next_view();
            }
            if self.set.weather.is_some() {
                engine.s.settle();
            }
        }
        self.scene.frame(f64::from(input.dt), target);
    }

    fn follow(&mut self, set: Settings) {
        let was = std::mem::replace(&mut self.set, set);
        if set.seed != was.seed {
            self.scene.set_world(grow(set.seed));
        }
        let another_view = set.view != was.view && (set.view == View::Film || was.view == View::Film || self.by_hand());
        if set.forest != was.forest || another_view {
            self.set_view();
        }
        if set.weather != was.weather {
            self.set_weather();
        }
    }

    /// Whether a visitor has taken the camera.
    fn by_hand(&self) -> bool {
        self.scene.engine.rig.mode != Mode::Tour
    }

    /// Nobody is here to steer: the forest plays by itself again.
    fn let_go(&mut self) {
        self.scene.engine.paused = false;
        if self.by_hand() {
            self.set_view();
        }
    }

    /// Shows the forest that was chosen, also to a visitor who stands somewhere else.
    fn set_view(&mut self) {
        let rig = &mut self.scene.engine.rig;
        if rig.mode != Mode::Tour {
            rig.take(Mode::Tour);
        }
        rig.still = self.set.view != View::Film;
        rig.home = self.set.forest;
        rig.tour.biome = self.set.forest.unwrap_or(rig.tour.biome);
        rig.next_view();
    }

    fn set_weather(&mut self) {
        let state = &mut self.scene.engine.s;
        state.auto = self.set.weather.is_none();
        state.weather = self.set.weather.unwrap_or(state.weather);
    }
}

/// Does what the visitor wants, in a window whose shorter side has so many points. Until then the camera is on tour, or
/// stands where the wallpaper has put it.
fn steer(engine: &mut Engine, moves: &Moves, side: f64) {
    engine.paused = moves.pause != 0;
    let (looks, zooms) = (moves.look != [0.0; 2], moves.zoom != 1.0);
    let rig = &mut engine.rig;
    if looks || zooms || moves.travels() {
        rig.step_in();
    }
    let [right, ahead] = moves.walk.map(f64::from);
    rig.stick = dvec2(right, -ahead);
    rig.press(Key::Up, moves.rise > 0.0);
    rig.press(Key::Down, moves.rise < 0.0);
    rig.press(Key::Fast, moves.run != 0);
    if moves.travels() {
        rig.manual_focus = None; // what was in focus is left behind
    }
    if looks {
        let pixels = if moves.held > 0 { side } else { KEYS_TURN };
        let [right, up] = moves.look.map(|share| f64::from(share) * pixels);
        rig.look(right, up);
    }
    if zooms {
        rig.zoom(f64::from(moves.zoom));
    }
    let [x, y, taps] = moves.tap.map(f64::from);
    if taps > 0.0 {
        engine.focus_at(x * 2.0 - 1.0, 1.0 - y * 2.0);
    }
}

fn grow(seed: u32) -> Arc<World> {
    let mut grower = Grower::new(seed);
    loop {
        if let Progress::Done(world) = grower.step() {
            return Arc::new(*world);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use forest::camera::Kind;

    /// The settings are plain numbers, so their order in the file must be the order they are read in.
    #[test]
    fn choices_are_those_of_the_file() {
        let file = include_str!("../../../../wallpaper/scene.json");
        let at = |text: &str| file.find(&format!("\"{text}\"")).unwrap_or_else(|| panic!("no {text} in scene.json"));
        let names = ["All, in turn"].into_iter().chain(BIOMES.iter().map(|b| b.name));
        let views = ["Another each time", "The same", "Film"];
        let weathers = ["Changing"].into_iter().chain(Weather::ALL.iter().map(|w| w.name()));
        let lands = ["First", "Second", "Third", "Fourth", "Fifth"];
        let places: Vec<_> = names.chain(views).chain(weathers).chain(lands).map(at).collect();
        assert!(places.is_sorted(), "{places:?}");
        assert_eq!(Settings::SEEDS.len(), lands.len());
    }

    /// An engine that has drawn its first picture, seen from above or from the trail.
    fn engine(kind: Kind) -> Engine {
        let mut engine = Engine::new(grow(42), Tier::Low, 1);
        (engine.rig.still, engine.rig.tour.force) = (true, Some(kind));
        engine.update(0.0, 480, 270);
        engine
    }

    fn play(engine: &mut Engine, frames: usize, moves: Moves) {
        for _ in 0..frames {
            steer(engine, &Moves { on: 1, ..moves }, 800.0);
            engine.update(1.0 / 60.0, 480, 270);
        }
    }

    #[test]
    fn the_view_stays_until_somebody_does_something() {
        let mut engine = engine(Kind::Aerial);
        let before = engine.rig.pos;
        play(&mut engine, 60, Moves { held: 1, tap: [0.5, 0.5, 1.0], ..Moves::default() });
        assert!(engine.rig.mode == Mode::Tour && engine.rig.pos == before);
        play(&mut engine, 1, Moves { held: 1, look: [0.01, 0.0], ..Moves::default() });
        assert!(engine.rig.mode == Mode::Fly && engine.rig.pos.distance(before) < 0.1);
    }

    #[test]
    fn hands_lead_through_the_forest() {
        let mut engine = engine(Kind::Dolly);
        let (start, ahead) = (engine.rig.pos, engine.rig.dir().with_y(0.0).normalize());
        let right = ahead.cross(glam::DVec3::Y);
        play(&mut engine, 30, Moves { walk: [0.0, 1.0], ..Moves::default() });
        assert!(engine.rig.mode == Mode::Walk && (engine.rig.pos - start).dot(ahead) > 0.5);
        play(&mut engine, 30, Moves { held: 1, look: [0.004, 0.0], ..Moves::default() });
        assert!(engine.rig.dir().dot(right) > 0.2, "turns to the right");
        let focal = engine.rig.focal;
        play(&mut engine, 30, Moves { zoom: 1.02, ..Moves::default() });
        assert!(engine.rig.focal > focal * 1.2);
        play(&mut engine, 1, Moves { tap: [0.5, 0.6, 1.0], ..Moves::default() });
        assert!(engine.rig.manual_focus.is_some());
        play(&mut engine, 60, Moves { rise: 1.0, ..Moves::default() });
        assert!(engine.rig.mode == Mode::Fly && engine.rig.manual_focus.is_none());
        assert!(engine.rig.pos.y > start.y + 5.0);
        play(&mut engine, 240, Moves { rise: -1.0, ..Moves::default() });
        assert!(engine.rig.mode == Mode::Walk);
    }

    #[test]
    fn odd_settings_do_no_harm() {
        let usual = Settings { forest: None, view: View::Another, weather: None, seed: 42 };
        assert_eq!(Settings::read(&[]), usual);
        assert_eq!(Settings::read(&[-1.0, f32::NAN, 1e9, 77.0]), usual);
        let set = Settings { forest: Some(5), view: View::Film, weather: Some(Weather::Blizzard), seed: 99 };
        assert_eq!(Settings::read(&[6.0, 2.0, 9.0, 4.0]), set);
    }
}

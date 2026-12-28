//! The scene as a shell sees it: four cubes, one of them on show, a camera, and hands that reach in.

mod hands;
mod motion;

use std::rc::Rc;

use wgpu::TextureView;

pub use self::hands::{Grip, Tool};
use self::hands::Hand;
use self::motion::Motion;
use crate::Quality;
use crate::camera::{Camera, Margins};
use crate::cubes::CUBES;
use crate::draw::{Chip, Place, Renderer};
use crate::math::{V3, smooth};
use crate::terrain::{Baked, bake};
use crate::work::{Job, pause};
use crate::world::{Heading, Life, World};
use crate::yacht;

/// What takes time to work out about a cube.
type Built = (Rc<Baked>, Option<Box<dyn Life>>);

/// A cube that can be shown.
struct Ready {
    number: usize,
    place: Place,
    world: World,
    /// How rough people want the sea.
    sea: f64,
    seen: bool,
}

/// What the keyboard does: power ahead, rudder to starboard, and turning the view to the right and up.
#[derive(Clone, Copy, Default)]
pub struct Keys {
    pub throttle: f64,
    pub rudder: f64,
    pub spin: [f64; 2],
}

pub struct Scene {
    quality: Quality,
    renderer: Renderer,
    pub camera: Camera,
    on: Ready,
    others: Vec<Ready>,
    jobs: Vec<(usize, Job<Built>)>,
    /// The number of the cube that people want to see.
    wanted: usize,
    hands: Vec<Hand>,
    motion: Option<Motion>,
    pub keys: Keys,
    /// Leaves out what moves the view or the yacht without being asked.
    calm: bool,
    paused: bool,
    /// How much of the last cube still shows.
    fade: f64,
    /// How long the simulation ran since the last picture, if it did.
    span: Option<f64>,
    /// Something changed that has to show even while it is paused: only the picture, or the water as well.
    stale: bool,
    fresh: bool,
}

async fn build(number: usize, quality: Quality) -> Built {
    let cube = &CUBES[number];
    let ground = Rc::new(bake(quality.fineness().terrain, cube.ground).await);
    let life = match cube.fill {
        Some(fill) => Some(fill(ground.clone(), quality, quality.fineness().error).await),
        None => None,
    };
    (ground, life)
}

impl Ready {
    fn new(number: usize, (ground, life): Built, renderer: &Renderer, quality: Quality) -> Self {
        let cube = &CUBES[number];
        let place = renderer.place(cube, &ground, life.as_ref().map_or(&[], |l| l.kinds()));
        Ready { number, place, world: World::new(cube, life, quality.fineness().waves()), sea: cube.sea, seen: false }
    }
}

impl Scene {
    /// Gets everything ready that the cube of this number needs. That takes a moment, with pauses to do other things.
    pub async fn new(chip: Chip, quality: Quality, number: usize, calm: bool) -> Self {
        let number = number.min(CUBES.len() - 1);
        let yacht = yacht::build();
        pause().await;
        let field = yacht::field(&yacht);
        pause().await;
        let renderer = Renderer::new(chip, quality, &yacht, field);
        pause().await;
        let built = build(number, quality).await;
        let on = Ready::new(number, built, &renderer, quality);
        let mut scene = Scene {
            quality,
            renderer,
            camera: Camera::default(),
            on,
            others: vec![],
            jobs: vec![],
            wanted: number,
            hands: vec![],
            motion: None,
            keys: Keys::default(),
            calm,
            paused: calm,
            fade: 0.0,
            span: None,
            stale: true,
            fresh: true,
        };
        scene.enter();
        scene
    }

    // ---------------------------------------------------------------- cubes

    /// The cube on show, with all that moves in it.
    pub fn world(&mut self) -> &mut World {
        &mut self.on.world
    }
    /// Its number.
    pub fn cube(&self) -> usize {
        self.on.number
    }
    /// The number of the cube that people want to see, which may still be under way.
    pub fn wanted(&self) -> usize {
        self.wanted
    }
    /// Changes over to another cube as soon as `work` has it ready.
    pub fn choose(&mut self, number: usize) {
        self.wanted = number.min(CUBES.len() - 1);
    }
    fn is_ready(&self, number: usize) -> bool {
        self.on.number == number || self.others.iter().any(|o| o.number == number)
    }

    /// Builds the cube that people wait for, and if all: the others after that. It goes on until enough() says so, and
    /// returns whether there is more to do.
    pub fn work(&mut self, all: bool, mut enough: impl FnMut() -> bool) -> bool {
        loop {
            let next = [self.wanted].into_iter().chain(if all { 0..CUBES.len() } else { 0..0 }).find(|i| !self.is_ready(*i));
            let Some(number) = next else { return false };
            if enough() {
                return true;
            }
            let i = self.jobs.iter().position(|j| j.0 == number).unwrap_or_else(|| {
                self.jobs.push((number, Job::new(build(number, self.quality))));
                self.jobs.len() - 1
            });
            if let Some(built) = self.jobs[i].1.step() {
                self.jobs.remove(i);
                self.others.push(Ready::new(number, built, &self.renderer, self.quality));
            }
        }
    }
    /// Whether people wait for a cube.
    pub fn is_late(&self) -> bool {
        !self.is_ready(self.wanted)
    }
    /// Lets go of all cubes but the one on show.
    pub fn forget(&mut self) {
        self.others.clear();
        self.jobs.clear();
    }

    /// Shows another cube: the old picture dissolves while the new one swings into place.
    fn change(&mut self, other: usize) {
        self.let_go(Grip::Nothing);
        self.on.world.heading = None;
        self.on.world.set_lean(0.0, 0.0);
        self.fade = if self.renderer.keep() { 1.0 } else { 0.0 };
        std::mem::swap(&mut self.on, &mut self.others[other]);
        self.enter();
        if !self.calm {
            self.camera.sweep = -0.5;
        }
    }
    fn enter(&mut self) {
        let Ready { place, world, sea, seen, .. } = &mut self.on;
        self.renderer.enter(place);
        self.camera.show(place.cube.base, place.cube.peak);
        world.set_sea(*sea, !*seen);
        if !std::mem::replace(seen, true) {
            // Let the sea run a little before anyone sees it, then bring the yacht in
            for _ in 0..20 {
                world.advance(1.0 / 20.0);
            }
            if !self.calm {
                world.arrive();
            }
        }
        (self.stale, self.fresh) = (true, true);
    }

    // ---------------------------------------------------------------- things that people do

    /// How rough the sea is to be, from 0 (glassy) to 1 (gale).
    pub fn set_sea(&mut self, sea: f64) {
        self.on.sea = sea;
        self.on.world.set_sea(sea, false);
    }
    pub fn sea(&self) -> f64 {
        self.on.sea
    }
    /// Leans the block, up to 1 to the right on the screen and towards the viewer.
    pub fn lean(&mut self, right: f64, near: f64) {
        let [x, z] = self.camera.flat(right, near);
        self.on.world.set_lean(x, z);
    }
    /// Drives the yacht across the screen in the same way, or lets it be.
    pub fn steer(&mut self, right: f64, near: f64) {
        let power = right.hypot(near);
        self.on.world.heading = (power > 0.08).then(|| Heading { dir: self.camera.flat(right / power, near / power), power: power.min(1.0) });
    }
    /// The phone moved during the last dt seconds. down: where gravity pulls and how hard, shaking included, in units of
    /// gravity: to the right, up, and out of the screen.
    pub fn feel(&mut self, down: [f64; 3], dt: f64) {
        self.motion.get_or_insert_default().feel(V3::from(down), dt);
    }
    /// The phone no longer tells about its motion.
    pub fn rest(&mut self) {
        self.motion = None;
        for cube in self.others.iter_mut().chain([&mut self.on]) {
            cube.world.set_pull(0.0, 0.0);
        }
    }
    /// Starts over.
    pub fn reset(&mut self) {
        self.camera.home();
        self.on.world.reset();
        (self.stale, self.fresh) = (true, true);
    }
    pub fn pause(&mut self, paused: bool) {
        self.paused = paused;
        self.stale = true;
    }

    // ---------------------------------------------------------------- pictures

    /// Changes the size of the picture, in points and in pixels, and how much of its edges to keep free. share: how fine the
    /// water is worked out in it, see `Renderer::resize`.
    pub fn resize(&mut self, [w, h]: [f64; 2], margins: Margins, [width, height]: [u32; 2], share: f64) {
        self.camera.layout(w, h, margins);
        self.sharpen([width, height], share);
    }
    /// Changes only how many pixels it is drawn with.
    pub fn sharpen(&mut self, [width, height]: [u32; 2], share: f64) {
        self.renderer.resize(width, height, share);
        self.stale = true;
    }

    /// Moves on by dt seconds. Returns whether there is something new to draw.
    pub fn update(&mut self, dt: f64) -> bool {
        if self.wanted != self.on.number && let Some(other) = self.others.iter().position(|o| o.number == self.wanted) {
            self.change(other);
        }
        self.on.world.keys = [self.keys.throttle, self.keys.rudder];
        if self.keys.spin != [0.0; 2] {
            self.camera.spin(self.keys.spin.map(|v| 0.9 * v));
        }
        self.hold(dt);
        self.camera.update(dt);
        if self.fade > 0.0 {
            self.fade = (self.fade - dt / 0.8).max(0.0);
            self.stale = true;
        }
        if let Some(motion) = &mut self.motion {
            let ([x, z], jolt) = (self.camera.flat(motion.pull[0], motion.pull[1]), std::mem::take(&mut motion.jolt));
            self.on.world.set_pull(x, z);
            if jolt > 0.15 && !self.paused {
                self.on.world.shake(jolt);
            }
        }
        let run = std::mem::take(&mut self.fresh) | !self.paused;
        if run {
            let span = self.on.world.advance(if self.paused { 1.0 / 60.0 } else { dt });
            self.span = Some(self.span.unwrap_or(0.0) + span);
        }
        run | self.camera.moving | std::mem::take(&mut self.stale)
    }

    pub fn draw(&mut self, into: &TextureView) {
        let Ready { place, world, .. } = &mut self.on;
        self.renderer.draw(place, world, &self.camera.now(), self.span.take(), smooth(0.0, 1.0, self.fade) as f32, into);
    }

    /// Which way the block leans, or the pull that the phone feels, as `lean` takes it.
    pub fn slant(&self) -> [f64; 2] {
        let [x, z] = if self.motion.is_some() { self.on.world.pull.map(|v| v / 2.25) } else { self.on.world.lean.map(|v| v / 0.183) };
        self.camera.screen(x, z)
    }
    /// Which way the yacht points on the screen: right, towards the viewer.
    pub fn course(&self) -> [f64; 2] {
        let f = self.on.world.boat.forward();
        self.camera.screen(f.x, f.z)
    }
}

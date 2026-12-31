//! What goes on in the scene, the same for the page and the wallpaper: somebody strolls through the maze, or it is shown in one
//! picture after the other, or a hand leads the way.

use crate::chance::Chance;
use crate::gpu::Gpu;
use crate::math::*;
use crate::maze::{Kind, Level, Maze, Mood, LANDMARKS};
use crate::near::Maze as _;
use crate::path::{find, footing, Route, Taste};
use crate::picks::Picks;
use crate::scene::{Eye, Quality, Scene};
use crate::solid::stack;
use crate::walk::{march, Body};
use crate::wander::{Gaze, Wander};
use controls::Moves;
use wgpu::*;

/// What there is to see.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Show {
    /// Somebody strolls through the maze.
    Stroll,
    /// One picture after the other, each from a place that does not move.
    Pictures,
    /// Whoever looks leads the way.
    Hand,
}

/// Which rooms somebody would rather see.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Light {
    /// As they come: now bright, now dark.
    Any,
    Bright,
    Dark,
}
impl Light {
    pub const ALL: [Light; 3] = [Light::Any, Light::Bright, Light::Dark];
    /// How much a room is to their taste, 1 at most.
    pub fn likes(self, mood: Mood) -> f64 {
        let dark = matches!(mood, Mood::Dim | Mood::Glow | Mood::Dark);
        match self {
            Light::Any => 1.,
            Light::Bright if !dark => 1.,
            Light::Dark if dark => 1.,
            _ => 0.03,
        }
    }
}

/// What somebody can choose, apart from what is shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wishes {
    /// Seconds for each picture.
    pub every: f64,
    pub light: Light,
    /// How lively the water is, and how damp the air, from 0 to 1.
    pub waves: f64,
    pub haze: f64,
}
impl Default for Wishes {
    fn default() -> Self {
        Self { every: 40., light: Light::Any, waves: 0.4, haze: 0.4 }
    }
}

/// Where somebody stands and looks. Whoever has these numbers can come back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    /// How many levels down.
    pub deep: i32,
    /// Along x and z, in tiles.
    pub at: [f64; 2],
    /// To the right and up, in radians.
    pub turn: f64,
    pub up: f64,
}
/// Farther away tiles can not be counted any more.
const FARTHEST: f64 = 1e8;
impl Stand {
    /// None if these are not five numbers that make sense.
    pub fn read(of: &[f64]) -> Option<Self> {
        let &[deep, x, z, turn, up] = of else { return None };
        let fine = of.iter().all(|v| v.is_finite()) && (0. ..1e6).contains(&deep) && x.abs().max(z.abs()) < FARTHEST;
        fine.then_some(Self { deep: deep as i32, at: [x, z], turn: turn.rem_euclid(TAU), up: clamp(up, -UP, UP) })
    }
    pub fn write(&self) -> [f64; 5] {
        [f64::from(self.deep), self.at[0], self.at[1], self.turn, self.up]
    }
}

/// What can be new with every frame.
#[derive(Clone, Copy, Debug)]
pub struct Now<'a> {
    /// Seconds since the last frame. 0 if nobody has seen any for a while.
    pub dt: f64,
    pub moves: &'a Moves,
    /// How far to look aside, to the right and up, in radians.
    pub aside: [f64; 2],
    /// Where a finger touches the picture, from 0 to 1 from the upper left: that makes rings on the water.
    pub touch: Option<[f64; 2]>,
}

/// Somewhere else, to be shown as soon as it has its light.
struct Goal {
    maze: Maze,
    eye: Eye,
    show: Show,
    /// How many seconds one picture takes to dissolve into the other.
    soft: f64,
    /// It is the next picture: it waits until the one before has been seen for long enough.
    waits: bool,
}

/// Height of view of somebody who walks, in a wide picture.
const VIEW: f64 = 1.08;
/// How fast a hand moves whoever walks, in tiles a second, and how many times as fast if it hurries.
const PACE: f64 = 9.5;
const RUN: f64 = 2.2;
/// Farther up or down nobody looks.
const UP: f64 = 1.45;

pub struct Stage {
    pub scene: Scene,
    maze: Maze,
    seed: u64,
    /// What was chosen, and what is shown: a hand may have taken over.
    chosen: Show,
    show: Show,
    body: Body,
    wander: Wander,
    /// Where a hand has sent somebody.
    route: Route,
    picks: Picks,
    goal: Option<Goal>,
    /// Where the eyes are and look, and how fast they still turn. `fov` is for a wide picture.
    eye: Eye,
    spin: [f64; 2],
    aside: [f64; 2],
    /// Seconds since this place came, and how many of them it took to appear.
    since: f64,
    soft: f64,
    loaded: bool,
    /// Tiles waded since the last ring, where a finger made one last and when, and when the next drop falls.
    waded: f64,
    touched: Option<([f64; 2], f64)>,
    drops: (Chance, f64),
    pub wishes: Wishes,
    /// How far everything has come that moves by itself, in seconds.
    time: f64,
}

/// How high the view has to be so that enough is to be seen in a picture of another form. `fov`: for a wide one.
fn suited(fov: f64, aspect: f64) -> f64 {
    let much = if aspect < 1.2 { (1.2 / aspect).powf(0.45) } else { (1.9 / aspect.max(1.9)).powf(0.5) };
    2. * ((fov / 2.).tan() * much.min(1.8)).atan()
}

impl Stage {
    /// `luck`: any number, to begin somewhere else each time. 0 for a good place to begin.
    pub fn new(gpu: Gpu, format: TextureFormat, quality: Quality, size: [u32; 2], luck: u64, show: Show) -> Self {
        let seed = 7;
        let mut picks = Picks::new(seed, luck);
        let (maze, eye) = if luck == 0 { picks.first() } else { picks.any() };
        let scene = Scene::new(gpu, format, quality, size, eye);
        let mut stage = Self {
            maze,
            seed,
            chosen: show,
            show,
            body: Body::falling(eye.at, [0.; 3]),
            wander: Wander::new(luck, eye.turn, eye.up),
            route: Route::default(),
            picks,
            goal: None,
            eye,
            spin: [0.; 2],
            aside: [0.; 2],
            since: 0.,
            soft: 1.6,
            loaded: false,
            waded: 0.,
            touched: None,
            drops: (Chance::at(luck, &[91]), 6.),
            wishes: Wishes::default(),
            time: 0.,
            scene,
        };
        stage.scene.go(stage.seen());
        stage.scene.shown = 0.;
        stage
    }

    /// Begins at a place that somebody has been to. Only before anything is shown.
    pub fn begin(&mut self, stand: Stand) {
        let Stand { deep, at, turn, up } = stand;
        self.maze = Maze::new(Level { seed: self.seed, deep });
        self.eye = Eye { at: [at[0], 1. + crate::walk::EYE, at[1]], turn, up, fov: VIEW };
        self.scene.go(self.seen());
    }
    /// Where one is.
    pub fn stand(&self) -> Stand {
        let Eye { at, turn, up, .. } = self.eye;
        Stand { deep: self.maze.level.deep, at: [at[0], at[2]], turn: turn.rem_euclid(TAU), up }
    }

    /// Works on the light of what is seen first: `rays` at a time. Returns how much of it there is, from 0 to 1.
    pub fn load(&mut self, rays: f64) -> f64 {
        if self.loaded {
            return 1.;
        }
        let near = &self.scene.near;
        if near.built() && !near.stays() {
            self.scene.stay(true);
        }
        self.scene.prepare(&self.maze, rays);
        let near = &self.scene.near;
        let ready = if near.stays() { near.ready([self.eye.at[0], self.eye.at[2]], 0.) } else { 0. };
        self.loaded = ready >= 1.;
        if self.loaded {
            self.settle();
            self.scene.near.wake(1.);
        }
        ready
    }

    /// What was chosen last, or `Hand` once a hand has taken over.
    pub fn show(&self) -> Show {
        self.show
    }
    /// Shows something else. Whoever strolls does so from where one is.
    pub fn pick(&mut self, show: Show) {
        self.chosen = show;
        if self.show == show {
            return;
        }
        let was = std::mem::replace(&mut self.show, show);
        if !self.loaded {
            return;
        }
        match show {
            // the first picture is wherever one is
            Show::Pictures => (self.goal, self.since) = (None, self.wishes.every),
            _ if was == Show::Pictures => self.settle(),
            _ => self.lead(),
        }
    }
    /// Goes to some other place, rather soon. `deep`: so many levels farther down.
    pub fn elsewhere(&mut self, deep: i32) {
        self.picks.light = self.wishes.light;
        let there = self.picks.on(self.maze.level.deep + deep);
        self.head(there);
    }
    /// Goes to one of the great halls, somewhere on this level.
    pub fn visit(&mut self, hall: Kind) {
        if let Some(there) = self.picks.hall(self.maze.level.deep, hall) {
            self.head(there);
        }
    }
    fn head(&mut self, (maze, eye): (Maze, Eye)) {
        self.goal = Some(Goal { maze, eye, show: self.show, soft: 1.2, waits: false });
    }
    /// Which of [`LANDMARKS`] one is in, if it is one.
    pub fn hall(&self) -> Option<usize> {
        let (block, id) = self.maze.room_at([self.eye.at[0], self.eye.at[2]])?;
        let kind = self.maze.plan(block).rooms[id].kind;
        LANDMARKS.iter().position(|k| *k == kind)
    }
    /// Whether one is on the way to some other place that is not ready yet.
    pub fn awaits(&self) -> bool {
        self.goal.as_ref().is_some_and(|g| !g.waits)
    }
    /// How many levels one is below the first.
    pub fn level(&self) -> i32 {
        self.maze.level.deep
    }

    /// Somebody stands here now and can go anywhere.
    fn settle(&mut self) {
        if self.show == Show::Pictures {
            return;
        }
        self.scene.stay(false);
        self.body = Body::at(&self.scene.near, self.eye.at);
        self.lead();
        // whoever has just come looks at what there is to see first
        let far = add(self.eye.at, mul(ahead(self.eye.turn, self.eye.up), 40.));
        self.wander.rest(far, 5.);
    }
    /// They begin to walk by themselves, or a hand begins to lead them.
    fn lead(&mut self) {
        self.route = Route::default();
        self.wander.forget();
        self.wander.gaze = Gaze::new(self.eye.turn, self.eye.up);
    }

    /// What one sees of the place where one is.
    fn seen(&self) -> Eye {
        let [w, h] = self.scene.size().map(f64::from);
        let Eye { at, turn, up, fov } = self.eye;
        let up = clamp(up + self.aside[1], -UP, UP);
        Eye { at, turn: turn + self.aside[0], up, fov: suited(fov, w / h) }
    }

    pub fn frame(&mut self, to: &TextureView, now: &Now) {
        self.pass(now);
        self.draw(to);
    }
    pub fn draw(&mut self, to: &TextureView) {
        self.scene.draw(to, self.maze.sun());
    }
    /// Lets time pass.
    pub fn pass(&mut self, now: &Now) {
        // while everything stands still one can look and walk around
        let time = if now.moves.pause > 0 { 0. } else { now.dt };
        let soon = if self.loaded && now.dt > 0. { 1. - (-now.dt * 3.).exp() } else { 1. };
        if now.dt == 0. && self.loaded {
            // nobody has looked: whatever was about to change has changed
            self.since += 60.;
            self.aside = now.aside;
        }
        for i in 0..2 {
            self.aside[i] += (now.aside[i] - self.aside[i]) * (1. - (-now.dt * 8.).exp());
        }
        if self.loaded {
            self.obey(now.moves, now.dt);
            match self.show {
                Show::Stroll => self.stroll(time),
                Show::Pictures => self.pictures(),
                Show::Hand => self.walk(now.moves, now.dt),
            }
            self.since += time;
            self.time += time;
            self.scene.time = self.time;
            self.stir(now, time);
        }
        self.scene.wind += (0.1 + 2.25 * self.wishes.waves - self.scene.wind) * soon;
        self.scene.damp += (2.5 * self.wishes.haze - self.scene.damp) * soon;
        self.travel(now.dt);
        self.develop(now.dt);
        self.scene.eye = self.seen();
    }

    /// Whatever moves the water: whoever wades through it, fingers, and drops from the ceilings.
    fn stir(&mut self, now: &Now, dt: f64) {
        let body = &self.body;
        let here = [body.at[0], body.at[2]];
        if self.show != Show::Pictures && dt > 0. {
            if body.splash > 0. {
                self.scene.rings.add(here, 0.35 + 0.5 * body.splash, self.time);
            }
            let pace = body.speed[0].hypot(body.speed[1]);
            self.waded += if body.at[1] < 0. { pace * dt } else { 0. };
            if self.waded > 2.6 {
                self.waded = 0.;
                self.scene.rings.add(here, 0.12 + 0.02 * pace, self.time);
            }
        }
        let tap = (now.moves.tap[2] == 1.).then(|| [now.moves.tap[0], now.moves.tap[1]].map(f64::from));
        match now.touch.or(tap).and_then(|at| self.wet(at)) {
            Some(at) => {
                let new = self.touched.is_none_or(|(was, when)| {
                    (at[0] - was[0]).hypot(at[1] - was[1]) > 1.6 || !(0. ..0.7).contains(&(self.time - when))
                });
                if new {
                    self.scene.rings.add(at, 0.3, self.time);
                    self.touched = Some((at, self.time));
                }
            }
            None => self.touched = None,
        }
        self.drops.1 -= dt;
        if self.drops.1 < 0. {
            let chance = &mut self.drops.0;
            self.drops.1 = chance.between(3., 11.);
            // somewhere ahead, if there is water
            let (turn, far) = (self.eye.turn + chance.between(-0.7, 0.7), chance.between(8., 34.));
            let at = [self.eye.at[0] + turn.sin() * far, self.eye.at[2] - turn.cos() * far];
            if self.scene.near.column(at[0].floor() as i32, at[1].floor() as i32) & stack(-1, 2) == 0 {
                self.scene.rings.add(at, 0.1, self.time);
            }
        }
    }
    /// The place on the water that one sees at a point of the picture, if that is water.
    fn wet(&self, at: [f64; 2]) -> Option<[f64; 2]> {
        let (from, way) = (self.eye.at, self.towards(at));
        let far = -from[1] / way[1];
        if !(0. ..110.).contains(&far) || march(&self.scene.near, from, way, far, |_| {}).is_some() {
            return None;
        }
        Some([from[0] + way[0] * far, from[2] + way[2] * far])
    }
    /// Where the eyes are.
    pub fn eye(&self) -> Eye {
        self.eye
    }
    /// What kind of room one is in, and its light, in words.
    pub fn about(&self) -> String {
        let at = [self.eye.at[0], self.eye.at[2]];
        let Some((block, id)) = self.maze.room_at(at) else { return "between rooms".into() };
        let room = &self.maze.plan(block).rooms[id];
        format!("{:?} {:?} on level {}", room.kind, room.mood, self.maze.level.deep)
    }

    /// Looks where a hand wants to look, and hands over to it if it wants to.
    fn obey(&mut self, m: &Moves, dt: f64) {
        if m.on == 0 {
            if self.show != self.chosen {
                self.pick(self.chosen);
            }
            return;
        }
        // whoever only taps does not take over
        let takes = m.turns() || m.travels() || m.zoom != 1. || m.tap[2] >= 2.;
        if takes && self.show != Show::Hand {
            let was = std::mem::replace(&mut self.show, Show::Hand);
            if was == Show::Pictures {
                self.goal = None;
                self.settle();
            } else {
                self.lead();
            }
        }
        if self.show != Show::Hand {
            return;
        }
        let [w, h] = self.scene.size().map(f64::from);
        let drag = suited(self.eye.fov, w / h) * controls::drag_length(w, h) / h;
        if m.held > 0 {
            self.spin = [0.; 2];
        }
        for i in 0..2 {
            self.spin[i] = (self.spin[i] + f64::from(m.flick[i]) * drag) * (-dt * 4.).exp();
        }
        self.eye.turn += f64::from(m.look[0]) * drag + self.spin[0] * dt;
        self.eye.up = clamp(self.eye.up + f64::from(m.look[1]) * drag + self.spin[1] * dt, -UP, UP);
        self.eye.fov = clamp(self.eye.fov / f64::from(m.zoom), 0.3, 1.35);
        if m.tap[2] >= 2. {
            self.go_there([m.tap[0], m.tap[1]].map(f64::from));
        }
    }

    /// The direction of a point of the picture, from 0 to 1 from the upper left.
    fn towards(&self, at: [f64; 2]) -> V3 {
        let eye = self.seen();
        let [w, h] = self.scene.size().map(f64::from);
        let ahead = ahead(eye.turn, eye.up);
        let right = norm(cross(ahead, [0., 1., 0.]));
        let high = (eye.fov / 2.).tan();
        let across = mul(right, (at[0] * 2. - 1.) * high * w / h);
        norm(add(ahead, add(across, mul(cross(right, ahead), (1. - at[1] * 2.) * high))))
    }
    /// Sends somebody to the place at a point of the picture.
    fn go_there(&mut self, at: [f64; 2]) {
        let way = self.towards(at);
        let ground = &self.scene.near;
        let from = self.body.eye();
        let far = march(ground, from, way, 140., |_| {}).unwrap_or(140.);
        // on the water, not on the bottom of it
        let far = if way[1] < 0. { far.min(-from[1] / way[1]) } else { far };
        let to = add(from, mul(way, (far - 2.5).max(0.)));
        let feet = self.body.at[1].max(1.);
        let taste = Taste { wade: 0.2, swim: 1.5 };
        self.route = Route::default();
        let Some(to) = footing(ground, [to[0], to[2]], feet) else { return };
        if let Some(way) = find(ground, self.body.at, to, taste, 9000) {
            self.route.join(ground, &way, feet);
        }
    }

    /// Goes where a hand wants to go, or on to where it has sent somebody.
    fn walk(&mut self, m: &Moves, dt: f64) {
        let (sin, cos) = self.eye.turn.sin_cos();
        let [right, on] = m.walk.map(f64::from);
        let mut want = [cos * right + sin * on, sin * right - cos * on];
        if m.travels() {
            self.route = Route::default();
        }
        self.route.pass([self.body.at[0], self.body.at[2]]);
        if let Some(next) = self.route.ahead(3.).filter(|_| self.route.left() > 1.) {
            let way = [next[0] - self.body.at[0], next[1] - self.body.at[2]];
            let long = way[0].hypot(way[1]).max(1e-6);
            want = way.map(|v| v / long * clamp(self.route.left() / 6., 0.3, 1.));
        }
        let pace = PACE * if m.run > 0 { RUN } else { 1. };
        self.body.step(&self.scene.near, want.map(|v| v * pace), dt);
        self.eye.at = self.body.eye();
    }

    fn stroll(&mut self, dt: f64) {
        let near = &self.scene.near;
        self.wander.light = self.wishes.light;
        let mut want = self.wander.step(&self.maze, near, &self.body, dt);
        // where there is no light yet nobody goes
        let next = [0, 1].map(|i| self.body.at[i * 2] + want[i] * 6.);
        if !near.lit(next) {
            want = [0.; 2];
        }
        self.body.step(near, want, dt);
        self.eye.at = self.body.eye();
        (self.eye.turn, self.eye.up) = (self.wander.gaze.turn, self.wander.gaze.up);
        self.eye.fov += (VIEW - self.eye.fov) * (1. - (-dt * 0.5).exp());
    }

    /// Finds the next picture.
    fn pictures(&mut self) {
        if self.goal.is_none() {
            self.picks.light = self.wishes.light;
            if let Some((maze, eye)) = self.picks.next() {
                self.goal = Some(Goal { maze, eye, show: Show::Pictures, soft: 2.8, waits: true });
            }
        }
    }

    /// Works on the light of what is near, and on that of the next place; and goes there once it is time.
    fn travel(&mut self, dt: f64) {
        let rays = self.scene.quality.pace * dt.min(0.1);
        let busy = self.scene.prepare(&self.maze, rays);
        self.scene.near.wake(dt / 1.5);
        let Some(goal) = &self.goal else {
            if self.show != Show::Pictures && self.scene.before == 0. {
                self.scene.no_next();
            }
            return;
        };
        let [w, h] = self.scene.size().map(f64::from);
        let eye = Eye { fov: suited(goal.eye.fov, w / h), ..goal.eye };
        if busy && goal.waits {
            return;
        }
        let ready = self.scene.prepare_next(&goal.maze, eye, rays * if goal.waits { 1. } else { 3. });
        if !ready || goal.waits && self.since < self.wishes.every || self.scene.before > 0. {
            return;
        }
        let Some(goal) = self.goal.take() else { return };
        self.scene.turn_over();
        (self.maze, self.eye, self.show, self.soft) = (goal.maze, goal.eye, goal.show, goal.soft);
        (self.since, self.spin) = (0., [0.; 2]);
        self.settle();
    }

    /// Lets the picture from before go, or the first one come out of the dark.
    fn develop(&mut self, dt: f64) {
        let scene = &mut self.scene;
        scene.ease = if scene.shown < 1. { 1. } else { 1. - (-dt * 1.6).exp() };
        if self.loaded {
            scene.shown = (scene.shown + dt / self.soft).min(1.);
        }
        if scene.before > 0. {
            if self.since == 0. {
                scene.ease = 1.;
            }
            scene.before = 1. - sstep(0., self.soft, self.since);
            if dt == 0. || scene.before < 0.002 {
                scene.dissolved();
            }
        }
    }

    pub fn resize(&mut self, size: [u32; 2]) {
        self.scene.resize(size);
        self.scene.eye = self.seen();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enough_is_seen_in_pictures_of_any_form() {
        let across = |fov: f64, aspect: f64| 2. * ((fov / 2.).tan() * aspect).atan();
        for aspect in [0.45, 0.56, 1., 1.6, 1.78, 2.4, 3.6] {
            let fov = suited(VIEW, aspect);
            let wide = across(fov, aspect);
            assert!((0.6..1.75).contains(&fov) && wide > 0.65 && wide < 2.4, "{aspect}: {fov} high, {wide} wide");
        }
        assert_eq!(suited(1., 1.78), 1.);
    }
}

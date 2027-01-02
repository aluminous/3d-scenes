//! What goes on in the scene, the same for the page and the wallpaper: somebody strolls through the maze, or it is shown in one
//! picture after the other, or a hand leads the way.

use crate::chance::Chance;
use crate::gpu::Gpu;
use crate::math::*;
use crate::maze::{Kind, Level, Maze, Mood, Place, LANDMARKS};
use crate::near::Maze as _;
use crate::path::{find, footing, Route, Taste};
use crate::picks::Picks;
use crate::ride::{Ride, Seat};
use crate::scene::{Eye, Quality, Scene, NEAREST};
use crate::site::{Slide, BORE};
use crate::solid::stack;
use crate::tiles::BLOCK;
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

/// Where everything stands, for a scene that is made again, with another quality for example.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    deep: i32,
    eye: Eye,
    /// What was chosen, and what is shown.
    chosen: Show,
    show: Show,
    light: Light,
    /// Of the clock that moves the water, and since this place came.
    time: f64,
    since: f64,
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

/// The end of a slide, one level farther down.
struct Below {
    maze: Maze,
    slide: Slide,
    /// What one sees of it first.
    eye: Eye,
    light: V3,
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
    /// The slide that somebody is in, and where it will end, as long as it does not lead there yet.
    ride: Option<Ride>,
    below: Option<Below>,
    /// Slides that begin in the room where somebody walks, and the one that a hand has sent them to.
    slides: (Option<Place>, Vec<Slide>),
    sent: Option<Slide>,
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

/// About how much light there is in a room.
fn light_in(maze: &Maze, (block, id): Place) -> V3 {
    match maze.plan(block).rooms[id].mood {
        Mood::Sun => [1.1, 1.08, 1.],
        Mood::Day => [0.75, 0.8, 0.8],
        Mood::Dull => [0.42, 0.46, 0.48],
        Mood::Bright => [0.6, 0.62, 0.6],
        Mood::Dim => [0.13, 0.12, 0.09],
        Mood::Glow => [0.04, 0.12, 0.14],
        Mood::Dark => [0.02, 0.02, 0.02],
    }
}

/// How high the view has to be so that enough is to be seen in a picture of another form. `fov`: for a wide one.
fn suited(fov: f64, aspect: f64) -> f64 {
    let much = if aspect < 1.2 { (1.2 / aspect).powf(0.45) } else { (1.9 / aspect.max(1.9)).powf(0.5) };
    2. * ((fov / 2.).tan() * much.min(1.8)).atan()
}

impl Stage {
    /// `luck`: any number, to begin somewhere else each time, in a room with that `light`. 0 for a good place to begin.
    pub fn new(
        gpu: Gpu,
        format: TextureFormat,
        quality: Quality,
        size: [u32; 2],
        luck: u64,
        light: Light,
        show: Show,
    ) -> Self {
        let seed = 7;
        let mut picks = Picks::new(seed, luck);
        picks.light = light;
        let (maze, eye) = if luck == 0 { picks.first() } else { picks.any() };
        let scene = Scene::new(gpu, format, quality, size, eye);
        let mut stage = Self {
            maze,
            seed,
            chosen: show,
            show,
            body: Body::flung(eye.at, [0.; 3]),
            wander: Wander::new(luck, eye.turn, eye.up),
            route: Route::default(),
            picks,
            goal: None,
            ride: None,
            below: None,
            slides: (None, vec![]),
            sent: None,
            eye,
            spin: [0.; 2],
            aside: [0.; 2],
            since: 0.,
            soft: 1.6,
            loaded: false,
            waded: 0.,
            touched: None,
            drops: (Chance::at(luck, &[91]), 6.),
            wishes: Wishes { light, ..Wishes::default() },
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
    /// What another stage needs to go on from here, and how it does so. Also only before anything is shown.
    pub fn leave(&self) -> Moment {
        let (chosen, show, light, time, since) = (self.chosen, self.show, self.wishes.light, self.time, self.since);
        if self.ride.is_none() {
            return Moment { deep: self.maze.level.deep, eye: self.eye, chosen, show, light, time, since };
        }
        // nobody can begin in the middle of a slide
        let Stand { deep, at, turn, up } = self.stand();
        let eye = Eye { at: [at[0], 1. + crate::walk::EYE, at[1]], turn, up, fov: VIEW };
        Moment { deep, eye, chosen, show, light, time, since }
    }
    pub fn go_on(&mut self, from: Moment) {
        self.time = from.time;
        // if something else is chosen by now, that counts: the first picture then is wherever one is
        (self.show, self.since) = match self.chosen {
            same if same == from.chosen => (from.show, from.since),
            other => (other, self.wishes.every),
        };
        let maze = Maze::new(Level { seed: self.seed, deep: from.deep });
        let light = self.wishes.light;
        let here = maze.room_at([from.eye.at[0], from.eye.at[2]]);
        if light != from.light && here.is_some_and(|(block, id)| light.likes(maze.plan(block).rooms[id].mood) < 1.) {
            // it has begun in a room of the kind that is wanted now
            return;
        }
        (self.maze, self.eye) = (maze, from.eye);
        self.scene.go(self.seen());
    }
    /// Where one is, or where one gets to if one is on the way there.
    pub fn stand(&self) -> Stand {
        let (maze, eye) = match (&self.below, &self.ride) {
            (Some(below), _) => (&below.maze, below.eye),
            (_, Some(ride)) => {
                let [x, z] = ride.out();
                (&self.maze, Eye { at: [x, 0., z], up: 0., ..self.eye })
            }
            _ => (&self.maze, self.eye),
        };
        let Eye { at, turn, up, .. } = eye;
        Stand { deep: maze.level.deep, at: [at[0], at[2]], turn: turn.rem_euclid(TAU), up }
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
        let at = [self.eye.at[0], self.eye.at[2]];
        self.scene.prepare(&self.maze, at, rays);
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
    /// Somebody would rather see such rooms from now on. If this is none of them, off to one.
    pub fn prefer(&mut self, light: Light) {
        self.wishes.light = light;
        let here = self.maze.room_at([self.eye.at[0], self.eye.at[2]]);
        if here.is_some_and(|(block, id)| light.likes(self.maze.plan(block).rooms[id].mood) < 1.) {
            self.elsewhere(0);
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
    /// Down a slide to the next level, from wherever one is.
    pub fn down(&mut self) {
        if !self.loaded || self.ride.is_some() {
            return;
        }
        let Some(below) = self.below([self.eye.at[0], self.eye.at[2]]) else { return };
        let luck = self.luck();
        self.goal = None;
        self.scene.keep();
        self.board(Ride::midway(self.eye.at, self.eye.turn, luck), below);
        (self.since, self.soft) = (0., 0.8);
    }
    /// Another number each time.
    fn luck(&mut self) -> u64 {
        self.drops.0.bits()
    }
    /// Which of [`LANDMARKS`] one is in, if it is one.
    pub fn hall(&self) -> Option<usize> {
        let (block, id) = self.maze.room_at([self.eye.at[0], self.eye.at[2]])?;
        let kind = self.maze.plan(block).rooms[id].kind;
        LANDMARKS.iter().position(|k| *k == kind)
    }
    /// Whether one is on the way to some other place that is not ready yet.
    pub fn awaits(&self) -> bool {
        self.ride.is_some() || self.goal.as_ref().is_some_and(|g| !g.waits)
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
            let was = [self.eye.turn, self.eye.up];
            self.obey(now.moves, now.dt);
            if let Some(ride) = &mut self.ride {
                ride.look([self.eye.turn - was[0], self.eye.up - was[1]]);
                self.slide(time);
            }
            match self.show {
                Show::Pictures => self.pictures(),
                _ if self.ride.is_some() => {}
                Show::Stroll => self.stroll(time),
                Show::Hand => self.walk(now.moves, now.dt),
            }
            self.since += time;
            self.time += time;
            self.scene.time = self.time;
            self.stir(now, time);
            // somebody who is in the water pushes away what floats there
            let wades = self.show != Show::Pictures && self.ride.is_none() && self.body.at[1] < -0.5;
            let who = wades.then(|| [self.body.at[0], self.body.at[2]]);
            self.scene.things.step(&self.scene.near, self.time, time, who);
        }
        self.scene.wind += (0.1 + 2.25 * self.wishes.waves - self.scene.wind) * soon;
        self.scene.damp += (2.5 * self.wishes.haze - self.scene.damp) * soon;
        self.travel(now.dt);
        self.develop(now.dt);
        self.scene.eye = self.seen();
        self.scene.hidden = self.ride.as_ref().is_some_and(|r| r.hidden());
        self.scene.tube = self.ride.as_ref().and_then(|r| r.tube(self.scene.near.base()));
        let way = ahead(self.scene.eye.turn, self.scene.eye.up);
        self.scene.nearest = self.ride.as_ref().and_then(|r| r.nearest(way)).unwrap_or(NEAREST);
    }

    /// Whatever moves the water: whoever wades through it, fingers, and drops from the ceilings.
    fn stir(&mut self, now: &Now, dt: f64) {
        if self.ride.is_some() {
            return;
        }
        let body = &self.body;
        let here = [body.at[0], body.at[2]];
        if self.show != Show::Pictures && dt > 0. {
            if body.splash > 0.9 {
                self.scene.wet = 1.;
            }
            if body.splash > 0. {
                self.scene.rings.add(here, 0.35 + 0.5 * body.splash, self.time);
                self.scene.things.stir(here, body.splash);
                // and whatever flew up comes down around it
                for i in 0..(body.splash * 5.) as i32 {
                    let chance = &mut self.drops.0;
                    let (a, far) = (chance.between(0., TAU), chance.between(4., 12.));
                    let at = [here[0] + a.sin() * far, here[1] + a.cos() * far];
                    self.scene.rings.add(at, 0.15, self.time + 0.25 + 0.12 * f64::from(i));
                }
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
                    self.scene.things.stir(at, 0.3);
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
        if self.ride.is_some() {
            return format!("on a slide on level {}", self.maze.level.deep);
        }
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
        if m.tap[2] >= 2. && self.ride.is_none() {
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
        let taste = Taste { wade: 0.2, swim: 1.5, dive: 17. };
        (self.route, self.sent) = (Route::default(), None);
        // into a slide?
        let end = add(from, mul(way, far));
        if let Some(place) = self.maze.room_at([end[0], end[2]]) {
            let slides = self.maze.sights(place).slides;
            self.sent = slides.into_iter().find(|s| s.leaves && len(sub(s.way.at(2.).at, end)) < 1.6 * BORE);
        }
        let to = self.sent.as_ref().map_or([to[0], to[2]], |s| s.front());
        let Some(to) = footing(ground, to, feet) else { return };
        if let Some(way) = find(ground, self.body.at, to, taste, 9000) {
            self.route.join(ground, &way);
        }
    }

    /// Goes where a hand wants to go, or on to where it has sent somebody.
    fn walk(&mut self, m: &Moves, dt: f64) {
        let (sin, cos) = self.eye.turn.sin_cos();
        let [right, on] = m.walk.map(f64::from);
        let mut want = [cos * right + sin * on, sin * right - cos * on];
        if m.travels() {
            (self.route, self.sent) = (Route::default(), None);
        }
        let [x, _, z] = self.body.at;
        self.route.pass(self.body.at);
        if let Some(next) = self.route.next(&self.scene.near, self.body.at).filter(|_| self.route.left() > 1.) {
            let way = [next[0] - x, next[1] - z];
            let long = way[0].hypot(way[1]).max(1e-6);
            want = way.map(|v| v / long * clamp(self.route.left() / 6., 0.3, 1.));
        }
        let pace = PACE * if m.run > 0 { RUN } else { 1. };
        self.body.step(&self.scene.near, want.map(|v| v * pace), dt);
        self.eye.at = self.body.eye();
        if let Some(slide) = self.met(want) {
            self.enter(slide);
        }
    }
    /// The slide that somebody walks into who wants to go this way, or that they have been sent to.
    fn met(&mut self, want: [f64; 2]) -> Option<Slide> {
        let at = [self.body.at[0], self.body.at[2]];
        let near = |s: &Slide| (s.front()[0] - at[0]).hypot(s.front()[1] - at[1]) < 2.2;
        if self.sent.as_ref().is_some_and(near) {
            return self.sent.take();
        }
        let here = self.maze.room_at(at);
        if self.slides.0 != here {
            let all = here.map(|h| self.maze.sights(h).slides).unwrap_or_default();
            self.slides = (here, all.into_iter().filter(|s| s.leaves).collect());
        }
        let into = |s: &Slide| {
            let way = s.way.steps[0].way;
            want[0] * way[0] + want[1] * way[2] > 0.6
        };
        self.slides.1.iter().find(|s| near(s) && into(s)).cloned()
    }

    /// Climbs into a slide.
    fn enter(&mut self, slide: Slide) {
        let at = slide.way.steps[0].at;
        let Some(below) = self.below([at[0], at[2]]) else { return };
        let light = self.maze.room_at(slide.front()).map_or([0.5; 3], |place| light_in(&self.maze, place));
        let from = Seat { at: self.eye.at, turn: self.eye.turn, up: self.eye.up, roll: 0. };
        let luck = self.luck();
        self.board(Ride::new(&slide, from, light, luck), below);
    }
    fn board(&mut self, ride: Ride, below: Below) {
        (self.ride, self.below, self.sent) = (Some(ride), Some(below), None);
        (self.route, self.spin) = (Route::default(), [0.; 2]);
        self.wander.forget();
    }
    /// Where a slide ends that begins here, x and z.
    fn below(&self, at: [f64; 2]) -> Option<Below> {
        let maze = Maze::new(Level { seed: self.seed, deep: self.maze.level.deep + 1 });
        let block = at.map(|v| (v / f64::from(BLOCK)).floor() as i32);
        let plan = maze.plan(block);
        // the great slides if they are there, otherwise the one that every block has
        let mut rooms: Vec<_> = (0..plan.rooms.len()).collect();
        rooms.retain(|&i| matches!(plan.rooms[i].kind, Kind::Slides | Kind::Landing));
        rooms.sort_by_key(|&i| plan.rooms[i].kind != Kind::Slides);
        let mut slides = Vec::new();
        for id in rooms {
            slides.extend(maze.sights((block, id)).slides.into_iter().filter(|s| !s.leaves).map(|s| (s, id)));
        }
        let first = slides.first()?.1;
        slides.retain(|s| s.1 == first);
        // the same slide always leads to the same place
        let which = (at[0] + at[1]).abs() as usize % slides.len();
        let (slide, id) = slides.swap_remove(which);
        let end = slide.way.end();
        let [turn, up] = turns(end.way);
        let light = light_in(&maze, (block, id));
        Some(Below { maze, slide, eye: Eye { at: end.at, turn, up, fov: VIEW * 1.1 }, light })
    }
    /// Slides on for a while, and out into the water.
    fn slide(&mut self, dt: f64) {
        let Some(ride) = &mut self.ride else { return };
        let out = ride.step(dt);
        let seat = ride.seat();
        (self.eye.at, self.eye.turn, self.eye.up, self.scene.roll) = (seat.at, seat.turn, seat.up, seat.roll);
        // the faster the wider
        let speed = ride.speed();
        self.eye.fov += (VIEW * (1. + 0.12 * sstep(10., 38., len(speed))) - self.eye.fov) * (1. - (-dt * 2.).exp());
        if out {
            self.ride = None;
            self.body = Body::flung(self.eye.at, speed);
            self.lead();
            // whoever has come out of there looks back at it
            self.wander.rest(add(self.eye.at, [0., -1.5, 0.]), 6.);
        }
    }
    /// Makes the place ready where the slide ends, and leads it there as soon as there is light.
    fn go_down(&mut self, rays: f64) {
        let Some(ride) = &mut self.ride else { return };
        let Some(below) = &self.below else {
            self.scene.prepare(&self.maze, ride.out(), rays);
            return;
        };
        let ready = self.scene.prepare_next(&below.maze, below.eye, rays * 3.);
        if !ready || !ride.hidden() {
            return;
        }
        let Some(below) = self.below.take() else { return };
        self.scene.slip_over();
        self.scene.no_next();
        self.scene.stay(false);
        ride.join(&below.slide, below.light);
        self.maze = below.maze;
        // counted from there one is somewhere else now
        let seat = ride.seat();
        (self.eye.at, self.eye.turn) = (seat.at, seat.turn);
    }

    fn stroll(&mut self, dt: f64) {
        if let Some(slide) = self.wander.slides() {
            return self.enter(slide);
        }
        let near = &self.scene.near;
        self.wander.light = self.wishes.light;
        self.wander.sees = self.scene.things.toy(near, self.eye.at);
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
            if let Some((maze, eye)) = self.picks.seek() {
                self.goal = Some(Goal { maze, eye, show: Show::Pictures, soft: 2.8, waits: true });
            }
        }
    }

    /// Works on the light of what is near, and on that of the next place; and goes there once it is time.
    fn travel(&mut self, dt: f64) {
        let rays = self.scene.quality.pace * dt.min(0.1);
        self.scene.near.wake(dt / 1.5);
        if self.ride.is_some() && self.goal.is_none() {
            return self.go_down(rays);
        }
        // whoever is in a slide is nowhere
        let at = [self.eye.at[0], self.eye.at[2]];
        let busy = self.ride.is_none() && self.scene.prepare(&self.maze, at, rays);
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
        (self.ride, self.below) = (None, None);
        (self.maze, self.eye, self.show, self.soft) = (goal.maze, goal.eye, goal.show, goal.soft);
        (self.since, self.spin) = (0., [0.; 2]);
        self.settle();
    }

    /// Lets the picture from before go, or the first one come out of the dark.
    fn develop(&mut self, dt: f64) {
        if self.ride.is_none() {
            self.scene.roll *= (-dt * 5.).exp();
        }
        let scene = &mut self.scene;
        scene.wet = if dt == 0. { 0. } else { (scene.wet - dt / 1.6).max(0.) };
        scene.ease = if scene.shown < 1. { 1. } else { 1. - (-dt * 1.6).exp() };
        if self.loaded {
            // a wallpaper that is looked at again must not begin with a black picture
            scene.shown = if dt == 0. { 1. } else { (scene.shown + dt / self.soft).min(1.) };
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

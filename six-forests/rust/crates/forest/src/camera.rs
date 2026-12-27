//! A director that composes and cuts shots, plus walking and flying by hand.
//!
//! A heading of 0 looks along +z and a quarter turn looks along +x. Distances are in metres.
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

use glam::{DVec2, DVec3, dvec2, dvec3};
use grow::noise::{Rng, clamp01, lerp, smooth};
use grow::species::{self, NT, kind, trees};
use grow::world::{BIOMES, Glade, HALF, TrailPoint, World};

use crate::state::ease;

/// Height of the eye when walking.
const EYE: f64 = 1.7;
/// Up to this far above the ground one can step down on foot. From higher up a walk begins on the trail.
const STEP_DOWN: f64 = 6.0;
/// Radians that the view turns for each pixel of a drag, and the pixels a second that a held key stands for.
const DRAG: f64 = 0.0042;
const TURN: f64 = 470.0;
/// How far from the middle of the lake one can go by hand.
const EDGE: f64 = 640.0;
/// Where the tour goes after each country: the next one round the lake.
const NEXT_BIOME: [usize; 6] = [1, 4, 3, 0, 5, 2];

fn heading_of(d: DVec3) -> f64 {
    d.x.atan2(d.z)
}

pub(crate) fn facing(heading: f64) -> DVec3 {
    dvec3(heading.sin(), 0.0, heading.cos())
}

fn on_circle(angle: f64) -> DVec3 {
    dvec3(angle.cos(), 0.0, angle.sin())
}

// ---------------------------------------------------------------------------------------------------- looking around

/// A plant or stone, as far as the camera has to mind it.
struct Thing {
    kind: usize,
    foot: DVec3,
    size: f64,
    turn: f64,
    /// Metres it leans sideways for each metre of height.
    lean: f64,
}

impl From<&[f32; 8]> for Thing {
    fn from(d: &[f32; 8]) -> Self {
        let [x, y, z, size, turn, _, snow_and_lean, kind] = d.map(f64::from);
        Thing { kind: kind as usize, foot: dvec3(x, y, z), size, turn, lean: snow_and_lean.floor() * 0.01 }
    }
}

impl Thing {
    /// Radius of the trunk at the height of the eye, for trees.
    fn trunk(&self) -> f64 {
        let t = &trees()[self.kind];
        (t.r * if t.stems > 1 { 1.9 } else { 1.15 } + 0.03) * self.size
    }

    fn is_boulder(&self) -> bool {
        self.kind == kind::BOULDER || (kind::ROCK..=kind::ROCK3).contains(&self.kind)
    }
}

/// Everything in the cells that come within `r` of a place.
fn things_near(world: &World, x: f64, z: f64, r: f64) -> impl Iterator<Item = Thing> {
    let cells = &world.cells;
    let cell = |v: f64| (((v + HALF) / cells.size).max(0.0) as usize).min(cells.n - 1);
    let (first, last) = (cell(x - r), cell(x + r));
    (cell(z - r)..=cell(z + r)).flat_map(move |row| {
        let at = |column: usize| cells.start[row * cells.n + column] as usize;
        cells.data[at(first)..at(last + 1)].iter().map(Thing::from)
    })
}

/// Whether something `wide` across, standing off by (x, z), reaches within `view` radians of `heading`.
fn in_view(x: f64, z: f64, heading: f64, view: f64, wide: f64) -> bool {
    let off = (x.atan2(z) - heading).abs() % TAU;
    off.min(TAU - off) < view + wide.atan2(x.hypot(z))
}

/// How far a boulder or a bush leaves the view open.
fn past_stone(thing: &Thing, eye: DVec3, heading: f64) -> f64 {
    let bush = [kind::REED, kind::SHRUB, kind::SHRUB2].contains(&thing.kind);
    if !bush && !thing.is_boulder() {
        return f64::INFINITY;
    }
    let (wide, tall) = if bush { (0.7, 1.4) } else { (1.25, 1.0) };
    let wide = thing.size * wide;
    let below = thing.foot.y + thing.size * tall < eye.y - 0.2;
    let (x, z) = (thing.foot.x - eye.x, thing.foot.z - eye.z);
    let d = x.hypot(z);
    if d < if below { wide * 0.8 } else { wide + 1.2 } {
        0.0
    } else if !below && in_view(x, z, heading, 0.6, wide) {
        d - wide
    } else {
        f64::INFINITY
    }
}

/// How far a tree leaves the view open: its trunk, and its boughs where they hang low.
fn past_tree(thing: &Thing, eye: DVec3, heading: f64) -> f64 {
    let species = &trees()[thing.kind];
    let up = eye.y - thing.foot.y + 0.5;
    let lean = thing.lean * up;
    let x = thing.foot.x + thing.turn.cos() * lean - eye.x;
    let z = thing.foot.z - thing.turn.sin() * lean - eye.z;
    let d = x.hypot(z);
    let trunk = thing.trunk();
    if d < 1.1 + trunk {
        return 0.0;
    }
    let lowest = match species.kind {
        species::Kind::Conifer => species.start,
        species::Kind::Broad => species.y0,
    };
    let hangs_low = lowest * species.h * thing.size < up + 1.5;
    let wide = if hangs_low { species.cr * thing.size * 0.8 } else { trunk * 1.3 };
    if in_view(x, z, heading, 0.72, wide) { (d - wide).max(0.0) } else { f64::INFINITY }
}

/// How far the view is clear of banks, boulders, trunks and low branches from `eye` towards `heading`, up to `reach`.
pub fn open(world: &World, eye: DVec3, heading: f64, reach: f64) -> f64 {
    let mut clear = reach;
    for turn in [-0.62, -0.3, 0.0, 0.3, 0.62] {
        let ahead = facing(heading + turn);
        for d in [1.2, 2.5, 4.0, 6.0, 9.0] {
            let steep = eye.y + 0.3 + d * 0.45;
            if d < clear && world.height_at(eye.x + ahead.x * d, eye.z + ahead.z * d) > steep {
                clear = d * 0.6;
            }
        }
    }
    for thing in things_near(world, eye.x, eye.z, reach + 4.0) {
        let past = if thing.kind < NT { past_tree } else { past_stone };
        clear = clear.min(past(&thing, eye, heading));
    }
    clear
}

/// Distance to the first ground, water or trunk in direction `d`.
pub fn ray(world: &World, from: DVec3, d: DVec3) -> f64 {
    const FAR: f64 = 220.0;
    let mut hit = FAR;
    let mut t = 0.6;
    while t < FAR {
        let p = from + d * t;
        if p.y < world.height_at(p.x, p.z).max(0.0) {
            hit = t;
            break;
        }
        t += (t * 0.035).max(0.3);
    }
    let level = d.x.hypot(d.z);
    if level > 0.05 {
        for thing in things_near(world, from.x + d.x * 25.0, from.z + d.z * 25.0, 45.0).filter(|t| t.kind < NT) {
            let (x, z) = (thing.foot.x - from.x, thing.foot.z - from.z);
            let along = (x * d.x + z * d.z) / (level * level);
            if along < 0.0 || along > hit {
                continue;
            }
            let trunk = thing.trunk();
            let aside = dvec2(x - d.x * along, z - d.z * along).length_squared();
            let up = from.y + d.y * along - thing.foot.y;
            if aside < trunk * trunk * 1.6 && up < thing.size * trees()[thing.kind].h * 0.6 {
                hit = along - trunk;
            }
        }
    }
    hit.max(0.4)
}

// --------------------------------------------------------------------------------------------------------- the trail

/// The place `s` points along the trail, which is a closed loop.
fn trail_at(world: &World, s: f64) -> DVec3 {
    let n = world.trail.len();
    let s = (s % n as f64 + n as f64) % n as f64;
    let i = s as usize;
    let place = |p: &TrailPoint| dvec3(p.x, p.y, p.z);
    place(&world.trail[i]).lerp(place(&world.trail[(i + 1) % n]), s.fract())
}

/// The same with the bends and bumps of a few metres ironed out.
fn smooth_trail(world: &World, s: f64) -> DVec3 {
    (-4..=4).map(|k| trail_at(world, s + k as f64 * 1.2)).sum::<DVec3>() / 9.0
}

/// Which way along the trail leads towards the light: 1 onwards or -1 back, and the heading there.
fn towards_light(point: &TrailPoint, sun: DVec3) -> (f64, f64) {
    if (point.a - heading_of(sun)).cos() >= 0.0 { (1.0, point.a) } else { (-1.0, point.a + PI) }
}

// --------------------------------------------------------------------------------------------------------- the shots

/// The kinds of shot the tour is cut from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Dolly,
    Creep,
    Up,
    Long,
    Glade,
    Shore,
    Lake,
    Aerial,
}

/// How a kind of shot is taken.
pub struct Setup {
    pub title: &'static str,
    pub seconds: f64,
    /// Focal length in millimetres, and f-number.
    pub focal: f64,
    pub f: f64,
}

impl Kind {
    pub const ALL: [Kind; 8] = {
        use Kind::*;
        [Dolly, Creep, Up, Long, Glade, Shore, Lake, Aerial]
    };

    pub fn setup(self) -> Setup {
        let (title, seconds, focal, f) = match self {
            Kind::Dolly => ("trail dolly", 13.0, 24.0, 4.0),
            Kind::Creep => ("low creep", 11.0, 32.0, 1.8),
            Kind::Up => ("canopy, looking up", 11.0, 16.0, 11.0),
            Kind::Long => ("long lens", 10.0, 72.0, 2.0),
            Kind::Glade => ("into the glade", 12.0, 24.0, 11.0),
            Kind::Shore => ("along the shore", 13.0, 22.0, 8.0),
            Kind::Lake => ("across the lake", 13.0, 28.0, 9.0),
            Kind::Aerial => ("aerial", 14.0, 26.0, 8.0),
        };
        Setup { title, seconds, focal, f }
    }
}

/// Where the camera is at one moment of a shot, what it looks at, and how far away the lens is focused.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub eye: DVec3,
    pub target: DVec3,
    pub focus: f64,
}

/// A place on the trail to film from: the point, which way is onwards (1 or -1), and the heading that way.
#[derive(Clone, Copy, Debug)]
struct Spot {
    s: f64,
    way: f64,
    heading: f64,
}

/// The way the camera moves.
#[derive(Clone, Copy, Debug)]
enum Path {
    Dolly { spot: Spot, rise: f64 },
    Creep(Spot),
    Up(Spot),
    Long(Spot),
    Glade { glade: Glade, side: f64, heading: f64, slope: f64 },
    Shore { from: DVec3, along: DVec3 },
    Lake { angle: f64, target: DVec3 },
    Aerial { centre: DVec3, radius: f64, height: f64, angle: f64 },
}

impl Path {
    /// `u` runs from 0 to 1 over the shot, `sec` counts its seconds.
    fn at(&self, world: &World, u: f64, sec: f64) -> Look {
        let up = |y: f64| DVec3::Y * y;
        match *self {
            Path::Dolly { spot: Spot { s, way, .. }, rise } => {
                let s = s + way * sec * 1.15;
                let target = smooth_trail(world, s + way * 13.0) + up(rise);
                Look { eye: smooth_trail(world, s) + up(1.75), target, focus: 16.0 }
            }
            Path::Creep(Spot { s, way, heading }) => {
                let s = s + way * sec * 0.42;
                let mut eye = smooth_trail(world, s) + dvec3(heading.cos(), 0.0, -heading.sin()) * 1.1;
                // at the height of the path, or beside the planks each bend of the boardwalk would make it hop
                eye.y = eye.y.max(world.height_at(eye.x, eye.z)).max(0.0) + 0.42;
                Look { eye, target: smooth_trail(world, s + way * 7.0) + up(0.95), focus: lerp(2.6, 6.0, u) }
            }
            Path::Up(Spot { s, heading, .. }) => {
                let eye = smooth_trail(world, s) + up(1.5);
                let (heading, pitch) = (heading + u * 0.7 - 0.35, lerp(0.62, 1.12, smooth(0.0, 1.0, u)));
                Look { eye, target: eye + (facing(heading) * pitch.cos() + up(pitch.sin())) * 20.0, focus: 18.0 }
            }
            Path::Long(Spot { s, way, .. }) => {
                let mut target = smooth_trail(world, s + way * 24.0) + up(2.4);
                target.x += lerp(-1.6, 1.6, u);
                let focus = lerp(9.0, 25.0, smooth(0.25, 0.75, u));
                Look { eye: smooth_trail(world, s + way * u * 0.8) + up(1.6), target, focus }
            }
            Path::Glade { glade, side, heading, slope } => {
                let eye = glade_edge(world, &glade, heading, side, u);
                Look { eye, target: eye + (facing(heading) + up(slope)) * 20.0, focus: 8.0 }
            }
            Path::Shore { from, along } => {
                let mut eye = from + along * u * 1.6;
                eye.y = world.height_at(eye.x, eye.z).max(0.0) + 0.95 + u * 0.25;
                Look { eye, target: eye + along * 20.0 + up(3.4), focus: 9.0 }
            }
            Path::Lake { angle, target } => {
                Look { eye: on_circle(angle + u * 0.16) * 38.0 + up(1.05 + u * 0.9), target, focus: 70.0 }
            }
            Path::Aerial { centre, radius, height, angle } => {
                let out = on_circle(angle + u * 0.42);
                let mut eye = centre + out * radius;
                eye.y = height + u * 7.0;
                Look { eye, target: centre - out * 45.0 + up(5.0), focus: 90.0 }
            }
        }
    }
}

/// A place on the shaded side of a clearing, `side` radians round from straight across the light. It drifts sideways as
/// `u` goes from 0 to 1.
fn glade_edge(world: &World, glade: &Glade, heading: f64, side: f64, u: f64) -> DVec3 {
    let back = facing(heading + side) * glade.r * 0.74;
    let drift = dvec3(heading.cos(), 0.0, -heading.sin()) * (u - 0.5) * 1.5;
    let p = dvec3(glade.x, 0.0, glade.z) - back + drift;
    p + DVec3::Y * (world.ground(p.x, p.z).max(0.0) + 1.2)
}

/// One take of the tour.
#[derive(Clone, Debug)]
pub struct Shot {
    pub kind: Kind,
    /// Seconds since it began.
    pub age: f64,
    path: Path,
}

impl Shot {
    pub fn at(&self, world: &World, age: f64) -> Look {
        self.path.at(world, clamp01(age / self.kind.setup().seconds), age)
    }

    /// How far the view stays clear through the whole shot.
    fn clearance(&self, world: &World) -> f64 {
        let seconds = self.kind.setup().seconds;
        [0.0, 0.25, 0.5, 0.75, 1.0].into_iter().fold(f64::INFINITY, |clear, u| {
            let Look { eye, target, .. } = self.at(world, u * seconds);
            clear.min(open(world, eye, heading_of(target - eye), 6.0))
        })
    }
}

// ----------------------------------------------------------------------------------------------------------- the rig

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    Tour,
    Walk,
    Fly,
}

/// What a held key does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Forward,
    Back,
    Left,
    Right,
    Up,
    Down,
    Fast,
    LookLeft,
    LookRight,
}

/// Focal length in millimetres and f-number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lens {
    pub focal: f64,
    pub f: f64,
}

/// Where the tour has got to.
#[derive(Clone, Copy, Debug, Default)]
pub struct Tour {
    pub biome: usize,
    /// The first, second or third shot there.
    pub step: usize,
    /// Take this kind of shot next, whatever its turn.
    pub force: Option<Kind>,
}

/// The camera and whoever moves it.
pub struct Rig {
    pub pos: DVec3,
    pub yaw: f64,
    pub pitch: f64,
    pub roll: f64,
    pub focal: f64,
    pub f: f64,
    pub focus: f64,
    /// Brightness of the whole picture, for fading between shots.
    pub black: f64,
    /// Name of the country and the shot, while on tour.
    pub caption: String,
    /// The camera has just jumped to another place.
    pub cut: bool,

    /// Changed with `take`.
    pub mode: Mode,
    pub tour: Tour,
    /// Stay in this country on tour, and do not go on to the next one.
    pub home: Option<usize>,
    /// Hold every shot of the tour where it begins, until `next_view`.
    pub still: bool,
    /// The lens in use when moving by hand, and the distance it holds if someone has chosen one.
    pub lens: Lens,
    pub manual_focus: Option<f64>,
    /// Thumbstick: right and back, -1 to 1.
    pub stick: DVec2,
    /// For choosing shots: the sun is low, and where along the horizon the sky glows.
    pub dusk: bool,
    pub glow: DVec3,

    world: Arc<World>,
    rng: Rng,
    shot: Option<Shot>,
    held: [bool; 9],
    /// Someone has put the camera in another place since the last picture.
    moved: bool,
    /// Radians still to turn, and speed.
    turn: DVec2,
    vel: DVec3,
    /// Phase of the footsteps.
    steps: f64,
}

impl Rig {
    /// `seed` decides which shots the tour takes.
    pub fn new(world: Arc<World>, seed: u32) -> Self {
        Rig {
            pos: dvec3(0.0, 20.0, 0.0),
            yaw: 0.0,
            pitch: 0.0,
            roll: 0.0,
            focal: 28.0,
            f: 4.0,
            focus: 12.0,
            black: 1.0,
            caption: String::new(),
            cut: false,
            mode: Mode::Tour,
            tour: Tour::default(),
            home: None,
            still: false,
            lens: Lens { focal: 28.0, f: 4.0 },
            manual_focus: None,
            stick: DVec2::ZERO,
            dusk: false,
            glow: DVec3::X,
            world,
            rng: Rng::new(seed),
            shot: None,
            held: [false; 9],
            moved: false,
            turn: DVec2::ZERO,
            vel: DVec3::ZERO,
            steps: 0.0,
        }
    }

    pub fn set_world(&mut self, world: Arc<World>) {
        self.world = world;
        self.shot = None;
        if self.mode == Mode::Walk {
            self.stand_on_trail(self.pos.x, self.pos.z, EYE); // or one might wake up inside a hill
        }
    }

    /// Where the camera faces.
    pub fn dir(&self) -> DVec3 {
        facing(self.yaw) * self.pitch.cos() + DVec3::Y * self.pitch.sin()
    }

    fn aim(&mut self, target: DVec3) {
        let d = target - self.pos;
        self.yaw = heading_of(d);
        self.pitch = d.y.atan2(d.x.hypot(d.z));
    }

    /// Moves on by `dt` seconds. `sun` is the direction of the key light; `calm` keeps the tour's camera in place.
    pub fn update(&mut self, dt: f64, sun: DVec3, calm: bool) {
        self.cut = std::mem::take(&mut self.moved);
        if self.mode == Mode::Tour {
            self.follow_shot(dt, sun, calm || self.still);
        } else {
            self.follow_hand(dt);
        }
    }

    // ---- the tour

    fn follow_shot(&mut self, dt: f64, sun: DVec3, still: bool) {
        let running = self.shot.take().filter(|s| s.age <= s.kind.setup().seconds);
        let mut shot = running.unwrap_or_else(|| self.next_shot(sun));
        let age = shot.age;
        let look = shot.at(&self.world, age);
        self.pos = look.eye;
        self.focus = look.focus;
        self.aim(look.target);
        // a hand on the camera
        self.yaw += (age * 0.61).sin() * 0.0035;
        self.pitch += (age * 0.83 + 1.0).sin() * 0.0028;
        self.roll = (age * 0.47).sin() * 0.0025;
        if still {
            self.black = 1.0;
        } else {
            let left = shot.kind.setup().seconds - age;
            self.black = smooth(0.0, 0.7, age) * smooth(0.0, 0.6, left);
            shot.age += dt;
        }
        self.shot = Some(shot);
    }

    /// Composes the next shot of the tour. If a trunk or a boulder stands in the lens it looks for a better spot.
    pub fn next_shot(&mut self, sun: DVec3) -> Shot {
        let mut forced = self.tour.force.take();
        let mut attempt = 0;
        let shot = loop {
            let spot = self.trail_spot(sun);
            let its_turn = self.draw_kind();
            let kind = forced.unwrap_or(its_turn);
            let Some(path) = self.compose(kind, spot, sun, attempt) else {
                forced = Some(Kind::Up); // there is no clearing here
                attempt = 0;
                continue;
            };
            let shot = Shot { kind, age: 0.0, path };
            if kind == Kind::Aerial || attempt >= 6 || shot.clearance(&self.world) >= 1.5 {
                break shot;
            }
            let give_up = attempt > if kind == Kind::Shore { 1 } else { 3 };
            forced = Some(if give_up { Kind::Dolly } else { kind });
            attempt += 1;
        };
        self.cut_to(shot.kind);
        shot
    }

    fn cut_to(&mut self, kind: Kind) {
        let Setup { title, focal, f, .. } = kind.setup();
        self.caption = format!("{}, {title}", BIOMES[self.tour.biome].name);
        self.focal = focal;
        self.f = f;
        self.cut = true;
        self.tour.step += 1;
        if self.tour.step >= 3 {
            self.tour.step = 0;
            self.tour.biome = self.home.unwrap_or(NEXT_BIOME[self.tour.biome]);
        }
    }

    /// Somewhere on the trail near the middle of the country, facing towards the light.
    fn trail_spot(&mut self, sun: DVec3) -> Spot {
        let (world, site) = (&self.world, &self.world.sites[self.tour.biome]);
        let s = world.trail_near(site.x, site.z) as f64 + (self.rng.next() - 0.5) * 90.0;
        let nearest = (s + 0.5).floor().rem_euclid(world.trail.len() as f64) as usize;
        let (way, heading) = towards_light(&world.trail[nearest], sun);
        Spot { s, way, heading }
    }

    /// Draws the kind of shot whose turn it is: first along the trail, then something close, then a wide view.
    fn draw_kind(&mut self) -> Kind {
        let biome = self.tour.biome;
        let mut close = [Kind::Up, Kind::Long, Kind::Creep, Kind::Glade, Kind::Glade][(self.rng.next() * 5.0) as usize];
        let (shore, lake) = if self.dusk { (0.4, 0.95) } else { (0.25, 0.45) };
        let wide = if self.rng.next() < shore && self.world.shores[biome].q > 2.0 {
            Kind::Shore
        } else if self.rng.next() < lake && biome != 0 {
            Kind::Lake
        } else {
            Kind::Aerial
        };
        if biome == 4 {
            close = if self.rng.next() < 0.5 { Kind::Creep } else { Kind::Long }; // the swamp has no clearings
        }
        [Kind::Dolly, close, wide][self.tour.step]
    }

    /// Finds the place and the movement for a shot; nothing if the country has no clearing to stand in.
    fn compose(&mut self, kind: Kind, spot: Spot, sun: DVec3, attempt: usize) -> Option<Path> {
        let biome = self.tour.biome;
        Some(match kind {
            Kind::Dolly => Path::Dolly { spot, rise: if biome == 0 { 4.2 } else { 2.6 } },
            Kind::Creep => Path::Creep(spot),
            Kind::Up => Path::Up(spot),
            Kind::Long => Path::Long(spot),
            Kind::Glade => return self.compose_glade(sun),
            Kind::Shore => self.compose_shore(attempt),
            Kind::Lake => {
                let site = &self.world.sites[biome];
                let angle = site.a + PI + (self.rng.next() - 0.5) * 0.7;
                Path::Lake { angle, target: dvec3(site.x * 0.62, 15.0 + BIOMES[biome].base * 0.3, site.z * 0.62) }
            }
            Kind::Aerial => self.compose_aerial(),
        })
    }

    /// Stands at the shaded edge of a clearing and looks into the light.
    fn compose_glade(&mut self, sun: DVec3) -> Option<Path> {
        let world = &self.world;
        let heading = heading_of(sun);
        let slope = (clamp01(sun.y).asin() * 0.62).clamp(0.07, 0.40).tan();
        let ahead = facing(heading) + DVec3::Y * 0.02;
        let mut best = (0.0, None);
        for &glade in &world.glades[self.tour.biome * 4..][..4] {
            for side in [0.0, 0.5, -0.5] {
                let eye = |u: f64| glade_edge(world, &glade, heading, side, u);
                let middle = eye(0.5);
                if world.height_at(middle.x, middle.z) < 0.4 {
                    continue;
                }
                let clear = [0.0, 0.5, 1.0].map(|u| open(world, eye(u), heading, 10.0));
                let clear = clear.into_iter().fold(f64::INFINITY, f64::min);
                let score = ray(world, middle, ahead).min(50.0) * 0.5 + clear * 6.0 + self.rng.next() * 12.0;
                if score > best.0 {
                    best = (score, Some(Path::Glade { glade, side, heading, slope }));
                }
            }
        }
        best.1
    }

    /// Knee-deep among the boulders, looking along the bank to where the sky is brightest. Each new attempt takes the
    /// next best place.
    fn compose_shore(&self, attempt: usize) -> Path {
        let shore = &self.world.shores[self.tour.biome];
        let out = on_circle(shore.a);
        let mut places = Vec::with_capacity(2 * 4 * 7);
        for side in [1.0, -1.0] {
            let along = (dvec3(-out.z, 0.0, out.x) * side + out * 0.22).normalize();
            for depth in [1.8, 3.2, 5.0, 7.5] {
                for step in [15.0, 10.0, 5.0, 0.0, -5.0, -10.0, -15.0] {
                    let foot = dvec3(shore.x, 0.0, shore.z) - out * depth - along * step;
                    let bed = self.world.height_at(foot.x, foot.z).max(0.0);
                    let from = foot + DVec3::Y * (bed + 1.0);
                    let score = along.dot(self.glow) * 0.8 + self.judge_shore(from, along)
                        - f64::abs(step) * 0.03
                        - depth * 0.09
                        - bed;
                    places.push((score, Path::Shore { from, along }));
                }
            }
        }
        places.sort_by(|a, b| b.0.total_cmp(&a.0));
        places[attempt].1
    }

    /// How good the view along a bank is: about half water, and nothing close by in the way.
    fn judge_shore(&self, eye: DVec3, along: DVec3) -> f64 {
        let heading = heading_of(along);
        let is_wet = |turn: f64, d: f64| {
            let p = eye + facing(heading + turn) * d;
            self.world.height_at(p.x, p.z) < -0.05
        };
        let turns = [-0.5, -0.25, 0.0, 0.25, 0.5].into_iter();
        let wet = turns.flat_map(|turn| [4.0, 8.0, 14.0, 24.0].map(|d| is_wet(turn, d))).filter(|&wet| wet).count();
        let clear = |eye: DVec3| open(&self.world, eye, heading, 14.0);
        let clear = clear(eye).min(clear(eye + along * 1.6));
        let water = (wet as f64 - 10.0).abs() * 0.17 + if wet < 5 { 5.0 } else { 0.0 };
        if clear < 2.0 { -9.0 - water } else { clear.min(6.0) * 0.2 - water }
    }

    /// Circles over the country, higher where the trees are tall.
    fn compose_aerial(&mut self) -> Path {
        let (above, radius) = match self.tour.biome {
            0 => (74.0, 120.0),
            3 => (44.0, 92.0),
            _ => (34.0, 92.0),
        };
        let (world, site) = (&self.world, &self.world.sites[self.tour.biome]);
        let angle = self.rng.next() * TAU;
        let ground = |k: i32| {
            let out = on_circle(angle + k as f64 * 0.06) * radius;
            world.height_at(site.x + out.x, site.z + out.z).max(0.0)
        };
        let height = (0..8).map(ground).sum::<f64>() / 8.0 + above;
        Path::Aerial { centre: dvec3(site.x, world.height_at(site.x, site.z), site.z), radius, height, angle }
    }

    // ---- by hand

    /// Puts the camera at one exact place and keeps it there until someone moves it.
    pub fn hold(&mut self, pos: DVec3, yaw: f64, pitch: f64, lens: Lens, focus: f64) {
        self.take(Mode::Fly);
        self.release_all();
        self.turn = DVec2::ZERO;
        (self.pos, self.yaw, self.pitch) = (pos, yaw, pitch);
        (self.lens, self.focal, self.f) = (lens, lens.focal, lens.f);
        (self.focus, self.manual_focus) = (focus, Some(focus));
    }

    /// Hands the camera over: to the director, or to someone who walks or flies on from where it is.
    pub fn take(&mut self, mode: Mode) {
        let was = std::mem::replace(&mut self.mode, mode);
        self.black = 1.0;
        self.roll = 0.0;
        self.vel = DVec3::ZERO;
        if mode == Mode::Tour {
            self.caption.clear();
            self.shot = None;
        } else if was == Mode::Tour {
            self.lens.focal = self.focal.clamp(20.0, 50.0);
            self.manual_focus = None;
            if mode == Mode::Walk && !self.can_stand() {
                self.stand_on_trail(self.pos.x, self.pos.z, EYE); // from high up or from the lake
            }
        }
    }

    /// Takes over from the director, if the tour is on. Anything done by hand does this.
    pub fn end_tour(&mut self, mode: Mode) {
        if self.mode == Mode::Tour {
            self.take(mode);
        }
    }

    /// Takes over from the director without leaving the place: on foot near the ground, and flying above the trees or
    /// the lake.
    pub fn step_in(&mut self) {
        self.end_tour(if self.can_stand() { Mode::Walk } else { Mode::Fly });
    }

    /// Whether there is ground to stand on below, and not far down.
    fn can_stand(&self) -> bool {
        let ground = self.world.ground(self.pos.x, self.pos.z);
        self.pos.y - ground <= STEP_DOWN && ground >= -0.3
    }

    /// Goes to the point of the trail nearest to a place. Returns its number.
    fn stand_on_trail(&mut self, x: f64, z: f64, eye: f64) -> usize {
        let nearest = self.world.trail_near(x, z);
        let p = &self.world.trail[nearest];
        self.pos = dvec3(p.x, p.y + eye, p.z);
        self.vel = DVec3::ZERO;
        self.moved = true;
        nearest
    }

    /// Brings the next shot of the tour at once.
    pub fn next_view(&mut self) {
        self.shot = None;
    }

    /// Visits a country, facing towards the light.
    pub fn go_to(&mut self, biome: usize, sun: DVec3) {
        self.tour = Tour { biome, ..Tour::default() };
        if self.mode == Mode::Tour {
            self.shot = None;
            return;
        }
        let (x, z) = (self.world.sites[biome].x, self.world.sites[biome].z);
        let nearest = self.stand_on_trail(x, z, if self.mode == Mode::Fly { 6.0 } else { EYE });
        self.yaw = towards_light(&self.world.trail[nearest], sun).1;
        self.pitch = 0.05;
    }

    /// Goes to a place on the map: the trail near it on foot, or 30 metres above it.
    pub fn move_to(&mut self, x: f64, z: f64) {
        self.end_tour(Mode::Walk);
        if self.mode == Mode::Walk {
            self.stand_on_trail(x, z, EYE);
        } else {
            self.pos = dvec3(x, self.world.height_at(x, z).max(0.0) + 30.0, z);
            self.vel = DVec3::ZERO;
            self.moved = true;
        }
    }

    pub fn press(&mut self, key: Key, down: bool) {
        self.held[key as usize] = down;
        match key {
            Key::Fast => {}
            _ if !down => {}
            Key::Up if self.mode == Mode::Walk => self.take(Mode::Fly),
            Key::Up | Key::Down => self.end_tour(Mode::Fly),
            _ => self.end_tour(Mode::Walk),
        }
    }

    pub fn release_all(&mut self) {
        self.held = [false; 9];
    }

    /// Looks around: a drag of so many page pixels.
    pub fn look(&mut self, dx: f64, dy: f64) {
        self.end_tour(Mode::Walk);
        self.turn_by(dvec2(dx, dy));
    }

    /// By so many pixels to the right and up, which is less through a long lens.
    fn turn_by(&mut self, pixels: DVec2) {
        self.turn += pixels * DRAG * (28.0 / self.focal).min(1.4);
    }

    /// Multiplies the focal length.
    pub fn zoom(&mut self, factor: f64) {
        self.end_tour(Mode::Walk);
        self.lens.focal = (self.lens.focal * factor).clamp(14.0, 135.0);
    }

    /// Distance to whatever is first in direction `d`.
    pub fn ray(&self, d: DVec3) -> f64 {
        ray(&self.world, self.pos, d)
    }

    fn follow_hand(&mut self, dt: f64) {
        let held = self.held;
        let axis = |plus: Key, minus: Key| f64::from(held[plus as usize]) - f64::from(held[minus as usize]);
        self.turn_by(DVec2::X * axis(Key::LookRight, Key::LookLeft) * TURN * dt);
        let turned = self.turn * (dt * 14.0).min(1.0);
        self.turn -= turned;
        self.yaw -= turned.x;
        self.pitch = (self.pitch + turned.y).clamp(-1.5, 1.5);

        let ahead = axis(Key::Forward, Key::Back) - self.stick.y;
        let right = axis(Key::Right, Key::Left) + self.stick.x;
        let up = axis(Key::Up, Key::Down);
        if self.mode == Mode::Fly {
            self.fly(ahead, right, up, dt);
            if up < 0.0 && self.can_stand() && self.pos.y < self.world.ground(self.pos.x, self.pos.z) + EYE {
                self.take(Mode::Walk); // landed
            }
        } else {
            self.walk(ahead, right, dt);
        }

        self.focal = lerp(self.focal, self.lens.focal, ease(8.0, dt));
        self.f = self.lens.f;
        let focus = self.manual_focus.unwrap_or_else(|| self.ray(self.dir()));
        self.focus = lerp(self.focus.ln(), focus.ln(), ease(4.0, dt)).exp();
    }

    /// Speeds up or slows down towards the wanted direction, and moves.
    fn push(&mut self, want: DVec3, speed: f64, response: f64, dt: f64) {
        let speed = if self.held[Key::Fast as usize] { speed * 3.2 } else { speed };
        let want = want.clamp_length_max(1.0) * speed;
        self.vel = self.vel.lerp(want, ease(response, dt));
        self.pos += self.vel * dt;
        let out = self.pos.x.hypot(self.pos.z);
        if out > EDGE {
            self.pos.x *= EDGE / out;
            self.pos.z *= EDGE / out;
        }
    }

    fn right(&self) -> DVec3 {
        dvec3(-self.yaw.cos(), 0.0, self.yaw.sin())
    }

    fn fly(&mut self, ahead: f64, right: f64, up: f64, dt: f64) {
        self.push(self.dir() * ahead + self.right() * right + DVec3::Y * up, 16.0, 2.2, dt);
        let floor = self.world.height_at(self.pos.x, self.pos.z).max(0.0) + 0.6;
        self.pos.y = self.pos.y.min(330.0).max(floor);
        self.roll = lerp(self.roll, -right * 0.05, ease(2.0, dt));
    }

    fn walk(&mut self, ahead: f64, right: f64, dt: f64) {
        self.push(facing(self.yaw) * ahead + self.right() * right, 2.6, 7.0, dt);
        self.step_aside();
        let speed = self.vel.x.hypot(self.vel.z);
        let stride = (speed / 2.0).min(1.0);
        self.steps += speed * dt * 2.1;
        let ground = self.world.ground(self.pos.x, self.pos.z).max(-1.0);
        let eye = ground + EYE + (self.steps * 2.0).sin() * 0.022 * stride;
        self.pos.y = lerp(self.pos.y, eye, ease(9.0, dt));
        self.roll = self.steps.sin() * 0.0022 * stride;
    }

    /// Keeps out of trunks and boulders.
    fn step_aside(&mut self) {
        let mut pos = self.pos;
        for thing in things_near(&self.world, pos.x, pos.z, 3.0) {
            let wide = match thing.kind {
                k if k < NT => thing.trunk(),
                _ if thing.is_boulder() => 0.85 * thing.size,
                _ => continue,
            };
            let room = wide + 0.35;
            let off = dvec2(pos.x - thing.foot.x, pos.z - thing.foot.z);
            let d = off.length();
            if d < room && d > 1e-4 {
                pos.x = thing.foot.x + off.x / d * room;
                pos.z = thing.foot.z + off.y / d * room;
            }
        }
        self.pos = pos;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use grow::world::generate;
    use std::sync::LazyLock;

    static WORLD: LazyLock<Arc<World>> = LazyLock::new(|| Arc::new(generate(42)));

    #[test]
    fn shots_have_a_clear_view_above_ground() {
        let world = WORLD.clone();
        let mut rig = Rig::new(world.clone(), 5);
        let sun = dvec3(0.7, 0.3, 0.4).normalize();
        for (biome, kind) in (0..BIOMES.len()).flat_map(|biome| Kind::ALL.map(|kind| (biome, kind))) {
            rig.tour = Tour { biome, step: 0, force: Some(kind) };
            let shot = rig.next_shot(sun);
            assert!(kind == Kind::Aerial || shot.clearance(&world) >= 1.5, "{kind:?} in {biome} is blocked");
            for second in 0..=shot.kind.setup().seconds as u32 {
                let eye = shot.at(&world, second.into()).eye;
                let ground = world.height_at(eye.x, eye.z).max(0.0);
                assert!(eye.y > ground + 0.3, "{kind:?} in {biome} goes underground");
            }
        }
    }

    #[test]
    fn walkers_slide_round_trunks() {
        let world = WORLD.clone();
        let mut rig = Rig::new(world.clone(), 5);
        rig.take(Mode::Walk);
        let site = world.sites[0];
        let tree = things_near(&world, site.x, site.z, 30.0).find(|t| t.kind < NT).unwrap();
        rig.pos = tree.foot + dvec3(0.2, EYE, -4.0);
        rig.press(Key::Forward, true); // along +z, straight at the tree
        for _ in 0..600 {
            rig.update(1.0 / 60.0, DVec3::Y, false);
            assert!(rig.pos.distance(tree.foot.with_y(rig.pos.y)) > tree.trunk() + 0.3);
        }
        assert!(rig.pos.z > tree.foot.z);
    }

    #[test]
    fn shots_glide() {
        let world = WORLD.clone();
        let mut rig = Rig::new(world.clone(), 5);
        let sun = dvec3(0.7, 0.3, 0.4).normalize();
        for (biome, kind) in (0..BIOMES.len()).flat_map(|biome| Kind::ALL.map(|kind| (biome, kind))) {
            for _ in 0..20 {
                rig.tour = Tour { biome, step: 0, force: Some(kind) };
                let shot = rig.next_shot(sun);
                let frames = (shot.kind.setup().seconds * 60.0) as u32;
                let eyes: Vec<_> = (0..frames).map(|i| shot.at(&world, f64::from(i) / 60.0).eye).collect();
                let step = eyes.windows(2).map(|eye| eye[0].distance(eye[1])).fold(0.0, f64::max);
                assert!(step < 0.08, "{kind:?} in {biome} leaps {step:.2} m");
            }
        }
    }

    /// Up starts to fly, and coming down to dry ground ends it. Over the lake one stays in the air.
    #[test]
    fn who_comes_down_walks_on() {
        let mut rig = Rig::new(WORLD.clone(), 5);
        rig.take(Mode::Walk);
        let hold = |rig: &mut Rig, key: Key, seconds: u32| {
            rig.press(key, true);
            (0..seconds * 60).for_each(|_| rig.update(1.0 / 60.0, DVec3::Y, false));
            rig.press(key, false);
            rig.pos.y - WORLD.ground(rig.pos.x, rig.pos.z)
        };
        rig.go_to(2, DVec3::X);
        assert!(hold(&mut rig, Key::Up, 2) > 10.0 && rig.mode == Mode::Fly);
        let up = hold(&mut rig, Key::Down, 5);
        assert!((up - EYE).abs() < 0.2 && rig.mode == Mode::Walk, "{up} m up, {:?}", rig.mode);
        rig.take(Mode::Fly);
        rig.pos = dvec3(0.0, 20.0, 0.0);
        hold(&mut rig, Key::Down, 5);
        assert!(rig.pos.y > 0.5 && rig.mode == Mode::Fly);
    }

    #[test]
    fn keys_turn_the_view() {
        let mut rig = Rig::new(WORLD.clone(), 5);
        rig.take(Mode::Walk);
        let right = rig.right();
        rig.press(Key::LookRight, true);
        (0..30).for_each(|_| rig.update(1.0 / 60.0, DVec3::Y, false));
        assert!(rig.dir().dot(right) > 0.5);
    }

    /// Stepping in never leaves the place, wherever the tour is.
    #[test]
    fn stepping_in_is_no_leap() {
        for (kind, mode) in [(Kind::Aerial, Mode::Fly), (Kind::Lake, Mode::Fly), (Kind::Dolly, Mode::Walk)] {
            let mut rig = Rig::new(WORLD.clone(), 5);
            rig.tour = Tour { biome: 2, step: 0, force: Some(kind) };
            rig.update(0.016, DVec3::X, false);
            let before = rig.pos;
            rig.step_in();
            rig.update(0.016, DVec3::X, false);
            assert!(rig.pos.distance(before) < 0.2 && !rig.cut && rig.mode == mode, "{kind:?}: {:?}", rig.mode);
        }
    }

    /// Whether the tour or a hand moves the camera to another place, the next picture has to start afresh.
    #[test]
    fn a_leap_is_a_cut() {
        let mut rig = Rig::new(WORLD.clone(), 5);
        rig.tour.force = Some(Kind::Aerial);
        let leaps: [fn(&mut Rig); 5] = [
            |_| (),
            |rig| rig.look(1.0, 0.0),
            |rig| rig.go_to(3, DVec3::X),
            |rig| rig.move_to(100.0, 200.0),
            |rig| {
                rig.take(Mode::Fly);
                rig.move_to(-100.0, 200.0);
            },
        ];
        for (i, leap) in leaps.into_iter().enumerate() {
            let before = rig.pos;
            leap(&mut rig);
            rig.update(0.016, DVec3::X, false);
            assert!(rig.pos.distance(before) > 10.0 && rig.cut, "leap {i}");
            rig.update(0.016, DVec3::X, false);
            assert!(!rig.cut, "after leap {i}");
        }
    }

    #[test]
    fn a_walker_stands_on_the_ground_of_a_new_world() {
        let other = Arc::new(generate(7));
        let mut rig = Rig::new(WORLD.clone(), 5);
        rig.take(Mode::Walk);
        for biome in 0..BIOMES.len() {
            rig.set_world(WORLD.clone());
            rig.go_to(biome, DVec3::X);
            rig.set_world(other.clone());
            rig.update(0.016, DVec3::X, false);
            let up = rig.pos.y - other.ground(rig.pos.x, rig.pos.z);
            assert!((up - EYE).abs() < 0.2, "{up} m above the ground in {biome}");
        }
    }
}

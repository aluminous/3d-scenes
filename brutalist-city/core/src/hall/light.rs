//! The light at any point of a hall: that of its cross-section, and what is different from place to place along it.

use super::decks::DECKS;
use super::section::{Light, Section};
use super::{Hall, LENGTH, LEVEL, WALL};
use crate::builder::Bake;
use crate::math::{Vec2, Vec3, round, sat, v2};
use crate::path::{path_dx, path_x};
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hash, Hasher};
use std::mem::take;
use std::sync::{LazyLock, Mutex, PoisonError};

/// The same for all halls.
static SECTION: LazyLock<Section> = LazyLock::new(Section::solve);
/// What is known about their walls, floors and ceilings, which are much the same in all of them.
static WALLS: Mutex<Known> = Mutex::new(Known::with_hasher(BuildHasherDefault::new()));
/// With more spots than this all of them are forgotten, and the next hall starts afresh. One hall has a few thousand.
const MOST: usize = 30_000;

pub fn bake(hall: Hall) -> Bake {
    let known = take(&mut *WALLS.lock().unwrap_or_else(PoisonError::into_inner));
    let light = Indoors { hall, known: known.into() };
    Box::new(move |at, facing, thing| light.at(at, facing, thing))
}

type Known = HashMap<Spot, Light, BuildHasherDefault<Quick>>;

struct Indoors {
    hall: Hall,
    /// What has been worked out so far.
    known: RefCell<Known>,
}

impl Drop for Indoors {
    /// Leaves what it knows to the next hall. Things stand somewhere else there.
    fn drop(&mut self) {
        let mut known = self.known.take();
        known.retain(|spot, _| !spot.thing);
        let mut walls = WALLS.lock().unwrap_or_else(PoisonError::into_inner);
        if (walls.len()..MOST).contains(&known.len()) {
            *walls = known;
        }
    }
}

/// A place in the cross-section and which way a surface faces there. It is held on a grid, so that many corners share
/// one, and so that the last digit of a sine does not decide whether a corner is inside a wall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Spot {
    /// In centimeters.
    at: [i16; 2],
    /// In twentieths.
    facing: [i16; 2],
    thing: bool,
}

impl Hash for Spot {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let ([a, b], [c, d]) = (self.at, self.facing);
        state.write_u64([a, b, c, d].into_iter().fold(u64::from(self.thing), |all, v| (all << 15) ^ v as u64));
    }
}

/// There are few spots, and nobody picks them to do harm, so something quick will do.
#[derive(Default)]
struct Quick(u64);

impl Hasher for Quick {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|b| self.write_u64(u64::from(*b)));
    }

    fn write_u64(&mut self, n: u64) {
        self.0 = (self.0 ^ n).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(26);
    }
}

impl Spot {
    fn new(at: Vec2, facing: Vec2, thing: bool) -> Self {
        let grid = |v: Vec2, steps: f64| [v.x, v.y].map(|v| round(v * steps) as i16);
        let [o, y] = grid(at, 100.);
        // the sky does not shine through the back wall
        let on_wall = f64::from(o.abs()) == round(WALL * 100.);
        let o = if on_wall { o - o.signum() } else { o };
        Self { at: [o, y], facing: grid(facing, 20.), thing }
    }

    fn light(self) -> Light {
        let vector = |[x, y]: [i16; 2], steps: f64| v2(f64::from(x) / steps, f64::from(y) / steps);
        SECTION.at(vector(self.at, 100.), vector(self.facing, 20.), self.thing)
    }
}

impl Indoors {
    /// See `Bake`.
    fn at(&self, at: Vec3, facing: Vec3, thing: bool) -> Light {
        let along = self.hall.site.z0 + at.z;
        let ahead = v2(path_dx(along), 1.).normalize();
        let left = v2(ahead.y, -ahead.x);
        let o = (at.x - path_x(along)) * left.x;
        let z = self.hall.z0 + at.z;
        let across = v2(facing.x, facing.z);

        let [sky, lamps] = self.in_section(v2(o, at.y), v2(across.dot(left), facing.y), thing);
        let sky = sky * under_roof(z) * under_decks(v2(o, at.y), z) + through_doors(at.y, z, across.dot(ahead));
        [sky.min(1.), lamps.min(1.)]
    }

    fn in_section(&self, at: Vec2, facing: Vec2, thing: bool) -> Light {
        let spot = Spot::new(at, facing, thing);
        *self.known.borrow_mut().entry(spot).or_insert_with(|| spot.light())
    }
}

/// How much of the sky's light is left near the ends of the glass roof.
fn under_roof(z: f64) -> f64 {
    let from_end = z.min(LENGTH - z).max(0.);
    1. - 0.55 * (-from_end / 5.).exp()
}

/// How much of it is left under and beside landings and bridges.
fn under_decks(at: Vec2, z: f64) -> f64 {
    if at.x.abs() >= 9. {
        return 1.;
    }
    let mut light = 1.;
    for deck in &DECKS {
        let (y, [from, to]) = (LEVEL[deck.story], deck.z);
        if at.y < y - 0.3 {
            let beside = (from - z).max(z - to).max(0.);
            light *= 1. - 0.62 * (-(y - at.y) / 10.).exp() * sat(1. - beside / 2.4);
        }
    }
    light
}

/// The daylight that comes in at both ends. `ahead` says how much a surface faces along the hall.
fn through_doors(y: f64, z: f64, ahead: f64) -> f64 {
    let from = |distance: f64, facing: f64| (-distance.max(0.) / 7.5).exp() * (0.22 + 0.5 * facing.max(0.));
    let light = from(z, -ahead) + from(LENGTH - z, ahead);
    // the doors do not reach up to the highest story
    if y < 12.4 { light } else { light * 0.35 }
}

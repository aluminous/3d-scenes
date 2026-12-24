//! Cards with pictures of leaves on them: all foliage is made of these.

use crate::builder::M;
use crate::kit::{Detail, Finish, Kit};
use crate::math::{Rng, TAU, Vec3, unit, v3};

/// The pictures, by their layer in the texture of leaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Leaf {
    Plane = 0,
    Birch = 1,
    Pine = 2,
    Fern = 3,
    Cherry = 4,
    Creeper = 5,
    Grass = 6,
    Palm = 7,
    Flowers = 8,
}

/// The smaller leaves of the birch, in the colors of the plane tree.
const SMALL_PLANE: f64 = 17.;

impl Leaf {
    /// The layer to show. Far off the cards are bigger, so the plane tree takes a picture with smaller leaves there.
    fn layer(self, detail: Detail) -> f64 {
        if self == Leaf::Plane && detail != Detail::Fine { SMALL_PLANE } else { f64::from(self as u8) }
    }
}

/// One card. Its corners are at the lower left, the lower right, the upper right and the upper left of the picture.
#[derive(Clone, Copy, Debug)]
pub struct Card {
    pub at: [Vec3; 4],
    /// Which way it seems to face, for the light.
    pub facing: [Vec3; 4],
    /// The part of the picture it shows.
    pub uv: [[f64; 2]; 4],
    /// How open each corner is to the light, 0 to 1.
    pub open: [f64; 4],
    /// How far the wind moves each corner, 0 to 1.
    pub sway: [f64; 4],
    /// Half its width, in meters.
    pub size: f64,
}

/// Shows the whole picture; darker below, where its foot does not move.
pub const CARD: Card = Card {
    at: [Vec3::ZERO; 4],
    facing: [Vec3::Y; 4],
    uv: strip(0, 1),
    open: [0.35, 0.35, 1., 1.],
    sway: [0., 0., 0.3, 0.3],
    size: 0.3,
};

/// Piece `i` of a picture that is cut across into `n`, counted from below.
pub const fn strip(i: usize, n: usize) -> [[f64; 2]; 4] {
    let (y0, y1) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
    [[0., y0], [1., y0], [1., y1], [0., y1]]
}

/// The corners of a square with `half` its width, given its middle and the directions to the right and up.
pub fn square(middle: Vec3, right: Vec3, up: Vec3, half: f64) -> [Vec3; 4] {
    [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]].map(|[x, y]| middle + right * (x * half) + up * (y * half))
}

/// Which way round the picture on a card is, and its shade.
pub fn any_part(rng: &mut Rng) -> u8 {
    (rng.unit() * 256.) as u8
}

/// Adds a card with any part.
pub fn add(kit: &mut Kit, rng: &mut Rng, leaf: Leaf, detail: Detail, card: Card) {
    let part = any_part(rng);
    add_part(kit, part, leaf, detail, card);
}

pub fn add_part(kit: &mut Kit, part: u8, leaf: Leaf, detail: Detail, card: Card) {
    let finish = Finish {
        size: [leaf.layer(detail), card.size],
        open: card.open,
        sway: card.sway,
        ..Finish::new(M::Leaf, part)
    };
    kit.quad(card.at, card.facing, card.uv, finish);
}

/// Any direction, each as likely, from `lowest` (sine of the angle below the horizon) to straight up.
pub fn any_way(rng: &mut Rng, lowest: f64) -> Vec3 {
    let y = rng.range(lowest, 1.);
    let (sin, cos) = (rng.unit() * TAU).sin_cos();
    let r = (1. - y * y).sqrt();
    v3(cos * r, y, sin * r)
}

/// A direction near `way`, up to `far` away from it along each axis.
pub fn near(rng: &mut Rng, way: Vec3, far: f64) -> Vec3 {
    let [x, y, z] = [(); 3].map(|()| rng.unit() - 0.5);
    unit(way + v3(x, y, z) * (2. * far))
}

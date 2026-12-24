//! The back walls of all four stories, in bays of eight meters.

use super::{FLOOR, Hall, LAMPS_OUT, LEVEL, WALL, ceiling};
use crate::builder::{Builder, Face, M, SKIN, Wall, pane, trade};
use crate::city::facade::upright;
use crate::city::style::Paint;
use crate::math::Rng;

const BAY: f64 = 8.;
const BAYS: i32 = 8;

/// The same all through this half of the hall.
struct Colors {
    /// The seed that gives `M::Color` the look of copper.
    copper: f64,
    dark: Paint,
}

pub fn back_walls(b: &mut Builder, rng: &mut Rng, hall: &Hall) {
    let copper = f64::from(200 + rng.int(0, 50)) / 256.;
    let colors = Colors { copper, dark: rng.pick(&[Paint::Black, Paint::Teal, Paint::Green]) };
    for k in 0..BAYS {
        let z = hall.z0 + f64::from(k) * BAY;
        for side in [1., -1.] {
            for story in 0..4 {
                let [from, to] = if side > 0. { [z, z + BAY] } else { [z + BAY, z] };
                let foot = if story == 0 { FLOOR } else { LEVEL[story - 1] };
                let head = ceiling(story);
                let wall = Wall::new(hall.at(side * WALL, from), hall.at(side * WALL, to), foot, head, head);
                bay(b, rng, &wall, story == 0, &colors);
                pilaster(b, &wall);
            }
        }
    }
}

fn bay(b: &mut Builder, rng: &mut Rng, wall: &Wall, ground_floor: bool, colors: &Colors) {
    let (kind, seed) = (rng.unit(), rng.unit());
    if ground_floor && kind < 0.46 {
        shop(b, rng, wall, seed, colors.dark);
    } else if kind < 0.66 {
        copper(b, rng, wall, colors.copper);
    } else if ground_floor {
        painted(b, rng, wall, Paint::Black, 3);
    } else if kind < 0.84 {
        painted(b, rng, wall, colors.dark, 2);
    } else {
        office(b, rng, wall, seed);
    }
}

/// How far the lower and the upper edge of something on a wall are from the row of ceiling lamps: to the side and
/// below. It stands out from the wall by `d`.
fn from_lamps(wall: &Wall, [v0, v1]: [f64; 2], d: f64) -> [[f64; 2]; 4] {
    let [low, high] = [v0, v1].map(|v| [LAMPS_OUT - d, wall.h - v]);
    [low, low, high, high]
}

/// A piece of the wall, or something flat on it, in the light of the ceiling lamps.
fn sheet(b: &mut Builder, wall: &Wall, at: [f64; 4], d: f64, mat: M, seed: f64) {
    b.row = Some(from_lamps(wall, [at[2], at[3]], d));
    b.rect(wall, at, d, mat, seed, SKIN);
    b.row = None;
}

/// A picture or a sign, which its material fills from edge to edge.
fn picture(b: &mut Builder, wall: &Wall, at: [f64; 4], d: f64, mat: M, seed: f64) {
    let [u0, u1, v0, v1] = at;
    b.quad(upright(wall, at, d), Face::new([0., 0., 1., 1.], [u1 - u0, v1 - v0], mat, seed));
}

/// A row of framed posters round the middle of the wall.
fn posters(b: &mut Builder, rng: &mut Rng, wall: &Wall, count: i32) {
    const APART: f64 = 1.9;
    const FOOT: f64 = 1.05;
    for j in 0..count {
        let u = wall.len / 2. + (f64::from(j) - f64::from(count - 1) / 2.) * APART;
        let half = rng.range(0.42, 0.56);
        let head = FOOT + half * 2. * 1.42;
        b.row = Some(from_lamps(wall, [FOOT, head], 0.));
        picture(b, wall, [u - half, u + half, FOOT, head], 0.035, M::Poster, rng.unit());
        b.row = None;
    }
}

/// A shop or a cafe with its name over the window.
fn shop(b: &mut Builder, rng: &mut Rng, wall: &Wall, seed: f64, paint: Paint) {
    const JAMB: f64 = 0.35;
    const HEAD: f64 = 2.95;
    let (w, h) = (wall.len, wall.h);
    let shelves = rng.unit();
    let kind = if (shelves * 1e3).fract() < 0.3 { pane::CAFE } else { pane::SHOP };
    sheet(b, wall, [0., w, 0., JAMB], 0., M::Cast, seed);
    b.glass(wall, [0.3, w - 0.3, 0.3, 3.], -0.02, shelves, kind);
    sheet(b, wall, [0., JAMB, JAMB, HEAD], 0., M::Board, seed);
    sheet(b, wall, [w - JAMB, w, JAMB, HEAD], 0., M::Board, seed);
    sheet(b, wall, [0., w, HEAD, h], 0., M::Color, paint.seed());

    let word = i32::from(trade(kind, shelves, rng.int(0, 31)));
    let lettering = rng.int(2, 5);
    let sign = [w / 2. - 2.3, w / 2. + 2.3, 3., 3.58];
    picture(b, wall, sign, 0.05, M::Words, f64::from(word + 32 * lettering) / 256.);
}

/// Copper boards with a double door or two posters.
fn copper(b: &mut Builder, rng: &mut Rng, wall: &Wall, seed: f64) {
    const DOOR: f64 = 2.3;
    let middle = wall.len / 2.;
    sheet(b, wall, [0., wall.len, 0., wall.h], 0., M::Color, seed);
    if rng.chance(0.7) {
        sheet(b, wall, [middle - 1.05, middle + 1.05, 0., DOOR], 0.02, M::Color, Paint::Black.seed());
        sheet(b, wall, [middle - 0.02, middle + 0.02, 0., DOOR], 0.03, M::Metal, 0.5);
    } else {
        posters(b, rng, wall, 2);
    }
}

fn painted(b: &mut Builder, rng: &mut Rng, wall: &Wall, paint: Paint, count: i32) {
    sheet(b, wall, [0., wall.len, 0., wall.h], 0., M::Color, paint.seed());
    posters(b, rng, wall, count);
}

/// Concrete with a band of glass.
fn office(b: &mut Builder, rng: &mut Rng, wall: &Wall, seed: f64) {
    let (w, h) = (wall.len, wall.h);
    sheet(b, wall, [0., w, 0., 0.9], 0., M::BoardH, seed);
    sheet(b, wall, [0., w, 2.9, h], 0., M::BoardH, seed + 0.3);
    b.glass(wall, [0., w, 0.85, 2.95], -0.02, rng.unit(), pane::OFFICE);
}

/// Stands where two bays meet.
fn pilaster(b: &mut Builder, wall: &Wall) {
    const HALF: f64 = 0.35;
    const OUT: f64 = 0.32;
    let outline = [[-HALF, 0.], [-HALF, OUT], [HALF, OUT], [HALF, 0.]];
    for side in outline.windows(2) {
        let ([u0, d0], [u1, d1]) = (side[0], side[1]);
        let from_lamps = |d: f64, below: f64| [LAMPS_OUT - d, below];
        b.row = Some([from_lamps(d0, wall.h), from_lamps(d1, wall.h), from_lamps(d1, 0.05), from_lamps(d0, 0.05)]);
        let corners = [wall.at(u0, 0., d0), wall.at(u1, 0., d1), wall.at(u1, wall.h, d1), wall.at(u0, wall.h, d0)];
        let open = [d0, d1, d1, d0].map(|d| if d > 0. { 1. } else { 0.6 });
        b.quad(corners, Face::sized(HALF * 2., wall.h, M::Board, 0.3).a(open));
        b.row = None;
    }
}

//! Blind ribbed towers with a few huge glowing openings.

use super::Lot;
use crate::builder::{Builder, HOLE, Hole, M, SKIN, Skin, Wall};
use crate::city::facade::Facade::{self, Blind, Fins, Hidden, Ribs};
use crate::city::facade::{panels, pier};
use crate::city::style::{Style, bright};
use crate::city::volume::Volume;
use crate::math::{Rng, v2};

/// The light behind the openings.
const EMBERS: [f64; 3] = [1., 0.4, 0.11];
/// Half the gap between two towers.
const GAP: f64 = 0.3;

pub fn build(b: &mut Builder, rng: &mut Rng, lot: Lot, style: &Style) {
    let count = rng.int(2, 4);
    let shares: Vec<f64> = (0..count).map(|_| rng.range(0.7, 1.4)).collect();
    let all: f64 = shares.iter().sum();
    let mut x = -lot.w / 2.;
    for share in shares {
        let w = share / all * lot.w;
        tower(b, rng, [x + GAP, x + w - GAP], lot, w > 8., style);
        x += w;
    }
}

fn tower(b: &mut Builder, rng: &mut Rng, x: [f64; 2], lot: Lot, wide: bool, style: &Style) {
    let height = rng.range(26., 74.);
    let front = rng.range(-6., 1.);
    let glows = wide && rng.chance(0.8);
    let facade = rng.pick(&[Ribs, Ribs, Fins]);
    let style = Style { mat: M::Board, bay: Some(rng.range(1.6, 3.)), ..*style };
    let walls = [if glows { Hidden } else { facade }, Ribs, Blind, Ribs];
    let volume = Volume::new(x, [0., height], [-lot.d, front], walls);
    Volume { parapet: 1.4, roof: true, ..volume }.build(b, rng, &style);
    if glows {
        glowing_front(b, rng, x, front, height, facade, &style);
    }
}

/// The front in bands, every other one a framed opening.
fn glowing_front(
    b: &mut Builder,
    rng: &mut Rng,
    [x0, x1]: [f64; 2],
    z: f64,
    height: f64,
    facade: Facade,
    style: &Style,
) {
    let bay = rng.range(1.7, 2.8);
    let style = Style { bay: Some(bay), ..*style };
    let between = |y0: f64, y1: f64, top: f64| Wall::new(v2(x0, z), v2(x1, z), y0, y1, top);
    let bands = [
        (rng.range(4., 8.), false),
        (rng.range(6., 10.), true),
        (rng.range(10., 16.), false),
        (rng.range(5., 9.), true),
        (f64::INFINITY, false),
    ];
    let mut y = 0.;
    for (h, open) in bands {
        let top = height.min(y + h);
        if top - y < 1.5 {
            break;
        }
        let wall = between(y, top, height + 1.);
        if open && top < height - 2. {
            glowing_opening(b, rng, &wall, bay);
        } else {
            facade.fill(b, rng, &wall, &style);
        }
        y = top;
    }
    // the parapet, and what the bands have left over below it
    let wall = between(y, height + 1.4, height + 1.4);
    b.rect(&wall, [0., wall.len, 0., wall.h], 0., M::Board, 0.4, panels(4.8, 1.4));
}

fn glowing_opening(b: &mut Builder, rng: &mut Rng, wall: &Wall, bay: f64) {
    /// The frame round it: how wide, and how far it stands out.
    const FRAME: f64 = 1.1;
    const PROUD: [f64; 2] = [0., 0.7];
    let (w, h) = (wall.len, wall.h);
    let share = if rng.chance(0.4) { rng.range(0.5, 0.75) } else { 1. };
    let (left, right) = (FRAME, w * share - FRAME);
    pier(b, wall, [0., w, 0., FRAME], PROUD, M::Cast, rng.unit(), true);
    pier(b, wall, [0., w, h - FRAME, h], PROUD, M::Cast, rng.unit(), true);
    pier(b, wall, [0., left, FRAME, h - FRAME], PROUD, M::Cast, rng.unit(), false);
    pier(b, wall, [right, w, FRAME, h - FRAME], PROUD, M::Cast, rng.unit(), false);
    let hole = Hole { head: Some(M::Soffit), dark: 0.5, ..HOLE };
    let ([u0, u1, v0, v1], d) = b.hole(wall, [left, right, FRAME, h - FRAME], 2.2, hole);
    b.rect(wall, [u0, u1, v0, v1], d, M::Glow, rng.unit(), Skin { e: Some(0.5), ..SKIN });
    let mut u = u0 + bay;
    while u < u1 - 0.6 {
        pier(b, wall, [u - 0.1, u + 0.1, v0, v1], [d, d + 0.5], M::Metal, rng.unit(), false);
        u += bay;
    }
    let at = wall.at((left + right) / 2., h * 0.4, 1.9);
    b.light(at.x, at.y, at.z, bright(EMBERS, 62.), 24., 1);
}

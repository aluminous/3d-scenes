//! A city bus on two decks, with everybody's seat.
//!
//! Its sides are flat. Front and back are gently bowed and lean in towards the top; walls and roof end where they stand.

use super::End;
use crate::fleet::bus::{DOOR, LENGTH, WHEELS, WIDTH};
use crate::kit::{Detail, Kit};
use crate::math::{lerp, sat};
use crate::props::finish::DARK;

mod door;
mod ends;
mod inside;
mod sides;

const HALF_WIDTH: f64 = WIDTH / 2.;
const HALF_LENGTH: f64 = LENGTH / 2.;
/// Where the flat sides end, in front and behind.
const FLAT: f64 = HALF_LENGTH - 0.12;
/// Height of the edge of the roof, and of its middle.
const EAVES: f64 = 4.29;
const RIDGE: f64 = 4.335;
/// Half the width of the flat part of the roof, between the edges that are rolled over.
const TOP_HALF: f64 = HALF_WIDTH - 0.24;
/// Radius of the wheels, and of the arches over them.
const WHEEL: f64 = 0.48;
const ARCH: f64 = WHEEL + 0.10;
/// The door is on the right, between these two places.
const DOORWAY: [f64; 2] = [DOOR - 0.58, DOOR + 0.58];
/// Lower and upper edge of the windows of each deck.
const LOWER_WINDOWS: [f64; 2] = [1.42, 2.24];
const UPPER_WINDOWS: [f64; 2] = [3.02, 3.78];

pub fn bus(kit: &mut Kit, detail: Detail) {
    for side in super::SIDES {
        sides::side(kit, detail, side);
    }
    for end in End::BOTH {
        ends::end(kit, detail, end);
    }
    door::door(kit, detail);
    if detail == Detail::Coarse {
        // a dark floor is all that one could see through the windows
        kit.slab([0.1 - HALF_WIDTH, 0.30, 0.2 - HALF_LENGTH], [HALF_WIDTH - 0.1, 0.36, HALF_LENGTH - 0.2], DARK);
    } else {
        inside::inside(kit, detail);
    }
}

/// How far ahead the front stands, and how far aback the back.
fn nose(x: f64, y: f64) -> f64 {
    let lean = 0.10 * sat((y - 2.42) / 1.6) + 0.30 * sat((y - 4.02) / 0.30).powi(2);
    let share = x / HALF_WIDTH;
    let bow = 0.10 * (1. - share.powi(2)) + 0.12 * (1. - share.abs().powi(5));
    FLAT - lean + bow
}

/// Height of the roof at a share of the way from its middle to its edge.
fn roof(share: f64) -> f64 {
    lerp(RIDGE, EAVES, share.abs())
}

/// Height of the arches over the wheels at `z`, and `sill` where there is none.
fn arch(z: f64, sill: f64) -> f64 {
    let over = |wheel: f64| {
        let d = (z - wheel).abs();
        if d < ARCH { WHEEL + (ARCH * ARCH - d * d).sqrt() } else { sill }
    };
    WHEELS.into_iter().map(over).fold(sill, f64::max)
}

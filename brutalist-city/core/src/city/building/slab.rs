//! A tall slab with a detached stair tower and bridges between them.

use super::Lot;
use super::details::{block_number, colonnade};
use crate::builder::{Block, Builder, M};
use crate::city::facade::Facade::{Blind, Cluster, Hidden, Loggia, Punched, Ribbon, Shops, Slots};
use crate::city::shapes::{BACK, BOTTOM, FRONT, TOP, only};
use crate::city::style::Style;
use crate::city::volume::{Soffit, Volume};
use crate::math::Rng;

/// The width of the stair tower and of the gap between it and the slab.
const TOWER: f64 = 7.;
const GAP: f64 = 5.;
const BASE: f64 = 5.;

pub fn build(b: &mut Builder, rng: &mut Rng, lot: Lot, style: &Style) {
    let floors = rng.int(12, 22);
    let top = BASE + f64::from(floors) * style.story;
    let tower_right = rng.chance(0.5);
    let (left, right) = (-lot.w / 2., lot.w / 2.);
    let back = -lot.d.min(14.);
    let (x, tower_x) =
        if tower_right { ([left, right - TOWER - GAP], right - TOWER) } else { ([left + TOWER + GAP, right], left) };

    colonnade(b, rng, x, BASE, -1.);
    let ground = Volume::new([x[0] + 1., x[1] - 1.], [0., BASE], [back, -5.], [Shops, Blind, Hidden, Blind]);
    Volume { parapet: 0., ..ground }.build(b, rng, &Style { story: BASE, porch: 5., ..*style });
    let body = Volume::new(x, [BASE, top], [back, 0.], [Loggia, Cluster, Punched, Cluster]);
    let body = Volume { soffit: Soffit::Front(6.), roof: true, ..body };
    body.build(b, rng, &Style { bay: Some(5.4), ..*style });

    let tower_top = top + rng.range(7., 12.);
    stair_tower(b, rng, tower_x, tower_top, &Style { mat: M::Board, ..*style });
    let bridge_x = if tower_right { x[1] } else { tower_x + TOWER };
    for j in (2..floors).step_by(3) {
        bridge(b, rng, bridge_x, BASE + f64::from(j) * style.story);
    }
    block_number(b, rng, [tower_x + TOWER / 2., tower_top - 13., -1.], 4.4);
}

/// A blind shaft with a wider room for the machines on top.
fn stair_tower(b: &mut Builder, rng: &mut Rng, x: f64, top: f64, style: &Style) {
    let shaft = Volume::new([x, x + TOWER], [0., top - 8.], [-9., -1.], [Slots, Blind, Blind, Blind]);
    Volume { parapet: 0., ..shaft }.build(b, rng, style);
    let head = Volume::new([x - 1., x + TOWER + 1.], [top - 8., top], [-10., 2.4], [Cluster, Ribbon, Blind, Ribbon]);
    Volume { soffit: Soffit::Whole, roof: true, ..head }.build(b, rng, style);
}

/// A closed bridge with a strip of window.
fn bridge(b: &mut Builder, rng: &mut Rng, x: f64, y: f64) {
    let hull = Block { bottom: Some(M::Soffit), ..only(FRONT | BACK | TOP | BOTTOM) };
    b.block([x, y, -6.5], [x + GAP, y + 2.7, -3.5], M::BoardH, rng.unit(), hull);
    let window = Block { t: 0.03, b: Some(0.03), ..only(FRONT) };
    b.block([x + 0.8, y + 0.9, -3.5], [x + GAP - 0.8, y + 2.1, -3.45], M::Glass, rng.unit(), window);
}

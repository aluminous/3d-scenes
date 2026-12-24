//! The two ends of a hall, from the inside and from the outside, and what stands beside it.

use super::{DROP, EDGE, FLOOR, GLASS, Hall, LENGTH, LEVEL, PARAPET, RIM, SLAB, WALL, handrail};
use crate::builder::{Builder, Face, M};
use crate::city::facade::Facade::{self, Blind, Coffer, Fins, Hidden, Loggia, Punched, Ribs, Shops};
use crate::city::shapes::{ALL, STANDING, on_side, paneled};
use crate::city::style::Style;
use crate::city::volume::{Soffit, Volume};
use crate::kinds::Kind;
use crate::math::{PI, Rng, v3};
use crate::path::{L, district};
use std::f64::consts::FRAC_PI_2;

/// The head of the doorway.
const HEAD: f64 = 12.35;

/// Which end of the hall this half has.
struct End {
    z: f64,
    /// The way out of the door: 1 along the avenue, -1 against it.
    out: f64,
}

impl End {
    fn of(hall: &Hall) -> Self {
        if hall.is_first_half() { Self { z: 0., out: -1. } } else { Self { z: LENGTH, out: 1. } }
    }

    /// The turn that lets z point out of the door.
    fn turn(&self) -> f64 {
        if self.out > 0. { 0. } else { PI }
    }

    /// The same for the way in.
    fn turn_back(&self) -> f64 {
        PI - self.turn()
    }
}

/// The end as one sees it from inside.
pub fn end_wall(b: &mut Builder, rng: &mut Rng, hall: &Hall) {
    let end = End::of(hall);
    for side in [1., -1.] {
        for story in 0..2 {
            hall.stand(b, [0., 0., end.z - end.out * 0.16], 0.);
            end_of_gallery(b, rng, side, story, end.out);
            b.pop();
        }
    }
    hall.stand(b, [0., 0., end.z - end.out * 5.], end.turn_back());
    over_door(b);
    b.pop();
}

/// The galleries close with a parapet across, and plants hang over it.
fn end_of_gallery(b: &mut Builder, rng: &mut Rng, side: f64, story: usize, out: f64) {
    let (edge, y) = (EDGE[story], LEVEL[story]);
    let (hem, top) = (y - SLAB - DROP, y + PARAPET);
    let [x0, x1] = on_side(side, [edge, WALL]);
    let seed = 0.37 + story as f64 * 0.1;
    b.block([x0, hem, -0.15], [x1, top, 0.15], M::Board, seed, paneled(ALL, 4.5, RIM));
    handrail(b, v3(x0, top, 0.), v3(x1, top, 0.));
    for j in 0..3 {
        if rng.chance(0.7) {
            let at = [side * (edge + 1. + f64::from(j) * 1.8), top, out * 0.1];
            let yaw = if out < 0. { PI } else { 0. };
            b.prop(Kind::Trail, at, yaw, rng.range(1., 1.35), rng.unit(), 1.);
        }
    }
}

/// The wall over the doorway, and the strip that closes the gap between its lower edge and the front of the building.
/// That gap is wider where the avenue runs aslant.
fn over_door(b: &mut Builder) {
    const PATTERN: f64 = 60.;
    let top = GLASS + 0.5;
    for j in 0..4 {
        let [x0, x1] = [j, j + 1].map(|j| -WALL + f64::from(j) * WALL / 2.);
        let corners = [v3(x0, HEAD, 0.), v3(x1, HEAD, 0.), v3(x1, top, 0.), v3(x0, top, 0.)];
        b.quad(corners, Face::new([x0 + PATTERN, HEAD, x1 + PATTERN, top], [-4.2, -3.2], M::Board, 0.3));
    }
    let y = HEAD + 0.02;
    let corners = [v3(-WALL, y, -1.), v3(WALL, y, -1.), v3(WALL, y, 0.), v3(-WALL, y, 0.)];
    b.quad(corners, Face::new([0., 0., 2. * WALL, 1.], [-4.2, -5.], M::Soffit, 0.3));
}

/// The front of the building: the part over the doorway, its two piers, a wing on each side, the name.
pub fn front(b: &mut Builder, rng: &mut Rng, hall: &Hall) {
    const OUTER: f64 = WALL + 0.4;
    b.tone = rng.int(20, 235);
    let end = End::of(hall);
    hall.stand(b, [0., 0., end.z], end.turn());
    let style = Style::new(rng, district(hall.site.i));
    threshold(b);
    let facade = rng.pick(&[Coffer, Fins]);
    let over = Volume::new([-OUTER, OUTER], [HEAD, 27.], [-5.2, 1.4], [facade, Blind, Hidden, Blind]);
    Volume { soffit: Soffit::Front(6.), roof: true, ..over }.build(b, rng, &Style { mat: M::Board, ..style });
    for side in [1., -1.] {
        let [x0, x1] = on_side(side, [WALL, OUTER + 0.8]);
        b.block([x0, 0., -5.], [x1, 12.4, 2.2], M::Board, rng.unit(), paneled(STANDING, 2.4, 4.2));
        wing(b, rng, side, &style);
    }
    name(b, rng);
    b.pop();
}

/// The floor of the forecourt runs in through the door.
fn threshold(b: &mut Builder) {
    for [x0, x1] in [[-60., -34.], [-34., -17.], [-17., 0.], [0., 17.], [17., 34.], [34., 60.]] {
        let y = FLOOR + if x1 - x0 > 20. { 0.02 } else { 0.004 };
        b.block([x0, -0.6, -0.75], [x1, y, 0.06], M::Cast, 0.3, paneled(STANDING, 3.4, 2.));
    }
}

/// Shops, and a few stories over them.
fn wing(b: &mut Builder, rng: &mut Rng, side: f64, style: &Style) {
    const SHOPS: f64 = 4.6;
    let near = WALL + 0.4 + 0.8;
    let x = if side > 0. { [near, near + 25.2] } else { [-near - 25.2, -near] };
    let h = rng.range(18., 34.);
    let round_corner = |on: f64| if side == on { Shops } else { Hidden };
    let shops = Volume::new(x, [0., SHOPS], [-18., -0.6], [Shops, round_corner(1.), Hidden, round_corner(-1.)]);
    Volume { parapet: 0., ..shops }.build(b, rng, &Style { story: SHOPS, ..*style });
    let facade: Facade = rng.pick(&[Loggia, Coffer, Punched]);
    let rest = Volume::new(x, [SHOPS, h], [-18., 0.6], [facade, Punched, Blind, Punched]);
    Volume { soffit: Soffit::Front(1.4), roof: true, ..rest }.build(b, rng, style);
}

/// One of: library, gallery, theater, cinema, market.
fn name(b: &mut Builder, rng: &mut Rng) {
    const HALF: f64 = 6.4;
    const WORDS: [i32; 5] = [6, 7, 12, 5, 21];
    let (y, z) = (12.42, 1.62);
    let h = HALF / 4.;
    let corners = [v3(-HALF, y, z), v3(HALF, y, z), v3(HALF, y + h, z), v3(-HALF, y + h, z)];
    let seed = f64::from(rng.pick(&WORDS) + 32) / 256.;
    b.quad(corners, Face::new([0., 0., 1., 1.], [2. * HALF, h], M::Words, seed));
}

/// Two buildings beside this half, seen over its roof.
pub fn neighbors(b: &mut Builder, rng: &mut Rng, hall: &Hall) {
    for side in [1., -1.] {
        hall.stand(b, [side * 34., 0., hall.z0 + L / 2.], -side * FRAC_PI_2);
        let (left, right, h) = (rng.range(14., 26.), rng.range(14., 26.), rng.range(20., 56.));
        let style = Style { story: 4., bay: Some(3.4), ..Style::new(rng, district(hall.site.i)) };
        let volume = Volume::new([-left, right], [0., h], [-16., 8.], [Ribs, Ribs, Hidden, Ribs]);
        Volume { roof: true, ..volume }.build(b, rng, &style);
        b.pop();
    }
}

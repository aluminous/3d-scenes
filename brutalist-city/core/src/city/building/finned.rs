//! A finned body on a colonnade, a heavy attic and a blind stair tower.

use super::Lot;
use super::details::{block_number, colonnade};
use crate::builder::{Builder, M, SKIN, Wall, flag};
use crate::city::facade::Facade::{Blind, Coffer, Fins, Hidden, Ribbon, Ribs, Shops, Slots};
use crate::city::shapes::{BOTTOM, paneled};
use crate::city::style::Style;
use crate::city::volume::{Soffit, Volume};
use crate::math::{Rng, v2};

/// How far back the ground floor lies behind the colonnade.
const PORCH: f64 = -4.;

pub fn build(b: &mut Builder, rng: &mut Rng, lot: Lot, style: &Style) {
    let base = rng.range(5.5, 8.);
    let body_top = base + f64::from(rng.int(6, 14)) * style.story;
    let attic_top = body_top + rng.range(4., 9.);
    let tower_w = rng.range(6., 10.);
    let tower_right = rng.chance(0.5);
    let facade = rng.pick(&[Fins, Fins, Ribbon, Coffer]);
    // the body takes what the tower leaves
    let (x0, x1) = (-lot.w / 2., lot.w / 2.);
    let x = if tower_right { [x0, x1 - tower_w] } else { [x0 + tower_w, x1] };

    ground_floor(b, rng, [x[0] + 0.5, x[1] - 0.5], base, lot, tower_right, style);
    colonnade(b, rng, x, base, -0.9);
    let body = Volume::new(x, [base, body_top], [-lot.d, 0.], [facade, facade, Hidden, facade]);
    Volume { parapet: 0., soffit: Soffit::Front(4.), ..body }.build(b, rng, style);
    let attic = Volume::new(
        [x[0] - 0.8, x[1] + 0.8],
        [body_top, attic_top],
        [-lot.d, rng.range(0.8, 3.)],
        [rng.pick(&[Slots, Blind, Ribs]), Blind, Hidden, Blind],
    );
    Volume { soffit: Soffit::Front(6.), roof: true, ..attic }.build(b, rng, style);

    let tower_x = if tower_right { x[1] } else { x0 };
    let height = attic_top + rng.range(4., 16.);
    let front = rng.range(0.5, 2.5);
    let facade = rng.pick(&[Ribs, Blind, Slots]);
    let walls = [facade, Ribs, Blind, Blind];
    Volume::new([tower_x, tower_x + tower_w], [0., height], [-lot.d * 0.6, front], walls).build(
        b,
        rng,
        &Style { mat: M::Board, ..*style },
    );
    // the number is painted on the ribs where there are any
    let face = if facade == Ribs { front + 0.6 } else { front };
    block_number(b, rng, [tower_x + tower_w / 2., height - 6., face], tower_w * 0.7);
}

fn ground_floor(
    b: &mut Builder,
    rng: &mut Rng,
    [x0, x1]: [f64; 2],
    base: f64,
    lot: Lot,
    tower_right: bool,
    style: &Style,
) {
    let back = -lot.d;
    let front = if rng.chance(0.7) { Shops } else { Ribbon };
    let volume = Volume::new([x0, x1], [0., base], [back, PORCH], [front, Hidden, Hidden, Hidden]);
    Volume { parapet: 0., ..volume }.build(b, rng, &Style { story: base, porch: -PORCH, ..*style });

    // its side, where the stair tower does not hide it, and the ceiling of the gap that leaves
    let (from, to, gap) = if tower_right {
        (v2(x0, back), v2(x0, PORCH), [x0 - 0.5, x0])
    } else {
        (v2(x1, PORCH), v2(x1, back), [x1, x1 + 0.5])
    };
    let wall = Wall { flags: flag::SHELTER, ..Wall::new(from, to, 0., base, base) };
    b.blind(&wall, [0., wall.len, 0., base], 0., style.mat, 0.5, SKIN);
    b.block([gap[0], base, back], [gap[1], base + 0.1, PORCH], M::Soffit, 0.5, paneled(BOTTOM, 0.5, 3.2));
}

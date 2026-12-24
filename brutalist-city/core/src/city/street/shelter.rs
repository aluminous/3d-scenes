//! A bus shelter: one slab of concrete folded over a bench.

use crate::builder::{BLOCK, Block, Builder, Face, M};
use crate::city::shapes::{HANGING, SIDES, only};
use crate::city::style::{Paint, bright};
use crate::math::{Rng, v3};
use crate::people::sitter;
use std::f64::consts::FRAC_PI_2;

const ROOF: f64 = 2.45;

/// Its open side looks along x.
pub fn shelter(b: &mut Builder, rng: &mut Rng) {
    let roof = Block { bottom: Some(M::Soffit), ..BLOCK };
    b.block([-0.75, ROOF, -2.7], [1.15, 2.66, 2.7], M::Cast, rng.unit(), roof);
    for z in [-2.7, 1.2] {
        b.block([-0.75, 0., z], [-0.55, ROOF, z + 1.5], M::Board, rng.unit(), only(SIDES));
    }
    let paint = rng.pick(&[Paint::Brick, Paint::Ochre, Paint::Teal, Paint::Blue]);
    b.block([-0.68, 0.3, -1.2], [-0.64, 2.2, 1.2], M::Color, paint.seed(), BLOCK);
    bench(b);
    for (x, from, to) in [(-0.54, 2.55, 1.35), (-0.76, 1.35, 2.55)] {
        let corners = [v3(x, 0.5, from), v3(x, 0.5, to), v3(x, 2.2, to), v3(x, 2.2, from)];
        b.quad(corners, Face::new([0., 0., 1., 1.], [1.2, 1.7], M::Poster, rng.unit()));
    }
    b.block([0., 2.38, -1.2], [0.2, 2.44, 1.2], M::Lamp, 0.5, only(HANGING));
    b.light(0.1, 2.1, 0., bright([1., 0.78, 0.5], 24.), 7., 0);
    if rng.chance(0.6) {
        let z = rng.range(-0.6, 0.6);
        sitter(b, rng, [-0.26, 0., z], FRAC_PI_2, false);
    }
}

fn bench(b: &mut Builder) {
    b.block([-0.5, 0.4, -1.1], [-0.06, 0.47, 1.1], M::Wood, 0.5, BLOCK);
    for z in [-0.9, 0.9] {
        b.block([-0.4, 0., z - 0.06], [-0.16, 0.4, z + 0.06], M::Cast, 0.5, only(SIDES));
    }
}

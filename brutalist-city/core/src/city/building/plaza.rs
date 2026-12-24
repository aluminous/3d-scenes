//! Open ground with a monument, benches and trees, and a plain building behind it.

use super::Lot;
use crate::builder::{BLOCK, Block, Builder, Face, M};
use crate::city::facade::Facade::{Blind, Coffer, Fins, Hidden, Punched};
use crate::city::planting::{TURN, bed, plant};
use crate::city::shapes::{STANDING, paneled, ring};
use crate::city::style::{RED, Style, WARM, bright};
use crate::city::volume::Volume;
use crate::kinds::{Kind, Plant};
use crate::math::{PI, Rng, Vec2, v2, v3};
use crate::people::{sitter, stander};

/// The steps up to it, and how high it lies.
const STEPS: i32 = 4;
const STEP: f64 = 0.42;
const GROUND: f64 = 1.68;

pub fn build(b: &mut Builder, rng: &mut Rng, lot: Lot, style: &Style) {
    let half = lot.w / 2.;
    for i in 0..STEPS {
        let (i, inset) = (f64::from(i), f64::from(i) * 1.2);
        let [from, to] = [[-half + inset, i * STEP, -lot.d + i], [half - inset, i * STEP + STEP, -2. - inset]];
        b.block(from, to, M::Pave, rng.unit(), paneled(STANDING, 2.4, 2.4));
    }
    let z = -lot.d * 0.45;
    match rng.int(0, 3) {
        0 => split_wings(b, rng, z),
        1 => turned_blocks(b, rng, z),
        2 => three_rings(b, rng, z),
        _ => forest_of_slabs(b, rng, lot, z),
    }
    trees(b, rng, lot);
    for side in [-1., 1.] {
        benches(b, rng, side * lot.w * 0.33);
    }
    for _ in 0..4 {
        let at = [rng.range(-lot.w * 0.3, lot.w * 0.3), GROUND, rng.range(-9.5, -8.)];
        let yaw = rng.unit() * TURN;
        stander(b, rng, at, yaw, None);
    }
    let behind = Volume::new(
        [-half, half],
        [0., rng.range(16., 34.)],
        [-lot.d - 12., -lot.d],
        [rng.pick(&[Coffer, Punched, Fins]), Blind, Hidden, Blind],
    );
    Volume { roof: true, ..behind }.build(b, rng, style);
}

fn trees(b: &mut Builder, rng: &mut Rng, lot: Lot) {
    let kind = rng.pick(&[Plant::Plane, Plant::Birch, Plant::Cherry, Plant::Column]);
    for j in 0..5 {
        let x = -lot.w / 2. + 5. + (lot.w - 10.) * (f64::from(j) / 4.) + rng.range(-1., 1.);
        let z = -lot.d + 5. + rng.range(-1., 1.);
        let size = rng.range(0.7, 0.95);
        plant(b, rng, kind, [x, GROUND, z], size);
    }
}

/// Two benches with their backs to a bed along the edge.
fn benches(b: &mut Builder, rng: &mut Rng, x: f64) {
    const MIX: [Plant; 4] = [Plant::Bush, Plant::Grass, Plant::Flowers, Plant::Fern];
    const Z: f64 = -7.1;
    let y = GROUND - 0.02;
    bed(b, rng, [x - 5., x + 5.], [y, y + 0.45], [-6.2, -4.4], &MIX, 1.);
    for x in [x - 2.5, x + 2.5] {
        b.prop(Kind::Bench, [x, GROUND, Z], PI, 1., rng.unit(), 1.);
        if rng.chance(0.7) {
            let x = x + rng.range(-0.5, 0.5);
            sitter(b, rng, [x, GROUND, Z], PI, false);
        }
    }
}

/// Leaning blades that part to the left and right, one behind the other.
fn split_wings(b: &mut Builder, rng: &mut Rng, z: f64) {
    let h = rng.range(20., 32.);
    let w = rng.range(7., 11.);
    for side in [-1., 1.] {
        for j in 0..3 {
            let j = f64::from(j);
            wing(b, rng, side, w * (1. + j * 0.42), h * (1. - j * 0.24), z - j * 1.9 + 2.);
        }
    }
    b.light(0., GROUND + 1.5, z + 6., bright(WARM, 160.), 26., 0);
}

/// A blade cut to a point.
fn wing(b: &mut Builder, rng: &mut Rng, side: f64, w: f64, h: f64, z: f64) {
    const HALF: f64 = 0.75;
    let seed = rng.unit();
    let mut outline = [
        v2(side * 0.7, 0.),
        v2(side * 3.2, 0.),
        v2(side * w, h),
        v2(side * (w - 2.6), h * 1.12),
        v2(side * 1.6, h * 0.42),
    ];
    if side < 0. {
        outline.reverse();
    }
    let at = |p: Vec2, z: f64| v3(p.x, GROUND + p.y, z);
    let first = outline[0];
    for front in [true, false] {
        let z = z + if front { HALF } else { -HALF };
        for pair in outline[1..].windows(2) {
            let (p, q) = if front { (pair[0], pair[1]) } else { (pair[1], pair[0]) };
            let face = Face::new([0., 0., 4., 4.], [-40.; 2], M::Board, seed);
            b.quad([at(first, z), at(p, z), at(q, z), at(q, z)], face.e([first.y / h, p.y / h, q.y / h, q.y / h]));
        }
    }
    for (i, &p) in outline.iter().enumerate() {
        let q = outline[(i + 1) % outline.len()];
        let edge = Face::sized(p.distance(q), HALF * 2., M::Cast, seed + 0.3).e([0.6; 4]);
        b.quad([at(p, z - HALF), at(q, z - HALF), at(q, z + HALF), at(p, z + HALF)], edge);
    }
}

/// A stack of blocks, each turned a little against the one below.
fn turned_blocks(b: &mut Builder, rng: &mut Rng, z: f64) {
    let mut y = GROUND;
    for j in 0..rng.int(5, 8) {
        let half = 7.5 * (0.7 + 0.5 * (f64::from(j) * 1.7 + 1.).sin().abs()) / 2.;
        let h = rng.range(2.4, 4.6);
        let mat = if j % 2 == 0 { M::Board } else { M::Cast };
        b.push(0., y, z, f64::from(j) * 0.42);
        let block = Block { bottom: Some(M::Soffit), ..BLOCK };
        b.block([-half, 0., -half], [half, h, half], mat, rng.unit(), block);
        b.pop();
        y += h;
    }
    b.light(0., GROUND + 1.5, z + 8., bright(WARM, 160.), 24., 0);
}

/// Rings one behind the other, the last the smallest, on a plinth.
fn three_rings(b: &mut Builder, rng: &mut Rng, z: f64) {
    const PLINTH: f64 = GROUND + 3.;
    let r = rng.range(7., 10.);
    b.block([-3., GROUND, z - 2.], [3., PLINTH, z + 2.], M::Board, rng.unit(), BLOCK);
    for j in 0..3 {
        let j = f64::from(j);
        let outer = r * (1. - j * 0.2);
        let middle = v3(0., PLINTH + r, z + (j - 1.) * 2.2);
        ring(b, middle, [outer - 1.7, outer], 1.7, rng.unit());
    }
    b.light(0., GROUND + 4., z, bright(RED, 130.), 24., 0);
}

fn forest_of_slabs(b: &mut Builder, rng: &mut Rng, lot: Lot, z: f64) {
    for _ in 0..9 {
        let h = rng.range(6., 24.);
        let w = rng.range(1.6, 4.);
        let x = rng.range(-lot.w * 0.32, lot.w * 0.32);
        b.push(x, GROUND, z + rng.range(-7., 7.), rng.range(-0.5, 0.5));
        let mat = rng.pick(&[M::Board, M::Cast, M::Rib]);
        b.block([-w / 2., 0., -0.6], [w / 2., h, 0.6], mat, rng.unit(), paneled(STANDING, w, 3.2));
        b.pop();
    }
}

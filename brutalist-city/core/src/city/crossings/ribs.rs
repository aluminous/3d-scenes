//! A row of concrete frames over the avenue.

use super::Middle;
use crate::builder::{BLOCK, Builder, Face, M};
use crate::city::style::{WARM, bright};
use crate::math::{Rng, Vec2, v2, v3};
use crate::path::HW;

/// Meters from one frame to the next.
pub const SPACING: f64 = 7.4;
const COUNT: i32 = 8;
/// Half the width between the legs, how strong the frames are, and half their depth.
const HALF: f64 = HW - 4.;
const STRONG: f64 = 1.9;
const DEEP: f64 = 0.8;

pub fn build(b: &mut Builder, rng: &mut Rng, middle: Middle) {
    let shape = rng.int(0, 2);
    for j in 0..COUNT {
        let z = (f64::from(j) - f64::from(COUNT - 1) / 2.) * SPACING;
        let eye = middle.camera(z).y;
        frame(b, &inside(shape, eye), z, rng.unit());
        if j % 2 == 1 {
            for side in [-1., 1.] {
                let x = side * (HALF - 0.1);
                b.block([x - 0.08, 2.2, z - 0.3], [x + 0.08, 3.4, z + 0.3], M::Lamp, 0.2, BLOCK);
                b.light(side * (HALF - 0.7), 2.8, z, bright(WARM, 40.), 14., 0);
            }
        }
    }
}

/// The inner line of a frame, from the foot on the right over the camera at height `eye` to the foot on the left.
fn inside(shape: i32, eye: f64) -> Vec<Vec2> {
    const W: f64 = HALF;
    let top = eye + if shape == 1 { 11. } else { 9.5 };
    match shape {
        // a gable cut off at the top
        0 => vec![
            v2(-W, 0.),
            v2(-W, top * 0.72),
            v2(-W * 0.45, top + 3.),
            v2(W * 0.45, top + 3.),
            v2(W, top * 0.72),
            v2(W, 0.),
        ],
        // legs that lean inwards
        1 => vec![v2(-W - 3., 0.), v2(-W + 1., top), v2(W - 1., top), v2(W + 3., 0.)],
        // a sloping beam
        _ => vec![v2(-W, 0.), v2(-W, top + 1.), v2(W, top + 4.), v2(W, 0.)],
    }
}

/// The outer line round it.
fn outside(inner: &[Vec2]) -> Vec<Vec2> {
    let last = inner.len() - 1;
    let one = |(k, &at): (usize, &Vec2)| {
        if k == 0 {
            v2(at.x - STRONG, 0.)
        } else if k == last {
            v2(at.x + STRONG, 0.)
        } else {
            let along = (inner[k + 1] - inner[k - 1]).normalize();
            at + along.perp() * STRONG * 1.25
        }
    };
    inner.iter().enumerate().map(one).collect()
}

fn frame(b: &mut Builder, inner: &[Vec2], z: f64, seed: f64) {
    let outer = outside(inner);
    let (back, front) = (z - DEEP, z + DEEP);
    let at = |p: Vec2, z: f64| v3(p.x, p.y, z);
    for (inner, outer) in inner.windows(2).zip(outer.windows(2)) {
        let ([p, q], [r, s]) = ([inner[0], inner[1]], [outer[0], outer[1]]);
        let length = p.distance(q);
        let face = |w: f64, mat: M, e: f64| Face::sized(w, length, mat, seed).e([e; 4]);
        b.quad([at(r, front), at(p, front), at(q, front), at(s, front)], face(STRONG, M::Board, 0.3));
        b.quad([at(p, back), at(r, back), at(s, back), at(q, back)], face(STRONG, M::Board, 0.3));
        b.quad([at(p, front), at(p, back), at(q, back), at(q, front)], face(DEEP * 2., M::Soffit, 0.2));
        b.quad([at(r, back), at(r, front), at(s, front), at(s, back)], face(DEEP * 2., M::Cast, 0.9));
    }
}

//! Plants, the beds they grow in, and cafe tables.

use super::facade::{facing, parts};
use super::shapes::{SIDES, level, paneled, rim, trough};
use crate::builder::{Builder, M, Wall};
use crate::kinds::{Kind, Plant};
use crate::math::{PI, Rng, round};
use crate::people::sitter;

/// Just short of a full turn.
#[expect(clippy::approx_constant)]
pub const TURN: f64 = 6.28;

/// Something that grows, turned any way.
pub fn plant(b: &mut Builder, rng: &mut Rng, kind: Plant, at: [f64; 3], size: f64) {
    let kind = kind.any(rng.unit());
    b.prop(kind, at, rng.unit() * TURN, size, rng.unit(), rng.range(0.92, 1.1));
}

/// Something green on a ledge: from `u0` to `u1` along a wall, at height `v` and `d` meters in front of it.
pub fn ledge(b: &mut Builder, rng: &mut Rng, wall: &Wall, [u0, u1]: [f64; 2], v: f64, d: f64) {
    let yaw = facing(wall);
    let (n, w) = parts(u1 - u0, 2.2, 1);
    for k in 0..n {
        let u = u0 + (f64::from(k) + 0.5) * w;
        if !rng.chance(0.8) {
            continue;
        }
        if rng.chance(0.65) {
            b.prop(Kind::Trail, wall.at(u, v, d).into(), yaw, rng.range(0.8, 1.2), rng.unit(), 1.);
        } else {
            let kind = if rng.chance(0.5) { Kind::Flowers } else { Plant::Bush.any(rng.unit()) };
            b.prop(kind, wall.at(u, v - 0.12, d - 0.2).into(), yaw, rng.range(0.6, 0.85), rng.unit(), 1.);
        }
    }
}

/// A bed with low concrete sides, from the ground at `y0` up to `y1`. The plants of the mix follow each other along its
/// longer side.
pub fn bed(
    b: &mut Builder,
    rng: &mut Rng,
    [x0, x1]: [f64; 2],
    [y0, y1]: [f64; 2],
    [z0, z1]: [f64; 2],
    mix: &[Plant],
    density: f64,
) {
    const RIM: f64 = 0.14;
    let seed = rng.unit();
    b.block([x0, y0, z0], [x1, y1, z1], M::Cast, seed, paneled(SIDES, 9., 9.));
    for [x, z] in rim([x0, x1], [z0, z1], RIM) {
        level(b, x, y1, z, M::Cast, seed);
    }
    let (inner_x, inner_z) = ([x0 + RIM, x1 - RIM], [z0 + RIM, z1 - RIM]);
    level(b, inner_x, y1 - 0.06, inner_z, M::Soil, seed);
    trough(b, inner_x, [y1 - 0.06, y1], inner_z, M::Cast, seed);

    let (w, d) = (x1 - x0, z1 - z0);
    let n = round((w - 0.5) * (d - 0.4) * 1.15 * density).max(2.);
    let kinds = mix.len() as f64;
    for k in 0..n as i32 {
        let along = (f64::from(k) + rng.range(0.2, 0.8)) / n;
        let (x, z) = if w > d {
            (x0 + 0.45 + along * (w - 0.9), rng.range(z0 + 0.4, (z1 - 0.4).max(z0 + 0.41)))
        } else {
            (rng.range(x0 + 0.45, x1 - 0.45), z0 + 0.45 + along * (d - 0.9))
        };
        let which = along * 0.999 * kinds + rng.range(-0.45, 0.45) + kinds;
        let kind = mix[which as usize % mix.len()];
        let size = rng.range(0.75, 1.15);
        plant(b, rng, kind, [x, y1 - 0.08, z], size);
    }
}

/// A cafe table with its chairs, some of them taken, and perhaps a parasol.
pub fn cafe_table(b: &mut Builder, rng: &mut Rng, [x, y, z]: [f64; 3], yaw: f64, shade: bool) {
    b.prop(Kind::Round, [x, y, z], yaw, 1., rng.unit(), 1.);
    if shade {
        b.prop(Kind::Parasol, [x, y, z], yaw, 1., rng.pick(&[0.05, 0.05, 0.2, 0.35, 0.8]), 1.);
    }
    let chairs = rng.int(2, 3);
    let first = rng.unit() * TURN;
    for k in 0..chairs {
        let turn = first + f64::from(k) * TURN / f64::from(chairs) + rng.range(-0.2, 0.2);
        let at = [x + turn.sin() * 0.74, y, z + turn.cos() * 0.74];
        b.prop(Kind::Chair, at, turn + PI, 1., rng.unit(), 1.);
        if rng.chance(0.5) {
            sitter(b, rng, at, turn + PI, true);
        }
    }
}

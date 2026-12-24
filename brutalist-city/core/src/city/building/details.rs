//! Parts that several buildings have.

use crate::builder::{BLOCK, Block, Builder, Face, LOFT, Loft, M, circle};
use crate::city::facade::parts;
use crate::city::shapes::{SIDES, only, outline};
use crate::city::style::{WARM, bright};
use crate::math::{Rng, v3};

/// A row of columns of height `h` under the front of a building, with lamps in the ceiling behind it.
pub fn colonnade(b: &mut Builder, rng: &mut Rng, [x0, x1]: [f64; 2], h: f64, z: f64) {
    let (n, w) = parts(x1 - x0, 6.4, 2);
    let shape = rng.int(0, 2);
    for i in 0..=n {
        let x = (x0 + f64::from(i) * w).clamp(x0 + 0.8, x1 - 0.8);
        let seed = rng.unit();
        match shape {
            0 => {
                let slab = Block { t: 0.3, ab: 0.8, ..only(SIDES) };
                b.block([x - 0.45, 0., z - 1.5], [x + 0.45, h, z + 0.5], M::Board, seed, slab);
            }
            1 => splayed_column(b, x, h, z - 0.5, seed),
            _ => {
                let round = circle(x, z - 0.5, 0.55, 12);
                let skin = Loft { round: true, panel: Some(1.7), e: [0.3, 0.3], a: [0.8, 1.], ..LOFT };
                b.loft((&round, 0.), (&round, h), M::Board, seed, skin);
            }
        }
    }
    for i in (1..n).step_by(2) {
        let x = x0 + (f64::from(i) + 0.5) * w;
        b.block([x - 0.7, h - 0.12, z - 2.4], [x + 0.7, h - 0.02, z - 2.1], M::Lamp, 0.3, BLOCK);
        b.light(x, h - 0.7, z - 2.2, bright(WARM, 30.), 13., 0);
    }
}

/// A column that widens towards the ceiling from halfway up.
fn splayed_column(b: &mut Builder, x: f64, h: f64, z: f64, seed: f64) {
    let square = |w: f64, d: f64| outline([x - w, x + w], [z - d, z + d]);
    let (shaft, head) = (square(0.42, 0.42), square(1.5, 1.));
    let lower = Loft { e: [0.3, 0.2], a: [0.8, 1.], ..LOFT };
    let upper = Loft { e: [0.1, 0.3], ..LOFT };
    b.loft((&shaft, 0.), (&shaft, h * 0.5), M::Board, seed, lower);
    b.loft((&shaft, h * 0.5), (&head, h), M::Board, seed, upper);
}

/// A stenciled block number, `size` meters across. The shader finds the two digits by the seed.
pub fn block_number(b: &mut Builder, rng: &mut Rng, [x, y, z]: [f64; 3], size: f64) {
    let (half, z) = (size / 2., z + 0.03);
    let corners =
        [v3(x - half, y - half, z), v3(x + half, y - half, z), v3(x + half, y + half, z), v3(x - half, y + half, z)];
    b.quad(corners, Face::new([0., 0., 1., 1.], [size; 2], M::Sign, rng.unit()).e([0.4, 0.5, 0.5, 0.4]));
}

/// A wall across the building that leans: its front edge runs from `z[0]` at `y[0]` to `z[1]` at `y[1]`.
pub struct Fin {
    pub x: f64,
    /// Half its thickness.
    pub half: f64,
    pub y: [f64; 2],
    pub z: [f64; 2],
    /// How far back it reaches from its front edge.
    pub depth: f64,
}

pub fn leaning_fin(b: &mut Builder, rng: &mut Rng, fin: Fin) {
    let Fin { x, half, y: [y0, y1], z: [z0, z1], depth } = fin;
    let seed = rng.unit();
    let length = (y1 - y0).hypot(z1 - z0);
    let (l, r) = (x - half, x + half);
    let edge = Face::sized(half * 2., length, M::Cast, seed).e([0.2, 0.8, 0.8, 0.2]);
    let side = Face::sized(depth, length, M::Board, seed).e([0.2, 0.2, 0.9, 0.9]);
    let (b0, b1) = (z0 - depth, z1 - depth);
    b.quad([v3(l, y0, z0), v3(r, y0, z0), v3(r, y1, z1), v3(l, y1, z1)], edge);
    b.quad([v3(r, y0, z0), v3(r, y0, b0), v3(r, y1, b1), v3(r, y1, z1)], side);
    b.quad([v3(l, y0, b0), v3(l, y0, z0), v3(l, y1, z1), v3(l, y1, b1)], side);
    b.quad([v3(r, y0, b0), v3(l, y0, b0), v3(l, y1, b1), v3(r, y1, b1)], edge);
    let top = Face::sized(half * 2., depth, M::Cast, seed).e([1., 0., 0., 1.]);
    b.quad([v3(l, y1, z1), v3(r, y1, z1), v3(r, y1, b1), v3(l, y1, b1)], top);
}

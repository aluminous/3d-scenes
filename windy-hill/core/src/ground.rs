//! The ground, cut in blocks so that what is behind us costs nothing.

use crate::geometry::{finish, Mesh};
use crate::land::*;
use crate::math::*;
use std::ops::Range;

/// A box, from its lower to its upper corner, and what is in it.
pub struct Block<T> {
    pub bounds: [V3; 2],
    pub part: T,
}

const NOTHING: [V3; 2] = [[1e9; 3], [-1e9; 3]];

/// Makes a box hold one more point.
pub fn widen(b: &mut [V3; 2], p: V3) {
    for i in 0..3 {
        b[0][i] = b[0][i].min(p[i]);
        b[1][i] = b[1][i].max(p[i]);
    }
}

/// Cells along the side of a block of the detailed ground.
const CELLS: usize = 32;

/// The triangles of one block, counted from its first corner. All blocks share them.
pub fn hill_index() -> Vec<u16> {
    let row = HN as u16 + 1;
    let cell = |k: usize| {
        let a = (k / CELLS) as u16 * row + (k % CELLS) as u16;
        [a, a + row, a + 1, a + 1, a + row, a + row + 1]
    };
    (0..CELLS * CELLS).flat_map(cell).collect()
}

/// The blocks of the detailed ground: the number of the first corner of each.
pub fn hill_blocks(land: &Land) -> Vec<Block<i32>> {
    let side = HN / CELLS;
    let place = |k: usize| k as f64 / HN as f64 * 2. * HALF - HALF;
    let block = |b: usize| {
        let (i, j) = (b % side * CELLS, b / side * CELLS);
        let mut bounds = NOTHING;
        for (z, x) in (j..=j + CELLS).flat_map(|z| (i..=i + CELLS).map(move |x| (z, x))) {
            widen(&mut bounds, [place(x), f64::from(land.heights[z * (HN + 1) + x]), place(z)]);
        }
        Block { bounds, part: (j * (HN + 1) + i) as i32 }
    };
    (0..side * side).map(block).collect()
}

/// The country beyond: rings that widen with distance, in blocks of bearing and range. The first rings run in under the hill on
/// the side of the cliff; there they are the sea. Seven numbers to a corner: place, normal, height above the sea.
pub fn plain(land: &Land) -> (Mesh, Vec<Block<Range<u32>>>) {
    const AROUND: usize = 720;
    const INNER: usize = 19;
    const RINGS: usize = INNER + 228;
    const WIDE: usize = 30;
    let mut points = Vec::with_capacity((RINGS + 1) * AROUND);
    let mut above = Vec::with_capacity(points.capacity());
    for k in 0..=RINGS {
        let out = (k as f64 - INNER as f64) / (RINGS - INNER) as f64;
        let r = if k < INNER { 290. + k as f64 * 5. } else { 385. * (36000f64 / 385.).powf(out.powf(1.10)) };
        for s in 0..AROUND {
            let (sin, cos) = ((s as f64 + (k % 2) as f64 * 0.5) / AROUND as f64 * TAU).sin_cos();
            let (x, z) = (cos * r, sin * r);
            let far = x.abs().max(z.abs());
            let mut y = if far < HALF {
                if x > 250. && (far < HALF - 13. || land.height(x, z) < SEA + 2.) {
                    SEA
                } else {
                    land.height(x, z)
                }
            } else if k < INNER {
                0.
            } else {
                raw(x, z)
            };
            above.push((y - SEA) as f32);
            y = y.max(SEA);
            // tucked in under the detailed ground
            if far < HALF + 3. && y > SEA {
                y -= if far > HALF - 11. { 0.32 } else { 1.6 };
            }
            points.push([x, y, z].map(|v| f64::from(v as f32)));
        }
    }
    let (mut index, mut blocks) = (Vec::new(), Vec::new());
    let (mut from, mut rings) = (0, INNER);
    while from < RINGS {
        for first in (0..AROUND).step_by(WIDE) {
            let start = index.len() as u32;
            let mut bounds = NOTHING;
            for (k, s) in (from..from + rings).flat_map(|k| (first..first + WIDE).map(move |s| (k, s))) {
                if k < INNER && ((s as f64 + 0.5) / AROUND as f64 * TAU).cos() * 385. < 250. {
                    continue;
                }
                let (a, b) = (k * AROUND + s, k * AROUND + (s + 1) % AROUND);
                let (c, d) = (a + AROUND, b + AROUND);
                index.extend([a, b, c, b, d, c].map(|i| i as u32));
                for i in [a, b, c, d] {
                    widen(&mut bounds, points[i]);
                }
            }
            if index.len() as u32 > start {
                blocks.push(Block { bounds, part: start..index.len() as u32 });
            }
        }
        (from, rings) = (from + rings, 38);
    }
    (finish(&points, index, &above), blocks)
}

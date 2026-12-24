//! Noise in three dimensions, from which the shaders make clouds and mist.
use crate::noise::{Rng, clamp01, lerp};
use std::array::from_fn;

/// Texels along each side of the cube.
const SIDE: usize = 64;

/// A value for each texel in a row.
type Row = [f64; SIDE];

/// A cube of 64³ texels of two bytes, which can be repeated in all directions: billows in the first byte, and in the
/// second one finer cells that eat into their edges.
pub fn volume_noise() -> Vec<u8> {
    let mut rand = Rng::new(77);
    let cells = [4, 8, 14].map(|n| Cells::new(n, &mut rand));
    let lattices = [4, 8, 16].map(|n| Lattice::new(n, &mut rand));
    let mut texels = Vec::with_capacity(SIDE * SIDE * SIDE * 2);
    for z in 0..SIDE {
        for y in 0..SIDE {
            let [c4, c8, c14] = cells.each_ref().map(|layer| layer.row(y, z));
            let [v4, v8, v16] = lattices.each_ref().map(|layer| layer.row(y, z));
            for x in 0..SIDE {
                let billows = (v4[x] * 0.55 + v8[x] * 0.3 + v16[x] * 0.15) * 0.62;
                let billows = billows + (c4[x] * 0.6 + c8[x] * 0.4) * 0.5 - 0.02;
                let edges = c8[x] * 0.55 + c14[x] * 0.45;
                texels.extend([billows, edges].map(|value| (clamp01(value) * 255.0) as u8));
            }
        }
    }
    texels
}

/// Splits the place of a texel into the number of its cell, of `n` along each side, and the place in it.
fn split(texel: usize, n: usize) -> (usize, f64) {
    let place = (texel * n) as f64 / SIDE as f64;
    (place as usize, place.fract())
}

/// Round cells: 1 at a point, 0 where the nearest one is as far away as a cell is wide. Every cell holds one point.
struct Cells {
    n: usize,
    points: Vec<[f32; 3]>,
}

impl Cells {
    fn new(n: usize, rand: &mut Rng) -> Self {
        Cells { n, points: (0..n * n * n).map(|_| [(); 3].map(|()| rand.next() as f32)).collect() }
    }

    fn row(&self, y: usize, z: usize) -> Row {
        let n = self.n;
        let ((y, v), (z, w)) = (split(y, n), split(z, n));
        // the points near the row, by column: where they lie in it, and the square of their distance to the row
        let mut near = vec![[(0.0, 0.0); 9]; n];
        for (k, (c, b)) in [0, 1, 2].into_iter().flat_map(|c| [0, 1, 2].map(|b| (c, b))).enumerate() {
            let first = ((z + c + n - 1) % n * n + (y + b + n - 1) % n) * n;
            for (column, point) in near.iter_mut().zip(&self.points[first..]) {
                let [px, py, pz] = point.map(f64::from);
                let (dy, dz) = (b as f64 - 1.0 + py - v, c as f64 - 1.0 + pz - w);
                column[k] = (px, dy * dy + dz * dz);
            }
        }
        from_fn(|x| {
            let (x, u) = split(x, n);
            let mut nearest: f64 = 1.0;
            for a in 0..3 {
                for (px, rest) in near[(x + a + n - 1) % n] {
                    let dx = a as f64 - 1.0 + px - u;
                    nearest = nearest.min(dx * dx + rest);
                }
            }
            1.0 - nearest.sqrt()
        })
    }
}

/// Random values on a lattice, blended smoothly in between.
struct Lattice {
    n: usize,
    values: Vec<f32>,
}

impl Lattice {
    fn new(n: usize, rand: &mut Rng) -> Self {
        Lattice { n, values: (0..n * n * n).map(|_| rand.next() as f32).collect() }
    }

    fn row(&self, y: usize, z: usize) -> Row {
        let n = self.n;
        let ease = |t: f64| t * t * (3.0 - 2.0 * t);
        let ((y, v), (z, w)) = (split(y, n), split(z, n));
        let (v, w) = (ease(v), ease(w));
        let value = |x, y, z| f64::from(self.values[(z % n * n + y % n) * n + x % n]);
        // blend across the row first, so that along it only pairs are left
        let knot = |x| {
            let near = lerp(value(x, y, z), value(x, y + 1, z), v);
            lerp(near, lerp(value(x, y, z + 1), value(x, y + 1, z + 1), v), w)
        };
        let knots: Vec<f64> = (0..=n).map(knot).collect();
        from_fn(|x| {
            let (x, u) = split(x, n);
            lerp(knots[x], knots[x + 1], ease(u))
        })
    }
}

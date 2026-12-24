//! What the grounds of the cubes have in common: noise to shape them with, and the maps that the renderer reads.

use std::f64::consts::{FRAC_1_SQRT_2, TAU};
use std::sync::LazyLock;

use crate::math::{Rng, clamp01, mix};
use crate::ocean::HALF;
use crate::work::pause;

struct Lattice {
    shuffled: [u8; 512],
    slopes: [(f32, f32); 256],
}
static LATTICE: LazyLock<Lattice> = LazyLock::new(|| {
    let mut r = Rng(77);
    let mut a: [u8; 256] = std::array::from_fn(|i| i as u8);
    for i in (1..256).rev() {
        a.swap(i, (r.next() * (i + 1) as f64) as usize);
    }
    let turn = |i: usize| i as f64 / 256.0 * TAU;
    Lattice { shuffled: std::array::from_fn(|i| a[i & 255]), slopes: std::array::from_fn(|i| (turn(i).cos() as f32, turn(i).sin() as f32)) }
});

/// A number from 0 to 1 for every cell of a grid.
pub fn hash(i: i64, j: i64) -> f64 {
    let p = &LATTICE.shuffled;
    p[p[(i & 255) as usize] as usize + (j & 255) as usize] as f64 / 255.0
}

/// Gradient noise, about -0.7 to 0.7.
pub fn noise(x: f64, z: f64) -> f64 {
    let Lattice { shuffled: p, slopes } = &*LATTICE;
    let (x0, z0) = (x.floor(), z.floor());
    let (a, b) = (x - x0, z - z0);
    let (i, j) = ((x0 as i64 & 255) as usize, (z0 as i64 & 255) as usize);
    let ramp = |t: f64| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (u, v) = (ramp(a), ramp(b));
    let (left, right) = (p[i] as usize + j, p[i + 1] as usize + j);
    let at = |o: usize, a: f64, b: f64| {
        let (sx, sz) = slopes[p[o] as usize];
        sx as f64 * a + sz as f64 * b
    };
    mix(mix(at(left, a, b), at(right, a - 1.0, b), u), mix(at(left + 1, a, b - 1.0), at(right + 1, a - 1.0, b - 1.0), u), v)
}

/// Noise with finer and finer detail, each layer `gain` times as strong as the one before.
pub fn fbm(mut x: f64, mut z: f64, octaves: usize, gain: f64) -> f64 {
    let (mut sum, mut a) = (0.0, 1.0);
    for _ in 0..octaves {
        sum += a * noise(x, z);
        x = x * 2.03 + 17.1;
        z = z * 2.03 - 9.4;
        a *= gain;
    }
    sum
}

/// The smaller of two numbers, with the corner between them rounded over a width of k.
pub fn soft_min(a: f64, b: f64, k: f64) -> f64 {
    let h = clamp01(0.5 + 0.5 * (b - a) / k);
    mix(b, a, h) - k * h * (1.0 - h)
}

/// What is known about a spot of ground when it gets its colour: height, steepness, and openness to the sky.
pub struct Spot {
    pub h: f64,
    pub slope: f64,
    pub open: f64,
}

/// A ground: its height at (x, z); the relief on it, from (x, z, height, slope); and its colour, if it is not just
/// sand, with how far that colour covers the sand.
#[derive(Clone, Copy)]
pub struct Ground {
    pub height: fn(f64, f64) -> f64,
    pub relief: fn(f64, f64, f64, f64) -> f64,
    pub tint: Option<fn(f64, f64, &Spot) -> [f64; 4]>,
}

/// A ground sampled into n x n maps.
pub struct Baked {
    pub n: usize,
    /// Height, normal x, normal z, openness to the sky.
    pub data: Vec<[f32; 4]>,
    pub tint: Option<Vec<[u8; 4]>>,
}

pub async fn bake(n: usize, ground: Ground) -> Baked {
    let cell = 2.0 * HALF / n as f64;
    let place = |i: usize| -HALF + (i as f64 - 0.5) * cell; // of a sample, with a margin of one on every side
    let w = n + 2;
    let mut bare = vec![0f32; w * w];
    for j in 0..w {
        for i in 0..w {
            bare[j * w + i] = (ground.height)(place(i), place(j)) as f32;
        }
        if j % 8 == 0 {
            pause().await;
        }
    }
    let mut high = bare.clone();
    for j in 0..w {
        let (a, b) = (j.saturating_sub(1), (j + 1).min(w - 1));
        for i in 0..w {
            let (c, d) = (i.saturating_sub(1), (i + 1).min(w - 1)); // one-sided along the rim
            let at = |i: usize, j: usize| bare[j * w + i] as f64;
            let slope = f64::hypot((at(d, j) - at(c, j)) / (d - c) as f64, (at(i, b) - at(i, a)) / (b - a) as f64) / cell;
            high[j * w + i] += (ground.relief)(place(i), place(j), at(i, j), slope) as f32;
        }
        if j % 8 == 0 {
            pause().await;
        }
    }
    let at = |i: isize, j: isize| high[(j.clamp(-1, n as isize) + 1) as usize * w + (i.clamp(-1, n as isize) + 1) as usize] as f64;

    // How far the sky is shut out by what stands around at three distances
    let rings = [(0.12, 0.35), (0.4, 0.4), (1.1, 0.35)].map(|(r, share)| {
        let c = (r / cell).round().max(1.0);
        (c as isize, (c * FRAC_1_SQRT_2).round().max(1.0) as isize, c * cell, share)
    });
    let mut data = Vec::with_capacity(n * n);
    let mut tint = ground.tint.map(|_| Vec::with_capacity(n * n));
    for j in 0..n as isize {
        for i in 0..n as isize {
            let h = at(i, j);
            let sx = (at(i + 1, j) - at(i - 1, j)) / (2.0 * cell);
            let sz = (at(i, j + 1) - at(i, j - 1)) / (2.0 * cell);
            let mut shut = 0.0;
            for (c, d, r, share) in rings {
                let around = [(c, 0), (-c, 0), (0, c), (0, -c), (d, d), (-d, d), (d, -d), (-d, -d)];
                let rise = around.map(|(a, b)| ((at(i + a, j + b) - h) / r).max(0.0)).map(|e| e / (1.0 + e * e).sqrt());
                shut += share * rise.iter().sum::<f64>() / 8.0;
            }
            let open = (1.0 - 1.35 * shut).clamp(0.12, 1.0);
            let l = 1.0 / (sx * sx + sz * sz + 1.0).sqrt();
            data.push([h as f32, (-sx * l) as f32, (-sz * l) as f32, open as f32]);
            if let (Some(f), Some(tint)) = (ground.tint, &mut tint) {
                let [r, g, b, cover] = f(place(i as usize + 1), place(j as usize + 1), &Spot { h, slope: sx.hypot(sz), open });
                tint.push([paint(r), paint(g), paint(b), (255.0 * clamp01(cover)) as u8]);
            }
        }
        if j % 8 == 0 {
            pause().await;
        }
    }
    Baked { n, data, tint }
}

/// A colour channel as it is stored: its square root, which keeps detail in the dark.
pub fn paint(c: f64) -> u8 {
    (255.0 * clamp01(c).sqrt()) as u8
}

impl Baked {
    /// Reads the height back: much quicker than working it out again.
    pub fn height(&self, x: f64, z: f64) -> f64 {
        let n = self.n;
        let at = |v: f64| ((v + HALF) * n as f64 / (2.0 * HALF) - 0.5).clamp(0.0, n as f64 - 1.001);
        let (u, v) = (at(x), at(z));
        let (i, j) = (u as usize, v as usize);
        let (a, b, o) = (u - i as f64, v - j as f64, j * n + i);
        let h = |o: usize| self.data[o][0] as f64;
        mix(mix(h(o), h(o + 1), a), mix(h(o + n), h(o + n + 1), a), b)
    }
}

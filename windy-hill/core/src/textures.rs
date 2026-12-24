//! Textures that are worked out on the processor. All of them hold bytes, four to a pixel if not said otherwise.

use crate::land::*;
use crate::math::*;
use crate::places::Places;
use std::sync::Arc;

/// A square texture that the processor looks things up in too.
#[derive(Clone)]
pub struct Lookup {
    pub data: Arc<Vec<u8>>,
    pub size: usize,
    repeats: bool,
}

impl Lookup {
    fn new(data: Vec<u8>, size: usize, repeats: bool) -> Self {
        Self { data: Arc::new(data), size, repeats }
    }

    /// Between the four pixels round a place, as a shader sees it. The whole texture is one unit wide.
    pub fn at(&self, x: f64, y: f64, channel: usize) -> f64 {
        let n = self.size as i32;
        let (x, y) = (x * f64::from(n) - 0.5, y * f64::from(n) - 0.5);
        let (i, j) = (x.floor(), y.floor());
        let (f, g) = (x - i, y - j);
        let wrap = |k: i32| if self.repeats { k.rem_euclid(n) } else { k.clamp(0, n - 1) } as usize;
        let (i, j) = (i as i32, j as i32);
        let at = |i, j| f64::from(self.data[(wrap(j) * self.size + wrap(i)) * 4 + channel]) / 255.;
        mix(mix(at(i, j), at(i + 1, j), f), mix(at(i, j + 1), at(i + 1, j + 1), f), g)
    }
}

/// The noise that every surface is painted with. It repeats. Two layered noises, cells between them, and a tooth of single pixels.
pub fn noise_tile() -> Lookup {
    const N: usize = 256;
    let layered = |period: i32, seed: i32| -> Vec<f32> {
        let mut out = Vec::with_capacity(N * N);
        for y in 0..N {
            for x in 0..N {
                let (mut a, mut r, mut n, mut period) = (0.5, 0., 0., period);
                for i in 0..5 {
                    let p = f64::from(period);
                    r += a * noise(x as f64 / N as f64 * p, y as f64 / N as f64 * p, seed + i, period);
                    n += a;
                    a *= 0.52;
                    period *= 2;
                }
                out.push((r / n) as f32);
            }
        }
        // stretched, so that a threshold means the same share of the picture in both
        let mut sorted = out.clone();
        sorted.sort_by(f32::total_cmp);
        let lo = f64::from(sorted[N * N / 50]);
        let hi = f64::from(sorted[N * N * 98 / 100]);
        out.iter_mut().for_each(|v| *v = clamp((f64::from(*v) - lo) / (hi - lo), 0., 1.) as f32);
        out
    };
    let (a, b) = (layered(5, 1), layered(7, 51));
    const C: i32 = 14;
    let points: Vec<[f64; 2]> = (0..C * C).map(|i| [hash(i, 3, 5), hash(i, 9, 6)]).collect();
    let mut data = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let (u, v) = (x as f64 / N as f64 * f64::from(C), y as f64 / N as f64 * f64::from(C));
            let (i, j) = (u as i32, v as i32);
            let mut near = 9f64;
            for b in j - 1..=j + 1 {
                for a in i - 1..=i + 1 {
                    let q = points[(b.rem_euclid(C) * C + a.rem_euclid(C)) as usize];
                    near = near.min(hypot(f64::from(a) + q[0] - u, f64::from(b) + q[1] - v));
                }
            }
            let k = y * N + x;
            let tooth = hash(x as i32, y as i32, 77);
            data.extend(
                [f64::from(a[k]), clamp(near * 0.62, 0., 1.), f64::from(b[k]), tooth].map(|v| (v * 255.) as u8),
            );
        }
    }
    Lookup::new(data, N, true)
}

/// Noise in a cube for the clouds, two half floats to a point: domes with sharp valleys, the shape of a billow, and a slow drift.
pub fn billows() -> (Vec<u16>, u32) {
    const N: usize = 64;
    const C: i32 = 6;
    let points: Vec<V3> = (0..C * C * C).map(|i| [hash(i, 1, 91), hash(i, 2, 92), hash(i, 3, 93)]).collect();
    let mut out = Vec::with_capacity(N * N * N * 2);
    let at = |k: usize| k as f64 / N as f64 * f64::from(C);
    for z in 0..N {
        for y in 0..N {
            for x in 0..N {
                let (u, v, s) = (at(x), at(y), at(z));
                let (i, j, k) = (u as i32, v as i32, s as i32);
                let mut near = 9f64;
                for c in k - 1..=k + 1 {
                    for b in j - 1..=j + 1 {
                        for a in i - 1..=i + 1 {
                            let w = |k: i32| k.rem_euclid(C);
                            let q = points[((w(c) * C + w(b)) * C + w(a)) as usize];
                            let off = |k: i32, q: f64, u: f64| (f64::from(k) + q * 0.86 + 0.07 - u).powi(2);
                            near = near.min(off(a, q[0], u) + off(b, q[1], v) + off(c, q[2], s));
                        }
                    }
                }
                let turn = |v: f64| TAU * v / f64::from(C);
                let drift = (2. * turn(u) + TAU * turn(v).sin() * 0.3).sin()
                    + (2. * turn(s) + TAU * turn(u).cos() * 0.3 + turn(v)).sin();
                out.push(half((1. - near * 0.95).max(0.).sqrt()));
                out.push(half(0.5 + 0.25 * drift));
            }
        }
    }
    (out, N as u32)
}

/// A half float.
pub fn half(v: f64) -> u16 {
    let bits = (v.abs() as f32).to_bits();
    let exponent = (bits >> 23) as i32 - 112;
    let size = if exponent <= 0 {
        round(v.abs() * 16777216.) as u16
    } else {
        ((exponent as u32) << 10 | (bits >> 13) & 0x3ff) as u16 + (bits >> 12 & 1) as u16
    };
    if v < 0. {
        size | 0x8000
    } else {
        size
    }
}

/// Which way the detailed ground faces at every corner of its grid, and on ever coarser ones: x and z of its normal, two half
/// floats to a corner.
pub fn normals(land: &Land) -> Vec<Vec<u16>> {
    let at = |i: usize, j: usize| f64::from(land.heights[j.min(HN) * (HN + 1) + i.min(HN)]);
    let step = 4. * HALF / HN as f64;
    let normal = |(i, j): (usize, usize)| {
        let n = norm([
            (at(i.saturating_sub(1), j) - at(i + 1, j)) / step,
            1.,
            (at(i, j.saturating_sub(1)) - at(i, j + 1)) / step,
        ]);
        [n[0], n[2]]
    };
    let mut level: Vec<[f64; 2]> = (0..=HN).flat_map(|j| (0..=HN).map(move |i| (i, j))).map(normal).collect();
    let mut side = HN + 1;
    let mut out = Vec::new();
    loop {
        out.push(level.iter().flatten().map(|v| half(*v)).collect());
        if side == 1 {
            return out;
        }
        let half_side = side / 2;
        let smaller = |(i, j): (usize, usize)| {
            let four = [0, 1, side, side + 1].map(|k| level[2 * j * side + 2 * i + k]);
            [0, 1].map(|c| four.iter().map(|n| n[c]).sum::<f64>() / 4.)
        };
        level = (0..half_side).flat_map(|j| (0..half_side).map(move |i| (i, j))).map(smaller).collect();
        side = half_side;
    }
}

/// What the ground is, over the whole detailed square: distance to the middle of the path (8 m), distance to the nearest rock or
/// trunk (4 m), what the path is made of. Distances, not coverage, so every edge cut from them stays sharp up close.
pub fn mask(land: &Land, paths: &Paths, places: &Places) -> Lookup {
    const N: usize = 1024;
    const CELL: f64 = 2. * HALF / N as f64;
    let mut data = vec![255u8; N * N * 4];
    // every pixel within `reach` of a place, with its own place
    let around = |x: f64, z: f64, reach: f64, visit: &mut dyn FnMut(usize, f64, f64)| {
        let from = |v: f64| clamp(((v - reach + HALF) / CELL).floor(), 0., N as f64 - 1.) as usize;
        let to = |v: f64| clamp(((v + reach + HALF) / CELL).ceil(), 0., N as f64 - 1.) as usize;
        for j in from(z)..=to(z) {
            for i in from(x)..=to(x) {
                visit((j * N + i) * 4, (i as f64 + 0.5) * CELL - HALF, (j as f64 + 0.5) * CELL - HALF);
            }
        }
    };
    for p in &paths.points {
        around(p[0], p[1], 9., &mut |k, x, z| {
            let d = (hypot(x - p[0], z - p[1]) / 8. * 255.).min(254.);
            if d < f64::from(data[k]) {
                data[k] = d as u8;
                data[k + 2] = (p[2] * 255.) as u8;
            }
        });
    }
    let mut stand = |x: f64, z: f64, reach: f64, distance: &dyn Fn(f64, f64) -> f64| {
        around(x, z, reach, &mut |k, x, z| {
            let d = clamp(distance(x, z) / 4. * 255., 0., 255.);
            if d < f64::from(data[k + 1]) {
                data[k + 1] = d as u8;
            }
        });
    };
    for r in &places.rocks {
        let [x, _, z] = r.at;
        match r.hero() {
            Some(stone) => stand(x, z, stone.reach + 4.5, &|x, z| r.gap(stone, [x, land.height(x, z), z]).0),
            None => {
                let foot = r.radius * 0.8;
                stand(x, z, foot + 4., &|a, b| hypot(a - x, b - z) - foot);
            }
        }
    }
    for t in &places.trees {
        stand(t.x, t.z, 4., &|x, z| hypot(x - t.x, z - t.z) - 0.5);
    }
    Lookup::new(data, N, false)
}

/// How far the open water is from the nearest thing that breaks it: the foot of the cliff, a stack, a fallen block.
/// One byte to a pixel, 2 m wide, a quarter of a metre to a step. The shaders have the same corner and size.
pub struct Shore {
    pub data: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

impl Shore {
    /// The middle of a pixel.
    pub fn place(i: u32, j: u32) -> [f64; 2] {
        [281. + f64::from(i) * 2., -469. + f64::from(j) * 2.]
    }

    /// Metres from there to it, 64 at most.
    pub fn at(&self, x: f64, z: f64) -> f64 {
        let (i, j) = ((x - 280.) / 2., (z + 470.) / 2.);
        if i < 0. || j < 0. || i >= f64::from(self.width) || j >= f64::from(self.height) {
            return 64.;
        }
        f64::from(self.data[j as usize * self.width as usize + i as usize]) / 4.
    }
}

pub fn shore(places: &Places) -> Shore {
    const W: usize = 256;
    const H: usize = 384;
    let place = |i: usize, j: usize| Shore::place(i as u32, j as u32);
    let mut data = Vec::with_capacity(W * H);
    for j in 0..H {
        for i in 0..W {
            let [x, z] = place(i, j);
            data.push(clamp((past_cliff(x, z) - 8.5) * 4., 0., 255.) as u8);
        }
    }
    for r in &places.rocks {
        let Some(stone) = r.hero() else { continue };
        if r.at[0] <= 250. || r.at[1] - stone.reach >= SEA {
            continue;
        }
        let reach = stone.reach + 40.;
        let cell = |v: f64, n: usize| clamp((v / 2.).trunc(), 0., n as f64 - 1.) as usize;
        for j in cell(r.at[2] - reach + 470., H)..=cell(r.at[2] + reach + 470., H) {
            for i in cell(r.at[0] - reach - 280., W)..=cell(r.at[0] + reach - 280., W) {
                let (d, [x, z]) = (&mut data[j * W + i], place(i, j));
                // the ball round it is farther than what was found already
                if hypot(x - r.at[0], z - r.at[2]) - stone.reach > f64::from(*d) / 4. {
                    continue;
                }
                *d = (clamp(r.gap(stone, [x, SEA, z]).0 * 4., 0., 255.) as u8).min(*d);
            }
        }
    }
    Shore { data, width: W as u32, height: H as u32 }
}

/// All smaller versions of a texture, the full one first. `bytes`: how many to a pixel.
pub fn mips(data: &[u8], size: usize, bytes: usize) -> Vec<Vec<u8>> {
    let mut out = vec![data.to_vec()];
    let mut n = size;
    while n > 1 {
        let (from, half) = (&out[out.len() - 1], n / 2);
        let mut to = Vec::with_capacity(half * half * bytes);
        for y in 0..half {
            for x in 0..half {
                for c in 0..bytes {
                    let at = |i: usize, j: usize| u32::from(from[((y * 2 + j) * n + x * 2 + i) * bytes + c]);
                    to.push(((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) / 4) as u8);
                }
            }
        }
        out.push(to);
        n = half;
    }
    out
}

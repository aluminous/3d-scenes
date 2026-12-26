//! The face of the full moon: dark seas where they lie, and the bright craters.

use crate::gpu::*;
use wgpu::*;

pub const N: usize = 128;

/// Latitude and longitude of the middle in degrees, as seen from the north, and how wide, against the moon's radius.
const SEAS: [[f32; 3]; 21] = [
    [34., -16., 0.33],  // rains
    [27., 18., 0.20],   // serenity
    [8., 30., 0.24],    // tranquility
    [17., 58., 0.13],   // crises
    [-6., 51., 0.19],   // plenty
    [-15., 35., 0.10],  // nectar
    [-20., -16., 0.20], // clouds
    [-24., -39., 0.12], // moisture
    [19., -58., 0.25],  // the ocean of storms, in parts
    [4., -46., 0.25],
    [40., -52., 0.16],
    [-8., -36., 0.17],
    [-10., -23., 0.13], // the known one
    [7., -29., 0.15],   // islands
    [13., 4., 0.09],    // vapors
    [2., 1., 0.05],     // the bay in the middle
    [57., -24., 0.07],  // cold, a long band
    [58., -8., 0.07],
    [58., 8., 0.07],
    [55., 22., 0.07],
    [47., -31., 0.07], // rainbows
];
/// The same for bright craters with rays, and how far these go.
const BRIGHT: [[f32; 4]; 4] =
    [[-43., -11., 0.035, 1.1], [9.6, -20., 0.04, 0.28], [8., -38., 0.02, 0.18], [23.7, -47.5, 0.025, 0.12]];

fn at(lat: f32, lon: f32) -> [f32; 3] {
    let ((s, c), (sl, cl)) = (lat.to_radians().sin_cos(), lon.to_radians().sin_cos());
    [c * sl, s, c * cl]
}

fn rough(x: f32, y: f32, k: u32) -> f32 {
    let hash = |x: i32, y: i32| {
        let mut n = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ k;
        n = (n ^ (n >> 13)).wrapping_mul(0x5bd1_e995);
        ((n ^ (n >> 15)) & 0xffff) as f32 / 65535.
    };
    let (mut sum, mut much, mut size) = (0., 0.5, 5.);
    for _ in 0..4 {
        let (x, y) = (x * size + 31.7, y * size + 17.3);
        let (i, j) = (x.floor(), y.floor());
        let s = |t: f32| t * t * (3. - 2. * t);
        let (u, v) = (s(x - i), s(y - j));
        let (i, j) = (i as i32, j as i32);
        let row = |j| hash(i, j) * (1. - u) + hash(i + 1, j) * u;
        sum += much * (row(j) * (1. - v) + row(j + 1) * v - 0.5);
        much *= 0.55;
        size *= 2.1;
    }
    sum
}

/// How bright it is, 0 to 1, at a point of the disc, -1 to 1 to the right and up.
fn face(x: f32, y: f32) -> f32 {
    let r = x.hypot(y).max(1e-6);
    let k = (0.999 / r).min(1.);
    let (x, y) = (x * k, y * k);
    let p = [x, y, (1. - x * x - y * y).max(0.).sqrt()];
    let far = |c: [f32; 3]| (p[0] * c[0] + p[1] * c[1] + p[2] * c[2]).clamp(-1., 1.).acos();
    // neighbors run together
    let edge = 0.55 * rough(x, y, 7);
    let sum: f32 = SEAS.iter().map(|[lat, lon, wide]| (-1.1 * (far(at(*lat, *lon)) / wide).powi(2)).exp()).sum();
    let t = ((sum + edge - 0.22) / 0.42).clamp(0., 1.);
    let sea = t * t * (3. - 2. * t);
    let mut v = 0.86 - 0.40 * sea * (1. + 0.5 * rough(x, y, 23)) + 0.16 * rough(x, y, 41);
    for (k, [lat, lon, wide, rays]) in (0..).zip(BRIGHT) {
        let c = at(lat, lon);
        let d = far(c);
        let turn = (y - c[1]).atan2(x - c[0]);
        let ray = (rough(turn.cos() * 0.9, turn.sin() * 0.9, 90 + k) * 3.).clamp(0., 1.);
        v += 0.30 * (-(d / wide).powi(2)).exp() + 0.24 * ray * (1. - d / rays).max(0.);
    }
    v.clamp(0., 1.)
}

pub fn picture(gpu: &Gpu) -> TextureView {
    let half = N as f32 / 2.;
    let mut levels: Vec<Vec<f32>> = vec![(0..N * N)
        .map(|i| face(((i % N) as f32 + 0.5) / half - 1., 1. - ((i / N) as f32 + 0.5) / half))
        .collect()];
    let mut n = N;
    while n > 4 {
        let from = &levels[levels.len() - 1];
        let next = (0..n * n / 4)
            .map(|i| {
                let i = i / (n / 2) * 2 * n + i % (n / 2) * 2;
                (from[i] + from[i + 1] + from[i + n] + from[i + n + 1]) / 4.
            })
            .collect();
        levels.push(next);
        n /= 2;
    }
    let levels: Vec<Vec<u8>> =
        levels.iter().map(|l| l.iter().map(|v| (v * 255.).round() as u8).collect()).collect();
    let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
    let t = gpu.texture("moon", [N as u32, N as u32, 1], TextureFormat::R8Unorm, usage, levels.len() as u32, 1);
    gpu.fill(&t, 0, &levels.iter().map(|l| &l[..]).collect::<Vec<_>>());
    t.create_view(&Default::default())
}

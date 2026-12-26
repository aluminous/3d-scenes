//! Dark rock that looks out of the sand: ridges and stumps of layered stone.

pub struct Outcrop {
    pub at: [f32; 2],
    /// Which way it runs, in degrees, half its length and half its width.
    pub along: f32,
    pub half: [f32; 2],
    /// The height of its top.
    pub top: f32,
}

fn hash(x: i32, y: i32, k: u32) -> f32 {
    let mut n =
        (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ k.wrapping_mul(0xcb1a_b31f);
    n = (n ^ (n >> 13)).wrapping_mul(0x5bd1_e995);
    n = (n ^ (n >> 15)).wrapping_mul(0x5bd1_e995);
    ((n ^ (n >> 13)) & 0xffff) as f32 / 65535.
}

pub fn noise(x: f32, y: f32, k: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let s = |t: f32| t * t * (3. - 2. * t);
    let (u, v) = (s(x - i), s(y - j));
    let (i, j) = (i as i32, j as i32);
    let a = hash(i, j, k) * (1. - u) + hash(i + 1, j, k) * u;
    let b = hash(i, j + 1, k) * (1. - u) + hash(i + 1, j + 1, k) * u;
    a * (1. - v) + b * v
}

/// Sharp ridges between soft valleys, 0 to about 1. `finest`: nothing smaller than this many meters.
fn crags(x: f32, y: f32, size: f32, finest: f32, k: u32) -> f32 {
    let (mut size, mut much, mut sum, mut all, mut k) = (size, 1., 0., 0., k);
    while size > finest {
        let v = 1. - (noise(x / size, y / size, k) * 2. - 1.).abs();
        sum += v * v * much;
        all += much;
        much *= 0.55;
        size *= 0.47;
        k += 7;
    }
    if all > 0. {
        sum / all
    } else {
        0.5
    }
}

/// The hard ground under the sand: nearly flat, round 0.
pub fn floor(x: f32, y: f32) -> f32 {
    // ends where the land does and begins anew
    let a = std::f32::consts::TAU / 4096.;
    1.2 * (3. * a * x + 1.).sin() * (2. * a * y).cos() + 0.7 * (5. * a * y + 2. * a * x).sin()
}

/// The height of the rock, or of the hard ground, which lies `deep` below 0.
pub fn rock(all: &[Outcrop], x: f32, y: f32, finest: f32, deep: f32) -> f32 {
    let mut best = floor(x, y) - deep;
    for (n, o) in all.iter().enumerate() {
        let k = 100 + n as u32 * 31;
        let (dx, dy) = (x - o.at[0], y - o.at[1]);
        let far = o.half[0].max(o.half[1]) * 2.2;
        if dx.abs() > far || dy.abs() > far {
            continue;
        }
        // the outline wanders
        let wide = o.half[1];
        let dx = dx + (noise(x / wide, y / wide, k) - 0.5) * wide * 1.1;
        let dy = dy + (noise(x / wide, y / wide, k + 1) - 0.5) * wide * 1.1;
        let (s, c) = o.along.to_radians().sin_cos();
        let (u, v) = ((dx * c + dy * s) / o.half[0], (dy * c - dx * s) / o.half[1]);
        let r = (u * u + v * v).sqrt();
        // a steep scarp on one side, a long slope on the other: the layers lie tilted
        let dip = 0.30 * v;
        let body = 1.25 - r.powf(1.6) * 1.15 + dip * (1. - (r - 1.).clamp(0., 1.));
        let rough = crags(x, y, wide * 0.8, finest, k + 2);
        let mut h = o.top * (body.min(1.05) * (0.62 + 0.5 * rough) - 0.10);
        // hard and soft layers in turn: steps
        let layer = (o.top * 0.16).max(1.6);
        let bed = h / layer + 0.6 * noise(x / 40., y / 40., k + 3);
        let t = bed - bed.floor();
        let step = bed.floor() + (t * 1.9 - 0.45).clamp(0., 1.);
        h += (step - bed) * layer * 0.75;
        best = best.max(h);
    }
    best
}

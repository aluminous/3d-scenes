//! What the wind blows sand against: ridges and stumps of layered stone, roughly. What is seen of them later is far more
//! ragged (`rocks.rs` of the core).
use rolling_dunes::rocks::{noise, Outcrop};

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
        let far = o.half[0].max(o.half[1]) * 2.2;
        if (x - o.at[0]).abs() > far || (y - o.at[1]).abs() > far {
            continue;
        }
        let wide = o.half[1];
        let [u, v] = o.place(n, x, y);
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

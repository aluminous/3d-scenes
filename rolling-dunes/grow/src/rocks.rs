//! What the wind blows sand against: ridges and stumps of layered stone, roughly. What is seen of them later is far more
//! ragged (`rocks.rs` of the core).
use rolling_dunes::rocks::{noise, Outcrop};

const fn o(x: f32, y: f32, along: f32, long: f32, wide: f32, top: f32) -> Outcrop {
    Outcrop { at: [x, y], along, half: [long, wide], top, mesa: None }
}

/// Those that the land was grown with. Later they made way for others (`bedrock.rs` of the core).
pub static PAN: [Outcrop; 5] = [
    o(420., 1500., 15., 95., 34., 27.),
    o(560., 1610., 40., 34., 18., 14.),
    o(1650., 520., 70., 120., 40., 33.),
    o(1480., 1700., 120., 70., 26., 21.),
    o(300., 480., 95., 60., 24., 18.),
];

/// Those of the great sand sea. They stand in the hollows.
pub static ERG: [Outcrop; 12] = [
    o(1496., 3672., 65., 200., 68., 58.),
    o(1720., 3850., 40., 70., 36., 38.),
    o(4512., 920., 100., 170., 62., 60.),
    o(4380., 1180., 130., 60., 34., 36.),
    o(6192., 4944., 20., 190., 80., 72.),
    o(6440., 5090., 60., 75., 40., 44.),
    o(4944., 2312., 155., 110., 50., 47.),
    o(5184., 7288., 130., 150., 55., 55.),
    o(3096., 7328., 75., 120., 58., 44.),
    o(304., 1256., 10., 95., 45., 42.),
    o(7968., 8040., 45., 80., 40., 40.),
    o(3152., 944., 170., 65., 30., 34.),
];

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

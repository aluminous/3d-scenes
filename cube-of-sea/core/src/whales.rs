//! Models of the whale and the dolphin. Both are one unit long, nose at x = 0.5, back up. See shape.rs for the tools.
//!
//! Every corner also gets four numbers that tell the graphics chip how it moves: where along the spine it hangs (0 nose,
//! 1 tail), how far out on a fin it is, and the height and side of that fin's root, about which the fin turns.

use std::array::from_fn;
use std::f64::consts::PI;

use crate::math::{V3, clamp01, mix, mix3, smooth, v3};
use crate::shape::{Curves, Model, Rig, Shape, blade, melt, torso};
use crate::terrain::noise;

/// Takes cross-sections from nose to tail, [s, top, bottom, half width, height of the widest line], and gives them as shape.rs wants them.
fn sections<const N: usize>(mut list: [[f64; 5]; N]) -> [[f64; 5]; N] {
    list.reverse();
    list.map(|[s, top, bottom, wide, mid]| [0.5 - s, top, bottom, wide, mid])
}

/// Numbers for the rig: the body bends with the spine, the flippers keep their shape and turn about their roots.
/// flipper: the one at z > 0. It grows from `root` and is so long.
fn rig(p: V3, flipper: impl Fn(V3) -> f64, root: V3, length: f64) -> Rig {
    let (s, q) = (clamp01(0.5 - p.x), v3(p.x, p.y, p.z.abs()));
    let (own, far) = (flipper(q), q.distance(root) / length);
    if own > 0.012 || far < 0.05 {
        return [s, 0.0, 0.0, 0.0];
    }
    let out = clamp01(far * smooth(0.012, 0.004, own));
    [mix(s, 0.5 - root.x, smooth(0.0, 0.25, out)), out, root.y, root.z.copysign(p.z)]
}

// ---------------------------------------------------------------- humpback whale

const WHALE: [[f64; 5]; 16] = [
    [0.000, 0.004, -0.010, 0.006, -0.002], [0.015, 0.013, -0.028, 0.024, -0.006], [0.05, 0.023, -0.052, 0.046, -0.014], [0.10, 0.034, -0.076, 0.063, -0.022],
    [0.15, 0.046, -0.095, 0.076, -0.026], [0.20, 0.056, -0.108, 0.087, -0.024], [0.28, 0.068, -0.120, 0.098, -0.016], [0.38, 0.077, -0.120, 0.102, -0.010],
    [0.50, 0.075, -0.104, 0.095, -0.006], [0.60, 0.066, -0.082, 0.078, -0.004], [0.70, 0.053, -0.057, 0.054, -0.002], [0.80, 0.038, -0.036, 0.031, 0.0],
    [0.88, 0.026, -0.024, 0.017, 0.0], [0.94, 0.017, -0.015, 0.010, 0.0], [0.985, 0.009, -0.009, 0.008, 0.0], [1.000, 0.004, -0.004, 0.006, 0.0],
];

/// cell: how finely it is worked out.
pub async fn whale(cell: f64) -> Model {
    let sections = sections(WHALE);
    let body = torso(&sections, 2.3);
    // Flippers a third as long as the whale, with knobs along the front
    let edge = Curves::new(&[
        [0.0, 0.046, -0.046, 0.021, 0.0], [0.18, 0.040, -0.043, 0.017, 0.002], [0.4, 0.041, -0.040, 0.013, 0.003],
        [0.65, 0.034, -0.035, 0.010, 0.0], [0.88, 0.020, -0.024, 0.0075, -0.008], [1.0, 0.006, -0.010, 0.0045, -0.014],
    ]);
    let outline: [_; 49] = from_fn(|i| {
        let s = i as f64 / 48.0;
        let knob = (s * PI * 9.0).sin().max(0.0).powf(1.5) * 0.0065 * smooth(0.1, 0.25, s);
        [s, edge.at(s, 0) + knob, edge.at(s, 1), edge.at(s, 2), edge.at(s, 3)]
    });
    let root = v3(0.215, -0.062, 0.062);
    let flipper = blade(root, v3(0.085, -0.115, 0.355), v3(1.0, 0.0, 0.35), &outline);
    let outline = [[0.0, 0.060, -0.040, 0.016, 0.0], [0.5, 0.029, -0.022, 0.011, 0.0], [0.8, 0.013, -0.014, 0.0075, 0.0], [1.0, 0.0, -0.009, 0.0045, 0.0]];
    let dorsal = blade(v3(-0.145, 0.030, 0.0), v3(-0.180, 0.090, 0.0), V3::X, &outline);
    // The tail is ragged along the back
    let front = Curves::new(&[[0.0, 0.040], [0.2, 0.040], [0.5, 0.030], [0.8, 0.014], [1.0, -0.006]]);
    let back = Curves::new(&[[0.0, -0.020], [0.10, -0.034], [0.45, -0.030], [0.8, -0.024], [1.0, -0.014]]);
    let thick = Curves::new(&[[0.0, 0.013], [0.3, 0.010], [0.7, 0.007], [1.0, 0.004]]);
    let outline: [_; 33] = from_fn(|i| {
        let s = i as f64 / 32.0;
        let tooth = 0.0016 * (s * 34.0).sin() * smooth(0.1, 0.3, s) * smooth(1.0, 0.8, s);
        [s, front.at(s, 0), back.at(s, 0) - tooth, thick.at(s, 0), 0.006 * s * s]
    });
    let fluke = blade(v3(-0.468, 0.0, 0.0), v3(-0.522, 0.004, 0.178), V3::X, &outline);
    // Round knobs on the snout and the jaw
    let row = |n: usize, first: V3, step: V3| (0..n).map(move |i| first + step * i as f64);
    let snout = row(7, v3(0.465, 0.017, 0.0), v3(-0.032, 0.0055, 0.0)).chain(row(6, v3(0.458, 0.006, 0.026), v3(-0.036, 0.0025, 0.008)));
    let lumps: Vec<_> = snout.chain(row(5, v3(0.470, -0.022, 0.026), v3(-0.034, -0.007, 0.0085))).collect();
    let field = |p: V3| {
        let p = v3(p.x, p.y, p.z.abs());
        let mut d = body(p);
        if p.x > 0.24 {
            for lump in &lumps {
                let e = p.distance(*lump);
                if e < 0.05 {
                    d = melt(d, (e - 0.0075).max(d - 0.0055), 0.006);
                }
            }
        }
        if p.z > 0.02 && p.x > 0.02 && p.x < 0.32 {
            d = melt(d, flipper(p), 0.030);
        }
        if p.x > -0.24 && p.x < -0.05 {
            d = melt(d, dorsal(p), 0.030);
        }
        if p.x < -0.38 {
            d = melt(d, fluke(p), 0.022);
        }
        d
    };

    let (slate, flank, white) = ([0.098, 0.118, 0.142], [0.150, 0.178, 0.208], [0.74, 0.78, 0.79]);
    let mouth = Curves::new(&[[0.0, 0.0], [0.05, -0.004], [0.11, -0.014], [0.165, -0.034], [0.20, -0.054]]); // things.wgsl draws the lips along about the same line
    let paint = |p: V3, n: V3, _: f64| {
        let (s, side) = (0.5 - p.x, p.z.abs());
        let blot = noise(p.x * 17.0 + 3.0, p.z * 21.0) + 0.6 * noise(p.x * 41.0, p.z * 37.0 + p.y * 30.0 + 9.0);
        if side > 0.075 && flipper(v3(p.x, p.y, side)) < 0.006 {
            return mix3(mix3(white, flank, smooth(0.20, 0.55, blot + 0.25 * n.y)), white, smooth(0.15, 0.30, side) * 0.6);
        }
        let dark = mix3(flank, slate, smooth(-0.02, 0.05, p.y));
        if s > 0.93 {
            let edge = smooth(0.1, 0.45, blot) + smooth(0.13, 0.17, side) + smooth(0.992, 1.012, s);
            return if n.y < 0.0 { mix3(white, slate, clamp01(edge)) } else { dark };
        }
        // Pale from the chin to the navel, with a ragged edge
        let low = if s < 0.2 { mouth.at(s, 0) - 0.012 } else { mix(-0.062, -0.078, smooth(0.2, 0.55, s)) };
        mix3(dark, white, smooth(0.012, -0.012, p.y - low + 0.020 * blot) * smooth(0.74, 0.55, s))
    };
    let mut shape = Shape::default();
    shape.field(field, [v3(-0.56, -0.14, -0.40), v3(0.52, 0.11, 0.40)], cell, 0.05, paint, |p| rig(p, &flipper, root, 0.33)).await;
    shape.pack()
}

// ---------------------------------------------------------------- bottlenose dolphin

const DOLPHIN: [[f64; 5]; 17] = [
    [0.000, 0.000, -0.013, 0.006, -0.006], [0.012, 0.007, -0.020, 0.013, -0.006], [0.045, 0.010, -0.026, 0.0185, -0.007], [0.070, 0.015, -0.030, 0.023, -0.007],
    [0.082, 0.028, -0.034, 0.030, -0.005], [0.100, 0.044, -0.041, 0.041, 0.0], [0.135, 0.058, -0.052, 0.054, 0.002], [0.200, 0.072, -0.068, 0.068, 0.0],
    [0.300, 0.086, -0.084, 0.081, 0.0], [0.390, 0.090, -0.089, 0.083, 0.0], [0.500, 0.083, -0.082, 0.074, 0.0], [0.600, 0.068, -0.066, 0.056, 0.0],
    [0.700, 0.050, -0.046, 0.036, 0.0], [0.800, 0.033, -0.030, 0.020, 0.0], [0.880, 0.022, -0.020, 0.012, 0.0], [0.950, 0.013, -0.012, 0.009, 0.0], [1.000, 0.005, -0.005, 0.006, 0.0],
];

/// cell: how finely it is worked out.
pub async fn dolphin(cell: f64) -> Model {
    let sections = sections(DOLPHIN);
    let body = torso(&sections, 2.0);
    let root = v3(0.232, -0.050, 0.050);
    let outline = [[0.0, 0.034, -0.034, 0.014, 0.0], [0.4, 0.028, -0.030, 0.0105, 0.0], [0.8, 0.010, -0.022, 0.0075, 0.0], [1.0, -0.008, -0.018, 0.005, 0.0]];
    let flipper = blade(root, v3(0.128, -0.118, 0.158), v3(1.0, 0.0, 0.3), &outline);
    let outline = [[0.0, 0.070, -0.052, 0.016, 0.0], [0.35, 0.045, -0.030, 0.012, 0.0], [0.7, 0.024, -0.016, 0.0085, 0.0], [1.0, 0.001, -0.012, 0.005, 0.0]];
    let dorsal = blade(v3(-0.010, 0.066, 0.0), v3(-0.092, 0.176, 0.0), v3(1.0, 0.25, 0.0), &outline);
    let outline = [[0.0, 0.036, -0.018, 0.013, 0.0], [0.15, 0.036, -0.030, 0.011, 0.0], [0.5, 0.027, -0.028, 0.009, 0.0], [0.85, 0.008, -0.020, 0.007, 0.0], [1.0, -0.008, -0.016, 0.005, 0.0]];
    let fluke = blade(v3(-0.458, 0.0, 0.0), v3(-0.528, 0.002, 0.128), V3::X, &outline);
    let field = |p: V3| {
        let p = v3(p.x, p.y, p.z.abs());
        let mut d = body(p);
        if p.x > 0.05 && p.x < 0.30 {
            d = melt(d, flipper(p), 0.022);
        }
        if p.x > -0.16 && p.x < 0.10 && p.y > 0.0 {
            d = melt(d, dorsal(p), 0.030);
        }
        if p.x < -0.36 {
            d = melt(d, fluke(p), 0.018);
        }
        d
    };

    let (cape, flank, belly) = ([0.115, 0.148, 0.185], [0.31, 0.37, 0.42], [0.80, 0.83, 0.84]);
    let paint = |p: V3, n: V3, _: f64| {
        let (s, y, side) = (0.5 - p.x, p.y, p.z.abs());
        if side > 0.07 && flipper(v3(p.x, y, side)) < 0.006 {
            return mix3(cape, flank, if n.y < 0.0 { 0.7 } else { 0.15 });
        }
        if s > 0.94 || y > 0.093 {
            return cape;
        }
        let wave = 0.012 * (s * 15.0 + 0.6).sin();
        let mut c = mix3(flank, cape, smooth(0.006, 0.040, y - 0.010 + wave + 0.05 * smooth(0.55, 0.8, s)));
        c = mix3(c, belly, smooth(-0.022, -0.046, y + wave * 0.7 - 0.012 * smooth(0.5, 0.75, s)) * smooth(0.90, 0.72, s));
        if s < 0.09 {
            c = mix3(c, belly, smooth(-0.006, -0.014, y) * 0.9);
        }
        // The smile, and the eye just behind it
        let mouth = smooth(0.0065, 0.002, (y + 0.0085 + 0.10 * (s - 0.10).max(0.0)).abs()) * smooth(0.137, 0.12, s);
        let eye = (s - 0.150).hypot((y - 0.002) * 1.2);
        mix3(c, [0.012, 0.014, 0.018], (0.75 * mouth).max(smooth(0.0145, 0.0095, eye)))
    };
    let mut shape = Shape::default();
    shape.field(field, [v3(-0.56, -0.14, -0.19), v3(0.53, 0.20, 0.19)], cell, 0.05, paint, |p| rig(p, &flipper, root, 0.17)).await;
    shape.pack()
}

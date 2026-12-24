//! Shapes of people and dogs.
//!
//! They face along x and stand at height 0. The seed of a material names the part of the body, which decides on its
//! colour, and the flag names the limb, which decides how it swings: thighs from the hip at 0.92 m, legs from the knee
//! at 0.5 m too, arms from the shoulder at 1.4 m. The first texture coordinate tells how far ahead the hip lies.

use crate::prelude::*;

const TOP: f64 = 1.0;
const LEGS: f64 = 2.0;
const SKIN: f64 = 3.0;
const HAIR: f64 = 4.0;
const SHOES: f64 = 5.0;
/// Not everybody has these.
const SKIRT: f64 = 7.0;
const PACK: f64 = 8.0;
const HAT: f64 = 9.0;
const LONG_HAIR: f64 = 10.0;
/// Below the knee; bare below some skirts.
const SHINS: f64 = 11.0;

/// Limbs of the left side; those of the right one follow by 1.
const THIGH: u8 = 1;
const SHIN: u8 = 3;
const ARM: u8 = 5;

const fn part(part: f64) -> Mat {
    plain([255.0; 3]).seed(part).tone(246.0)
}

/// An oval on its side: centre x, y, z, half its width along x and along z.
type Ring = [f64; 5];

/// A skin round stacked rings, with n steps round.
fn tube(b: &mut Buf, rings: &[Ring], n: u32, m: &Mat) {
    let (i0, k) = (b.n(), rings.len());
    for (q, &[x, y, z, rx, rz]) in rings.iter().enumerate() {
        let (below, above) = (rings[q.saturating_sub(1)], rings[(q + 1).min(k - 1)]);
        let rise = above[1] - below[1];
        let rise = if rise == 0.0 { 1e-3 } else { rise };
        let slope = -((above[3] + above[4]) - (below[3] + below[4])) / 2.0 / rise;
        let l = hypot(1.0, slope);
        for i in 0..=n {
            let t = i as f64 / n as f64 * TAU;
            let (c, s) = (cos(t), sin(t));
            b.v([x + c * rx, y, z + s * rz], [c / l, slope / l * sign(rise), s / l], [0.0, 0.0], m);
        }
    }
    let upwards = rings[k - 1][1] > rings[0][1];
    for q in 0..k as u32 - 1 {
        for i in 0..n {
            let a = i0 + q * (n + 1) + i;
            let c = a + n + 1;
            if upwards {
                b.t(a, c, a + 1);
                b.t(a + 1, c, c + 1);
            } else {
                b.t(a, a + 1, c);
                b.t(a + 1, c + 1, c);
            }
        }
    }
}

/// Shape of a person; `fine` for close by.
pub fn person(fine: bool) -> Buf {
    step!("personGeometry", Buf::default());
    single(if fine { fine_person } else { plain_person })
}
fn fine_person(b: &mut Builder) {
    let face = [
        [0.0, 1.44, 0.0, 0.05, 0.055],
        [0.012, 1.51, 0.0, 0.062, 0.062],
        [0.018, 1.56, 0.0, 0.1, 0.085],
        [0.015, 1.64, 0.0, 0.115, 0.1],
        [0.005, 1.73, 0.0, 0.1, 0.09],
        [0.0, 1.77, 0.0, 0.02, 0.02],
    ];
    let hair = [
        [-0.045, 1.55, 0.0, 0.075, 0.09],
        [-0.022, 1.64, 0.0, 0.115, 0.114],
        [-0.012, 1.74, 0.0, 0.115, 0.108],
        [-0.01, 1.795, 0.0, 0.065, 0.06],
        [-0.01, 1.8, 0.0, 0.0, 0.0],
    ];
    let trunk = [
        [0.0, 0.9, 0.0, 0.1, 0.15],
        [0.0, 1.0, 0.0, 0.108, 0.158],
        [0.0, 1.1, 0.0, 0.105, 0.15],
        [0.01, 1.3, 0.0, 0.13, 0.19],
        [0.0, 1.41, 0.0, 0.105, 0.2],
        [0.0, 1.465, 0.0, 0.055, 0.075],
    ];
    let hips = [[0.0, 0.83, 0.0, 0.09, 0.14], [0.0, 0.92, 0.0, 0.112, 0.162], [0.0, 0.96, 0.0, 0.106, 0.156]];
    tube(b.buf(), &face, 8, &part(SKIN));
    tube(b.buf(), &hair, 8, &part(HAIR));
    tube(b.buf(), &trunk, 8, &part(TOP));
    tube(b.buf(), &hips, 8, &part(LEGS));
    for (right, s) in [(0, -1.0), (1, 1.0)] {
        leg(b, right, s * 0.088);
        arm(b.buf(), right, s);
    }
    let skirt = [[0.0, 1.02, 0.0, 0.118, 0.166], [0.0, 0.8, 0.0, 0.16, 0.205], [0.005, 0.54, 0.0, 0.215, 0.245]];
    let pack = [
        [-0.17, 1.0, 0.0, 0.0, 0.0],
        [-0.175, 1.01, 0.0, 0.07, 0.11],
        [-0.185, 1.1, 0.0, 0.105, 0.14],
        [-0.18, 1.3, 0.0, 0.095, 0.135],
        [-0.155, 1.41, 0.0, 0.055, 0.1],
        [-0.15, 1.425, 0.0, 0.0, 0.0],
    ];
    let hat = [
        [0.0, 1.705, 0.0, 0.2, 0.19],
        [0.0, 1.72, 0.0, 0.2, 0.19],
        [0.0, 1.722, 0.0, 0.125, 0.117],
        [0.0, 1.82, 0.0, 0.105, 0.1],
        [0.0, 1.83, 0.0, 0.0, 0.0],
    ];
    let long_hair = [[-0.075, 1.36, 0.0, 0.045, 0.1], [-0.06, 1.55, 0.0, 0.075, 0.112], [-0.03, 1.7, 0.0, 0.1, 0.108]];
    tube(b.buf(), &skirt, 9, &part(SKIRT));
    tube(b.buf(), &pack, 7, &part(PACK));
    tube(b.buf(), &hat, 9, &part(HAT));
    tube(b.buf(), &long_hair, 7, &part(LONG_HAIR));
}
/// Thigh, shin and shoe, z to the right; `right` is 0 for the left leg.
fn leg(b: &mut Builder, right: u8, z: f64) {
    let thigh = [[0.0, 0.94, z, 0.085, 0.078], [0.005, 0.72, z, 0.076, 0.07], [0.01, 0.48, z, 0.058, 0.055]];
    let shin = [[0.01, 0.53, z, 0.058, 0.054], [-0.005, 0.34, z, 0.058, 0.052], [0.0, 0.07, z, 0.043, 0.04]];
    tube(b.buf(), &thigh, 6, &part(LEGS).flag(THIGH + right));
    tube(b.buf(), &shin, 6, &part(SHINS).flag(SHIN + right));
    let (heel, toe) = (-0.075, 0.18);
    let shoe = [toe - heel, 0.095, 0.085];
    block(b, [(heel + toe) / 2.0, z], shoe, 0.0, &part(SHOES).flag(SHIN + right));
}
/// A box on the ground that is part of a leg: its middle, its length, width and height, and how far ahead the hip lies.
fn block(b: &mut Builder, at: P2, [length, width, height]: P3, hip: f32, m: &Mat) {
    let i0 = b.buf().v.len();
    b.cuboid(at, [1.0, 0.0], length, width, 0.0, height, m);
    for v in &mut b.buf().v[i0..] {
        v.uv[0] = hip;
    }
}
/// Upper arm, forearm and hand on side s.
fn arm(b: &mut Buf, right: u8, s: f64) {
    let z = s * 0.24;
    let upper = [
        [0.0, 1.43, z - s * 0.03, 0.03, 0.03],
        [0.0, 1.4, z, 0.062, 0.055],
        [-0.012, 1.12, z + s * 0.012, 0.047, 0.045],
    ];
    let fore = [[-0.012, 1.13, z + s * 0.012, 0.047, 0.045], [0.05, 0.9, z + s * 0.005, 0.036, 0.034]];
    let hand =
        [[0.045, 0.92, z + s * 0.005, 0.034, 0.028], [0.07, 0.83, z, 0.04, 0.026], [0.078, 0.78, z, 0.012, 0.012]];
    tube(b, &upper, 5, &part(TOP).flag(ARM + right));
    tube(b, &fore, 5, &part(TOP).flag(ARM + right));
    tube(b, &hand, 5, &part(SKIN).flag(ARM + right));
}
fn plain_person(b: &mut Builder) {
    let b = b.buf();
    let hair = [[0.0, 1.48, 0.0, 0.06, 0.06], [0.01, 1.62, 0.0, 0.12, 0.11], [0.0, 1.8, 0.0, 0.06, 0.06]];
    let face = [[0.05, 1.5, 0.0, 0.055, 0.06], [0.06, 1.62, 0.0, 0.085, 0.085], [0.04, 1.72, 0.0, 0.04, 0.05]];
    let trunk = [
        [0.0, 0.86, 0.0, 0.1, 0.16],
        [0.0, 1.1, 0.0, 0.12, 0.2],
        [0.0, 1.4, 0.0, 0.13, 0.27],
        [0.0, 1.47, 0.0, 0.05, 0.08],
    ];
    tube(b, &hair, 4, &part(HAIR));
    tube(b, &face, 4, &part(SKIN));
    tube(b, &trunk, 5, &part(TOP));
    for (right, z) in [(0, -0.088), (1, 0.088)] {
        let leg = [[0.0, 0.94, z, 0.095, 0.085], [0.02, 0.0, z, 0.085, 0.055]];
        tube(b, &leg, 4, &part(LEGS).flag(THIGH + right));
    }
    tube(b, &[[0.0, 1.02, 0.0, 0.118, 0.166], [0.005, 0.54, 0.0, 0.215, 0.245]], 5, &part(SKIRT));
}

/// A dog, drawn large and shown at less than half the size of its owner, so that its legs swing from the same hips.
pub fn dog() -> Buf {
    step!("dogGeometry", Buf::default());
    single(|b| {
        let coat = part(TOP).tone(244.0);
        let body = [
            [-0.75, 1.12, 0.1, 0.12],
            [-0.55, 1.12, 0.17, 0.2],
            [0.1, 1.1, 0.17, 0.2],
            [0.5, 1.16, 0.2, 0.26],
            [0.68, 1.26, 0.13, 0.18],
        ];
        let head = [
            [0.6, 1.4, 0.1, 0.16],
            [0.72, 1.62, 0.13, 0.15],
            [0.92, 1.62, 0.13, 0.13],
            [0.98, 1.56, 0.07, 0.08],
            [1.18, 1.54, 0.06, 0.06],
        ];
        let tail = [[-1.15, 1.5, 0.03, 0.04], [-0.72, 1.18, 0.05, 0.05]];
        bar(b, &body, &coat);
        bar(b, &head, &coat);
        bar(b, &tail, &coat);
        for s in [-1.0, 1.0] {
            b.cuboid([0.72, s * 0.11], [1.0, 0.0], 0.06, 0.09, 1.74, 1.9, &coat);
        }
        for (x, s, limb) in [(0.46, -1.0, 0), (0.46, 1.0, 1), (-0.58, 1.0, 0), (-0.58, -1.0, 1)] {
            block(b, [x, s * 0.12], [0.13, 0.11, 1.0], x as f32, &coat.flag(THIGH + limb));
        }
    })
}
/// A bar through upright rectangles, each given as x, y, half its width and half its height.
fn bar(b: &mut Builder, p: &[[f64; 4]], m: &Mat) {
    let corner = |[x, y, w, h]: [f64; 4], [side, up]: P2| [x, y + up * h, side * w];
    let round: [P2; 5] = [[1.0, -1.0], [1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]];
    for w in p.windows(2) {
        for e in round.windows(2) {
            let q = [corner(w[0], e[0]), corner(w[1], e[0]), corner(w[1], e[1]), corner(w[0], e[1])];
            b.quad_uv(q, m, [0.0; 4]);
        }
    }
    let (back, front) = (p[0], p[p.len() - 1]);
    b.quad_uv([[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|e| corner(back, e)), m, [0.0; 4]);
    b.quad_uv([[1.0, -1.0], [-1.0, -1.0], [-1.0, 1.0], [1.0, 1.0]].map(|e| corner(front, e)), m, [0.0; 4]);
}

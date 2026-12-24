//! The sandbank: a rippled seabed that sweeps up to a beach and a low dune along the two far edges,
//! like the inside of a breaking wave.

use std::f64::consts::TAU;
use std::sync::LazyLock;

use crate::math::{Rng, mix, smooth};
use crate::ocean::HALF;
use crate::terrain::{fbm, noise, soft_min};

/// Height of the sand at a point, without its ripples. Water level is at 0.
pub fn height(x: f64, z: f64) -> f64 {
    // The coast hugs the whole right-hand far edge and slips under water along the left one.
    let mut d = soft_min(z + HALF, x + HALF + smooth(-3.6, 3.2, z) * 5.4 + 0.25, 2.2); // distance to it
    d += 0.62 * noise(x * 0.42 + 3.1, z * 0.42) + 0.20 * noise(x * 1.15, z * 1.15 + 7.0);

    // A low dune and a beach, then a steep slope down to a gently uneven bed
    let dune = 0.44 + 0.15 * noise(x * 0.5 + 40.0, z * 0.5) + 0.04 * noise(x * 1.4, z * 1.4 + 20.0);
    let beach = dune - 0.23 * (d + (d * d + 0.16).sqrt());
    let edge = 1.75 + 0.5 * noise(x * 0.3 + 11.0, z * 0.3 + 2.0);
    let slope = -0.4 - 1.02 * (d - edge);
    let bed = -4.75 + 0.42 * noise(x * 0.21 + 5.0, z * 0.21 + 1.0) + 0.13 * noise(x * 0.75, z * 0.75);
    let y = -soft_min(-soft_min(beach, slope, 0.5), -bed, 2.2);
    // Sand has slid down the slope here and there
    y + (0.03 + 0.05 * smooth(-0.5, -1.5, y) * smooth(-4.2, -3.0, y)) * fbm(x * 0.95, z * 0.95 + 50.0, 2, 0.38)
}

// Ripples, as waves leave them: crests that run side by side, meander, fork and fade out. Many plane waves of
// nearly the same length and direction add up to a wave whose phase does just that, and the phase sets the profile.
const RIPPLE: f64 = 0.25; // from crest to crest
const TURN: usize = 4096;
struct Waves {
    sine: [f32; TURN],
    /// For each: steps of the table per unit along x and z, and where it starts.
    list: [[f64; 3]; 24],
}
static WAVES: LazyLock<Waves> = LazyLock::new(|| {
    let mut r = Rng(5);
    let list = std::array::from_fn(|_| {
        let a = -1.2 + 0.12 * r.gaussian();
        let k = TURN as f64 / RIPPLE * (1.0 + 0.06 * r.gaussian());
        [k * a.cos(), k * a.sin(), r.next() * TURN as f64]
    });
    Waves { sine: std::array::from_fn(|i| (i as f64 / TURN as f64 * TAU).sin() as f32), list }
});

/// Height of the ripples at a point: sharp crests, wide troughs, 0 on average.
fn ripple(x: f64, z: f64) -> f64 {
    let u = x + 0.35 * noise(x * 0.9 + 3.0, z * 0.9);
    let v = z + 0.35 * noise(x * 0.9, z * 0.9 + 8.0);
    let Waves { sine, list } = &*WAVES;
    let (mut c, mut s) = (0.0, 0.0);
    for [kx, kz, start] in list {
        let t = (kx * u + kz * v + start).floor() as i64 as usize;
        s += sine[t & (TURN - 1)] as f64;
        c += sine[t.wrapping_add(TURN / 4) & (TURN - 1)] as f64;
    }
    let strong = (c.hypot(s) / 2.2).min(1.0); // weak where crests fork
    let f = s.atan2(c);
    strong * (0.64 - (0.5 * (f + 0.35 * f.sin())).sin().abs().powf(1.15))
}

/// Ripples form under water, off the steepest slopes and below the surf, and not everywhere alike.
pub fn relief(x: f64, z: f64, h: f64, slope: f64) -> f64 {
    if h > -0.12 {
        return 0.0;
    }
    let patchy = mix(0.6, 1.05, smooth(-0.3, 0.25, noise(x * 0.4 + 60.0, z * 0.4)));
    0.036 * smooth(-0.12, -0.7, h) * mix(1.0, 0.4, smooth(0.45, 1.0, slope)) * patchy * ripple(x, z)
}

//! Small helpers. Everything that moves is worked out in f64; what the graphics chip gets is f32.

use std::cell::Cell;
use std::f64::consts::PI;
use std::hash::{BuildHasher, RandomState};

pub use glam::dcamera::rh::{proj::directx::{orthographic, perspective}, view::look_at_mat4 as look_at};
pub use glam::{DMat3 as M3, DMat4 as M4, DQuat as Quat, DVec3 as V3, dvec3 as v3};

pub fn clamp01(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}
pub fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
/// 0 below a, 1 above b, with a smooth ramp between. a may be the larger one.
pub fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = clamp01((x - a) / (b - a));
    t * t * (3.0 - 2.0 * t)
}
/// Frame-rate independent approach factor: how far to move towards a target in dt with time constant tau.
pub fn ease(dt: f64, tau: f64) -> f64 {
    1.0 - (-dt / tau).exp()
}

/// Turns v back out of the frame that `r` turns into. The columns of `r` are the axes of that frame.
pub fn unturn(r: &M3, v: V3) -> V3 {
    v3(r.x_axis.dot(v), r.y_axis.dot(v), r.z_axis.dot(v))
}
/// v without its height.
pub fn flat(v: V3) -> V3 {
    v3(v.x, 0.0, v.z)
}
pub fn mix3(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    std::array::from_fn(|k| mix(a[k], b[k], t))
}

/// Repeatable random numbers from 0 to 1, so that the block looks the same on every visit.
#[derive(Clone, Copy)]
pub struct Rng(pub u32);

impl Rng {
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        (t ^ (t >> 14)) as f64 / 4294967296.0
    }
    pub fn gaussian(&mut self) -> f64 {
        let mut u = 0.0;
        while u == 0.0 {
            u = self.next();
        }
        (-2.0 * u.ln()).sqrt() * (2.0 * PI * self.next()).cos()
    }
}

thread_local!(static DICE: Cell<Rng> = Cell::new(Rng(RandomState::new().hash_one(0) as u32)));

/// A random number from 0 to 1, for everything that never looks the same twice.
pub fn random() -> f64 {
    DICE.with(|d| {
        let mut r = d.get();
        let x = r.next();
        d.set(r);
        x
    })
}
/// Chooses what `random` gives from now on in this thread. Else that differs from start to start, but not in a browser.
pub fn shuffle(seed: u32) {
    DICE.with(|d| d.set(Rng(seed)));
}
/// A whole number that is n on average.
pub fn some(n: f64) -> usize {
    (n + random()).floor() as usize
}

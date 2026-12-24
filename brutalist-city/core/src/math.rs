//! Numbers: chance that falls the same way every time, easing, and vectors.

pub use glam::{DVec2 as Vec2, DVec3 as Vec3, dvec2 as v2, dvec3 as v3};
pub use std::f64::consts::{PI, TAU};

/// A number from 0 up to 1 that depends on `a` and `b` alone.
pub fn hash(a: i32, b: i32) -> f64 {
    let h = (a.wrapping_mul(374_761_393) ^ b.wrapping_add(1013).wrapping_mul(668_265_263)) as u32;
    let h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    let h = (h ^ (h >> 16)).wrapping_mul(2_246_822_519);
    f64::from(h ^ (h >> 13)) / 4_294_967_296.
}

/// Numbers that look random and are the same every time for the same seed.
#[derive(Clone, Debug)]
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: i32) -> Self {
        Self((hash(seed, 77) * 4_294_967_296.) as u32)
    }

    /// From 0 up to 1.
    pub fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let s = self.0;
        let t = (s ^ (s >> 15)).wrapping_mul(1 | s);
        let t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        f64::from(t ^ (t >> 14)) / 4_294_967_296.
    }

    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }

    /// A whole number from `a` to `b`, both included.
    pub fn int(&mut self, a: i32, b: i32) -> i32 {
        (f64::from(a) + f64::from(b - a + 1) * self.unit()).floor() as i32
    }

    /// True `p` times out of 1.
    pub fn chance(&mut self, p: f64) -> bool {
        self.unit() < p
    }

    pub fn pick<T: Copy>(&mut self, list: &[T]) -> T {
        list[(self.unit() * list.len() as f64) as usize]
    }
}

pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Kept between 0 and 1.
pub fn sat(v: f64) -> f64 {
    v.clamp(0., 1.)
}

/// 0 below `a`, 1 above `b`, and an S-shaped curve between them.
pub fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = sat((x - a) / (b - a));
    t * t * (3. - 2. * t)
}

/// The nearest whole number; halves go up.
pub fn round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// What is left of `a` after taking `n` as often as it goes, also below zero.
pub fn modulo(a: f64, n: f64) -> f64 {
    a - (a / n).floor() * n
}

/// Reads a curve given as points `[x, y]` with straight lines between them.
pub fn along(curve: &[[f64; 2]], x: f64) -> f64 {
    if x <= curve[0][0] {
        return curve[0][1];
    }
    for w in curve.windows(2) {
        if x <= w[1][0] {
            return lerp(w[0][1], w[1][1], (x - w[0][0]) / (w[1][0] - w[0][0]));
        }
    }
    curve[curve.len() - 1][1]
}

/// The same direction, one long. Nothing stays nothing.
pub fn unit(v: Vec3) -> Vec3 {
    let l = v.length();
    if l == 0. { v } else { v / l }
}

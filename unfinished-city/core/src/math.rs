//! Vectors, seeded randomness and noise. The city is worked out in f64 and rounded only when it is stored.
use std::cell::Cell;
pub use std::f64::consts::{PI, TAU};

pub type V3 = [f64; 3];
pub type P2 = [f64; 2];

pub fn clamp(x: f64, a: f64, b: f64) -> f64 {
    if x < a {
        a
    } else if x > b {
        b
    } else {
        x
    }
}
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
pub fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let x = clamp((x - a) / (b - a), 0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// Like `smooth`, but also gathers and loses speed gently.
pub fn ease(a: f64, b: f64, x: f64) -> f64 {
    let x = clamp((x - a) / (b - a), 0.0, 1.0);
    x * x * x * (x * (6.0 * x - 15.0) + 10.0)
}
/// The remainder that is never negative.
pub fn wrap(a: f64, n: f64) -> f64 {
    ((a % n) + n) % n
}
/// Rounds halves up, also below zero.
pub fn round(x: f64) -> f64 {
    (x + 0.5).floor()
}
/// Length of a vector of any size, summed with care so that the same city comes out everywhere.
pub fn hypot<const N: usize>(v: [f64; N]) -> f64 {
    let max = v.iter().fold(0.0, |m: f64, x| m.max(x.abs()));
    if max == 0.0 {
        return 0.0;
    }
    let (mut sum, mut lost) = (0.0, 0.0);
    for x in v {
        let n = x.abs() / max;
        let add = n * n - lost;
        let next = sum + add;
        lost = (next - sum) - add;
        sum = next;
    }
    f64::sqrt(sum) * max
}

/// A seeded generator (mulberry32). Drawing a number needs only a shared reference, so it can be used in the middle of any expression.
pub struct Rng(Cell<u32>);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Rng(Cell::new(seed))
    }
    pub fn seed(&self, seed: u32) {
        self.0.set(seed);
    }
    /// 0 to 1, without the 1.
    pub fn next(&self) -> f64 {
        let a = self.0.get().wrapping_add(0x6D2B_79F5);
        self.0.set(a);
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        (t ^ (t >> 14)) as f64 / 4294967296.0
    }
    pub fn range(&self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    /// A whole number from a to b, both included.
    pub fn int(&self, a: i32, b: i32) -> i32 {
        (a as f64 + (b - a + 1) as f64 * self.next()).floor() as i32
    }
    pub fn pick<T: Copy>(&self, of: &[T]) -> T {
        of[(self.next() * of.len() as f64) as usize]
    }
    pub fn chance(&self, p: f64) -> bool {
        self.next() < p
    }
    pub fn sign(&self) -> f64 {
        if self.next() < 0.5 {
            -1.0
        } else {
            1.0
        }
    }
}

fn hash2(x: i32, y: i32, s: i32) -> f64 {
    let m = |a: i32, b: u32| (a as u32).wrapping_mul(b);
    let mut h = m(x, 374761393).wrapping_add(m(y, 668265263)).wrapping_add(m(s, 1274126177));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h = (h ^ (h >> 16)).wrapping_mul(2246822519);
    (h ^ (h >> 13)) as f64 / 4294967296.0
}

/// Value noise that repeats every `per` cells, so the city can wrap around.
pub fn pnoise(x: f64, y: f64, per: i32, s: i32) -> f64 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let (fx, fy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (xi, yi) = (xi as i64, yi as i64);
    let h = |i: i64, j: i64| hash2(i.rem_euclid(per as i64) as i32, j.rem_euclid(per as i64) as i32, s);
    lerp(lerp(h(xi, yi), h(xi + 1, yi), fx), lerp(h(xi, yi + 1), h(xi + 1, yi + 1), fx), fy)
}

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn mul(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
/// a + b * s
pub fn mad(a: V3, b: V3, s: f64) -> V3 {
    [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s]
}
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn norm(a: V3) -> V3 {
    let l = match hypot(a) {
        0.0 => 1.0,
        l => l,
    };
    [a[0] / l, a[1] / l, a[2] / l]
}
pub fn mix(a: V3, b: V3, t: f64) -> V3 {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)]
}
pub fn dist(a: V3, b: V3) -> f64 {
    hypot([a[0] - b[0], a[1] - b[1], a[2] - b[2]])
}

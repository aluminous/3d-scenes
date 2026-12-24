//! Random numbers and noise. The same seed gives the same numbers everywhere.

use std::cell::Cell;

use crate::math::*;

/// A stream of random numbers that depends only on its seed.
#[derive(Clone, Debug, Default)]
pub struct Rng {
    pub a: u32,
}

impl Rng {
    pub fn new(seed: f64) -> Self {
        let a = (seed * 2654435761.0).trunc().rem_euclid(4294967296.0) as u32;
        Self { a: if a == 0 { 1 } else { a } }
    }
    /// 0 to 1, without 1
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> f64 {
        #[cfg(feature = "tools")]
        crate::probe::draw();
        self.a = self.a.wrapping_add(0x6D2B79F5);
        let a = self.a;
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        (t ^ (t >> 14)) as f64 / 4294967296.0
    }
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
    /// A whole number from lo to hi, both included.
    pub fn int(&mut self, lo: i32, hi: i32) -> i32 {
        (lo as f64 + (hi - lo + 1) as f64 * self.next()).floor() as i32
    }
    /// One of a list that is not empty.
    pub fn pick<T: Copy>(&mut self, a: &[T]) -> T {
        a[(self.next() * a.len() as f64) as usize]
    }
    pub fn chance(&mut self, p: f64) -> bool {
        self.next() < p
    }
    /// One of the choices, by weight.
    pub fn weighted<T: Copy>(&mut self, pairs: &[(T, f64)]) -> T {
        let mut s = 0.0;
        for p in pairs {
            s += p.1;
        }
        let mut x = self.next() * s;
        for p in pairs {
            x -= p.1;
            if x <= 0.0 {
                return p.0;
            }
        }
        pairs[0].0
    }
}

/// A random number that belongs to a place on a grid. Fractions are cut off.
pub fn hash2(x: f64, y: f64) -> f64 {
    hash2i(to_i32(x), to_i32(y))
}
pub fn hash2i(x: i32, y: i32) -> f64 {
    share(hash(x, y))
}
fn hash(x: i32, y: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(374761393).wrapping_add((y as u32).wrapping_mul(668265263));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^ (h >> 16)
}
/// A number of 32 bits as one from 0 to 1, without 1.
fn share(h: u32) -> f64 {
    h as f64 / 4294967296.0
}
/// Smooth noise from 0 to 1.
pub fn noise2(x: f64, y: f64) -> f64 {
    let (xf, yf) = (x.floor(), y.floor());
    let (mut u, mut v) = (x - xf, y - yf);
    u = u * u * (3.0 - 2.0 * u);
    v = v * v * (3.0 - 2.0 * v);
    let (i, j) = (to_i32(xf), to_i32(yf));
    lerp(lerp(hash2i(i, j), hash2i(i + 1, j), u), lerp(hash2i(i, j + 1), hash2i(i + 1, j + 1), u), v)
}
/// Directions that were worked out before, each with the random number that it belongs to.
type Known = [Cell<(u32, P2)>; 1024];
thread_local! {
    static KNOWN: Known = const { [const { Cell::new((0, [0.0, 1.0])) }; 1024] };
}
/// Sine and cosine of a random angle. Spots close to each other ask for the same ones again and again.
fn direction(known: &Known, h: u32) -> P2 {
    let slot = &known[h as usize % known.len()];
    let (number, mut sin_cos) = slot.get();
    if number != h {
        sin_cos = libm::sincos(share(h) * TAU).into();
        slot.set((h, sin_cos));
    }
    sin_cos
}
/// Gradient noise from about -1 to 1.
pub fn pnoise(x: f64, y: f64) -> f64 {
    let (xi, yi) = (x.floor(), y.floor());
    let (u, v) = (x - xi, y - yi);
    // the four points of the grid round the spot have slopes in random directions: their heights at the spot
    let slopes = KNOWN.with(|known| {
        [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]].map(|[a, b]| {
            let [sin, cos] = direction(known, hash(to_i32(xi + a), to_i32(yi + b)));
            cos * (u - a) + sin * (v - b)
        })
    });
    let ease = |t: f64| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (a, b) = (ease(u), ease(v));
    1.5 * lerp(lerp(slopes[0], slopes[1], a), lerp(slopes[2], slopes[3], a), b)
}
/// Soft hills: n layers of noise, 4 as a rule.
pub fn rolling(mut x: f64, mut y: f64, n: usize) -> f64 {
    let (mut s, mut w) = (0.0, 0.5);
    for _ in 0..n {
        s += w * pnoise(x, y);
        x = x * 2.03 + 17.1;
        y = y * 2.03 - 9.7;
        w *= 0.5;
    }
    s
}
/// Mountains with sharp crests: n layers, 5 as a rule.
pub fn ridged(mut x: f64, mut y: f64, n: usize) -> f64 {
    let (mut s, mut w, mut p) = (0.0, 0.5, 1.0);
    for _ in 0..n {
        let r = 1.0 - pnoise(x, y).abs();
        let q = r * r * p;
        s += w * q;
        p = clamp(q * 1.6, 0.0, 1.0);
        x = x * 2.07 + 5.3;
        y = y * 2.07 + 31.7;
        w *= 0.5;
    }
    s
}

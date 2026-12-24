//! Questions that several kinds of creatures ask: how near is something, and what does a finger point at?

use crate::math::{V3, v3};
use crate::ocean::HALF;

/// Of light in water.
pub const INDEX: f64 = 1.333;

/// Starts at `from` and runs along `to`, which has a length of 1.
#[derive(Clone, Copy, Debug)]
pub struct Ray {
    pub from: V3,
    pub to: V3,
}

impl Ray {
    pub fn at(&self, t: f64) -> V3 {
        self.from + self.to * t
    }
    /// How far along the ray it comes nearest to a point, and how near.
    pub fn past(&self, p: V3) -> (f64, f64) {
        let t = (p - self.from).dot(self.to);
        (t, self.at(t).distance(p))
    }
    /// Where the ray enters and leaves a box, and through which pair of its sides it enters.
    pub fn through(&self, lo: V3, hi: V3) -> Option<(f64, f64, usize)> {
        let (a, b) = ((lo - self.from) / self.to, (hi - self.from) / self.to);
        let (enter, leave) = (a.min(b), a.max(b));
        let (t0, t1) = (enter.max_element(), leave.min_element());
        (t0 < t1).then(|| (t0, t1, enter.max_position()))
    }

    /// The part of the ray that runs through the water, bent as it enters. None if it never does, or starts inside.
    pub fn into_water(&self) -> Option<Ray> {
        let (t, _, axis) = self.through(v3(-HALF, -99.0, -HALF), v3(HALF, 0.0, HALF))?;
        if t <= 0.0 {
            return None;
        }
        let mut n = V3::ZERO;
        n[axis] = -self.to[axis].signum();
        let (c, e) = (-n.dot(self.to), 1.0 / INDEX);
        Some(Ray { from: self.at(t), to: (self.to * e + n * (e * c - (1.0 - e * e * (1.0 - c * c)).sqrt())).normalize_or_zero() })
    }
}

/// Distance from a point to the nearest of some others.
pub fn near<'a>(points: impl IntoIterator<Item = &'a V3>, p: V3) -> f64 {
    points.into_iter().map(|q| q.distance(p)).fold(1e9, f64::min)
}

//! What the lamp sees of the rocks: a few pictures of how far away from it they are, each of a wider part of the land than the
//! one before, and all of them round the eye. Whatever lies behind what such a picture shows is in the shade (`beside.wgsl`).
//! The fine ones tell of what is close to its shadow, and the wide ones of what is far away, whose shadow has soft edges.

use crate::lens::{cross, dot, unit, V3};

pub const SHOTS: usize = 4;
/// Points along each side of a picture.
pub const POINTS: u32 = 2048;
/// How far the finest of them reaches at least, and how far the widest does, in meters.
const FINEST: f32 = 16.;
const WIDEST: f32 = 6000.;
/// What is to be seen lies at most so many meters above or below the ground under the eye.
const TALL: f32 = 250.;
/// A picture tells of what is so many of its points away from its shadow, or farther: `SHARP` in `beside.wgsl`.
const SHARP: f32 = 0.45 / 0.0065;

/// Which part of the land one of the pictures shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    /// The way of the light, and what is to the right and up for the lamp.
    pub to: V3,
    pub right: V3,
    pub up: V3,
    /// Its middle, and how far it reaches on the ground.
    pub middle: V3,
    pub wide: f32,
    /// How far it reaches to the right and up, how far behind its middle, and before that, toward the lamp.
    pub half: [f32; 2],
    pub behind: f32,
    pub before: f32,
}

impl Shot {
    /// Number `k`. `lamp`: which way it is; `foot`: what the eye stands on or flies over; `high`: how far above that it is.
    pub fn new(k: usize, lamp: V3, foot: V3, high: f32) -> Self {
        // in steps, or every move up or down would need new pictures
        let first = FINEST * 1.5f32.powf((1.2 * high.min(400.) / FINEST).max(1.).log(1.5).ceil());
        let by = (WIDEST / first).powf(1. / (SHOTS - 1) as f32);
        let wide = first * by.powi(k as i32);
        let to = unit(lamp.map(|v| -v));
        let right = unit(cross(to, [1e-4, 0., 1.]));
        let up = cross(right, to);
        let (sin, cos) = (-to[2], up[2]);
        let tall = (0.8 * wide).min(TALL);
        let half = [wide, wide * sin.abs() + tall * cos];
        let behind = wide * cos + tall * sin.abs();
        // of what stands farther away the next one tells; and after the last it counts as if it stood at this distance
        let before = behind + if k + 1 < SHOTS { 1.45 * SHARP * by * 2. * wide / POINTS as f32 } else { wide };
        // it moves by whole points only: so the edges of shadows stay where they are
        let snap = |v: V3, half: f32| {
            let (at, point) = (dot(foot, v), 2. * half / POINTS as f32);
            (at / point).round() * point - at
        };
        let by = [snap(right, half[0]), snap(up, half[1])];
        let middle = [0, 1, 2].map(|i| foot[i] + right[i] * by[0] + up[i] * by[1]);
        Self { to, right, up, middle, wide, half, behind, before }
    }

    /// How wide one of its points is on the land.
    pub fn point(&self) -> f32 {
        2. * self.half[0] / POINTS as f32
    }

    /// How urgently it has to be taken again if `new` is what there should be: not at all, some time soon, or at once, from 1 on.
    pub fn stale(&self, new: &Self) -> f32 {
        let apart = |a: V3, b: V3| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>().sqrt();
        let turned = apart(self.to, new.to);
        let moved = apart(self.middle, new.middle) / new.wide.min(self.wide);
        let sized = (self.wide / new.wide).ln().abs();
        let over = |v: f32, soon: f32, now: f32| if v > soon { v / now } else { 0. };
        over(turned, 6e-4, 0.02).max(over(moved, 0.12, 0.45)).max(over(sized, 0.05, 1.4))
    }

    /// Whether a box has a part in it, or may throw its shadow there.
    pub fn catches(&self, middle: V3, half: V3) -> bool {
        let to = [0, 1, 2].map(|k| middle[k] - self.middle[k]);
        let reach = |w: V3| (0..3).map(|k| w[k].abs() * half[k]).sum::<f32>();
        dot(to, self.right).abs() < self.half[0] + reach(self.right)
            && dot(to, self.up).abs() < self.half[1] + reach(self.up)
            && dot(to, self.to) < self.behind + reach(self.to)
            && dot(to, self.to) > -self.before - reach(self.to)
    }

    /// As the shaders read it: where it begins and how wide a point is; then for each of the three ways 1 / how far it goes.
    pub fn rows(&self) -> [[f32; 4]; 4] {
        let four = |v: V3, w: f32| [v[0], v[1], v[2], w];
        let from = [0, 1, 2].map(|k| self.middle[k] - self.to[k] * self.before);
        [
            four(from, self.point()),
            four(self.right, 1. / self.half[0]),
            four(self.up, 1. / self.half[1]),
            four(self.to, 1. / (self.before + self.behind)),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rocks::Dice;

    fn lamp(high: f32, to: f32) -> V3 {
        let ((s, c), (t, u)) = (high.to_radians().sin_cos(), to.to_radians().sin_cos());
        [c * u, c * t, s]
    }

    /// Where all that can be seen near by is, and as deep as it says.
    fn on(s: &Shot, p: V3) -> V3 {
        let [from, right, up, to] = s.rows();
        let q = [0, 1, 2].map(|k| p[k] - from[k]);
        [right, up, to].map(|w| dot(q, [w[0], w[1], w[2]]) * w[3])
    }

    /// Each picture shows all the ground round the eye, up to where it says it does.
    #[test]
    fn they_show_the_ground() {
        let mut dice = Dice::new(3);
        for i in 0..4000 {
            let high = dice.between(1., 89.);
            let foot = [dice.between(-900., 900.), dice.between(-900., 900.), dice.between(-20., 120.)];
            let s = Shot::new(i % SHOTS, lamp(high, dice.between(0., 360.)), foot, dice.between(0., 90.));
            let (far, way) = (s.wide * 0.97 * dice.roll(), dice.between(0., std::f32::consts::TAU));
            let up = (0.7 * s.wide).min(240.) * dice.between(-1., 1.);
            let p = [foot[0] + far * way.cos(), foot[1] + far * way.sin(), foot[2] + up];
            let q = on(&s, p);
            assert!(q[0].abs() <= 1. && q[1].abs() <= 1., "{high}: {q:?}");
            assert!((0. ..=1.).contains(&q[2]), "{high}: {q:?}");
            assert!(s.catches(p, [0.; 3]));
        }
    }

    /// The first is the finest, and a small step does not ask for new ones.
    #[test]
    fn small_steps_change_nothing() {
        let l = lamp(20., 40.);
        for high in [0.5, 2., 10., 60., 300.] {
            let all = [0, 1, 2, 3].map(|k| Shot::new(k, l, [3., 4., 5.], high));
            assert!(all.windows(2).all(|w| w[0].wide * 2. < w[1].wide), "{high}");
            assert!((all[3].wide - WIDEST).abs() < 1. && all[0].wide > high);
            for (k, s) in all.iter().enumerate() {
                let near = Shot::new(k, l, [3. + 0.05 * s.wide, 4., 5.], high);
                let far = Shot::new(k, l, [3. + 0.5 * s.wide, 4., 5.], high);
                assert!(s.stale(s) == 0. && s.stale(&near) == 0. && s.stale(&far) >= 1.);
                // and what stays where it is does so to the point
                let p = [7., 9., 6.];
                let by = [0, 1].map(|i| (on(s, p)[i] - on(&near, p)[i]) * POINTS as f32 / 2.);
                assert!(by.iter().all(|b| (b - b.round()).abs() < 0.05), "{by:?}");
            }
        }
    }
}

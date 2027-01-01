//! Sheets of tiles, flat or bent. Whatever one sees is covered with them. Along a bend each tile is flat, as a tiler would lay it, and
//! there is always a whole number of them.

use crate::math::*;
use crate::track::{curve, sides, Step};

/// Colour, format, colour of the bands (`finish.rs`), and [`GLOW`] and the bands themselves.
pub type Marks = [u8; 4];
/// Its first mark is not a colour but what glows.
pub const GLOW: u8 = 128;
/// It is bent, so rays know it only as a pile of tiles.
pub const BENT: u8 = 16;

#[derive(Clone, Copy, Debug)]
pub enum Form {
    /// `at` is a corner. `u` and `v`: along its sides, each as long as a tile.
    Flat { at: V3, u: V3, v: V3, up: V3 },
    /// The same, but of the only tile there is just the part where `line[0] * s + line[1] * t > line[2]`: along something round, whole
    /// tiles lie on it, and those beside them are cut.
    Cut { at: V3, u: V3, v: V3, up: V3, line: V3 },
    /// Around the axis `v` through `at`. The tiles go from `x` to `y`, beginning at the angle `from`, `step` each. `out`: seen from
    /// outside, as a column is.
    Bent { at: V3, x: V3, y: V3, v: V3, radius: f64, from: f64, step: f64, out: bool },
    /// Flat again, but the tiles run around `at`, and rows of them, each as wide as `row`, follow outwards from `radius`.
    Ring { at: V3, x: V3, y: V3, up: V3, radius: f64, from: f64, step: f64, row: f64 },
    /// Around a way that bends from one step to another, `long` tiles farther on. Otherwise like `Bent`; the angle 0 is to the right.
    Pipe { a: Step, b: Step, long: f64, radius: f64, from: f64, step: f64, out: bool },
}

#[derive(Clone, Copy, Debug)]
pub struct Sheet {
    pub form: Form,
    /// Tiles along `u` and `v`. Only where water cuts a bent sheet in two it is not a whole number.
    pub size: [f64; 2],
    /// The number of its first tile, which says where joints fall and how each tile looks.
    pub first: [f64; 2],
    pub marks: Marks,
    /// Whether it is seen through water.
    pub under: bool,
}

/// A point on a sheet.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub at: V3,
    pub up: V3,
    /// Along `u`.
    pub along: V3,
}

impl Sheet {
    /// `s` and `t` count tiles.
    pub fn point(&self, s: f64, t: f64) -> Point {
        match self.form {
            Form::Flat { at, u, v, up } | Form::Cut { at, u, v, up, .. } => {
                Point { at: add(at, add(mul(u, s), mul(v, t))), up, along: norm(u) }
            }
            Form::Bent { at, x, y, v, radius, from, step, out } => {
                let (sin, cos) = (from + step * s).sin_cos();
                let away = add(mul(x, cos), mul(y, sin));
                let along = add(mul(x, -sin), mul(y, cos));
                Point {
                    at: add(at, add(mul(away, radius), mul(v, t))),
                    up: mul(away, if out { 1. } else { -1. }),
                    along: mul(along, step.signum()),
                }
            }
            Form::Ring { at, x, y, up, radius, from, step, row } => {
                let (sin, cos) = (from + step * s).sin_cos();
                let away = add(mul(x, cos), mul(y, sin));
                let along = add(mul(x, -sin), mul(y, cos));
                Point { at: add(at, mul(away, radius + row * t)), up, along: mul(along, step.signum()) }
            }
            Form::Pipe { a, b, long, radius, from, step, out } => {
                let (sin, cos) = (from + step * s).sin_cos();
                let [x, y] = sides(norm(lerp(a.way, b.way, t / long)));
                let away = add(mul(x, cos), mul(y, sin));
                let along = add(mul(x, -sin), mul(y, cos));
                Point {
                    at: add(curve([a.at, b.at], [a.way, b.way], t / long), mul(away, radius)),
                    up: mul(away, if out { 1. } else { -1. }),
                    along: mul(along, step.signum()),
                }
            }
        }
    }
    pub fn middle(&self) -> V3 {
        self.point(self.size[0] / 2., self.size[1] / 2.).at
    }
}

/// How many tiles fit best around an arc of this length, given that `whole` of them must share it evenly.
pub fn around(radius: f64, angle: f64, whole: u32) -> u32 {
    ((radius * angle.abs() / f64::from(whole)).round() as u32).max(1) * whole
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ring_begins_where_a_bend_ends() {
        let (at, x, y, up) = ([5., 0., 5.], [1., 0., 0.], [0., 0., 1.], [0., 1., 0.]);
        let n = around(7., TAU, 4);
        assert_eq!(n, 44);
        let step = TAU / f64::from(n);
        let make = |form, size| Sheet { form, size, first: [0.; 2], marks: [0; 4], under: false };
        let wall = make(
            Form::Bent { at: [5., -4., 5.], x, y, v: up, radius: 7., from: 0., step, out: false },
            [f64::from(n), 4.],
        );
        let rim = make(Form::Ring { at, x, y, up, radius: 7., from: 0., step, row: 1. }, [f64::from(n), 2.]);
        for s in 0..n {
            let (a, b) = (wall.point(f64::from(s), 4.), rim.point(f64::from(s), 0.));
            assert!(len(sub(a.at, b.at)) < 1e-9);
            // seen from inside, the wall faces the middle
            assert!(dot(a.up, sub(at, a.at)) > 0.);
        }
        // each tile is about as long as it should be
        let long = len(sub(wall.point(0., 0.).at, wall.point(1., 0.).at));
        assert!((long - 1.).abs() < 0.03, "{long}");
    }
}

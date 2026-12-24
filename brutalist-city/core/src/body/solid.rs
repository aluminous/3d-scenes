//! Solids. Each one tells for any point how far it is outside the skin, in meters; inside, that is below zero. Close to
//! the skin this is the true distance, farther away only roughly.
//!
//! It takes some ninety thousand of these questions to draw one figure, so they are worth answering quickly.

use crate::math::{PI, Vec3, lerp, sat, v3};
use std::f64::consts::FRAC_1_PI;

pub trait Solid {
    /// How far `p` is outside the skin. If that is `far` or more, any number from `far` on will do: it is often easy to
    /// see that a point is far away, but takes long to find out how far.
    fn at(&self, p: Vec3, far: f64) -> f64;

    /// How far `p` is outside the skin, wherever it is.
    fn distance(&self, p: Vec3) -> f64 {
        self.at(p, f64::INFINITY)
    }
}

impl<F: Fn(Vec3) -> f64> Solid for F {
    fn at(&self, p: Vec3, _far: f64) -> f64 {
        self(p)
    }
}

/// Two solids that melt into one another where their skins are nearer than `k`. Given and wanted are distances.
pub fn meld(k: f64, a: f64, b: f64) -> f64 {
    let (near, other) = if a < b { (a, b) } else { (b, a) };
    let overlap = k - (other - near);
    if overlap > 0. { near - overlap * overlap * (0.25 / k) } else { near }
}

/// The same with solids that are told how far out they have to be known. `far` says this for the sum. `b` is asked
/// after `a`, and where `a` is much nearer it does not matter any more; so `b` should be the one that takes longer.
pub fn melt(k: f64, far: f64, a: impl FnOnce(f64) -> f64, b: impl FnOnce(f64) -> f64) -> f64 {
    // the sum may be bigger than both of them by so much
    let far = far + k / 4.;
    let a = a(far + k);
    meld(k, a, b(if a < far { a + k } else { far }))
}

/// What is left of a solid after taking another one away, with edges rounded by `k`. `away` is told how far out it has
/// to be known.
pub fn cut(k: f64, from: f64, away: impl FnOnce(f64) -> f64) -> f64 {
    -meld(k, -from, away(k - from))
}

/// Takes a point to the left side, for solids that are the same on both.
pub fn mirror(p: Vec3) -> Vec3 {
    v3(p.x.abs(), p.y, p.z)
}

/// Gentle bumps that don't repeat, from -1 to 1.
pub fn bumps(p: Vec3) -> f64 {
    let one = sine(p.x * 31. + p.y * 9. + 1.3) * sine(p.y * 37. - p.z * 11. + 2.1);
    let other = sine(p.z * 29. + p.y * 13. - p.x * 7. + 0.4) * sine(p.x * 17. + p.y * 23. + 5.);
    (one + other) * 0.5
}

/// 1 in the middle, falling off smoothly to both sides, next to nothing from 3 on and nothing from 5 on.
pub fn bell(x: f64) -> f64 {
    if x.abs() < 5. { (-x * x).exp() } else { 0. }
}

/// A wave as high as `height`. Where that is nothing, the angle is not asked for.
pub fn wave(height: f64, angle: impl FnOnce() -> f64) -> f64 {
    if height == 0. { 0. } else { height * sine(angle()) }
}

/// The sine to nine digits, which is plenty for folds in cloth. The exact one takes four times as long.
pub fn sine(angle: f64) -> f64 {
    const TERMS: [f64; 6] = [-1. / 6., 1. / 120., -1. / 5040., 1. / 362_880., -1. / 39_916_800., 1. / 6_227_020_800.];
    // what is left after taking away half turns. Each of them changes the sign
    let half_turns = (angle * FRAC_1_PI + if angle < 0. { -0.5 } else { 0.5 }) as i32;
    let rest = angle - f64::from(half_turns) * PI;
    let square = rest * rest;
    let sum = TERMS.iter().rev().fold(0., |sum, term| (sum + term) * square);
    let sine = rest + rest * sum;
    if half_turns & 1 == 0 { sine } else { -sine }
}

/// The bigger one of two numbers. `f64::max` does the same but takes longer, as it also looks out for NaN.
fn bigger(a: f64, b: f64) -> f64 {
    if a > b { a } else { b }
}

/// The whole part of a number that is not below zero, and the rest.
fn split(v: f64) -> (usize, f64) {
    let whole = v as u32;
    (whole as usize, v - f64::from(whole))
}

/// A stick with round ends. One end may be thicker than the other.
#[derive(Clone, Copy, Debug)]
pub struct Cone {
    from: Vec3,
    way: Vec3,
    /// One by the square of its length.
    per: f64,
    radius: f64,
    /// How much thicker the far end is.
    more: f64,
    /// The height of its middle, and how far it reaches up and down from there.
    y: f64,
    tall: f64,
}

impl Cone {
    pub fn new(from: Vec3, to: Vec3, r0: f64, r1: f64) -> Self {
        let way = to - from;
        let (y, tall) = ((from.y + to.y) / 2., way.y.abs() / 2. + r0.max(r1));
        Self { from, way, per: 1. / way.length_squared(), radius: r0, more: r1 - r0, y, tall }
    }
}

impl Solid for Cone {
    fn at(&self, p: Vec3, far: f64) -> f64 {
        let beyond = (p.y - self.y).abs() - self.tall;
        if beyond >= far {
            return beyond;
        }
        let p = p - self.from;
        let h = sat(p.dot(self.way) * self.per);
        (p - self.way * h).length() - self.radius - self.more * h
    }
}

/// An egg, given by its middle and its reach along each axis.
#[derive(Clone, Copy, Debug)]
pub struct Ball {
    middle: Vec3,
    per: Vec3,
    least: f64,
}

impl Ball {
    pub fn new(middle: Vec3, reach: Vec3) -> Self {
        Self { middle, per: 1. / reach, least: reach.min_element() }
    }
}

impl Solid for Ball {
    fn at(&self, p: Vec3, far: f64) -> f64 {
        let q = (p - self.middle) * self.per;
        // the point is k times as far out as the skin
        let k = q.length();
        let beyond = (k - 1.) * self.least;
        if beyond >= far {
            return beyond;
        }
        let steep = (q * self.per).length();
        if steep < 1e-6 { -self.least } else { k * (k - 1.) / steep }
    }
}

/// A piece of a smooth curve, from `t` = 0 to 1. Each number is multiplied with `t` as often as there are numbers
/// before it.
#[derive(Clone, Copy, Debug)]
struct Cubic([f64; 4]);

impl Cubic {
    /// From one height to another. The second number of each end is how far the curve would rise if it were as steep as
    /// there all the way.
    fn new([a, up_a]: [f64; 2], [b, up_b]: [f64; 2]) -> Self {
        let up = b - a;
        Self([a, up_a, 3. * up - 2. * up_a - up_b, up_a + up_b - 2. * up])
    }

    fn at(&self, t: f64) -> f64 {
        let Self([a, b, c, d]) = self;
        a + t * (b + t * (c + t * d))
    }
}

/// A shape between an ellipse and a box.
#[derive(Clone, Debug)]
pub struct Oval {
    /// The length of (1, x) for x from 0 to 1. Raising numbers to a power takes long, and this is needed very often.
    pieces: Vec<Cubic>,
}

impl Oval {
    const PIECES: usize = 128;

    /// `square`: 2 for an ellipse; the higher, the more it is like a box.
    pub fn new(square: f64) -> Self {
        let end = |i| {
            let x = i as f64 / Self::PIECES as f64;
            let sum = 1. + x.powf(square);
            let height = sum.powf(1. / square);
            [height, x.powf(square - 1.) * height / sum / Self::PIECES as f64]
        };
        Self { pieces: (0..Self::PIECES).map(|i| Cubic::new(end(i), end(i + 1))).collect() }
    }

    /// How long the way (a, b) is, neither being below zero, if every way from the middle of this shape to its edge is
    /// as long as the one along either axis: (aⁿ + bⁿ)^(1/n).
    pub fn length(&self, a: f64, b: f64) -> f64 {
        let (small, large) = if a < b { (a, b) } else { (b, a) };
        if large == 0. {
            return 0.;
        }
        let (i, t) = split(small / large * Self::PIECES as f64);
        // where both are the same, the last piece has come to its end
        let length = self.pieces.get(i).map_or_else(|| self.pieces[Self::PIECES - 1].at(1.), |piece| piece.at(t));
        large * length
    }
}

/// The girth of a lathe at some height.
#[derive(Clone, Copy, Debug)]
pub struct Girth {
    pub y: f64,
    /// From the middle to the side, to the front and to the back.
    pub side: f64,
    pub front: f64,
    pub back: f64,
    /// How far forward its middle is.
    pub middle: f64,
}

pub const fn girth(y: f64, side: f64, front: f64, back: f64, middle: f64) -> Girth {
    Girth { y, side, front, back, middle }
}

/// A body of changing girth round an upright line.
#[derive(Clone, Debug)]
pub struct Lathe {
    bottom: f64,
    top: f64,
    /// How far it reaches to the side at the most.
    widest: f64,
    /// Its girth at even steps from the bottom to the top: side, front, back and middle.
    steps: Vec<[f32; 4]>,
    per_meter: f64,
    /// What it looks like from above.
    oval: Oval,
}

/// Meters from one step of a lathe to the next, or a little less.
const STEP: f64 = 0.008;

impl Lathe {
    /// Runs a smooth line through the given girths. `square`: see [`Oval::new`].
    pub fn new(rows: &[Girth], square: f64) -> Self {
        let (bottom, top) = (rows[0].y, rows[rows.len() - 1].y);
        let count = ((top - bottom) / STEP).ceil() as usize;
        let columns: [fn(&Girth) -> f64; 4] = [|r| r.side, |r| r.front, |r| r.back, |r| r.middle];
        let mut steps = vec![[0.; 4]; count + 1];
        for (c, column) in columns.into_iter().enumerate() {
            let slopes = slopes(rows, column);
            let mut i = 0;
            for (k, step) in steps.iter_mut().enumerate() {
                let y = lerp(bottom, top, k as f64 / count as f64);
                while i < rows.len() - 2 && y > rows[i + 1].y {
                    i += 1;
                }
                let (a, b) = (&rows[i], &rows[i + 1]);
                let h = b.y - a.y;
                let curve = Cubic::new([column(a), slopes[i] * h], [column(b), slopes[i + 1] * h]);
                step[c] = curve.at((y - a.y) / h) as f32;
            }
        }
        let widest = steps.iter().map(|step| step[0]).fold(0., f32::max).into();
        Self { bottom, top, widest, steps, per_meter: count as f64 / (top - bottom), oval: Oval::new(square) }
    }
}

/// How steep a line through the rows is at each of them.
fn slopes(rows: &[Girth], column: fn(&Girth) -> f64) -> Vec<f64> {
    let between: Vec<f64> = rows.windows(2).map(|w| (column(&w[1]) - column(&w[0])) / (w[1].y - w[0].y)).collect();
    let mut slopes = vec![between[0]];
    slopes.extend(between.windows(2).map(|w| (w[0] + w[1]) / 2.));
    slopes.push(between[between.len() - 1]);
    slopes
}

impl Solid for Lathe {
    fn at(&self, p: Vec3, far: f64) -> f64 {
        let beyond = bigger(self.bottom - p.y, p.y - self.top);
        let least = bigger(beyond, p.x.abs() - self.widest);
        if least >= far {
            return least;
        }
        let (i, t) = split(((p.y - self.bottom) * self.per_meter).clamp(0., self.steps.len() as f64 - 1.001));
        let (below, above) = (&self.steps[i], &self.steps[i + 1]);
        let read = |c: usize| lerp(f64::from(below[c]), f64::from(above[c]), t);

        let (side, z) = (read(0), p.z - read(3));
        let deep = if z > 0. { read(1) } else { read(2) };
        // the point is `long / edge` times as far out as the skin
        let (long, edge) = (self.oval.length(p.x.abs() * deep, z.abs() * side), side * deep);
        let across = (p.x * p.x + z * z).sqrt();
        let out = if long > 1e-3 * edge { across * (1. - edge / long) } else { -side.min(deep) };

        if beyond <= 0. {
            bigger(out, beyond)
        } else if out > 0. {
            (out * out + beyond * beyond).sqrt()
        } else {
            beyond
        }
    }
}

//! Lines through space, measured along their length.

use std::rc::Rc;

use crate::math::*;

/// A 3-D polyline with the distance from its start at every point. A closed one repeats its first point at the end.
#[derive(Clone, Debug, Default)]
pub struct Path {
    pub p: Vec<P3>,
    pub s: Vec<f64>,
    pub closed: bool,
    pub len: f64,
    /// ribbons along it are lit as slopes
    pub graded: bool,
}
/// A line that several parts of the generator hold on to.
pub type Line = Rc<Path>;

impl Path {
    pub fn new(p: Vec<P3>) -> Self {
        Self::build(p, false)
    }
    pub fn closed(p: Vec<P3>) -> Self {
        Self::build(p, true)
    }
    /// A smooth curve through two or more points, as evenly spaced points about `step` apart.
    pub fn smooth(p: &[P3], closed: bool, step: f64) -> Self {
        let curve = Curve::new(p, closed);
        let mut q = curve.spaced((curve.len() / step).ceil() as usize);
        if closed {
            q.pop();
        }
        Self::build(q, closed)
    }
    fn build(mut p: Vec<P3>, closed: bool) -> Self {
        if closed {
            p.push(p[0]);
        }
        let mut s = Vec::with_capacity(p.len());
        s.push(0.0);
        for i in 1..p.len() {
            s.push(s[i - 1] + dist3(p[i], p[i - 1]));
        }
        let len = s[s.len() - 1];
        Self { p, s, closed, len, graded: false }
    }
    /// The point `d` metres along the line. Closed lines go round and round, others stop at their ends.
    pub fn at(&self, d: f64) -> P3 {
        let d = if self.closed { ((d % self.len) + self.len) % self.len } else { clamp(d, 0.0, self.len) };
        let (mut lo, mut hi) = (0, self.s.len() - 1);
        while hi - lo > 1 {
            let m = (lo + hi) / 2;
            if self.s[m] <= d {
                lo = m;
            } else {
                hi = m;
            }
        }
        let (a, b, t) = (self.p[lo], self.p[hi], (d - self.s[lo]) / or1(self.s[hi] - self.s[lo]));
        [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)]
    }
    /// The direction of the line `d` metres along it.
    pub fn dir(&self, d: f64) -> P3 {
        let (a, b) = (self.at(d - 3.0), self.at(d + 3.0));
        let l = or1(dist3(b, a));
        [(b[0] - a[0]) / l, (b[1] - a[1]) / l, (b[2] - a[2]) / l]
    }
    /// Distance from the line on the plan.
    pub fn dist(&self, x: f64, z: f64) -> f64 {
        // the line is taken in stretches, most of which are told to be too far away by their ends alone
        const STRETCH: usize = 16;
        let last = self.p.len().saturating_sub(1);
        let stretches = || (0..last).step_by(STRETCH).map(|i| (i, (i + STRETCH).min(last)));
        let from = |i: usize| ((self.p[i][0] - x).powi(2) + (self.p[i][2] - z).powi(2)).sqrt();

        let mut near = stretches().fold(f64::INFINITY, |near, (i, _)| near.min(from(i)));
        let mut best = 1e18;
        for (i, j) in stretches() {
            // the way from end to end by the spot is not shorter than the stretch
            if (from(i) + from(j) - (self.s[j] - self.s[i])) / 2.0 > near + 0.01 {
                continue;
            }
            for w in self.p[i..=j].windows(2) {
                let (_, [dx, dz]) = closest([w[0][0], w[0][2]], [w[1][0], w[1][2]], [x, z]);
                best = (dx * dx + dz * dz).min(best);
            }
            near = near.min(best.sqrt());
        }
        best.sqrt()
    }
    /// The points before and after point i.
    pub fn around(&self, i: usize) -> (P3, P3) {
        let (p, n) = (&self.p, self.p.len());
        if self.closed && (i == 0 || i == n - 1) {
            (p[n - 2], p[1])
        } else {
            (p[i.saturating_sub(1)], p[(i + 1).min(n - 1)])
        }
    }
    /// Direction to the right-hand side at point i, on the plan.
    pub fn side(&self, i: usize) -> P2 {
        let (a, b) = self.around(i);
        let (x, z) = (b[0] - a[0], b[2] - a[2]);
        let l = or1(hypot(x, z));
        [-z / l, x / l]
    }
}

/// Points of the plan, taken as points in space at height 0.
pub fn flat3(p: &[P2]) -> Vec<P3> {
    p.iter().map(|q| up(*q, 0.0)).collect()
}
/// A smooth, evenly spaced line through points of the plan.
pub fn curve2(p: &[P2], closed: bool, step: f64) -> Path {
    Path::smooth(&flat3(p), closed, step)
}
/// Distance along a path at its point closest to a spot.
pub fn along(path: &Path, x: f64, z: f64) -> f64 {
    let (mut best, mut r) = (1e18, 0.0);
    for (p, s) in path.p.iter().zip(&path.s) {
        let (dx, dz) = (p[0] - x, p[2] - z);
        let q = dx * dx + dz * dz;
        if q < best {
            best = q;
            r = *s;
        }
    }
    r
}

/// The square of the distance between two points.
fn squared(a: P3, b: P3) -> f64 {
    let (x, y, z) = (a[0] - b[0], a[1] - b[1], a[2] - b[2]);
    x * x + y * y + z * z
}

/// A curve that runs through all its points without loops or sharp bends (centripetal Catmull-Rom).
struct Curve<'a> {
    p: &'a [P3],
    closed: bool,
    /// how far it is from the start to each of 200 equal steps of the parameter
    lengths: Vec<f64>,
}

impl<'a> Curve<'a> {
    fn new(p: &'a [P3], closed: bool) -> Self {
        let mut c = Self { p, closed, lengths: vec![0.0] };
        let (mut last, mut sum) = (c.point(0.0), 0.0);
        for i in 1..=200 {
            let q = c.point(i as f64 / 200.0);
            sum += squared(q, last).sqrt();
            c.lengths.push(sum);
            last = q;
        }
        c
    }
    fn len(&self) -> f64 {
        self.lengths[200]
    }
    /// Its start and n more points, at equal distances.
    fn spaced(&self, n: usize) -> Vec<P3> {
        (0..=n).map(|i| self.point(self.param(i as f64 / n as f64))).collect()
    }
    /// From a share of the length to the parameter of the curve.
    fn param(&self, u: f64) -> f64 {
        let target = u * self.len();
        let (mut low, mut high) = (0i32, 200i32);
        while low <= high {
            let i = low + (high - low) / 2;
            let c = self.lengths[i as usize] - target;
            if c < 0.0 {
                low = i + 1;
            } else if c > 0.0 {
                high = i - 1;
            } else {
                return i as f64 / 200.0;
            }
        }
        let i = high.max(0) as usize;
        let (a, b) = (self.lengths[i], self.lengths[i + 1]);
        (i as f64 + (target - a) / (b - a)) / 200.0
    }
    fn point(&self, t: f64) -> P3 {
        let (p, l) = (self.p, self.p.len());
        let q = (l - usize::from(!self.closed)) as f64 * t;
        let (mut i, mut w) = (q.floor() as usize, q - q.floor());
        if self.closed {
            if i == 0 {
                i = l;
            }
        } else if w == 0.0 && i == l - 1 {
            i = l - 2;
            w = 1.0;
        }
        // the two points round this piece of the curve, and one more at either side; an open line is carried on
        // beyond its ends
        let beyond = |a: P3, b: P3| [a[0] - b[0] + a[0], a[1] - b[1] + a[1], a[2] - b[2] + a[2]];
        let p3 = if self.closed || i + 2 < l { p[(i + 2) % l] } else { beyond(p[l - 1], p[l - 2]) };
        let p0 = if self.closed || i > 0 {
            p[(i + l - 1) % l]
        } else if i + 2 < l {
            beyond(p[0], p[1])
        } else {
            p3 // so a line of only two points bends a little
        };
        let (p1, p2) = (p[i % l], p[(i + 1) % l]);
        let gap = |a: P3, b: P3| pow(squared(a, b), 0.25);
        let (mut d0, mut d1, mut d2) = (gap(p0, p1), gap(p1, p2), gap(p2, p3));
        if d1 < 1e-4 {
            d1 = 1.0;
        }
        if d0 < 1e-4 {
            d0 = d1;
        }
        if d2 < 1e-4 {
            d2 = d1;
        }
        std::array::from_fn(|k| {
            let (x0, x1, x2, x3) = (p0[k], p1[k], p2[k], p3[k]);
            let t1 = ((x1 - x0) / d0 - (x2 - x0) / (d0 + d1) + (x2 - x1) / d1) * d1;
            let t2 = ((x2 - x1) / d1 - (x3 - x1) / (d1 + d2) + (x3 - x2) / d2) * d1;
            let (c2, c3) = (-3.0 * x1 + 3.0 * x2 - 2.0 * t1 - t2, 2.0 * x1 - 2.0 * x2 + t1 + t2);
            let (w2, w3) = (w * w, w * w * w);
            x1 + t1 * w + c2 * w2 + c3 * w3
        })
    }
}

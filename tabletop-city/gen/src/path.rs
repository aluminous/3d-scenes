//! Lines through space, measured along their length.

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

impl Path {
    pub fn new(p: Vec<P3>) -> Self {
        Self::build(p, false)
    }
    pub fn closed(p: Vec<P3>) -> Self {
        Self::build(p, true)
    }
    /// A smooth curve through the points, as evenly spaced points about `step` apart.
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
            let m = (lo + hi) >> 1;
            if self.s[m] <= d {
                lo = m;
            } else {
                hi = m;
            }
        }
        let (a, b, t) = (self.p[lo], self.p[hi], (d - self.s[lo]) / or1(self.s[hi] - self.s[lo]));
        [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)]
    }
    pub fn dir(&self, d: f64) -> P3 {
        let (a, b) = (self.at(d - 3.0), self.at(d + 3.0));
        let l = or1(dist3(b, a));
        [(b[0] - a[0]) / l, (b[1] - a[1]) / l, (b[2] - a[2]) / l]
    }
    /// Distance from the line on the plan.
    pub fn dist(&self, x: f64, z: f64) -> f64 {
        let mut m = 1e18;
        for w in self.p.windows(2) {
            let (ax, az) = (w[0][0], w[0][2]);
            let (ex, ez) = (w[1][0] - ax, w[1][2] - az);
            let t = clamp(((x - ax) * ex + (z - az) * ez) / or1(ex * ex + ez * ez), 0.0, 1.0);
            let (dx, dz) = (x - ax - ex * t, z - az - ez * t);
            let d = dx * dx + dz * dz;
            if d < m {
                m = d;
            }
        }
        m.sqrt()
    }
}

pub fn dist3(a: P3, b: P3) -> f64 {
    hypot3(a[0] - b[0], a[1] - b[1], a[2] - b[2])
}

/// The square of the distance between two points.
fn squared(a: P3, b: P3) -> f64 {
    let (x, y, z) = (a[0] - b[0], a[1] - b[1], a[2] - b[2]);
    x * x + y * y + z * z
}

/// A centripetal Catmull-Rom curve, the same as three.js draws it.
struct Curve<'a> {
    p: &'a [P3],
    closed: bool,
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
        let beyond = |a: P3, b: P3| [a[0] - b[0] + a[0], a[1] - b[1] + a[1], a[2] - b[2] + a[2]];
        let p3 = if self.closed || i + 2 < l { p[(i + 2) % l] } else { beyond(p[l - 1], p[l - 2]) };
        let p0 = if self.closed || i > 0 {
            p[(i + l - 1) % l]
        } else if i + 2 < l {
            beyond(p[0], p[1])
        } else {
            p3 // three.js keeps both ends in one place, so a line of two points bends a little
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

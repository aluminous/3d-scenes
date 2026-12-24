//! Shapes on the plan, seen from above.
//!
//! Polygons are lists of [x, z] with positive signed area; the outward normal of an edge a→b is (dz, -dx).

use crate::math::*;
use crate::random::Rng;

pub fn poly_area(p: &[P2]) -> f64 {
    let n = p.len();
    let mut s = 0.0;
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        s += a[0] * b[1] - b[0] * a[1];
    }
    s / 2.0
}
pub fn orient(mut p: Vec<P2>) -> Vec<P2> {
    if poly_area(&p) < 0.0 {
        p.reverse();
    }
    p
}
pub fn centroid(p: &[P2]) -> P2 {
    let n = p.len();
    let (mut x, mut z, mut s) = (0.0, 0.0, 0.0);
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        let c = a[0] * b[1] - b[0] * a[1];
        x += (a[0] + b[0]) * c;
        z += (a[1] + b[1]) * c;
        s += c;
    }
    [x / (3.0 * s), z / (3.0 * s)]
}
/// Keeps the side of the line through `at` where (q - at)·n <= 0.
pub fn clip_half(p: &[P2], at: P2, n: P2) -> Vec<P2> {
    let len = p.len();
    let mut out = Vec::with_capacity(len + 1);
    for i in 0..len {
        let (a, b) = (p[i], p[(i + 1) % len]);
        let da = (a[0] - at[0]) * n[0] + (a[1] - at[1]) * n[1];
        let db = (b[0] - at[0]) * n[0] + (b[1] - at[1]) * n[1];
        if da <= 0.0 {
            out.push(a);
        }
        if (da < 0.0 && db > 0.0) || (da > 0.0 && db < 0.0) {
            let t = da / (da - db);
            out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    }
    out
}
/// Drops corners that are followed by another one within `eps`; 0.4 where nothing else is said.
pub fn tidy(p: &[P2], eps: f64) -> Vec<P2> {
    let n = p.len();
    (0..n).filter(|&i| dist2(p[i], p[(i + 1) % n]) > eps).map(|i| p[i]).collect()
}
fn inset_by(p: &[P2], d: impl Fn(usize) -> f64) -> Vec<P2> {
    let n = p.len();
    let mut q = p.to_vec();
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        let (ex, ez) = (b[0] - a[0], b[1] - a[1]);
        let l = hypot(ex, ez);
        if l < 1e-3 {
            continue;
        }
        let (nx, nz, k) = (ez / l, -ex / l, d(i));
        q = clip_half(&q, [a[0] - nx * k, a[1] - nz * k], [nx, nz]);
        if q.len() < 3 {
            return Vec::new();
        }
    }
    tidy(&q, 0.4)
}
/// The polygon with every edge moved inwards; empty if nothing is left.
pub fn inset(p: &[P2], d: f64) -> Vec<P2> {
    inset_by(p, |_| d)
}
/// The same with one distance for each edge.
pub fn inset_each(p: &[P2], d: &[f64]) -> Vec<P2> {
    inset_by(p, |i| d[i])
}
/// The outward normal of the edge a→b.
pub fn outward(a: P2, b: P2) -> P2 {
    let l = or1(dist2(b, a));
    [(b[1] - a[1]) / l, -(b[0] - a[0]) / l]
}
/// Every corner moved outwards along its mitre; also works inwards on polygons that are not convex.
pub fn grow(p: &[P2], d: f64) -> Vec<P2> {
    let n = p.len();
    (0..n)
        .map(|i| {
            let (a, q, b) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
            let (n1, n2) = (outward(a, q), outward(q, b));
            let c = n1[0] * n2[0] + n1[1] * n2[1];
            let k = d / (1.0 + c).max(0.35);
            [q[0] + (n1[0] + n2[0]) * k, q[1] + (n1[1] + n2[1]) * k]
        })
        .collect()
}
pub fn scale_poly(p: &[P2], s: f64) -> Vec<P2> {
    scale_about(p, s, centroid(p))
}
pub fn scale_about(p: &[P2], s: f64, c: P2) -> Vec<P2> {
    p.iter().map(|q| [c[0] + (q[0] - c[0]) * s, c[1] + (q[1] - c[1]) * s]).collect()
}
/// For convex polygons.
pub fn inside_poly(p: &[P2], x: f64, z: f64) -> bool {
    let n = p.len();
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        if (x - a[0]) * (b[1] - a[1]) - (z - a[1]) * (b[0] - a[0]) > 0.0 {
            return false;
        }
    }
    true
}
/// For any polygon.
pub fn inside_any(p: &[P2], x: f64, z: f64) -> bool {
    let mut c = false;
    let mut j = p.len().wrapping_sub(1);
    for i in 0..p.len() {
        let (a, b) = (p[i], p[j]);
        if (a[1] > z) != (b[1] > z) && x < (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]) + a[0] {
            c = !c;
        }
        j = i;
    }
    c
}

/// A rectangle on the plan: centre, direction, length along the direction and depth across it.
#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub c: P2,
    pub u: P2,
    pub w: f64,
    pub d: f64,
}
impl Rect {
    pub fn corners(&self) -> [P2; 4] {
        let Self { c, u, w, d } = *self;
        let (hx, hz, vx, vz) = (u[0] * w / 2.0, u[1] * w / 2.0, -u[1] * d / 2.0, u[0] * d / 2.0);
        [
            [c[0] - hx - vx, c[1] - hz - vz],
            [c[0] + hx - vx, c[1] + hz - vz],
            [c[0] + hx + vx, c[1] + hz + vz],
            [c[0] - hx + vx, c[1] - hz + vz],
        ]
    }
}

/// Rectangle round a polygon, along its longest edge.
pub fn obb(p: &[P2]) -> Rect {
    let n = p.len();
    let (mut best, mut ux, mut uz) = (0.0, 1.0, 0.0);
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        let l = dist2(b, a);
        if l > best {
            best = l;
            ux = (b[0] - a[0]) / l;
            uz = (b[1] - a[1]) / l;
        }
    }
    let (mut a0, mut a1, mut b0, mut b1) = (1e9f64, -1e9f64, 1e9f64, -1e9f64);
    for q in p {
        let (s, t) = (q[0] * ux + q[1] * uz, -q[0] * uz + q[1] * ux);
        a0 = a0.min(s);
        a1 = a1.max(s);
        b0 = b0.min(t);
        b1 = b1.max(t);
    }
    let (s, t) = ((a0 + a1) / 2.0, (b0 + b1) / 2.0);
    Rect { c: [s * ux - t * uz, s * uz + t * ux], u: [ux, uz], w: a1 - a0, d: b1 - b0 }
}
/// Corners of a rectangle: centre, direction, length, depth.
pub fn rect_poly(c: P2, u: P2, w: f64, d: f64) -> Vec<P2> {
    Rect { c, u, w, d }.corners().to_vec()
}
/// A large rectangle that stays inside a convex polygon.
pub fn fit_rect(p: &[P2]) -> Rect {
    let o = obb(p);
    let (c, mut s) = (centroid(p), 1.0);
    let at_size = |s: f64| Rect { c, u: o.u, w: o.w * s, d: o.d * s };
    for _ in 0..14 {
        if at_size(s).corners().iter().all(|q| inside_poly(p, q[0], q[1])) {
            break;
        }
        s *= 0.93;
    }
    at_size(s)
}
/// Cuts a convex polygon into lots of roughly the given area.
pub fn subdivide(p: &[P2], area: f64, rng: &mut Rng) -> Vec<Vec<P2>> {
    fn cut(p: Vec<P2>, area: f64, rng: &mut Rng, out: &mut Vec<Vec<P2>>) {
        let a = poly_area(&p);
        if p.len() < 3 || a < 40.0 {
            return;
        }
        if a < area * rng.range(1.1, 1.9) {
            out.push(p);
            return;
        }
        // across the long side, near the middle
        let (Rect { c, u, w, .. }, t) = (long_box(&p), rng.range(-0.1, 0.1));
        let at = [c[0] + u[0] * w * t, c[1] + u[1] * w * t];
        cut(tidy(&clip_half(&p, at, u), 0.4), area, rng, out);
        cut(tidy(&clip_half(&p, at, [-u[0], -u[1]]), 0.4), area, rng, out);
    }
    let mut out = Vec::new();
    cut(p.to_vec(), area, rng, &mut out);
    out
}
pub fn ngon(c: P2, rx: f64, rz: f64, n: usize) -> Vec<P2> {
    ngon_turned(c, rx, rz, n, 0.0)
}
pub fn ngon_turned(c: P2, rx: f64, rz: f64, n: usize, rot: f64) -> Vec<P2> {
    (0..n)
        .map(|i| {
            let a = rot + i as f64 / n as f64 * TAU;
            [c[0] + cos(a) * rx, c[1] + sin(a) * rz]
        })
        .collect()
}
/// An organic closed outline: an ellipse pushed in and out by a few harmonics. Usual: rough 0.12, n 40.
pub fn blob(c: P2, r: P2, rot: f64, rng: &mut Rng, rough: f64, n: usize) -> Vec<P2> {
    let h: Vec<[f64; 3]> = [2.0f64, 3.0, 4.0, 5.0]
        .iter()
        .map(|&k| [k, rough * rng.range(0.5, 1.0) / (k - 1.0).sqrt(), rng.next() * TAU])
        .collect();
    let (co, si) = (cos(rot), sin(rot));
    (0..n)
        .map(|i| {
            let a = i as f64 / n as f64 * TAU;
            let mut q = 1.0;
            for [k, w, p] in &h {
                q += w * sin(k * a + p);
            }
            let (x, z) = (cos(a) * r[0] * q, sin(a) * r[1] * q);
            [c[0] + x * co - z * si, c[1] + x * si + z * co]
        })
        .collect()
}
/// Cuts the corners off; k is a share of the shorter edge.
pub fn chamfer(p: &[P2], k: f64) -> Vec<P2> {
    let n = p.len();
    let mut o = Vec::with_capacity(n * 2);
    for i in 0..n {
        let (a, b, c) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
        let l = dist2(a, b).min(dist2(c, b)) * k;
        for q in [a, c] {
            let d = dist2(q, b);
            o.push([b[0] + (q[0] - b[0]) / d * l, b[1] + (q[1] - b[1]) / d * l]);
        }
    }
    o
}
/// Moves every corner in along its mitre; each edge has its own distance. Copes with the gentle curves of merged cells.
pub fn set_back(pts: &[(P2, f64)], flat: f64) -> Vec<P2> {
    let n = pts.len();
    (0..n)
        .map(|q| {
            let ((before, d1), (p, d2), (after, _)) = (pts[(q + n - 1) % n], pts[q], pts[(q + 1) % n]);
            let (a, b) = (outward(before, p), outward(p, after));
            let (det, c) = (a[0] * b[1] - a[1] * b[0], a[0] * b[0] + a[1] * b[1]);
            if det.abs() < flat {
                let d = d1.max(d2) / (1.0 + c);
                [p[0] - (a[0] + b[0]) * d, p[1] - (a[1] + b[1]) * d]
            } else {
                [p[0] - (d1 * b[1] - d2 * a[1]) / det, p[1] - (d2 * a[0] - d1 * b[0]) / det]
            }
        })
        .collect()
}
/// Whether two convex polygons keep clear of each other.
pub fn apart(p: &[P2], q: &[P2]) -> bool {
    [(p, q), (q, p)].iter().any(|(a, b)| {
        (0..a.len()).any(|i| {
            let (u, v) = (a[i], a[(i + 1) % a.len()]);
            let (nx, nz) = (v[1] - u[1], u[0] - v[0]);
            b.iter().all(|w| (w[0] - u[0]) * nx + (w[1] - u[1]) * nz >= -1e-6)
        })
    })
}
/// The rectangle round a block, turned so that its first side is the long one.
pub fn long_box(p: &[P2]) -> Rect {
    let o = obb(p);
    if o.w >= o.d {
        o
    } else {
        Rect { c: o.c, u: [-o.u[1], o.u[0]], w: o.d, d: o.w }
    }
}

/// Local axes on the plan: a runs along `u`, b to its right.
#[derive(Clone, Copy, Debug)]
pub struct Axes {
    pub o: P2,
    pub u: P2,
    pub v: P2,
}
impl Axes {
    pub fn new(o: P2, u: P2) -> Self {
        Self { o, u, v: [-u[1], u[0]] }
    }
    pub fn at(&self, a: f64, b: f64) -> P2 {
        let (o, u) = (self.o, self.u);
        [o[0] + u[0] * a - u[1] * b, o[1] + u[1] * a + u[0] * b]
    }
    /// The same at height h.
    pub fn up(&self, a: f64, b: f64, h: f64) -> P3 {
        up(self.at(a, b), h)
    }
    /// The way back: where on these axes a spot of the plan lies.
    pub fn local(&self, x: f64, z: f64) -> P2 {
        let (dx, dz) = (x - self.o[0], z - self.o[1]);
        [dx * self.u[0] + dz * self.u[1], dx * self.v[0] + dz * self.v[1]]
    }
    pub fn rect(&self, a0: f64, a1: f64, b0: f64, b1: f64) -> Vec<P2> {
        orient(vec![self.at(a0, b0), self.at(a1, b0), self.at(a1, b1), self.at(a0, b1)])
    }
    /// An oval of n points round the spot c on these axes; its half axes lie along and across.
    pub fn oval(&self, c: P2, along: f64, across: f64, n: usize) -> Vec<P2> {
        ngon(c, along, across, n).into_iter().map(|q| self.at(q[0], q[1])).collect()
    }
}

/// A straight road: centre line and half width.
#[derive(Clone, Copy, Debug)]
pub struct Straight {
    pub a: P2,
    pub b: P2,
    pub w: f64,
}
impl Straight {
    /// How far a spot lies beside the line; 1e9 beyond its ends.
    fn beside(&self, p: P2) -> f64 {
        let (l, u) = (dist2(self.b, self.a), unit(self.a, self.b));
        let (x, z) = (p[0] - self.a[0], p[1] - self.a[1]);
        let q = x * u[0] + z * u[1];
        if q > -30.0 && q < l + 30.0 {
            u[0] * z - u[1] * x
        } else {
            1e9
        }
    }
}
/// What is left of a flat convex piece where roads come down on it.
pub fn beside(p: &[P2], roads: &[Straight]) -> Vec<Vec<P2>> {
    let mut list = vec![p.to_vec()];
    for r in roads {
        let mut next = Vec::new();
        for q in list {
            let d: Vec<f64> = q.iter().map(|v| r.beside(*v)).collect();
            let (lo, hi) = lo_hi(d.iter().copied());
            if d.iter().any(|v| *v > 1e8) || lo > r.w || hi < -r.w {
                next.push(q);
                continue;
            }
            let u = unit(r.a, r.b);
            let n = [-u[1], u[0]];
            for k in [1.0, -1.0] {
                let at = [r.a[0] + n[0] * r.w * k, r.a[1] + n[1] * r.w * k];
                let v = clip_half(&q, at, [-n[0] * k, -n[1] * k]);
                if v.len() > 2 && poly_area(&v).abs() > 0.2 {
                    next.push(v);
                }
            }
        }
        list = next;
    }
    list
}
/// Cuts a line where roads cross it: from where to where, as shares of its length, and whether a road covers the piece.
pub fn parted(a: P2, b: P2, roads: &[Straight]) -> Vec<(f64, f64, bool)> {
    let mut t = vec![0.0, 1.0];
    for r in roads {
        let (x, y) = (r.beside(a), r.beside(b));
        if x > 1e8 || y > 1e8 || (x - y).abs() < 1e-6 {
            continue;
        }
        for w in [-r.w, r.w] {
            let k = (w - x) / (y - x);
            if k > 0.001 && k < 0.999 {
                t.push(k);
            }
        }
    }
    t.sort_by(f64::total_cmp);
    t.windows(2)
        .map(|w| {
            let c = mix2(a, b, (w[1] + w[0]) / 2.0);
            (w[0], w[1], roads.iter().any(|r| r.beside(c).abs() < r.w))
        })
        .collect()
}

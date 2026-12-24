//! Small tools that several builders share.

use std::collections::HashMap;

use crate::prelude::*;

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

/// Shifts a colour at random by up to `a`, 14 as a rule.
pub fn jitter(rng: &mut Rng, c: Rgb, a: f64) -> Rgb {
    let k = rng.range(-a, a);
    c.map(|v| clamp(round(v + k + rng.range(-4.0, 4.0)), 8.0, 250.0))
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

impl Builder {
    /// Shop windows on the ground floor, with a canopy; y is 5.6 as a rule.
    pub fn shop_base(&mut self, p: &[P2], m: &Mat, y: f64) {
        self.walls(p, 0.4, y, &m.layer(layer::SHOP));
        let (led, q) = (m.layer(layer::STONE).tone(250.0), grow(p, 0.55));
        self.walls(&q, y - 0.5, y + 0.1, &led);
        self.ring(&q, p, y + 0.1, &led);
        self.under(&q, y - 0.5, &led);
    }
    /// A band of stone round a building, t high, that sticks out.
    pub fn ledge(&mut self, p: &[P2], y: f64, t: f64, out: f64, m: &Mat) {
        let (q, k) = (grow(p, out), m.layer(layer::STONE).tone((m.tone + 8.0).min(252.0)));
        self.walls(&q, y, y + t, &k);
        self.ring(&q, &scale_poly(p, 0.985), y + t, &k);
        self.under(&q, y, &k);
    }
    /// A gabled roof on a rectangle; the ridge runs along `dir`. Gives the height of the ridge.
    #[allow(clippy::too_many_arguments)]
    pub fn gable(&mut self, c: P2, dir: P2, w: f64, d: f64, u: P2, y: f64, m: &Mat, roof: &Mat) -> f64 {
        let along = (dir[0] * u[0] + dir[1] * u[1]).abs() > 0.5;
        let v = [-u[1], u[0]];
        let (a, b) = if along { (u, v) } else { (v, [-u[0], -u[1]]) };
        let (la, lb) = if along { (w / 2.0, d / 2.0) } else { (d / 2.0, w / 2.0) };
        let (h, e) = (lb * 0.72, 0.5);
        let p = |s: f64, t: f64, h: f64| [c[0] + a[0] * s + b[0] * t, h, c[1] + a[1] * s + b[1] * t];
        let stone = m.layer(layer::STONE);
        for s in [1.0, -1.0] {
            let eave = y - e * 0.72;
            let slope = [
                p(-s * la, s * (lb + e), eave),
                p(s * la, s * (lb + e), eave),
                p(s * la, 0.0, y + h),
                p(-s * la, 0.0, y + h),
            ];
            self.quad_uv(slope, roof, [0.0, 0.0, la / 2.0, lb / 3.0]);
            let q = [p(s * la, -s * lb, y), p(s * la, s * lb, y), p(s * la, 0.0, y + h)];
            let n = [a[0] * s, 0.0, a[1] * s];
            self.quad_n([q[0], q[1], q[2], q[2]], &stone, UNIT_UV, n);
            self.quad_n([q[1], q[0], q[2], q[2]], &stone, UNIT_UV, n);
        }
        y + h
    }
    /// Three or four corners that face `out`, whichever way round they are given.
    pub fn face(&mut self, p: &[P3], out: P3, m: &Mat) {
        self.face_uv(p, out, m, UNIT_UV);
    }
    pub fn face_uv(&mut self, p: &[P3], out: P3, m: &Mat, uv: [f64; 4]) {
        let (a, b, c) = (p[0], p[1], p[2]);
        let n = [
            (b[1] - a[1]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[1] - a[1]),
            (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]),
            (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]),
        ];
        let mut q = p.to_vec();
        if n[0] * out[0] + n[1] * out[1] + n[2] * out[2] < 0.0 {
            q.reverse();
        }
        let last = *q.get(3).unwrap_or(&q[2]);
        self.quad_uv([q[0], q[1], q[2], last], m, uv);
    }
    /// Sweeps a cross-section along a long line, `step` points at a time (40 as a rule), so that each square of the
    /// plan gets its part.
    pub fn chunked(&mut self, path: &Path, prof: &[P2], m: &Mat, step: usize) {
        self.chunked_part(path, prof, m, step, 0, path.p.len() - 1);
    }
    pub fn chunked_part(&mut self, path: &Path, prof: &[P2], m: &Mat, step: usize, from: usize, to: usize) {
        for i in (from..to).step_by(step) {
            let p = path.p[i];
            if hypot(p[0], p[2]) > 6000.0 {
                continue;
            }
            self.at(p[0], p[2]).sweep_part(path, prof, m, i, to.min(i + step));
        }
    }
    /// The same for a ribbon.
    pub fn chunk_ribbon(&mut self, path: &Path, w: f64, dy: f64, m: &Mat) {
        self.chunk_ribbon_part(path, w, dy, m, 0.0, 0, path.p.len() - 1);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn chunk_ribbon_part(&mut self, path: &Path, w: f64, dy: f64, m: &Mat, off: f64, from: usize, to: usize) {
        for i in (from..to).step_by(40) {
            let p = path.p[i];
            self.at(p[0], p[2]).ribbon_part(path, w, dy, m, off, i, to.min(i + 40));
        }
    }
}
impl Buf {
    /// A convex polygon laid over sloping ground, y above it, with `s` texture units to the metre (0.25 as a rule).
    pub fn drape(&mut self, p: &[P2], gf: Slope, y: f64, m: &Mat, s: f64) {
        let c = centroid(p);
        let n = lean(gf, c);
        let i0 = self.n();
        for q in std::iter::once(&c).chain(p) {
            self.v([q[0], gf(q[0], q[1]) + y, q[1]], n, [q[0] * s, q[1] * s], m);
        }
        for i in 0..p.len() as u32 {
            self.t(i0, i0 + 1 + (i + 1) % p.len() as u32, i0 + 1 + i);
        }
    }
    /// A ribbon that lies on sloping ground.
    pub fn drape_ribbon(&mut self, path: &Path, w: f64, gf: Slope, dy: f64, m: &Mat) {
        let (p, i0) = (&path.p, self.n());
        for i in 0..p.len() {
            let (a, c) = (p[i.saturating_sub(1)], p[(i + 1).min(p.len() - 1)]);
            let u = unit([a[0], a[2]], [c[0], c[2]]);
            for s in [-1.0, 1.0] {
                let (x, z) = (p[i][0] - u[1] * s * w / 2.0, p[i][2] + u[0] * s * w / 2.0);
                self.v([x, gf(x, z) + dy, z], [0.0, 1.0, 0.0], [s * w / 2.0, path.s[i]], m);
            }
        }
        for i in 0..p.len() as u32 - 1 {
            let q = i0 + i * 2;
            self.t(q, q + 1, q + 2);
            self.t(q + 1, q + 3, q + 2);
        }
    }
}
/// The normal of sloping ground at a spot, measured over four metres.
pub fn lean(gf: Slope, c: P2) -> P3 {
    let e = 2.0;
    let gx = (gf(c[0] + e, c[1]) - gf(c[0] - e, c[1])) / (2.0 * e);
    let gz = (gf(c[0], c[1] + e) - gf(c[0], c[1] - e)) / (2.0 * e);
    let l = hypot3(gx, 1.0, gz);
    [-gx / l, 1.0 / l, -gz / l]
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
/// The point of all shorelines closest to a spot: its distance, the number of the shore and of the point.
#[derive(Clone, Copy, Debug)]
pub struct Landing {
    pub q: f64,
    pub s: usize,
    pub i: i32,
}
pub fn near_shore(cx: &Ctx, x: f64, z: f64) -> Option<Landing> {
    let mut b: Option<Landing> = None;
    for (s, shore) in cx.shores.iter().enumerate() {
        for (i, p) in shore.p.iter().enumerate() {
            let q = dist2(*p, [x, z]);
            if b.is_none_or(|b| q < b.q) {
                b = Some(Landing { q, s, i: i as i32 });
            }
        }
    }
    b
}

/// Looks up how far a spot is from a long line, how high the line runs there, and which of its points comes next.
pub struct NearLine {
    path: Line,
    reach: f64,
    cells: HashMap<[i32; 2], Vec<usize>>,
}
impl NearLine {
    const K: f64 = 64.0;
    pub fn new(path: &Line, reach: f64) -> Self {
        let mut cells: HashMap<[i32; 2], Vec<usize>> = HashMap::new();
        let f = |v: f64| (v / Self::K).floor() as i32;
        for (i, w) in path.p.windows(2).enumerate() {
            let (a, b) = (w[0], w[1]);
            for u in f(a[0].min(b[0]) - reach)..=f(a[0].max(b[0]) + reach) {
                for v in f(a[2].min(b[2]) - reach)..=f(a[2].max(b[2]) + reach) {
                    cells.entry([u, v]).or_default().push(i + 1);
                }
            }
        }
        Self { path: path.clone(), reach, cells }
    }
    /// Distance, height, number of the next point; none beyond the reach.
    pub fn at(&self, x: f64, z: f64) -> Option<(f64, f64, usize)> {
        let list = self.cells.get(&[(x / Self::K).floor() as i32, (z / Self::K).floor() as i32])?;
        let (mut d, mut r) = (self.reach, None);
        for &i in list {
            let (a, b) = (self.path.p[i - 1], self.path.p[i]);
            let (ex, ez) = (b[0] - a[0], b[2] - a[2]);
            let t = clamp(((x - a[0]) * ex + (z - a[2]) * ez) / or1(ex * ex + ez * ez), 0.0, 1.0);
            let q = hypot(x - a[0] - ex * t, z - a[2] - ez * t);
            if q < d {
                d = q;
                r = Some((q, lerp(a[1], b[1], t), i));
            }
        }
        r
    }
}

/// Looks up whether a spot lies on one of many lines: streets, or the lines that people walk along.
#[derive(Default)]
pub struct LineTest {
    /// how many lines it knows
    pub n: usize,
    cells: HashMap<[i32; 2], Vec<(P3, P3, f64)>>,
}
impl LineTest {
    const K: f64 = 32.0;
    fn add(&mut self, p: &[P3], w: f64, closed: bool) {
        self.n += 1;
        let (e, f) = (w + 8.0, |v: f64| (v / Self::K).floor() as i32);
        for i in 1..p.len() + usize::from(closed) {
            let (a, b) = (p[i - 1], p[i % p.len()]);
            for u in f(a[0].min(b[0]) - e)..=f(a[0].max(b[0]) + e) {
                for v in f(a[2].min(b[2]) - e)..=f(a[2].max(b[2]) + e) {
                    self.cells.entry([u, v]).or_default().push((a, b, w));
                }
            }
        }
    }
    /// Within m metres (8 at most) of a line's edge, where that line runs below `top`.
    pub fn hit(&self, x: f64, z: f64, m: f64, top: f64) -> bool {
        let k = [(x / Self::K).floor() as i32, (z / Self::K).floor() as i32];
        self.cells.get(&k).is_some_and(|l| {
            l.iter().any(|(a, b, w)| {
                let (ex, ez) = (b[0] - a[0], b[2] - a[2]);
                let t = clamp(((x - a[0]) * ex + (z - a[2]) * ez) / or1(ex * ex + ez * ez), 0.0, 1.0);
                hypot(x - a[0] - ex * t, z - a[2] - ez * t) < w + m && lerp(a[1], b[1], t) < top
            })
        })
    }
}
impl City {
    /// The streets listed so far.
    pub fn on_streets(&self) -> Rc<LineTest> {
        let mut memo = self.street_test.borrow_mut();
        if memo.n != self.streets.len() {
            let mut t = LineTest::default();
            self.streets.iter().for_each(|s| t.add(&s.p, s.w, s.closed));
            *memo = Rc::new(t);
        }
        memo.clone()
    }
    /// The lines listed so far that people walk along.
    pub fn on_walks(&self) -> Rc<LineTest> {
        let mut memo = self.walk_test.borrow_mut();
        if memo.n != self.walks.len() {
            let mut t = LineTest::default();
            self.walks.iter().for_each(|s| t.add(&s.p, s.w, s.closed));
            *memo = Rc::new(t);
        }
        memo.clone()
    }
    /// A line to walk along round a block, `off` metres inside its outline (2.65 as a rule, with w 0.5).
    pub fn footway(&mut self, poly: &[P2], y: impl Fn(f64, f64) -> f64, off: f64, w: f64) {
        let p = grow(&tidy(poly, 1.5), -off);
        if p.len() > 2 && poly_area(&p) > 80.0 {
            let kind = if off < 0.0 { WalkKind::Lane } else { WalkKind::Block };
            self.walk(p.iter().map(|q| [q[0], y(q[0], q[1]), q[1]]).collect(), w, kind, true);
        }
    }
    /// A round place to turn at the end of a road; the network leads traffic round it.
    pub fn turn_circle(&mut self, x: f64, y: f64, z: f64, r: f64, m: &Mat) {
        let rim = self.mats.walk.layer(layer::STONE).tone(250.0);
        let g = self.g.at(x, z);
        g.cap(&ngon([x, z], r + 0.6, r + 0.6, 40), y - 0.03, &rim);
        g.cap(&ngon([x, z], r, r, 40), y + 0.012, m);
        self.circles.push([x, y, z, r]);
    }
}
/// The next listed street seen from a point in one direction: how far, how high, and half its width.
#[derive(Clone, Copy, Debug)]
pub struct Ahead {
    pub t: f64,
    pub y: f64,
    pub w: f64,
}
pub fn street_ahead(city: &City, p: P2, o: P2, max: f64) -> Option<Ahead> {
    let mut best: Option<Ahead> = None;
    for s in &city.streets {
        for w in s.p.windows(2) {
            let (a, b) = (w[0], w[1]);
            let (ex, ez) = (b[0] - a[0], b[2] - a[2]);
            let q = o[0] * ez - o[1] * ex;
            if q.abs() < 1e-6 {
                continue;
            }
            let (dx, dz) = (a[0] - p[0], a[2] - p[1]);
            let (t, u) = ((dx * ez - dz * ex) / q, (dx * o[1] - dz * o[0]) / q);
            if t > 0.0 && t < best.map_or(max, |b| b.t) && (0.0..=1.0).contains(&u) {
                best = Some(Ahead { t, y: lerp(a[1], b[1], u), w: s.w });
            }
        }
    }
    best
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
            let (lo, hi) = d.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &v| (a.min(v), b.max(v)));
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

/// Runs a piece of the generator without keeping anything it makes: the random numbers move on as before, so all that
/// follows stays where it was.
pub fn unseen(city: &mut City, f: impl FnOnce(&mut City)) {
    let had = [
        city.trees.len(),
        city.tops.len(),
        city.ponds.len(),
        city.lakes.len(),
        city.walks.len(),
        city.parked_cars.len(),
        city.streets.len(),
        city.moored.len(),
        city.beacons.len(),
    ];
    let b = std::mem::replace(&mut city.b, Builder::new(640.0));
    let g = std::mem::replace(&mut city.g, Builder::new(1280.0));
    f(city);
    city.b = b;
    city.g = g;
    city.trees.truncate(had[0]);
    city.tops.truncate(had[1]);
    city.ponds.truncate(had[2]);
    city.lakes.truncate(had[3]);
    city.walks.truncate(had[4]);
    city.parked_cars.truncate(had[5]);
    city.streets.truncate(had[6]);
    city.moored.truncate(had[7]);
    city.beacons.truncate(had[8]);
}
/// Runs a piece of the generator that knows only level ground, and lifts all it makes to height h.
pub fn at_level(city: &mut City, h: f64, f: impl FnOnce(&mut City)) {
    let (t0, p0, q0, l0) = (city.trees.len(), city.tops.len(), city.ponds.len(), city.beacons.len());
    let (views, wheel): (Vec<String>, _) = (city.views.keys().cloned().collect(), city.wheel.is_some());
    city.b.level(h);
    city.g.level(h);
    f(city);
    city.b.level(0.0);
    city.g.level(0.0);
    if h == 0.0 {
        return;
    }
    for t in &mut city.trees[t0..] {
        t.y = Some(t.y() + h);
    }
    for p in &mut city.tops[p0..] {
        p.y += h;
        p.base = Some(h);
    }
    for (k, v) in &mut city.views {
        if !views.contains(k) {
            v.target[1] += h;
        }
    }
    for p in &mut city.ponds[q0..] {
        p.y = Some(p.y() + h);
    }
    for light in &mut city.beacons[l0..] {
        light[1] += h;
    }
    if let (false, Some(w)) = (wheel, &mut city.wheel) {
        w.c[1] += h;
    }
}

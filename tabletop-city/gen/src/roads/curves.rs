//! The lines along which vehicles cross a junction.

use super::junctions::{Node, Strip, STRETCH};
use super::lines::Piece;
use super::tracks::Bead;
use super::*;

/// The road surface inside a junction.
pub struct Surface<'a> {
    roads: Vec<Road<'a>>,
    /// its height, if all of the roads are level
    flat: Option<f64>,
    /// height in the middle of the junction
    y: f64,
}
struct Road<'a> {
    piece: &'a Piece,
    end: usize,
}
/// The spot on the centre line of a road that is closest to some point.
struct Nearest {
    /// distance to it on the plan
    far: f64,
    /// how far along the road it is, and how far to the right of it the point lies
    s: f64,
    lat: f64,
    /// the road begins only behind the point
    behind: bool,
}
impl Road<'_> {
    fn nearest(&self, x: f64, z: f64) -> Nearest {
        let strip: &Strip = &self.piece.strips[self.end];
        let mut near = Nearest { far: 1e18, s: 0.0, lat: 0.0, behind: false };
        for (i, &[q, [ex, ez]]) in strip.iter().enumerate() {
            let l = or1((ex * ex + ez * ez).sqrt());
            let (dx, dz) = (x - q[0], z - q[1]);
            let s = (dx * ex + dz * ez) / l;
            let t = clamp(s, 0.0, l);
            let (u, v) = (dx - ex / l * t, dz - ez / l * t);
            let far = u * u + v * v;
            if far < near.far {
                let lat = (dz * ex - dx * ez) / l;
                near = Nearest { far, s: i as f64 * STRETCH + t, lat, behind: i == 0 && s < -0.5 };
            }
        }
        near.far = near.far.sqrt();
        if self.end == 1 {
            near.s = self.piece.edge.len - near.s;
            near.lat = -near.lat;
        }
        near
    }
    /// Height of the road there.
    fn level(&self, near: &Nearest) -> f64 {
        let Piece { edge, arms: [a, b], .. } = self.piece;
        edge.level(a, b, near.s, near.lat)
    }
}
impl<'a> Surface<'a> {
    pub fn new(n: &Node, pieces: &'a [Piece]) -> Self {
        let inner = n.inner.iter().map(|&p| (p, 0));
        let roads: Vec<Road> =
            n.arms.iter().copied().chain(inner).map(|(p, end)| Road { piece: &pieces[p], end }).collect();
        let first = roads.first().map(|r| r.piece.edge.p[0][1]);
        let flat = first.filter(|y| roads.iter().all(|r| r.piece.edge.p.iter().all(|p| p[1] == *y)));
        Self { roads, flat, y: n.p[1] }
    }
    /// Height of the highest road that covers the spot, or else of the closest one.
    fn at(&self, x: f64, z: f64) -> f64 {
        if let Some(y) = self.flat {
            return y;
        }
        let (mut top, mut closest, mut least): (Option<f64>, _, _) = (None, None, 1e9);
        for r in &self.roads {
            let (near, w) = (r.nearest(x, z), r.piece.edge.w);
            if near.far < w + 0.3 && !near.behind {
                let y = r.level(&near);
                top = Some(top.map_or(y, |t| t.max(y)));
            }
            if near.far - w < least {
                least = near.far - w;
                closest = Some((r, near));
            }
        }
        top.or_else(|| closest.map(|(r, near)| r.level(&near))).unwrap_or(self.y)
    }
}

/// Points on a way through a junction are at most this far apart.
const SPACING: f64 = 1.4;

/// A line through a junction as evenly spaced points.
pub struct Curve {
    pub line: Vec<Bead>,
    pub len: f64,
    /// smallest radius
    pub tight: f64,
}
/// How to turn round at the end of a road: radius of the loop, and distance of its middle from the stop line.
#[derive(Clone, Copy)]
pub struct Loop {
    pub r: f64,
    pub d: f64,
}

impl Curve {
    /// Straight on, round one corner, or a gentle shift. `room` is the distance to the kerbs on the right and on the left.
    pub fn between(a: &Bead, b: &Bead, right: bool, room: P2, ground: &Surface) -> Self {
        let mut plan = Plan::new();
        let (e, f, t, u) = ([a.p[0], a.p[2]], [b.p[0], b.p[2]], a.d, b.d);
        let (dx, dz) = (b.p[0] - a.p[0], b.p[2] - a.p[2]);
        let x = t[0] * u[1] - t[1] * u[0];
        let ang = atan2(x.abs(), t[0] * u[0] + t[1] * u[1]);
        // distance from both ends to the point where their directions meet
        let (mut to, mut on) = (0.0, 0.0);
        if x.abs() > 0.17 {
            to = (dx * u[1] - dz * u[0]) / x;
            on = (dz * t[0] - dx * t[1]) / x;
        }
        if to > 0.5 && on > 0.5 && ang < 2.6 {
            let (h, co) = (tan(ang / 2.0), cos(ang / 2.0));
            let kerb = room[usize::from(x <= 0.0)];
            let widest = h * ((kerb - 1.25 * co) / (1.0 - co).max(1e-3)).max(3.2);
            let cut = to.min(on).min(if right { (7.4 * h).max(5.6) } else { 1e9 }).min(widest);
            let r = cut / h;
            let k = 4.0 / 3.0 * tan(ang / 4.0) * r;
            let corner = step(e, t, to);
            let (p, q) = (step(corner, t, -cut), step(corner, u, cut));
            if to > cut {
                plan.line(e, p, 6);
            }
            plan.bezier(p, step(p, t, k), step(q, u, -k), q, 14);
            if on - cut > 0.3 {
                plan.line(q, f, 6);
            }
        } else {
            let far = or1(hypot(dx, dz));
            let k = if ang > 2.6 { (far * 0.72).max(3.0) } else { far * 0.38 };
            plan.bezier(e, step(e, t, k), step(f, u, -k), f, 20);
        }
        plan.0.push(f);
        plan.spaced(a, b, ground)
    }
    /// Round a loop at the end of a road.
    pub fn round(a: &Bead, b: &Bead, turn: Loop, ground: &Surface) -> Self {
        let mut plan = Plan::new();
        let (e, f, t, u) = ([a.p[0], a.p[2]], [b.p[0], b.p[2]], a.d, b.d);
        let (m, v) = ([(e[0] + f[0]) / 2.0, (e[1] + f[1]) / 2.0], [-t[1], t[0]]);
        let q = (e[0] - m[0]) * v[0] + (e[1] - m[1]) * v[1];
        let r = turn.r.max(q);
        let g = if r * 0.77 > q { 0.87 } else { PI / 2.0 };
        let at = |h: f64| [0, 1].map(|j| m[j] + t[j] * (turn.d - r * cos(h)) + v[j] * r * sin(h));
        let (p, z, w) = (at(g), at(TAU - g), [sin(g), cos(g)]);
        let k = hypot(p[0] - e[0], p[1] - e[1]) * 0.4;
        let into = [0, 1].map(|j| t[j] * w[0] + v[j] * w[1]);
        let out = [0, 1].map(|j| -t[j] * w[0] + v[j] * w[1]);
        plan.bezier(e, step(e, t, k), step(p, into, -k), p, 10);
        plan.0.extend((0..30).map(|i| at(lerp(g, TAU - g, i as f64 / 30.0))));
        plan.bezier(z, step(z, out, k), step(f, u, -k), f, 10);
        plan.0.push(f);
        plan.spaced(a, b, ground)
    }
    /// Evens out the heights between its ends.
    fn smooth(&mut self) {
        let y: Vec<f64> = self.line.iter().map(|q| q.p[1]).collect();
        for (q, y) in self.line[1..].iter_mut().zip(y.windows(3)) {
            q.p[1] = y[1] / 2.0 + (y[0] + y[2]) / 4.0;
        }
    }
    /// Sets the directions between the given ones at its ends, and finds the smallest radius.
    fn direct(&mut self, first: P2, last: P2) {
        let (n, line) = (self.line.len() - 1, &mut self.line);
        (line[0].d, line[n].d) = (first, last);
        for i in 1..n {
            let (p, q) = (line[i - 1].p, line[i + 1].p);
            let l = or1(hyp(p, q));
            line[i].d = [(q[0] - p[0]) / l, (q[2] - p[2]) / l];
        }
        let cosine = |w: &[Bead]| w[1].d[0] * w[0].d[0] + w[1].d[1] * w[0].d[1];
        let sharpest = acos(line.windows(2).map(cosine).fold(1.0, f64::min).max(-1.0));
        if sharpest > 0.01 {
            self.tight = self.tight.min(self.len / n as f64 / sharpest);
        }
    }
    /// The part from s0 to s1, as points about 1.5 metres apart.
    pub fn part(&self, s0: f64, s1: f64) -> Vec<Bead> {
        let (n, m) = (self.line.len() - 1, ((s1 - s0) / 1.5).ceil().max(1.0));
        let bead = |i: usize| {
            let f = lerp(s0, s1, i as f64 / m) / self.len * n as f64;
            let k = (f as usize).min(n - 1);
            let b = Bead::mix(&self.line[k], &self.line[k + 1], f - k as f64);
            let l = or1((b.d[0] * b.d[0] + b.d[1] * b.d[1]).sqrt());
            Bead { d: [b.d[0] / l, b.d[1] / l], ..b }
        };
        (0..=m as usize).map(bead).collect()
    }
}
/// The spot k metres from p in direction d.
fn step(p: P2, d: P2, k: f64) -> P2 {
    [p[0] + d[0] * k, p[1] + d[1] * k]
}

/// A line on the plan while it is drawn; each part leaves out its last point.
struct Plan(Vec<P2>);
impl Plan {
    fn new() -> Self {
        Self(Vec::with_capacity(64))
    }
    fn line(&mut self, p: P2, q: P2, n: usize) {
        self.0.extend((0..n).map(|i| mix2(p, q, i as f64 / n as f64)));
    }
    fn bezier(&mut self, p: P2, c: P2, d: P2, q: P2, n: usize) {
        self.0.extend((0..n).map(|i| {
            let k = i as f64 / n as f64;
            let m = 1.0 - k;
            let (a, b, g, h) = (m * m * m, 3.0 * m * m * k, 3.0 * m * k * k, k * k * k);
            [0, 1].map(|j| a * p[j] + b * c[j] + g * d[j] + h * q[j])
        }));
    }
    /// Points at equal distances, laid on the ground; the ends stay as they are given.
    fn spaced(self, a: &Bead, b: &Bead, ground: &Surface) -> Curve {
        let (p, mut len) = (self.0, 0.0);
        let mut c = Vec::with_capacity(p.len());
        c.push(0.0);
        for w in p.windows(2) {
            len += dist2(w[1], w[0]);
            c.push(len);
        }
        let n = (len / SPACING).ceil().max(2.0) as usize;
        let mut line = Vec::with_capacity(n + 1);
        let mut j = 0;
        for i in 0..=n {
            let s = i as f64 / n as f64 * len;
            while j + 2 < c.len() && c[j + 1] < s {
                j += 1;
            }
            let [x, z] = mix2(p[j], p[j + 1], (s - c[j]) / or1(c[j + 1] - c[j]));
            let y = match i {
                0 => a.p[1],
                _ if i == n => b.p[1],
                _ => ground.at(x, z),
            };
            line.push(Bead { p: [x, y, z], d: [0.0; 2] });
        }
        let mut curve = Curve { line, len, tight: 99.0 };
        curve.smooth();
        curve.direct(a.d, b.d);
        curve
    }
}

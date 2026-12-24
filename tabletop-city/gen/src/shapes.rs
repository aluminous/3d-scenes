//! Larger parts of buildings and roads, made of the simple shapes of the builder.

use crate::prelude::*;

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
        let n = cross3(from_to(p[0], p[1]), from_to(p[0], p[2]));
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
            // the haze hides what is further away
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

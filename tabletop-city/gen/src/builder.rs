//! The geometry builder. Everything static is merged into one buffer for each square of the plan.

use std::collections::HashMap;

use crate::earcut::triangulate;
use crate::mat::*;
use crate::math::*;
use crate::path::Path;

/// One corner of a triangle, as the graphics card reads it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub nor: [i8; 4],
    /// facades: one unit is one bay by one floor; roads: metres
    pub uv: [f32; 2],
    /// texture layer, seed, kind of surface, flag
    pub mat: [u8; 4],
    /// tint and, for the paper look, tone
    pub col: [u8; 4],
}

/// Triangles that are drawn together.
#[derive(Clone, Debug, Default)]
pub struct Buf {
    pub v: Vec<Vertex>,
    pub idx: Vec<u32>,
    /// height that is added to all that is put in
    pub yo: f64,
    /// when each corner was built
    #[cfg(feature = "tools")]
    pub log: Vec<u64>,
}

impl Buf {
    /// Number of the next corner.
    pub fn n(&self) -> u32 {
        self.v.len() as u32
    }
    pub fn v(&mut self, p: P3, n: P3, uv: P2, m: &Mat) -> u32 {
        #[cfg(feature = "tools")]
        self.log.push(crate::probe::corner());
        let i = self.n();
        let nor = |v: f64| to_i32(v * 127.0) as i8;
        self.v.push(Vertex {
            pos: [p[0] as f32, (p[1] + self.yo) as f32, p[2] as f32],
            nor: [nor(n[0]), nor(n[1]), nor(n[2]), 0],
            uv: [uv[0] as f32, uv[1] as f32],
            mat: [m.layer, to_u8(m.seed), m.kind, m.flag],
            col: [to_u8(m.tint[0]), to_u8(m.tint[1]), to_u8(m.tint[2]), to_u8(m.tone)],
        });
        i
    }
    pub fn t(&mut self, a: u32, b: u32, c: u32) {
        self.idx.extend([a, b, c]);
    }
    /// Triangles from the first of n corners to all others, facing up for a polygon with positive area.
    pub fn fan(&mut self, i0: u32, n: usize) {
        for i in 1..n.saturating_sub(1) as u32 {
            self.t(i0, i0 + i + 1, i0 + i);
        }
    }
    pub fn is_empty(&self) -> bool {
        self.idx.is_empty()
    }
}

pub const UNIT_UV: [f64; 4] = [0.0, 0.0, 1.0, 1.0];
const UP: P3 = [0.0, 1.0, 0.0];

/// Builds shapes into the buffer of the square that `at` last went to.
#[derive(Clone, Debug)]
pub struct Builder {
    /// side of a square; 0 puts everything into one buffer
    pub size: f64,
    /// everything built from here on sits at this height
    pub yo: f64,
    /// squares in the order in which they were first used
    pub chunks: Vec<([i32; 2], Buf)>,
    at: HashMap<[i32; 2], usize>,
    cur: usize,
}

impl Builder {
    pub fn new(size: f64) -> Self {
        let mut b = Self { size, yo: 0.0, chunks: Vec::new(), at: HashMap::new(), cur: 0 };
        b.at(0.0, 0.0);
        b
    }
    pub fn level(&mut self, y: f64) -> &mut Self {
        self.yo = y;
        self.buf().yo = y;
        self
    }
    /// Goes to the square that holds this spot.
    pub fn at(&mut self, x: f64, z: f64) -> &mut Self {
        let k =
            if self.size > 0.0 { [to_i32((x / self.size).floor()), to_i32((z / self.size).floor())] } else { [0, 0] };
        self.cur = *self.at.entry(k).or_insert_with(|| {
            self.chunks.push((k, Buf::default()));
            self.chunks.len() - 1
        });
        let yo = self.yo;
        self.buf().yo = yo;
        self
    }
    /// The buffer in use, for shapes that have no function here.
    pub fn buf(&mut self) -> &mut Buf {
        &mut self.chunks[self.cur].1
    }
    /// All there is, for a builder without squares.
    pub fn into_buf(mut self) -> Buf {
        self.chunks.swap_remove(0).1
    }

    /// Four corners, counter-clockwise seen from outside.
    pub fn quad(&mut self, q: [P3; 4], m: &Mat) {
        self.quad_uv(q, m, UNIT_UV);
    }
    pub fn quad_uv(&mut self, q: [P3; 4], m: &Mat, uv: [f64; 4]) {
        let [a, b, c, d] = q;
        let (ux, uy, uz) = (c[0] - a[0], c[1] - a[1], c[2] - a[2]);
        let (vx, vy, vz) = (d[0] - b[0], d[1] - b[1], d[2] - b[2]);
        let n = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
        let l = or1(hypot3(n[0], n[1], n[2]));
        self.quad_n(q, m, uv, [n[0] / l, n[1] / l, n[2] / l]);
    }
    pub fn quad_n(&mut self, q: [P3; 4], m: &Mat, uv: [f64; 4], n: P3) {
        let b = self.buf();
        let i = b.v(q[0], n, [uv[0], uv[1]], m);
        b.v(q[1], n, [uv[2], uv[1]], m);
        b.v(q[2], n, [uv[2], uv[3]], m);
        b.v(q[3], n, [uv[0], uv[3]], m);
        b.t(i, i + 1, i + 2);
        b.t(i, i + 2, i + 3);
    }
    /// Vertical walls round a polygon, with whole numbers of bays and floors.
    pub fn walls(&mut self, p: &[P2], y0: f64, y1: f64, m: &Mat) {
        self.walls_facing(p, y0, y1, m, false);
    }
    /// The same seen from inside.
    pub fn walls_in(&mut self, p: &[P2], y0: f64, y1: f64, m: &Mat) {
        self.walls_facing(p, y0, y1, m, true);
    }
    fn walls_facing(&mut self, p: &[P2], y0: f64, y1: f64, m: &Mat, inward: bool) {
        if y1 - y0 < 0.02 {
            return;
        }
        let (tex, bw, nf) = storeys(m, y1 - y0);
        let n = p.len();
        for i in 0..n {
            let (mut a, mut b) = (p[i], p[(i + 1) % n]);
            let l = dist2(b, a);
            if l < 0.05 {
                continue;
            }
            if inward {
                std::mem::swap(&mut a, &mut b);
            }
            let nor = [(b[1] - a[1]) / l, 0.0, -(b[0] - a[0]) / l];
            let narrow = tex && l < bw * 0.55 && m.round == 0.0;
            let mm = if narrow { m.layer(layer::STONE) } else { *m };
            let nb = if !tex {
                l / bw
            } else if m.round != 0.0 {
                l / bw * m.round
            } else {
                round(l / bw).max(1.0)
            };
            let u0 = if m.round != 0.0 { i as f64 * nb } else { 0.0 };
            self.quad_n([up(b, y0), up(a, y0), up(a, y1), up(b, y1)], &mm, [u0, 0.0, u0 + nb, nf], nor);
        }
    }
    /// A flat top on a convex polygon.
    pub fn cap(&mut self, p: &[P2], y: f64, m: &Mat) {
        self.cap_scaled(p, y, m, 0.25);
    }
    /// The same with `s` texture units to the metre.
    pub fn cap_scaled(&mut self, p: &[P2], y: f64, m: &Mat, s: f64) {
        let i0 = self.flat(p, y, m, s, UP);
        self.buf().fan(i0, p.len());
    }
    /// A flat top on a polygon of any shape.
    pub fn cap_any(&mut self, p: &[P2], y: f64, m: &Mat, s: f64) {
        if p.len() < 5 {
            return self.cap_scaled(p, y, m, s);
        }
        let i0 = self.flat(p, y, m, s, UP);
        let b = self.buf();
        for f in triangulate(p) {
            let [q, r, t] = f.map(|i| p[i]);
            let facing = (r[0] - q[0]) * (t[1] - q[1]) - (r[1] - q[1]) * (t[0] - q[0]) < 0.0;
            let [i, j, k] = f.map(|i| i0 + i as u32);
            if facing {
                b.t(i, j, k);
            } else {
                b.t(i, k, j);
            }
        }
    }
    /// The underside of a convex polygon.
    pub fn under(&mut self, p: &[P2], y: f64, m: &Mat) {
        let i0 = self.flat(p, y, m, 0.25, [0.0, -1.0, 0.0]);
        let b = self.buf();
        for i in 1..p.len().saturating_sub(1) as u32 {
            b.t(i0, i0 + i, i0 + i + 1);
        }
    }
    fn flat(&mut self, p: &[P2], y: f64, m: &Mat, s: f64, n: P3) -> u32 {
        let b = self.buf();
        let i0 = b.n();
        for q in p {
            b.v([q[0], y, q[1]], n, [q[0] * s, q[1] * s], m);
        }
        i0
    }
    /// Walls and a top.
    pub fn prism(&mut self, p: &[P2], y0: f64, y1: f64, m: &Mat) {
        self.prism_top(p, y0, y1, m, m);
    }
    pub fn prism_top(&mut self, p: &[P2], y0: f64, y1: f64, m: &Mat, top: &Mat) {
        self.walls(p, y0, y1, m);
        self.cap(p, y1, top);
    }
    /// Flat ring between two polygons with the same number of corners, p outside.
    pub fn ring(&mut self, p: &[P2], q: &[P2], y: f64, m: &Mat) {
        let n = p.len();
        for i in 0..n {
            let j = (i + 1) % n;
            self.quad_n([up(p[j], y), up(p[i], y), up(q[i], y), up(q[j], y)], m, UNIT_UV, UP);
        }
    }
    /// A flat roof sunk behind a parapet; returns the outline inside the parapet.
    pub fn roof(&mut self, p: &[P2], y: f64, wall: &Mat, roof: &Mat) -> Vec<P2> {
        self.roof_with(p, y, wall, roof, 1.3, 0.7)
    }
    /// The same with a parapet of height h and thickness t.
    pub fn roof_with(&mut self, p: &[P2], y: f64, wall: &Mat, roof: &Mat, h: f64, t: f64) -> Vec<P2> {
        let q = inset(p, t);
        let w = wall.layer(layer::STONE);
        if q.len() != p.len() {
            self.cap(p, y, roof);
            return p.to_vec();
        }
        self.walls(p, y, y + h, &w);
        self.ring(p, &q, y + h, &w.tone(250.0));
        self.walls_in(&q, y, y + h, &w);
        self.cap(&q, y + 0.05, roof);
        q
    }
    /// Walls between two rings with the same number of corners.
    pub fn loft(&mut self, p: &[P2], q: &[P2], y0: f64, y1: f64, m: &Mat) {
        let (_, bw, nf) = storeys(m, y1 - y0);
        let n = p.len();
        for i in 0..n {
            let (a, b, c, d) = (p[i], p[(i + 1) % n], q[(i + 1) % n], q[i]);
            let l = dist2(b, a).max(dist2(c, d));
            if l < 0.05 {
                continue;
            }
            let uv = [0.0, m.v0, round(l / bw).max(1.0), m.v0 + nf];
            self.quad_uv([up(b, y0), up(a, y0), up(d, y1), up(c, y1)], m, uv);
        }
    }
    /// An upright box: centre, direction, length, depth, from y0 to y1.
    #[allow(clippy::too_many_arguments)]
    pub fn cuboid(&mut self, c: P2, u: P2, w: f64, d: f64, y0: f64, y1: f64, m: &Mat) {
        self.prism(&rect_poly(c, u, w, d), y0, y1, m);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn cuboid_top(&mut self, c: P2, u: P2, w: f64, d: f64, y0: f64, y1: f64, m: &Mat, top: &Mat) {
        self.prism_top(&rect_poly(c, u, w, d), y0, y1, m, top);
    }
    /// A square bar between two points.
    pub fn beam(&mut self, a: P3, b: P3, t: f64, m: &Mat) {
        self.beam2(a, b, t, t, m);
    }
    /// A bar of thickness t across and t2 up.
    pub fn beam2(&mut self, a: P3, b: P3, t: f64, t2: f64, m: &Mat) {
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let l = hypot3(d[0], d[1], d[2]);
        if l < 1e-3 {
            return;
        }
        let d = d.map(|v| v / l);
        let s = if d[1].abs() > 0.95 { [1.0, 0.0, 0.0] } else { [-d[2], 0.0, d[0]] };
        let sl = hypot3(s[0], s[1], s[2]);
        let s = s.map(|v| v / sl);
        let u = [s[1] * d[2] - s[2] * d[1], s[2] * d[0] - s[0] * d[2], s[0] * d[1] - s[1] * d[0]];
        let c = |p: P3, k: P2| -> P3 { std::array::from_fn(|i| p[i] + s[i] * k[0] * t / 2.0 + u[i] * k[1] * t2 / 2.0) };
        const K: [P2; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
        for i in 0..4 {
            let (p, q) = (K[i], K[(i + 1) % 4]);
            let n = std::array::from_fn(|i| s[i] * (p[0] + q[0]) / 2.0 + u[i] * (p[1] + q[1]) / 2.0);
            self.quad_n([c(a, q), c(a, p), c(b, p), c(b, q)], m, [0.0, 0.0, 1.0, l / 4.0], n);
        }
    }
    /// A surface of revolution from [radius, y] pairs, n steps round.
    pub fn lathe(&mut self, c: P2, prof: &[P2], n: usize, m: &Mat) {
        self.lathe_with(c, prof, n, m, 1.0, 1.0, 0.0);
    }
    /// The same, stretched along x and z and turned.
    #[allow(clippy::too_many_arguments)]
    pub fn lathe_with(&mut self, c: P2, prof: &[P2], n: usize, m: &Mat, sx: f64, sz: f64, rot: f64) {
        let b = self.buf();
        let (i0, k) = (b.n(), prof.len());
        for j in 0..k {
            let (p0, p1) = (prof[j.saturating_sub(1)], prof[(j + 1).min(k - 1)]);
            let (nr, ny) = (p1[1] - p0[1], -(p1[0] - p0[0]));
            let l = or1(hypot(nr, ny));
            let (nr, ny) = (nr / l, ny / l);
            for i in 0..=n {
                let a = rot + i as f64 / n as f64 * TAU;
                let (co, si) = (cos(a), sin(a));
                let q = [nr * co / sx, ny, nr * si / sz];
                let nl = or1(hypot3(q[0], q[1], q[2]));
                b.v(
                    [c[0] + co * prof[j][0] * sx, prof[j][1], c[1] + si * prof[j][0] * sz],
                    q.map(|v| v / nl),
                    [i as f64 * m.ur, prof[j][1] / 4.0],
                    m,
                );
            }
        }
        let w = n as u32 + 1;
        for j in 0..k.saturating_sub(1) as u32 {
            for i in 0..n as u32 {
                let a = i0 + j * w + i;
                b.t(a, a + w, a + 1);
                b.t(a + 1, a + w, a + w + 1);
            }
        }
    }
    /// Sweeps a closed cross-section of [side, up] pairs along a path.
    pub fn sweep(&mut self, path: &Path, prof: &[P2], m: &Mat) {
        self.sweep_part(path, prof, m, 0, path.p.len() - 1);
    }
    pub fn sweep_part(&mut self, path: &Path, prof: &[P2], m: &Mat, from: usize, to: usize) {
        let b = self.buf();
        for k in 0..prof.len() {
            let (p, q) = (prof[k], prof[(k + 1) % prof.len()]);
            let (du, dv) = (q[0] - p[0], q[1] - p[1]);
            let l = hypot(du, dv);
            let (ns, ny) = (dv / l, -du / l);
            let i0 = b.n();
            for i in from..=to {
                let (c, s) = (path.p[i], path.side(i));
                for (e, u) in [(p, 0.0), (q, l / 4.0)] {
                    b.v(
                        [c[0] + s[0] * e[0], c[1] + e[1], c[2] + s[1] * e[0]],
                        [s[0] * ns, ny, s[1] * ns],
                        [u, path.s[i] / 4.0],
                        m,
                    );
                }
            }
            for i in 0..to.saturating_sub(from) as u32 {
                let q = i0 + i * 2;
                b.t(q, q + 2, q + 1);
                b.t(q + 1, q + 2, q + 3);
            }
        }
    }
    /// A flat ribbon along a path with texture coordinates in metres, for roads, rails and paths.
    pub fn ribbon(&mut self, path: &Path, w: f64, dy: f64, m: &Mat) {
        self.ribbon_part(path, w, dy, m, 0.0, 0, path.p.len() - 1);
    }
    /// The same, `off` metres beside the path, between two of its points.
    #[allow(clippy::too_many_arguments)]
    pub fn ribbon_part(&mut self, path: &Path, w: f64, dy: f64, m: &Mat, off: f64, from: usize, to: usize) {
        let b = self.buf();
        let i0 = b.n();
        for i in from..=to {
            let (a, c) = path.around(i);
            let (x, z) = (c[0] - a[0], c[2] - a[2]);
            let l = or1(hypot(x, z));
            let (sx, sz, p) = (-z / l, x / l, path.p[i]);
            let (mut ny, mut nl) = (1.0, 0.0);
            if path.graded {
                let g = (c[1] - a[1]) / l;
                ny = 1.0 / hypot(1.0, g);
                nl = -g * ny;
            }
            for s in [-1.0, 1.0] {
                let d = off + s * w / 2.0;
                b.v(
                    [p[0] + sx * d, p[1] + dy, p[2] + sz * d],
                    [nl * x / l, ny, nl * z / l],
                    [s * w / 2.0, path.s[i]],
                    m,
                );
            }
        }
        for i in 0..to.saturating_sub(from) as u32 {
            let q = i0 + i * 2;
            b.t(q, q + 1, q + 2);
            b.t(q + 1, q + 3, q + 2);
        }
    }
}

/// A shape on its own, round the origin.
pub fn single(build: impl FnOnce(&mut Builder)) -> Buf {
    let mut b = Builder::new(0.0);
    build(&mut b);
    b.into_buf()
}
/// A point of the plan at a height.
pub fn up(p: P2, y: f64) -> P3 {
    [p[0], y, p[1]]
}
/// Whether a material has a facade texture, how wide its bays are, and how many floors fit.
fn storeys(m: &Mat, h: f64) -> (bool, f64, f64) {
    match (BAY.get(m.layer as usize), FLOOR.get(m.layer as usize)) {
        (Some(&bay), Some(&floor)) => (true, bay, round(h / floor).max(1.0)),
        _ => (false, 4.0, h / 4.0),
    }
}

impl Path {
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

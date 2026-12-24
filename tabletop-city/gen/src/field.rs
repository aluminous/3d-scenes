//! Shorelines, height fields and noise.

use crate::math::*;
use crate::path::Path;

/// A square raster of numbers, read with bilinear filtering.
#[derive(Clone, Debug, Default)]
pub struct Field {
    pub x0: f64,
    pub z0: f64,
    pub cell: f64,
    pub nx: usize,
    pub nz: usize,
    pub a: Vec<f32>,
}

/// Where a raster lies: its first corner, the side of a cell, and how many numbers there are along x and z.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub x0: f64,
    pub z0: f64,
    pub cell: f64,
    pub nx: usize,
    pub nz: usize,
}

impl Field {
    pub fn new(Frame { x0, z0, cell, nx, nz }: Frame, fill: f64) -> Self {
        Self { x0, z0, cell, nx, nz, a: vec![fill as f32; nx * nz] }
    }
    pub fn at(&self, x: f64, z: f64) -> f64 {
        let n = self.nx;
        let mut u = clamp((x - self.x0) / self.cell, 0.0, n as f64 - 1.001);
        let mut v = clamp((z - self.z0) / self.cell, 0.0, self.nz as f64 - 1.001);
        let (i, j) = (u as usize, v as usize);
        let k = j * n + i;
        u -= i as f64;
        v -= j as f64;
        let a = |k: usize| self.a[k] as f64;
        (a(k) * (1.0 - u) + a(k + 1) * u) * (1.0 - v) + (a(k + n) * (1.0 - u) + a(k + n + 1) * u) * v
    }
    /// The nearest number, without filtering.
    pub fn near(&self, x: f64, z: f64) -> f64 {
        let i = clamp(round((x - self.x0) / self.cell), 0.0, self.nx as f64 - 1.0) as usize;
        let j = clamp(round((z - self.z0) / self.cell), 0.0, self.nz as f64 - 1.0) as usize;
        self.a[j * self.nx + i] as f64
    }
    /// Where number k of the raster lies.
    pub fn spot(&self, k: usize) -> P2 {
        [self.x0 + (k % self.nx) as f64 * self.cell, self.z0 + (k / self.nx) as f64 * self.cell]
    }
    /// Direction in which the numbers rise.
    pub fn grad(&self, x: f64, z: f64) -> P2 {
        let e = self.cell * 0.8;
        let gx = self.at(x + e, z) - self.at(x - e, z);
        let gz = self.at(x, z + e) - self.at(x, z - e);
        let l = or1(hypot(gx, gz));
        [gx / l, gz / l]
    }
    /// Lowers every number near the line a→b to its distance from that line; `hit` hears of every number it lowered.
    pub fn stamp(&mut self, a: P2, b: P2, reach: f64, mut hit: impl FnMut(usize)) {
        let (cell, nx) = (self.cell, self.nx);
        let lo = |p: f64, q: f64, o: f64| ((p.min(q) - reach - o) / cell).ceil().max(0.0) as i32;
        let hi = |p: f64, q: f64, o: f64, n: usize| ((p.max(q) + reach - o) / cell).floor().min(n as f64 - 1.0) as i32;
        let (i0, i1) = (lo(a[0], b[0], self.x0), hi(a[0], b[0], self.x0, nx));
        let (j0, j1) = (lo(a[1], b[1], self.z0), hi(a[1], b[1], self.z0, self.nz));
        let (ex, ez) = (b[0] - a[0], b[1] - a[1]);
        let l = or1(ex * ex + ez * ez);
        for j in j0..=j1 {
            let z = self.z0 + j as f64 * cell - a[1];
            for i in i0..=i1 {
                let x = self.x0 + i as f64 * cell - a[0];
                let t = clamp((x * ex + z * ez) / l, 0.0, 1.0);
                let d = hypot(x - ex * t, z - ez * t);
                let k = j as usize * nx + i as usize;
                if d < self.a[k] as f64 {
                    self.a[k] = d as f32;
                    hit(k);
                }
            }
        }
    }
}

fn gdot(xi: f64, yi: f64, x: f64, y: f64) -> f64 {
    let a = hash2(xi, yi) * TAU;
    cos(a) * x + sin(a) * y
}
/// Gradient noise from about -1 to 1.
pub fn pnoise(x: f64, y: f64) -> f64 {
    let (xi, yi) = (x.floor(), y.floor());
    let (u, v) = (x - xi, y - yi);
    let ease = |t: f64| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (a, b) = (ease(u), ease(v));
    1.5 * lerp(
        lerp(gdot(xi, yi, u, v), gdot(xi + 1.0, yi, u - 1.0, v), a),
        lerp(gdot(xi, yi + 1.0, u, v - 1.0), gdot(xi + 1.0, yi + 1.0, u - 1.0, v - 1.0), a),
        b,
    )
}
/// Soft hills: n layers of noise, 4 as a rule.
pub fn rolling(mut x: f64, mut y: f64, n: usize) -> f64 {
    let (mut s, mut w) = (0.0, 0.5);
    for _ in 0..n {
        s += w * pnoise(x, y);
        x = x * 2.03 + 17.1;
        y = y * 2.03 - 9.7;
        w *= 0.5;
    }
    s
}
/// Mountains with sharp crests: n layers, 5 as a rule.
pub fn ridged(mut x: f64, mut y: f64, n: usize) -> f64 {
    let (mut s, mut w, mut p) = (0.0, 0.5, 1.0);
    for _ in 0..n {
        let r = 1.0 - pnoise(x, y).abs();
        let q = r * r * p;
        s += w * q;
        p = clamp(q * 1.6, 0.0, 1.0);
        x = x * 2.07 + 5.3;
        y = y * 2.07 + 31.7;
        w *= 0.5;
    }
    s
}

pub fn flat3(p: &[P2]) -> Vec<P3> {
    p.iter().map(|q| [q[0], 0.0, q[1]]).collect()
}
/// A smooth, evenly spaced line through points of the plan.
pub fn curve2(p: &[P2], closed: bool, step: f64) -> Path {
    Path::smooth(&flat3(p), closed, step)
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

/// What a stretch of shore is like. A raster holds these as numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coast {
    /// a quay or a meadow
    Low,
    Beach,
    Cliff,
}
impl Coast {
    pub fn from_number(v: f64) -> Self {
        match v {
            0.0 => Self::Low,
            1.0 => Self::Beach,
            _ => Self::Cliff,
        }
    }
    /// A beach, or low ground where there is none.
    pub fn beach_if(sandy: bool) -> Self {
        if sandy {
            Self::Beach
        } else {
            Self::Low
        }
    }
}

/// An outline of land, before it is smoothed.
pub struct Loop {
    pub pts: Vec<P2>,
    /// what the shore is like at a point: x, z, share of the way round
    pub kind: Box<dyn Fn(f64, f64, f64) -> Coast>,
    pub step: f64,
    /// a place draws the walls of this one itself
    pub own: bool,
}
impl Loop {
    pub fn new(pts: Vec<P2>, kind: impl Fn(f64, f64, f64) -> Coast + 'static) -> Self {
        Self { pts, kind: Box::new(kind), step: 16.0, own: false }
    }
}

/// A shoreline: evenly spaced points with normals that point inland.
#[derive(Clone, Debug, Default)]
pub struct Shore {
    pub path: Path,
    pub n: usize,
    pub p: Vec<P2>,
    pub nor: Vec<P2>,
    pub kind: Vec<Coast>,
    pub own: bool,
    /// 1 where a quay is built from this point on
    pub quay: Vec<u8>,
}
impl Shore {
    fn wrap(&self, i: i32) -> usize {
        i.rem_euclid(self.n as i32) as usize
    }
    /// The spot d metres inland of point i, which may count on past the end.
    pub fn at(&self, i: i32, d: f64) -> P2 {
        let q = self.wrap(i);
        [self.p[q][0] + self.nor[q][0] * d, self.p[q][1] + self.nor[q][1] * d]
    }
    pub fn normal(&self, i: i32) -> P2 {
        self.nor[self.wrap(i)]
    }
}

/// Smooths the outlines. Gives the distance to the nearest shore (positive on land), the kind of the nearest shore,
/// and the shorelines.
pub fn make_shore(loops: &[Loop], frame: Frame) -> (Field, Field, Vec<Shore>) {
    const REACH: f64 = 330.0;
    let (mut d, mut t) = (Field::new(frame, REACH), Field::new(frame, 0.0));
    let mut shores: Vec<Shore> = Vec::new();
    for l in loops {
        let path = curve2(&l.pts, true, l.step);
        let n = path.p.len() - 1;
        let p: Vec<P2> = path.p[..n].iter().map(|q| [q[0], q[2]]).collect();
        let mut s = Shore { path, n, own: l.own, ..Default::default() };
        for i in 0..n {
            let (a, b) = (p[(i + n - 1) % n], p[(i + 1) % n]);
            let e = or1(dist2(b, a));
            s.nor.push([-(b[1] - a[1]) / e, (b[0] - a[0]) / e]);
            s.kind.push((l.kind)(p[i][0], p[i][1], i as f64 / n as f64));
        }
        if poly_area(&p) < 0.0 {
            s.turn();
        }
        for i in 0..n {
            d.stamp(p[i], p[(i + 1) % n], REACH, |k| t.a[k] = s.kind[i] as u8 as f32);
        }
        s.p = p;
        shores.push(s);
    }
    // the sign: along every row, land and water take turns where a shoreline is crossed
    for j in 0..d.nz {
        let z = d.z0 + j as f64 * d.cell + 0.013;
        let mut xs = Vec::new();
        for s in &shores {
            for i in 0..s.n {
                let (a, b) = (s.p[i], s.p[(i + 1) % s.n]);
                if (a[1] > z) != (b[1] > z) {
                    xs.push(a[0] + (z - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
                }
            }
        }
        xs.sort_by(f64::total_cmp);
        let mut k = 0;
        for i in 0..d.nx {
            let x = d.x0 + i as f64 * d.cell;
            while k < xs.len() && xs[k] < x {
                k += 1;
            }
            if k & 1 == 0 {
                d.a[j * d.nx + i] *= -1.0;
            }
        }
    }
    for s in &mut shores {
        let mut v = 0.0;
        for i in (0..s.n as i32).step_by(3) {
            let p = s.at(i, 24.0);
            if p[0] > d.x0 && p[1] > d.z0 && p[0] < -d.x0 && p[1] < d.z0 + d.cell * d.nz as f64 {
                v += sign(d.at(p[0], p[1]));
            }
        }
        if v < 0.0 {
            s.turn();
        }
    }
    (d, t, shores)
}
impl Shore {
    fn turn(&mut self) {
        for n in &mut self.nor {
            *n = [-n[0], -n[1]];
        }
    }
}

/// Cuts a convex block back until all of it lies at least `l` metres inland; empty if hardly anything is left.
pub fn cut_to_shore(p: Vec<P2>, d: &Field, l: f64) -> Vec<P2> {
    let mut p = p;
    for _ in 0..7 {
        if p.len() < 3 {
            break;
        }
        let (mut worst, mut w) = (l - 0.8, None);
        let n = p.len();
        for i in 0..n {
            for t in [0.0, 0.2, 0.4, 0.6, 0.8] {
                let q = mix2(p[i], p[(i + 1) % n], t);
                let e = d.at(q[0], q[1]);
                if e < worst {
                    worst = e;
                    w = Some(q);
                }
            }
        }
        let Some(w) = w else { break };
        let g = d.grad(w[0], w[1]);
        let c = [w[0] + g[0] * (l - worst), w[1] + g[1] * (l - worst)];
        let (h, e) = (d.grad(c[0], c[1]), l - d.at(c[0], c[1]));
        p = tidy(&clip_half(&p, [c[0] + h[0] * e, c[1] + h[1] * e], [-h[0], -h[1]]), 0.6);
    }
    if p.len() > 2 && poly_area(&p) > 30.0 {
        p
    } else {
        Vec::new()
    }
}
/// Where the segment a→b crosses distance `l` from the shore, as a share of its length.
pub fn shore_cross(a: P2, b: P2, d: &Field, l: f64) -> f64 {
    let (mut lo, mut hi) = (0.0, 1.0);
    let s = d.at(a[0], a[1]) > l;
    for _ in 0..18 {
        let m = (lo + hi) / 2.0;
        let q = mix2(a, b, m);
        if (d.at(q[0], q[1]) > l) == s {
            lo = m;
        } else {
            hi = m;
        }
    }
    (lo + hi) / 2.0
}

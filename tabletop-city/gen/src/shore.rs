//! Shorelines, and the distance to them.

use crate::field::*;
use crate::math::*;
use crate::path::*;
use crate::place::Ctx;
use crate::plan::*;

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
    /// A smooth line through the points of an outline.
    fn along(l: &Loop) -> Self {
        let path = curve2(&l.pts, true, l.step);
        let n = path.p.len() - 1;
        let p: Vec<P2> = path.p[..n].iter().map(|q| [q[0], q[2]]).collect();
        let normal = |i: usize| {
            let (a, b) = (p[(i + n - 1) % n], p[(i + 1) % n]);
            let e = or1(dist2(b, a));
            [-(b[1] - a[1]) / e, (b[0] - a[0]) / e]
        };
        let kind = |i: usize| (l.kind)(p[i][0], p[i][1], i as f64 / n as f64);
        let (nor, kind) = ((0..n).map(normal).collect(), (0..n).map(kind).collect());
        let mut shore = Self { path, n, nor, kind, own: l.own, quay: Vec::new(), p };
        if poly_area(&shore.p) < 0.0 {
            shore.turn();
        }
        shore
    }
    /// Turns the normals to the land, where the distance from the shore is positive.
    fn face_land(&mut self, d: &Field) {
        let inland = (0..self.n as i32).step_by(3).map(|i| self.at(i, 24.0));
        let votes = inland.filter(|p| d.holds(p[0], p[1], 0.0)).fold(0.0, |v, p| v + sign(d.at(p[0], p[1])));
        if votes < 0.0 {
            self.turn();
        }
    }
    fn turn(&mut self) {
        for n in &mut self.nor {
            *n = [-n[0], -n[1]];
        }
    }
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
    // the distance is not measured any further
    const REACH: f64 = 330.0;
    let (mut d, mut t) = (Field::new(frame, REACH), Field::new(frame, 0.0));
    let mut shores: Vec<Shore> = loops.iter().map(Shore::along).collect();
    for s in &shores {
        for i in 0..s.n {
            d.stamp(s.p[i], s.p[(i + 1) % s.n], REACH, |k| t.a[k] = s.kind[i] as u8 as f32);
        }
    }
    mark_water(&mut d, &shores);
    for s in &mut shores {
        s.face_land(&d);
    }
    (d, t, shores)
}
/// Turns the distance negative on water: along every row, land and water take turns where a shoreline is crossed.
fn mark_water(d: &mut Field, shores: &[Shore]) {
    let Field { x0, z0, cell, nx, nz, .. } = *d;
    let mut crossed: Vec<Vec<f64>> = vec![Vec::new(); nz];
    for s in shores {
        for i in 0..s.n {
            let (a, b) = (s.p[i], s.p[(i + 1) % s.n]);
            let row = |z: f64| (z - z0) / cell;
            let first = (row(a[1].min(b[1])).floor() - 1.0).max(0.0) as usize;
            let last = (row(a[1].max(b[1])).ceil() + 1.0).max(0.0) as usize;
            for (j, xs) in crossed.iter_mut().enumerate().take(last + 1).skip(first) {
                // a little beside the row, so that it does not run through a point of the shore
                let z = z0 + j as f64 * cell + 0.013;
                if (a[1] > z) != (b[1] > z) {
                    xs.push(a[0] + (z - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
                }
            }
        }
    }
    for (row, xs) in d.a.chunks_mut(nx).zip(&mut crossed) {
        xs.sort_by(f64::total_cmp);
        let mut k = 0;
        for (i, v) in row.iter_mut().enumerate() {
            let x = x0 + i as f64 * cell;
            while k < xs.len() && xs[k] < x {
                k += 1;
            }
            if k % 2 == 0 {
                *v = -*v;
            }
        }
    }
}

/// Cuts a convex block back until all of it lies at least `l` metres inland; empty if hardly anything is left.
pub fn cut_to_shore(mut p: Vec<P2>, d: &Field, l: f64) -> Vec<P2> {
    for _ in 0..7 {
        if p.len() < 3 {
            break;
        }
        // the spot of its outline that lies furthest out
        let (mut worst, mut w) = (l - 0.8, None);
        for i in 0..p.len() {
            for t in [0.0, 0.2, 0.4, 0.6, 0.8] {
                let q = mix2(p[i], p[(i + 1) % p.len()], t);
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
/// Where the line a→b crosses distance `l` from the shore, as a share of its length.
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

/// The point of all shorelines closest to a spot: its distance, the number of the shore and of the point.
#[derive(Clone, Copy, Debug)]
pub struct Landing {
    pub q: f64,
    pub s: usize,
    pub i: i32,
}
pub fn near_shore(cx: &Ctx, x: f64, z: f64) -> Option<Landing> {
    let mut best: Option<Landing> = None;
    for (s, shore) in cx.shores.iter().enumerate() {
        for (i, p) in shore.p.iter().enumerate() {
            let q = dist2(*p, [x, z]);
            if best.is_none_or(|b| q < b.q) {
                best = Some(Landing { q, s, i: i as i32 });
            }
        }
    }
    best
}

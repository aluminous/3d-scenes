//! The lines that people walk along, packed so that a spot on them is found quickly.

use super::obstacles::Obstacle;
use super::{narrow, wide};
use crate::prelude::*;
use crate::walks::cells::Bounds;
use crate::walks::{WayLine, Ways};

/// There are never more groups of people than this.
const MOST: f64 = 26000.0;

#[derive(Clone, Copy, Debug)]
struct Corner {
    p: [f32; 3],
    /// how far along the line it lies
    s: f32,
    /// the direction in which the line widens
    m: [f32; 2],
}
/// A spot on a line, and the direction of the line there.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub p: [f32; 3],
    pub h: [f32; 2],
}

#[derive(Clone, Debug)]
pub struct Line {
    corners: Vec<Corner>,
    pub kind: WalkKind,
    pub closed: bool,
    pub len: f32,
    /// half its width
    pub half: f32,
    /// a ball round all of it
    pub middle: [f32; 3],
    pub radius: f32,
    /// what stands in the way, from its start on
    pub things: Vec<Obstacle>,
    /// how many groups of people it should have, and the numbers of those that it has
    pub wish: f32,
    pub people: Vec<usize>,
    /// it is near the camera; elsewhere people stand still
    pub live: bool,
    /// seconds that have passed since its people moved
    pub due: f32,
}

impl Line {
    pub fn new(way: &WayLine) -> Self {
        let corner = |((&p, &s), &m)| Corner { p: narrow(p), s: s as f32, m: narrow(m) };
        let Bounds { lo, hi } = Bounds::of(way.p.iter().map(|p| [p[0], p[2]]));
        Self {
            corners: way.p.iter().zip(&way.s).zip(&way.m).map(corner).collect(),
            kind: way.kind,
            closed: way.closed,
            len: way.len as f32,
            half: way.w as f32,
            middle: narrow([(lo[0] + hi[0]) / 2.0, way.p[0][1], (lo[1] + hi[1]) / 2.0]),
            radius: (hypot(hi[0] - lo[0], hi[1] - lo[1]) / 2.0 + 3.0) as f32,
            things: Vec::new(),
            wish: 0.0,
            people: Vec::new(),
            live: false,
            due: 0.0,
        }
    }
    /// The spot `d` metres from its start and `lat` metres to the right. `piece` is the piece of the line where the
    /// search begins; it ends up as the one where the spot lies.
    pub fn spot(&self, d: f64, lat: f64, piece: &mut usize) -> Spot {
        let c = &self.corners;
        let last = c.len() - 2;
        let mut i = (*piece).min(last);
        while i > 0 && d < c[i].s as f64 {
            i -= 1;
        }
        while i < last && d > c[i + 1].s as f64 {
            i += 1;
        }
        *piece = i;
        let (a, b, from) = (&c[i], &c[i + 1], c[i].s as f64);
        let l = or1(b.s as f64 - from);
        let f = clamp((d - from) / l, 0.0, 1.0);
        let (p, q, m, n) = (wide(a.p), wide(b.p), wide(a.m), wide(b.m));
        let x = lerp(p[0], q[0], f) + lat * lerp(m[0], n[0], f);
        let z = lerp(p[2], q[2], f) + lat * lerp(m[1], n[1], f);
        Spot { p: narrow([x, lerp(p[1], q[1], f), z]), h: narrow([(q[0] - p[0]) / l, (q[2] - p[2]) / l]) }
    }
    /// A closed line begins again at its end.
    pub fn wrap(&self, s: f32) -> f32 {
        if !self.closed {
            s
        } else if s >= self.len {
            s - self.len
        } else if s < 0.0 {
            s + self.len
        } else {
            s
        }
    }
}

/// How many groups of people walk on each metre of a line.
fn busy(way: &WayLine, cx: &Ctx) -> f64 {
    let n = round(way.len / 40.0).max(1.0);
    let mut dens = 0.0;
    for i in 0..n as usize {
        let q = way.p[((i as f64 + 0.5) / n * (way.p.len() - 1) as f64).floor() as usize];
        dens += cx.dens(q[0], q[2]) / n;
    }
    let q = way.p[way.p.len() / 2];
    let far = lerp(1.0, 0.4, smooth(850.0, 1650.0, radius(q[0], q[2])));
    far * match way.kind {
        WalkKind::Block => 0.024 + 0.4 * pow(dens, 1.25),
        WalkKind::Lane => 0.085,
        WalkKind::Quay => 0.05 + 0.075 * way.w * (0.3 + dens),
        WalkKind::Park => 0.07 + 0.06 * dens,
        WalkKind::Plaza => 0.2,
        WalkKind::Deck => 0.07,
        WalkKind::Link => 0.03,
    }
}
/// Decides how many groups of people each line should have. Returns where they start: the number of a line for each.
pub fn populate(lines: &mut [Line], ways: &Ways, cx: &Ctx, share: f64) -> Vec<usize> {
    let many: Vec<f64> = ways.w.iter().map(|way| busy(way, cx) * way.len).collect();
    let cut = (MOST / many.iter().sum::<f64>()).min(1.0) * share;
    let (mut owed, mut starts) = (0.0, Vec::new());
    for (i, (line, many)) in lines.iter_mut().zip(many).enumerate() {
        let wish = many * cut;
        line.wish = wish as f32;
        // room for more, so that the list hardly ever has to grow later on
        line.people.reserve(wish as usize * 2 + 8);
        owed += wish;
        let n = owed.floor();
        owed -= n;
        starts.extend(std::iter::repeat_n(i, n as usize));
    }
    starts
}

//! The expressway and the railway among the streets.
//!
//! Both are planned before the streets have their heights. Here they rise wherever a street could not pass below them,
//! on gentle slopes; their course on the plan stays as it is. Streets that still run into them are closed.

use std::collections::HashMap;

use crate::prelude::*;
use crate::streets::grid_lines;

/// Room that streets need below a line.
const HEADROOM: f64 = 3.8;

/// The space that a line takes.
#[derive(Clone, Copy)]
struct Shape {
    /// half its width
    w: f64,
    /// how far its deck reaches down, and how far up the traffic on it
    under: f64,
    over: f64,
    /// how steeply it may rise
    slope: f64,
}
impl Shape {
    fn of(way: Way, facts: &Facts) -> Self {
        match way {
            Way::Track => Self { w: 5.6, under: if facts.arches { 4.6 } else { 2.2 }, over: 10.8, slope: 0.028 },
            Way::Road => Self { w: 13.0, under: 2.8, over: 11.4, slope: 0.04 },
        }
    }
}

/// A line as the streets around it see it.
pub struct Low {
    shape: Shape,
    path: Line,
    shelf: NearLine,
    /// a street cannot run along below it, because it stands on stone arches
    solid: bool,
}
impl Ctx {
    /// Whether a road of half width w that runs along u at height y collides with one of the lines, or with ground that
    /// is taken.
    pub fn clash(&self, x: f64, y: f64, z: f64, w: f64, u: P2) -> bool {
        self.place.no_street(x, z, w) || self.low.iter().any(|l| l.hit([x, y, z], w, u))
    }
}
impl Low {
    fn hit(&self, [x, y, z]: P3, w: f64, u: P2) -> bool {
        let Some((d, h, i)) = self.shelf.at(x, z) else { return false };
        let s = &self.shape;
        if d > s.w + w - 0.5 {
            return false;
        }
        if y > h - s.under - HEADROOM + 0.4 && y < h + s.over {
            return true;
        }
        let (a, b) = (self.path.p[i - 1], self.path.p[i]);
        let t = unit([a[0], a[2]], [b[0], b[2]]);
        self.solid && y < h && (t[0] * u[0] + t[1] * u[1]).abs() > 0.72
    }
}

/// Points of streets and lines, by squares of the plan.
#[derive(Default)]
struct Spots(HashMap<[i32; 2], Vec<Spot>>);
struct Spot {
    p: P3,
    w: f64,
    /// it belongs to a line that was lifted before
    line: bool,
}
impl Spots {
    fn square(v: f64) -> i32 {
        (v / 32.0).floor() as i32
    }
    fn add(&mut self, p: P3, w: f64, line: bool) {
        self.0.entry([Self::square(p[0]), Self::square(p[2])]).or_default().push(Spot { p, w, line });
    }
    /// All spots within 34 m, and some more.
    fn near(&self, p: P3) -> impl Iterator<Item = &Spot> {
        let range = |v: f64| Self::square(v - 34.0)..=Self::square(v + 34.0);
        let (us, vs) = (range(p[0]), range(p[2]));
        us.flat_map(move |u| vs.clone().map(move |v| [u, v])).filter_map(|k| self.0.get(&k)).flatten()
    }
    /// Points on all streets, 4 m apart.
    fn of_streets(cx: &Ctx) -> Self {
        let mut spots = Self::default();
        for g in &cx.grids {
            for hop in grid_lines(g).into_iter().flatten().filter(|h| h.open(g)) {
                let nodes = hop.nodes(g);
                let ([a, b], [ha, hb]) = (nodes.map(|k| g.p[k]), nodes.map(|k| g.h[k] as f64));
                let (l, [ta, tb]) = (dist2(b, a), hop.across(g));
                let mut d = 0.0;
                while d <= l {
                    let p = mix2(a, b, d / l);
                    if g.plan.no_shore || cx.d.at(p[0], p[1]) > 24.0 {
                        let t = clamp((d - ta) / (l - ta - tb).max(1.0), 0.0, 1.0);
                        spots.add(up(p, lerp(ha, hb, t)), hop.half(g), false);
                    }
                    d += 4.0;
                }
            }
        }
        spots
    }
}

/// Raises the lines above the streets, the railway first, and notes where they still run too low.
pub fn lift_lines(cx: &mut Ctx) {
    step!("liftLines");
    let mut spots = Spots::of_streets(cx);
    for way in [Way::Track, Way::Road] {
        let shape = Shape::of(way, &cx.facts);
        let line = match way {
            Way::Track => &mut cx.track,
            Way::Road => &mut cx.road,
        };
        let Some(line) = line else { continue };
        if let Some(rise) = rise(line, shape, &spots) {
            let path = Rc::make_mut(line);
            for (p, r) in path.p.iter_mut().zip(&rise) {
                p[1] += r;
            }
            if let (true, Some(first)) = (path.closed, path.p.first().copied()) {
                path.p[rise.len()] = first;
            }
        }
        points(line).iter().for_each(|p| spots.add(*p, shape.w, true));
        let solid = cx.facts.arches && way == Way::Track;
        cx.low.push(Low { shape, path: line.clone(), shelf: NearLine::new(line, 44.0), solid });
    }
}
/// The points of a line, each only once.
fn points(line: &Path) -> &[P3] {
    &line.p[..line.p.len() - usize::from(line.closed)]
}
/// How much each point of a line has to rise, or nothing if streets pass below it everywhere.
fn rise(line: &Path, shape: Shape, spots: &Spots) -> Option<Vec<f64>> {
    let p = points(line);
    let n = p.len();
    let at = |i: usize, by: i32| {
        let i = i as i32 + by;
        (if line.closed { i.rem_euclid(n as i32) } else { i.clamp(0, n as i32 - 1) }) as usize
    };
    let need = |i: usize| {
        let (a, b, p) = (p[at(i, -1)], p[at(i, 1)], p[i]);
        let t = unit([a[0], a[2]], [b[0], b[2]]);
        let mut m = 0.0f64;
        for s in spots.near(p) {
            let (dx, dz, y) = (s.p[0] - p[0], s.p[2] - p[2], s.p[1]);
            let (along, across) = ((dx * t[0] + dz * t[1]).abs(), (dz * t[0] - dx * t[1]).abs());
            let above = y > if s.line { p[1] } else { p[1] + shape.over };
            if along > 8.0 || across > shape.w + s.w - 0.5 || above {
                continue;
            }
            let e = y + shape.under + if s.line { 5.4 } else { HEADROOM } - p[1];
            if e < 14.0 {
                m = m.max(e);
            }
        }
        m
    };
    let raw: Vec<f64> = (0..n).map(need).collect();
    if raw.iter().all(|v| *v <= 0.0) {
        return None;
    }
    // keep each height for five points to either side, then add ramps, then round them off
    let mut up: Vec<f64> = (0..n).map(|i| (-5..=5).fold(0.0, |m, k| raw[at(i, k)].max(m))).collect();
    let ramp =
        |up: &[f64], i: usize, q: usize| up[i].max(up[q] - shape.slope * hypot(p[i][0] - p[q][0], p[i][2] - p[q][2]));
    for _ in 0..2 {
        for i in 0..n {
            up[i] = ramp(&up, i, at(i, -1));
        }
        for i in (0..n).rev() {
            up[i] = ramp(&up, i, at(i, 1));
        }
    }
    Some((0..n).map(|i| (-4..=4).fold(0.0, |m, k| m + up[at(i, k)]) / 9.0).collect())
}

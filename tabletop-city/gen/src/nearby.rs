//! Looks up what lies near a spot.

use crate::cells::{Bounds, Cells};
use crate::prelude::*;

/// Looks up how far a spot is from a long line, how high the line runs there, and which of its points comes next.
pub struct NearLine {
    path: Line,
    reach: f64,
    /// the steps of the line
    cells: Cells,
}
impl NearLine {
    pub fn new(path: &Line, reach: f64) -> Self {
        let step = |w: &[P3]| Bounds::of([[w[0][0], w[0][2]], [w[1][0], w[1][2]]]).grown(reach);
        let bounds: Vec<Bounds> = path.p.windows(2).map(step).collect();
        Self { path: path.clone(), reach, cells: Cells::new(64.0, &bounds) }
    }
    /// Distance, height, number of the next point; none beyond the reach.
    pub fn at(&self, x: f64, z: f64) -> Option<(f64, f64, usize)> {
        let (mut d, mut found) = (self.reach, None);
        for i in self.cells.at(x, z) {
            let (a, b) = (self.path.p[i], self.path.p[i + 1]);
            let (t, off) = closest([a[0], a[2]], [b[0], b[2]], [x, z]);
            let q = hypot(off[0], off[1]);
            if q < d {
                d = q;
                found = Some((q, lerp(a[1], b[1], t), i + 1));
            }
        }
        found
    }
}

/// Looks up whether a spot lies on one of many lines: streets, or the lines that people walk along.
#[derive(Default)]
pub struct LineTest {
    /// how many lines it knows
    count: usize,
    /// their steps, each with half the width of its line
    steps: Vec<(P3, P3, f64)>,
    cells: Cells,
}
impl LineTest {
    /// How far beside a line it can look.
    const REACH: f64 = 8.0;
    /// Takes the points of each line, half its width, and whether it is closed.
    fn new<'a>(lines: impl ExactSizeIterator<Item = (&'a [P3], f64, bool)>) -> Self {
        let count = lines.len();
        let mut steps = Vec::new();
        for (p, w, closed) in lines {
            steps.extend((1..p.len() + usize::from(closed)).map(|i| (p[i - 1], p[i % p.len()], w)));
        }
        let bounds = |(a, b, w): &(P3, P3, f64)| Bounds::of([[a[0], a[2]], [b[0], b[2]]]).grown(w + Self::REACH);
        let cells = Cells::new(32.0, &steps.iter().map(bounds).collect::<Vec<_>>());
        Self { count, steps, cells }
    }
    /// Within m metres (8 at most) of a line's edge, where that line runs below `top`.
    pub fn hit(&self, x: f64, z: f64, m: f64, top: f64) -> bool {
        self.cells.at(x, z).any(|i| {
            let (a, b, w) = self.steps[i];
            let (t, off) = closest([a[0], a[2]], [b[0], b[2]], [x, z]);
            hypot(off[0], off[1]) < w + m && lerp(a[1], b[1], t) < top
        })
    }
}
impl City {
    /// The streets listed so far.
    pub fn on_streets(&self) -> Rc<LineTest> {
        let mut memo = self.street_test.borrow_mut();
        if memo.count != self.streets.len() {
            *memo = Rc::new(LineTest::new(self.streets.iter().map(|s| (&s.p[..], s.w, s.closed))));
        }
        memo.clone()
    }
    /// The lines listed so far that people walk along.
    pub fn on_walks(&self) -> Rc<LineTest> {
        let mut memo = self.walk_test.borrow_mut();
        if memo.count != self.walks.len() {
            *memo = Rc::new(LineTest::new(self.walks.iter().map(|s| (&s.p[..], s.w, s.closed))));
        }
        memo.clone()
    }
}

/// The next listed street seen from a point in one direction: how far, how high, and half its width.
#[derive(Clone, Copy, Debug)]
pub struct Ahead {
    pub t: f64,
    pub y: f64,
    pub w: f64,
}
pub fn street_ahead(city: &City, p: P2, dir: P2, max: f64) -> Option<Ahead> {
    let mut best: Option<Ahead> = None;
    for s in &city.streets {
        for w in s.p.windows(2) {
            let (a, b) = (w[0], w[1]);
            let (ex, ez) = (b[0] - a[0], b[2] - a[2]);
            let q = dir[0] * ez - dir[1] * ex;
            if q.abs() < 1e-6 {
                continue;
            }
            let (dx, dz) = (a[0] - p[0], a[2] - p[1]);
            let (t, u) = ((dx * ez - dz * ex) / q, (dx * dir[1] - dz * dir[0]) / q);
            if t > 0.0 && t < best.map_or(max, |b| b.t) && (0.0..=1.0).contains(&u) {
                best = Some(Ahead { t, y: lerp(a[1], b[1], u), w: s.w });
            }
        }
    }
    best
}

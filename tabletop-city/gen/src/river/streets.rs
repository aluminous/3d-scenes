//! The streets of the river city.

use super::{Bank, RiverGrid};
use crate::prelude::*;

/// Builds and lists the streets on both banks, and lists the roads on the bridges.
pub fn lay_streets(city: &mut City, grid: &RiverGrid) {
    for bank in &grid.banks {
        let (columns, rows) = (bank.columns(), grid.rows.len());
        for (column, lines, crossings) in [(true, columns, rows), (false, rows, columns)] {
            for line in 0..lines {
                for i in 0..crossings - 1 {
                    if let Some(s) = Side::new(grid, bank, column, line, i) {
                        s.build(city, grid);
                    }
                }
            }
        }
    }
    for c in &grid.crossings {
        city.street(c.deck.p.clone(), 13.0, Street { av: true, deck: true, ..Default::default() });
    }
}

/// A street from one crossing to the next, along one side of a block.
struct Side {
    column: bool,
    /// the first street along the water
    quay: bool,
    avenue: bool,
    /// half its width
    w: f64,
    /// middle of the crossings at its start and its end
    a: P2,
    b: P2,
    /// half the widths of the streets that it meets there
    wx: [f64; 2],
    /// how it ends there
    ends: [End; 2],
    /// distance from the middle of the map
    d: f64,
}
impl Side {
    /// None inside a merged block and far outside.
    fn new(grid: &RiverGrid, bank: &Bank, column: bool, line: usize, i: usize) -> Option<Self> {
        let cell = |line, i| if column { [line, i] } else { [i, line] };
        let (from, to) = (cell(line, i), cell(line, i + 1));
        if line > 0 && bank.joined(cell(line - 1, i), from) {
            return None;
        }
        let (a, b) = (bank.node(from[0], from[1]), bank.node(to[0], to[1]));
        let d = radius(a[0], a[1]);
        if d > 4200.0 {
            return None;
        }
        let half = |column: bool, [j, k]: [usize; 2]| if column { bank.half(j) } else { grid.half(k) };
        let (w, wx) = (half(column, from), [from, to].map(|n| half(!column, n)));
        let l = dist2(b, a);
        // Near the middle of town the ends follow the crossing streets, further out they are simply square.
        let square = d >= 1500.0 || l - wx[0] - wx[1] < 22.0;
        let end = |n: [usize; 2], u: P2, wx: f64| {
            if square {
                return End { t: wx, ..End::default() };
            }
            let e = start(u, bank.arms(n, !column), w, wx);
            let most = ((l / 2.0 - 9.5 - e.t) / w).max(0.0);
            End { k: clamp(e.k, -most, most), ..e }
        };
        let mut ends = [end(from, unit(a, b), wx[0]), end(to, unit(b, a), wx[1])];
        ends[1].k = -ends[1].k;
        let avenue = if column { bank.avenue(line) } else { grid.avenues[line] };
        Some(Self { column, quay: column && line == 0, avenue, w, a, b, wx, ends, d })
    }
    /// Whether it is seen closely.
    fn near(&self) -> bool {
        self.d < 1500.0
    }
    fn build(&self, city: &mut City, grid: &RiverGrid) {
        self.list(city);
        let u = unit(self.a, self.b);
        let [t0, t1] = self.wx;
        let p = [self.a[0] + u[0] * t0, self.a[1] + u[1] * t0];
        let q = [self.b[0] - u[0] * t1, self.b[1] - u[1] * t1];
        self.surface(&mut city.g, p, q);
        if !self.near() {
            return;
        }
        if !self.quay {
            let (gap, share) = if self.avenue { (11.0, 0.85) } else { (15.0, 0.42) };
            line_trees(city, grid, p, q, self.w + 1.6, gap, share);
        }
        if self.column && self.avenue {
            line_trees(city, grid, p, q, 0.0, 14.0, 0.4);
        }
    }
    /// Lists it for the traffic, with zebra crossings near the middle of town.
    fn list(&self, city: &mut City) {
        if [self.a, self.b].iter().any(|p| radius(p[0], p[1]) > 2650.0) {
            return;
        }
        let l = dist2(self.b, self.a) - self.wx[0] - self.wx[1];
        if l <= 4.0 {
            return;
        }
        let zebra = self.near() && l >= 8.0;
        let [a, b] = self.ends.map(|e| Some(End { zebra: zebra.then_some([e.t + 1.2, e.t + 5.0]), ..e }));
        let rest = Street { av: self.avenue, a, b, u0: -self.wx[0], ..Default::default() };
        city.street(vec![up(self.a, 0.06), up(self.b, 0.06)], self.w, rest);
    }
    /// The road from p to q. Close by, its ends follow the kerbs of the crossing streets and are kept plain for the
    /// zebra crossings.
    fn surface(&self, g: &mut Builder, p: P2, q: P2) {
        let (l, w) = (dist2(q, p), self.w);
        if l < 8.0 {
            return;
        }
        let kind = if self.avenue { kind::AVENUE } else { kind::STREET };
        let m = mat(layer::ASPHALT, tint::ASPHALT).seed(round(w)).kind(kind).tone(222.0);
        g.at((p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0);
        if !self.near() || l <= 22.0 {
            g.ribbon(&Path::new(vec![up(p, 0.06), up(q, 0.06)]), w * 2.0, 0.0, &m);
            return;
        }
        let [a, b] = self.ends;
        let (from, to) = (a.t - self.wx[0], l - b.t + self.wx[1]);
        // where the pieces meet, and how far that line leans
        let cuts = [(from, a.k), (from + 5.7, a.k), (to - 5.7, -b.k), (to, -b.k)];
        let (axes, plain, g) = (Axes::new(p, unit(p, q)), m.kind(kind::GROUND), g.buf());
        for (cut, m) in cuts.windows(2).zip([&plain, &m, &plain]) {
            let i = g.n();
            for (d, k) in cut {
                for x in [-w, w] {
                    let y = d + k * x;
                    g.v(axes.up(y, x, 0.06), [0.0, 1.0, 0.0], [x, y], m);
                }
            }
            g.t(i, i + 1, i + 2);
            g.t(i + 1, i + 3, i + 2);
        }
    }
}
/// Where a street begins. Streets rarely meet square here, so it begins on the line between the two pavement corners
/// beside it: `t` metres from the meeting point, `k` metres further out for every metre to the right. `u` is its
/// direction, `arms` are those of the crossing street, `w` and `wx` half the width of either.
fn start(u: P2, arms: [P2; 2], w: f64, wx: f64) -> End {
    let (mut l, mut r) = (wx, wx);
    for e in arms {
        let side = u[0] * e[1] - u[1] * e[0];
        let d = (wx + w * (u[0] * e[0] + u[1] * e[1])) / side.abs().max(0.35);
        if side > 0.0 {
            r = d;
        } else {
            l = d;
        }
    }
    End { t: (l + r) / 2.0, k: (r - l) / (2.0 * w), zebra: None }
}
/// Trees on both sides of a line, `off` metres from it, or along its middle; `share` of the places are taken.
#[allow(clippy::too_many_arguments)]
fn line_trees(city: &mut City, grid: &RiverGrid, a: P2, b: P2, off: f64, gap: f64, share: f64) {
    let (l, axes) = (dist2(b, a), Axes::new(a, unit(a, b)));
    let mut d = 6.0;
    while d < l - 5.0 {
        // trees in the middle keep clear of the zebra crossings
        let along = if off > 0.0 { d } else { clamp(d, 9.6, (l - 9.6).max(9.6)) };
        let first = city.trees.len();
        for o in [-off, off] {
            if city.rng.chance(share) {
                let [x, z] = axes.at(along, o);
                if grid.road.dist(x, z) > 17.0 && grid.track.dist(x, z) > 9.0 {
                    let size = city.rng.range(0.6, 0.95);
                    city.tree(x, z, size, BROADLEAF);
                }
            }
        }
        if off == 0.0 {
            // both sides are the same spot
            city.trees.truncate(first + 1);
        }
        d += gap;
    }
}

//! Streets of the grids: sloping pieces of road from crossing to crossing, the kerbs and trees beside them, and the
//! crossings themselves.

use std::collections::HashSet;

use crate::lay::{ROAD_D, ROAD_W};
use crate::prelude::*;

/// Streets have trees and lane markings up to this distance from the middle of the map, ...
const DETAIL: f64 = 1500.0;
/// ... and kerbs beside open ground up to this one.
const KERBS: f64 = 2700.0;
/// Height of a street and of a crossing above their nodes.
const STREET_Y: f64 = 0.06;
const CROSSING_Y: f64 = 0.055;

/// A piece of a grid line from node (i, j) to the next: along line j if `dir_j`, else along line i.
#[derive(Clone, Copy, Debug)]
pub struct Hop {
    pub i: i32,
    pub j: i32,
    pub dir_j: bool,
}
impl Hop {
    /// Whether there is a street.
    pub fn open(self, g: &Grid) -> bool {
        if self.dir_j {
            g.street_j(self.i, self.j)
        } else {
            g.street_i(self.i, self.j)
        }
    }
    /// The node where it ends.
    pub fn end(self) -> [i32; 2] {
        if self.dir_j {
            [self.i + 1, self.j]
        } else {
            [self.i, self.j + 1]
        }
    }
    /// Numbers of both nodes.
    pub fn nodes(self, g: &Grid) -> [usize; 2] {
        let [i, j] = self.end();
        [g.node_id(self.i, self.j), g.node_id(i, j)]
    }
    /// Half its width.
    pub fn half(self, g: &Grid) -> f64 {
        if self.dir_j {
            g.wj[self.j as usize]
        } else {
            g.wi[self.i as usize]
        }
    }
    /// Half the widths of the streets that it meets at its ends.
    pub fn across(self, g: &Grid) -> [f64; 2] {
        let (w, n) = if self.dir_j { (&g.wi, self.i as usize) } else { (&g.wj, self.j as usize) };
        [w[n], w[n + 1]]
    }
    fn avenue(self, g: &Grid) -> bool {
        if self.dir_j {
            g.av_j[self.j as usize]
        } else {
            g.av_i[self.i as usize]
        }
    }
    /// The cells on both sides.
    fn beside(self) -> [[i32; 2]; 2] {
        [[self.i, self.j], if self.dir_j { [self.i, self.j - 1] } else { [self.i - 1, self.j] }]
    }
}
/// The pieces of every line of a grid.
pub fn grid_lines(g: &Grid) -> Vec<Vec<Hop>> {
    let along_j = (0..=g.nj).map(|j| (0..g.ni).map(|i| Hop { i, j, dir_j: true }).collect());
    let along_i = (0..=g.ni).map(|i| (0..g.nj).map(|j| Hop { i, j, dir_j: false }).collect());
    along_j.chain(along_i).collect()
}

/// Draws and lists all streets.
pub fn lay_streets(city: &mut City, cx: &mut Ctx) {
    step!("layStreets");
    let mut runs = Vec::new();
    for (n, g) in cx.grids.iter().enumerate() {
        let mut streets = Streets::new(cx, g);
        for line in grid_lines(g) {
            streets.line(city, n, &line, &mut runs);
        }
        for (i, j) in g.nodes() {
            streets.crossing(city, i, j);
        }
    }
    cx.runs = runs;
}

/// One street between two crossings.
struct Course {
    hop: Hop,
    /// half its width
    w: f64,
    wide: bool,
    /// its first node, and the distance from there to where it starts
    o: P2,
    u0: f64,
    /// its direction, and the direction to its right
    u: P2,
    v: P2,
    /// ends of its centre line, and their heights
    p: [P2; 2],
    h: [f64; 2],
    len: f64,
    /// ends that the waterfront road cuts off
    cut: [bool; 2],
    /// corners at both ends
    left: [P2; 2],
    right: [P2; 2],
    /// how the crossings lie at both ends
    ends: [End; 2],
}
impl Course {
    /// Follows a grid line from one node to the next, unless it would lie on the waterfront road or in the water.
    fn new(cx: &Ctx, g: &Grid, hop: Hop) -> Option<Self> {
        let nodes = hop.nodes(g);
        let ([a, b], on_road) = (nodes.map(|k| g.p[k]), nodes.map(|k| g.on_road[k]));
        let shore = |p: P2| cx.d.at(p[0], p[1]);
        if on_road == [true; 2] && shore(mid(a, b)) < 52.0 {
            return None;
        }
        let (l, u) = (dist2(b, a), unit(a, b));
        let (mut t, mut cut) = ([0.0, 1.0], [false; 2]);
        if !g.plan.no_shore {
            let d = [shore(a), shore(b)];
            cut = [0, 1].map(|e| on_road[e] || d[e] < ROAD_D + 1.0);
            if cut == [true; 2] && on_road != [true; 2] && d[0].max(d[1]) < ROAD_D + 4.0 {
                return None;
            }
            for e in 0..2 {
                if cut[e] && !on_road[e] {
                    t[e] = shore_cross(a, b, &cx.d, ROAD_D);
                }
            }
            if (t[1] - t[0]) * l < 24.0 {
                return None;
            }
        }
        let v = [-u[1], u[0]];
        let (w, p) = (hop.half(g), t.map(|t| mix2(a, b, t)));
        let corners = |e: usize| {
            let ahead = if e == 0 { 1 } else { -1 };
            if cut[e] {
                let k = ROAD_W * ahead as f64;
                return [-1.0, 1.0].map(|s| [0, 1].map(|c| p[e][c] + v[c] * s * w + u[c] * k));
            }
            let [i, j] = if e == 0 { [hop.i, hop.j] } else { hop.end() };
            let [q, r] = [1, -1].map(|s| if hop.dir_j { g.corner(i, j, ahead, s) } else { g.corner(i, j, s, ahead) });
            let side = |c: P2| (c[0] - a[0]) * v[0] + (c[1] - a[1]) * v[1];
            if side(q) < side(r) {
                [q, r]
            } else {
                [r, q]
            }
        };
        let ([l0, r0], [l1, r1]) = (corners(0), corners(1));
        let back = [-u[0], -u[1]];
        Some(Self {
            hop,
            w,
            wide: hop.avenue(g),
            o: a,
            u0: t[0] * l,
            u,
            v,
            p,
            // cut off by the waterfront road, it comes down to it
            h: [0, 1].map(|e| if cut[e] && !on_road[e] { 0.0 } else { g.h[nodes[e]] as f64 }),
            len: (t[1] - t[0]) * l,
            cut,
            left: [l0, l1],
            right: [r0, r1],
            ends: [kerb_line(p[0], u, v, l0, r0), kerb_line(p[1], back, v, l1, r1)],
        })
    }
    /// The point d metres along its centre line.
    fn at(&self, d: f64) -> P2 {
        [self.p[0][0] + self.u[0] * d, self.p[0][1] + self.u[1] * d]
    }
    /// Its height there: a ramp from crossing to crossing.
    fn height(&self, d: f64) -> f64 {
        let [a, b] = self.ends.map(|e| e.t);
        lerp(self.h[0], self.h[1], clamp((d - a) / (self.len - a - b).max(1.0), 0.0, 1.0))
    }
    /// Whether nothing stands in its way.
    fn clear(&self, cx: &Ctx) -> bool {
        let mut d = 0.0;
        while d <= self.len {
            let p = self.at(d);
            if cx.clash(p[0], self.height(d), p[1], self.w, self.u) {
                return false;
            }
            d += 4.0;
        }
        true
    }
    /// Distance from the middle of the map.
    fn radius(&self) -> f64 {
        radius(self.o[0], self.o[1])
    }
    /// How much of both ends stays free of trees.
    fn margin(&self) -> f64 {
        (self.len * 0.3).min(7.0)
    }
    /// Its centre line between those margins.
    fn inner(&self) -> [P2; 2] {
        let (m, [a, b], u) = (self.margin(), self.p, self.u);
        [[a[0] + u[0] * m, a[1] + u[1] * m], [b[0] - u[0] * m, b[1] - u[1] * m]]
    }
    fn line(&self) -> [P3; 4] {
        let ([a, b], [c, d], h) = (self.p, self.inner(), self.h);
        [up(a, h[0]), up(c, h[0]), up(d, h[1]), up(b, h[1])]
    }
}
/// Where the kerb line of a crossing meets the centre line, measured from its end `o` in direction u, and its skew.
fn kerb_line(o: P2, u: P2, v: P2, left: P2, right: P2) -> End {
    let to = |c: P2, u: P2| (c[0] - o[0]) * u[0] + (c[1] - o[1]) * u[1];
    let k = (to(right, u) - to(left, u)) / or1(to(right, v) - to(left, v));
    End { t: to(left, u) - to(left, v) * k, k, zebra: None }
}

/// A row of trees beside a street or along its middle.
struct Row {
    /// distance from the centre line
    off: f64,
    gap: f64,
    /// chance of each tree
    share: f64,
    /// how far trees keep from the crossings
    clear: f64,
}

/// The streets of one grid.
struct Streets<'a> {
    cx: &'a Ctx,
    g: &'a Grid,
    brick: Option<Mat>,
    /// pairs of nodes with a street between them
    drawn: HashSet<[usize; 2]>,
    /// nodes next to a street that could not be built
    closed: HashSet<usize>,
}
impl<'a> Streets<'a> {
    fn new(cx: &'a Ctx, g: &'a Grid) -> Self {
        let paving = |tint| mat(layer::PAVERS, tint).flag(flag::WARM).tone(226.0);
        Self { cx, g, brick: g.plan.brick.map(paving), drawn: HashSet::new(), closed: HashSet::new() }
    }
    /// The lanes of an old town are paved from house to house.
    fn has_kerbs(&self) -> bool {
        !(self.g.plan.old && self.brick.is_some())
    }
    /// Lays the streets along one line of the grid, and lists its runs, so that bridges can join their ends.
    fn line(&mut self, city: &mut City, grid: usize, line: &[Hop], runs: &mut Vec<Run>) {
        let mut run: Option<Run> = None;
        for hop in line {
            let Some(c) = self.street(city, *hop) else {
                runs.extend(run.take());
                continue;
            };
            if c.cut[0] {
                runs.extend(run.take());
            }
            let q = if hop.dir_j { hop.j } else { hop.i } as usize;
            let (wide, a, dir_j) = (c.wide, c.cut[0], hop.dir_j);
            let r = run.get_or_insert_with(|| Run { p: Vec::new(), wide, a, b: false, dir_j, q, grid });
            r.p.extend(&c.line()[usize::from(!r.p.is_empty())..]);
            if c.cut[1] {
                r.b = true;
                runs.extend(run.take());
            }
        }
        runs.extend(run);
    }
    /// Lays one street. Gives nothing if there is none here or if something stands in its way.
    fn street(&mut self, city: &mut City, hop: Hop) -> Option<Course> {
        if !hop.open(self.g) {
            return None;
        }
        let c = Course::new(self.cx, self.g, hop)?;
        let nodes = hop.nodes(self.g);
        let m = mid(self.g.p[nodes[0]], self.g.p[nodes[1]]);
        city.g.at(m[0], m[1]);
        let (clear, trees) = (c.clear(self.cx), city.trees.len());
        if clear {
            self.pave(city, &c);
            self.drawn.insert(nodes);
            self.sides(city, &c);
        } else {
            self.closed.extend(nodes);
        }
        self.plant(city, &c);
        if !clear {
            // its trees are drawn all the same, so that the rest of the city does not change with it
            city.trees.truncate(trees);
            return None;
        }
        self.list(city, &c);
        Some(c)
    }
    /// Lane markings, except near the ends.
    fn marked(&self, c: &Course) -> bool {
        c.radius() < DETAIL && c.len > 34.0 && self.brick.is_none()
    }
    fn pave(&self, city: &mut City, c: &Course) {
        let kind = if c.wide { kind::AVENUE } else { kind::STREET };
        let face = self.brick.unwrap_or(asphalt(c.w, kind));
        let t = if self.marked(c) { vec![0.0, 5.7 / c.len, 1.0 - 5.7 / c.len, 1.0] } else { vec![0.0, 1.0] };
        for (n, w) in t.windows(2).enumerate() {
            let end = t.len() > 2 && n != 1;
            let left = [w[0], w[1]].map(|t| mix2(c.left[0], c.left[1], t));
            let right = [w[0], w[1]].map(|t| mix2(c.right[0], c.right[1], t));
            let h = [w[0], w[1]].map(|t| lerp(c.h[0], c.h[1], t));
            slab(city.g.buf(), c, left, right, h, &if end { face.kind(kind::GROUND) } else { face });
        }
    }
    /// What closes off the sides of a street.
    fn sides(&self, city: &mut City, c: &Course) {
        if !self.has_kerbs() || c.radius() >= KERBS {
            return;
        }
        let g = self.g;
        let side = |[i, j]: [i32; 2]| {
            if !g.has(i, j) || !g.has(i + 1, j + 1) {
                return 0.0;
            }
            let m = centroid(&g.cell(i, j));
            sign((m[0] - c.o[0]) * c.v[0] + (m[1] - c.o[1]) * c.v[1])
        };
        let cells = c.hop.beside();
        let mut sides = cells.map(side);
        if sides[0] == 0.0 {
            sides[0] = -sides[1];
        }
        if sides[1] == 0.0 {
            sides[1] = -sides[0];
        }
        let ramp = c.cut.contains(&true) && (c.h[1] - c.h[0]).abs() > 0.25;
        for ([i, j], s) in cells.into_iter().zip(sides) {
            if s == 0.0 {
                continue;
            }
            let (p, n) = if s < 0.0 { (c.left, [-c.v[0], -c.v[1]]) } else { (c.right, c.v) };
            let rim = Rim::new(up(p[0], c.h[0] + STREET_Y), up(p[1], c.h[1] + STREET_Y), n);
            if !g.built(i, j) {
                rim.kerb(city, self.cx.facts.card);
            } else if ramp {
                rim.wall(city);
            }
        }
    }
    /// Trees along the kerbs, and along the middle of an avenue.
    fn plant(&self, city: &mut City, c: &Course) {
        if c.radius() >= DETAIL || self.brick.is_some() {
            return;
        }
        let (gap, share) = if c.wide { (11.0, 0.85) } else { (15.0, 0.42) };
        self.row(city, c, Row { off: c.w + 1.6, gap, share: share * self.cx.facts.street_trees, clear: 2.6 });
        if c.wide {
            self.row(city, c, Row { off: 0.0, gap: 14.0, share: 0.4, clear: 8.6 });
        }
    }
    fn row(&self, city: &mut City, c: &Course, row: Row) {
        let [a, b] = c.inner();
        let (l, u) = (dist2(b, a), unit(a, b));
        let [m0, m1] = c.ends.map(|e| e.t + row.clear - c.margin());
        let sides: &[f64] = if row.off == 0.0 { &[1.0] } else { &[-1.0, 1.0] };
        let mut d = 6.0;
        while d < l - 5.0 {
            for s in sides {
                if !city.rng.chance(row.share) {
                    continue;
                }
                let x = a[0] + u[0] * d - u[1] * row.off * s;
                let z = a[1] + u[1] * d + u[0] * row.off * s;
                let cx = self.cx;
                if cx.hway.dist(x, z) <= 17.0 || cx.rail.dist(x, z) <= 9.0 || cx.place.no_tree(x, z) {
                    continue;
                }
                let size = city.rng.range(0.6, 0.95);
                city.tree_at(x, z, size, BROADLEAF, lerp(c.h[0], c.h[1], d / l) + 0.3);
                if d < m0 || d > l - m1 {
                    // too close to a crossing, but drawn all the same
                    city.trees.pop();
                }
            }
            d += row.gap;
        }
    }
    /// Lists a street for the traffic.
    fn list(&self, city: &mut City, c: &Course) {
        let o = &self.g.plan;
        // the main streets of an old town run on over the canals, so they are listed there
        if o.old && c.wide {
            return;
        }
        let mut ends = c.ends;
        let [a, b] = ends.map(|e| e.t);
        let f = (c.len - a - b) / c.len;
        if self.marked(c) {
            for e in &mut ends {
                e.zebra = Some([e.t + 1.2 * f, e.t + 5.0 * f]);
            }
        }
        if c.len - a - b <= 4.0 {
            return;
        }
        let at = |d: f64, h: f64| up(c.at(d), h + STREET_Y);
        let p = vec![at(0.0, c.h[0]), at(a, c.h[0]), at(c.len - b, c.h[1]), at(c.len, c.h[1])];
        let (one, off) = if o.old { self.one_way(c.hop) } else { (0, 0.0) };
        let brick = self.brick.is_some();
        let [a, b] = ends.map(Some);
        city.street(p, c.w, Street { av: c.wide, a, b, brick, u0: c.u0, one, off, ..Default::default() });
    }
    /// Lanes of an old town are one-way, in turns. Those along a canal keep away from the water.
    fn one_way(&self, hop: Hop) -> (i8, f64) {
        let o = &self.g.plan;
        let turn = if hop.dir_j { hop.j + i32::from(!o.first) } else { hop.i + hop.j };
        let bank = match hop.j {
            0 if hop.dir_j && !o.first => 1.0,
            j if hop.dir_j && j > 0 && j == self.g.nj && !o.last => -1.0,
            _ => 0.0,
        };
        (if turn % 2 != 0 { 1 } else { -1 }, bank * 1.2)
    }
    /// The level crossing at a node.
    fn crossing(&self, city: &mut City, i: i32, j: i32) {
        let (g, cx) = (self.g, self.cx);
        let (k, n) = (g.node_id(i, j), g.node(i, j));
        let any = [[0, 0], [-1, 0], [0, -1], [-1, -1]].iter().any(|[a, b]| g.built(i + a, j + b));
        if !any || g.on_road[k] {
            return;
        }
        let inside = [[-1, -1], [-1, 0], [0, -1]].iter().all(|[a, b]| g.same([i, j], [i + a, j + b]));
        let shore = if g.plan.no_shore { f64::INFINITY } else { cx.d.at(n[0], n[1]) };
        if inside || shore < ROAD_D {
            return;
        }
        city.g.at(n[0], n[1]);
        let ways = [[-1, 0], [1, 0], [0, -1], [0, 1]];
        let street = |[a, b]: [i32; 2]| {
            let far = g.has(i + a, j + b).then(|| g.node_id(i + a, j + b));
            far.is_some_and(|q| self.drawn.contains(&if a + b > 0 { [k, q] } else { [q, k] }))
        };
        if self.closed.contains(&k) && !ways.into_iter().any(street) {
            return;
        }
        let h = g.height(i, j) + CROSSING_Y;
        if self.has_kerbs() && radius(n[0], n[1]) < KERBS && shore > 75.0 {
            for way in ways.into_iter().filter(|w| !street(*w)) {
                self.close(city, [i, j], way, h);
            }
        }
        let corners = [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(|[a, b]| g.corner(i, j, a, b));
        city.g.cap(&corners, h, &self.brick.unwrap_or(asphalt(0.0, kind::NONE)));
    }
    /// A kerb on a side of a crossing without a street, unless one large block lies there.
    fn close(&self, city: &mut City, [i, j]: [i32; 2], [x, z]: [i32; 2], h: f64) {
        let g = self.g;
        let back = |s: i32| if s < 0 { 1 } else { 0 };
        let cells =
            if x != 0 { [[i - back(x), j - 1], [i - back(x), j]] } else { [[i - 1, j - back(z)], [i, j - back(z)]] };
        if g.same(cells[0], cells[1]) {
            return;
        }
        let or = |s: i32, other: i32| if s == 0 { other } else { s };
        let (p, q) = (g.corner(i, j, or(x, -1), or(z, -1)), g.corner(i, j, or(x, 1), or(z, 1)));
        let (n, l) = (g.node(i, j), or1(dist2(q, p)));
        let mut v = [(q[1] - p[1]) / l, -(q[0] - p[0]) / l];
        if (p[0] + q[0] - 2.0 * n[0]) * v[0] + (p[1] + q[1] - 2.0 * n[1]) * v[1] < 0.0 {
            v = [-v[0], -v[1]];
        }
        Rim::new(up(p, h), up(q, h), v).kerb(city, self.cx.facts.card);
    }
}
fn asphalt(seed: f64, kind: u8) -> Mat {
    mat(layer::ASPHALT, tint::ASPHALT).seed(round(seed)).kind(kind).tone(222.0)
}
/// A sloping piece of road between two pairs of corners. Its texture runs across and along the street, in metres where
/// there are lane markings.
fn slab(b: &mut Buf, c: &Course, left: [P2; 2], right: [P2; 2], h: [f64; 2], m: &Mat) {
    let us = if m.kind == kind::NONE { 0.25 } else { 1.0 };
    let along = [0, 1].map(|k| (left[1][k] + right[1][k] - left[0][k] - right[0][k]) / 2.0);
    let grade = (h[1] - h[0]) / or1(hypot(along[0], along[1]));
    let ny = 1.0 / hypot(1.0, grade);
    let n = [-grade * c.u[0] * ny, ny, -grade * c.u[1] * ny];
    let i = b.n();
    for (p, h) in [(left[0], h[0]), (right[0], h[0]), (left[1], h[1]), (right[1], h[1])] {
        let (x, z) = (p[0] - c.o[0], p[1] - c.o[1]);
        let uv = [(x * c.v[0] + z * c.v[1]) * us, (x * c.u[0] + z * c.u[1]) * us];
        b.v(up(p, h + STREET_Y), n, uv, m);
    }
    b.t(i, i + 1, i + 2);
    b.t(i + 1, i + 3, i + 2);
}

/// One side of a road: its ends, and the direction away from the road.
struct Rim {
    p: P3,
    q: P3,
    n: P2,
}
impl Rim {
    /// Takes the ends in either order.
    fn new(p: P3, q: P3, n: P2) -> Self {
        if (q[2] - p[2]) * n[0] - (q[0] - p[0]) * n[1] < 0.0 {
            Self { p: q, q: p, n }
        } else {
            Self { p, q, n }
        }
    }
    fn len(&self) -> f64 {
        hypot(self.q[0] - self.p[0], self.q[2] - self.p[2])
    }
    /// Where no block adjoins, a road ends in a low kerb on top of a retaining wall, a little deeper than a sheet of
    /// card.
    fn kerb(&self, city: &mut City, card: f64) {
        let (l, n, top, deep) = (self.len(), self.n, 0.34, card + 1.2);
        if l < 0.5 {
            return;
        }
        let at = |p: P3, out: f64, dy: f64| [p[0] + n[0] * out, p[1] + dy, p[2] + n[1] * out];
        let (p, q, uv) = (self.p, self.q, [0.0, 0.0, l / 4.0, 1.0]);
        let (walk, wall) = (city.mats.walk, city.mats.walk.layer(layer::STONE));
        let g = &mut city.g;
        let outer = [at(q, 0.5, -deep), at(p, 0.5, -deep), at(p, 0.5, top), at(q, 0.5, top)];
        g.quad_n(outer, &wall, uv, [n[0], 0.0, n[1]]);
        g.quad_n([at(p, 0.0, top), at(q, 0.0, top), at(q, 0.5, top), at(p, 0.5, top)], &walk, uv, [0.0, 1.0, 0.0]);
        g.quad_n([p, q, at(q, 0.0, top), at(p, 0.0, top)], &wall, uv, [-n[0], 0.0, -n[1]]);
    }
    /// A street that comes down to the waterfront has solid sides, for the plot beside it may have been too small to
    /// build on.
    fn wall(&self, city: &mut City) {
        let (p, q, n) = (self.p, self.q, self.n);
        let y = p[1].min(q[1]) - 1.2;
        let wall = city.mats.walk.layer(layer::STONE);
        let foot = |p: P3| [p[0], y, p[2]];
        city.g.quad_n([foot(q), foot(p), p, q], &wall, [0.0, 0.0, self.len() / 4.0, 1.0], [n[0], 0.0, n[1]]);
    }
}

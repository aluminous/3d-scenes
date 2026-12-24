//! Street grids: nodes, blocks between them, merged blocks.

use std::collections::HashMap;
use std::rc::Rc;

use crate::city::Line;
use crate::mat::Rgb;
use crate::math::*;

/// How a street grid is laid out.
pub struct GridPlan {
    pub a0: f64,
    pub b0: f64,
    /// distances between the lines
    pub si: Vec<f64>,
    pub sj: Vec<f64>,
    /// from grid coordinates to the plan
    pub map: Box<dyn Fn(f64, f64) -> P2>,
    /// which lines are avenues
    pub av_i: Box<dyn Fn(usize) -> bool>,
    pub av_j: Box<dyn Fn(usize) -> bool>,
    /// half the width of a street and of an avenue
    pub half: f64,
    pub wide: f64,
    /// whether a block may lie here
    pub inside: Box<dyn Fn(f64, f64) -> bool>,
    /// blocks smaller than this are left out
    pub min_area: f64,
    /// the grid does not follow the shore
    pub no_shore: bool,
    /// no blocks of double length
    pub no_long: bool,
    pub old: bool,
    pub village: bool,
    /// lies across the water from another grid with the same lines
    pub twin: bool,
    /// first and last belt of an old town
    pub first: bool,
    pub last: bool,
    /// number of cells that are merged into one block
    pub join: usize,
    /// colour of the brick paving, where there is some
    pub brick: Option<Rgb>,
}
impl Default for GridPlan {
    fn default() -> Self {
        Self {
            a0: 0.0,
            b0: 0.0,
            si: Vec::new(),
            sj: Vec::new(),
            map: Box::new(|a, b| [a, b]),
            av_i: Box::new(|_| false),
            av_j: Box::new(|_| false),
            half: 6.5,
            wide: 13.0,
            inside: Box::new(|_, _| true),
            min_area: 1500.0,
            no_shore: false,
            no_long: false,
            old: false,
            village: false,
            twin: false,
            first: false,
            last: false,
            join: 0,
            brick: None,
        }
    }
}

/// What to look for when a block is reserved.
#[derive(Clone, Debug)]
pub struct Wish {
    /// height to level it to
    pub h: Option<f64>,
    /// how far away it may lie
    pub reach: f64,
    pub grid: Option<usize>,
    /// it may lie on top of the expressway or the railway
    pub over: bool,
    /// it follows the slope
    pub drape: bool,
    /// for the landmark itself: direction of its gate, of its view, its height
    pub gate: Option<f64>,
    pub az: Option<f64>,
    pub tall: Option<f64>,
}
impl Default for Wish {
    fn default() -> Self {
        Self { h: None, reach: 320.0, grid: None, over: false, drape: false, gate: None, az: None, tall: None }
    }
}

/// A block kept for a landmark or a park.
#[derive(Clone, Debug)]
pub struct Site {
    pub kind: &'static str,
    pub i: i32,
    pub j: i32,
    /// number of cells either way
    pub m: i32,
    pub n: i32,
    pub id: i32,
    pub c: P2,
    pub wish: Wish,
    /// height, if it was levelled
    pub h: Option<f64>,
}
impl Site {
    /// Outlines of large merged blocks may be concave: cap them with `cap_any`.
    pub fn large(&self) -> bool {
        self.m * self.n > 2
    }
}

/// A street from end to end.
#[derive(Clone, Debug)]
pub struct Run {
    pub p: Vec<P3>,
    pub wide: bool,
    /// whether it starts and ends at a waterfront
    pub a: bool,
    pub b: bool,
    pub dir_j: bool,
    /// number of its grid line
    pub q: usize,
    pub grid: usize,
}
/// A stretch of waterfront road along shore number `s`, from one of its points to another.
#[derive(Clone, Debug)]
pub struct Quay {
    pub s: usize,
    pub i0: i32,
    pub i1: i32,
    pub path: Line,
    /// it runs all the way round
    pub all: bool,
}

/// What a cell of a street grid holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellState {
    /// nothing: open country or water
    Open,
    /// a block, or a part of one
    Built,
    /// a block that the shore cuts into
    Cut,
}

/// A street grid. Crossings are level, streets are ramps between them.
#[derive(Clone)]
pub struct Grid {
    pub plan: Rc<GridPlan>,
    pub ni: i32,
    pub nj: i32,
    /// nodes, and their heights
    pub p: Vec<P2>,
    pub h: Vec<f32>,
    /// nodes that slid onto the waterfront road
    pub on_road: Vec<bool>,
    pub av_i: Vec<bool>,
    pub av_j: Vec<bool>,
    /// half widths of the streets
    pub wi: Vec<f64>,
    pub wj: Vec<f64>,
    /// cells, and the number that those of a merged block have in common, or 0
    pub state: Vec<CellState>,
    pub region: Vec<i32>,
    pub special: Vec<Site>,
    /// size of merged blocks that are not special
    pub span: HashMap<i32, [i32; 2]>,
    /// heights of levelled nodes
    pub levels: HashMap<usize, f64>,
}

impl Grid {
    pub fn new(plan: Rc<GridPlan>) -> Self {
        let run = |o: f64, s: &[f64]| {
            let mut r = vec![o];
            for v in s {
                r.push(r[r.len() - 1] + v);
            }
            r
        };
        let (a, b) = (run(plan.a0, &plan.si), run(plan.b0, &plan.sj));
        let (ni, nj) = (plan.si.len(), plan.sj.len());
        let p: Vec<P2> =
            a.iter().flat_map(|&x| b.iter().map(move |&y| [x, y])).map(|q| (plan.map)(q[0], q[1])).collect();
        let av_i: Vec<bool> = (0..=ni).map(|i| (plan.av_i)(i)).collect();
        let av_j: Vec<bool> = (0..=nj).map(|j| (plan.av_j)(j)).collect();
        let width = |v: &bool| if *v { plan.wide } else { plan.half };
        Self {
            ni: ni as i32,
            nj: nj as i32,
            h: vec![0.0; p.len()],
            on_road: vec![false; p.len()],
            p,
            wi: av_i.iter().map(width).collect(),
            wj: av_j.iter().map(width).collect(),
            av_i,
            av_j,
            state: vec![CellState::Open; ni * nj],
            region: vec![0; ni * nj],
            special: Vec::new(),
            span: HashMap::new(),
            levels: HashMap::new(),
            plan,
        }
    }
    /// All nodes, in the order of their numbers.
    pub fn nodes(&self) -> impl Iterator<Item = (i32, i32)> {
        let (ni, nj) = (self.ni, self.nj);
        (0..=ni).flat_map(move |i| (0..=nj).map(move |j| (i, j)))
    }
    /// All cells, in the order of their numbers.
    pub fn cells(&self) -> impl Iterator<Item = (i32, i32)> {
        let (ni, nj) = (self.ni, self.nj);
        (0..ni).flat_map(move |i| (0..nj).map(move |j| (i, j)))
    }
    /// Number of a node.
    pub fn node_id(&self, i: i32, j: i32) -> usize {
        (i * (self.nj + 1) + j) as usize
    }
    pub fn node(&self, i: i32, j: i32) -> P2 {
        self.p[self.node_id(i, j)]
    }
    pub fn height(&self, i: i32, j: i32) -> f64 {
        self.h[self.node_id(i, j)] as f64
    }
    /// Number of a cell, if there is one.
    pub fn cell_id(&self, i: i32, j: i32) -> Option<usize> {
        (i >= 0 && j >= 0 && i < self.ni && j < self.nj).then(|| (i * self.nj + j) as usize)
    }
    pub fn built(&self, i: i32, j: i32) -> bool {
        self.cell_id(i, j).is_some_and(|c| self.state[c] != CellState::Open)
    }
    /// Whether a whole block lies in a cell that is not merged with others or kept for something.
    pub fn is_free(&self, c: usize) -> bool {
        self.state[c] == CellState::Built && self.region[c] == 0
    }
    /// Whether two cells belong to the same merged block.
    pub fn same(&self, a: [i32; 2], b: [i32; 2]) -> bool {
        match (self.cell_id(a[0], a[1]), self.cell_id(b[0], b[1])) {
            (Some(a), Some(b)) => self.region[a] > 0 && self.region[a] == self.region[b],
            _ => false,
        }
    }
    /// Whether there is a node.
    pub fn has(&self, i: i32, j: i32) -> bool {
        i >= 0 && j >= 0 && i <= self.ni && j <= self.nj
    }
    /// Direction of a grid line at a node.
    pub fn dir(&self, i: i32, j: i32, di: i32, dj: i32) -> P2 {
        let a = self.node(i, j);
        let (b, s) =
            if self.has(i + di, j + dj) { (self.node(i + di, j + dj), 1.0) } else { (self.node(i - di, j - dj), -1.0) };
        let (x, z) = ((b[0] - a[0]) * s, (b[1] - a[1]) * s);
        let l = or1(hypot(x, z));
        [x / l, z / l]
    }
    /// Block corner in one quadrant of a crossing: where the kerb lines of both streets meet.
    pub fn corner(&self, i: i32, j: i32, si: i32, sj: i32) -> P2 {
        let (n, u, v) = (self.node(i, j), self.dir(i, j, si, 0), self.dir(i, j, 0, sj));
        let s = (u[0] * v[1] - u[1] * v[0]).abs().max(0.35);
        let (a, b) = (self.wi[i as usize] / s, self.wj[j as usize] / s);
        [n[0] + u[0] * a + v[0] * b, n[1] + u[1] * a + v[1] * b]
    }
    /// The outline of a cell inside its kerbs.
    pub fn quad(&self, i: i32, j: i32) -> [P2; 4] {
        [
            self.corner(i, j, 1, 1),
            self.corner(i + 1, j, -1, 1),
            self.corner(i + 1, j + 1, -1, -1),
            self.corner(i, j + 1, 1, -1),
        ]
    }
    /// The four nodes round a cell, and their heights.
    pub fn cell(&self, i: i32, j: i32) -> [P2; 4] {
        [self.node(i, j), self.node(i + 1, j), self.node(i + 1, j + 1), self.node(i, j + 1)]
    }
    pub fn heights(&self, i: i32, j: i32) -> [f64; 4] {
        [self.height(i, j), self.height(i + 1, j), self.height(i + 1, j + 1), self.height(i, j + 1)]
    }
    /// Streets exist beside blocks, unless both sides belong to the same merged block.
    pub fn street_i(&self, i: i32, j: i32) -> bool {
        (self.built(i - 1, j) || self.built(i, j)) && !self.same([i - 1, j], [i, j])
    }
    pub fn street_j(&self, i: i32, j: i32) -> bool {
        (self.built(i, j - 1) || self.built(i, j)) && !self.same([i, j - 1], [i, j])
    }
    /// Outline of merged cells, set back from the streets round it.
    pub fn outline(&self, i: i32, j: i32, m: i32, n: i32) -> Vec<P2> {
        if m * n == 1 {
            return self.quad(i, j).to_vec();
        }
        let mut pts = Vec::new();
        for q in 0..m {
            pts.push((self.node(i + q, j), self.wj[j as usize]));
        }
        for q in 0..n {
            pts.push((self.node(i + m, j + q), self.wi[(i + m) as usize]));
        }
        for q in (1..=m).rev() {
            pts.push((self.node(i + q, j + n), self.wj[(j + n) as usize]));
        }
        for q in (1..=n).rev() {
            pts.push((self.node(i, j + q), self.wi[i as usize]));
        }
        set_back(&pts, 0.25)
    }
}

/// Moves every corner in along its mitre; each edge has its own distance. Copes with the gentle curves of merged cells.
pub fn set_back(pts: &[(P2, f64)], flat: f64) -> Vec<P2> {
    let n = pts.len();
    let normal = |a: P2, b: P2| {
        let l = or1(dist2(b, a));
        [(b[1] - a[1]) / l, -(b[0] - a[0]) / l]
    };
    (0..n)
        .map(|q| {
            let ((before, d1), (p, d2), (after, _)) = (pts[(q + n - 1) % n], pts[q], pts[(q + 1) % n]);
            let (a, b) = (normal(before, p), normal(p, after));
            let (det, c) = (a[0] * b[1] - a[1] * b[0], a[0] * b[0] + a[1] * b[1]);
            if det.abs() < flat {
                let d = d1.max(d2) / (1.0 + c);
                [p[0] - (a[0] + b[0]) * d, p[1] - (a[1] + b[1]) * d]
            } else {
                [p[0] - (d1 * b[1] - d2 * a[1]) / det, p[1] - (d2 * a[0] - d1 * b[0]) / det]
            }
        })
        .collect()
}

/// Distances between lines: random ones from lo to hi until they reach the total.
pub fn spaced(rng: &mut Rng, total: f64, lo: f64, hi: f64) -> Vec<f64> {
    let (mut o, mut s) = (Vec::new(), 0.0);
    while s < total {
        let v = rng.range(lo, hi);
        o.push(v);
        s += v;
    }
    o
}

/// Height inside a four-cornered cell, blended from its corners.
pub fn slope_in(q: [P2; 4], h: [f64; 4]) -> impl Fn(f64, f64) -> f64 + Clone {
    let [a, b, c, d] = q;
    move |x, z| {
        let (mut u, mut v) = (0.5, 0.5);
        for _ in 0..4 {
            let at =
                |k: usize| a[k] * (1.0 - u) * (1.0 - v) + b[k] * u * (1.0 - v) + c[k] * u * v + d[k] * (1.0 - u) * v;
            let (px, pz) = (at(0) - x, at(1) - z);
            let du = |k: usize| (b[k] - a[k]) * (1.0 - v) + (c[k] - d[k]) * v;
            let dv = |k: usize| (d[k] - a[k]) * (1.0 - u) + (c[k] - b[k]) * u;
            let (ux, uz, vx, vz) = (du(0), du(1), dv(0), dv(1));
            let det = or1(ux * vz - uz * vx);
            u = clamp(u - (px * vz - pz * vx) / det, -0.3, 1.3);
            v = clamp(v - (ux * pz - uz * px) / det, -0.3, 1.3);
        }
        u = clamp(u, 0.0, 1.0);
        v = clamp(v, 0.0, 1.0);
        h[0] * (1.0 - u) * (1.0 - v) + h[1] * u * (1.0 - v) + h[2] * u * v + h[3] * (1.0 - u) * v
    }
}

//! The street grid on the two banks of the river: its nodes, merged blocks, landmark sites and bridges.

use super::River;
use crate::landmarks::Bridge;
use crate::prelude::*;

/// The streets on one side of the river. Column 0 runs along the water.
#[derive(Clone, Debug)]
pub struct Bank {
    /// which columns are avenues
    avenues: Vec<bool>,
    rows: usize,
    /// crossings of columns and rows
    nodes: Vec<P2>,
    /// Cells that form one block have a number in common; 0 for a cell on its own.
    region: Vec<i32>,
}
impl Bank {
    /// Number of columns.
    pub fn columns(&self) -> usize {
        self.avenues.len()
    }
    pub fn avenue(&self, j: usize) -> bool {
        self.avenues[j]
    }
    /// Half the width of a column.
    pub fn half(&self, j: usize) -> f64 {
        match j {
            _ if self.avenues[j] => 13.0,
            0 => 7.5,
            _ => 6.5,
        }
    }
    /// Where column j meets row k.
    pub fn node(&self, j: usize, k: usize) -> P2 {
        self.nodes[j * self.rows + k]
    }
    pub fn region(&self, j: usize, k: usize) -> i32 {
        self.region[j * self.rows + k]
    }
    /// Whether two cells belong to the same block.
    pub fn joined(&self, a: [usize; 2], b: [usize; 2]) -> bool {
        self.region(a[0], a[1]) > 0 && self.region(a[0], a[1]) == self.region(b[0], b[1])
    }
    /// Whether a cell is the first of its block.
    pub fn first(&self, j: usize, k: usize) -> bool {
        !(j > 0 && self.joined([j - 1, k], [j, k]) || k > 0 && self.joined([j, k - 1], [j, k]))
    }
    /// Directions of both arms of the column or the row that passes a crossing. At the edge of the grid one is missing;
    /// the opposite of the other stands for it.
    pub fn arms(&self, [j, k]: [usize; 2], column: bool) -> [P2; 2] {
        let (i, n) = if column { (k, self.rows) } else { (j, self.columns()) };
        let arm = |i| unit(self.node(j, k), if column { self.node(j, i) } else { self.node(i, k) });
        let back = i.checked_sub(1).map(arm);
        let ahead = (i + 1 < n).then(|| arm(i + 1));
        let opposite = |e: Option<P2>| e.map(|e| [-e[0], -e[1]]);
        [back.or(opposite(ahead)), ahead.or(opposite(back))].map(Option::unwrap_or_default)
    }
    fn mark(&mut self, j: usize, k: usize, id: i32) {
        self.region[j * self.rows + k] = id;
    }
}

/// A block kept for a landmark or a park.
#[derive(Clone, Copy, Debug)]
pub struct Reserved {
    pub kind: &'static str,
    /// how many cells it has away from the river and along it
    pub cells: [usize; 2],
    id: i32,
}

/// A row that a bridge carries across the river.
#[derive(Clone, Debug)]
pub struct Crossing {
    pub kind: Bridge,
    row: usize,
    /// where the row lies
    pub z: f64,
    /// where it meets the roads along the west bank and along the east bank
    pub a: P2,
    pub b: P2,
    pub deck: Line,
}
impl Crossing {
    /// The strip that the bridge covers.
    pub fn strip(&self) -> Straight {
        Straight { a: self.a, b: self.b, w: 13.8 }
    }
}

/// The street grid of the river city.
#[derive(Clone)]
pub struct RiverGrid {
    pub river: River,
    /// west and east
    pub banks: Vec<Bank>,
    pub rows: Vec<f64>,
    /// which rows are avenues
    pub avenues: Vec<bool>,
    pub crossings: Vec<Crossing>,
    /// the expressway and the railway
    pub road: Line,
    pub track: Line,
    reserved: Vec<Reserved>,
}

/// What is reserved: kind, x and z, cells, and how much further than usual to look for room. The city may be built as
/// its mirror image.
const SITES: [(&str, P2, [usize; 2], f64); 13] = [
    ("wheel", [210.0, 190.0], [1, 2], 1.0),
    ("park", [760.0, 60.0], [3, 4], 2.0),
    ("tower", [-420.0, -330.0], [2, 2], 1.5),
    ("stadium", [-1010.0, -330.0], [3, 3], 2.0),
    ("dome", [-300.0, 60.0], [2, 1], 1.5),
    ("crown", [470.0, -480.0], [1, 1], 1.0),
    ("twist", [640.0, -700.0], [1, 1], 1.0),
    ("halo", [-560.0, -1080.0], [1, 1], 1.0),
    ("basalt", [1000.0, -1300.0], [1, 1], 2.0),
    ("square", [-250.0, -620.0], [1, 1], 1.0),
    ("park", [-1250.0, -1250.0], [2, 3], 2.0),
    ("park", [330.0, -1500.0], [2, 2], 2.0),
    ("park", [-560.0, 760.0], [2, 2], 2.0),
];
/// Bridges, in the order in which they choose their rows.
const BRIDGES: [(f64, Bridge); 6] = [
    (-430.0, Bridge::Suspension),
    (560.0, Bridge::Arch),
    (-740.0, Bridge::Cable),
    (-1900.0, Bridge::Arch),
    (1150.0, Bridge::Girder),
    (-2900.0, Bridge::Girder),
];

/// Distances of the columns from the water. Blocks are larger further out.
fn columns(rng: &mut Rng) -> Vec<f64> {
    let (mut d, mut columns) = (31.0, vec![31.0]);
    while d < 4700.0 {
        d += rng.range(78.0, 122.0) * if d > 1500.0 { 1.7 } else { 1.0 };
        columns.push(d);
    }
    columns
}
/// Where the rows lie, from south to north.
fn rows(rng: &mut Rng) -> Vec<f64> {
    let (mut z, mut rows) = (1950.0, Vec::new());
    while z > -5200.0 {
        rows.push(z);
        let far = !(-2300.0..=1500.0).contains(&z);
        z -= rng.range(72.0, 112.0) * if far { 1.7 } else { 1.0 };
    }
    rows
}

impl RiverGrid {
    /// Only the river, without streets.
    pub fn of(river: River) -> Self {
        let (road, track) = (Rc::new(river.expressway()), Rc::new(river.railway()));
        Self {
            river,
            banks: Vec::new(),
            rows: Vec::new(),
            avenues: Vec::new(),
            crossings: Vec::new(),
            road,
            track,
            reserved: Vec::new(),
        }
    }
    /// Draws the streets, and sets blocks aside for landmarks and parks.
    pub(super) fn draw(rng: &mut Rng, river: River, tuned: bool) -> Self {
        let mut g = Self::of(river);
        let columns = [-1.0, 1.0].map(|s| (s, columns(rng)));
        g.rows = rows(rng);
        g.avenues = (0..g.rows.len()).map(|k| k % 6 == 3).collect();
        g.banks = columns.iter().map(|(s, d)| g.bank(*s, d)).collect();
        g.set_aside(rng, tuned);
        g.build_bridges();
        g
    }
    /// The bank on side s, with columns d metres from the water.
    fn bank(&self, s: f64, d: &[f64]) -> Bank {
        let nodes: Vec<P2> = d.iter().flat_map(|&d| self.rows.iter().map(move |&z| self.meet(s, d, z))).collect();
        let avenues = (0..d.len()).map(|j| j % 4 == 2).collect();
        Bank { avenues, rows: self.rows.len(), region: vec![0; nodes.len()], nodes }
    }
    /// Where a column d metres from the water meets the row at z. Rows bend so that they leave the bank at right angles.
    fn meet(&self, s: f64, d: f64, z: f64) -> P2 {
        self.river.at(s, d, z - s * self.river.df(z, 130.0) * 190.0 * (1.0 - exp(-d / 190.0)))
    }
    /// Half the width of a row.
    pub fn half(&self, k: usize) -> f64 {
        if self.avenues[k] {
            13.0
        } else {
            6.5
        }
    }
    /// What was reserved under this number.
    pub fn reserved(&self, region: i32) -> Option<&Reserved> {
        self.reserved.iter().find(|r| r.id == region)
    }

    /// Whether a spot lies in the river, or within m metres of its banks.
    pub fn over_water(&self, x: f64, z: f64, m: f64) -> bool {
        let r = &self.river;
        let g = r.df(z, 0.0);
        (x - r.f(z, 0.0)).abs() < (r.hw(z) + m) * (1.0 + g * g).sqrt()
    }
    /// The expressway and the railway, each with the distance from its middle at which something is m metres beside it.
    fn lines(&self, m: f64) -> [(&Path, f64); 2] {
        [(&self.road, 17.0 + m), (&self.track, 10.0 + m)]
    }
    /// Whether the expressway or the railway passes within m metres of a polygon. Looks at a few spots only, so that a
    /// line can slip through a large block.
    pub fn blocked(&self, p: &[P2], m: f64) -> bool {
        let c = centroid(p);
        self.lines(m).iter().any(|(line, w)| {
            let far = line.dist(c[0], c[1]);
            far < *w
                || far < w + 60.0
                    && (0..p.len()).any(|i| {
                        [0.0, 0.33, 0.66].iter().any(|&t| {
                            let q = mix2(p[i], p[(i + 1) % p.len()], t);
                            line.dist(q[0], q[1]) < *w
                        })
                    })
        })
    }
    /// Whether one of them runs through a block of any size.
    fn crossed(&self, p: &[P2]) -> bool {
        self.lines(0.0).iter().any(|(line, w)| {
            let around = grow(p, *w);
            line.p.iter().any(|q| inside_any(&around, q[0], q[2]))
        })
    }

    /// Outline of a block of m by n cells, set back from the streets round it.
    pub fn outline(&self, bank: &Bank, [j, k]: [usize; 2], [m, n]: [usize; 2]) -> Vec<P2> {
        let mut pts = Vec::with_capacity(2 * (m + n));
        // each corner with half the width of the street that starts there
        pts.extend((0..m).map(|i| (bank.node(j + i, k), self.half(k))));
        pts.extend((0..n).map(|i| (bank.node(j + m, k + i), bank.half(j + m))));
        pts.extend((1..=m).rev().map(|i| (bank.node(j + i, k + n), self.half(k + n))));
        pts.extend((1..=n).rev().map(|i| (bank.node(j, k + i), bank.half(j))));
        let (mut p, mut w): (Vec<P2>, Vec<f64>) = pts.into_iter().unzip();
        if poly_area(&p) < 0.0 {
            p.reverse();
            w.reverse();
            w.rotate_left(1);
        }
        if m * n == 1 {
            inset_each(&p, &w)
        } else {
            set_back(&p.into_iter().zip(w).collect::<Vec<_>>(), 0.2)
        }
    }

    /// Reserves landmarks, parks and small parks, and joins some blocks to long ones.
    fn set_aside(&mut self, rng: &mut Rng, tuned: bool) {
        let mirror = if !tuned && rng.chance(0.5) { -1.0 } else { 1.0 };
        for (kind, at, cells, search) in SITES {
            self.reserve(kind, [mirror * at[0], at[1]], cells, search);
        }
        for _ in 0..26 {
            let s = if rng.chance(0.5) { 1.0 } else { -1.0 };
            let at = [s * rng.range(200.0, 1500.0), rng.range(-2300.0, 1000.0)];
            self.reserve("pocket", at, [1, 1], 1.0);
        }
        let mut id = self.reserved.len() as i32 + 1;
        for bank in &mut self.banks {
            for j in 0..bank.columns() - 1 {
                for k in 0..self.rows.len() - 2 {
                    let single = |k| bank.region(j, k) == 0;
                    if rng.chance(0.13) && single(k) && single(k + 1) && !self.avenues[k + 1] {
                        bank.mark(j, k, id);
                        bank.mark(j, k + 1, id);
                        id += 1;
                    }
                }
            }
        }
    }
    /// Reserves the free block nearest to a spot, on the bank where that lies.
    fn reserve(&mut self, kind: &'static str, at: P2, [m, n]: [usize; 2], search: f64) {
        let side = usize::from(at[0] > 0.0);
        let bank = &self.banks[side];
        let mut best: Option<(f64, [usize; 2])> = None;
        for k in 0..self.rows.len() - n {
            for j in 0..bank.columns() - m {
                let (a, b) = (bank.node(j, k), bank.node(j + m, k + n));
                let d = hypot((a[0] + b[0]) / 2.0 - at[0], (a[1] + b[1]) / 2.0 - at[1]);
                if d > 420.0 * search || best.is_some_and(|b| d > b.0) {
                    continue;
                }
                let free = (0..n).all(|q| (0..m).all(|p| bank.region(j + p, k + q) == 0));
                // no line may run through the stands, which fill the whole block
                let clear = |p: &[P2]| !self.blocked(p, 2.0) && (kind != "stadium" || !self.crossed(p));
                if free && clear(&self.outline(bank, [j, k], [m, n])) {
                    best = Some((d, [j, k]));
                }
            }
        }
        let Some((_, [j, k])) = best else { return };
        let id = self.reserved.len() as i32 + 1;
        for q in 0..n {
            for p in 0..m {
                self.banks[side].mark(j + p, k + q, id);
            }
        }
        self.reserved.push(Reserved { kind, cells: [m, n], id });
    }
    /// Bridges sit on rows, which become avenues.
    fn build_bridges(&mut self) {
        for (z, kind) in BRIDGES {
            let far = |k: &usize| (self.rows[*k] - z).abs();
            let Some(row) = (0..self.rows.len()).min_by(|a, b| far(a).total_cmp(&far(b))) else { return };
            if self.crossings.iter().any(|c| c.row == row) {
                continue;
            }
            self.avenues[row] = true;
            let (a, b) = (self.banks[0].node(0, row), self.banks[1].node(0, row));
            let deck = (0..=24)
                .map(|i| {
                    let t = i as f64 / 24.0;
                    let rise = sin(PI * t);
                    up(mix2(a, b, t), 0.1 + 8.0 * (rise * rise))
                })
                .collect();
            self.crossings.push(Crossing { kind, row, z: self.rows[row], a, b, deck: Rc::new(Path::new(deck)) });
            // an avenue does not run through a long block
            let kept = self.reserved.len() as i32;
            for bank in &mut self.banks {
                for j in 0..bank.columns().min(40) {
                    if row > 0 && bank.region(j, row) > kept && bank.joined([j, row - 1], [j, row]) {
                        bank.mark(j, row, 0);
                    }
                }
            }
        }
    }
}

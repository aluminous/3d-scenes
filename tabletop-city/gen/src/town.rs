//! Where the town of a place lies: street grids that follow the shore, blocks kept for landmarks, and blocks that are
//! left out or merged.

use crate::lay::{ROAD_D, ROAD_W};
use crate::prelude::*;

/// A grid whose nodes near a quay slide onto the waterfront road, so that its blocks follow the shore.
pub fn shore_grid(cx: &Ctx, plan: GridPlan) -> Grid {
    let mut g = Grid::new(Rc::new(plan));
    if !g.plan.no_shore {
        for (p, on_road) in g.p.iter_mut().zip(&mut g.on_road) {
            if let Some(q) = onto_road(cx, *p) {
                *p = q;
                *on_road = true;
            }
        }
    }
    g.state = g.cells().map(|(i, j)| ground_for(cx, &g, i, j)).collect();
    g
}
/// Where a node slides if the waterfront road passes close to it.
fn onto_road(cx: &Ctx, p: P2) -> Option<P2> {
    let mut d = cx.d.at(p[0], p[1]);
    if cx.coast(p[0], p[1]) != Coast::Low || (d - ROAD_D).abs() >= 38.0 {
        return None;
    }
    let mut q = p;
    for _ in 0..3 {
        let n = cx.d.grad(q[0], q[1]);
        q = [q[0] + n[0] * (ROAD_D - d), q[1] + n[1] * (ROAD_D - d)];
        d = cx.d.at(q[0], q[1]);
    }
    ((d - ROAD_D).abs() < 3.0).then_some(q)
}
/// Whether a cell can be built on, see `Grid::state`.
fn ground_for(cx: &Ctx, g: &Grid, i: i32, j: i32) -> CellState {
    let (q, o) = (g.cell(i, j), &g.plan);
    let c = centroid(&q);
    if poly_area(&q) < o.min_area || !(o.inside)(c[0], c[1]) {
        return CellState::Open;
    }
    let shore = |p: P2| cx.d.at(p[0], p[1]);
    let edges = (0..4).flat_map(|a| [0.0, 0.5].map(|t| shore(mix2(q[a], q[(a + 1) % 4], t))));
    let (lo, hi) = edges.chain([shore(c)]).fold((1e9f64, -1e9f64), |(lo, hi), d| (lo.min(d), hi.max(d)));
    if o.no_shore {
        return if lo > 0.0 { CellState::Built } else { CellState::Open };
    }
    let wild = |p: &P2| cx.coast(p[0], p[1]) != Coast::Low && shore(*p) < 84.0;
    if (lo < 84.0 && (q.iter().any(wild) || wild(&c))) || hi < ROAD_D + ROAD_W + 26.0 {
        CellState::Open
    } else if lo > ROAD_D + ROAD_W + 5.0 {
        CellState::Built
    } else {
        CellState::Cut
    }
}

/// Cells that could be kept for a landmark.
struct Offer {
    /// how far they are from the spot asked for
    q: f64,
    grid: usize,
    i: i32,
    j: i32,
    /// height of neighbours that were levelled before and share a corner
    h: Option<f64>,
}
impl Ctx {
    /// Keeps m by n cells near a spot for a landmark, and levels them unless it follows the slope.
    pub fn reserve(&mut self, kind: &'static str, at: P2, m: i32, n: i32, wish: Wish) -> Option<Site> {
        let Offer { grid, i, j, h, .. } = self.offer(at, m, n, &wish)?;
        let nodes = corners_of(&self.grids[grid], i, j, m, n);
        let pts: Vec<P2> = nodes.iter().map(|&k| self.grids[grid].p[k]).collect();
        let mean = |axis: usize| pts.iter().fold(0.0, |s, p| s + p[axis]) / pts.len() as f64;
        let c = [mean(0), mean(1)];
        let h = (!wish.drape).then(|| h.unwrap_or_else(|| self.level_for(&pts, &wish)));
        if let Some(h) = h.filter(|h| *h > 0.3 || pts.iter().any(|p| self.relief(p[0], p[1]) > 0.3)) {
            let r = pts.iter().fold(f64::NEG_INFINITY, |r, p| r.max(dist2(*p, c))) + 6.0;
            self.flats.push(Flat { x: c[0], z: c[1], r, h });
        }
        let id = self.new_region();
        let site = Site { kind, i, j, m, n, id, c, wish, h };
        let g = Rc::make_mut(&mut self.grids[grid]);
        for (s, t) in block(m, n) {
            if let Some(c) = g.cell_id(i + s, j + t) {
                g.region[c] = id;
            }
        }
        if let Some(h) = h {
            g.levels.extend(nodes.into_iter().map(|k| (k, h)));
        }
        g.special.push(site.clone());
        Some(site)
    }
    /// The free cells closest to a spot.
    fn offer(&self, at: P2, m: i32, n: i32, wish: &Wish) -> Option<Offer> {
        let mut best: Option<Offer> = None;
        for (grid, g) in self.grids.iter().enumerate() {
            if wish.grid.is_some_and(|only| only != grid) {
                continue;
            }
            let step = if wish.grid.is_some() { g.plan.join.max(1) } else { 1 };
            for i in (0..=g.ni - m).step_by(step) {
                // the main streets of an old town stay open
                if g.plan.old && (1..m).any(|s| g.av_i[(i + s) as usize]) {
                    continue;
                }
                for j in 0..=g.nj - n {
                    let q = dist2(mid(g.node(i, j), g.node(i + m, j + n)), at);
                    if q > best.as_ref().map_or(wish.reach, |b| b.q) || !self.free(g, i, j, m, n, wish) {
                        continue;
                    }
                    if let Ok(h) = self.shared_level(g, &corners_of(g, i, j, m, n), wish) {
                        best = Some(Offer { q, grid, i, j, h });
                    }
                }
            }
        }
        best
    }
    fn free(&self, g: &Grid, i: i32, j: i32, m: i32, n: i32, wish: &Wish) -> bool {
        let empty = |c: usize| g.is_free(c);
        block(m, n).all(|(s, t)| g.cell_id(i + s, j + t).is_some_and(empty))
            && (wish.over || !self.blocked(&g.outline(i, j, m, n), 2.0))
    }
    /// Levelled lots that share a corner share one height: gives it if there is one, or an error if it does not suit.
    fn shared_level(&self, g: &Grid, nodes: &[usize], wish: &Wish) -> Result<Option<f64>, ()> {
        let set: Vec<f64> = nodes.iter().filter_map(|k| g.levels.get(k).copied()).collect();
        let Some(&h) = set.first().filter(|_| !wish.drape) else { return Ok(None) };
        let pts: Vec<P2> = nodes.iter().map(|&k| g.p[k]).collect();
        let most = if wish.h.is_none() { 7.0 } else { 0.35 };
        let suits = set.iter().all(|v| (v - h).abs() <= 0.01) && (self.level_for(&pts, wish) - h).abs() <= most;
        suits.then_some(Some(h)).ok_or(())
    }
    /// The height to level a lot to.
    fn level_for(&self, pts: &[P2], wish: &Wish) -> f64 {
        let mean = || pts.iter().fold(0.0, |s, p| s + self.relief(p[0], p[1])) / pts.len() as f64;
        wish.h.unwrap_or_else(mean).max(0.0)
    }
    /// A number for a block that is merged from several cells or kept for something.
    fn new_region(&mut self) -> i32 {
        self.regions += 1;
        self.regions
    }
}
/// The cells of a block, counted from its first.
fn block(m: i32, n: i32) -> impl Iterator<Item = (i32, i32)> {
    (0..m).flat_map(move |s| (0..n).map(move |t| (s, t)))
}
/// Numbers of all nodes of a block of m by n cells.
fn corners_of(g: &Grid, i: i32, j: i32, m: i32, n: i32) -> Vec<usize> {
    block(m + 1, n + 1).map(|(s, t)| g.node_id(i + s, j + t)).collect()
}

/// Gives all nodes their heights, leaves out blocks that would be too steep or stand alone, and merges some.
pub fn settle_grids(rng: &mut Rng, cx: &mut Ctx) {
    let mut grids = std::mem::take(&mut cx.grids);
    for g in &mut grids {
        let g = Rc::make_mut(g);
        for (h, p) in g.h.iter_mut().zip(&g.p) {
            let flat = cx.d.at(p[0], p[1]) < 60.0 && cx.coast(p[0], p[1]) == Coast::Low;
            *h = if flat { 0.0 } else { cx.relief(p[0], p[1]).max(0.0) as f32 };
        }
        for (&k, &h) in &g.levels {
            g.h[k] = h as f32;
        }
        leave_out_steep(g, cx.facts.steep);
        if !g.plan.old {
            leave_out_lonely(g);
        }
        if !g.plan.no_long {
            merge_pairs(g, rng, cx);
        }
        if g.plan.join > 1 {
            merge_rows(g, cx);
        }
    }
    cx.grids = grids;
}
fn leave_out_steep(g: &mut Grid, steep: f64) {
    for (c, (i, j)) in g.cells().enumerate() {
        let (q, h) = (g.cell(i, j), g.heights(i, j));
        let slope = |a: usize| (h[a] - h[(a + 1) % 4]).abs() / dist2(q[a], q[(a + 1) % 4]);
        if g.region[c] == 0 && (0..4).any(|a| slope(a) > steep) {
            g.state[c] = CellState::Open;
        }
    }
}
fn leave_out_lonely(g: &mut Grid) {
    for _ in 0..2 {
        for (c, (i, j)) in g.cells().enumerate() {
            let around = [[1, 0], [-1, 0], [0, 1], [0, -1]];
            if g.region[c] == 0 && around.iter().filter(|[a, b]| g.built(i + a, j + b)).count() < 2 {
                g.state[c] = CellState::Open;
            }
        }
    }
}
/// Makes some blocks on level ground twice as long.
fn merge_pairs(g: &mut Grid, rng: &mut Rng, cx: &mut Ctx) {
    for (i, j) in g.cells() {
        let (Some(a), Some(b)) = (g.cell_id(i, j), g.cell_id(i, j + 1)) else { continue };
        let free = [a, b].iter().all(|&c| g.is_free(c)) && !g.av_j[j as usize + 1];
        let level = || g.heights(i, j).iter().chain(&g.heights(i, j + 1)).all(|h| *h < 0.05);
        if free && level() && rng.chance(0.13) {
            let id = cx.new_region();
            g.span.insert(id, [1, 2]);
            g.region[a] = id;
            g.region[b] = id;
        }
    }
}
/// Merges the narrow cells of an old town into blocks.
fn merge_rows(g: &mut Grid, cx: &mut Ctx) {
    let join = g.plan.join;
    for j in 0..g.nj {
        for i in (0..=g.ni - join as i32).step_by(join) {
            let cells: Vec<usize> = (i..i + join as i32).filter_map(|i| g.cell_id(i, j)).collect();
            if cells.iter().all(|&c| g.is_free(c)) {
                let id = cx.new_region();
                g.span.insert(id, [join as i32, 1]);
                for c in cells {
                    g.region[c] = id;
                }
            }
        }
    }
}

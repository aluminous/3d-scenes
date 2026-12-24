//! Lays out a place: its relief, street grids that follow the shore, blocks kept for landmarks, and the ground under
//! and between the streets.

use crate::blocks::{lay_blocks, lay_shores};
use crate::landmarks::{bridge, Bridge, BridgePlan};
use crate::lines::lift_lines;
use crate::prelude::*;
use crate::streets::lay_streets;
use crate::wild::{clear_air, clear_views, mend_ground, plant_wild};

/// Waterfront road: distance of its centre from the quay, and half its width.
pub const ROAD_D: f64 = 31.0;
pub const ROAD_W: f64 = 7.5;

/// Rasters that also cover the open country and the sea.
const WIDE: Frame = Frame(-4352.0, -4752.0, 16.0, 545, 545);
/// Rasters that only cover the town and what lies around it.
const TOWN: Frame = Frame(-2688.0, -3088.0, 16.0, N, N);
const N: usize = 337;

/// Builds any place but the river city.
pub fn build_place(id: PlaceId, seed: f64) -> (City, Ctx) {
    step!("buildPlace", begin(id, seed));
    let (mut city, mut cx) = begin(id, seed);
    let place = cx.place.clone();
    place.lines(&mut city, &mut cx);
    cx.grids = place.grids().into_iter().map(|plan| Rc::new(shore_grid(&cx, plan))).collect();
    place.reserve(&mut city, &mut cx);
    settle_grids(&mut city.rng, &mut cx);
    let heights = mark_blocks(&mut cx);
    mark_quays(&mut cx);
    cx.land = Some(raster_ground(&cx, heights));

    lift_lines(&mut cx);
    lay_streets(&mut city, &mut cx);
    place.bridges(&mut city, &cx);
    lay_shores(&mut city, &mut cx);
    lay_blocks(&mut city, &cx);
    place.build(&mut city, &cx);
    plant_wild(&mut city, &cx);
    turn_to_palms(&mut city, cx.facts.palms);
    mend_ground(&city, &mut cx);
    if let Some(v) = city.views.get_mut("downtown") {
        // far enough back for the tallest spire
        v.target[1] += 52.0;
        v.dist = 880.0;
        v.el = 0.26;
    }
    clear_views(&mut city, &cx);
    clear_air(&city, &mut cx);
    (city, cx)
}
/// The layout of a place with its shores and its relief. Nothing is built yet.
fn begin(id: PlaceId, seed: f64) -> (City, Ctx) {
    let mut rng = Rng::new(seed + 7919.0 * (1.0 + id as u8 as f64));
    let mut cx = Ctx::new(crate::places::make(id, &mut rng, seed == DEFAULT_SEED));
    let mut city = City::new(id, seed, rng);
    city.sea = cx.facts.sea;
    let (d, t, shores) = make_shore(&cx.place.loops(), WIDE);
    cx.d = d;
    cx.t = t;
    cx.shores = shores.into_iter().map(Rc::new).collect();
    (city, cx)
}
/// All conifers and a share of the other trees become palms.
fn turn_to_palms(city: &mut City, share: f64) {
    if share == 0.0 {
        return;
    }
    for t in &mut city.trees {
        if t.kind == CONIFER || (t.r * 7.7) % 1.0 < share {
            t.kind = PALM;
        }
    }
}

// ── Street grids

/// A grid whose nodes near a quay slide onto the waterfront road, so that its blocks follow the shore.
fn shore_grid(cx: &Ctx, plan: GridPlan) -> Grid {
    let mut g = Grid::new(Rc::new(plan));
    if !g.plan.no_shore {
        for (p, on_road) in g.p.iter_mut().zip(&mut g.on_road) {
            if let Some(q) = onto_road(cx, *p) {
                *p = q;
                *on_road = true;
            }
        }
    }
    g.st = g.cells().map(|(i, j)| ground_for(cx, &g, i, j)).collect();
    g
}
/// Where a node slides if the waterfront road passes close to it.
fn onto_road(cx: &Ctx, p: P2) -> Option<P2> {
    let mut d = cx.d.at(p[0], p[1]);
    if cx.t.near(p[0], p[1]) != 0.0 || (d - ROAD_D).abs() >= 38.0 {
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
/// Whether a cell can be built on, see `Grid::st`.
fn ground_for(cx: &Ctx, g: &Grid, i: i32, j: i32) -> i8 {
    let (q, o) = (g.cell(i, j), &g.plan);
    let c = centroid(&q);
    if poly_area(&q) < o.min_area || !(o.inside)(c[0], c[1]) {
        return 0;
    }
    let shore = |p: P2| cx.d.at(p[0], p[1]);
    let edges = (0..4).flat_map(|a| [0.0, 0.5].map(|t| shore(mix2(q[a], q[(a + 1) % 4], t))));
    let (lo, hi) = edges.chain([shore(c)]).fold((1e9f64, -1e9f64), |(lo, hi), d| (lo.min(d), hi.max(d)));
    if o.no_shore {
        return i8::from(lo > 0.0);
    }
    let wild = |p: &P2| cx.t.near(p[0], p[1]) != 0.0 && shore(*p) < 84.0;
    if (lo < 84.0 && (q.iter().any(wild) || wild(&c))) || hi < ROAD_D + ROAD_W + 26.0 {
        0
    } else if lo > ROAD_D + ROAD_W + 5.0 {
        1
    } else {
        2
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
        let site = Site { kind, i, j, m, n, id, c, wish, h, side: 0 };
        let g = Rc::make_mut(&mut self.grids[grid]);
        for (s, t) in block(m, n) {
            if let Some(c) = g.c(i + s, j + t) {
                g.reg[c] = id;
            }
        }
        if let Some(h) = h {
            g.lv.extend(nodes.into_iter().map(|k| (k, h)));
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
        let empty = |c: usize| g.st[c] == 1 && g.reg[c] == 0;
        block(m, n).all(|(s, t)| g.c(i + s, j + t).is_some_and(empty))
            && (wish.over || !self.blocked(&g.outline(i, j, m, n), 2.0))
    }
    /// Levelled lots that share a corner share one height: gives it if there is one, or an error if it does not suit.
    fn shared_level(&self, g: &Grid, nodes: &[usize], wish: &Wish) -> Result<Option<f64>, ()> {
        let set: Vec<f64> = nodes.iter().filter_map(|k| g.lv.get(k).copied()).collect();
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
    block(m + 1, n + 1).map(|(s, t)| g.k(i + s, j + t)).collect()
}

/// Gives all nodes their heights, leaves out blocks that would be too steep or stand alone, and merges some.
fn settle_grids(rng: &mut Rng, cx: &mut Ctx) {
    let mut grids = std::mem::take(&mut cx.grids);
    for g in &mut grids {
        let g = Rc::make_mut(g);
        for (h, p) in g.h.iter_mut().zip(&g.p) {
            let flat = cx.d.at(p[0], p[1]) < 60.0 && cx.t.near(p[0], p[1]) == 0.0;
            *h = if flat { 0.0 } else { cx.relief(p[0], p[1]).max(0.0) as f32 };
        }
        for (&k, &h) in &g.lv {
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
        if g.reg[c] == 0 && (0..4).any(|a| slope(a) > steep) {
            g.st[c] = 0;
        }
    }
}
fn leave_out_lonely(g: &mut Grid) {
    for _ in 0..2 {
        for (c, (i, j)) in g.cells().enumerate() {
            let around = [[1, 0], [-1, 0], [0, 1], [0, -1]];
            if g.reg[c] == 0 && around.iter().filter(|[a, b]| g.built(i + a, j + b)).count() < 2 {
                g.st[c] = 0;
            }
        }
    }
}
/// Makes some blocks on level ground twice as long.
fn merge_pairs(g: &mut Grid, rng: &mut Rng, cx: &mut Ctx) {
    for (i, j) in g.cells() {
        let (Some(a), Some(b)) = (g.c(i, j), g.c(i, j + 1)) else { continue };
        let free = [a, b].iter().all(|&c| g.st[c] == 1 && g.reg[c] == 0) && !g.av_j[j as usize + 1];
        let level = || g.heights(i, j).iter().chain(&g.heights(i, j + 1)).all(|h| *h < 0.05);
        if free && level() && rng.chance(0.13) {
            let id = cx.new_region();
            g.span.insert(id, [1, 2]);
            g.reg[a] = id;
            g.reg[b] = id;
        }
    }
}
/// Merges the narrow cells of an old town into blocks.
fn merge_rows(g: &mut Grid, cx: &mut Ctx) {
    let join = g.plan.join;
    for j in 0..g.nj {
        for i in (0..=g.ni - join as i32).step_by(join) {
            let cells: Vec<usize> = (i..i + join as i32).filter_map(|i| g.c(i, j)).collect();
            if cells.iter().all(|&c| g.st[c] == 1 && g.reg[c] == 0) {
                let id = cx.new_region();
                g.span.insert(id, [join as i32, 1]);
                for c in cells {
                    g.reg[c] = id;
                }
            }
        }
    }
}

// ── The ground

/// Marks where blocks lie, see `Ctx::built`, and gives the heights of the streets there.
fn mark_blocks(cx: &mut Ctx) -> Field {
    let (mut built, mut heights) = (Field::new(TOWN, 0.0), Field::new(TOWN, 0.0));
    let blocks = || cx.grids.iter().flat_map(|g| g.cells().map(move |c| (g, c))).filter(|(g, (i, j))| g.built(*i, *j));
    for (g, (i, j)) in blocks() {
        let q = g.cell(i, j);
        let h = slope_in(q, g.heights(i, j));
        for (k, [x, z]) in points_in(&built, &q) {
            built.a[k] = 1.0;
            heights.a[k] = h(x, z) as f32;
        }
    }
    for (g, (i, j)) in blocks() {
        if (-1..=1).all(|a| (-1..=1).all(|b| g.built(i + a, j + b))) {
            continue;
        }
        let q = g.cell(i, j);
        let h = slope_in(q, g.heights(i, j));
        for (k, [x, z]) in points_in(&built, &grow(&q, 12.0)) {
            if built.a[k] == 0.0 && cx.d.at(x, z) > 4.0 {
                built.a[k] = 2.0;
                heights.a[k] = (h(x, z) - 0.3) as f32;
            }
        }
    }
    cx.built = built;
    heights
}
/// The points of a raster that lie in a convex polygon: their numbers and where they are.
fn points_in(f: &Field, p: &[P2]) -> Vec<(usize, P2)> {
    let range = |axis: usize, o: f64, n: usize| {
        let (lo, hi) =
            p.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), q| (lo.min(q[axis]), hi.max(q[axis])));
        ((lo - o) / f.cell).ceil().max(0.0) as i32..=((hi - o) / f.cell).floor().min(n as f64 - 1.0) as i32
    };
    let (across, along) = (range(0, f.x0, f.nx), range(1, f.z0, f.nz));
    along
        .flat_map(|j| across.clone().map(move |i| (i, j)))
        .map(|(i, j)| (j as usize * f.nx + i as usize, [f.x0 + i as f64 * f.cell, f.z0 + j as f64 * f.cell]))
        .filter(|(_, [x, z])| inside_poly(p, *x, *z))
        .collect()
}
/// Decides which stretches of shore are quays: those with blocks behind them, without short gaps or short pieces.
fn mark_quays(cx: &mut Ctx) {
    let mut shores = std::mem::take(&mut cx.shores);
    cx.quay = Field::new(WIDE, 90.0);
    for s in &mut shores {
        let s = Rc::make_mut(s);
        s.quay = vec![0; s.n];
        if s.own {
            continue;
        }
        let town = |i: i32, d: f64| {
            let p = s.at(i, d);
            cx.in_built(p[0], p[1])
        };
        let asked = |i: i32| {
            let p = s.at(i, 0.0);
            cx.place.quay(p[0], p[1])
        };
        let quay = |i: usize| s.kind[i] == 0 && (town(i as i32, 48.0) || town(i as i32, 64.0) || asked(i as i32));
        s.quay = (0..s.n).map(|i| u8::from(quay(i))).collect();
        flip_short(&mut s.quay, 0, 7);
        flip_short(&mut s.quay, 1, 6);
        for i in 0..s.n {
            let next = (i + 1) % s.n;
            if s.quay[i] > 0 && s.quay[next] > 0 {
                cx.quay.stamp(s.p[i], s.p[next], 90.0, |_| {});
            }
        }
    }
    cx.shores = shores;
}
/// Turns every run of `v` that is shorter than `len` into the opposite. The list goes round.
fn flip_short(u: &mut [u8], v: u8, len: usize) {
    let n = u.len();
    for i in 0..n {
        if u[i] != v || u[(i + n - 1) % n] == v {
            continue;
        }
        let run = (0..len).take_while(|l| u[(i + l) % n] == v).count();
        if run < len {
            for q in 0..run {
                u[(i + q) % n] = 1 - v;
            }
        }
    }
}
/// Heights of the ground: those of the streets where there are streets, the relief elsewhere, and a soft join.
fn raster_ground(cx: &Ctx, streets: Field) -> Land {
    let mut ground = streets;
    let (mut known, mut off, mut drop) = (vec![false; N * N], vec![0.0f32; N * N], vec![0u8; N * N]);
    let (x0, z0, cell) = (ground.x0, ground.z0, ground.cell);
    let at = |k: usize| (x0 + (k % N) as f64 * cell, z0 + (k / N) as f64 * cell);
    for k in 0..N * N {
        let (x, z) = at(k);
        let (h, paved) = (cx.relief(x, z), cx.paved(x, z));
        if cx.built.a[k] == 0.0 && !paved && !cx.on_quay(x, z, 46.0) {
            ground.a[k] = h as f32;
            continue;
        }
        known[k] = true;
        if cx.d.at(x, z) > 0.0 {
            off[k] = (ground.a[k] as f64 - h) as f32;
            drop[k] = u8::from(cx.built.a[k] != 2.0 || paved);
        } else {
            ground.a[k] = (cx.facts.sea - 9.0) as f32;
            drop[k] = 2;
        }
    }
    // the difference between streets and relief fades out over eight squares
    for s in 1..=8 {
        let mut next = Vec::new();
        for k in (1..N - 1).flat_map(|j| (1..N - 1).map(move |i| j * N + i)).filter(|k| !known[*k]) {
            let around = [k + 1, k - 1, k + N, k - N, k + N + 1, k + N - 1, k + 1 - N, k - 1 - N];
            let (n, sum) =
                around.into_iter().filter(|q| known[*q]).fold((0.0, 0.0), |(n, sum), q| (n + 1.0, sum + off[q] as f64));
            if n > 0.0 {
                next.push((k, sum / n));
            }
        }
        for (k, v) in next {
            known[k] = true;
            off[k] = v as f32;
            let (x, z) = at(k);
            let d = cx.d.at(x, z);
            if d > 0.0 {
                let share = v * (1.0 - smooth(0.0, 8.5, s as f64)) * smooth(0.0, 40.0, d) * cx.place.firm(x, z);
                ground.a[k] = (ground.a[k] as f64 + share) as f32;
            }
        }
    }
    Land { ground, drop, mend: vec![0; (N - 1) * (N - 1)], bed: None }
}

// ── Lines and bridges

/// Quick lookup of the distance to a railway or road; `keep` leaves out stretches in tunnels.
pub fn line_field(path: &Path, keep: impl Fn(P3) -> bool) -> Near {
    let mut f = Field::new(TOWN, 160.0);
    for w in path.p.windows(2) {
        if keep(w[1]) {
            f.stamp([w[0][0], w[0][2]], [w[1][0], w[1][2]], 160.0, |_| {});
        }
    }
    Near::Field(Rc::new(f))
}

/// How streets on both sides of the water are joined.
#[derive(Clone, Copy, Debug)]
pub struct Join {
    /// longest span
    pub max: f64,
    /// not only avenues
    pub any: bool,
    /// how high the deck rises
    pub rise: f64,
    pub s: f64,
}
impl Default for Join {
    fn default() -> Self {
        Self { max: 420.0, any: false, rise: 8.0, s: 1.0 }
    }
}
/// A bridge that was built.
#[derive(Clone, Debug)]
pub struct Link {
    pub deck: Line,
    /// its middle
    pub c: P3,
    pub len: f64,
    pub dir: P2,
}
/// Carries a street over the water: joins the two halves of a grid line that end on facing quays, nearest to (x, z).
pub fn join_bridge(city: &mut City, cx: &Ctx, x: f64, z: f64, kind: Bridge, o: Join) -> Option<Link> {
    step!("joinBridge", None);
    let (run, a, b) = facing_ends(cx, [x, z], &o)?;
    let (len, deck) = (dist2(a, b), Rc::new(span(cx, a, b, o.rise)));
    let w = if run.wide { cx.grids[run.grid].plan.wide } else { 7.0 };
    let (posts, piers) = (round(len / 3.0) as usize, round(len / 44.0).max(4.0) as usize);
    bridge(city, cx, &BridgePlan { kind, deck: deck.clone(), a, b, w: w + 0.5, s: o.s, posts, piers });
    city.street(deck.p.clone(), w, Street { av: run.wide, deck: true, ..Default::default() });
    Some(Link { c: deck.at(deck.len / 2.0), deck, len, dir: [(b[0] - a[0]) / len, (b[1] - a[1]) / len] })
}
/// The end of a street and, across the water, the start of its other half.
fn facing_ends<'a>(cx: &'a Ctx, at: P2, o: &Join) -> Option<(&'a Run, P2, P2)> {
    let twin = |r: &Run| cx.grids[r.grid].plan.twin;
    let mut best: Option<(f64, &Run, P2, P2)> = None;
    for (n, r) in cx.runs.iter().enumerate().filter(|(_, r)| r.b && (r.wide || o.any)) {
        for (k, s) in cx.runs.iter().enumerate() {
            let same_grid = s.grid == r.grid || (twin(s) && twin(r));
            if k == n || !s.a || !same_grid || s.dir_j != r.dir_j || s.q != r.q {
                continue;
            }
            let (Some(a), Some(b)) = (r.p.last(), s.p.first()) else { continue };
            let (a, b) = ([a[0], a[2]], [b[0], b[2]]);
            let (l, m) = (dist2(a, b), mid(a, b));
            if l > o.max || l < 50.0 || cx.d.at(m[0], m[1]) > 0.0 {
                continue;
            }
            let q = dist2(m, at);
            if best.is_none_or(|best| q < best.0) {
                best = Some((q, r, a, b));
            }
        }
    }
    best.map(|(_, r, a, b)| (r, a, b))
}
/// The course of a bridge between two spots on the shore.
pub fn span(cx: &Ctx, a: P2, b: P2, rise: f64) -> Path {
    let n = round(dist2(a, b) / 7.0).max(24.0) as usize;
    let p = (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            let s = sin(PI * t);
            [lerp(a[0], b[0], t), 0.08 + rise * (s * s), lerp(a[1], b[1], t)]
        })
        .collect();
    cx.gate(a[0], a[1], 40.0);
    cx.gate(b[0], b[1], 40.0);
    Path::new(p)
}

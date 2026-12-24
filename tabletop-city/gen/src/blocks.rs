//! What lies between the streets: waterfronts, level blocks, blocks on a slope.

use std::collections::HashSet;

use crate::landmarks::{landmark, Plot};
use crate::lay::{ROAD_D, ROAD_W};
use crate::prelude::*;
use crate::roads::unloop;

/// Quays, waterfront roads and what stands along them.
pub fn lay_shores(city: &mut City, cx: &mut Ctx) {
    step!("layShores");
    let decks = low_decks(city);
    let mut quays = Vec::new();
    for (number, shore) in cx.shores.iter().enumerate() {
        if shore.quay.iter().all(|v| *v == 0) {
            continue;
        }
        let front = Front { shore, number, decks: &decks };
        for i in (0..shore.n as i32).filter(|&i| front.quay(i)) {
            front.build(city, cx, i);
        }
        front.promenades(city, cx);
        front.roads(city, cx, &mut quays);
    }
    cx.quays = quays;
}
/// Bridges that reach the quays at the height of the street: quay walls and pavements leave room for them.
fn low_decks(city: &City) -> Vec<Straight> {
    let straight = |s: &Street| {
        let (a, b) = (s.p.first()?, s.p.last()?);
        let low = (a[1] - b[1]).abs() < 3.0 && a[1] < 3.0;
        low.then_some(Straight { a: [a[0], a[2]], b: [b[0], b[2]], w: s.w + 0.8 })
    };
    city.streets.iter().filter(|s| s.deck).filter_map(straight).collect()
}

/// The waterfront along one shore. Distances are measured inland from the line of the shore.
struct Front<'a> {
    shore: &'a Shore,
    number: usize,
    decks: &'a [Straight],
}
impl Front<'_> {
    fn on(&self, i: i32) -> bool {
        self.shore.quay[i.rem_euclid(self.shore.n as i32) as usize] > 0
    }
    /// Whether a quay runs from point i to the next.
    fn quay(&self, i: i32) -> bool {
        self.on(i) && self.on(i + 1)
    }
    /// A flat strip between two distances; above street level it leaves out the bridges.
    fn strip(&self, g: &mut Builder, i: i32, d: P2, y: f64, m: &Mat) {
        let s = self.shore;
        let p = orient(vec![s.at(i, d[0]), s.at(i, d[1]), s.at(i + 1, d[1]), s.at(i + 1, d[0])]);
        g.at(p[0][0], p[0][1]);
        if y > 0.0 {
            beside(&p, self.decks).iter().for_each(|q| g.cap(q, y, m));
        } else {
            g.cap(&p, y, m);
        }
    }
    /// A spot between point i and the next.
    fn spot(&self, i: i32, d: f64, t: f64) -> P2 {
        mix2(self.shore.at(i, d), self.shore.at(i + 1, d), t)
    }
    /// The line at one distance, cut where bridges cross it, see `parted`.
    fn pieces(&self, i: i32, d: f64) -> Vec<(f64, f64, bool)> {
        parted(self.shore.at(i, d), self.shore.at(i + 1, d), self.decks)
    }
    /// Wall, promenade and road between point i and the next.
    fn build(&self, city: &mut City, cx: &Ctx, i: i32) {
        let (s, sea, Mats { walk, grass, quay, .. }) = (self.shore, city.sea, city.mats);
        let (inland, a) = (s.normal(i), s.at(i, 0.0));
        let out = [-inland[0], -inland[1]];
        if hypot(a[0], a[1]) > 4200.0 {
            return;
        }
        let (work, g) = (cx.place.plain_quay(a[0], a[1]), city.g.at(a[0], a[1]));
        // a low wall stands on the edge
        for (t0, t1, under) in self.pieces(i, 0.0) {
            let top = if under { 0.0 } else { 1.3 };
            upright(g, self.spot(i, 0.0, t0), self.spot(i, 0.0, t1), [sea - 0.4, top], out, &quay);
            if !under {
                upright(g, self.spot(i, 1.4, t0), self.spot(i, 1.4, t1), [0.3, 1.3], inland, &quay);
            }
        }
        self.strip(g, i, [0.0, 1.4], 1.3, &quay.tone(250.0));
        if !work && sea < -4.0 {
            // a path just above the water
            upright(g, s.at(i, -3.2), s.at(i + 1, -3.2), [sea - 3.0, sea + 1.7], out, &quay);
            self.strip(g, i, [-3.2, 0.0], sea + 1.7, &walk);
        }
        self.strip(g, i, [1.4, 23.6], 0.35, &walk);
        self.strip(g, i, [23.4, 46.0], 0.0, &mat(layer::ASPHALT, tint::ASPHALT).tone(222.0));
        let kerb = walk.layer(layer::STONE);
        for (t0, t1, _) in self.pieces(i, 23.6).into_iter().filter(|p| !p.2) {
            upright(g, self.spot(i, 23.6, t0), self.spot(i, 23.6, t1), [-0.2, 0.35], inland, &kerb);
        }
        if !work {
            self.strip(g, i, [3.5, 8.5], 0.42, &grass);
            self.strip(g, i, [14.0, 19.0], 0.42, &grass);
            self.trees(city, cx, i);
        }
    }
    /// Two rows of trees.
    fn trees(&self, city: &mut City, cx: &Ctx, i: i32) {
        let (s, [x, z]) = (self.shore, self.shore.at(i, 11.0));
        let gate = cx.gates.borrow().iter().any(|g| hypot(g[0] - x, g[1] - z) < g[2]);
        if cx.hway.dist(x, z) <= 22.0 || cx.rail.dist(x, z) <= 12.0 || gate || radius(x, z) >= 2300.0 {
            return;
        }
        for d in [6.0, 16.5] {
            for t in [0.1, 0.6] {
                if !city.rng.chance(0.86) {
                    continue;
                }
                let p = s.at(i, d + city.rng.range(-1.0, 1.0));
                let q = s.at(i + 1, d + city.rng.range(-1.0, 1.0));
                let [x, z] = mix2(p, q, t + city.rng.range(0.0, 0.3));
                let size = city.rng.range(0.85, 1.35);
                city.tree(x, z, size, BROADLEAF);
            }
        }
    }
    /// Lines for people on the paved strips, with a path across the grass now and then.
    fn promenades(&self, city: &mut City, cx: &Ctx) {
        let (s, n) = (self.shore, self.shore.n as i32);
        let open = |i: i32| {
            let [x, z] = s.at(i, 0.0);
            self.quay(i) && !cx.place.plain_quay(x, z) && radius(x, z) < 1750.0
        };
        for start in (0..n).filter(|&i| open(i) && !open(i - 1)) {
            let end = (start..start + n).find(|&i| !open(i)).unwrap_or(start + n);
            if end - start < 3 {
                continue;
            }
            for (d, w) in [(2.5, 0.7), (11.25, 2.2), (21.2, 1.6)] {
                let line = (start..=end).map(|i| up(s.at(i, d), 0.35)).collect();
                city.walk(unloop(line), w, WalkKind::Quay, false);
            }
            for i in (start + 1..end).filter(|&i| hash2i(i, 77) <= 0.24) {
                self.path(city, i);
            }
        }
    }
    /// A path across the grass between point i and the next, at a place that is free of bridges and trees.
    fn path(&self, city: &mut City, i: i32) {
        let at = |d: f64, t: f64| self.spot(i, d, t);
        // half its width, measured like t
        let half = 1.3 / or1(dist2(at(11.0, 1.0), at(11.0, 0.0)));
        for t in [0.5, 0.25, 0.75, 0.05, 0.95] {
            let line = [at(2.0, t), at(12.0, t), at(21.8, t)];
            if self.decks.iter().any(|d| line.iter().any(|q| on_deck(d, *q))) || meets_trees(city, line[0], line[2]) {
                continue;
            }
            for [d0, d1] in [[3.3, 8.7], [13.8, 19.2]] {
                let q = orient(vec![at(d0, t - half), at(d1, t - half), at(d1, t + half), at(d0, t + half)]);
                city.g.at(q[0][0], q[0][1]).cap(&q, 0.45, &city.mats.walk);
            }
            return city.walk(line.map(|q| up(q, 0.35)).to_vec(), 0.7, WalkKind::Link, false);
        }
    }
    /// The road behind the promenade, as long ribbons.
    fn roads(&self, city: &mut City, cx: &Ctx, quays: &mut Vec<Quay>) {
        let n = self.shore.n as i32;
        let all = (0..n).all(|i| self.on(i));
        // begin where a quay begins
        let start = if all { 0 } else { (0..n).find(|&i| !self.on(i) && self.on(i + 1)).map_or(0, |i| i + 1) };
        let end = if all { n + 1 } else { start + n };
        let mut i = start;
        while i < end {
            let i0 = i;
            let mut p = Vec::new();
            while i < end && self.on(i) {
                let [x, z] = self.shore.at(i, ROAD_D);
                if cx.place.no_street(x, z, ROAD_W) {
                    break;
                }
                p.push([x, 0.06, z]);
                i += 1;
            }
            if p.len() > 4 {
                let path = Rc::new(Path::new(p.clone()));
                let m = mat(layer::ASPHALT, tint::ASPHALT).seed(8.0).kind(kind::STREET).tone(222.0);
                city.g.chunk_ribbon(&path, ROAD_W * 2.0, 0.0, &m);
                city.street(p, ROAD_W, Street { closed: all, quay: true, ..Street::default() });
                quays.push(Quay { s: self.number, i0, i1: i - 1, path, all });
            }
            if all {
                break;
            }
            i += 1;
        }
    }
}
/// An upright wall from p to q between two heights, which faces n.
fn upright(g: &mut Builder, p: P2, q: P2, y: P2, n: P2, m: &Mat) {
    let (p, q) = if (q[1] - p[1]) * n[0] - (q[0] - p[0]) * n[1] > 0.0 { (q, p) } else { (p, q) };
    let uv = [0.0, 0.0, dist2(q, p) / 4.0, (y[1] - y[0]) / 4.0];
    g.quad_n([up(p, y[0]), up(q, y[0]), up(q, y[1]), up(p, y[1])], m, uv, [n[0], 0.0, n[1]]);
}
/// Whether a spot lies on a bridge or right beside it.
fn on_deck(d: &Straight, p: P2) -> bool {
    let (u, x, z) = (unit(d.a, d.b), p[0] - d.a[0], p[1] - d.a[1]);
    let t = x * u[0] + z * u[1];
    t > -9.0 && t < dist2(d.a, d.b) + 9.0 && (x * u[1] - z * u[0]).abs() < d.w + 1.6
}
/// Whether a tree stands in the way from a to b.
fn meets_trees(city: &City, a: P2, b: P2) -> bool {
    let (f, l) = ([b[0] - a[0], b[1] - a[1]], dist2(b, a));
    city.trees.iter().any(|v| {
        let (x, z) = (v.x - a[0], v.z - a[1]);
        let t = (x * f[0] + z * f[1]) / l;
        t > -2.0 && t < l + 2.0 && (x * f[1] - z * f[0]).abs() / l < 2.9
    })
}

/// A block where two streets meet at a very sharp angle, so that it would reach into them.
#[derive(Default)]
struct Trimmed {
    /// what is left of it
    slab: Vec<P2>,
    /// the pieces cut off, and how far they stood out
    off: Vec<Vec<P2>>,
    out: f64,
}
fn keep_off(g: &Grid, i: i32, j: i32, p: &[P2]) -> Trimmed {
    let c = centroid(p);
    let mut cut = Trimmed { slab: p.to_vec(), ..Trimmed::default() };
    let (wi, wj) = (|i: i32| g.wi[i as usize], |j: i32| g.wj[j as usize]);
    let sides = [
        (g.street_j(i, j), g.node(i, j), g.node(i + 1, j), wj(j)),
        (g.street_j(i, j + 1), g.node(i, j + 1), g.node(i + 1, j + 1), wj(j + 1)),
        (g.street_i(i, j), g.node(i, j), g.node(i, j + 1), wi(i)),
        (g.street_i(i + 1, j), g.node(i + 1, j), g.node(i + 1, j + 1), wi(i + 1)),
    ];
    for (_, a, b, w) in sides.into_iter().filter(|s| s.0) {
        if cut.slab.len() < 3 {
            break;
        }
        let u = unit(a, b);
        let mut n = [u[1], -u[0]];
        if (c[0] - a[0]) * n[0] + (c[1] - a[1]) * n[1] > 0.0 {
            n = [-n[0], -n[1]];
        }
        let over = |v: &P2| (v[0] - a[0]) * n[0] + (v[1] - a[1]) * n[1] + w;
        let d = cut.slab.iter().map(over).fold(f64::NEG_INFINITY, f64::max);
        if d < 0.08 {
            continue;
        }
        cut.out = cut.out.max(d);
        let kerb = [a[0] - n[0] * w, a[1] - n[1] * w];
        let rest = clip_half(&cut.slab, kerb, [-n[0], -n[1]]);
        if rest.len() > 2 {
            cut.off.push(rest);
        }
        cut.slab = clip_half(&cut.slab, kerb, n);
    }
    cut
}

/// Pavements and what fills the blocks of all grids.
pub fn lay_blocks(city: &mut City, cx: &Ctx) {
    step!("layBlocks");
    for (number, g) in cx.grids.iter().enumerate() {
        let mut done = HashSet::new();
        for (i, j) in g.cells() {
            let Some(c) = g.cell_id(i, j).filter(|&c| g.state[c] != CellState::Open) else { continue };
            // merged cells are one block
            if g.region[c] == 0 || done.insert(g.region[c]) {
                lay_block(city, cx, g, Cell { g: number, i, j }, c);
            }
        }
    }
}
fn lay_block(city: &mut City, cx: &Ctx, g: &Grid, cell: Cell, number: usize) {
    let id = g.region[number];
    let site = g.special.iter().find(|s| id > 0 && s.id == id);
    let size = site.map(|s| [s.m, s.n]).or_else(|| g.span.get(&id).copied()).unwrap_or([1, 1]);
    let p = outline(city, cx, g, cell, size, g.state[number] == CellState::Cut);
    if p.len() < 3 {
        return;
    }
    let c = centroid(&p);
    city.at(c);
    let block = Block { g, cell, cells: size[0] * size[1], site, c, d: radius(c[0], c[1]), p };
    match site.filter(|s| s.wish.drape) {
        Some(site) => block.build_draped(city, cx, site),
        None => block.build(city, cx),
    }
}
/// The outline of a block. Beside the water it ends at the waterfront road, and the ground behind that is paved.
fn outline(city: &mut City, cx: &Ctx, g: &Grid, cell: Cell, [m, n]: [i32; 2], cut: bool) -> Vec<P2> {
    let p = g.outline(cell.i, cell.j, m, n);
    let near = || p.iter().chain([&centroid(&p)]).map(|q| cx.d.at(q[0], q[1])).fold(f64::INFINITY, f64::min);
    if g.plan.no_shore || !(cut || near() < ROAD_D + ROAD_W + 12.0) {
        return p;
    }
    let base = cut_to_shore(g.cell(cell.i, cell.j).to_vec(), &cx.d, 14.0);
    if !base.is_empty() && g.heights(cell.i, cell.j).iter().any(|h| *h < 0.2) {
        city.g.at(base[0][0], base[0][1]).cap(&base, -0.02, &city.mats.asph.tone(222.0));
    }
    cut_to_shore(p, &cx.d, ROAD_D + ROAD_W)
}

/// A block between streets.
struct Block<'a> {
    g: &'a Grid,
    cell: Cell,
    /// how many cells of the grid it takes
    cells: i32,
    /// what it is kept for
    site: Option<&'a Site>,
    p: Vec<P2>,
    c: P2,
    /// distance from the middle of the map
    d: f64,
}
impl Block<'_> {
    /// A landmark that follows the slope.
    fn build_draped(&self, city: &mut City, cx: &Ctx, site: &Site) {
        let (p, Cell { i, j, .. }) = (&self.p, self.cell);
        let corners = if self.cells == 1 || p.len() < 4 { self.g.quad(i, j) } else { [p[0], p[1], p[2], p[3]] };
        let gf = slope_in(corners, self.g.heights(i, j));
        skirt(city, p, &gf);
        landmark(city, cx, site.kind, &Plot { p, c: self.c, site: self.site, gf: Some(&gf) });
        if self.d < 1750.0 {
            city.footway(p, |x, z| gf(x, z) + 0.4, 1.4, 0.3);
        }
    }
    /// Pavement and houses, or a landmark on level ground.
    fn build(&self, city: &mut City, cx: &Ctx) {
        let (g, Cell { i, j, .. }, Mats { walk, .. }) = (self.g, self.cell, city.mats);
        let h = g.heights(i, j);
        let (lo, hi) = h.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &v| (lo.min(v), hi.max(v)));
        let level = self.site.map(|s| s.h.unwrap_or(lo)).or((hi - lo < 0.12).then_some(lo));
        let slope = slope_in(g.quad(i, j), h);
        let gf = |x: f64, z: f64| level.unwrap_or_else(|| slope(x, z));
        let Trimmed { slab, off, out } = if self.cells == 1 && self.site.is_none() && !g.plan.old {
            keep_off(g, i, j, &self.p)
        } else {
            Trimmed { slab: self.p.clone(), ..Trimmed::default() }
        };
        // a block that is cut too deeply stays a green
        let green = out >= 2.4;
        if green {
            lay_green(city, &slab, &gf);
        } else {
            let road = match g.plan.brick {
                Some(brick) => mat(layer::PAVERS, brick).flag(flag::WARM).tone(226.0),
                None => mat(layer::ASPHALT, tint::ASPHALT).tone(222.0),
            };
            off.iter().for_each(|q| city.g.buf().drape(q, &gf, 0.055, &road, 0.25));
        }
        if green || cx.place.no_block(&self.p) {
            // it still draws its random numbers, so that nothing else changes
            return unseen(city, |city| match level {
                Some(h) => at_level(city, h, |city| self.fill(city, cx)),
                None => slope_block(city, cx, &self.p, &gf, self.c, self.d, &self.p),
            });
        }
        match level {
            Some(h) => at_level(city, h, |city| {
                if self.d < 3400.0 {
                    city.g.walls(&slab, -1.2, 0.4, &walk.layer(layer::STONE));
                    if self.cells > 2 || g.plan.old {
                        city.g.cap_any(&slab, 0.4, &walk, 0.25);
                    } else {
                        city.g.cap(&slab, 0.4, &walk);
                    }
                }
                self.fill(city, cx);
            }),
            None => slope_block(city, cx, &self.p, &gf, self.c, self.d, &slab),
        }
        if self.d < 1750.0 {
            let (side, w) = self.footway(cx);
            let kerb = if side < 0.0 { 0.07 } else { 0.4 };
            city.footway(&slab, |x, z| gf(x, z) + kerb, side, w);
        }
    }
    fn fill(&self, city: &mut City, cx: &Ctx) {
        match self.site {
            Some(s) => landmark(city, cx, s.kind, &Plot { p: &self.p, c: self.c, site: self.site, gf: None }),
            None => cx.place.block(city, cx, &self.p, self.c, self.d, self.cell),
        }
    }
    /// Where people walk round the block: how far inside its edge, and half the width.
    fn footway(&self, cx: &Ctx) -> (f64, f64) {
        let homes = || self.site.is_none() && cx.facts.homes && cx.dens(self.c[0], self.c[1]) <= 0.36;
        if self.g.plan.old {
            // houses in old towns and villages stand on the kerb, so people walk in the lane
            (-0.95, 0.35)
        } else if self.g.plan.village {
            (-0.7, 0.25)
        } else if homes() {
            (0.85, 0.3)
        } else {
            (2.65, 0.5)
        }
    }
}
/// A lawn in place of a block.
fn lay_green(city: &mut City, slab: &[P2], gf: Slope) {
    if slab.len() < 3 {
        return;
    }
    skirt(city, slab, gf);
    let lawn = inset(slab, 2.6);
    if lawn.len() > 2 {
        city.g.buf().drape(&lawn, gf, 0.46, &city.mats.grass, 0.25);
    }
}

/// Walls that close the gap between the edge of a raised block and the streets around it, and its pavement.
pub fn skirt(city: &mut City, p: &[P2], gf: Slope) {
    step!("skirt");
    kerb_walls(city, p, gf, 0.9, 0.3);
    city.g.buf().drape(p, gf, 0.4, &city.mats.walk, 0.25);
}
/// Low walls round a block, from some way below the slope to the height of its pavement; v is their height on the
/// texture.
fn kerb_walls(city: &mut City, p: &[P2], gf: Slope, below: f64, v: f64) {
    let m = city.mats.walk.layer(layer::STONE);
    for (i, &a) in p.iter().enumerate() {
        let b = p[(i + 1) % p.len()];
        let (ha, hb, l) = (gf(a[0], a[1]), gf(b[0], b[1]), or1(dist2(b, a)));
        let n = [(b[1] - a[1]) / l, 0.0, -(b[0] - a[0]) / l];
        let q = [up(b, hb - below), up(a, ha - below), up(a, ha + 0.4), up(b, hb + 0.4)];
        city.g.quad_n(q, &m, [0.0, 0.0, l / 4.0, v], n);
    }
}
/// A block on a slope: pavements follow the ground, and every lot is a level terrace. `slab` is the outline of its
/// pavement.
pub fn slope_block(city: &mut City, cx: &Ctx, p: &[P2], gf: Slope, c: P2, d: f64, slab: &[P2]) {
    step!("slopeBlock");
    let inner = inset(p, 3.4);
    let stone = mat(layer::STONE, city.rng.pick(pal::STONE)).seed(5.0).tone(238.0);
    if inner.len() < 3 {
        return;
    }
    city.g.at(c[0], c[1]);
    kerb_walls(city, slab, gf, 0.6, 0.25);
    let (n, walk) = (lean(gf, c), city.mats.walk);
    let mut pave = |p: &[P2]| {
        let b = city.g.buf();
        let i0 = b.n();
        for q in p {
            b.v(up(*q, gf(q[0], q[1]) + 0.4), n, [q[0] * 0.25, q[1] * 0.25], &walk);
        }
        b.fan(i0, p.len());
    };
    if inner.len() == p.len() && slab == p {
        for i in 0..p.len() {
            let j = (i + 1) % p.len();
            pave(&[p[i], p[j], inner[j], inner[i]]);
        }
    } else {
        pave(slab);
    }
    if cx.place.slope(city, cx, p, &inner, gf, c, d) {
        return;
    }
    let dens = cx.dens(c[0], c[1]);
    let lod = if d < 1750.0 {
        0
    } else if d < 2800.0 {
        1
    } else {
        2
    };
    let area = if lod > 0 {
        1300.0
    } else if dens > 0.5 {
        city.rng.range(800.0, 1500.0)
    } else {
        city.rng.range(330.0, 700.0)
    };
    let lots = subdivide(&inner, area, &mut city.rng);
    city.rng.next(); // not used, but all that comes after depends on how many numbers were drawn
    for lot in lots {
        let lc = centroid(&lot);
        city.at(lc);
        let base = terrace(&mut city.g, &lot, gf, &stone);
        at_level(city, base, |city| {
            let Mats { walk, grass, .. } = city.mats;
            let lawn = city.rng.chance(0.4);
            city.g.cap(&lot, 0.4, if lawn { &grass } else { &walk });
            if d < 3400.0 && cx.blocked(&lot, 2.0) {
                city.g.cap(&inset(&lot, 0.6), 0.5, &grass);
            } else {
                let front = cx.front(lc[0], lc[1]);
                crate::buildings::fill_lot(city, cx, &lot, lc, lod, front);
            }
        });
    }
}
/// Retaining walls round a level lot on a slope: they hold the lot above the slope and the slope above the lot.
/// Returns its height.
fn terrace(g: &mut Builder, lot: &[P2], gf: Slope, stone: &Mat) -> f64 {
    let h: Vec<f64> = lot.iter().map(|q| gf(q[0], q[1])).collect();
    let (lo, hi) = h.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &v| (lo.min(v), hi.max(v)));
    let base = lo + (hi - lo) * 0.4;
    for i in 0..lot.len() {
        let j = (i + 1) % lot.len();
        let (a, b, ha, hb) = (lot[i], lot[j], h[i], h[j]);
        let l = or1(dist2(b, a));
        let (n, uv) = ([(b[1] - a[1]) / l, 0.0, -(b[0] - a[0]) / l], [0.0, 0.0, l / 4.0, 1.0]);
        if ha.min(hb) < base {
            let q = [up(b, hb.min(base) - 0.4), up(a, ha.min(base) - 0.4), up(a, base + 0.42), up(b, base + 0.42)];
            g.quad_n(q, stone, uv, n);
        }
        if ha.max(hb) > base {
            let q = [up(a, base), up(b, base), up(b, hb.max(base) + 0.42), up(a, ha.max(base) + 0.42)];
            g.quad_n(q, stone, uv, n.map(|v| -v));
        }
    }
    base
}

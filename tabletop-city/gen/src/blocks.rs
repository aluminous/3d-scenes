//! What lies between the streets: level blocks, blocks on a slope.

use std::collections::HashSet;

use crate::buildings::{fill_lot, Detail};
use crate::landmarks::{landmark, Plot};
use crate::lay::{ROAD_D, ROAD_W};
use crate::prelude::*;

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
        let (lo, hi) = lo_hi(h);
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
        let (ha, hb) = (gf(a[0], a[1]), gf(b[0], b[1]));
        let q = [up(b, hb - below), up(a, ha - below), up(a, ha + 0.4), up(b, hb + 0.4)];
        city.g.quad_n(q, &m, [0.0, 0.0, or1(dist2(b, a)) / 4.0, v], up(outward(a, b), 0.0));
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
    let detail = Detail::at(d);
    let area = if detail != Detail::Full {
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
                fill_lot(city, cx, &lot, lc, detail, front);
            }
        });
    }
}
/// Retaining walls round a level lot on a slope: they hold the lot above the slope and the slope above the lot.
/// Returns its height.
fn terrace(g: &mut Builder, lot: &[P2], gf: Slope, stone: &Mat) -> f64 {
    let h: Vec<f64> = lot.iter().map(|q| gf(q[0], q[1])).collect();
    let (lo, hi) = lo_hi(h.iter().copied());
    let base = lo + (hi - lo) * 0.4;
    for i in 0..lot.len() {
        let j = (i + 1) % lot.len();
        let (a, b, ha, hb) = (lot[i], lot[j], h[i], h[j]);
        let (n, uv) = (up(outward(a, b), 0.0), [0.0, 0.0, or1(dist2(b, a)) / 4.0, 1.0]);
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

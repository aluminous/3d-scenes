//! Lays out a place, step by step: shores, lines, grids, ground, streets, bridges, blocks, landmarks and woods.

use crate::blocks::lay_blocks;
use crate::landmarks::{bridge, Bridge, BridgePlan};
use crate::lines::lift_lines;
use crate::prelude::*;
use crate::streets::lay_streets;
use crate::terrain::{keep_shelves, mark_blocks, mark_quays, raster_ground};
use crate::town::{settle_grids, shore_grid};
use crate::waterfront::lay_shores;
use crate::wild::{clear_air, clear_trees, clear_views, mend_ground, plant_wild};

/// Waterfront road: distance of its centre from the quay, and half its width.
pub const ROAD_D: f64 = 31.0;
pub const ROAD_W: f64 = 7.5;

/// Rasters that also cover the open country and the sea.
pub const WIDE: Frame = Frame { x0: -4352.0, z0: -4752.0, cell: 16.0, nx: 545, nz: 545 };
/// Rasters that only cover the town and what lies around it.
pub const TOWN: Frame = Frame { x0: -2688.0, z0: -3088.0, cell: 16.0, nx: 337, nz: 337 };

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
    let rows = city.trees.len();
    place.bridges(&mut city, &cx);
    lay_shores(&mut city, &mut cx);
    lay_blocks(&mut city, &cx);
    place.build(&mut city, &cx);
    let placed = rows..city.trees.len();
    plant_wild(&mut city, &cx);
    keep_shelves(&mut city, &mut cx);
    clear_trees(&mut city, placed);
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
    /// height of towers and arches for longer spans, 1 as a rule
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

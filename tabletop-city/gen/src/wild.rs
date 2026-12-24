//! Open country, and the last touches to a finished place: trees in the way, ground beside streets, clear views,
//! balloons.

use std::collections::BTreeSet;
use std::ops::Range;

use crate::cells::{Bounds, Cells};
use crate::lay::TOWN;
use crate::prelude::*;

/// Woods and fields outside the town.
pub fn plant_wild(city: &mut City, cx: &Ctx) {
    step!("plantWild");
    let Facts { tree_step, tree_size: [small, large], max_trees, .. } = cx.facts;
    let line = |from: f64, to: f64| {
        std::iter::successors(Some(from), move |v| Some(v + tree_step)).take_while(move |v| *v < to)
    };
    let mut n = 0;
    for z0 in line(-2300.0, 1900.0) {
        for x0 in line(-2200.0, 2200.0) {
            let (x, z) = (x0 + city.rng.range(-5.0, 5.0), z0 + city.rng.range(-5.0, 5.0));
            if n > max_trees {
                continue;
            }
            let Some([h, chance]) = woods(cx, x, z) else { continue };
            if chance > 0.0 && city.rng.chance(chance) && free(cx, x, z) {
                let size = city.rng.range(small, large);
                let kind = if city.rng.chance(cx.place.pine(x, z, h)) { CONIFER } else { BROADLEAF };
                city.tree_at(x, z, size, kind, h - 0.4);
                n += 1;
            }
        }
    }
}
/// Height of the ground and chance of a tree at a spot in open country; the woods thin out towards the horizon.
fn woods(cx: &Ctx, x: f64, z: f64) -> Option<P2> {
    let (r, d) = (radius(x, z), cx.d.at(x, z));
    if r > 2150.0 || d < 6.0 || cx.in_built(x, z) || cx.on_quay(x, z, 40.0) {
        return None;
    }
    const E: f64 = 7.0;
    let (ex, ez) = (cx.ground(x + E, z) - cx.ground(x - E, z), cx.ground(x, z + E) - cx.ground(x, z - E));
    let (h, slope) = (cx.ground(x, z), hypot(ex, ez) / (2.0 * E));
    Some([h, cx.place.wood(x, z, h, slope, d) * (1.0 - 0.55 * smooth(1300.0, 2100.0, r))])
}
/// Whether a spot lies clear of the expressway, the railway and everything that stands on its own.
fn free(cx: &Ctx, x: f64, z: f64) -> bool {
    cx.hway.dist(x, z) > 18.0
        && cx.rail.dist(x, z) > 11.0
        && !cx.keep.borrow().iter().any(|k| hypot(k.x - x, k.z - z) < k.r)
}

/// Takes out the trees that stand on a road or in a house. Rows beside a street run on across roads that meet it at a
/// slant, and neither they nor the woods know what else is built. Trees on quays and lots, numbers `placed`, stay. But
/// no tree at all may be in the way of a cable car.
pub fn clear_trees(city: &mut City, placed: Range<usize>) {
    step!("clearTrees");
    const SIDE: f64 = 48.0;
    // how far to both sides a tree can reach into the way of a cabin
    const REACH: f64 = 14.0;
    let City { trees, tops, streets, cables, .. } = city;
    let strip = |a: P3, b: P3, w: f64| Bounds::of([[a[0], a[2]], [b[0], b[2]]]).grown(w);
    let steps: Vec<_> = streets.iter().flat_map(|s| s.p.windows(2).map(move |w| (s, w[0], w[1]))).collect();
    let roads = Cells::new(SIDE, &steps.iter().map(|(s, a, b)| strip(*a, *b, s.w)).collect::<Vec<_>>());
    let spans: Vec<_> = cables.iter().flat_map(|c| c.path.p.windows(2)).map(|w| (w[0], w[1])).collect();
    let ropes = Cells::new(SIDE, &spans.iter().map(|(a, b)| strip(*a, *b, REACH)).collect::<Vec<_>>());
    let houses = Cells::new(SIDE, &tops.iter().map(|t| Bounds::of(t.p.iter().copied())).collect::<Vec<_>>());
    let on_road = |t: &Tree| {
        roads.at(t.x, t.z).map(|i| steps[i]).any(|(s, a, b)| {
            let (k, off) = closest([a[0], a[2]], [b[0], b[2]], [t.x, t.z]);
            let d = hypot(off[0], off[1]);
            // the middle of an avenue is green
            d < s.w - 0.5 && !(s.av && d < 2.0) && (lerp(a[1], b[1], k) - t.y()).abs() < 4.0
        })
    };
    let in_house = |t: &Tree| {
        let mut around = houses.at(t.x, t.z).map(|i| &tops[i]);
        around.any(|h| h.y > t.y() + 2.0 && h.base.unwrap_or(-1e9) < t.y() + 3.0 && inside_any(&h.p, t.x, t.z))
    };
    let brushed = |t: &Tree| {
        ropes.at(t.x, t.z).map(|i| spans[i]).any(|(a, b)| {
            let (k, off) = closest([a[0], a[2]], [b[0], b[2]], [t.x, t.z]);
            // cabins hang up to 9 m below the rope; conifers are the tallest trees
            hypot(off[0], off[1]) < 2.0 + 4.0 * t.s && t.y() + 12.0 * t.s > lerp(a[1], b[1], k) - 9.0
        })
    };
    let mut number = 0..;
    trees.retain(|t| {
        let placed = number.next().is_some_and(|i| placed.contains(&i));
        !brushed(t) && (placed || !(on_road(t) || in_house(t)))
    });
}

/// Points on each side of the ground raster, and how many spots along each side of its squares are looked at.
const N: usize = TOWN.nx;
const FINE: usize = 12;
/// The same for the whole raster.
const SPOTS: usize = (N - 1) * FINE;
const GAP: f64 = 16.0 / FINE as f64;

/// The spots of the plan that something covers.
struct Cover {
    x0: f64,
    z0: f64,
    mask: Vec<bool>,
}
impl Cover {
    fn new(ground: &Field) -> Self {
        Self { x0: ground.x0, z0: ground.z0, mask: vec![false; SPOTS * SPOTS] }
    }
    /// Marks what a triangle covers, row by row.
    fn fill(&mut self, triangle: [P2; 3]) {
        let [a, b, c] = triangle.map(|p| [(p[0] - self.x0) / GAP - 0.5, (p[1] - self.z0) / GAP - 0.5]);
        let first = a[1].min(b[1]).min(c[1]).ceil().max(0.0) as i32;
        let last = a[1].max(b[1]).max(c[1]).floor().min(SPOTS as f64 - 1.0) as i32;
        for j in first..=last {
            let (z, mut lo, mut hi) = (j as f64, 1e9f64, -1e9f64);
            for (p, q) in [(a, b), (b, c), (c, a)] {
                if p[1] != q[1] && (z - p[1]) * (z - q[1]) <= 0.0 {
                    let x = p[0] + (q[0] - p[0]) * (z - p[1]) / (q[1] - p[1]);
                    lo = lo.min(x);
                    hi = hi.max(x);
                }
            }
            let (lo, hi) = ((lo - 1e-3).ceil().max(0.0), (hi + 1e-3).floor().min(SPOTS as f64 - 1.0));
            if hi >= lo {
                let row = j as usize * SPOTS;
                self.mask[row + lo as usize..=row + hi as usize].fill(true);
            }
        }
    }
    /// All that lies on the ground, and the ends of bridges.
    fn of(city: &City, ground: &Field) -> Self {
        let mut cover = Self::new(ground);
        for (_, b) in &city.g.chunks {
            for t in b.idx.chunks_exact(3) {
                cover.fill([t[0], t[1], t[2]].map(|k| {
                    let p = b.v[k as usize].pos;
                    [p[0] as f64, p[2] as f64]
                }));
            }
        }
        for s in city.streets.iter().filter(|s| s.deck) {
            for (a, b) in s.p.windows(2).map(|w| (w[0], w[1])).filter(|(a, b)| a[1].min(b[1]) <= 3.0) {
                let (l, w) = (or1(hypot(b[0] - a[0], b[2] - a[2])), s.w + 0.8);
                let (x, z) = (-(b[2] - a[2]) / l * w, (b[0] - a[0]) / l * w);
                let (a0, a1) = ([a[0] - x, a[2] - z], [a[0] + x, a[2] + z]);
                let (b0, b1) = ([b[0] - x, b[2] - z], [b[0] + x, b[2] + z]);
                cover.fill([a0, a1, b1]);
                cover.fill([a0, b1, b0]);
            }
        }
        cover
    }
    /// Whether ground can be seen on a square of the raster. The strip along the water does not count.
    fn bare(&self, cx: &Ctx, i: usize, j: usize) -> bool {
        let (x, z) = (self.x0 + i as f64 * 16.0, self.z0 + j as f64 * 16.0);
        (0..FINE * FINE).any(|n| {
            let (s, t) = (n % FINE, n / FINE);
            !self.mask[(j * FINE + t) * SPOTS + i * FINE + s]
                && cx.d.at(x + (s as f64 + 0.5) * GAP, z + (t as f64 + 0.5) * GAP) > 2.0
        })
    }
}

/// Marks the squares whose ground is drawn after all, because no street, lot or quay came to cover them.
pub fn mend_ground(city: &City, cx: &mut Ctx) {
    step!("mendGround");
    let Some(land) = &cx.land else { return };
    let (ground, drop) = (&land.ground, &land.drop);
    let cover = Cover::of(city, ground);
    let mut mend = vec![0; (N - 1) * (N - 1)];
    let mut wet = BTreeSet::new();
    for j in 0..N - 1 {
        for i in 0..N - 1 {
            let k = j * N + i;
            let q = [k, k + 1, k + N, k + N + 1];
            let street = q.iter().all(|&k| drop[k] > 0) && q.iter().any(|&k| drop[k] == 1);
            let (x, z) = (ground.x0 + i as f64 * 16.0, ground.z0 + j as f64 * 16.0);
            if street && cx.place.mend(x, z) && cover.bare(cx, i, j) {
                mend[j * (N - 1) + i] = 1;
                wet.extend(q.into_iter().filter(|&k| drop[k] == 2));
            }
        }
    }
    let banks: Vec<_> = wet.into_iter().map(|k| (k, bank(cx, land, city.sea, k))).collect();
    if let Some(land) = &mut cx.land {
        land.mend = mend;
        for (k, h) in banks {
            land.ground.a[k] = h as f32;
        }
    }
}
/// Height of a point in the water beside the end of a quay: the bank that comes down from the points on land meets the
/// water just behind the line of the quay wall.
fn bank(cx: &Ctx, land: &Land, sea: f64, k: usize) -> f64 {
    let g = &land.ground;
    let shore = |k: usize| cx.d.at(g.x0 + (k % N) as f64 * 16.0, g.z0 + (k / N) as f64 * 16.0);
    let (mut low, row) = (sea - 0.6, N as isize);
    for o in [1, -1, row, -row, row + 1, row - 1, 1 - row, -1 - row] {
        let Some(n) = k.checked_add_signed(o).filter(|&n| land.drop.get(n).is_some_and(|v| *v != 2)) else { continue };
        let (d, h) = (shore(n), g.a[n] as f64);
        if d > 0.0 && h > sea {
            low = low.min(if d > 0.6 { h - (h - sea) * (d - shore(k)) / (d - 0.5) } else { -99.0 });
        }
    }
    low.max(sea - 40.0)
}

/// What may stand in front of a camera.
struct Obstacles<'a> {
    cx: &'a Ctx,
    tops: &'a [Top],
    trees: &'a [Tree],
    /// find them by their place
    top_cells: Cells,
    tree_cells: Cells,
}
impl<'a> Obstacles<'a> {
    fn new(cx: &'a Ctx, tops: &'a [Top], trees: &'a [Tree]) -> Self {
        let around: Vec<_> = tops.iter().map(|t| Bounds::of(t.p.iter().copied())).collect();
        let spots: Vec<_> = trees.iter().map(|t| Bounds::of([[t.x, t.z]])).collect();
        Self { cx, tops, trees, top_cells: Cells::new(48.0, &around), tree_cells: Cells::new(48.0, &spots) }
    }
    /// How much hides a target that is seen from a direction: ground, roofs and trees along three lines that spread
    /// out towards the target, from some way before it up to the camera.
    fn hiding(&self, v: &View, az: f64, el: f64, from: f64) -> f64 {
        let [tx, ty, tz] = v.target;
        let u = [sin(az) * cos(el), sin(el), cos(az) * cos(el)];
        let mut n = 0.0;
        for side in [-0.11, 0.0, 0.11] {
            let mut s = from;
            while s < v.dist {
                let e = side * (v.dist - s);
                let (x, y, z) = (tx + u[0] * s + cos(az) * e, ty + u[1] * s, tz + u[2] * s - sin(az) * e);
                if self.cx.ground(x, z) > y - 3.0 {
                    n += 2.0;
                }
                if self.solid(x, y, z) {
                    n += 1.0;
                } else if s > v.dist * 0.5 {
                    for _ in self.leaves(x, y, z) {
                        n += 0.6;
                    }
                }
                s += 9.0;
            }
        }
        n
    }
    /// Whether a spot lies inside a building.
    fn solid(&self, x: f64, y: f64, z: f64) -> bool {
        let mut tops = self.top_cells.at(x, z).map(|i| &self.tops[i]);
        tops.any(|t| t.y > y && t.base.unwrap_or(-1e9) < y && inside_any(&t.p, x, z))
    }
    /// Trees whose crowns reach a spot.
    fn leaves(&self, x: f64, y: f64, z: f64) -> impl Iterator<Item = &Tree> {
        self.tree_cells.at(x, z).map(|i| &self.trees[i]).filter(move |t| {
            let foot = || t.y.unwrap_or_else(|| self.cx.ground(t.x, t.z));
            hypot(t.x - x, t.z - z) < 5.0 * t.s && y < foot() + 15.0 * t.s
        })
    }
}
/// Turns the cameras of the views until nothing stands in front of them.
pub fn clear_views(city: &mut City, cx: &Ctx) {
    step!("clearViews");
    let obstacles = Obstacles::new(cx, &city.tops, &city.trees);
    for (name, v) in &mut city.views {
        let from = match &name[..] {
            // among the towers downtown much is in the way close to the target
            "downtown" => v.dist * 0.5,
            // houses stand close to these
            "station" | "dome" => 30.0,
            _ => (v.dist * 0.3).min(90.0),
        };
        if obstacles.hiding(v, v.az, v.el, from) < 3.0 {
            continue;
        }
        let (mut best, mut least) = ([v.az, v.el], f64::INFINITY);
        for lift in [0.0, 0.14, 0.3, 0.5] {
            for turn in [0.0, 0.3, 0.6, 0.9, 1.2, 1.6, 2.0, 2.5, PI] {
                for side in [1.0, -1.0] {
                    let (az, el) = (v.az + turn * side, (v.el + lift).min(1.3));
                    let n = obstacles.hiding(v, az, el, from) + turn * 1.4 + lift * 9.0;
                    if n < least - 1e-6 {
                        least = n;
                        best = [az, el];
                    }
                }
            }
        }
        v.was = Some([v.az, v.el]);
        v.az = atan2(sin(best[0]), cos(best[0]));
        v.el = best[1];
    }
}

/// A camera that the page offers: where it stands, the direction from its target, the distance between them.
struct Camera {
    p: P3,
    u: P3,
    d: f64,
}
impl Camera {
    fn of(v: &View) -> Self {
        let u = [sin(v.az) * cos(v.el), sin(v.el), cos(v.az) * cos(v.el)];
        Self { p: std::array::from_fn(|i| v.target[i] + u[i] * v.dist), u, d: v.dist }
    }
    /// Whether a balloon at this spot would fill much of the picture.
    fn is_close(&self, [x, y, z]: P3) -> bool {
        let (q, u) = ([self.p[0] - x, self.p[1] - y, self.p[2] - z], self.u);
        let ahead = q[0] * u[0] + q[1] * u[1] + q[2] * u[2];
        let beside = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] - ahead * ahead).max(0.0).sqrt();
        ahead > -60.0
            && ((ahead < 210.0 && beside < ahead.max(0.0) * 0.42 + 64.0)
                || (ahead < (self.d * 0.8).min(500.0) && beside < 64.0))
    }
}
/// Moves the balloons in `cx.facts` away from the cameras: they drift in the sky, but never close in front of one.
pub fn clear_air(city: &City, cx: &mut Ctx) {
    step!("clearAir");
    let cameras: Vec<Camera> = std::iter::once(&cx.facts.view).chain(city.views.values()).map(Camera::of).collect();
    let drift = |&[x, y, z, size]: &[f64; 4]| {
        let above = y - cx.ground(x, z);
        let mut p = [x, y, z];
        // along a spiral
        for i in 1..160 {
            if !cameras.iter().any(|c| c.is_close(p)) {
                break;
            }
            let (a, r) = (i as f64 * 2.4, 26.0 * (i as f64).sqrt());
            let (x, z) = (x + cos(a) * r, z + sin(a) * r);
            p = [x, above + cx.ground(x, z), z];
        }
        [p[0], p[1], p[2], size]
    };
    cx.facts.balloons = cx.facts.balloons.iter().map(drift).collect();
}

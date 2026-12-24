//! Quays: their walls, promenades and trees, and the road behind them.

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
                // a little above the streets that run into it at a sharp angle, so that only its own lines show there
                city.g.chunk_ribbon(&path, ROAD_W * 2.0, 0.01, &m);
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

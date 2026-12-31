//! Along paths and quays and round squares: benches, cafés, kiosks, low lamps and bicycles.

use super::furnish::{Crew, PAD};
use super::{Prop, PropKind};
use crate::prelude::*;
use crate::walks::WayLine;

/// Colours of parasols.
const CLOTHS: [Rgb; 5] =
    [[30.0, 104.0, 190.0], [30.0, 104.0, 190.0], [206.0, 66.0, 52.0], [236.0, 176.0, 60.0], [44.0, 132.0, 112.0]];
const BIKES: [Rgb; 5] =
    [[36.0, 40.0, 48.0], [30.0, 96.0, 170.0], [180.0, 44.0, 40.0], [226.0, 226.0, 220.0], [60.0, 120.0, 90.0]];
const KIOSK: Rgb = [240.0, 240.0, 236.0];

/// A line that people walk along, to measure on.
struct Footpath<'a> {
    id: usize,
    way: &'a WayLine,
    path: Path,
}
impl Footpath<'_> {
    fn len(&self) -> f64 {
        self.path.len
    }
    /// The point s metres along the line and `o` metres beside it, and the direction across.
    fn beside(&self, s: f64, o: f64) -> (P3, P2) {
        let (p, t) = (self.path.at(s), self.path.dir(s));
        let l = or1(hypot(t[0], t[2]));
        let n = [-t[2] / l, t[0] / l];
        ([p[0] + n[0] * o, p[1], p[2] + n[1] * o], n)
    }
    /// No gate opens closer than m metres to here.
    fn shut(&self, s: f64, m: f64) -> bool {
        !self.way.gates.iter().any(|g| (g.s - s).abs() < m)
    }
}

impl Crew<'_> {
    pub fn along_ways(&mut self) {
        let ways = self.site.ways;
        for (id, way) in ways.w.iter().enumerate() {
            let path = Footpath { id, way, path: Path::new(way.p.clone()) };
            match way.kind {
                WalkKind::Quay if way.w > 2.0 => {
                    self.quay_seats(&path);
                    self.quay_posts(&path);
                }
                WalkKind::Park => {
                    self.park_posts(&path);
                    self.park_seats(&path);
                }
                WalkKind::Plaza if way.closed && way.len < 170.0 => self.round_square(&path),
                _ => {}
            }
            if way.bank != 0.0 {
                self.bikes(&path);
            }
        }
    }

    /// The side of a promenade on which the road lies, away from the water.
    fn landward(&self, path: &Footpath, s: f64) -> f64 {
        if self.site.on_road(path.beside(s, 19.0).0) {
            1.0
        } else {
            -1.0
        }
    }
    /// The first of three spots `out` metres beside a promenade that keeps its distance from trees and gates.
    fn free_on_quay(&self, path: &Footpath, s: f64, tries: [f64; 3], out: f64, room: P2) -> Option<(P3, P2)> {
        let free = |&(s, (p, _)): &(f64, (P3, P2))| {
            !self.site.shaded(p, room[0]) && path.shut(s, room[1]) && !self.site.on_road(p)
        };
        tries.into_iter().map(|o| (s + o, path.beside(s + o, out))).find(free).map(|(_, spot)| spot)
    }
    /// Benches that look out over the water, and here and there a kiosk.
    fn quay_seats(&mut self, path: &Footpath) {
        const STEP: f64 = 24.0;
        for s in every(9.0, path.len() - 8.0, STEP) {
            let k = self.landward(path, s);
            if let Some(([x, y, z], n)) = self.free_on_quay(path, s, [0.0, 4.0, -4.0], k * 3.05, [1.9, 3.4]) {
                self.bench([x, y + 0.07, z], [-n[0] * k, -n[1] * k]);
            }
            if round(s / STEP) % 9.0 == 4.0 {
                let free = |o: &f64| !self.site.shaded(path.beside(s + o, k * 5.4).0, 3.4) && path.shut(s + o, 5.0);
                if let Some(o) = [10.0, 12.0, 8.0].into_iter().find(free) {
                    self.kiosk(path, s + o, k);
                }
            }
        }
    }
    fn quay_posts(&mut self, path: &Footpath) {
        for s in every(21.0, path.len() - 8.0, 24.0) {
            let k = self.landward(path, s);
            if let Some(([x, y, z], n)) = self.free_on_quay(path, s, [0.0, 3.0, -3.0], k * 3.1, [1.6, 2.6]) {
                self.add(PropKind::Post, Prop::new([x, y + 0.07, z], [n[0], 0.0, n[1]], 1.15));
            }
        }
    }
    /// A kiosk on paving of its own, with a café table on either side. k is the side of the promenade.
    fn kiosk(&mut self, path: &Footpath, s: f64, k: f64) {
        let corner = |s: f64, out: f64| {
            let [x, _, z] = path.beside(s, k * out).0;
            [x, z]
        };
        self.pads.push(orient(vec![
            corner(s - 4.6, 2.6),
            corner(s + 4.6, 2.6),
            corner(s + 4.6, 8.0),
            corner(s - 4.6, 8.0),
        ]));
        let ([x, _, z], n) = path.beside(s, k * 5.4);
        let kiosk = Prop::new([x, PAD, z], [-n[0] * k, 0.0, -n[1] * k], 1.1);
        self.add(PropKind::Kiosk, Prop { col: Some(KIOSK), ..kiosk });
        for t in [-3.3, 3.3] {
            let p = path.beside(s + t, k * 4.6).0;
            if !self.site.shaded(p, 1.8) {
                self.cafe([p[0], PAD, p[2]]);
            }
        }
    }

    /// Nothing is in the way beside a path: no tree within `tree` metres, no other path within `way` metres.
    fn free_in_park(&self, path: &Footpath, s: f64, p: P3, tree: f64, way: f64) -> bool {
        let site = &self.site;
        !site.shaded(p, tree)
            && path.shut(s, 4.0)
            && !site.built(p)
            && !site.on_road(p)
            && site.ways.nearest(p, way, Some(path.id)).is_none()
    }
    /// Low lamps on both sides in turn.
    fn park_posts(&mut self, path: &Footpath) {
        for (s, k) in every(16.0, path.len() - 7.0, 26.0).zip([1.0, -1.0].into_iter().cycle()) {
            let (p, n) = path.beside(s, k * 2.6);
            if !self.site.wet(p) && self.free_in_park(path, s, p, 1.4, 1.75) {
                self.add(PropKind::Post, Prop::new([p[0], p[1] - 0.06, p[2]], [n[0], 0.0, n[1]], 1.15));
            }
        }
    }
    /// Benches on both sides in turn, but not in a pond.
    fn park_seats(&mut self, path: &Footpath) {
        for (s, k) in every(9.0, path.len() - 7.0, 13.0).zip([1.0, -1.0].into_iter().cycle()) {
            let mut sides = [k, -k].into_iter().map(|k| (path.beside(s, k * 2.75), k));
            let Some(((p, n), k)) = sides.find(|((p, _), _)| !self.site.wet(*p)) else { continue };
            if self.free_in_park(path, s, p, 1.6, 2.05) {
                self.bench([p[0], p[1] - 0.06, p[2]], [-n[0] * k, -n[1] * k]);
            }
        }
    }

    /// Low lamps, benches that face the middle, and cafés further out. Where a path leads away there is nothing.
    fn round_square(&mut self, path: &Footpath) {
        const N: usize = 14;
        let way = path.way;
        let c = centroid(&way.p.iter().map(|p| [p[0], p[2]]).collect::<Vec<_>>());
        let (r, y) = (way.len / TAU, way.p[0][1]);
        let out = |u: P2, d: f64| [c[0] + u[0] * (r + d), y, c[1] + u[1] * (r + d)];
        for i in 0..N {
            let a = (i as f64 + 0.5) / N as f64 * TAU;
            let u = [cos(a), sin(a)];
            let leads_away = |least: f64| {
                way.gates.iter().any(|g| {
                    let p = path.path.at(g.s);
                    let (x, z) = (p[0] - c[0], p[2] - c[1]);
                    (x * u[0] + z * u[1]) / or1(hypot(x, z)) > least
                })
            };
            if leads_away(0.985) {
                continue;
            }
            let b = a + TAU / 28.0;
            let post = out([cos(b), sin(b)], 4.6);
            if i % 2 == 0 && self.open(post, 0.8) && !self.site.shaded(post, 1.3) {
                self.add(PropKind::Post, Prop::new(post, [u[0], 0.0, u[1]], 1.25));
            }
            let bench = out(u, 2.7);
            if self.open(bench, 1.2) && !self.site.shaded(bench, 1.5) {
                self.bench(bench, [-u[0], -u[1]]);
            }
            if leads_away(0.96) {
                continue;
            }
            for table in [8.2, 12.4, 16.6].map(|d| out(u, d)) {
                if self.open(table, 3.0) && !self.site.shaded(table, 2.9) {
                    self.cafe(table);
                }
            }
        }
    }
    /// Neither houses nor roads within m metres.
    fn open(&self, p: P3, m: f64) -> bool {
        let free = |p: P3| !self.site.built(p) && !self.site.on_road(p);
        let round = |i: i32| {
            let a = i as f64 / 8.0 * TAU;
            [p[0] + cos(a) * m, p[1], p[2] + sin(a) * m]
        };
        (0..8).map(round).all(free) && free(p)
    }

    /// Rows of bicycles between the trees of a canal.
    fn bikes(&mut self, path: &Footpath) {
        let (k, mut s) = (path.way.bank, 5.0);
        while s < path.len() - 5.0 {
            if !self.rng.chance(0.5) {
                s += self.rng.range(5.0, 12.0);
                continue;
            }
            for _ in 0..self.rng.int(3, 9) {
                let (p, n) = path.beside(s, k * 2.5);
                if !self.site.shaded(p, 0.95) && path.shut(s, 7.0) {
                    let a = self.rng.range(-0.16, 0.16);
                    let h = [n[0] * cos(a) - n[1] * sin(a), n[1] * cos(a) + n[0] * sin(a)];
                    let col = Some(self.rng.pick(&BIKES));
                    self.add(PropKind::Bike, Prop { col, ..Prop::new(p, [h[0] * k, 0.0, h[1] * k], 1.08) });
                }
                s += 0.62;
            }
            s += self.rng.range(3.0, 10.0);
        }
    }

    /// A bench that faces direction h, and perhaps somebody on it.
    fn bench(&mut self, p: P3, h: P2) {
        self.add(PropKind::Bench, Prop::new(p, [h[0], 0.0, h[1]], 1.08));
        for t in [-0.5, 0.5] {
            if self.rng.chance(0.42) {
                self.stay([p[0] - h[1] * t, p[1], p[2] + h[0] * t], h, true);
            }
        }
    }
    /// A table below a parasol, with guests on some of its four chairs.
    fn cafe(&mut self, p: P3) {
        let a = self.rng.next() * TAU;
        let h = [cos(a), sin(a)];
        let col = Some(self.rng.pick(&CLOTHS));
        self.add(PropKind::Cafe, Prop { col, ..Prop::new(p, [h[0], 0.0, h[1]], 1.1) });
        for i in 0..4 {
            if self.rng.chance(0.6) {
                let b = i as f64 / 4.0 * TAU + 0.4;
                let u = [h[0] * cos(b) - h[1] * sin(b), h[1] * cos(b) + h[0] * sin(b)];
                self.stay([p[0] + u[0] * 1.04, p[1], p[2] + u[1] * 1.04], [-u[0], -u[1]], true);
            }
        }
    }
}

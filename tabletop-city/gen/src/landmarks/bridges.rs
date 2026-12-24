//! Bridges from bank to bank.

use crate::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bridge {
    Suspension,
    Arch,
    Cable,
    Girder,
}
/// A bridge along a path from bank to bank.
#[derive(Clone, Debug)]
pub struct BridgePlan {
    pub kind: Bridge,
    pub deck: Line,
    pub a: P2,
    pub b: P2,
    /// half its width, 13.5 as a rule
    pub w: f64,
    /// height of towers and arches for longer spans, 1 as a rule
    pub s: f64,
    /// posts of the railing (60) and piers (4)
    pub posts: usize,
    pub piers: usize,
}
impl BridgePlan {
    /// Small bridges are only for people.
    fn for_cars(&self) -> bool {
        self.posts > 30
    }
}

/// How much of each end of a bridge belongs to the junction with the road along the bank.
pub fn bridge_end(l: f64) -> f64 {
    (l * 0.24).min(14.5)
}

/// Builds a bridge with its road and railings.
pub fn bridge(city: &mut City, cx: &Ctx, plan: &BridgePlan) {
    step!("bridge");
    let (u, mid) = (unit(plan.a, plan.b), plan.deck.at(plan.deck.len / 2.0));
    let b = city.b.at(mid[0], mid[2]);
    let mut works = Works { b, plan, u, v: [-u[1], u[0]], stone: concrete(), steel: white_steel() };
    works.deck();
    works.railings();
    match plan.kind {
        // the cables end behind the junction with the road along the bank, which is wider outside the river city
        Bridge::Suspension => works.suspension(if cx.land.is_some() { 17.6 } else { 14.7 }),
        Bridge::Arch => works.arch(),
        Bridge::Cable => works.cable_stayed(),
        Bridge::Girder => works.girder(),
    }
}

/// A bridge while it is built.
struct Works<'a> {
    b: &'a mut Builder,
    plan: &'a BridgePlan,
    /// directions on the plan: along the bridge and across it
    u: P2,
    v: P2,
    stone: Mat,
    steel: Mat,
}
impl Works<'_> {
    /// A spot of the deck: share of its length, metres beside its middle and above it.
    fn at(&self, t: f64, side: f64, y: f64) -> P3 {
        let q = self.plan.deck.at(t * self.plan.deck.len);
        [q[0] + self.v[0] * side, q[1] + y, q[2] + self.v[1] * side]
    }
    /// A slab with the road on it.
    fn deck(&mut self) {
        let (deck, w) = (&*self.plan.deck, self.plan.w);
        self.b.sweep(deck, &[[-w, -1.6], [w, -1.6], [w, -0.02], [-w, -0.02]], &self.stone);
        let asphalt = mat(layer::ASPHALT, tint::ASPHALT).seed(round(w - 0.5)).tone(210.0);
        // as wide as the slab, whose light edge would else lie across the road along the bank
        let mut road = |kind: u8, from: usize, to: usize| {
            self.b.ribbon_part(deck, 2.0 * w, 0.0, &asphalt.kind(kind), 0.0, from, to);
        };
        let n = deck.p.len() - 1;
        if !self.plan.for_cars() {
            road(kind::PATH, 0, n);
            return;
        }
        // the first and last nine metres carry no lines, for there cars turn
        let end = (round(9.0 / (deck.len / n as f64)).max(1.0) as usize).min(n);
        road(kind::NONE, 0, end);
        road(if w > 8.5 { kind::AVENUE } else { kind::STREET }, end, n - end);
        road(kind::NONE, n - end, n);
    }
    /// Pavements and railings on both sides, between the junctions at the ends. Small bridges have only a kerb.
    fn railings(&mut self) {
        let BridgePlan { ref deck, w, posts, .. } = *self.plan;
        let l = deck.len;
        let end = if self.plan.for_cars() { bridge_end(l) } else { 0.0 };
        let side = if end > 0.0 { Rc::new(shortened(deck, end)) } else { deck.clone() };
        let pavement = if self.plan.for_cars() { 2.4 } else { 1.2 };
        for s in [-1.0, 1.0] {
            // from a to b metres beside the middle, between two heights
            let mut strip = |a: f64, b: f64, [y0, y1]: P2, m: &Mat| {
                let [x0, x1] = if s < 0.0 { [-b, -a] } else { [a, b] };
                self.b.sweep(&side, &[[x0, y0], [x1, y0], [x1, y1], [x0, y1]], m);
            };
            strip(w - pavement, w + 0.2, [0.0, 0.35], &self.stone);
            strip(w, w + 0.25, [1.3, 1.6], &self.steel);
            for i in 0..=posts {
                let t = i as f64 / posts as f64;
                if t * l < end || t * l > l - end {
                    continue;
                }
                let p = self.at(t, s * (w + 0.1), 0.0);
                self.b.beam(p, [p[0], p[1] + 1.4, p[2]], 0.18, &self.steel);
            }
            if end > 0.0 {
                for t in [end / l, 1.0 - end / l] {
                    let p = self.at(t, s * (w + 0.1), 0.0);
                    self.b.cuboid([p[0], p[2]], self.u, 1.5, 1.0, p[1] - 1.0, p[1] + 2.0, &self.stone);
                }
            }
        }
    }
    /// A pier in the water, `long` metres along the bridge, on a wider foot.
    fn pier(&mut self, t: f64, long: f64) {
        let (q, w) = (self.at(t, 0.0, 0.0), self.plan.w);
        let c = [q[0], q[2]];
        self.b.cuboid(c, self.u, long, 2.0 * w - 1.0, -9.0, q[1] - 1.5, &self.stone);
        let foot = chamfer(&rect_poly(c, self.u, long + 4.0, 2.0 * w + 7.0), 0.3);
        self.b.prism(&foot, -9.0, -3.2, &self.stone);
    }

    /// Two towers that carry cables, which end `anchor` metres from the banks.
    fn suspension(&mut self, anchor: f64) {
        let BridgePlan { w, s, .. } = *self.plan;
        let l = self.plan.deck.len;
        let (h, thick) = (52.0 * s, s.sqrt());
        for t in [Cable::TOWER, 1.0 - Cable::TOWER] {
            self.gate(t, h, thick);
        }
        let ends = (Cable::TOWER * 0.4).min(anchor / l);
        let low = self.at(ends, 0.0, 0.0)[1] + 2.4;
        let dip = if s == 1.0 { 13.0 } else { self.at(0.5, 0.0, 0.0)[1] + 5.0 };
        let cable = Cable { ends, low, h, dip, thick: 0.75 * thick };
        let n = if s == 1.0 { 72 } else { 2 * round(l / 9.0) as usize };
        for side in [-w - 1.6, w + 1.6] {
            for t in [ends, 1.0 - ends] {
                self.anchorage(t, side);
            }
            self.hang(&cable, side, n);
        }
    }
    /// The block that holds the end of a cable.
    fn anchorage(&mut self, t: f64, side: f64) {
        let p = self.at(t, side, 0.0);
        let block = |l: f64, w: f64| rect_poly([p[0], p[2]], self.u, l, w);
        let (foot, top) = (block(4.6, 2.6), block(2.4, 2.0));
        self.b.loft(&foot, &top, p[1] - 1.5, p[1] + 3.0, &self.stone);
        self.b.cap(&top, p[1] + 3.0, &self.stone);
    }
    /// A cable in n pieces, and the hangers between it and the deck.
    fn hang(&mut self, cable: &Cable, side: f64, n: usize) {
        let steel = metal([226.0, 230.0, 232.0], 252.0);
        let (from, to, half) = (cable.ends, 1.0 - cable.ends, 0.5 / n as f64);
        let mut last = None;
        for i in 0..=n {
            let t = i as f64 / n as f64;
            if t < from - half || t > to + half {
                continue;
            }
            let t = clamp(t, from, to);
            let q = self.at(t, side, 0.0);
            let p = lift(q, cable.height(t));
            if let Some(last) = last {
                self.b.beam(last, p, cable.thick, &steel);
            }
            if i % 2 == 0 && p[1] > q[1] + 4.0 {
                self.b.beam(q, p, 0.2, &steel);
            }
            last = Some(p);
        }
    }
    /// A tower of a suspension bridge: a pier with two legs, crossbars and braces between them.
    fn gate(&mut self, t: f64, h: f64, thick: f64) {
        let BridgePlan { w, s, .. } = *self.plan;
        self.pier(t, 7.0);
        for side in [-1.0, 1.0] {
            let p = self.at(t, side * (w + 1.6), -2.0);
            self.b.beam2(p, lift(p, h), 3.0 * thick, 3.6 * thick, &self.steel);
        }
        for y in [20.0, 34.0, 47.0] {
            let (p, q) = (self.at(t, -w - 1.6, 0.0), self.at(t, w + 1.6, 0.0));
            self.b.beam(lift(p, y * s), lift(q, y * s), 2.4, &self.steel);
        }
        for side in [-1.0, 1.0] {
            for (y0, y1) in [(20.0, 34.0), (34.0, 47.0)] {
                let (p, q) = (self.at(t, -side * (w + 1.0), 0.0), self.at(t, side * (w + 1.0), 0.0));
                self.b.beam(lift(p, y0 * s), lift(q, y1 * s), 0.9, &self.steel);
            }
        }
    }

    /// The deck hangs from two arches that begin below it.
    fn arch(&mut self) {
        /// where the arches begin
        const T: f64 = 0.17;
        let BridgePlan { w, s, .. } = *self.plan;
        let along = |x: f64| lerp(T, 1.0 - T, x);
        let height = |x: f64| {
            let q = 2.0 * x - 1.0;
            -2.0 + 38.0 * s * (1.0 - q * q)
        };
        self.pier(T, 5.0);
        self.pier(1.0 - T, 5.0);
        let n = if s == 1.0 { 36 } else { 2 * round(24.0 * s) as usize };
        for side in [-w - 1.0, w + 1.0] {
            let mut last = None;
            for i in 0..=n {
                let x = i as f64 / n as f64;
                let q = self.at(along(x), side, 0.0);
                let p = lift(q, height(x));
                if let Some(last) = last {
                    self.b.beam2(last, p, 2.0, 2.6, &self.steel);
                }
                if i % 2 == 0 && p[1] > q[1] + 1.0 {
                    self.b.beam(q, p, 0.35, &self.steel);
                }
                last = Some(p);
            }
        }
        for x in [0.36, 0.44, 0.5, 0.56, 0.64] {
            let (p, q) = (self.at(along(x), -w - 1.0, 0.0), self.at(along(x), w + 1.0, 0.0));
            self.b.beam(lift(p, height(x)), lift(q, height(x)), 1.1, &self.steel);
        }
    }

    /// One tower like an A, with cables that fan out from its top.
    fn cable_stayed(&mut self) {
        /// where the tower stands
        const T: f64 = 0.36;
        let w = self.plan.w;
        let h = 74.0 * self.plan.s;
        self.pier(T, 8.0);
        let top = self.at(T, 0.0, 0.0);
        for side in [-1.0, 1.0] {
            let foot = self.at(T, side * (w + 2.0), -4.0);
            self.b.beam(foot, lift(top, h - 22.0), 3.2, &self.stone);
        }
        self.b.beam(lift(top, h - 24.0), lift(top, h), 3.6, &self.stone);
        // the feet of the cables are evenly spaced, back towards the near bank and on to the far one
        let end = (bridge_end(self.plan.deck.len) + 1.0) / self.plan.deck.len;
        let (back, on) = (((T - end) / 11.0).min(0.029), ((1.0 - end - T) / 11.0).min(0.05));
        for side in [-1.0, 1.0] {
            for i in 1..=11 {
                let i = i as f64;
                for step in [-back, on] {
                    let foot = self.at(T + i * step, side * (w + 0.4), 0.0);
                    self.b.beam(lift(top, h - 23.0 + i * 1.9), foot, 0.26, &self.steel);
                }
            }
        }
    }

    fn girder(&mut self) {
        let n = self.plan.piers;
        if n == 4 {
            [0.22, 0.41, 0.59, 0.78].iter().for_each(|t| self.pier(*t, 4.0));
        } else {
            (1..=n).for_each(|i| self.pier(i as f64 / (n + 1) as f64, 4.0));
        }
    }
}
/// How the cables of a suspension bridge run. Places are shares of its length.
struct Cable {
    /// where they begin; they end as far from the other bank
    ends: f64,
    /// their height there, on the towers, and in the middle
    low: f64,
    h: f64,
    dip: f64,
    thick: f64,
}
impl Cable {
    /// where the first tower stands
    const TOWER: f64 = 0.26;

    fn height(&self, t: f64) -> f64 {
        let Self { ends, low, h, dip, .. } = *self;
        let climb = |t: f64| lerp(low, h, pow(t.max(0.0) / (Self::TOWER - ends), 1.35));
        if t < Self::TOWER {
            climb(t - ends)
        } else if t > 1.0 - Self::TOWER {
            climb(1.0 - ends - t)
        } else {
            let x = (t - 0.5) / (0.5 - Self::TOWER);
            dip + (h - dip) * (x * x)
        }
    }
}
/// A path without the first and the last `end` metres.
fn shortened(path: &Path, end: f64) -> Path {
    let to = path.len - end;
    let between = path.p.iter().zip(&path.s).filter(|(_, s)| **s > end + 1.0 && **s < to - 1.0);
    let mut p = vec![path.at(end)];
    p.extend(between.map(|(p, _)| p));
    p.push(path.at(to));
    Path::new(p)
}
/// The same spot of the plan at height y.
fn lift(p: P3, y: f64) -> P3 {
    [p[0], y, p[2]]
}

//! The landmarks: one large hall in every block.

use super::*;
use crate::site::OVER;
use crate::things::{Thing, What};

impl Plot<'_> {
    /// Whether the plan could only spare a small place for it.
    fn small(&self) -> bool {
        self.w.min(self.d) < 60
    }

    /// A forest of columns that stand in a pool, with a clearing under the sky.
    pub(super) fn hall_of_columns(&mut self) {
        let (w, d, tall) = (self.w, self.d, self.tall);
        self.shell();
        let pool = [10, 10, w - 10, d - 10];
        self.pool(pool, 10);
        for i in 0..4 {
            self.s.fill([10, -10, 10 + 2 * i], [w - 10, -1 - 2 * i, 12 + 2 * i]);
        }
        let [m, n] = self.mid();
        let clearing = [w / 2 - 13, d / 2 - 13, w / 2 + 13, d / 2 + 13];
        for u in Self::piers(w) {
            for v in Self::piers(d) {
                let (a, b) = (f64::from(u), f64::from(v));
                if (a - m).abs() < 13. && (b - n).abs() < 13. && !self.small() {
                    continue;
                }
                self.post([a, b], 2.3, [-10, tall]);
            }
        }
        self.above(clearing);
        if matches!(self.mood, Mood::Bright | Mood::Day | Mood::Dull) {
            for (a, b) in [(6, 6), (w - 6, 6), (6, d - 6), (w - 6, d - 6)] {
                self.above([a - 3, b - 3, a + 3, b + 3]);
            }
        }
        for v in [10 + (d - 20) / 4, 10 + (d - 20) * 3 / 4] {
            let glow = self.wet_lamp;
            for (u, way) in [(10, 1.), (w - 10, -1.)] {
                self.s.lamp([f64::from(u), -4., f64::from(v)], [way, 0., 0.], 1., glow);
            }
        }
        for side in [1, 3] {
            if self.finds.yes(0.5) {
                self.ladder(side, d / 2 - 4, 10);
            }
            if self.finds.yes(0.2) {
                self.lounger(side, 4, side == 1);
            }
        }
        let lane = f64::from(LANE + STEP);
        self.look([lane, 4.], [lane + 9., 3., f64::from(d)], 60., 1.5);
        self.look([4., n], [f64::from(w), 1., n + 7.], 62., 1.4);
        self.look([f64::from(w) - 5., f64::from(d) - 7.], [m - 5., 0., n], 62., 1.2);
    }

    /// A long pool for swimmers who never came.
    pub(super) fn basin(&mut self) {
        let (w, d, tall) = (self.w, self.d, self.tall);
        self.shell();
        let (u0, u1, v0, v1) = (11, w - 11, 12, d - 12);
        // it gets deeper in four steps
        for i in 0..4 {
            let long = (v1 - v0) / 4;
            let to = if i == 3 { v1 } else { v0 + (i + 1) * long };
            self.s.carve([u0, -8 - 4 * i, v0 + i * long], [u1, 1, to]);
        }
        self.waters.push([u0, v0, u1, v1]);
        // lines for the lanes, and blocks to jump from
        let lanes = (u1 - u0) / 9;
        for i in 0..lanes {
            let u = u0 + 4 + i * 9 + (u1 - u0 - lanes * 9) / 2;
            self.s.line([u, -24, v0 + 3], [u + 1, 0, v1 - 3]);
            self.s.fill([u - 1, 0, v1 + 1], [u + 2, 4, v1 + 4]);
        }
        // a row of high windows on one side
        let glow = self.pane();
        if !matches!(self.mood, Mood::Glow) {
            for v in Self::lanes(d) {
                let ys = [17, tall - 4];
                for side in [1, 3] {
                    if side == 1 || self.mood == Mood::Day {
                        let [a, b] = self.at_wall(side, [v - 5, v + 5], [-1, 0], ys);
                        self.s.carve(a, b);
                        let [a, b] = self.at_wall(side, [v - 5, v + 5], [-2, -1], ys);
                        self.s.light(a, b, glow);
                    }
                }
            }
        }
        // pillars at the walls carry beams from side to side
        for v in Self::piers(d) {
            self.s.fill([0, tall - 4, v - 1], [w, tall, v + 1]);
            for (a, b) in [(0, 2), (w - 2, w)] {
                self.s.fill([a, 0, v - 1], [b, tall, v + 1]);
            }
        }
        if self.mood == Mood::Bright {
            for v in Self::lanes(d) {
                self.above([u0 + 4, v - 4, u1 - 4, v + 4]);
            }
        }
        if self.mood == Mood::Sun {
            self.above([w / 2 - 12, d / 2 - 14, w / 2 + 12, d / 2 + 14]);
        }
        self.lamps([u0, v0, u1, v1], 8, None);
        for side in [1, 3] {
            for v in [v0 + 9, v1 - 9] {
                self.ladder(side, v, 11);
            }
            if self.finds.yes(0.4) {
                self.buoy(side);
            } else if self.finds.yes(0.25) {
                self.lounger(side, 5, side == 3);
            }
        }
        if self.finds.yes(0.5) {
            let look = self.finds.whole(0, 2) as u8;
            for i in 1..lanes {
                let u = u0 + i * 9 + (u1 - u0 - lanes * 9) / 2;
                let (at, size) = ([f64::from(u), 0.08, f64::from(v0)], f64::from(v1 - v0));
                self.s.thing(Thing { at, turn: PI, kind: What::Rope, look, size });
            }
        }
        let [m, n] = self.mid();
        self.look([m, 4.], [m + 2., 0., n], 60., 1.4);
        self.look([5., f64::from(d) - 6.], [m + 4., 0., n], 62., 1.4);
    }

    /// Round water under a round roof that opens to the sky.
    pub(super) fn rotunda(&mut self) {
        self.tall = 24;
        let tall = self.tall;
        self.shell();
        let [m, n] = self.mid();
        let r = m.min(n) - 15.;
        // the roof goes up in rings, each narrower than the one below it
        let rings = if self.small() { 3 } else { 5 };
        let narrow = (r - 9.) / f64::from(rings);
        for i in 0..rings {
            let from = tall + i * 5;
            // the ceiling around it reaches as far as the wall of the ring below
            let wide = if i == 0 { 2. } else { narrow + OVER };
            self.s.hood([m, n], r - narrow * f64::from(i), [from, from + 5], wide);
        }
        let top = tall + rings * 5;
        let glow = match self.mood {
            Mood::Sun => SKY,
            Mood::Day => DAY,
            Mood::Dull => DULL,
            Mood::Bright => self.electric,
            _ => NIGHT_SKY,
        };
        self.s.oculus([m, n], 8., [top, top + 4], narrow + 1. + OVER, glow);
        // the pool, and a round step in it
        let wide = r - 3.;
        self.round_pool([m, n], wide, 3);
        self.s.pit([m, n], wide - 5., [-12, -3]);
        let count = (r * TAU / 14.).round() as i32 / 4 * 4;
        for i in 0..count {
            let a = TAU * (f64::from(i) + 0.5) / f64::from(count);
            // not under the round opening above them, but beside it
            let at = r + 4.;
            self.post([m + a.cos() * at, n + a.sin() * at], 1.9, [0, tall]);
        }
        let lamp = self.wet_lamp;
        for i in 0..8 {
            let a = TAU * (f64::from(i) + 0.5) / 8.;
            let at = wide - 5.1;
            self.s.lamp([m + a.cos() * at, -6., n + a.sin() * at], [-a.cos(), 0., -a.sin()], 1., lamp);
        }
        // between two of the columns
        self.s.spot([m, 11.8, 2.5], [m, 6., n], 66., 1.6);
        self.s.spot([m + 3., 5., n - wide + 3.], [m, f64::from(tall), n + 6.], 74., 1.2);
    }

    /// Steps on all sides, down into the water and up again to an island in the light.
    pub(super) fn terraces(&mut self) {
        let (w, d, tall) = (self.w, self.d, self.tall);
        self.shell();
        let mut inset = 10;
        let mut y = -1;
        let mut lit = None;
        while w.min(d) - 2 * inset > 34 && y > -20 {
            self.s.carve([inset, y, inset], [w - inset, y + 3, d - inset]);
            lit = lit.or((y == FRONT_LIT).then_some(inset));
            inset += 3;
            y -= if y == -1 { 1 } else { 2 };
        }
        self.s.carve([inset, y, inset], [w - inset, y + 3, d - inset]);
        let (m, n) = (w / 2, d / 2);
        // the island
        let mut half = 11;
        let mut top = y + 2;
        while half > 3 {
            self.s.fill([m - half, y - 1, n - half], [m + half, top.min(4), n + half]);
            half -= 1;
            top += 2;
            if top == 0 {
                top = 1;
            }
        }
        self.above([m - 9, n - 9, m + 9, n + 9]);
        for (u, v) in [(PIER, PIER), (w - PIER, PIER), (PIER, d - PIER), (w - PIER, d - PIER)] {
            self.post([f64::from(u), f64::from(v)], 2.6, [-12, tall]);
        }
        self.waters.push([12, 12, w - 12, d - 12]);
        let lit = lit.unwrap_or(inset);
        self.lamps([lit, lit, w - lit, d - lit], 4 - y, None);
        let [m, n] = self.mid();
        self.look([5., 5.], [m, 2., n], 64., 1.5);
        self.look([m + 3., 4.], [m, 0., n], 66., 1.3);
    }

    /// Rows of pillars in black water, joined by arches. Narrow ways lead from door to door.
    pub(super) fn cistern(&mut self) {
        let (w, d, tall) = (self.w, self.d, self.tall);
        self.shell();
        self.pool([0, 0, w, d], 13);
        // ways along the walls, and across wherever there is a door on both sides
        for (a, b) in [([0, 0], [w, 5]), ([0, d - 5], [w, d]), ([0, 0], [5, d]), ([w - 5, 0], [w, d])] {
            self.s.fill([a[0], -13, a[1]], [b[0], 1, b[1]]);
        }
        let mid = |long: i32| Self::lanes(long).nth(Self::lanes(long).count() / 2).unwrap_or(LANE);
        let (u, v) = (mid(w), mid(d));
        self.s.fill([u - 3, -13, 0], [u + 3, 1, d]);
        self.s.fill([0, -13, v - 3], [w, 1, v + 3]);
        let spring = tall - 9;
        let paint = Some(self.s.paint);
        for u in Self::piers(w) {
            self.s.fill([u - 1, spring + 1, 0], [u + 1, tall, d]);
            for v in Self::piers(d) {
                self.pillar([u, v], 2, [-13, tall]);
            }
            for v in Self::lanes(d) {
                let mut s = self.s.from(u - 1, v);
                let mut s = s.turned(1);
                s.arch([-5, 5], [spring, spring], [0, 2], [paint, paint]);
                // the arches rest on consoles, so that there is room for the tiles around them
                for u in [-6, 5] {
                    s.fill([u, spring - 2, 0], [u + 1, spring, 2]);
                }
            }
        }
        let ways = [u, v];
        for (i, u) in (0..).zip(Self::lanes(w)) {
            for (j, v) in (0..).zip(Self::lanes(d)) {
                match self.mood {
                    // not under the ways
                    Mood::Glow if (i * 2 + j) % 4 == 1 && u != ways[0] && v != ways[1] => {
                        let glow = self.wet_lamp;
                        self.s.lamp([f64::from(u), -12.95, f64::from(v)], [0., 1., 0.], 1.2, glow);
                    }
                    Mood::Sun if (i + j * 2) % 7 == 3 => self.above([u - 3, v - 3, u + 3, v + 3]),
                    Mood::Dim if (i + j * 2) % 4 == 1 => self.above([u - 2, v - 4, u + 2, v + 4]),
                    _ => {}
                }
            }
        }
        let [m, n] = self.mid();
        self.look([f64::from(u) - 2., 3.], [f64::from(u) + 3., 4., n * 1.5], 60., 1.5);
        self.aim([2.5, 2.5], [m, 3., n], &ASIDE, 62., 1.3);
    }

    /// Small square pools in rows, each with a light of its own.
    pub(super) fn squares(&mut self) {
        let (w, d) = (self.w, self.d);
        self.shell();
        for (i, u) in (0..).zip(Self::piers(w)) {
            for (j, v) in (0..).zip(Self::piers(d)) {
                let pool = [u - 5, v - 5, u + 5, v + 5];
                let deep = if (i + j) % 3 == 0 { 24 } else { 7 };
                self.pool(pool, deep);
                match self.mood {
                    Mood::Glow | Mood::Dark => {
                        let glow = self.wet_lamp;
                        let y = -f64::from(deep.min(12)) + 2.;
                        self.s.lamp([f64::from(u) - 4.99, y, f64::from(v)], [1., 0., 0.], 1., glow);
                    }
                    Mood::Dim if (i + j) % 2 == 0 => {}
                    _ => self.above([u - 3, v - 3, u + 3, v + 3]),
                }
            }
        }
        let [m, n] = self.mid();
        self.look([4., 5.], [m, 0., n], 62., 1.4);
        self.look([f64::from(LANE), 2.], [f64::from(LANE) + 14., 0., n * 1.2], 62., 1.2);
    }

    /// Sun on water, and shade behind arches all around.
    pub(super) fn court(&mut self) {
        let (w, d, tall) = (self.w, self.d, self.tall);
        let low = 22;
        self.s.carve([0, 1, 0], [w, low, d]);
        self.s.carve([PIER + 2, 1, PIER + 2], [w - PIER - 2, tall, d - PIER - 2]);
        self.s.light([PIER + 2, tall, PIER + 2], [w - PIER - 2, tall + 1, d - PIER - 2], SKY);
        let paint = Some(self.s.paint);
        // a wall of arches between the walk and the court
        for side in 0..4 {
            let long = self.long(side);
            let [a, b] = self.at_wall(side, [PIER - 2, long - PIER + 2], [PIER - 2, PIER + 2], [1, low]);
            self.s.fill(a, b);
            let lanes: Vec<i32> = Self::lanes(long).collect();
            for &lane in &lanes[1..lanes.len() - 1] {
                let mut s = match side {
                    0 => self.s.from(lane, PIER + 2),
                    1 => self.s.from(w - PIER - 2, lane),
                    2 => self.s.from(lane, d - PIER - 2),
                    _ => self.s.from(PIER + 2, lane),
                };
                let mut s = s.turned([2, 1, 0, 3][side]);
                s.arch([-5, 5], [1, 11], [0, 4], [paint, paint]);
            }
        }
        let pool = [PIER + 9, PIER + 9, w - PIER - 9, d - PIER - 9];
        self.pool(pool, 9);
        for i in 0..4 {
            self.s.fill([pool[0], -9, pool[1] + 2 * i], [pool[2], -1 - 2 * i, pool[1] + 2 + 2 * i]);
        }
        for side in [1, 3] {
            if self.finds.yes(0.5) {
                self.ladder(side, d / 2 + 5, PIER + 9);
            }
        }
        let [m, n] = self.mid();
        self.look([f64::from(LANE), 4.], [m + 4., 2., n], 64., 1.4);
        self.s.spot([f64::from(PIER) + 5., 11.8, f64::from(PIER) + 5.], [m + 3., 0., n + 5.], 66., 1.5);
    }

    /// Three aisles behind arches. The one in the middle is under water.
    pub(super) fn arcades(&mut self) {
        let (w, d, tall) = (self.w, self.d, self.tall);
        let low = 20;
        let piers: Vec<i32> = Self::piers(w).collect();
        let (a, b) = (piers[piers.len() / 4], piers[piers.len() - 1 - piers.len() / 4]);
        self.s.carve([0, 1, 0], [w, low, d]);
        self.s.carve([a, 1, 0], [b, tall, d]);
        let paint = Some(self.s.paint);
        for u in [a, b] {
            self.s.fill([u - 2, 0, 0], [u + 2, tall, d]);
            for v in Self::lanes(d) {
                let mut s = self.s.from(u - 2, v);
                let mut s = s.turned(1);
                s.arch([-5, 5], [1, 10], [0, 4], [paint, paint]);
            }
        }
        let pool = [a + 7, 9, b - 7, d - 9];
        self.pool(pool, 8);
        for i in 0..3 {
            self.s.fill([pool[0], -8, 9 + 2 * i], [pool[2], -1 - 2 * i, 11 + 2 * i]);
        }
        self.lamps(pool, 8, Some((0, 6)));
        // windows above the arches, or light between beams
        let glow = self.pane();
        let mid = (a + b) / 2;
        for v in Self::lanes(d) {
            if matches!(self.mood, Mood::Sun | Mood::Bright) {
                self.above([mid - 5, v - 5, mid + 5, v + 5]);
            } else if self.mood != Mood::Glow {
                for (u, out) in [(a + 2, -1), (b - 2, 1)] {
                    let (from, to) = if out < 0 { (u - 1, u) } else { (u, u + 1) };
                    self.s.carve([from, 24, v - 5], [to, tall - 3, v + 5]);
                    self.s.light([from + out, 24, v - 5], [to + out, tall - 3, v + 5], glow);
                }
            }
        }
        for (side, edge) in [(3, a + 7), (1, w - b + 7)] {
            if self.finds.yes(0.6) {
                self.ladder(side, d * 2 / 3, edge);
            }
            if self.finds.yes(0.3) {
                self.lounger(side, 4, side == 1);
            }
        }
        if self.finds.yes(0.4) {
            self.buoy(2);
        }
        let [_, n] = self.mid();
        self.look([f64::from(mid) - 3., 4.], [f64::from(mid) + 1., 6., f64::from(d)], 62., 1.5);
        self.look([f64::from(a) - 8., 5.], [f64::from(mid), 2., n * 1.2], 62., 1.2);
    }
}

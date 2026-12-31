//! Rooms of a few cells, most of them with a pool.

use super::*;

impl Plot<'_> {
    /// Columns in every bay but those near the middle, if `hollow`. `r`: how thick, half of it.
    fn columns(&mut self, r: f64, hollow: bool) {
        let [m, n] = self.mid();
        let (floor, tall) = (self.floor, self.tall);
        for u in Self::piers(self.w).collect::<Vec<_>>() {
            for v in Self::piers(self.d).collect::<Vec<_>>() {
                let [a, b] = [f64::from(u), f64::from(v)];
                if hollow && (a - m).abs() < 12. && (b - n).abs() < 12. {
                    continue;
                }
                self.s.column([a, b], r, [floor, tall], Role::Wall);
            }
        }
    }
    /// Windows in every lane of a wall that has no opening there.
    pub(super) fn windows(&mut self, side: usize, ys: [i32; 2], half: i32) {
        let glow = self.pane();
        for lane in Self::lanes(self.long(side)).collect::<Vec<_>>() {
            self.window(side, [lane - half, lane + half], ys, glow);
        }
    }

    /// A mirror from wall to wall.
    pub(super) fn shallow(&mut self) {
        let (w, d) = (self.w, self.d);
        self.shell();
        if w.min(d) >= 28 {
            self.columns(1.3, false);
        }
        let [u, v] = self.mid();
        match self.mood {
            Mood::Glow | Mood::Dark => {
                // a deep pool in the middle, and light in it
                if w.min(d) >= 28 {
                    let pool = [w / 2 - 6, d / 2 - 6, w / 2 + 6, d / 2 + 6];
                    self.pool(pool, 14);
                    self.lamps(pool, 14);
                }
            }
            _ => {
                let free = (0..4).map(|s| (2 + s) % 4).find(|&s| self.clear(s, 2, self.long(s) - 2));
                if let Some(side) = free.filter(|_| self.mood != Mood::Dim) {
                    self.windows(side, [3, self.tall - 4], 5);
                }
                for a in Self::lanes(w).step_by(2) {
                    for b in Self::lanes(d).step_by(2) {
                        self.above([a - 3, b - 3, a + 3, b + 3]);
                    }
                }
            }
        }
        self.look([4., 2.], [u + 3., 3., v + 6.], 64., 0.8);
    }

    /// Dry, with benches to sit on and look at a wall of light.
    pub(super) fn benches(&mut self) {
        let (w, d, tall) = (self.w, self.d, self.tall);
        self.shell();
        self.windows(2, [5, tall - 4], 5);
        self.bench(1);
        self.bench(3);
        let [u, v] = self.mid();
        if w >= 28 && d >= 28 {
            // two more, back to back
            self.s.fill([w / 2 - 3, 0, d / 2 - 7], [w / 2 + 3, 4, d / 2 + 7]);
        }
        if !matches!(self.mood, Mood::Sun) {
            for a in Self::lanes(d) {
                self.above([w / 2 - 4, a - 3, w / 2 + 4, a + 3]);
            }
        }
        self.look([u - 2., 1.5], [u + 1., 6., v * 2.], 64., 0.5);
    }

    /// A pool, and a light of the same shape above it.
    pub(super) fn plunge(&mut self) {
        let (w, d, tall) = (self.w, self.d, self.tall);
        self.shell();
        let pool = [8, 8, w - 8, d - 8];
        let deep = self.chance.whole(8, 16);
        self.pool(pool, deep);
        // steps down at one end, as wide as the pool
        let count = (deep / 2).min((d - 20) / 4).clamp(2, 5);
        for i in 0..count {
            self.s.fill([8, -deep, 8 + i * 2], [w - 8, -1 - i * 2, 10 + i * 2]);
        }
        self.lamps(pool, deep);
        self.above([11, 12, w - 11, d - 10]);
        if self.chance.yes(0.5) && w >= 28 {
            for (u, v) in [(6, 6), (w - 6, 6), (6, d - 6), (w - 6, d - 6)] {
                self.s.fill([u - 1, 0, v - 1], [u + 1, tall, v + 1]);
            }
        }
        if self.chance.yes(0.4) {
            self.windows(2, [6, tall - 4], 4);
        }
        let [u, v] = self.mid();
        self.look([4., 2.5], [u + 3., -2., v + 5.], 66., 1.);
    }

    /// Steps from all sides down to deep water, and in large rooms up again to an island.
    pub(super) fn steps(&mut self) {
        let (w, d, tall) = (self.w, self.d, self.tall);
        self.shell();
        let least = w.min(d);
        let mut inset = 6;
        let mut y = -1;
        while least - 2 * inset > 10 && y > -14 {
            self.s.carve([inset, y, inset], [w - inset, y + 2, d - inset]);
            inset += 2;
            y -= if y == -1 { 1 } else { 2 };
        }
        self.s.carve([inset, y - 3, inset], [w - inset, y + 2, d - inset]);
        self.lamps([inset, inset, w - inset, d - inset], 3 - y);
        self.above([w / 2 - least / 5, d / 2 - least / 5, w / 2 + least / 5, d / 2 + least / 5]);
        if least >= 44 {
            for (u, v) in [(PIER, PIER), (w - PIER, PIER), (PIER, d - PIER), (w - PIER, d - PIER)] {
                self.s.fill([u - 2, -14, v - 2], [u + 2, tall, v + 2]);
            }
        }
        let [u, v] = self.mid();
        self.look([3.5, 3.], [u + 1., -3., v + 2.], 68., 1.);
    }

    /// Two long pools side by side.
    pub(super) fn baths(&mut self) {
        let (w, d) = (self.w, self.d);
        let vaulted = self.style == Style::Vault;
        if vaulted {
            self.s.carve([0, 1, 0], [w, 10, d]);
            self.s.vault([0, w], 10, [0, d], Role::Ceiling);
        } else {
            self.shell();
        }
        let deep = self.chance.whole(6, 10);
        let mid = w / 2;
        for pool in [[6, 7, mid - 3, d - 7], [mid + 3, 7, w - 6, d - 7]] {
            self.pool(pool, deep);
            self.s.stairs([pool[0], pool[2]], d - 13, [-deep, -deep + 4], [2, 3]);
            self.lamps(pool, deep);
        }
        if vaulted {
            if self.clear(2, mid - 6, mid + 6) {
                let glow = self.pane();
                self.window(2, [mid - 5, mid + 5], [6, 18], glow);
            }
            self.cove_at(9);
        } else {
            for v in Self::lanes(d) {
                self.above([7, v - 4, w - 7, v + 4]);
            }
        }
        let u = f64::from(mid);
        self.look([u, 2.], [u + 1., 1., f64::from(d) * 0.7], 64., 1.);
    }
    /// Light along both long walls.
    fn cove_at(&mut self, y: i32) {
        let glow = match self.mood {
            Mood::Sun | Mood::Day => DAY,
            Mood::Dull => DULL,
            Mood::Bright => self.electric,
            Mood::Dim => STRIP,
            _ => return,
        };
        let (w, d) = (self.w, self.d);
        for (side, u) in [(3, -1), (1, w)] {
            for v in 1..d - 1 {
                if self.clear(side, v, v + 1) {
                    self.s.light([u, y, v], [u + 1, y + 1, v + 1], glow);
                }
            }
        }
    }

    /// Deep water from wall to wall, and one way across.
    pub(super) fn bridge(&mut self) {
        let (w, d, tall) = (self.w, self.d, self.tall);
        // the water lies in lanes where nobody comes in from the sides
        let lanes: Vec<i32> = Self::lanes(d).collect();
        let free = |lane: i32| self.clear(1, lane - 6, lane + 6) && self.clear(3, lane - 6, lane + 6);
        let inner = &lanes[1..lanes.len() - 1];
        let Some(&lane) = inner.iter().find(|l| free(**l)) else { return self.plunge() };
        self.shell();
        let pool = [0, lane - 9, w, lane + 9];
        self.pool(pool, 16);
        let mid = w / 2;
        self.s.fill([mid - 3, 0, lane - 9], [mid + 3, 1, lane + 9]);
        for v in [lane - 5, lane + 5] {
            self.s.fill([mid - 2, -16, v - 1], [mid + 2, 0, v + 1]);
        }
        self.lamps([0, lane - 9, w, lane + 9], 8);
        self.above([4, lane - 6, w - 4, lane + 6]);
        for side in [1, 3] {
            let glow = self.pane();
            self.window(side, [lane - 6, lane + 6], [4, tall - 5], glow);
        }
        let u = f64::from(mid);
        self.look([u - 7., 2.5], [u + 4., 0., f64::from(lane) + 4.], 66., 1.);
    }

    /// Square islands in the water.
    pub(super) fn islands(&mut self) {
        let (w, d, tall) = (self.w, self.d, self.tall);
        self.shell();
        let deep = self.chance.whole(6, 12);
        let pool = [6, 6, w - 6, d - 6];
        self.pool(pool, deep);
        let large = w.min(d) >= 44;
        let piers = |long: i32| Self::piers(long).collect::<Vec<_>>();
        for (i, &u) in piers(w).iter().enumerate() {
            for (j, &v) in piers(d).iter().enumerate() {
                let tower = large && (i + j) % 2 == 1;
                let half = if large { 3 } else { 4 };
                self.s.fill([u - half, -deep, v - half], [u + half, 1, v + half]);
                if tower {
                    self.s.column([f64::from(u), f64::from(v)], 1.6, [1, tall], Role::Wall);
                } else {
                    self.above([u - 3, v - 3, u + 3, v + 3]);
                }
            }
        }
        self.lamps(pool, deep);
        let [u, v] = self.mid();
        self.look([3., 2.5], [u + 2., 0., v + 6.], 64., 1.);
    }

    /// Square pillars, and light in every other bay.
    pub(super) fn pillars(&mut self) {
        let (w, d) = (self.w, self.d);
        self.tall = self.tall.min(22);
        let (tall, floor) = (self.tall, self.floor);
        self.shell();
        for u in Self::piers(w) {
            for v in Self::piers(d) {
                self.s.fill([u - 2, floor - 1, v - 2], [u + 2, tall, v + 2]);
            }
        }
        let odd = i32::from(self.chance.yes(0.5));
        for (i, u) in (0..).zip(Self::lanes(w)) {
            for (j, v) in (0..).zip(Self::lanes(d)) {
                if (i + j + odd) % 2 == 0 {
                    self.above([u - 3, v - 3, u + 3, v + 3]);
                } else if floor > 0 && self.inner(u, v) {
                    let pool = [u - 5, v - 5, u + 5, v + 5];
                    self.pool(pool, 7);
                    self.lamps(pool, 7);
                }
            }
        }
        let [u, v] = self.mid();
        self.look([5., 2.], [u + 6., 5., v * 1.6], 64., 0.8);
    }
    /// Whether a lane is not one of those at the walls, where doors may be.
    fn inner(&self, u: i32, v: i32) -> bool {
        (8..self.w - 8).contains(&u) && (8..self.d - 8).contains(&v)
    }

    /// Black water, and something shining at the ground of it.
    pub(super) fn dark_pool(&mut self) {
        let (w, d) = (self.w, self.d);
        self.tall = self.tall.min(17);
        self.shell();
        let pool = [6, 6, w - 6, d - 6];
        let deep = self.chance.whole(18, 28);
        self.pool(pool, deep);
        let glow = self.wet_lamp;
        let count = (w.max(d) / 18).max(1);
        for i in 0..count {
            let t = (f64::from(i) + 0.5) / f64::from(count);
            let low = -f64::from(deep) + 4. + 5. * self.chance.unit();
            let (u, v, way) = if w > d {
                (6. + t * f64::from(w - 12), 6., [0., 0., 1.])
            } else {
                (6., 6. + t * f64::from(d - 12), [1., 0., 0.])
            };
            self.s.lamp([u, low, v], way, 1.3, glow);
        }
        if self.mood == Mood::Dim {
            self.above([w / 2 - 6, d / 2 - 6, w / 2 + 6, d / 2 + 6]);
        }
        let [u, v] = self.mid();
        self.look([3., 2.5], [u + 1., -4., v + 3.], 68., 1.);
    }

    /// Open to the sky, warm and bright. One does not find many of these.
    pub(super) fn sunroom(&mut self) {
        let (w, d, tall) = (self.w, self.d, self.tall);
        self.shell();
        let sky = [7, 7, w - 7, d - 7];
        self.s.skylight([sky[0], sky[1]], [sky[2], sky[3]], tall, 6, SKY);
        // beams under the sky throw their shadows on everything
        let wide = w > d;
        let long = if wide { w } else { d };
        for i in 0..(long - 14) / 7 {
            let at = 10 + i * 7;
            if wide {
                self.s.fill([at, tall + 2, 7], [at + 1, tall + 4, d - 7]);
            } else {
                self.s.fill([7, tall + 2, at], [w - 7, tall + 4, at + 1]);
            }
        }
        if self.floor > 0 {
            let pool = [w / 2 - w / 4, d / 2 - d / 4, w / 2 + w / 4, d / 2 + d / 4];
            self.pool(pool, 5);
            self.s.fill([pool[0], -5, pool[1]], [pool[2], -2, pool[1] + 3]);
        }
        self.bench(2);
        let [u, v] = self.mid();
        self.look([4., 2.5], [u + 2., 1., v + 4.], 66., 1.2);
    }

    /// Where slides from above end: one comes out of the wall over a deep pool.
    pub(super) fn landing(&mut self) {
        let (w, d, tall) = (self.w, self.d, self.tall);
        self.shell();
        let mid = w / 2;
        let pool = [7, 7, w - 7, d - 7];
        self.pool(pool, 14);
        self.pool([mid - 7, d - 8, mid + 7, d], 14);
        self.s.stairs([7, w - 7], 7, [-14, -14], [1, 2]);
        for i in 0..4 {
            self.s.fill([7, -14, 7 + i * 2], [w - 7, -1 - i * 2, 9 + i * 2]);
        }
        self.lamps(pool, 14);
        self.above([mid - 8, d / 2 - 8, mid + 8, d / 2 + 8]);
        self.s.tube_end([f64::from(mid), 9., f64::from(d)], tall);
        let [u, v] = self.mid();
        self.look([u - 7., 3.], [u + 2., 4., v * 2.], 66., 1.);
    }
}

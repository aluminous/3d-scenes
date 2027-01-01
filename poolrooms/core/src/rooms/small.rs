//! Small rooms: a cell or two.

use super::*;

/// How thick the walls are that have alcoves in them.
const THICK: i32 = 5;
/// Whether something in such a wall, `long` tiles from end to end, is too near to its end for an alcove.
pub fn corner(lane: i32, long: i32) -> bool {
    lane - 4 < THICK || lane + 4 > long - THICK
}

impl Plot<'_> {
    /// A corner to rest in.
    pub(super) fn nook(&mut self) {
        let (w, d, tall) = (self.w, self.d, self.tall);
        self.shell();
        match self.chance.whole(0, 2) {
            0 => {
                // a tub, just large enough for one
                self.pool([3, d - 8, w - 3, d - 2], 5);
                self.lamps([3, d - 8, w - 3, d - 2], 5, None);
                self.above([4, d - 8, w - 4, d - 3]);
            }
            1 => {
                self.bench(2);
                let glow = self.pane();
                self.window(2, [3, w - 3], [6, tall - 3], glow);
            }
            _ => {
                self.bench(1);
                self.bench(3);
                self.above([w / 2 - 2, d / 2 - 2, w / 2 + 2, d / 2 + 2]);
            }
        }
        self.view(4., 66., 0.25);
    }

    /// Water so deep that one cannot see how deep, and a light far below.
    pub(super) fn well(&mut self) {
        let (w, d) = (self.w, self.d);
        self.shell();
        let [u, v] = self.mid();
        let glow = self.wet_lamp;
        let deep = 30;
        if w.min(d) < 20 {
            let v = if d > 20 { v.floor() + 4. } else { v };
            let (a, b) = (u as i32, v as i32);
            self.pool([a - 3, b - 3, a + 3, b + 3], deep);
            for (y, way, side) in [(-24., [1., 0., 0.], -3.), (-15., [-1., 0., 0.], 3.), (-6., [1., 0., 0.], -3.)] {
                self.s.lamp([u + side, y, v], way, 0.8, glow);
            }
            self.look([u, 1.5], [u, -6., v + 2.], 74., 0.7);
        } else {
            let r = f64::from(w.min(d)) / 2. - 7.;
            self.round_pool([u, v], r, deep);
            for i in 0..6 {
                let a = TAU * f64::from(i) / 6. + 0.4;
                let y = -5. - 4.4 * f64::from(i);
                self.s.lamp([u + a.cos() * (r - 0.1), y, v + a.sin() * (r - 0.1)], [-a.cos(), 0., -a.sin()], 0.9, glow);
            }
            self.look([u, 3.], [u, -5., v + 3.], 72., 1.);
        }
        if !matches!(self.mood, Mood::Glow | Mood::Dark) {
            self.above([w / 2 - 3, d / 2 - 3, w / 2 + 3, d / 2 + 3]);
        }
    }

    /// Stalls along one wall, all of them under water by a hand.
    pub(super) fn showers(&mut self) {
        let (w, d, floor) = (self.w, self.d, self.floor);
        self.shell();
        let side =
            if self.gaps.iter().filter(|g| g.side == 1).count() > self.gaps.iter().filter(|g| g.side == 3).count() {
                3
            } else {
                1
            };
        for v in 1..=(d - 1) / 7 {
            let v = v * 7;
            if self.clear(side, v - 1, v + 2) && v < d - 2 {
                let [a, b] = self.at_wall(side, [v, v + 1], [0, 6], [floor - 1, 12]);
                self.s.fill(a, b);
            }
        }
        for v in Self::lanes(d) {
            self.above([w / 2 - 2, v - 4, w / 2 + 2, v + 4]);
        }
        // from where one walks, along the stalls
        let [w, d] = [w, d].map(f64::from);
        let [from, to] = if side == 1 { [3., 7.] } else { [w - 3., w - 7.] };
        let [near, far] = if self.chance.yes(0.5) { [2., d] } else { [d - 2., 0.] };
        self.look([from, near], [to, 4., far], 64., 0.35);
    }

    /// They lead up to nothing but a window.
    pub(super) fn stairs(&mut self) {
        let (w, d) = (self.w, self.d);
        let high = ((d - 12) / 2).min(14);
        self.tall = 1 + high + 15;
        // the ceiling goes up with them
        self.s.carve([0, 1, 0], [w, 16, 8]);
        for i in 0..high {
            self.s.carve([0, 1, 6 + i * 2], [w, 17 + i, 8 + i * 2]);
        }
        self.s.carve([0, 1, 6 + high * 2], [w, self.tall, d]);
        let end = self.s.stairs([0, w], 6, [1, 1 + high], [1, 2]);
        self.s.fill([0, 0, end], [w, 1 + high, d]);
        let glow = self.pane();
        self.window(2, [2, w - 2], [high + 3, high + 13], glow);
        let u = f64::from(w) / 2.;
        self.look([u, 1.5], [u, f64::from(high) + 4., f64::from(d)], 66., 0.7);
    }

    /// A round pool with a light above it.
    pub(super) fn ring(&mut self) {
        let (w, d, tall) = (self.w, self.d, self.tall);
        self.shell();
        let [u, v] = self.mid();
        let r = f64::from(w.min(d)) / 2. - 7.;
        let deep = self.chance.whole(6, 14);
        self.round_pool([u, v], r, deep);
        match self.mood {
            Mood::Sun => self.s.oculus([u, v], r * 0.62, [tall, tall + 7], 2., SKY),
            Mood::Day => self.s.oculus([u, v], r * 0.7, [tall, tall + 3], 2., DAY),
            Mood::Dull => self.s.oculus([u, v], r * 0.7, [tall, tall + 3], 2., DULL),
            Mood::Bright => self.s.oculus([u, v], r * 0.5, [tall, tall + 2], 2., self.electric),
            _ => {}
        }
        let glow = self.wet_lamp;
        if matches!(self.mood, Mood::Glow | Mood::Dim | Mood::Dark) || self.chance.yes(0.3) {
            let count = if r > 12. { 6 } else { 4 };
            for i in 0..count {
                let a = TAU * (f64::from(i) + 0.5) / f64::from(count);
                let at = [u + a.cos() * (r - 0.1), -f64::from((deep - 2).min(5)), v + a.sin() * (r - 0.1)];
                self.s.lamp(at, [-a.cos(), 0., -a.sin()], 0.9, glow);
            }
        }
        if w.min(d) >= 44 {
            for (a, b) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                self.post([u + a * (f64::from(w) / 2. - 7.), v + b * (f64::from(d) / 2. - 7.)], 2., [0, tall]);
            }
        }
        self.view(-1., 66., 1.);
    }

    /// Niches all around, each of them an arch like those one comes through.
    pub(super) fn alcoves(&mut self) {
        let (w, d, floor) = (self.w, self.d, self.floor);
        self.shell();
        let thick = THICK;
        self.rim = f64::from(thick);
        let tall = self.tall;
        let paint = self.s.paint;
        for (a, b) in [([0, 0], [w, thick]), ([0, d - thick], [w, d]), ([0, 0], [thick, d]), ([w - thick, 0], [w, d])] {
            self.s.fill([a[0], floor - 1, a[1]], [b[0], tall, b[1]]);
        }
        let mut niches = Vec::new();
        for side in 0..4 {
            let long = self.long(side);
            // where nothing opens in a wall they can stand between the lanes, and so there is room for one in small rooms, too
            let whole = self.clear(side, 0, long);
            let places: Vec<_> = if whole { Self::piers(long).collect() } else { Self::lanes(long).collect() };
            for lane in places {
                let door = !self.clear(side, lane - 2, lane + 2);
                let window = |g: &Gap| g.side == side && g.form == Form::Window && (g.at[0]..g.at[1]).contains(&lane);
                let window = self.gaps.iter().any(window);
                let corner = corner(lane, long);
                if corner && !door {
                    continue;
                }
                // seen from the middle of the wall, with `v` going into it
                let mut s = match side {
                    0 => self.s.from(lane, thick),
                    1 => self.s.from(w - thick, lane),
                    2 => self.s.from(lane, d - thick),
                    _ => self.s.from(thick, lane),
                };
                let mut s = s.turned([2, 1, 0, 3][side]);
                if door && corner {
                    // two of these may cross here, and what is round does not go through each other. It shows all of an arch
                    s.carve([-6, floor, 0], [6, 16, thick]);
                } else if window {
                    s.carve([-5, floor, 0], [5, 15, thick]);
                } else if door {
                    s.arch([-5, 5], [floor, 10], [0, thick], [Some(paint), None]);
                } else {
                    let end = thick - 1;
                    s.arch([-4, 4], [floor, 8], [0, end], [Some(paint), None]);
                    s.fill([-4, floor - 1, 2], [4, floor.max(0) + 3, end]);
                    s.lamp([0., 9.5, f64::from(end) - 0.05], [0., 0., -1.], 0.55, LAMP_WARM);
                    niches.push((side, f64::from(lane)));
                }
            }
        }
        let pool = [10, 10, w - 10, d - 10];
        if w.min(d) >= 28 && floor > 0 {
            self.pool(pool, 6);
            self.lamps(pool, 6, None);
        }
        self.above([w / 2 - 5, d / 2 - 5, w / 2 + 5, d / 2 + 5]);
        // at one of them from the other side of the room, rather at one opposite to where one comes in
        let [w, d] = [w, d].map(f64::from);
        let place = |side: usize, along: f64, off: f64| match side {
            0 => [along, off],
            1 => [w - off, along],
            2 => [along, d - off],
            _ => [off, along],
        };
        match niches.into_iter().min_by_key(|n| [3, 1, 0, 1][n.0]) {
            Some((side, lane)) => {
                let aside = if self.chance.yes(0.5) { 6. } else { -6. };
                let [u, v] = place(side, lane, self.rim);
                let eye = place((side + 2) % 4, lane + aside, self.rim + 2.);
                self.look(eye, [u, 5., v], 62., 0.9);
            }
            None => self.view(3., 66., 0.6),
        }
    }
}

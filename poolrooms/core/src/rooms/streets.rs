//! What leads from one place to the next: streets, twelve tiles wide, and canals.

use super::*;

impl Plot<'_> {
    pub(super) fn street(&mut self) {
        let style = self.style;
        let (w, d, tall) = (self.w, self.d, self.tall);
        let lanes: Vec<i32> = Self::lanes(d).collect();
        match style {
            Style::Plain | Style::Rill => {
                self.shell();
                if style == Style::Rill {
                    self.s.carve([5, -1, 0], [7, 1, d]);
                }
                for (i, &v) in lanes.iter().enumerate() {
                    if self.mood == Mood::Bright || i % 2 == 0 {
                        self.above([3, v - 4, w - 3, v + 4]);
                    }
                }
            }
            Style::Ribs => {
                self.shell();
                let spring = tall - 8;
                for v in Self::piers(d) {
                    self.s.fill([0, 1, v - 2], [w, tall, v + 2]);
                    self.s.arch([1, w - 1], [1, spring], [v - 2, v + 2], [Some(self.s.paint), Some(self.s.paint)]);
                }
                for &v in &lanes {
                    self.above([3, v - 3, w - 3, v + 3]);
                }
            }
            Style::Vault => {
                self.s.carve([0, 1, 0], [w, VAULT, d]);
                self.s.vault([0, w], VAULT, [0, d], Role::Ceiling);
                self.cove(VAULT - 1, d);
            }
            Style::Tunnel => {
                // it is round only where nobody comes in from the side, and never at its ends
                let round =
                    |v: i32| v > LANE && v < d - LANE && self.clear(1, v - 6, v + 6) && self.clear(3, v - 6, v + 6);
                let round: Vec<bool> = lanes.iter().map(|&v| round(v)).collect();
                for (i, &v) in lanes.iter().enumerate() {
                    if !round[i] {
                        let [a, b] = [v - 8, v + 8].map(|v| v.clamp(0, d));
                        self.s.carve([0, WADE, a], [w, 14, b]);
                        self.tall = 14;
                        if self.mood != Mood::Glow {
                            self.above([3, v - 3, w - 3, v + 3]);
                        }
                    } else {
                        self.s.tunnel(6., 5., 6.6, WADE, [v - 8, v + 8]);
                    }
                    let side = if i % 2 == 1 { 1 } else { 3 };
                    if self.mood == Mood::Glow && self.clear(side, v - 2, v + 2) {
                        let (u, way) = match (side, round[i]) {
                            (1, true) => (11.35, [-1., 0., 0.]),
                            (1, _) => (f64::from(w), [-1., 0., 0.]),
                            (_, true) => (0.65, [1., 0., 0.]),
                            _ => (0., [1., 0., 0.]),
                        };
                        self.s.lamp([u, -1., f64::from(v)], way, 0.6, self.wet_lamp);
                    } else if round[i] && self.mood == Mood::Dim && i % 2 == 0 {
                        self.s.lamp([6., 11.4, f64::from(v)], [0., -1., 0.], 0.5, LAMP_WARM);
                    }
                }
            }
        }
        let floor = if style == Style::Tunnel { f64::from(WADE) } else { 1. };
        if d > 60 {
            let eye = [6., floor + EYE - if style == Style::Tunnel { 1.5 } else { 0. }, 3.];
            self.s.spot(eye, [6., floor + 7., f64::from(d)], 62., 0.5);
        }
    }
    /// A narrow light along both walls, just below where a vault begins.
    fn cove(&mut self, y: i32, d: i32) {
        let glow = match self.mood {
            Mood::Sun | Mood::Day => DAY,
            Mood::Dull => DULL,
            Mood::Bright => self.electric,
            Mood::Dim => STRIP,
            _ => return,
        };
        let w = self.w;
        for (a, b, side) in [(-1, 0, 3), (w, w + 1, 1)] {
            let mut v = 1;
            while v < d - 1 {
                if self.clear(side, v, v + 1) {
                    self.s.light([a, y, v], [b, y + 1, v + 1], glow);
                }
                v += 1;
            }
        }
    }

    /// Water between two walkways, under a vault or a long skylight.
    pub(super) fn canal(&mut self) {
        let (w, d) = (self.w, self.d);
        let vaulted = self.style == Style::Vault;
        let (side, deep) = (7, 9);
        if vaulted {
            self.s.carve([0, 1, 0], [w, VAULT, d]);
            self.s.vault([0, w], VAULT, [0, d], Role::Ceiling);
            self.cove(VAULT - 1, d);
        } else {
            self.shell();
        }
        // it goes on through the ends where the canal does, and otherwise keeps away from them
        let water = |g: &Gap| g.form == Form::Water;
        let ends = [0, 2].map(|s| self.gaps.iter().any(|g| g.side == s && water(g)));
        let (v0, v1) = (if ends[0] { 0 } else { side }, if ends[1] { d } else { d - side });
        self.pool([side, v0, w - side, v1], deep);
        let turns: Vec<Gap> = self.gaps.iter().filter(|g| g.side % 2 == 1 && water(g)).copied().collect();
        for g in &turns {
            let mid = (g.at[0] + g.at[1]) / 2;
            let half = w / 2 - side;
            let [a, b] = self.at_wall(g.side, [mid - half, mid + half], [0, w / 2], [-deep, 1]);
            self.s.carve(a, b);
        }
        if !vaulted {
            for v in Self::lanes(d) {
                self.above([10, v - 6, w - 10, v + 6]);
            }
        }
        // a bridge where the canal is long enough
        if d >= 60 && turns.is_empty() {
            let lanes: Vec<i32> = Self::lanes(d).collect();
            let v = lanes[lanes.len() / 2];
            self.s.fill([side - 1, 0, v - 3], [w - side + 1, 2, v + 3]);
            self.s.fill([side + 1, 2, v - 3], [w - side - 1, 3, v + 3]);
            self.s.carve([side + 2, 0, v - 3], [w - side - 2, 2, v + 3]);
        }
        let glow = self.wet_lamp;
        if matches!(self.mood, Mood::Glow | Mood::Dim) || self.street.yes(0.4) {
            for (i, v) in Self::lanes(d).enumerate() {
                let far = i % 2 == 1;
                let (u, way) = if far { (w - side, [-1., 0., 0.]) } else { (side, [1., 0., 0.]) };
                let open = turns.iter().any(|g| (g.side == 1) == far && g.at[0] - 2 < v && v < g.at[1] + 2);
                if !open && v > v0 + 2 && v < v1 - 2 {
                    self.s.lamp([f64::from(u), -4., f64::from(v)], way, 0.9, glow);
                }
            }
        }
        let [_, m] = self.mid();
        if d >= 44 {
            self.look([3.5, 2.], [17., 2., m + 14.], 62., 1.);
            self.look([f64::from(w) - 3.5, f64::from(d) - 2.], [11., 1., m - 10.], 62., 0.9);
        }
    }
}

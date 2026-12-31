//! Where slides from the level above come down, and where others lead on.

use super::*;
use crate::site::BORE;
use crate::track::{ending_at, Track};

/// How high the middle of a slide's end is above the water, and that of its beginning above the floor.
const OUT: f64 = 7.2;
const IN: f64 = 5.;
/// How far the block with the mouth of a slide stands out from the wall, half of how wide it is, and how much floor there is at
/// least in front of it.
const BLOCK: i32 = 12;
const HALF: i32 = 8;
const FRONT: i32 = 10;
/// How far one can look into it.
const SEEN: i32 = 14;

const PLASTICS: [u8; 5] = [YELLOW, CORAL, SKY_BLUE, AQUA, WHITE];

/// How a slide gets down.
#[derive(Clone, Copy)]
enum Winds {
    /// Round and round, so many times: to the right or, if less than 0, to the left.
    Around(f64),
    /// To one side and back again, by so much.
    Aside(f64),
}

impl Plot<'_> {
    /// A slide from the back wall. `end`: where it lets go of somebody, who comes out of it towards the front; it is farther from the
    /// wall if there is not enough room for its bends. `top`: how high it begins, if it does not get too steep for that. `r`: how
    /// narrow its bends are.
    fn slide(&mut self, end: [i32; 2], top: i32, r: f64, winds: Winds, colour: u8) {
        let [u, v] = end.map(f64::from);
        // in the wall it ends: behind that there are other rooms
        let wall = f64::from(self.d) + 2.;
        // from its end up
        let bends = |v: f64, steep: f64| {
            let mut way = Track::new([u, OUT, v], PI, 0.12);
            way.on(5, 0., steep);
            let bend = |by: f64| (0..400).find(|&n| Track::radius(n, by) >= r).unwrap_or(40);
            match winds {
                Winds::Around(times) => way.on(bend(TAU * times), TAU * times, steep),
                Winds::Aside(by) => way.on(bend(by), by, steep).on(bend(by), -by, steep),
            };
            way
        };
        // and level through the wall
        let level = 6.;
        let v = v.min(wall - level - bends(0., 0.).end().at[2]);
        let up = |steep: f64| {
            let mut way = bends(v, steep);
            let left = wall - way.end().at[2];
            way.on(left.round() as i32, 0., steep * 0.4);
            way
        };
        let way = ending_at(f64::from(top), [0.02, 0.7], up).back();
        // thin posts carry it, wherever nothing is in their way
        for i in (24..way.steps.len() - 12).step_by(32) {
            let at = way.steps[i].at;
            let free = way.steps.iter().skip(i + 8).all(|s| (s.at[0] - at[0]).hypot(s.at[2] - at[2]) > BORE + 2.);
            if free && at[2] < f64::from(self.d) - 3. {
                let high = (at[1] - BORE).floor() as i32;
                self.s.drum([at[0], at[2]], 0.55, [-14, high], [0, 8], 8, true, [WHITE, SMOOTH, 0, 0]);
                self.posts.push(([at[0], at[2]], 0.55));
            }
        }
        self.s.tube(&way, colour);
    }

    /// The mouth of a slide that leads down to the next level, in a block of tiles at a wall.
    fn mouth(&mut self, side: usize, at: i32, colour: u8) {
        let quarters = [2, 1, 0, 3][side];
        let on_wall = [[at, 0], [self.w, at], [at, self.d], [0, at]][side];
        let high = if self.tall < 20 { self.tall } else { 13 };
        let floor = self.floor;
        let accent = self.s.works.paints[self.s.paint as usize].accent;
        let mut s = self.s.from(on_wall[0], on_wall[1]);
        let mut s = s.turned(quarters);
        s.fill([-HALF - 2, -14, -BLOCK - FRONT], [HALF + 2, floor, 0]);
        s.fill([-HALF, floor - 2, -BLOCK], [HALF, high, 0]);
        s.cover([-HALF, high - 1, -BLOCK], [HALF, high, 0], skin(accent, SQUARE));
        let mut way = Track::new([0., f64::from(floor.max(0)) + IN, f64::from(-BLOCK) - 0.6], PI, 0.);
        // it never gets as low as the water, and soon it is around a corner
        let by = if self.chance.yes(0.5) { 0.3 } else { -0.3 };
        way.on(4, 0., 0.).on(SEEN - 4, by, -0.2);
        s.mouth(&way, colour);
        // a light inside shows that it leads somewhere
        let inside = way.at(8.);
        let up = crate::track::sides(inside.way)[1];
        s.lamp(add(inside.at, mul(up, BORE - 0.1)), mul(up, -1.), 0.65, LAMP);
        let [u, v] = [[at, BLOCK], [self.w - BLOCK, at], [at, self.d - BLOCK], [BLOCK, at]][side].map(f64::from);
        self.posts.push(([u, v], 9.));
    }

    /// A high hall where slides come down from the walls.
    pub(super) fn slides(&mut self) {
        let (w, d, tall) = (self.w, self.d, self.tall);
        self.shell();
        let pool = [11, 9, w - 11, d - 9];
        self.pool(pool, 14);
        for i in 0..5 {
            self.s.fill([11, -14, 9 + 2 * i], [w - 11, -1 - 2 * i, 11 + 2 * i]);
        }
        let [m, n] = self.mid();
        if self.mood == Mood::Bright {
            for u in Self::lanes(w) {
                self.above([u - 3, 14, u + 3, d - 14]);
            }
        } else {
            self.above([w / 2 - 14, 12, w / 2 + 14, 32]);
        }
        for side in [1, 3] {
            self.windows(side, [18, tall - 5], 5);
        }
        self.lamps(pool, 10);
        // side by side, as many as there is room for, with their ends in the middle of the hall
        let mut colours = PLASTICS;
        self.chance.shuffle(&mut colours);
        let (top, r) = (tall - 8, 11.5);
        let wide = (2. * r + BORE) as i32 + 4;
        let left = self.chance.yes(0.5);
        let one = |c: &mut Chance| if tall >= 42 && c.yes(0.5) { 2. } else { 1. };
        let (a, b) = (one(&mut self.chance), one(&mut self.chance));
        let v = d - 25;
        let room = w - 2 * wide;
        if room >= 12 {
            self.slide([wide, v], top, r, Winds::Around(a), colours[0]);
            self.slide([w - wide, v], top, r, Winds::Around(-b), colours[1]);
        }
        if room >= 26 {
            self.slide([w / 2, d - 20], top - 9, 12., Winds::Aside(0.5), colours[2]);
        } else if room < 12 {
            let at = |u: i32| if left { u } else { w - u };
            let side = if left { 1. } else { -1. };
            if w >= wide + 26 {
                self.slide([at(wide), v], top, r, Winds::Around(a * side), colours[0]);
                self.slide([at(wide + 15), d - 19], top - 8, 12., Winds::Aside(-0.45 * side), colours[1]);
            } else {
                self.slide([w / 2, d - 19], top - 8, 12., Winds::Aside(0.45 * side), colours[0]);
            }
        }
        let free = [3, 1, 0].into_iter().find_map(|s| Some((s, self.free_lane(s, HALF)?)));
        if let Some((side, at)) = free {
            self.mouth(side, at, colours[3]);
        }
        self.look([m - 14., 4.], [m + 3., 12., n + 14.], 66., 1.5);
        // from the corner that is farthest from the mouth
        let (u, to) = if free.is_some_and(|f| f.0 == 3) { (f64::from(w) - 5., m - 8.) } else { (5., m + 8.) };
        self.look([u, 6.], [to, 9., n + 10.], 66., 1.3);
    }

    /// Where a slide from above ends: over a deep pool.
    pub(super) fn landing(&mut self) {
        let (w, d, tall) = (self.w, self.d, self.tall);
        self.shell();
        let pool = [6, 5, w - 6, d - 5];
        self.pool(pool, 14);
        // the way out of it is at one side
        let right = self.chance.yes(0.5);
        for i in 0..4 {
            let (a, b) = if right { (w - 8 - i * 2, w - 6) } else { (6, 8 + i * 2) };
            self.s.fill([a, -14, 5], [b, -7 + 2 * i, d - 5]);
        }
        self.lamps(pool, 12);
        self.above([w / 2 - 8, 6, w / 2 + 8, d - 14]);
        let colour = self.chance.pick(&PLASTICS);
        // round and round where there is room for it, and straight where it is so short that one would hit the other side
        let (u, by) = if right { (w / 2 - 3, 1.) } else { (w / 2 + 3, -1.) };
        let (u, v, r, winds) = match (w, d) {
            (44.., 60..) => (u - 9 * by as i32, d - 26, 9., Winds::Around(by)),
            (_, 40..) => (u, d - 11, 8., Winds::Aside(0.5 * by)),
            _ => (u, d - 11, 8., Winds::Aside(0.)),
        };
        self.slide([u, v], tall - 7, r, winds, colour);
        let side = if right { 4. } else { f64::from(w) - 4. };
        self.look([side, 4.], [f64::from(u), 6., f64::from(d) * 0.8], 66., 1.2);
    }

    /// At the end of a blind way: a slide that leads on.
    pub(super) fn chute(&mut self) {
        let (w, d) = (self.w, self.d);
        self.shell();
        let at = self.free_lane(2, HALF).unwrap_or(w / 2);
        let colour = self.chance.pick(&PLASTICS);
        self.mouth(2, at, colour);
        let end = d - BLOCK;
        self.above([w / 2 - 4, 3, w / 2 + 4, end - 4]);
        if self.mood == Mood::Dark || self.mood == Mood::Glow {
            // water on both sides of the way to it, and light in that
            for (a, b) in [(2, at - 5), (at + 5, w - 2)] {
                if b - a >= 4 && self.clear(0, a, b) {
                    self.pool([a, 2, b, end], 8);
                    self.lamps([a, 2, b, end], 8);
                }
            }
        }
        let [u, _] = self.mid();
        self.look([u + 2., 3.], [f64::from(at), 5., f64::from(end)], 62., 1.2);
    }
}

#[cfg(test)]
mod tests {
    use crate::math::*;
    use crate::maze::{Level, Maze};
    use crate::site::{BORE, SHELL};
    use crate::track::sides;

    /// Not even through a wall: from the other side one would see them.
    #[test]
    fn slides_stay_in_their_rooms() {
        let maze = Maze::new(Level { seed: 7, deep: 1 });
        let mut all = 0;
        for i in 0..49 {
            let block = [i % 7 - 3, i / 7 - 3];
            for id in 0..maze.plan(block).rooms.len() {
                for slide in maze.sights((block, id)).slides {
                    all += 1;
                    for step in &slide.way.steps {
                        let [right, up] = sides(step.way);
                        for a in (0..16).map(|k| TAU / 16. * f64::from(k)) {
                            let off = add(mul(right, a.cos()), mul(up, a.sin()));
                            let [x, y, z] = add(step.at, mul(off, BORE + SHELL));
                            let Some(there) = maze.room_at([x, z]).filter(|t| *t != (block, id)) else { continue };
                            let room = &maze.plan(there.0).rooms[there.1];
                            let [x0, z0, x1, z1] = room.inside().map(f64::from);
                            let within = (x0..x1).contains(&x) && (z0..z1).contains(&z) && y < f64::from(room.tall);
                            assert!(!within, "one from {:?} {id} looks into {there:?} at {x} {y} {z}", block);
                        }
                    }
                }
            }
        }
        assert!(all > 60, "only {all}");
    }
}

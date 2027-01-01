//! Where slides from the level above come down, and where others lead on.

use super::*;
use crate::site::SHELL;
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
/// Half of how wide a slide is with all that is around it.
const WIDE: f64 = 5.5;
/// Whoever walks on the deck passes below what is higher than this.
const HEAD: f64 = 13.6;

/// Whether the block with a mouth can stand there, with its middle `at` a lane of a wall: it must not close an opening of that wall, nor
/// one around the corner. `sides`: how long the walls are.
pub fn fits(gaps: &[Gap], sides: [i32; 2], side: usize, at: i32) -> bool {
    let long = sides[side % 2];
    let deep = sides[1 - side % 2];
    // the walls at its lower and its higher end, and where on them this wall begins
    let [low, high] = if side.is_multiple_of(2) { [3, 1] } else { [0, 2] };
    let part = if side == 1 || side == 2 { [deep - BLOCK - 5, deep] } else { [0, BLOCK + 5] };
    clear(gaps, side, at - HALF, at + HALF)
        && (at - HALF > 5 || clear(gaps, low, part[0], part[1]))
        && (at + HALF < long - 5 || clear(gaps, high, part[0], part[1]))
}

/// How a slide gets down.
#[derive(Clone, Copy)]
enum Winds {
    /// Round and round, so many times: to the right or, if less than 0, to the left.
    Around(f64),
    /// To one side and back again, by so much.
    Aside(f64),
}

impl Plot<'_> {
    /// The lane nearest to the middle of a wall where the block with the mouth of a slide fits, and nothing of the slides that come
    /// down here is in its way or hangs in front of it.
    fn block_lane(&self, side: usize, slides: &[Track]) -> Option<i32> {
        let mid = self.long(side) / 2;
        let low: Vec<V3> =
            slides.iter().flat_map(|t| t.steps.iter().map(|s| s.at)).filter(|p| p[1] - WIDE < HEAD).collect();
        let free = |lane: i32| {
            let [a, b] =
                self.at_wall(side, [lane - HALF, lane + HALF], [0, BLOCK + FRONT], [0, 0]).map(|p| p.map(f64::from));
            let off = |p: &V3, i: usize| (a[i] - p[i]).max(p[i] - b[i]).max(0.);
            low.iter().all(|p| off(p, 0).hypot(off(p, 2)) > WIDE)
        };
        Self::lanes(self.long(side))
            .filter(|&l| fits(&self.gaps, [self.w, self.d], side, l) && free(l))
            .min_by_key(|l| (l - mid).abs())
    }

    /// The way of a slide from the back wall. `end`: where it lets go of somebody, who comes out of it towards the front; it is farther
    /// from the wall if there is not enough room for its bends. `top`: how high it begins, if it does not get too steep for that. `r`:
    /// how narrow its bends are.
    fn way(&self, end: [i32; 2], top: i32, r: f64, winds: Winds) -> Track {
        let [u, v] = end.map(f64::from);
        // in the wall it ends: behind that there are other rooms
        let wall = f64::from(self.d) + 2.;
        // from its end up
        let bends = |v: f64, steep: f64| {
            let mut way = Track::new([u, OUT, v], PI, 0.12);
            way.on(7, 0., steep);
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
        ending_at(f64::from(top), [0.02, 0.7], up).back()
    }
    /// How much a slide is in the way of the openings of this room: where it comes out of the wall, and for the first steps of whoever
    /// comes in. 0 if it is not.
    fn trouble(&self, way: &Track) -> f64 {
        let begin = way.steps[0].at;
        let need = BORE + SHELL + 2.;
        let mut sum = 0.;
        for g in &self.gaps {
            let [a, b] = g.at.map(f64::from);
            let top = if matches!(g.form, Form::Slot | Form::Water | Form::Open) { 26. } else { 15. };
            if g.side == 2 && begin[0] + WIDE > a && begin[0] - WIDE < b && begin[1] - WIDE < top {
                sum += 1.;
            }
            if !g.form.lets_through() {
                continue;
            }
            let mid = (a + b) / 2.;
            let walk = (-1..=4).map(|far| match (g.side, f64::from(far)) {
                (0, far) => [mid, far],
                (1, far) => [f64::from(self.w) - far, mid],
                (2, far) => [mid, f64::from(self.d) - far],
                (_, far) => [far, mid],
            });
            let low = way.steps.iter().map(|s| s.at).filter(|p| p[1] - BORE - SHELL < HEAD);
            let near =
                low.flat_map(|p| walk.clone().map(move |q| (p[0] - q[0]).hypot(p[2] - q[1]))).fold(need, f64::min);
            sum += 1. - near / need;
        }
        sum
    }
    /// Of several ways for a slide the one that suits best, and how badly: one that is not in the way, stays in the room, and does not
    /// come too near to `others`. Each comes with how much one would rather not have it, and what one likes most comes first.
    fn best(&self, ways: impl IntoIterator<Item = (f64, Track)>, others: &[Track]) -> (f64, Track) {
        let mut best: Option<(f64, Track)> = None;
        for (rather, way) in ways {
            if best.as_ref().is_some_and(|b| b.0 <= rather) {
                break;
            }
            let across = way.steps.iter().map(|s| s.at[0]);
            let out = across.map(|x| (WIDE - x).max(x + WIDE - f64::from(self.w)).max(0.)).fold(0., f64::max);
            let mut cost = rather + self.trouble(&way) * 30. + out * 10.;
            for other in others {
                // this takes long, and most do not need it
                if best.as_ref().is_some_and(|b| b.0 <= cost) {
                    break;
                }
                let some = |t: &Track| t.steps.iter().step_by(3).map(|s| s.at).collect::<Vec<_>>();
                let (a, b) = (some(&way), some(other));
                let near = a.iter().flat_map(|a| b.iter().map(|b| len(sub(*a, *b)))).fold(f64::MAX, f64::min);
                cost += (2. * WIDE + 1. - near).max(0.) * 10.;
            }
            if best.as_ref().is_none_or(|b| cost < b.0) {
                best = Some((cost, way));
            }
        }
        best.expect("there is at least one")
    }
    fn slide(&mut self, way: Track, colour: u8) {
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
        let eye = f64::from(self.floor) + EYE;
        let near = way.steps.iter().step_by(3).filter(|s| (s.at[1] - eye).abs() < BORE + 2.);
        self.tubes.extend(near.map(|s| [s.at[0], s.at[2]]));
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
        let (a, b) = ([-HALF - 2, -14, -BLOCK - FRONT], [HALF + 2, floor, 0]);
        s.fill(a, b);
        s.unlight(a, b);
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
        self.lamps(pool, 10, Some((0, 10)));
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
        // where they should end, how high they should begin, and how they get there
        let mut plans = vec![];
        if room >= 12 {
            plans.push(([wide, v], top, r, Winds::Around(a)));
            plans.push(([w - wide, v], top, r, Winds::Around(-b)));
        }
        if room >= 26 {
            plans.push(([w / 2, d - 20], top - 9, 12., Winds::Aside(0.5)));
        } else if room < 12 {
            let at = |u: i32| if left { u } else { w - u };
            let side = if left { 1. } else { -1. };
            if w >= wide + 26 {
                plans.push(([at(wide), v], top, r, Winds::Around(a * side)));
                plans.push(([at(wide + 15), d - 19], top - 8, 12., Winds::Aside(-0.45 * side)));
            } else {
                plans.push(([w / 2, d - 19], top - 8, 12., Winds::Aside(0.45 * side)));
            }
        }
        let mut ways: Vec<Track> = vec![];
        for ([u, v], top, r, winds) in plans {
            // a little to one side, or farther into the hall, if one of them would hang in front of a door
            let options = [0, 5, 10, 15].into_iter().flat_map(|far| {
                let way = self.way([u, v - far], top, r, winds);
                let aside = (0..19).map(|i| if i % 2 == 0 { i / 2 } else { -(i + 1) / 2 });
                aside.map(move |by: i32| (f64::from(by.abs() + 2 * far) * 0.1, way.aside(f64::from(by))))
            });
            let way = self.best(options, &ways).1;
            ways.push(way);
        }
        let free = [3, 1, 0].into_iter().find_map(|s| Some((s, self.block_lane(s, &ways)?)));
        for (way, colour) in ways.into_iter().zip(colours) {
            self.slide(way, colour);
        }
        if let Some((side, at)) = free {
            self.mouth(side, at, colours[3]);
        }
        self.look([m - 14., 4.], [m + 3., 12., n + 14.], 66., 1.5);
        // from the corner that is farthest from the mouth
        let (u, to) = if free.is_some_and(|f| f.0 == 3) { (f64::from(w) - 5., m - 8.) } else { (5., m + 8.) };
        self.look([u, 6.], [to, 9., n + 10.], 66., 1.3);
    }

    /// Finds a place for the slide of a landing: whether the way out of the water is to the right of it, and its own way. It must not
    /// come out of the wall where a door is.
    fn falls(&mut self) -> (bool, Track) {
        let (w, d, top) = (self.w, self.d, self.tall - 7);
        let first = self.chance.yes(0.5);
        let sides = [first, !first].map(|right| {
            let by = if right { 1. } else { -1. };
            // round and round where there is room for it, and straight where it is so short that one would hit the other side
            let mid = w / 2 - 3 * by as i32;
            let (u, v, r, winds) = match (w, d) {
                (44.., 60..) => (mid - 9 * by as i32, d - 26, 9., vec![Winds::Around(by), Winds::Aside(0.5 * by)]),
                (_, 40..) => (mid, 29, 8., vec![Winds::Aside(0.5 * by), Winds::Aside(-0.4 * by), Winds::Aside(0.)]),
                _ => (mid, d - 11, 8., vec![Winds::Aside(0.)]),
            };
            let rather = if right == first { 0. } else { 2. };
            let options = winds.into_iter().enumerate().flat_map(|(i, winds)| {
                let way = self.way([u, v], top, r, winds);
                // over the deep part of the pool
                let deep = if right { 10..=(w - 17).max(11) } else { 17.min(w - 11)..=w - 10 };
                let other = rather + 4. * i as f64;
                deep.map(move |to| (f64::from((to - u).abs()) + other, way.aside(f64::from(to - u))))
            });
            let mut options: Vec<_> = options.collect();
            options.sort_by(|a, b| a.0.total_cmp(&b.0));
            (right, self.best(options, &[]))
        });
        let [one, other] = sides;
        let (right, (_, way)) = if one.1 .0 <= other.1 .0 { one } else { other };
        (right, way)
    }

    /// Where a slide from above ends: over a deep pool.
    pub(super) fn landing(&mut self) {
        let (w, d) = (self.w, self.d);
        self.shell();
        let pool = [6, 5, w - 6, d - 5];
        self.pool(pool, 14);
        let (right, way) = self.falls();
        // the way out of it is at one side
        for i in 0..4 {
            let (a, b) = if right { (w - 8 - i * 2, w - 6) } else { (6, 8 + i * 2) };
            self.s.fill([a, -14, 5], [b, -1 - 2 * i, d - 5]);
        }
        self.lamps(pool, 12, Some((if right { 1 } else { 3 }, 8)));
        self.above([w / 2 - 8, 6, w / 2 + 8, d - 14]);
        let colour = self.chance.pick(&PLASTICS);
        let u = way.end().at[0];
        self.slide(way, colour);
        let side = if right { 4. } else { f64::from(w) - 4. };
        self.look([side, 4.], [u, 6., f64::from(d) * 0.8], 66., 1.2);
    }

    /// At the end of a blind way: a slide that leads on.
    pub(super) fn chute(&mut self) {
        let (w, d) = (self.w, self.d);
        self.shell();
        let at = self.block_lane(2, &[]).unwrap_or(w / 2);
        let colour = self.chance.pick(&PLASTICS);
        self.mouth(2, at, colour);
        let end = d - BLOCK;
        self.above([w / 2 - 4, 3, w / 2 + 4, end - 4]);
        if self.mood == Mood::Dark || self.mood == Mood::Glow {
            // water on both sides of the way to it, and light in that
            for (a, b) in [(2, at - 5), (at + 5, w - 2)] {
                if b - a >= 4 && self.clear(0, a, b) {
                    self.pool([a, 2, b, end], 8);
                    self.lamps([a, 2, b, end], 8, None);
                }
            }
        }
        let [u, _] = self.mid();
        self.look([u + 2., 3.], [f64::from(at), 5., f64::from(end)], 62., 1.2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::{Level, Maze};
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

    /// Neither the tube of a slide nor the block with its mouth is in the way of whoever comes in through a door.
    #[test]
    fn slides_keep_away_from_doors() {
        let (mut all, mut wrong) = (0, vec![]);
        for deep in 0..6 {
            let maze = Maze::new(Level { seed: 7, deep });
            for i in 0..25 {
                let block = [i % 5 - 2, i / 5 - 2];
                for id in 0..maze.plan(block).rooms.len() {
                    let slides = maze.sights((block, id)).slides;
                    if slides.is_empty() {
                        continue;
                    }
                    for exit in maze.exits((block, id)) {
                        // the way through the opening, and as far into the room as one needs to turn aside
                        let walk =
                            (-12..=2).map(|far| [0, 1].map(|i| exit.mid[i] + exit.out[i] * f64::from(far) * 0.5));
                        for slide in &slides {
                            all += 1;
                            let low = slide.way.steps.iter().filter(|s| s.at[1] - BORE - SHELL < HEAD);
                            let near = low
                                .flat_map(|s| {
                                    walk.clone().map(move |p| ((s.at[0] - p[0]).hypot(s.at[2] - p[1]), s.at, p))
                                })
                                .min_by(|a, b| a.0.total_cmp(&b.0));
                            if let Some((far, at, p)) = near.filter(|n| n.0 < BORE + SHELL + 1.) {
                                let room = &maze.plan(block).rooms[id];
                                wrong.push(format!(
                                    "level {deep}, {:?} {:?} at {p:.1?}: {far:.1} from {at:.1?}, leaves: {}",
                                    room.kind,
                                    room.inside(),
                                    slide.leaves
                                ));
                            }
                        }
                    }
                }
            }
        }
        println!("{} of {all}", wrong.len());
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}

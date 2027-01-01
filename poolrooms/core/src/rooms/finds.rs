//! What is to be found in a room: here and there a toy that floats on the water, and what stands beside a pool. Most rooms have
//! nothing of the kind, so that it is something to come across.

use super::*;
use crate::things::{Thing, What};

impl Plot<'_> {
    /// Leaves something on the water, if it is this room's turn.
    pub(super) fn finds(&mut self) {
        let size = |[u0, v0, u1, v1]: &[i32; 4]| (u1 - u0).min(v1 - v0);
        let Some(&water) = self.waters.iter().max_by_key(|w| size(w)) else { return };
        let wide = size(&water);
        let often = match self.kind {
            _ if wide < 9 => 0.,
            // pictures mostly show these
            Kind::Basin | Kind::Court | Kind::Arcades | Kind::Columns | Kind::Terraces | Kind::Slides => 0.14,
            Kind::Sunroom | Kind::Shallow | Kind::Canal | Kind::DarkPool | Kind::Cistern => 0.12,
            _ => 0.10,
        };
        let mut c = self.finds.clone();
        if !c.yes(often) {
            return;
        }
        if wide >= 24 && c.yes(0.1) {
            return self.flock(water, &mut c);
        }
        let fits = |least: i32, often: f64| if wide >= least { often } else { 0. };
        let toys = [
            (What::Duck, 3.),
            (What::Ball, 3.),
            (What::Ring, fits(12, 3.)),
            (What::Bed, fits(16, 2.)),
            (What::Noodle, fits(12, 1.5)),
        ];
        // some ducks are far too large, but not between lanes, and not in most small pools
        let large = match self.kind {
            Kind::Basin => 0.,
            Kind::Baths | Kind::Bridge | Kind::Canal | Kind::DarkPool => 0.6,
            _ => fits(18, 0.6),
        };
        let kind = c.weigh(&toys);
        let at = self.somewhere(water, 5, &mut c);
        self.float(kind, at, large, &mut c);
        // sometimes there were two of them
        if wide >= 14 && c.yes(0.25) {
            let toys = toys.map(|(what, often)| (what, if what == kind { 0. } else { often }));
            let near = [0, 1].map(|i| at[i] + c.between(-9., 9.));
            let kind = c.weigh(&toys);
            self.float(kind, near, large, &mut c);
        }
        self.look_at(at, 0.9 + 0.3 * c.unit());
    }
    /// A whole crowd of ducks. One in a thousand rooms has it.
    fn flock(&mut self, water: [i32; 4], c: &mut Chance) {
        let mid = self.somewhere(water, 9, c);
        for i in 0..c.whole(9, 22) {
            let (r, a) = (f64::from(i).sqrt() * 3.2, f64::from(i) * 2.4);
            let at = [mid[0] + r * a.sin(), mid[1] + r * a.cos()];
            let turn = c.between(0., TAU);
            let look = u8::from(c.yes(0.06));
            self.s.thing(Thing { at: [at[0], 0., at[1]], turn, kind: What::Duck, look, size: 1. });
        }
        self.look_at(mid, 1.5);
    }
    fn somewhere(&self, [u0, v0, u1, v1]: [i32; 4], rim: i32, c: &mut Chance) -> [f64; 2] {
        [[u0, u1], [v0, v1]].map(|[a, b]| {
            let rim = rim.min((b - a) / 2 - 1);
            c.between(f64::from(a + rim), f64::from(b - rim))
        })
    }
    /// `large`: how often a duck is the largest there is, where 4 of them are not.
    fn float(&mut self, kind: What, [u, v]: [f64; 2], large: f64, c: &mut Chance) {
        let size = match kind {
            What::Duck => c.weigh(&[(1., 3.), (1.5, 1.), (3.2, large)]),
            _ => 1.,
        };
        let (turn, look) = (c.between(0., TAU), c.whole(0, 9) as u8);
        self.s.thing(Thing { at: [u, 0., v], turn, kind, look, size });
    }
    /// A picture of something on the water, from where one can stand.
    fn look_at(&mut self, [u, v]: [f64; 2], worth: f64) {
        let [w, d] = [self.w, self.d].map(f64::from);
        let near = 3.2;
        let sides = [[u, near], [w - near, v], [u, d - near], [near, v]];
        let corners = [[near, near], [w - near, near], [w - near, d - near], [near, d - near]];
        let deep = |p: &[f64; 2]| {
            let [p, q] = p.map(|v| v as i32);
            self.waters.iter().any(|w| w[0] <= p && p < w[2] && w[1] <= q && q < w[3])
        };
        let off = |p: &[f64; 2]| ((p[0] - u).hypot(p[1] - v) - 17.).abs();
        let free = |p: &[f64; 2]| (self.floor < 0 || !deep(p)) && self.hidden(*p, [u, v]) < 100.;
        let all = sides.into_iter().chain(corners).filter(free);
        let Some(eye) = all.min_by(|a, b| off(a).total_cmp(&off(b))) else { return };
        let far = (eye[0] - u).hypot(eye[1] - v);
        let fov = clamp(2. * (8. / far).atan().to_degrees(), 34., 58.);
        self.look(eye, [u, 1., v], fov, worth);
    }

    // ---- what stands beside a pool ----

    /// A ladder into a pool. `side`: as for a [`Gap`], `along`: where along the wall it is, `edge`: how far away from it the edge
    /// of the pool.
    pub(super) fn ladder(&mut self, side: usize, along: i32, edge: i32) {
        let (a, e) = (f64::from(along), f64::from(edge));
        let [w, d] = [self.w, self.d].map(f64::from);
        let ([u, v], turn) = [([a, e], PI), ([w - e, a], -PI / 2.), ([a, d - e], 0.), ([e, a], PI / 2.)][side];
        // the floor may be under water
        self.s.thing(Thing { at: [u, f64::from(self.floor), v], turn, kind: What::Ladder, look: 0, size: 1. });
    }
    /// A lifebuoy on a wall, where nothing opens.
    pub(super) fn buoy(&mut self, side: usize) {
        let Some(at) = self.free_lane(side, 5) else { return };
        let a = f64::from(at);
        let [w, d] = [self.w, self.d].map(f64::from);
        let ([u, v], turn) = [([a, 0.], PI), ([w, a], -PI / 2.), ([a, d], 0.), ([0., a], PI / 2.)][side];
        self.s.thing(Thing { at: [u, 9.5, v], turn, kind: What::Buoy, look: 0, size: 1. });
    }
    /// A lounger beside a wall, in the lane nearest to the middle that nobody walks through. `from`: how far away from the wall.
    /// `other`: whether it looks the other way.
    pub(super) fn lounger(&mut self, side: usize, from: i32, other: bool) {
        let long = self.long(side);
        let place = |l: i32| self.at_wall(side, [l - 6, l + 6], [from - 2, from + 2], [3, 5]);
        // not in a corner, where a bench may be along the next wall
        let inner = lanes(long).filter(|l| (9..=long - 9).contains(l));
        let free = inner.filter(|l| self.clear(side, l - 9, l + 9) && self.beside(place(*l)));
        let Some(at) = free.min_by_key(|l| (l - long / 2).abs()) else { return };
        let [a, b] = place(at);
        self.s.block(a, b);
        let mid = [0, 2].map(|i| f64::from(a[i] + b[i]) / 2.);
        let turn = if side.is_multiple_of(2) { PI / 2. } else { 0. } + if other { PI } else { 0. };
        self.s.thing(Thing { at: [mid[0], 1., mid[1]], turn, kind: What::Lounger, look: 0, size: 1. });
    }
}

#[cfg(test)]
mod tests {
    use crate::math::*;
    use crate::maze::{Level, Maze};
    use crate::solid::stack;
    use crate::things::What;
    use crate::track::sides;
    use crate::walk::{testing::Land, Ground};
    use std::collections::BTreeMap;

    /// Lamps are in walls that are there, and nothing stands in front of them.
    #[test]
    fn lamps_shine_out_of_walls() {
        let mut all = 0;
        for level in [(3, 0), (7, 1), (7, 2)].map(|(seed, deep)| Level { seed, deep }) {
            let maze = Maze::new(level);
            for block in (0..36).map(|i| [i % 6, i / 6]) {
                let land = Land::new(&maze);
                for l in maze.survey(block).lamps {
                    all += 1;
                    let [right, up] = sides(l.up);
                    // around its rim, and so far in front of it: round walls are off by up to a tile here
                    let solid = |on: f64| {
                        let rim = (0..8).map(|k| f64::from(k) * TAU / 8.).map(move |a| {
                            let off = add(mul(right, a.cos()), mul(up, a.sin()));
                            add(add(l.at, mul(off, l.radius)), mul(l.up, on)).map(|p| p.floor() as i32)
                        });
                        rim.filter(|[x, y, z]| land.column(*x, *z) & stack(*y, y + 1) != 0).count()
                    };
                    assert!(solid(-1.5) == 8 && solid(1.5) == 0, "{level:?} {l:?}");
                }
            }
        }
        println!("{all} lamps");
        assert!(all > 1000, "{all}");
    }

    /// Ladders and loungers stand on a floor, with air above them, lifebuoys hang on a wall, and ropes lie on water from end to end.
    #[test]
    fn nothing_hangs_in_the_air() {
        let mut found: BTreeMap<String, usize> = BTreeMap::new();
        for level in [(3, 0), (7, 1), (7, 2)].map(|(seed, deep)| Level { seed, deep }) {
            let maze = Maze::new(level);
            let land = Land::new(&maze);
            for block in (0..36).map(|i| [i % 6, i / 6]) {
                for t in maze.survey(block).things.into_iter().filter(|t| t.kind.hull().is_empty()) {
                    *found.entry(format!("{:?}", t.kind)).or_default() += 1;
                    let (sin, cos) = t.turn.sin_cos();
                    // whether something is solid, and nothing: so far to the right, ahead, and between two heights above its place
                    let column = |side: f64, on: f64| {
                        let [x, z] = [t.at[0] + cos * side + sin * on, t.at[2] + sin * side - cos * on];
                        land.column(x.floor() as i32, z.floor() as i32)
                    };
                    let y = t.at[1].floor() as i32;
                    let free = |side: f64, on: f64, a: i32, b: i32| column(side, on) & stack(y + a, y + b) == 0;
                    let solid = |side: f64, on: f64, a: i32, b: i32| {
                        column(side, on) & stack(y + a, y + b) == stack(y + a, y + b)
                    };
                    let what = || format!("{level:?} {t:?}");
                    match t.kind {
                        What::Ladder => {
                            for side in [-1.6, 1.6] {
                                assert!(solid(side, -1.3, -1, 0) && free(side, -1.3, 0, 6), "feet of {}", what());
                                assert!(free(side, 1., -4, 6), "steps of {}", what());
                            }
                        }
                        What::Lounger => {
                            for (side, on) in [(-1.8, -4.8), (1.8, -4.8), (-1.8, 4.8), (1.8, 4.8)] {
                                assert!(solid(side, on, -1, 0), "feet of {}", what());
                                // in between nobody can walk, because of the lounger itself
                                assert!(free(side, on, 0, 2) && free(side, on, 4, 8), "{} is in a wall", what());
                            }
                        }
                        What::Buoy => {
                            for side in [-2.2, 2.2] {
                                assert!(solid(side, -0.5, -2, 3), "nothing behind {}", what());
                                assert!(free(side, 0.5, -2, 3), "something in front of {}", what());
                            }
                        }
                        What::Rope => {
                            let along = (0..t.size as i32).map(|i| f64::from(i) + 0.5);
                            assert!(along.into_iter().all(|on| free(0., on, -2, 2)), "{} leaves the water", what());
                            assert!(!free(0., -0.5, 0, 1) && !free(0., t.size + 0.5, 0, 1), "ends of {}", what());
                        }
                        _ => unreachable!(),
                    }
                }
            }
        }
        println!("{found:?}");
        assert!(found.len() == 4 && found.values().all(|n| *n > 10), "{found:?}");
    }

    /// They are something to come across: there is one now and then, but most rooms have none.
    #[test]
    fn finds_are_rare() {
        let mut rooms = 0;
        let mut found: BTreeMap<String, usize> = BTreeMap::new();
        let (mut with, mut crowds) = (0, 0);
        let blocks = 6;
        for (seed, i) in [(3, 0), (7, 1)].into_iter().flat_map(|(s, l)| (0..blocks * blocks).map(move |i| ((s, l), i)))
        {
            let maze = Maze::new(Level { seed: seed.0, deep: seed.1 });
            let block = [i % blocks, i / blocks];
            let plan = maze.plan(block);
            for (id, room) in plan.rooms.iter().enumerate() {
                rooms += 1;
                let things = maze.sights((block, id)).things;
                let floats = things.iter().filter(|t| !t.kind.hull().is_empty()).count();
                with += usize::from(floats > 0);
                crowds += usize::from(floats > 3);
                if floats > 0 {
                    println!("{block:?} {id} {:?} level {} {:?}", room.kind, seed.1, things[0].kind);
                }
                for t in things {
                    *found.entry(format!("{:?}", t.kind)).or_default() += 1;
                }
            }
        }
        println!("{rooms} rooms, toys in {with} of them, {crowds} crowds: {found:?}");
        let share = with as f64 / rooms as f64;
        assert!((0.02..0.08).contains(&share), "{share}");
        assert_eq!(found.len(), What::ALL.len(), "{found:?}");
    }
}

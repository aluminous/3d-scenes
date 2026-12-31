//! Builds the maze, chunk by chunk, from its plan.

use super::plan::{Door, Level, Plan, Room, N};
use crate::bake::Sun;
use crate::chance::Chance;
use crate::math::*;
use crate::near;
use crate::rooms::{doors, Gap, Plot};
use crate::site::{Spot, Works};
use crate::tiles::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// One level of the maze, as far as anybody has asked for it.
pub struct Maze {
    pub level: Level,
    plans: RefCell<HashMap<[i32; 2], Rc<Plan>>>,
    sun: Sun,
}
/// How many plans are kept.
const PLANS: usize = 64;

impl Maze {
    pub fn new(level: Level) -> Self {
        // it is always the same time of day, and another one on every level
        let mut c = Chance::at(level.seed, &[level.deep, 77]);
        let up = c.between(48., 66.).to_radians();
        let turn = c.between(0.12, 0.38) * PI + f64::from(c.whole(0, 3)) * PI / 2.;
        let sun = Sun { to: ahead(turn, up), light: [7.4, 6.6, 5.5] };
        Self { level, plans: RefCell::default(), sun }
    }

    pub fn plan(&self, block: [i32; 2]) -> Rc<Plan> {
        let mut plans = self.plans.borrow_mut();
        if plans.len() > PLANS {
            plans.clear();
        }
        plans.entry(block).or_insert_with(|| Rc::new(self.level.plan(block))).clone()
    }
    /// The room at a place, x and z in tiles.
    pub fn room_at(&self, at: [f64; 2]) -> Option<(Rc<Plan>, usize)> {
        let cell = at.map(|v| (v / f64::from(CELL)).floor() as i32);
        let plan = self.plan(cell.map(|n| n.div_euclid(N)));
        let id = plan.room_at(cell)?;
        Some((plan, id))
    }

    /// All openings of a room, and which of them leads to the street.
    fn gaps(plan: &Plan, id: usize) -> (Vec<Gap>, Option<usize>) {
        let room = &plan.rooms[id];
        let mut gaps = Vec::new();
        let mut main = None;
        for door in &plan.doors {
            let Some(end) = door.rooms.iter().position(|&r| r == Some(id)) else { continue };
            if door.form.lets_through() && door.rooms[1 - end] == Some(room.from) {
                main = main.or(Some(gaps.len()));
            }
            gaps.push(doors::gap(door, room, end == 0));
        }
        (gaps, main)
    }

    fn room(&self, works: &mut Works, plan: &Plan, id: usize) {
        let room = &plan.rooms[id];
        let (gaps, main) = Self::gaps(plan, id);
        let [x, z] = plan.block;
        let street = Chance::at(self.level.seed, &[self.level.deep, 50, x, z, room.street]);
        Plot::new(works, room, &gaps, main, street).build();
    }

    fn door(&self, works: &mut Works, plan: &Plan, door: &Door) {
        // the gates to the next blocks are built from there
        let Some(high) = door.rooms[1] else { return };
        let high = &plan.rooms[high];
        if let Some(low) = door.rooms[0] {
            return doors::open(works, door, [&plan.rooms[low], high]);
        }
        let mut cell = door.cell;
        cell[door.way] -= 1;
        let other = self.plan(cell.map(|n| n.div_euclid(N)));
        if let Some(low) = other.room_at(cell) {
            doors::open(works, door, [&other.rooms[low], high]);
        }
    }

    /// Good places for pictures in a block, the best first.
    pub fn spots(&self, block: [i32; 2]) -> Vec<Spot> {
        let plan = self.plan(block);
        // nothing is built for this: it is far away from everything
        let mut works = Works::survey();
        for id in 0..plan.rooms.len() {
            self.room(&mut works, &plan, id);
        }
        works.spots.sort_by(|a, b| b.worth.total_cmp(&a.worth));
        works.spots
    }
}

/// Whether a room, with the walls around it, touches a part of the maze.
fn touches(room: &Room, [x0, z0, x1, z1]: [i32; 4]) -> bool {
    let [a, b, c, d] = room.cells.map(|n| n * CELL);
    a - WALL < x1 && x0 < c + WALL && b - WALL < z1 && z0 < d + WALL
}

impl near::Maze for Maze {
    fn build(&self, at: [i32; 2]) -> Works {
        let [x, z] = at.map(|n| n * CHUNK);
        let mut works = Works::new([x, z]);
        let area = [x - 1, z - 1, x + CHUNK + 1, z + CHUNK + 1];
        let block = |v: i32| v.div_euclid(BLOCK);
        let (from, to) = ([area[0] - WALL, area[1] - WALL].map(block), [area[2] + WALL, area[3] + WALL].map(block));
        let plans: Vec<_> =
            (from[1]..=to[1]).flat_map(|z| (from[0]..=to[0]).map(move |x| [x, z])).map(|b| self.plan(b)).collect();
        for plan in &plans {
            for id in (0..plan.rooms.len()).filter(|&i| touches(&plan.rooms[i], area)) {
                self.room(&mut works, plan, id);
            }
        }
        for plan in &plans {
            for door in &plan.doors {
                let near = door.rooms.iter().flatten().any(|&r| touches(&plan.rooms[r], area));
                if near {
                    self.door(&mut works, plan, door);
                }
            }
        }
        works
    }
    fn sun(&self) -> Option<Sun> {
        Some(self.sun)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::faces::faces;
    use crate::mesh::mesh;
    use crate::near::Maze as _;

    /// `cargo test -p poolrooms crowds -- --ignored --nocapture` tells how full the chunks are.
    #[test]
    #[ignore]
    fn crowds() {
        for (side, spacing) in [(192, 1.), (96, 2.)] {
            let maze = Maze::new(Level { seed: 7, deep: 0 });
            let mut all = Vec::new();
            for i in 0..64 {
                let at = [i % 8, i / 8];
                let works = maze.build(at);
                let mut sheets = faces(&works.solid, &works.paints);
                sheets.extend(works.sheets);
                let m = mesh(works.solid.at, &sheets, &works.lamps, side, spacing);
                all.push((
                    sheets.len(),
                    m.corners.len(),
                    m.above.len() + m.under.len(),
                    m.samples.len(),
                    m.spacing,
                    at,
                ));
            }
            all.sort_by_key(|a| a.0);
            let sum = |f: fn(&(usize, usize, usize, usize, f64, [i32; 2])) -> usize| {
                all.iter().map(f).sum::<usize>() / all.len()
            };
            println!(
                "{side}: mean sheets {} corners {} indices {} samples {}",
                sum(|a| a.0),
                sum(|a| a.1),
                sum(|a| a.2),
                sum(|a| a.3)
            );
            for a in all.iter().rev().take(5) {
                println!("  {a:?}");
            }
            let coarse = all.iter().filter(|a| a.4 > spacing).count();
            println!("  {coarse} of {} are coarser than wanted", all.len());
        }
    }
}

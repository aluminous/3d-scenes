//! Builds the maze, chunk by chunk, from its plan.

use super::plan::{Door, Form, Level, Plan, Room, N};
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

/// A room of the maze: the block it is in, and its number there.
pub type Place = ([i32; 2], usize);

/// A way out of a room.
#[derive(Clone, Copy, Debug)]
pub struct Exit {
    pub to: Place,
    /// The middle of the opening, x and z, and which way it leads.
    pub mid: [f64; 2],
    pub out: [f64; 2],
    pub form: Form,
}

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
        let sun = Sun { to: ahead(turn, up), light: [5.4, 4.8, 3.95] };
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
    pub fn room_at(&self, at: [f64; 2]) -> Option<Place> {
        self.room_of(at.map(|v| (v / f64::from(CELL)).floor() as i32))
    }
    fn room_of(&self, cell: [i32; 2]) -> Option<Place> {
        let block = cell.map(|n| n.div_euclid(N));
        Some((block, self.plan(block).room_at(cell)?))
    }
    /// All ways out of a room that one can walk or swim.
    pub fn exits(&self, (block, id): Place) -> Vec<Exit> {
        let plan = self.plan(block);
        let mut exits = Vec::new();
        for door in plan.doors.iter().filter(|d| d.form.lets_through()) {
            let Some(end) = door.rooms.iter().position(|&r| r == Some(id)) else { continue };
            // the cell on the other side
            let mut cell = door.cell;
            cell[door.way] -= end as i32;
            let to = match door.rooms[1 - end] {
                Some(other) => Some((block, other)),
                None => self.room_of(cell),
            };
            let Some(to) = to else { continue };
            // wide openings have columns in them, and canals water: there is a way beside it
            let lanes: Vec<i32> = match door.form {
                Form::Water => vec![CELL - 10, CELL + 10],
                _ => (0..door.wide).map(|i| i * CELL + CELL / 2).collect(),
            };
            for lane in lanes {
                let mut mid = door.cell.map(|n| f64::from(n * CELL));
                mid[1 - door.way] += f64::from(lane);
                let mut out = [0.; 2];
                out[door.way] = 1. - 2. * end as f64;
                exits.push(Exit { to, mid, out, form: door.form });
            }
        }
        exits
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

    /// What there is to see in one room.
    pub fn sights(&self, (block, id): Place) -> Works {
        let mut works = Works::survey();
        self.room(&mut works, &self.plan(block), id);
        works
    }

    /// What there is to see in a whole block. Good places for pictures come first.
    pub fn survey(&self, block: [i32; 2]) -> Works {
        let plan = self.plan(block);
        let mut works = Works::survey();
        for id in 0..plan.rooms.len() {
            self.room(&mut works, &plan, id);
        }
        works.spots.sort_by(|a, b| b.worth.total_cmp(&a.worth));
        works
    }
    pub fn spots(&self, block: [i32; 2]) -> Vec<Spot> {
        self.survey(block).spots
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
    use crate::sheet::{Form, Sheet};
    use crate::site::TRIM;
    use crate::solid::stack;
    use crate::walk::{testing::Land, Ground as _};

    /// Whether a point is just behind something round, which one sees from inside.
    fn behind(sheet: &Sheet, p: V3) -> bool {
        let Form::Bent { at, x, y, v, radius, from, step, out: false } = sheet.form else { return false };
        let off = sub(p, at);
        let along = dot(off, v);
        let turn = ((dot(off, y).atan2(dot(off, x)) - from) / step).rem_euclid(TAU / step.abs());
        let beyond = (dot(off, off) - along * along).max(0.).sqrt() - radius;
        (0.0..sheet.size[1]).contains(&along) && turn < sheet.size[0] && (0.0..2.).contains(&beyond)
    }
    /// What is wrong with the rings of tiles around the round openings of a block, and how many there are.
    fn broken_rings(level: Level, block: [i32; 2]) -> (Vec<String>, usize) {
        let maze = Maze::new(level);
        let land = Land::new(&maze);
        let solid = |p: V3| {
            let [x, y, z] = p.map(|v| v.floor() as i32);
            land.column(x, z) & stack(y, y + 1) != 0
        };
        let side = BLOCK / CHUNK;
        let chunks = (0..side * side).map(|i| [block[0] * side + i % side, block[1] * side + i / side]);
        let sheets: Vec<Sheet> = chunks.flat_map(|at| maze.build(at).sheets).collect();
        let fault = |ring: &Sheet, up: V3| {
            let count = (ring.size[0] * 4.).ceil();
            (0..=count as i32).find_map(|i| {
                let p = ring.point(f64::from(i) / count * ring.size[0], 0.96).at;
                let front = add(p, mul(up, 0.3));
                let what = match () {
                    // what is round may go into the floor
                    _ if solid(front) && solid(add(front, [0., 1., 0.])) => "something stands in front of it",
                    _ if sheets.iter().any(|s| behind(s, add(p, mul(up, 0.04)))) => "it goes through a vault",
                    _ if !solid(add(p, mul(up, -0.3))) => "nothing is behind it",
                    _ => return None,
                };
                let room = maze.room_at([p[0] + up[0], p[2] + up[2]]).map(|(b, id)| maze.plan(b).rooms[id].kind);
                Some(format!("{what}: {level:?}, at {p:.1?}, seen along {up:.0?}, in {room:?}"))
            })
        };
        let rings: Vec<_> = sheets
            .iter()
            .filter_map(|s| match s.form {
                Form::Ring { up, row, .. } if row == TRIM => Some((s, up)),
                _ => None,
            })
            .collect();
        (rings.iter().filter_map(|(ring, up)| fault(ring, *up)).collect(), rings.len())
    }
    #[test]
    fn rings_of_tiles_are_whole() {
        let look = |n: i32| broken_rings(Level { seed: 7 + n as u64, deep: n % 5 }, [n % 7, n / 7]);
        let (mut faults, mut all) = (vec![], 0);
        std::thread::scope(|s| {
            let runs: Vec<_> = (0..48).map(|n| s.spawn(move || look(n))).collect();
            for run in runs {
                let (some, count) = run.join().unwrap();
                faults.extend(some);
                all += count;
            }
        });
        faults.iter().for_each(|f| println!("{f}"));
        assert!(all > 3000 && faults.is_empty(), "{} of {all} rings are not whole", faults.len());
    }
    /// `cargo test -p poolrooms crowds -- --ignored --nocapture` tells how full the chunks are.
    #[test]
    #[ignore]
    fn crowds() {
        for (side, spacing) in [(192, 1.), (128, 2.), (112, 2.)] {
            let maze = Maze::new(Level { seed: 7, deep: 0 });
            let mut all = Vec::new();
            for i in 0..64 {
                let at = [i % 8, i / 8];
                let works = maze.build(at);
                let mut sheets = faces(&works.solid, &works.paints);
                sheets.extend(works.sheets);
                let m = mesh(works.solid.at, &sheets, &works.lamps, side, spacing);
                let counts = [sheets.len(), m.corners.len(), m.above.len() + m.under.len(), m.samples.len()];
                all.push((counts, m.spacing, at));
            }
            all.sort_by_key(|a| a.0);
            let mean = [0, 1, 2, 3].map(|i| all.iter().map(|a| a.0[i]).sum::<usize>() / all.len());
            println!("{side}: mean sheets, corners, indices and samples {mean:?}");
            for a in all.iter().rev().take(5) {
                println!("  {a:?}");
            }
            let coarse = all.iter().filter(|a| a.1 > spacing).count();
            println!("  {coarse} of {} are coarser than wanted", all.len());
        }
    }
}

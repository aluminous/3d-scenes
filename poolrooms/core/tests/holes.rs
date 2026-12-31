//! Nobody may look through a wall. What is solid is known tile by tile, and what is drawn are sheets that cover it, some of them bent:
//! here rays fly through the air of many rooms, and each has to meet something drawn before it is well inside of something solid.

use poolrooms::chance::Chance;
use poolrooms::faces::faces;
use poolrooms::math::*;
use poolrooms::maze::{Level, Maze};
use poolrooms::mesh::mesh;
use poolrooms::near::Maze as _;
use poolrooms::site::{BORE, SHELL};
use poolrooms::solid::Solid;
use poolrooms::tiles::{BLOCK, CHUNK, HIGH, LOW};
use poolrooms::track::Track;
use std::collections::{BTreeMap, HashMap};

/// Triangles are sorted into boxes this many tiles wide, and into those that are no farther away than a ray goes between two looks.
const BOX: f64 = 4.;
const STEP: f64 = 0.5;

#[derive(Clone, Copy)]
struct Triangle {
    at: [V3; 3],
    up: V3,
}
/// One block of the maze, and all that is drawn of it.
struct Land {
    from: [i32; 2],
    solid: Vec<Solid>,
    drawn: HashMap<[i32; 3], Vec<Triangle>>,
    /// The ways of the slides that end here.
    tubes: Vec<Track>,
}
impl Land {
    fn new(maze: &Maze, block: [i32; 2]) -> Self {
        let from = block.map(|n| n * BLOCK);
        let side = BLOCK / CHUNK;
        let mut land = Self { from, solid: vec![], drawn: HashMap::new(), tubes: vec![] };
        for i in 0..side * side {
            let works = maze.build([from[0] / CHUNK + i % side, from[1] / CHUNK + i / side]);
            let mut sheets = faces(&works.solid, &works.paints);
            sheets.extend(works.sheets);
            let mesh = mesh(works.solid.at, &sheets, &works.lamps, 192, 1.);
            let corner = [f64::from(works.solid.at[0]), 0., f64::from(works.solid.at[1])];
            for three in mesh.above.chunks(3).chain(mesh.under.chunks(3)) {
                let corners = [0, 1, 2].map(|k| mesh.corners[three[k] as usize]);
                let at = corners.map(|c| {
                    let near: V3 = std::array::from_fn(|k| f64::from(c.at[k]) / 256.);
                    add(corner, near)
                });
                let up = std::array::from_fn(|k| corners.iter().map(|c| f64::from(c.up[k])).sum());
                land.add(Triangle { at, up });
            }
            land.solid.push(works.solid);
            land.tubes.extend(works.slides.into_iter().filter(|s| !s.leaves).map(|s| s.way));
        }
        land
    }
    fn add(&mut self, t: Triangle) {
        let end = |f: fn(f64, f64) -> f64, more: f64| -> [i32; 3] {
            std::array::from_fn(|k| ((t.at.iter().map(|p| p[k]).reduce(f).unwrap() + more) / BOX).floor() as i32)
        };
        let (lo, hi) = (end(f64::min, -STEP), end(f64::max, STEP));
        for x in lo[0]..=hi[0] {
            for y in lo[1]..=hi[1] {
                for z in lo[2]..=hi[2] {
                    self.drawn.entry([x, y, z]).or_default().push(t);
                }
            }
        }
    }

    /// Whether all is known around here: half of the gates to the next blocks are built by those.
    fn knows(&self, [x, z]: [i32; 2]) -> bool {
        let inside = |v: i32, from: i32| (from + 8..from + BLOCK - 8).contains(&v);
        inside(x, self.from[0]) && inside(z, self.from[1])
    }
    fn column(&self, x: i32, z: i32) -> u128 {
        let [i, j] = [x - self.from[0], z - self.from[1]].map(|v| v / CHUNK);
        self.solid[(j * (BLOCK / CHUNK) + i) as usize].column(x, z)
    }
    /// Whether a tile and all around it are solid, or none of them is.
    fn all(&self, [x, y, z]: [i32; 3], solid: bool) -> bool {
        let bits = 7_u128.checked_shl((y - 1 - LOW) as u32).unwrap_or(0);
        (0..9).all(|i| self.column(x + i % 3 - 1, z + i / 3 - 1) & bits == if solid { bits } else { 0 })
    }
    /// Whether nobody can be there, although it is not solid: in the wall of a slide.
    fn hidden(&self, at: V3) -> bool {
        self.tubes.iter().any(|t| t.steps.iter().any(|s| len(sub(s.at, at)) < BORE + SHELL + 0.2))
    }
    /// How far a ray gets until it is well inside of something solid. None if it leaves the block before.
    fn ends(&self, from: V3, way: V3) -> Option<f64> {
        (0..).map(|i| f64::from(i) * 0.25).find_map(|far| {
            let [x, y, z] = add(from, mul(way, far)).map(|v| v.floor() as i32);
            if !self.knows([x, z]) || !(LOW + 1..HIGH - 1).contains(&y) {
                return Some(None);
            }
            self.all([x, y, z], true).then_some(Some(far))
        })?
    }
    /// Whether a ray meets the front of something drawn before it is so far.
    fn meets(&self, from: V3, way: V3, far: f64) -> bool {
        let mut last = None;
        (0..=(far / STEP).ceil() as i32).any(|i| {
            let at = add(from, mul(way, f64::from(i) * STEP)).map(|v| (v / BOX).floor() as i32);
            if last.replace(at) == Some(at) {
                return false;
            }
            self.drawn.get(&at).is_some_and(|all| all.iter().any(|t| t.meets(from, way, far)))
        })
    }
}
impl Triangle {
    fn meets(&self, from: V3, way: V3, far: f64) -> bool {
        if dot(self.up, way) >= 0. {
            return false;
        }
        let [a, b, c] = self.at;
        let (u, v) = (sub(b, a), sub(c, a));
        let p = cross(way, v);
        let size = dot(u, p);
        if size.abs() < 1e-12 {
            return false;
        }
        let t = sub(from, a);
        let s = dot(t, p) / size;
        let q = cross(t, u);
        let r = dot(way, q) / size;
        let long = dot(v, q) / size;
        s >= -1e-6 && r >= -1e-6 && s + r <= 1. + 1e-6 && (0. ..far).contains(&long)
    }
}

/// `RAYS` and `BLOCKS` ask for more than what a quick look takes: how many rays in each block, and how many of those.
#[test]
fn nobody_looks_through_a_wall() {
    let asked = |name: &str, usual: i32| std::env::var(name).map_or(usual, |v| v.parse().expect("a number"));
    let (rays, blocks) = (asked("RAYS", 60_000), asked("BLOCKS", 6));
    let mut chance = Chance::at(5, &[]);
    let (mut all, mut holes) = (0, BTreeMap::<String, Vec<String>>::new());
    for deep in 0..blocks {
        let maze = Maze::new(Level { seed: 7, deep });
        let block = [deep * 3 - 4, 2 - deep];
        let land = Land::new(&maze, block);
        for _ in 0..rays {
            let [x, z] = land.from.map(|v| v + chance.whole(8, BLOCK - 9));
            let air = !land.column(x, z);
            if air == 0 {
                continue;
            }
            // any of the tiles of air
            let mut left = air;
            for _ in 0..chance.whole(0, air.count_ones() as i32 - 1) {
                left &= left - 1;
            }
            let at = [x, LOW + left.trailing_zeros() as i32, z];
            let from = at.map(|n| f64::from(n) + 0.5);
            if !land.all(at, false) || land.hidden(from) {
                continue;
            }
            let up: f64 = chance.between(-1., 1.);
            let (sin, cos) = chance.between(0., TAU).sin_cos();
            let flat = (1. - up * up).sqrt();
            let way = [flat * sin, up, flat * cos];
            let Some(far) = land.ends(from, way) else { continue };
            all += 1;
            if !land.meets(from, way, far) {
                let room = maze.room_at([from[0], from[2]]).map(|(b, id)| {
                    let room = &maze.plan(b).rooms[id];
                    format!("{:?} {:?} {:?}", room.kind, room.style, room.mood)
                });
                let end = add(from, mul(way, far));
                let told = format!("level {deep}: {from:.1?} to {end:.4?}, {far:.1} away");
                holes.entry(room.unwrap_or("between rooms".into())).or_default().push(told);
            }
        }
    }
    let count: usize = holes.values().map(Vec::len).sum();
    println!("{count} of {all} rays see through something");
    for (room, some) in &holes {
        println!("{room}: {}", some.len());
        some.iter().take(4).for_each(|s| println!("    {s}"));
    }
    assert!(all > rays * blocks / 6 && count == 0);
}

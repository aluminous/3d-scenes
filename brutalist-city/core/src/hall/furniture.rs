//! What stands in a hall: planters, trees in boxes, chairs and tables, and the people who sit there.

use super::{EDGE, FLOOR, Hall, LEVEL, PARAPET, WALL};
use crate::builder::{Builder, M};
use crate::city::shapes::{SIDES, level, paneled, rim, trough};
use crate::kinds::{Kind, Plant};
use crate::math::{PI, Rng};
use crate::people::{leaner, sitter};
use std::f64::consts::FRAC_PI_2;

/// Plants are turned by up to this much.
const TURN: f64 = 6.3;

/// A bed of poured concrete, full to the brim. `half` is half its size across the hall and along it. `tree` stands in
/// the middle.
pub fn planter(b: &mut Builder, rng: &mut Rng, [x, y, z]: [f64; 3], half: [f64; 2], plants: i32, tree: Option<Kind>) {
    const RIM: f64 = 0.12;
    const SOIL: f64 = 0.42;
    const TOP: f64 = 0.5;
    let [w, d] = half;
    let (outer_x, outer_z) = ([x - w, x + w], [z - d, z + d]);
    b.block([x - w, y, z - d], [x + w, y + TOP, z + d], M::Cast, rng.unit(), paneled(SIDES, 9., 9.));
    let [front, back, left, right] = rim(outer_x, outer_z, RIM);
    for [x, z] in [back, front, left, right] {
        level(b, x, y + TOP + 0.01, z, M::Cast, 0.5);
    }
    let (inner_x, inner_z) = ([x - w + RIM, x + w - RIM], [z - d + RIM, z + d - RIM]);
    level(b, inner_x, y + SOIL, inner_z, M::Soil, 0.5);
    trough(b, inner_x, [y + SOIL, y + TOP], inner_z, M::Cast, 0.5);

    for _ in 0..plants {
        let kind = if rng.chance(0.5) { Plant::Bush.any(rng.unit()) } else { Kind::Fern };
        let at = [x + rng.range(-w + 0.4, w - 0.4), y + SOIL, z + rng.range(-d + 0.3, d - 0.3)];
        b.prop(kind, at, rng.unit() * TURN, rng.range(0.7, 1.15), rng.unit(), 1.);
    }
    if let Some(kind) = tree {
        b.prop(kind, [x, y + SOIL, z], rng.unit() * TURN, rng.range(0.9, 1.1), rng.unit(), 1.);
    }
}

pub fn furniture(b: &mut Builder, rng: &mut Rng, hall: &Hall) {
    let mut room = Room { b, rng, hall };
    for side in [1., -1.] {
        room.entrance(side);
        room.lounge(side);
        room.sofas(side);
        room.cafe_table(side * 10.2, 60.);
        room.cafe_table(side * 10.2, 76.);
        room.potted([side * 4.9, 66.], (Kind::Box, 1.1), (Kind::Ball, 1.2), 0.);
        room.potted([side * 4.9, 82.], (Kind::Box, 1.1), (Kind::Ficus, 1.), 0.);
        room.potted([side * 4.9, 98.], (Kind::Box, 1.1), (Kind::Ball, 1.2), 0.);
        room.planter([side * 4.6, 121.], [1.1, 2.2], 10, Some(Kind::Ficus));
        room.planter([side * 11.05, 11.5], [1.4, 1.4], 7, Some(Kind::Palm));
        for story in 0..3 {
            for k in 0..7 {
                room.gallery(side, story, 6. + f64::from(k) * 17.5);
            }
        }
    }
    room.along_the_middle();
}

/// The hall while it is being furnished. What belongs to its other half is left out here.
struct Room<'a> {
    b: &'a mut Builder,
    rng: &'a mut Rng,
    hall: &'a Hall,
}

impl Room<'_> {
    fn prop(&mut self, kind: Kind, [o, y, z]: [f64; 3], yaw: f64, size: f64, seed: f64) {
        if self.hall.holds(z) {
            self.hall.stand(self.b, [o, y, z], 0.);
            self.b.prop(kind, [0.; 3], yaw, size, seed, 1.);
            self.b.pop();
        }
    }

    /// The same with a seed of its own.
    fn put(&mut self, kind: Kind, at: [f64; 3], yaw: f64, size: f64) {
        let seed = self.rng.unit();
        self.prop(kind, at, yaw, size, seed);
    }

    fn planter(&mut self, [o, z]: [f64; 2], half: [f64; 2], plants: i32, tree: Option<Kind>) {
        if self.hall.holds(z) {
            self.hall.stand(self.b, [o, FLOOR, z], 0.);
            planter(self.b, self.rng, [0.; 3], half, plants, tree);
            self.b.pop();
        }
    }

    /// A plant in a box or in a pot, each with its size.
    fn potted(&mut self, [o, z]: [f64; 2], pot: (Kind, f64), plant: (Kind, f64), turn: f64) {
        self.put(pot.0, [o, FLOOR, z], 0., pot.1);
        self.put(plant.0, [o, FLOOR + 0.5, z], turn, plant.1);
    }

    fn sitter(&mut self, [o, y, z]: [f64; 3], yaw: f64, table: bool) {
        if self.hall.holds(z) {
            self.hall.stand(self.b, [o, y, z], 0.);
            sitter(self.b, self.rng, [0.; 3], yaw, table);
            self.b.pop();
        }
    }

    fn leaner(&mut self, [o, y, z]: [f64; 3], yaw: f64) {
        if self.hall.holds(z) {
            self.hall.stand(self.b, [o, y, z], 0.);
            leaner(self.b, self.rng, [0.; 3], yaw);
            self.b.pop();
        }
    }

    /// A chair on the ground floor, taken or not.
    fn chair(&mut self, [o, z]: [f64; 2], yaw: f64) {
        let seed = self.rng.pick(&[0.05, 0.06, 0.11, 0.7]);
        self.prop(Kind::Shell, [o, FLOOR, z], yaw, 1., seed);
        if self.rng.chance(0.45) {
            self.sitter([o, FLOOR, z], yaw, false);
        }
    }

    /// Planters and trees on both sides of the way in.
    fn entrance(&mut self, side: f64) {
        self.planter([side * 2.7, 13.5], [1.25, 1.5], 9, Some(Kind::Ficus));
        self.planter([side * 2.7, 21.5], [1.25, 1.9], 11, None);
        self.potted([side * 4.9, 17.6], (Kind::Box, 1.), (Kind::Ball, 1.15), 0.);
        self.potted([side * 4.7, 25.4], (Kind::Box, 1.), (Kind::Ball, 1.), 1.);
    }

    /// Chairs between the planters, and a few more around a table.
    fn lounge(&mut self, side: f64) {
        self.chair([side * 3.2, 24.6], PI * 0.75 * -side);
        self.chair([side * 3.5, 9.4], inward(side));
        self.put(Kind::Fern, [side * 5., FLOOR, 7.], 0., 1.5);
        self.put(Kind::Table, [side * 9.9, FLOOR, 30.], 0., 1.);
        self.put(Kind::Board, [side * 9.4, FLOOR, 34.], 0.4, 1.);
        for z in [27., 32.] {
            self.chair([side * 10.1, z], inward(side));
        }
    }

    fn sofas(&mut self, side: f64) {
        self.put(Kind::Sofa, [side * 10.9, FLOOR, 52.], inward(side), 1.);
        self.put(Kind::SlabTable, [side * 9.5, FLOOR, 52.], FRAC_PI_2, 0.8);
        self.potted([side * 10.9, 48.6], (Kind::Pot, 1.), (Kind::Palm, 1.2), 0.);
        self.put(Kind::Sofa, [side * 10.9, FLOOR, 92.], inward(side), 1.);
        self.put(Kind::Round, [side * 9.5, FLOOR, 92.], 0., 1.);
    }

    fn cafe_table(&mut self, o: f64, z: f64) {
        self.put(Kind::Round, [o, FLOOR, z], 0., 1.);
        for turn in [0., 2.1, 4.2_f64] {
            let around = |r: f64| [o + turn.sin() * r, FLOOR, z + turn.cos() * r];
            self.put(Kind::Chair, around(0.72), turn + PI, 1.);
            if self.rng.chance(0.5) {
                self.sitter(around(0.74), turn + PI, true);
            }
        }
    }

    /// What there is upstairs near `z`: something that hangs over the parapet, a pot, somebody who leans there, a sofa.
    fn gallery(&mut self, side: f64, story: usize, z: f64) {
        let (edge, y) = (EDGE[story], LEVEL[story]);
        let z = z + self.rng.range(-3., 3.) + story as f64 * 5.;
        if self.rng.chance(0.55) {
            let size = self.rng.range(0.9, 1.3);
            self.put(Kind::Trail, [side * (edge + 0.05), y + PARAPET, z], inward(side), size);
        }
        if self.rng.chance(0.5) {
            self.pot_upstairs(side, story, z + 2.4);
        }
        if self.rng.chance(0.62) {
            let yaw = inward(side) + self.rng.range(-0.2, 0.2);
            self.leaner([side * (edge + 0.62), y, z + 5.5], yaw);
        }
        if self.rng.chance(0.3) {
            self.put(Kind::Sofa, [side * (WALL - 0.9), y, z + 8.], inward(side), 1.);
            if self.rng.chance(0.6) {
                self.sitter([side * (WALL - 0.95), y, z + 8.], inward(side), false);
            }
        }
    }

    /// With a palm or two bushes in it.
    fn pot_upstairs(&mut self, side: f64, story: usize, z: f64) {
        let (o, y) = (EDGE[story] + 0.85, LEVEL[story]);
        self.put(Kind::Pot, [side * o, y, z], 0., 0.9);
        if self.rng.chance(0.6) {
            let size = self.rng.range(1.1, 1.4);
            self.put(Kind::Palm, [side * o, y + 0.48, z], 0., size);
            return;
        }
        for (dz, size) in [(-0.28, 1.15), (0.3, 1.35)] {
            let kind = Plant::Bush.any(self.rng.unit());
            let (yaw, seed) = (self.rng.unit() * TURN, self.rng.unit() * 0.7);
            self.prop(kind, [side * (o - 0.05), y + 0.42, z + dz], yaw, size, seed);
        }
    }

    fn along_the_middle(&mut self) {
        self.put(Kind::SlabTable, [1.1, FLOOR, 7.2], 0., 1.);
        self.chair([0., 56.], 0.5);
        self.chair([0., 72.], -0.4);
        self.chair([0., 88.], 2.8);
        self.put(Kind::Board, [-5.6, FLOOR, 3.2], 0., 1.);
        self.put(Kind::Board, [5.1, FLOOR, 95.], 0.3, 1.);
    }
}

/// Which way somebody faces on that side of the hall who looks towards the middle.
fn inward(side: f64) -> f64 {
    -side * FRAC_PI_2
}

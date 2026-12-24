//! Trees, and what stands between them: benches, bicycles, people who talk, beds of flowers, bus shelters.

use super::shelter::shelter;
use super::{BAYS, Street};
use crate::builder::{BLOCK, Block, Builder, M, flag};
use crate::city::crossings;
use crate::city::planting::{TURN, bed, plant};
use crate::city::shapes::{SIDES, STANDING, only};
use crate::kinds::{Kind, Plant};
use crate::math::{PI, Rng, hash, round, v3};
use crate::path::{Crossing, District, L, Place, bridged, place, walkway};
use crate::people::{sitter, stander};
use std::f64::consts::FRAC_PI_2;

/// What a tree stands in.
#[derive(Clone, Copy, PartialEq)]
enum Foot {
    /// The ground, with a curb round it.
    Pit,
    /// A square planter.
    Square,
    /// A long planter with a seat along it.
    Long,
}

/// The trees along one side of a chunk.
struct Row {
    kind: Plant,
    foot: Foot,
    /// How far from the center line they stand, and how much further out their planters do.
    o: f64,
    more: f64,
    /// Whether there is only room for narrow beds, and none for trees.
    narrow: bool,
}

fn species(district: District) -> [Plant; 3] {
    use Plant::{Birch, Cherry, Column, Pine, Plane};
    match district {
        District::Housing => [Plane, Birch, Plane],
        District::Ministry => [Column, Plane, Column],
        District::Monolith => [Pine, Birch, Plane],
        District::Water => [Plane, Birch, Cherry],
        District::Garden => [Cherry, Plane, Cherry],
    }
}

/// How large they are, at least and at most.
fn sizes(kind: Plant) -> [f64; 2] {
    match kind {
        Plant::Plane => [0.62, 0.82],
        Plant::Birch => [0.68, 0.92],
        Plant::Column => [0.66, 0.86],
        Plant::Pine => [0.6, 0.8],
        _ => [0.8, 1.05],
    }
}

impl Street<'_> {
    pub fn trees(&self, b: &mut Builder, rng: &mut Rng, side: f64) {
        let row = self.row(side);
        let stop = self.bus_bay(side);
        let ribs = self.crossing == Some(Crossing::Ribs);
        for k in 0..BAYS {
            let mut z = self.bay(k) + rng.range(-0.8, 0.8);
            if ribs && self.past_middle(z).abs() < 30. {
                z = self.site.z0 + L / 2. + round(self.past_middle(z) / crossings::RIBS) * crossings::RIBS;
            }
            let odd = k % 2 == 1;
            if !self.clear_of_legs(z, 1.5) || (odd && self.on_zebra(z, 0.)) || self.people_turn_off(k, z) {
                continue;
            }
            let size = self.size(rng, row.kind);
            if let Some((_, stop)) = stop.filter(|&(bay, _)| bay == k) {
                self.bus_stop(b, rng, side, stop);
                continue;
            }
            self.stand(b, side * (row.o + if odd { 0. } else { row.more }), z);
            if !odd && self.clear_of_legs(z, 4.) {
                tree(b, rng, &row, size);
            } else {
                between_trees(b, rng, row.narrow);
            }
            b.pop();
        }
    }

    fn row(&self, side: f64) -> Row {
        let i = self.site.i;
        let below_walkway = walkway(i) == side;
        // a walkway overhead or a row of ribs leaves little room
        let tight = below_walkway || self.crossing == Some(Crossing::Ribs);
        let kind = if tight {
            Plant::Column
        } else if self.low() {
            Plant::Cherry
        } else {
            species(self.district)[(hash(i >> 1, 51) * 3.) as usize]
        };
        let which = (i + i32::from(side > 0.)) % 3;
        let foot = match which {
            0 => Foot::Pit,
            1 => Foot::Square,
            2 if tight => Foot::Square,
            _ => Foot::Long,
        };
        let o = match self.place {
            Place::Canal if below_walkway => 16.4,
            Place::Canal if tight => 15.9,
            Place::Canal => 16.2,
            _ if tight => 13.25,
            _ => 14.4,
        };
        let cherry = kind == Plant::Cherry;
        Row {
            kind,
            foot,
            o: if cherry { o + 0.4 } else { o },
            more: if which == 2 && !tight && !cherry { 0.25 } else { 0. },
            narrow: below_walkway && self.place == Place::Canal,
        }
    }

    /// Whether the trees have to stay low, because of a bridge overhead.
    fn low(&self) -> bool {
        self.crossing == Some(Crossing::Sky)
    }

    fn size(&self, rng: &mut Rng, kind: Plant) -> f64 {
        let [least, most] = sizes(kind);
        let low = if self.low() { 0.82 } else { 1. };
        let canal = if self.place == Place::Canal { 0.9 } else { 1. };
        rng.range(least, most) * low * canal
    }

    /// Where people turn off to the quay or to a footbridge.
    fn people_turn_off(&self, k: i32, z: f64) -> bool {
        let i = self.site.i;
        let next = match k {
            0 => Some(i - 1),
            7 => Some(i + 1),
            _ => None,
        };
        let to_the_quay = self.place != Place::Canal && next.is_some_and(|next| place(next) == Place::Canal);
        to_the_quay || (bridged(i) && self.past_middle(z).abs() < 7.)
    }

    fn bus_stop(&self, b: &mut Builder, rng: &mut Rng, side: f64, z: f64) {
        self.stand(b, side * 14., z);
        shelter(b, rng);
        b.pop();
        self.stand(b, side * 8.72, z - side * 3.3);
        b.prop(Kind::BusFlag, [0.; 3], 0., 1., rng.unit(), 1.);
        b.pop();
    }
}

fn tree(b: &mut Builder, rng: &mut Rng, row: &Row, size: f64) {
    use Plant::{Bush, Fern, Flowers, Grass};
    if row.narrow {
        bed(b, rng, [-0.55, 0.55], [0., 0.45], [-3., 3.], &[Flowers, Fern, Grass, Flowers], 1.2);
        return;
    }
    match row.foot {
        Foot::Pit => {
            let soil = Block { top: Some(M::Soil), ..only(STANDING) };
            b.flags = flag::GRILLE;
            b.block([-0.9, 0., -0.9], [0.9, 0.035, 0.9], M::Cast, rng.unit(), soil);
            b.flags = 0;
            plant(b, rng, row.kind, [0.; 3], size);
        }
        Foot::Square => {
            bed(b, rng, [-1.2, 1.2], [0., 0.55], [-1.2, 1.2], &[Bush, Flowers, Fern], 1.);
            plant(b, rng, row.kind, [0., 0.42, 0.], size);
        }
        Foot::Long => {
            bed(b, rng, [-1.1, 1.1], [0., 0.6], [-3., 3.], &[Bush, Grass, Flowers, Bush], 0.85);
            plant(b, rng, row.kind, [0., 0.45, 0.], size);
            seat(b, rng);
        }
    }
}

/// A plank along the planter, with people on it.
fn seat(b: &mut Builder, rng: &mut Rng) {
    b.block([1.1, 0.4, -2.4], [1.62, 0.47, 2.4], M::Wood, rng.unit(), BLOCK);
    for z in [-2., 2.] {
        b.block([1.12, 0., z - 0.1], [1.5, 0.4, z + 0.1], M::Cast, rng.unit(), only(SIDES));
    }
    for z in [-1.7, -0.2, 1.4] {
        if rng.chance(0.4) {
            sitter(b, rng, [1.36, 0., z], FRAC_PI_2, false);
        }
    }
}

/// A bench, a rack for bicycles, a few people, a bed, or nothing. `narrow` says that there is only room for a narrow
/// one.
fn between_trees(b: &mut Builder, rng: &mut Rng, narrow: bool) {
    use Plant::{Bush, Flowers, Grass};
    let what = rng.unit();
    if what < 0.26 {
        bench(b, rng);
    } else if what < 0.44 && !narrow {
        bicycles(b, rng);
    } else if what < 0.62 {
        talkers(b, rng);
    } else if what < 0.8 {
        let half = if narrow { 0.55 } else { 0.8 };
        bed(b, rng, [-half, half], [0., 0.5], [-2.4, 2.4], &[Flowers, Bush, Grass, Flowers], 1.2);
    }
}

fn bench(b: &mut Builder, rng: &mut Rng) {
    b.prop(Kind::Bench, [0.; 3], FRAC_PI_2, 1., rng.unit(), 1.);
    for z in [-0.6, 0.4] {
        if rng.chance(0.5) {
            sitter(b, rng, [0., 0., z], FRAC_PI_2, false);
        }
    }
    b.prop(Kind::Bin, [0., 0., 1.9], 0., 1., rng.unit(), 1.);
}

fn bicycles(b: &mut Builder, rng: &mut Rng) {
    let stands = rng.int(3, 6);
    for k in 0..stands {
        let z = (f64::from(k) - f64::from(stands) / 2.) * 0.75;
        b.stick(v3(-0.1, 0., z), v3(-0.1, 0.75, z), 0.03, 0.03, M::Metal, 4);
        if rng.chance(0.8) {
            b.prop(Kind::Bike, [0.05, 0., z + 0.16], FRAC_PI_2 + rng.range(-0.1, 0.1), 1., rng.unit(), 1.);
        }
    }
}

/// Two or three people who face each other.
fn talkers(b: &mut Builder, rng: &mut Rng) {
    let first = rng.unit() * TURN;
    let people = rng.int(2, 3);
    for k in 0..people {
        let turn = first + f64::from(k) * TURN / f64::from(people);
        stander(b, rng, [turn.sin() * 0.55, 0., turn.cos() * 0.55], turn + PI, None);
    }
}

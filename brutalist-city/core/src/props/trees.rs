//! Trees. A crown is a cluster of puffs on branches; each puff is a shell of cards with leaves on them that take their light
//! from its round shape.

use super::finish::*;
use super::leaves::{self, CARD, Card, Leaf};
use crate::kit::{Detail, Finish, Kit};
use crate::math::{Rng, Vec3, lerp, round, sat, smooth, unit, v3};

/// A sort of tree. Meters.
#[derive(Clone, Copy, Debug)]
pub struct Species {
    height: f64,
    /// Where the trunk reaches the crown.
    bole: f64,
    /// Half the width and half the height of the crown.
    crown: [f64; 2],
    puffs: usize,
    /// Radius of a puff.
    puff: f64,
    /// Width of a card, and how many of them there are close by.
    card: f64,
    cards: f64,
    leaf: Leaf,
    /// Radius of the trunk.
    trunk: f64,
    bark: Finish,
    /// How much the leaves hang, 0 to 1.
    hang: f64,
    /// Height of a puff as a share of its width.
    flat: f64,
    /// Clipped to a ball: one dense puff.
    clipped: bool,
}

pub const PLANE: Species = Species {
    height: 12.4,
    bole: 3.7,
    crown: [4.3, 4.2],
    puffs: 19,
    puff: 1.75,
    card: 1.12,
    cards: 900.,
    leaf: Leaf::Plane,
    trunk: 0.23,
    bark: PLANE_BARK,
    hang: 0.3,
    flat: 1.,
    clipped: false,
};

pub const BIRCH: Species = Species {
    height: 10.6,
    bole: 2.3,
    crown: [2.0, 4.2],
    puffs: 19,
    puff: 0.98,
    card: 0.74,
    cards: 640.,
    leaf: Leaf::Birch,
    trunk: 0.12,
    bark: BIRCH_BARK,
    hang: 0.7,
    ..PLANE
};

pub const PINE: Species = Species {
    height: 14.2,
    bole: 8.4,
    crown: [3.7, 2.3],
    puffs: 14,
    puff: 1.35,
    card: 0.92,
    cards: 640.,
    leaf: Leaf::Pine,
    trunk: 0.2,
    bark: PINE_BARK,
    flat: 0.55,
    ..PLANE
};

pub const CHERRY: Species = Species {
    height: 5.6,
    bole: 1.6,
    crown: [2.5, 1.9],
    puffs: 13,
    puff: 1.05,
    card: 0.74,
    cards: 560.,
    leaf: Leaf::Cherry,
    trunk: 0.12,
    bark: PLAIN_BARK,
    ..PLANE
};

/// Tall and slim.
pub const COLUMN: Species = Species {
    height: 12.2,
    bole: 1.1,
    crown: [1.25, 5.5],
    puffs: 20,
    puff: 0.95,
    card: 0.74,
    cards: 640.,
    leaf: Leaf::Birch,
    trunk: 0.14,
    ..PLANE
};

/// For indoors.
pub const FICUS: Species = Species {
    height: 3.5,
    bole: 1.25,
    crown: [0.95, 1.05],
    puffs: 10,
    puff: 0.5,
    card: 0.46,
    cards: 300.,
    leaf: Leaf::Plane,
    trunk: 0.035,
    bark: PLAIN_BARK,
    ..PLANE
};

pub const BALL: Species = Species {
    height: 2.35,
    bole: 1.1,
    crown: [0.66, 0.66],
    puffs: 1,
    puff: 0.66,
    card: 0.30,
    cards: 420.,
    leaf: Leaf::Birch,
    trunk: 0.04,
    bark: PLAIN_BARK,
    clipped: true,
    ..PLANE
};

#[derive(Clone, Copy, Debug)]
struct Puff {
    at: Vec3,
    radius: f64,
}

/// One tree of its sort.
struct Tree<'a> {
    of: &'a Species,
    detail: Detail,
    /// Middle of the crown.
    middle: Vec3,
    /// How far the trunk leans to the side and ahead, for each meter up.
    lean: [f64; 2],
    puffs: Vec<Puff>,
}

/// Models a tree. Each seed gives another one of the same sort.
pub fn tree(kit: &mut Kit, species: &Species, seed: i32, detail: Detail) {
    let rng = &mut Rng::new(seed);
    let tree = Tree::grow(species, rng, detail);
    tree.trunk(kit);
    if detail != Detail::Coarse && !species.clipped {
        tree.branches(kit);
    }
    tree.leaves(kit, rng);
}

impl<'a> Tree<'a> {
    fn grow(of: &'a Species, rng: &mut Rng, detail: Detail) -> Self {
        let [wide, high] = of.crown;
        let mut aside = || rng.range(-0.2, 0.2) * wide * 0.5;
        let middle = v3(aside(), of.height - high, aside());
        let lean = [rng.range(-0.03, 0.03), rng.range(-0.03, 0.03)];
        let puffs = if of.clipped {
            vec![Puff { at: middle, radius: of.puff }]
        } else {
            (0..of.puffs).map(|i| puff(of, middle, i, rng)).collect()
        };
        Self { of, detail, middle, lean, puffs }
    }

    /// The trunk at the height `y`, with its radius.
    fn wood(&self, y: f64, radius: f64) -> [f64; 4] {
        [self.lean[0] * y, y, self.lean[1] * y, radius]
    }

    /// How far up the trunk goes.
    fn top(&self) -> f64 {
        if self.of.clipped { self.middle.y } else { self.middle.y + self.of.crown[1] * 0.35 }
    }

    fn trunk(&self, kit: &mut Kit) {
        let Species { trunk, bole, bark, .. } = *self.of;
        let top = self.top();
        let foot = [self.lean[0] * -0.1, -0.15, 0., trunk * 1.75];
        let (fork, tip) = (self.wood(bole, trunk * 0.86), self.wood(top, trunk * 0.16));
        if self.detail == Detail::Coarse {
            return kit.pipe(&[foot, fork, tip], 4, bark);
        }
        let points = [
            foot,
            self.wood(0.22, trunk * 1.22),
            self.wood(bole * 0.5, trunk * 0.98),
            fork,
            self.wood(lerp(bole, top, 0.5), trunk * 0.55),
            tip,
        ];
        kit.pipe(&points, if self.detail == Detail::Fine { 9 } else { 6 }, bark);
    }

    /// One branch from the trunk to each puff, further off only to every other.
    fn branches(&self, kit: &mut Kit) {
        let Species { height, bole, crown: [_, high], trunk, bark, .. } = *self.of;
        let (every, sides) = if self.detail == Detail::Fine { (1, 5) } else { (2, 3) };
        for puff in self.puffs.iter().step_by(every) {
            let end = puff.at;
            let share = sat((end.y - (self.middle.y - high)) / (2. * high));
            let y = (end.y - 0.15).min(lerp(bole * 0.92, self.top(), share * 0.8));
            let radius = trunk * lerp(0.46, 0.20, y / height);
            let start = self.wood(y, radius);
            let bend = [lerp(start[0], end.x, 0.45), lerp(y, end.y, 0.32), lerp(start[2], end.z, 0.45), radius * 0.62];
            let sway = [(end.y / height).powi(2); 4];
            kit.pipe(&[start, bend, [end.x, end.y, end.z, radius * 0.18]], sides, Finish { sway, ..bark });
        }
    }

    fn leaves(&self, kit: &mut Kit, rng: &mut Rng) {
        let share = self.detail.of([1., 0.30, 0.085]);
        let cards = round(self.of.cards * share) as usize;
        for i in 0..cards {
            let card = self.card(&self.puffs[i % self.puffs.len()], rng);
            leaves::add(kit, rng, self.of.leaf, self.detail, card);
        }
    }

    /// A card with leaves somewhere on a puff.
    fn card(&self, puff: &Puff, rng: &mut Rng) -> Card {
        let Species { height, card, hang, flat, clipped, .. } = *self.of;
        let out = unit(self.in_crown(puff.at));
        let way = leaves::any_way(rng, -1.);
        let way = if clipped { way } else { unit(way + out * 0.6) };
        let r = puff.radius * if clipped { rng.range(0.86, 1.) } else { rng.range(0.35, 1.).sqrt() };
        let middle = puff.at + way * v3(1., flat, 1.) * r;
        let half = card * self.detail.of([1., 1.72, 3.0]) * rng.range(0.74, 1.2) * 0.5;

        let facing = unit(way + leaves::any_way(rng, -1.) * if clipped { 0.35 } else { 0.75 });
        let up = unit(way + leaves::any_way(rng, -1.) * 0.7 - Vec3::Y * hang);
        let up = unit(up - facing * up.dot(facing));
        let at = leaves::square(middle, up.cross(facing), up, half);
        Card {
            at,
            facing: at.map(|p| {
                let of_puff = (p - puff.at) / puff.radius * 0.6;
                let of_crown = out * if clipped { 0. } else { 0.5 };
                unit(of_puff + of_crown + Vec3::Y * 0.22)
            }),
            open: at.map(|p| self.openness(p, puff)),
            sway: at.map(|p| (0.12 + 0.8 * (p.y / height).powi(2)).min(1.)),
            size: half,
            ..CARD
        }
    }

    /// A place counted from the middle of the crown, 1 at its edge.
    fn in_crown(&self, p: Vec3) -> Vec3 {
        let [wide, high] = self.of.crown;
        (p - self.middle) / v3(wide, high, wide)
    }

    /// How open to the light a place is: more towards the edge of its puff and of the crown, and further up.
    fn openness(&self, p: Vec3, puff: &Puff) -> f64 {
        let in_puff = (p - puff.at).length() / puff.radius;
        let in_crown = self.in_crown(p);
        let outer = if self.of.clipped {
            0.5 + 0.5 * smooth(0.8, 1.1, in_puff)
        } else {
            0.20 + 0.55 * smooth(0.25, 1.0, in_crown.length()) + 0.28 * smooth(0.35, 1.1, in_puff)
        };
        sat(outer) * (0.78 + 0.22 * sat(in_crown.y * 0.5 + 0.5))
    }
}

/// Puff number `i` of a crown. They wind their way up round the middle.
fn puff(of: &Species, middle: Vec3, i: usize, rng: &mut Rng) -> Puff {
    let [wide, high] = of.crown;
    let y = lerp(-0.82, 0.95, (i as f64 + 0.5) / of.puffs as f64) + rng.range(-0.08, 0.08);
    let r = (1. - y * y).max(0.04).sqrt() * rng.range(0.62, 0.84);
    let (sin, cos) = (i as f64 * 2.39996 + rng.range(-0.4, 0.4)).sin_cos();
    let at = middle + v3(cos * r * wide, y * high * 0.80, sin * r * wide);
    let small_on_top = if y > 0.5 { 0.86 } else { 1. };
    Puff { at, radius: of.puff * rng.range(0.78, 1.18) * small_on_top }
}

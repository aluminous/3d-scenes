//! Broadleaf trees and old pines: crowns that grow towards the light.
mod foliage;
mod skeleton;
mod wood;

use super::{Limb, Part, Plant, Shown, Spray, add_stub, moss, shake};
use crate::maths::{hypot, pow, sin};
use crate::noise::{Rng, clamp01, smooth};
use crate::species::{Crown, Species};
use crate::vec3::V3;
use std::f64::consts::PI;

impl Crown {
    /// Half the width of the crown, as a share of its radius, from its base (0) to its top (1).
    fn width(self, t: f64) -> f64 {
        /// The upper part of a circle: 1 at its middle, 0 at a distance of 1.
        fn arc(from_middle: f64) -> f64 {
            (1.0 - from_middle * from_middle).max(0.0).sqrt()
        }
        match self {
            Crown::Oval => pow(sin(PI * pow(t, 0.8)), 0.75),
            Crown::Round => arc(2.0 * t - 1.0),
            Crown::Dome => (1.0 - t * t * 0.98).max(0.0).sqrt() * (0.5 + 0.5 * smooth(0.0, 0.3, t)),
            Crown::Column => pow(sin(PI * clamp01(t * 0.96 + 0.02)).max(0.0), 0.35),
            Crown::Vase if t < 0.72 => 0.28 + 0.72 * pow(t / 0.72, 0.85),
            Crown::Vase => arc((t - 0.72) / 0.28),
            Crown::Flat if t < 0.6 => 0.25 + 0.75 * pow(t / 0.6, 1.3),
            Crown::Flat => arc((t - 0.6) / 0.4),
            Crown::Crown => (0.45 + 0.55 * smooth(0.0, 0.4, t)) * (1.0 - pow(t, 2.6)).max(0.0).sqrt(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Growth {
    Stem,
    Branch,
    /// Long and thin, hanging straight down.
    Shoot,
}

/// A piece of wood between two joints, named after its far end.
struct Bone {
    at: V3,
    /// Number of the bone it grows from.
    parent: Option<usize>,
    growth: Growth,
    /// May new branches start here?
    sprouts: bool,
    /// The strongest of its children, which continues it.
    heir: Option<usize>,
    /// How many tips it feeds.
    tips: f32,
    /// Length of wood between it and the stem.
    run: f32,
    r: f32,
    /// The bone in which its branch leaves the stem.
    branch: usize,
    /// Joints between it and its farthest tip.
    depth: u16,
}

struct Tree<'a> {
    species: &'a Species,
    rand: &'a mut Rng,
    /// Parents come before their children.
    bones: Vec<Bone>,
    /// Height at which the crown begins.
    base: f64,
    /// Where its top stands beside the trunk.
    lean: [f64; 2],
    /// Middles of the clumps of leaves.
    clumps: Vec<V3>,
}

pub(super) fn grow(species: &Species, rand: &mut Rng) -> Plant {
    let lean = [rand.signed() * species.off, rand.signed() * species.off];
    let mut tree = Tree { species, rand, bones: Vec::new(), base: species.y0 * species.h, lean, clumps: Vec::new() };
    tree.raise_stems();
    tree.place_clumps();
    tree.grow_branches();
    tree.settle();
    tree.hang_shoots();
    tree.thicken();
    let mut plant = Plant { limbs: tree.cut_limbs(), leaves: Vec::new() };
    tree.dress(&mut plant.leaves);
    tree.dress_shoots(&mut plant.leaves);
    tree.hang_moss(&mut plant.leaves);
    tree.add_stubs(&mut plant);
    plant
}

impl Tree<'_> {
    /// Adds a bone and says its number.
    fn add(&mut self, at: V3, parent: Option<usize>, growth: Growth, sprouts: bool) -> usize {
        let (heir, tips, run, r, branch, depth) = (None, 0.0, 0.0, 0.0, 0, 0);
        self.bones.push(Bone { at, parent, growth, sprouts, heir, tips, run, r, branch, depth });
        self.bones.len() - 1
    }

    fn crown_height(&self) -> f64 {
        self.species.h - self.base
    }

    /// Where a point lies as seen from the leaning axis of the crown at `t` of its height: x, z and distance.
    fn beside_axis(&self, p: V3, t: f64) -> [f64; 3] {
        let (x, z) = (p.x - self.lean[0] * t, p.z - self.lean[1] * t);
        [x, z, hypot([x, z])]
    }

    /// Dead stubs under the crown.
    fn add_stubs(&mut self, plant: &mut Plant) {
        let bare = |bone: &&Bone| bone.growth == Growth::Stem && bone.at.y > 1.2 && bone.at.y < self.base * 1.05;
        let bare: Vec<V3> = self.bones.iter().filter(bare).map(|bone| bone.at).collect();
        if bare.is_empty() {
            return;
        }
        for _ in 0..self.species.stubs {
            let from = bare[self.rand.below(bare.len())];
            add_stub(plant, self.species, self.rand, from, self.species.r * 0.4, 1.0);
        }
    }
}

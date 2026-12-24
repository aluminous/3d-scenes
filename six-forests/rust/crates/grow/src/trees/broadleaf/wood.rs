//! From skeleton to wood: how thick every bone is, and which ones make up a limb.
use super::{Bone, Growth, Limb, Part, Tree};
use crate::maths::{log, pow};
use crate::mesh::{Ring, Skin, TURN};
use crate::noise::{clamp01, lerp, smooth};
use crate::species::Species;

/// Radius of the thinnest twigs.
const TIP: f64 = 0.006;
/// A hanging shoot counts for less than a twig.
const SHOOT: f64 = 0.12;

impl Tree<'_> {
    /// Counts the tips that every bone feeds, starting from `at_tip` for one that feeds none but its own.
    pub(super) fn count_tips(&mut self, at_tip: impl Fn(&Bone) -> f32) {
        for bone in &mut self.bones {
            bone.tips = 0.0;
        }
        for i in (0..self.bones.len()).rev() {
            if self.bones[i].tips == 0.0 {
                self.bones[i].tips = at_tip(&self.bones[i]);
            }
            if let Some(parent) = self.bones[i].parent {
                self.bones[parent].tips += self.bones[i].tips;
            }
        }
    }

    /// Lets the child with the greatest `strength` continue each bone. A stem gives way to a branch only at its very
    /// end.
    pub(super) fn choose_heirs(&mut self, strength: impl Fn(&Bone) -> f32) {
        let rank = |bone: &Bone| f64::from(strength(bone)) * if bone.growth == Growth::Stem { 9.0 } else { 1.0 };
        for bone in &mut self.bones {
            bone.heir = None;
        }
        for i in (0..self.bones.len()).rev() {
            let Some(parent) = self.bones[i].parent else { continue };
            if self.bones[parent].heir.is_none_or(|heir| rank(&self.bones[i]) > rank(&self.bones[heir])) {
                self.bones[parent].heir = Some(i);
            }
        }
    }

    /// Makes every bone as thick as it must be to feed its tips, and finds out which bones belong together.
    pub(super) fn thicken(&mut self) {
        self.count_tips(|bone| if bone.growth == Growth::Shoot { SHOOT as f32 } else { 1.0 });
        let Species { h, r, .. } = *self.species;
        let roots = self.bones.iter().filter(|bone| bone.parent.is_none());
        let most = roots.map(|root| root.tips).fold(0.0, f32::max);
        let power = log(r / TIP) / log(most.into());
        for bone in &mut self.bones {
            let taper = if bone.growth == Growth::Stem { 1.12 - 0.42 * clamp01(bone.at.y / h) } else { 1.0 };
            bone.r = (TIP * pow(f64::from(bone.tips).max(SHOOT), power) * taper) as f32;
        }
        self.choose_heirs(|bone| bone.r);
        for i in (0..self.bones.len()).rev() {
            if let Some(parent) = self.bones[i].parent {
                self.bones[parent].depth = self.bones[parent].depth.max(self.bones[i].depth + 1);
            }
        }
        for i in 0..self.bones.len() {
            if let (Growth::Branch | Growth::Shoot, Some(parent)) = (self.bones[i].growth, self.bones[i].parent) {
                let parent = &self.bones[parent];
                self.bones[i].branch = if parent.growth == Growth::Stem { i } else { parent.branch };
            }
        }
    }

    /// How far the wind moves this place on the tree.
    pub(super) fn wind(&self, bone: &Bone) -> f64 {
        let y = clamp01(bone.at.y / self.species.h);
        let sway = lerp(y * 0.45, 0.42 + 0.36 * y, smooth(0.07, 0.008, bone.r.into()));
        if bone.growth == Growth::Shoot {
            sway + 0.18 * smooth(0.0, 2.0, f64::from(bone.run) - f64::from(self.bones[bone.branch].run))
        } else {
            sway
        }
    }

    /// Everything on one branch sways in step.
    pub(super) fn phase(&self, bone: &Bone) -> f64 {
        bone.branch as f64 * 2.399 % TURN
    }

    fn bark(&self, bone: &Bone) -> f64 {
        match self.species.twigs {
            Some(thin) if bone.r < 0.024 && bone.growth != Growth::Stem => thin.code(),
            _ => self.species.bark.code(),
        }
    }

    /// Blend of the two bark tints.
    fn tint(&mut self, y: f64) -> f64 {
        let y = y / self.species.h;
        match self.species.tone {
            Some([low, high]) => smooth(low, high, y + self.rand.signed() * 0.02),
            None => y,
        }
    }

    /// Joins bones to limbs. Each runs from a fork to the end of its thickest branch, unless the bark changes or it has
    /// become much thinner on the way.
    pub(super) fn cut_limbs(&mut self) -> Vec<Limb> {
        let mut limbs = Vec::new();
        for i in 0..self.bones.len() {
            let bone = &self.bones[i];
            if bone.parent.is_some_and(|parent| self.bones[parent].heir == Some(i)) {
                continue; // it is part of its parent's limb
            }
            let r = f64::from(bone.r);
            let mut run = match bone.parent {
                Some(parent) => vec![(parent, r * 1.12), (i, r)],
                None => vec![(i, r)],
            };
            let mut next = bone.heir;
            while let Some(j) = next {
                let bone = &self.bones[j];
                let r = f64::from(bone.r);
                run.push((j, r));
                next = bone.heir;
                let thinner = r < run[0].1 * 0.42 && r > 0.02;
                if next.is_some_and(|k| thinner || self.bark(&self.bones[k]) != self.bark(&self.bones[run[1].0])) {
                    limbs.push(self.make_limb(&run));
                    run = vec![(j, r)];
                }
            }
            if run.len() > 1 {
                limbs.push(self.make_limb(&run));
            }
        }
        limbs
    }

    /// A limb through some bones, given with the radius it has there.
    fn make_limb(&mut self, run: &[(usize, f64)]) -> Limb {
        let ring = |&(i, r): &(usize, f64)| {
            let (at, wind) = (self.bones[i].at, self.wind(&self.bones[i]));
            Ring { at, r, wind, tint: self.tint(at.y) }
        };
        let rings = run.iter().map(ring).collect();
        let (first, second) = (&self.bones[run[0].0], &self.bones[run[1].0]);
        let trunk = second.growth == Growth::Stem && first.parent.is_none();
        let skin = Skin { code: self.bark(second), grain: self.species.grain, phase: self.phase(second) };
        Limb { rings, skin, part: if trunk { Part::Trunk } else { Part::Limb } }
    }
}

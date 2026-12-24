//! Leaves at the outer twigs, lit as if each clump were a soft mound.
use super::{Bone, Growth, Shown, Spray, Tree, moss, shake};
use crate::maths::{cos, sin};
use crate::mesh::{Card, TURN};
use crate::noise::{clamp01, smooth};
use crate::species::Species;
use crate::vec3::{UP, V3, v3};

impl Tree<'_> {
    /// The direction in which a bone grows.
    fn way(&self, i: usize) -> V3 {
        let bone = &self.bones[i];
        (bone.at - self.bones[bone.parent.unwrap_or(i)].at).unit()
    }

    /// Leaves at the outer twigs, more of them at the tips.
    pub(super) fn dress(&mut self, leaves: &mut Vec<Spray>) {
        let outer = |i: &usize| self.bones[*i].growth == Growth::Branch && self.bones[*i].depth <= 3;
        let (tips, others): (Vec<usize>, Vec<usize>) =
            (0..self.bones.len()).filter(outer).partition(|&i| self.bones[i].depth == 0);
        for (twigs, share) in [(tips, 0.55), (others, 0.45)] {
            let each = self.species.leaves * share / twigs.len().max(1) as f64;
            for i in twigs {
                let mut left = each;
                while left > 0.0 {
                    if self.rand.next() <= left {
                        let card = self.leaf_card(i, left == each);
                        leaves.push(self.lit(i, card));
                    }
                    left -= 1.0;
                }
            }
        }
    }

    /// One spray of leaves, the first one right at its twig: tufts stand upright, others grow outwards, and some go
    /// wild.
    fn leaf_card(&mut self, i: usize, first: bool) -> Card {
        let Species { card, leaf, pal, tuft, .. } = *self.species;
        let along = self.way(i);
        let rand = &mut *self.rand;
        let mut at = self.bones[i].at;
        if !first {
            let spread = card * 0.42;
            at = at + shake(rand, spread, spread, spread);
        }
        let out = v3(at.x - self.lean[0], 0.25, at.z - self.lean[1]).unit();
        let wild = !tuft && rand.next() < 0.38;
        let grow = if tuft {
            (along + out).flat() * 0.5 + shake(rand, 0.6, 0.45, 0.6) + UP * 0.35
        } else if wild {
            out.flat() * 0.3 + shake(rand, 1.0, 0.75, 1.0) - UP * 0.18
        } else {
            along + out.flat() * 0.35 + shake(rand, 0.6, 0.55, 0.6) - UP * 0.08
        };
        let face = if wild {
            out.flat() * 0.8 + shake(rand, 1.0, 0.7, 1.0)
        } else {
            out.flat() * 0.5 + shake(rand, 0.9, 0.5, 0.9) + UP * 0.75
        };
        let along = grow.unit();
        let across = along.cross(face.unit()).unit();
        let size = card * (0.72 + 0.55 * rand.next());
        Card { at, along, across, w: size, h: size, code: leaf.code(pal), droop: 0.12, ..Card::PLAIN }
    }

    /// Leaves along the hanging shoots.
    pub(super) fn dress_shoots(&mut self, leaves: &mut Vec<Spray>) {
        let Some(hang) = self.species.hang else { return };
        let code = hang.leaf.unwrap_or(self.species.leaf).code(self.species.pal);
        let size = self.species.card * if hang.leaf.is_some() { 1.25 } else { 0.8 };
        for i in 0..self.bones.len() {
            if self.bones[i].growth != Growth::Shoot || self.rand.next() >= 0.62 {
                continue;
            }
            let a = self.rand.next() * TURN;
            let way = self.way(i);
            let along = (way + v3(self.rand.signed() * 0.25, 0.0, self.rand.signed() * 0.25)).unit();
            let across = way.cross(v3(cos(a), 0.1, sin(a))).unit();
            let h = size * (0.9 + 0.5 * self.rand.next());
            let card = Card { at: self.bones[i].at, along, across, w: size * 0.8, h, code, ..Card::PLAIN };
            leaves.push(self.lit(i, card));
        }
    }

    /// Lights a spray at bone `i`, and lets it sway with it. The light depends on where it sits in its clump and in the
    /// crown, not on how it is turned.
    fn lit(&mut self, i: usize, card: Card) -> Spray {
        let Species { crown, cr, .. } = *self.species;
        let at = card.at;
        let t = ((at.y - self.base) / self.crown_height()).clamp(0.02, 0.98);
        let [x, z, from_axis] = self.beside_axis(at, t);
        let above = (at.y - (self.base + self.crown_height() * 0.42)) / (self.crown_height() * 0.55);
        let from_crown = v3(x / cr, above, z / cr).unit();
        let edge = clamp01(f64::max(from_axis / (crown.width(t) * cr + 0.2), above));
        let clumps = self.clumps.iter().map(|clump| (clump.distance2(at), *clump));
        let (_, clump) = clumps.reduce(|a, b| if b.0 < a.0 { b } else { a }).unwrap_or_default();
        let from_clump = (at - clump).unit();
        let mound = from_crown.stretched(0.6, 0.45, 0.6) + from_clump * 0.65 + UP * 0.3;
        let normal = (mound + shake(self.rand, 0.22, 0.2, 0.22)).unit();
        let bone = &self.bones[i];
        let (wind, phase) = (self.wind(bone), self.phase(bone) + self.rand.signed() * 0.3);
        let sky = (0.5 + 0.5 * smooth(0.2, 1.0, edge)) * (0.75 + 0.25 * clamp01(from_clump.y * 0.8 + 0.65));
        Spray { card: Card { normal, wind, phase, sky, ..card }, shown: Shown::Thinned }
    }

    pub(super) fn hang_moss(&mut self, leaves: &mut Vec<Spray>) {
        let thick: Vec<&Bone> =
            self.bones.iter().filter(|bone| bone.growth != Growth::Stem && bone.r > 0.014).collect();
        if thick.is_empty() {
            return;
        }
        for _ in 0..self.species.moss {
            let bone = thick[self.rand.below(thick.len())];
            leaves.push(moss(self.rand, bone.at, [0.7, 1.3], self.wind(bone) + 0.1, self.phase(bone)));
        }
    }
}

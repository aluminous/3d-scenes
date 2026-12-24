//! Stems rise, and branches creep from them towards free light.
use super::{Bone, Growth, Tree, shake};
use crate::maths::{cos, hypot, pow, sin};
use crate::mesh::TURN;
use crate::noise::smooth;
use crate::species::Species;
use crate::vec3::{UP, V3, v3};

impl Tree<'_> {
    pub(super) fn raise_stems(&mut self) {
        let Species { h, stems, lead, spread, .. } = *self.species;
        let top = self.base + self.crown_height() * lead;
        for k in 0..stems {
            let a = k as f64 / stems as f64 * TURN + self.rand.signed() * 0.5;
            let apart = if stems > 1 { 0.16 + 0.05 * stems as f64 } else { 0.0 };
            let root = self.add(v3(cos(a) * apart, -0.45, sin(a) * apart), None, Growth::Stem, false);
            let spread = spread * (0.6 + 0.8 * self.rand.next());
            let (dx, dz) = (cos(a) * spread + self.rand.signed() * 0.03, sin(a) * spread + self.rand.signed() * 0.03);
            let Some(fork) = self.species.fork else {
                let share = if stems > 1 { 0.82 + 0.2 * self.rand.next() } else { 1.0 };
                self.grow_stem(root, dx, dz, top * share);
                continue;
            };
            let height = fork.at * h * (0.85 + 0.3 * self.rand.next());
            let joint = self.grow_stem(root, dx, dz, height);
            for j in 0..fork.limbs {
                let e = (j as f64 + self.rand.signed() * 0.22) / fork.limbs as f64 * TURN + a;
                let split = fork.split * (0.65 + 0.6 * self.rand.next());
                let top = self.base + self.crown_height() * (lead - 0.12) * (0.8 + 0.35 * self.rand.next());
                self.grow_stem(joint, cos(e) * split, sin(e) * split, top);
            }
        }
    }

    /// Grows a stem from bone `from` up to the height `top`, leaning by `dx` and `dz`. Says the number of its last
    /// bone.
    fn grow_stem(&mut self, from: usize, mut dx: f64, mut dz: f64, top: f64) -> usize {
        let Species { h, pace, sweep, kink, .. } = *self.species;
        let straighten = 1.0 - 0.075 * pace / 0.36;
        let waves = 0.3 + self.rand.next() * 0.5;
        let phase = self.rand.next() * TURN;
        let mut end = from;
        let mut p = self.bones[from].at;
        let mut last_sprout = -9.0;
        loop {
            // the lowest part is the straightest
            let freedom = 0.3 + 0.7 * smooth(0.2, 0.6, p.y / h);
            let sweep = sweep * freedom;
            if self.rand.next() < kink * pace * freedom {
                dx += self.rand.signed() * 0.4;
                dz += self.rand.signed() * 0.4;
            }
            let x = dx + sweep * sin(p.y * waves + phase) * 1.6 + self.rand.signed() * 0.03;
            let z = dz + sweep * cos(p.y * waves * 0.83 + phase * 1.7) * 1.6 + self.rand.signed() * 0.03;
            dx *= straighten;
            dz *= straighten;
            p = p + v3(x, 1.0, z) * (pace / hypot([x, 1.0, z]));
            if p.y > top {
                break;
            }
            let sprouts = p.y > self.base * 0.86 && p.y - last_sprout > 0.8 * (0.6 + 0.8 * self.rand.next());
            if sprouts {
                last_sprout = p.y;
            }
            end = self.add(p, Some(end), Growth::Stem, sprouts);
        }
        self.bones[end].sprouts = true;
        end
    }

    /// Spreads the clumps of leaves inside the crown shape: of nine places each takes the one farthest from the others.
    pub(super) fn place_clumps(&mut self) {
        let Species { crown, cr, clump_r, tuft, .. } = *self.species;
        let flatten = if tuft { 2.0 } else { 1.25 };
        for _ in 0..self.species.clumps {
            let mut best = (-1.0, V3::default());
            for _ in 0..9 {
                let t = loop {
                    let t = self.rand.next();
                    if self.rand.next() <= pow(crown.width(t), 1.5) {
                        break t;
                    }
                };
                let a = self.rand.next() * TURN;
                let out = pow(self.rand.next(), 0.42) * crown.width(t) * (cr - clump_r * 0.55).max(0.2);
                let y = self.base + t * self.crown_height();
                let p = v3(self.lean[0] * t + cos(a) * out, y, self.lean[1] * t + sin(a) * out);
                let distance2 = |other: &V3| (*other - p).stretched(1.0, flatten, 1.0).length2();
                let nearest = self.clumps.iter().map(distance2).fold(1e9, f64::min);
                if nearest > best.0 {
                    best = (nearest, p);
                }
            }
            self.clumps.push(best.1);
        }
    }

    /// Strews points of light over the clumps, as far as they lie inside the crown.
    fn scatter_light(&mut self) -> Vec<V3> {
        let Species { crown, cr, clump_r, clump_h, light: count, .. } = *self.species;
        let mut light = Vec::with_capacity(count);
        for _ in 0..count * 6 {
            if light.len() == count {
                break;
            }
            let middle = self.clumps[self.rand.below(self.clumps.len())];
            let a = self.rand.next() * TURN;
            let e = self.rand.signed();
            let r = pow(self.rand.next(), 0.45) * clump_r;
            let out = f64::sqrt(1.0 - e * e) * r;
            let p = middle + v3(cos(a) * out, e * r * clump_h, sin(a) * out);
            let t = (p.y - self.base) / self.crown_height();
            let widest = crown.width(t.clamp(0.02, 0.98)) * cr * 1.12 + 0.25;
            if (-0.06..=1.04).contains(&t) && self.beside_axis(p, t)[2] <= widest {
                light.push(p);
            }
        }
        light
    }

    /// Lets branches creep towards the light. Each point of light pulls at the bone nearest to it, and is used up once
    /// one has come close.
    pub(super) fn grow_branches(&mut self) {
        let Species { pace, climb, cr, .. } = *self.species;
        let mut lights = Lights::new(self.scatter_light());
        let mut reach = f64::max(2.2, cr * 0.75);
        // the branches that start from each bone
        let mut shoots: Vec<Vec<usize>> = Vec::new();
        for _ in 0..260 {
            lights.meet(&self.bones[shoots.len()..], shoots.len(), pace * 1.7);
            shoots.resize_with(self.bones.len(), Vec::new);
            if lights.0.is_empty() {
                break;
            }
            let pulls = lights.pulls(&self.bones, reach);
            if pulls.is_empty() {
                reach *= 1.4;
                if reach > 80.0 {
                    break;
                }
            }
            for (j, pull) in pulls {
                let bone = &self.bones[j];
                let mut way = pull.unit();
                if let (Growth::Branch, Some(parent)) = (bone.growth, bone.parent) {
                    way = way + (bone.at - self.bones[parent].at) * (0.45 / pace);
                }
                let way = (way + UP * climb + shake(self.rand, 0.15, 0.12, 0.15)).unit();
                let tip = bone.at + way * pace;
                if shoots[j].iter().any(|&k| self.bones[k].at.distance2(tip) < pace * pace * 0.22) {
                    // caught between two pulls, it would grow the same shoot again: one of them has to go
                    lights.drop_nearest(j);
                } else {
                    shoots[j].push(self.add(tip, Some(j), Growth::Branch, true));
                }
            }
        }
    }

    /// Takes the corners out of the branches and lets them sag.
    pub(super) fn settle(&mut self) {
        self.count_tips(|_| 1.0);
        self.choose_heirs(|bone| bone.tips);
        for _ in 0..2 {
            for i in 0..self.bones.len() {
                let bone = &self.bones[i];
                if let (Growth::Branch, Some(parent), Some(heir)) = (bone.growth, bone.parent, bone.heir) {
                    let neighbours = self.bones[parent].at + self.bones[heir].at;
                    self.bones[i].at = bone.at * 0.5 + neighbours * 0.25;
                }
            }
        }
        let Species { pace, sag, .. } = *self.species;
        for i in 0..self.bones.len() {
            if let (Growth::Branch, Some(parent)) = (self.bones[i].growth, self.bones[i].parent) {
                let run = (f64::from(self.bones[parent].run) + pace) as f32;
                self.bones[i].run = run;
                self.bones[i].at.y -= sag * f64::from(run) * f64::from(run) * 0.5;
            }
        }
    }

    /// Lets long shoots hang from the outer branches.
    pub(super) fn hang_shoots(&mut self) {
        let Some(hang) = self.species.hang else { return };
        let outer = |&i: &usize| {
            let bone = &self.bones[i];
            bone.growth == Growth::Branch && bone.tips < 14.0 && bone.at.y > 1.4
        };
        let outer: Vec<usize> = (0..self.bones.len()).filter(outer).collect();
        if outer.is_empty() {
            return;
        }
        let step = f64::max(0.22, hang.len * 0.11);
        for _ in 0..hang.shoots {
            let mut end = outer[self.rand.below(outer.len())];
            let from = &self.bones[end];
            let (mut p, run) = (from.at, f64::from(from.run));
            let along = p - self.bones[from.parent.unwrap_or(end)].at;
            let aside = v3(self.rand.signed() * 0.3, 0.0, self.rand.signed() * 0.3);
            let mut way = (along + aside * self.species.pace).unit();
            let length = hang.len * (0.4 + 0.8 * self.rand.next());
            let room = p.y - 0.35 - self.rand.next() * self.rand.next() * 2.6;
            let mut grown = 0.0;
            while grown < length.min(room) {
                let down = v3(self.rand.signed() * 0.05, -1.0, self.rand.signed() * 0.05);
                way = (way + down * 0.42).unit();
                p = p + way * step;
                end = self.add(p, Some(end), Growth::Shoot, true);
                self.bones[end].run = (run + grown) as f32;
                grown += step;
            }
        }
    }
}

/// Points of light that no branch has reached yet.
struct Lights(Vec<Light>);

struct Light {
    at: V3,
    /// Number of the nearest bone, and the square of its distance.
    nearest: usize,
    distance2: f32,
}

impl Lights {
    fn new(points: Vec<V3>) -> Self {
        Lights(points.into_iter().map(|at| Light { at, nearest: 0, distance2: 1e9 }).collect())
    }

    /// Shows them new bones, which are numbered from `first`. Light that one of them comes closer to than `near` goes
    /// out.
    fn meet(&mut self, bones: &[Bone], first: usize, near: f64) {
        let sprouting = bones.iter().enumerate().filter(|(_, bone)| bone.sprouts);
        let sprouting: Vec<(usize, V3)> = sprouting.map(|(i, bone)| (first + i, bone.at)).collect();
        self.0.retain_mut(|light| {
            for &(i, at) in &sprouting {
                let distance2 = light.at.distance2(at);
                if distance2 < light.distance2.into() {
                    (light.nearest, light.distance2) = (i, distance2 as f32);
                }
            }
            f64::from(light.distance2) >= near * near
        });
    }

    /// The bones that are pulled at by light within `reach`, in the order of the lights, and which way.
    fn pulls(&self, bones: &[Bone], reach: f64) -> Vec<(usize, V3)> {
        let mut pulls: Vec<(usize, V3)> = Vec::new();
        let mut places = vec![None; bones.len()];
        for light in self.0.iter().filter(|light| f64::from(light.distance2) <= reach * reach) {
            let place = *places[light.nearest].get_or_insert(pulls.len());
            if place == pulls.len() {
                pulls.push((light.nearest, V3::default()));
            }
            let way = light.at - bones[light.nearest].at;
            pulls[place].1 = pulls[place].1 + way * (1.0 / f64::from(light.distance2).sqrt());
        }
        pulls
    }

    /// Puts out the closest of the lights that pull at a bone.
    fn drop_nearest(&mut self, bone: usize) {
        let pulling = self.0.iter().enumerate().filter(|(_, light)| light.nearest == bone);
        let closest = pulling.min_by(|(_, a), (_, b)| a.distance2.total_cmp(&b.distance2));
        if let Some((i, _)) = closest {
            self.0.remove(i);
        }
    }
}

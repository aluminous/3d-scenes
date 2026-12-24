//! Conifers, built whorl by whorl.
use super::{Limb, Part, Plant, Shown, Spray, add_stub, moss, shake};
use crate::maths::{cos, pow, round, sin, tan};
use crate::mesh::{Card, Ring, Skin, TURN};
use crate::noise::{Rng, clamp01, lerp, smooth};
use crate::species::{Needles, Profile, Species, Top};
use crate::vec3::{UP, V3, v3};
use std::f64::consts::PI;

/// Pieces that the trunk is made of.
const PIECES: usize = 16;
/// The trunk starts this far below the ground.
const FOOT: f64 = 0.45;

// levels of detail on which a spray is drawn
const NEAR: Shown = Shown::On(1);
const MIDDLE: Shown = Shown::On(2);
const FAR: Shown = Shown::On(4);
const ALWAYS: Shown = Shown::On(7);

impl Profile {
    /// Length of the limbs, as a share of the longest, from the bottom of the crown (0) to its top (1).
    fn length(self, u: f64) -> f64 {
        match self {
            Profile::Cone => pow(1.0 - u, 0.85) * (0.75 + 0.25 * smooth(0.0, 0.15, u)) + 0.03,
            Profile::Spire => pow(1.0 - u, 0.7) * (0.8 + 0.2 * smooth(0.0, 0.1, u)) + 0.03,
            Profile::Tall => pow(1.0 - u, 0.5) * (0.55 + 0.45 * (u * 4.0).min(1.0)),
            Profile::Old => pow(1.0 - u, 0.35) * (0.45 + 0.55 * (u * 3.0).min(1.0)),
            Profile::Crown => pow(sin(PI * (0.12 + 0.86 * u)), 0.7),
            Profile::Flame => pow(sin(PI * (0.16 + 0.8 * u)), 0.8),
        }
    }
}

pub(super) fn grow(species: &Species, rand: &mut Rng) -> Plant {
    let share = match species.top {
        Top::Broken => 0.9,
        Top::Snapped => 0.82,
        Top::Whole | Top::Nod => 1.0,
    };
    let mut tree = Tree { species, rand, top: species.h * share, trunk: Vec::new(), plant: Plant::default() };
    tree.raise_trunk(share);
    tree.grow_whorls();
    if !species.snag {
        tree.crown_top();
    }
    tree.add_stubs();
    tree.hang_moss();
    tree.plant
}

struct Tree<'a> {
    species: &'a Species,
    rand: &'a mut Rng,
    /// Height of the trunk, or of what is left of it.
    top: f64,
    trunk: Vec<Ring>,
    plant: Plant,
}

/// The curve of a limb and what its sprays have in common.
struct Bough {
    /// Where it starts, in the middle of the trunk.
    root: V3,
    /// Its direction seen from above.
    out: V3,
    /// Place in the crown from its bottom (0) to its top (1).
    u: f64,
    length: f64,
    /// Length seen from above, and how steeply it rises.
    run: f64,
    rise: f64,
    bend: f64,
    sag: f64,
    up: f64,
    phase: f64,
    /// Open sky above it. The top of the tree sees more than the bottom.
    sky: f64,
}

impl Bough {
    /// A point on the limb, from the trunk (0) to the tip (1).
    fn at(&self, f: f64) -> V3 {
        let (x, z) = (self.out.x, self.out.z);
        let length = self.length;
        v3(
            self.root.x + x * self.run * f - z * self.bend * length * f * f,
            self.root.y + self.run * self.rise * f - self.sag * length * f * f + self.up * length * f * f * f,
            self.root.z + z * self.run * f + x * self.bend * length * f * f,
        )
    }

    /// Its direction there.
    fn way(&self, f: f64) -> V3 {
        (self.at(f + 0.04) - self.at(f - 0.04)).unit()
    }
}

/// A direction square to `way` and level, then rolled about it.
fn level(way: V3, roll: f64) -> V3 {
    way.cross(UP).unit().turned(way, roll)
}

/// Takes turns between the two sides of a limb.
fn side(k: usize) -> f64 {
    if k % 2 == 1 { 1.0 } else { -1.0 }
}

impl Tree<'_> {
    // ---- the trunk

    fn raise_trunk(&mut self, share: f64) {
        let Species { h, r, sweep, .. } = *self.species;
        let (mut x, mut z) = (0.0, 0.0);
        let (mut dx, mut dz) = (self.rand.signed() * sweep, self.rand.signed() * sweep);
        let mut points = Vec::new();
        for i in 0..=PIECES {
            let t = i as f64 / PIECES as f64;
            let r = (r - 0.012) * pow(1.0 - t * share, 0.82) + 0.012;
            points.push((v3(x, -FOOT + t * (self.top + FOOT), z), r));
            dx = (dx + self.rand.signed() * sweep * 0.7) * 0.9;
            dz = (dz + self.rand.signed() * sweep * 0.7) * 0.9;
            x += dx * h / PIECES as f64;
            z += dz * h / PIECES as f64;
        }
        let (tip, r) = points[PIECES];
        match self.species.top {
            Top::Nod => {
                let a = self.rand.next() * TURN;
                points.extend([0.0, 1.0, 2.0, 3.0].map(|k| {
                    let out = v3(cos(a), 0.0, sin(a)) * 0.22 * (k + 1.0);
                    (v3(tip.x + out.x, tip.y + 0.34 - 0.2 * k, tip.z + out.z), 0.016 - 0.003 * k)
                }));
            }
            Top::Snapped => {
                let mut splinter = |aside: f64, up: f64| {
                    tip + v3(self.rand.signed() * r * aside, r * up, self.rand.signed() * r * aside)
                };
                points.extend([(splinter(1.0, 1.1), r * 0.55), (splinter(1.4, 2.6), 0.01)]);
            }
            Top::Whole | Top::Broken => {}
        }
        let ring = |(at, r): (V3, f64)| Ring { at, r, wind: clamp01(at.y / h) * 0.5, tint: self.tint(at.y) };
        self.trunk = points.into_iter().map(ring).collect();
        self.plant.limbs.push(Limb {
            rings: self.trunk.clone(),
            skin: Skin { code: self.species.bark.code(), grain: self.species.grain, phase: 0.0 },
            part: Part::Trunk,
        });
    }

    /// Middle and radius of the trunk at a height.
    fn trunk_at(&self, y: f64) -> (V3, f64) {
        let along = clamp01((y + FOOT) / (self.top + FOOT)) * PIECES as f64;
        let i = (along as usize).min(PIECES - 1);
        let (a, b, t) = (self.trunk[i], self.trunk[i + 1], along - i as f64);
        (a.at.towards(b.at, t), lerp(a.r, b.r, t))
    }

    /// Blend of the two bark tints.
    fn tint(&self, y: f64) -> f64 {
        let y = y / self.species.h;
        match self.species.tone {
            Some([low, high]) => smooth(low, high, y),
            None => clamp01(y),
        }
    }

    fn limb_bark(&self) -> f64 {
        self.species.limbs.unwrap_or(self.species.bark).code()
    }

    /// How far the wind moves a place `f` of the way out on a limb.
    fn wind(&self, y: f64, f: f64) -> f64 {
        let y = y / self.species.h;
        lerp(0.08 + y * 0.42, 0.34 + y * 0.5, f)
    }

    // ---- limbs

    fn grow_whorls(&mut self) {
        let Species { h, start, step, whorl, gap, len, profile, .. } = *self.species;
        let mut y = start * h;
        let mut k = 0.0;
        while y < self.top * 0.985 {
            let u = (y / h - start) / (1.0 - start);
            let count = round(whorl + self.rand.signed() * 0.9).max(2.0) as usize;
            let turn = k * 2.4 + self.rand.next();
            for i in 0..count {
                if self.rand.next() < gap {
                    continue;
                }
                let length = len * profile.length(clamp01(u)) * (0.72 + 0.5 * self.rand.next());
                if length > 0.1 {
                    let y = y + self.rand.signed() * 0.3 * step;
                    let a = turn + i as f64 / count as f64 * TURN + self.rand.signed() * 0.35;
                    self.grow_limb(y, a, length, u);
                }
            }
            y += step * (1.15 - 0.55 * u) * (0.8 + 0.4 * self.rand.next());
            k += 1.0;
        }
    }

    /// A limb at height `y` towards `a`, with its side shoots and needles.
    fn grow_limb(&mut self, y: f64, a: f64, length: f64, u: f64) {
        let Species { rise: [low, high], sag, up, limb_r, grain, .. } = *self.species;
        let (root, trunk_r) = self.trunk_at(y);
        let angle = lerp(low, high, u) + self.rand.signed() * 0.12;
        let bough = Bough {
            root: v3(root.x, y, root.z),
            out: v3(cos(a), 0.0, sin(a)),
            u,
            length,
            run: length * cos(angle),
            rise: tan(angle.clamp(-1.2, 1.35)).min(4.0),
            bend: self.rand.signed() * 0.14,
            sag: sag * (1.0 - u * 0.75),
            up,
            phase: (a * 3.0 + y * 1.7) % TURN,
            sky: 0.76 + 0.24 * u,
        };
        let pieces = if length > 1.2 { 6 } else { 4 };
        let thickest = (trunk_r * 0.5).min(0.010 + length * limb_r);
        // The picture of the spray at the tip has a stem of its own. Where wood ran on above it, it stuck out like a spear
        let (end, thinnest) = match self.species.needles {
            Needles::Spray if !self.species.snag => (lerp(self.tip_spray(length).0, 1.0, 0.3), 0.003),
            _ => (1.0, 0.006),
        };
        let ring = |i| {
            let t = f64::from(i) / f64::from(pieces);
            let (f, r) = (t * end, lerp(thickest, thinnest, pow(t, 0.8)));
            Ring { at: bough.at(f), r, wind: self.wind(y, f), tint: self.tint(y) }
        };
        let limb = Limb {
            rings: (0..=pieces).map(ring).collect(),
            skin: Skin { code: self.limb_bark(), grain: grain * 0.5, phase: bough.phase },
            part: Part::Limb,
        };
        self.plant.limbs.push(limb);
        if self.species.snag {
            self.add_bare_twigs(&bough);
            return;
        }
        self.add_far_sprays(&bough);
        match self.species.needles {
            Needles::Tuft => self.add_tufts(&bough),
            Needles::Plate => self.add_plates(&bough),
            Needles::Spray => self.add_sprays(&bough),
        }
    }

    fn add_bare_twigs(&mut self, bough: &Bough) {
        if self.rand.next() >= 0.5 {
            return;
        }
        for _ in 0..2 {
            let f = 0.35 + self.rand.next() * 0.5;
            let way = (bough.way(f) + shake(self.rand, 1.0, 0.5, 1.0) * 0.8).unit();
            let length = bough.length * 0.35 * self.rand.next() + 0.15;
            let from = bough.at(f);
            let bent = way + v3(self.rand.signed() * 0.3, -0.1, self.rand.signed() * 0.3);
            let points = [(from, 0.012), (from + way * (length * 0.5), 0.009), (from + bent * length, 0.004)];
            let ring = |(i, (at, r)): (usize, (V3, f64))| Ring {
                at,
                r,
                wind: self.wind(bough.root.y, f + i as f64 * 0.1),
                tint: 1.0,
            };
            let limb = Limb {
                rings: points.into_iter().enumerate().map(ring).collect(),
                skin: Skin { code: self.limb_bark(), grain: 0.4, phase: bough.phase },
                part: Part::Stub,
            };
            self.plant.limbs.push(limb);
        }
    }

    // ---- needles

    /// Adds a spray `f` of the way out on a bough. Its phase and its sky are given relative to those of the bough.
    fn add(&mut self, bough: &Bough, f: f64, shown: Shown, card: Card) {
        // lit from above, whichever side is up
        let face = card.across.cross(card.along);
        let face = if face.y < 0.0 { -face } else { face };
        let card = Card {
            normal: (face * 0.8 + bough.out * 0.5 + UP * 0.18).unit(),
            code: self.species.leaf.code(self.species.pal),
            wind: self.wind(bough.root.y, f),
            phase: bough.phase + card.phase,
            sky: bough.sky * card.sky,
            ..card
        };
        self.plant.leaves.push(Spray { card, shown });
    }

    /// For the far levels of detail the whole limb becomes one or a few large sprays.
    fn add_far_sprays(&mut self, bough: &Bough) {
        let length = bough.length;
        let way = bough.way(0.5);
        let from = bough.at(0.06);
        let w = (length * 0.78).min(2.6);
        if length > 0.8 {
            // the tip, and a drooping shoot to either side
            let (along, h) = (bough.way(0.8), length * 0.68);
            let across = level(along, self.rand.signed() * 0.5);
            let tip = Card { at: bough.at(0.43), along, across, w: h * 0.86, h, droop: 0.07, ..Card::PLAIN };
            self.add(bough, 0.85, MIDDLE, tip);
            for side in [1.0, -1.0] {
                let f = 0.10 + self.rand.next() * 0.16;
                let along = bough.way(f).turned(UP, side * (0.62 + self.rand.next() * 0.25));
                let along = (along + UP * (-0.16 - 0.12 * self.rand.next())).unit();
                let h = length * (0.60 + 0.18 * self.rand.next());
                let across = level(along, side * (0.2 + self.rand.next() * 0.35));
                let card = Card { at: bough.at(f), along, across, w: h * 0.84, h, droop: 0.10, ..Card::PLAIN };
                self.add(bough, 0.5, MIDDLE, Card { sky: 0.72, phase: side, ..card });
            }
        } else {
            let (across, h) = (level(way, self.rand.signed() * 0.45), length * 1.02);
            let whole = Card { at: from, along: way, across, w, h, sky: 0.85, droop: 0.05, ..Card::PLAIN };
            self.add(bough, 0.5, MIDDLE, whole);
        }
        if self.species.hangs > 0 {
            let size = [length * 0.86, length * 0.30 + 0.35];
            let card = curtain(bough.at(0.12) + UP * 0.06, way, 0.25, size);
            self.add(bough, 0.5, MIDDLE, Card { sky: 0.6, phase: 2.0, ..card });
        }
        let (across, w, h) = (way.cross(UP).unit(), w * 1.1, length * 1.1);
        self.add(bough, 0.5, FAR, Card { at: from, along: way, across, w, h, sky: 0.8, ..Card::PLAIN });
    }

    /// Upright tufts, each of two crossed sprays.
    fn add_tufts(&mut self, bough: &Bough) {
        let count = 2 + (bough.length * 2.2) as usize;
        for k in 0..count {
            let f = lerp(0.38, 0.97, k as f64 / (count - 1) as f64);
            let tip = f > 0.93;
            let mut along = bough.way(f.min(0.95));
            if !tip {
                along = along.turned(UP, side(k) * (0.6 + self.rand.next() * 0.3));
                along = (along + UP * (0.3 + self.rand.next() * 0.3)).unit();
            }
            let h = self.species.card * (0.75 + 0.4 * self.rand.next()) * if tip { 1.1 } else { 0.9 };
            let at = bough.at(f) + along * (-h * 0.22);
            for roll in [self.rand.signed() * 0.3, 1.45 + self.rand.signed() * 0.3] {
                let card = Card { at, along, across: level(along, roll), w: h * 0.86, h, droop: -0.04, ..Card::PLAIN };
                self.add(bough, f, NEAR, Card { sky: 0.5 + 0.5 * f, phase: k as f64, ..card });
            }
        }
    }

    /// Flat plates of needles, with an upright spray on every third.
    fn add_plates(&mut self, bough: &Bough) {
        let count = 3 + (bough.length * 2.3) as usize;
        for k in 0..count {
            let f = lerp(0.3, 0.98, k as f64 / (count - 1) as f64);
            let mut along = bough.way(f.min(0.95));
            if f <= 0.95 {
                along = along.turned(UP, side(k) * (0.7 + self.rand.next() * 0.35));
                along = (along + UP * (0.05 + self.rand.next() * 0.2)).unit();
            }
            let phase = k as f64;
            let h = self.species.card * (0.7 + 0.5 * self.rand.next());
            let at = bough.at(f) + along * (-h * 0.15);
            let across = level(along, self.rand.signed() * 0.35);
            let plate = Card { at, along, across, w: h * 0.95, h, phase, droop: 0.05, ..Card::PLAIN };
            self.add(bough, f, NEAR, Card { sky: 0.45 + 0.55 * f, ..plate });
            if k % 3 == 0 {
                let at = bough.at(f) + along * (-h * 0.1);
                let across = level(along, self.rand.signed() * 0.4);
                let (along, h) = ((along + UP * 0.7).unit(), h * 0.7);
                let upright = Card { at, along, across, w: h, h, phase, ..Card::PLAIN };
                self.add(bough, f, NEAR, Card { sky: 0.5 + 0.5 * f, ..upright });
            }
        }
    }

    /// How far out on a bough the spray at its tip starts, as a share of its length, and how long the spray is.
    fn tip_spray(&self, length: f64) -> (f64, f64) {
        let h = (self.species.card * 1.12).min((length * 0.55).max(0.35));
        ((1.0 - h * 0.9 / length).max(0.15), h)
    }

    /// A spray at the tip, pairs of side shoots that get shorter towards it, and twigs that hang down.
    fn add_sprays(&mut self, bough: &Bough) {
        let Species { card: size, thin, hangs, .. } = *self.species;
        let length = bough.length;
        let (start, h) = self.tip_spray(length);
        let along = bough.way((start + 0.2).min(0.9));
        let across = level(along, self.rand.signed() * 0.25);
        let tip = Card { at: bough.at(start), along, across, w: h * 0.84, h, droop: 0.10, ..Card::PLAIN };
        self.add(bough, 0.9, NEAR, tip);

        let step = size * 0.40 / length;
        let mut f = 0.13 + self.rand.next() * 0.08;
        let mut k = 0;
        while f < 0.9 {
            if self.rand.next() <= thin {
                let h = ((1.0 - f) * length * 0.62 + 0.28).clamp(0.3, size) * (0.8 + 0.4 * self.rand.next());
                let turn = 1.02 - 0.35 * f + self.rand.signed() * 0.14;
                let along = bough.way(f).turned(UP, side(k) * turn);
                let along = (along + UP * (-0.16 - 0.1 * self.rand.next() + bough.u * 0.2)).unit();
                let across = level(along, side(k) * (0.22 + self.rand.signed() * 0.3));
                let card = Card { at: bough.at(f), along, across, w: h * 0.84, h, droop: 0.14, ..Card::PLAIN };
                self.add(bough, f, NEAR, Card { sky: 0.34 + 0.66 * pow(f, 0.8), phase: k as f64, ..card });
            }
            f += step * (0.8 + 0.4 * self.rand.next());
            k += 1;
        }
        if length <= 0.9 {
            return;
        }
        for k in 0..hangs {
            let f = lerp(0.28, 0.85, (k as f64 + self.rand.next()) / hangs as f64);
            let size = (0.35 + 0.3 * self.rand.next()) * (length * 0.45).min(1.2) + 0.12;
            let card = curtain(bough.at(f) + UP * 0.04, bough.way(f), 0.35, [size * 0.9, size * 1.25]);
            self.add(bough, f, NEAR, Card { sky: 0.4 + 0.4 * f, phase: k as f64, ..card });
        }
    }

    // ---- top and trunk

    /// Upright sprays for the very top, or for the shoots around a broken one.
    fn crown_top(&mut self) {
        let broken = self.species.top == Top::Broken;
        let shoots = if broken { 3 } else { 1 };
        for j in 0..shoots {
            let mut tip = self.trunk[self.trunk.len() - 1].at;
            let mut h = (self.species.h * 0.06 + 0.2).min(1.15);
            if broken {
                tip = tip + v3(self.rand.signed() * 0.8, -0.3 - self.rand.signed(), self.rand.signed() * 0.8);
                h = 2.6 + self.rand.next() * 2.4;
            }
            for k in 0..3 {
                let a = f64::from(k) * 1.05 + f64::from(j);
                let card = Card {
                    at: tip + UP * (-h * 0.62),
                    along: v3(self.rand.signed() * 0.08, 1.0, self.rand.signed() * 0.08).unit(),
                    across: v3(cos(a), 0.0, sin(a)),
                    w: h * 0.42,
                    h,
                    normal: v3(-sin(a), 0.6, cos(a)).unit(),
                    code: self.species.leaf.code(self.species.pal),
                    wind: 0.86,
                    ..Card::PLAIN
                };
                self.plant.leaves.push(Spray { card, shown: ALWAYS });
            }
            if broken {
                let ring = |y: f64, r: f64| Ring { at: tip + UP * y, r, wind: 0.5, tint: 1.0 };
                self.plant.limbs.push(Limb {
                    rings: vec![ring(-h, 0.12), ring(h * 0.2, 0.02)],
                    skin: Skin { code: self.limb_bark(), grain: 0.6, phase: 0.0 },
                    part: Part::Limb,
                });
            }
        }
    }

    fn add_stubs(&mut self) {
        let Species { h, start, stubs, .. } = *self.species;
        let (lowest, stretch) = if h > 30.0 { (6.0, 1.9) } else { (1.3, 1.0) };
        let (_, r) = self.trunk_at(2.0);
        for _ in 0..stubs {
            let y = lerp(lowest, (start * h).max(1.6), self.rand.next());
            let (from, _) = self.trunk_at(y);
            add_stub(&mut self.plant, self.species, self.rand, from, r * 0.6, stretch);
        }
    }

    /// Moss hangs from the limbs, not from the trunk or the stubs, which come first and last.
    fn hang_moss(&mut self) {
        let limbs = self.plant.limbs.len() - 1 - self.species.stubs;
        for _ in 0..self.species.moss {
            let limb = &self.plant.limbs[1 + self.rand.below(limbs)];
            let from = limb.rings[1 + self.rand.below(limb.rings.len() - 1)].at;
            self.plant.leaves.push(moss(self.rand, from, [0.6, 1.1], 0.5, limb.skin.phase));
        }
    }
}

/// Twigs that hang like a curtain from a limb which goes `way`, leaning outwards a little.
fn curtain(at: V3, way: V3, lean: f64, [w, h]: [f64; 2]) -> Card {
    let along = v3(way.x * lean, -1.0, way.z * lean).unit();
    Card { at, along, across: v3(way.x, 0.0, way.z).unit(), w, h, ..Card::PLAIN }
}

//! Round towers with a balcony all round on every floor.

use super::Lot;
use crate::builder::{Builder, Corner, LOFT, Loft, M, SKIN, Wall, circle, corner, flag};
use crate::city::facade::Facade::{Blind, Hidden, Shops};
use crate::city::shapes::inside_out;
use crate::city::style::Style;
use crate::city::volume::Volume;
use crate::math::{PI, Rng, hash};

const BASE: f64 = 6.;
const FLOOR: f64 = 3.3;
/// How many flat faces make a round wall.
const FACES: usize = 24;

pub fn build(b: &mut Builder, rng: &mut Rng, lot: Lot, style: &Style) {
    let x = [-lot.w / 2., lot.w / 2.];
    let ground = Volume::new(x, [0., BASE], [-lot.d, -1.], [Shops, Blind, Hidden, Blind]);
    ground.build(b, rng, &Style { story: BASE, ..*style });
    let count = if lot.w > 44. { 3 } else { 2 };
    let w = lot.w / f64::from(count);
    for i in 0..count {
        let r = rng.range(6.5, 9.).min(w / 2. - 1.2);
        let z = -r - rng.range(2., 6.);
        let floors = rng.int(9, 19);
        let petals = rng.chance(0.6);
        // the balconies of neighbors overlap, so they are not quite level
        let base = BASE + f64::from(i % 2) * 0.02;
        let x = x[0] + (f64::from(i) + 0.5) * w;
        Drum { which: i, x, z, base, r, floors, petals, seed: rng.unit() }.build(b, rng, style);
    }
}

struct Drum {
    which: i32,
    x: f64,
    z: f64,
    /// Where the lowest floor begins.
    base: f64,
    r: f64,
    floors: i32,
    /// Whether the balconies are shaped like petals.
    petals: bool,
    seed: f64,
}

impl Drum {
    fn build(&self, b: &mut Builder, rng: &mut Rng, style: &Style) {
        let wall = circle(self.x, self.z, self.r, FACES);
        let edge = self.edge();
        let shrink = |v: f64, middle: f64| middle + (v - middle) * 0.965;
        let inner: Vec<Corner> = edge.iter().map(|c| corner(shrink(c.at.x, self.x), shrink(c.at.y, self.z))).collect();
        for j in 0..self.floors {
            let y = self.base + f64::from(j) * FLOOR;
            self.windows(b, rng, &wall, y, j, style);
            self.balcony(b, &edge, &inner, y, self.seed + f64::from(j) * 0.13);
        }
        self.top(b);
    }

    /// The outline of the balconies.
    fn edge(&self) -> Vec<Corner> {
        if !self.petals {
            return circle(self.x, self.z, self.r + 1.7, FACES);
        }
        const CORNERS: usize = FACES * 2;
        let petal = |(k, c): (usize, Corner)| {
            let bulge = (k as f64 / CORNERS as f64 * PI * 8.).sin().abs();
            let out = c.out.unwrap_or_default();
            Corner { at: c.at + out * (self.r + 1.1 + 1.1 * bulge), out: c.out }
        };
        circle(self.x, self.z, 0., CORNERS).into_iter().enumerate().map(petal).collect()
    }

    fn windows(&self, b: &mut Builder, rng: &mut Rng, outline: &[Corner], y: f64, floor: i32, style: &Style) {
        const SILL: f64 = 0.5;
        for (k, from) in outline.iter().enumerate() {
            let to = &outline[(k + 1) % FACES];
            let wall =
                Wall { flags: flag::SHELTER | flag::SOLID_SIDES, ..Wall::new(from.at, to.at, y, y + FLOOR, y + FLOOR) };
            b.rect(&wall, [0., wall.len, 0., SILL], 0., M::Cast, self.seed, SKIN);
            let above = [0., wall.len, SILL, FLOOR];
            if k % 3 == 0 {
                b.rect(&wall, above, 0., M::Board, self.seed + 0.2, SKIN);
            } else {
                let kind = style.window_or_flat(rng);
                b.glass(&wall, above, -0.15, hash(k as i32, floor + self.which * 50), kind);
            }
        }
    }

    /// A balcony that goes all the way round, with its parapet.
    fn balcony(&self, b: &mut Builder, edge: &[Corner], inner: &[Corner], y: f64, seed: f64) {
        let (foot, floor, top) = (y - 0.15, y + 0.1, y + 0.95);
        let parapet = Loft {
            round: !self.petals,
            panel: Some(5.),
            panel_h: Some(1.1),
            top: Some(top),
            hang: Some(foot),
            flags: flag::SOLID_SIDES,
            ..LOFT
        };
        b.loft((edge, foot), (edge, top), M::Board, seed, parapet);
        b.loft((edge, top), (inner, top + 0.01), M::Cast, self.seed, Loft { e: [1., 1.], ..LOFT });
        let inside = inside_out(inner);
        b.loft((&inside, floor), (&inside, top), M::Cast, self.seed, LOFT);
        b.cap(edge, foot, false, M::Soffit, self.seed, 0.8, 0.);
        b.cap(inner, floor, true, M::Cast, self.seed, 0.7, 0.2);
    }

    /// A blind ring closes the tower, and a smaller drum with the machines stands on it.
    fn top(&self, b: &mut Builder) {
        let (x, z, seed) = (self.x, self.z, self.seed);
        let foot = self.base + f64::from(self.floors) * FLOOR;
        let roof = foot + 2.2;
        let round = Loft { round: true, ..LOFT };
        let crown = circle(x, z, self.r + 0.6, FACES);
        b.loft((&crown, foot), (&crown, roof), M::Board, seed, Loft { panel: Some(5.), ..round });
        b.cap(&crown, roof, true, M::Pebble, seed, 1., 1.);
        b.cap(&crown, foot, false, M::Soffit, seed, 0.8, 0.);
        let machines = circle(x, z, self.r * 0.45, 14);
        b.loft((&machines, roof), (&machines, foot + 6.), M::Rib, seed, Loft { panel: Some(3.), ..round });
        b.cap(&machines, foot + 6., true, M::Cast, seed, 1., 1.);
    }
}

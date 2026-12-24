//! The parts that buildings are put together from: boxes with a facade on each side, a parapet, a roof and, where they
//! jut out, an underside.

use super::facade::{Facade, panels, parts, upright};
use super::planting::{cafe_table, plant};
use super::shapes::{BOTTOM, HANGING, STANDING, TOP, level, only, paneled, rim};
use super::style::{RED, Style, bright};
use crate::builder::{BLOCK, Block, Builder, Face, LOFT, Loft, M, Wall, circle, flag};
use crate::kinds::Plant;
use crate::math::{Rng, round, v2, v3};

/// How much of the underside one gets to see.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Soffit {
    None,
    /// This many meters back from the front.
    Front(f64),
    Whole,
}

#[derive(Clone, Copy, Debug)]
pub struct Volume {
    pub x: [f64; 2],
    pub y: [f64; 2],
    pub z: [f64; 2],
    /// Front, right, back and left.
    pub walls: [Facade; 4],
    /// Its height; 0 for none, where another part stands right on top.
    pub parapet: f64,
    pub soffit: Soffit,
    /// Whether things stand on the roof.
    pub roof: bool,
}

impl Volume {
    /// With a parapet of the usual height.
    pub fn new(x: [f64; 2], y: [f64; 2], z: [f64; 2], walls: [Facade; 4]) -> Self {
        Self { x, y, z, walls, parapet: 1.1, soffit: Soffit::None, roof: false }
    }

    pub fn build(&self, b: &mut Builder, rng: &mut Rng, style: &Style) {
        let ([x0, x1], [y0, y1], [z0, z1]) = (self.x, self.y, self.z);
        self.build_walls(b, rng, style);
        if self.parapet > 0. {
            self.build_parapet(b, rng.unit());
        } else {
            // a little lower than the floors of what stands on it
            b.block([x0, y1 - 0.16, z0], [x1, y1 - 0.06, z1], M::Cast, rng.unit(), paneled(TOP, 5., 5.));
        }
        match self.soffit {
            Soffit::None => {}
            Soffit::Front(depth) => soffit(b, rng, self.x, y0, [z1 - depth, z1]),
            Soffit::Whole => soffit(b, rng, self.x, y0, self.z),
        }
        if self.roof {
            rooftop(b, rng, [x0 + 1., x1 - 1.], y1, [z0 + 1., z1 - 1.]);
        }
    }

    fn build_walls(&self, b: &mut Builder, rng: &mut Rng, style: &Style) {
        let ([x0, x1], [y0, y1], [z0, z1]) = (self.x, self.y, self.z);
        let top = y1 + self.parapet;
        let corners = [v2(x0, z1), v2(x1, z1), v2(x1, z0), v2(x0, z0)];
        for (i, facade) in self.walls.into_iter().enumerate() {
            if facade == Facade::Hidden {
                continue;
            }
            let (from, to) = (corners[i], corners[(i + 1) % 4]);
            let wall = Wall {
                flags: if self.parapet > 0. { 0 } else { flag::SHELTER },
                hangs: self.soffit != Soffit::None,
                ..Wall::new(from, to, y0, y1, top)
            };
            facade.fill(b, rng, &wall, style);
            if self.parapet > 0. {
                let wall = Wall::new(from, to, y1, top, top);
                let all = [0., wall.len, 0., self.parapet];
                b.rect(&wall, all, 0., style.mat, rng.unit(), panels(4.8, self.parapet));
            }
        }
    }

    /// The upper edge of the parapet, its inner sides and the roof between them.
    fn build_parapet(&self, b: &mut Builder, seed: f64) {
        const THICK: f64 = 0.35;
        let y = self.y[1];
        let top = y + self.parapet;
        for [x, z] in rim(self.x, self.z, THICK) {
            level(b, x, top + 0.02, z, M::Cast, seed);
        }
        let (x0, x1) = (self.x[0] + THICK, self.x[1] - THICK);
        let (z0, z1) = (self.z[0] + THICK, self.z[1] - THICK);
        let [p, q, r, s] = [v2(x0, z0), v2(x1, z0), v2(x1, z1), v2(x0, z1)];
        for (from, to) in [(p, q), (r, s), (s, p), (q, r)] {
            let wall = Wall::new(from, to, y, top, top);
            let face = Face::sized(wall.len, self.parapet, M::Cast, seed).e([0.7, 0.9, 0.9, 0.7]);
            b.quad(upright(&wall, [0., wall.len, 0., self.parapet], 0.), face);
        }
        b.block([x0, y - 0.1, z0], [x1, y, z1], M::Pebble, seed, paneled(TOP, 6., 6.));
    }
}

/// The underside of a part that juts out: dark board-marked concrete with ribs across.
pub fn soffit(b: &mut Builder, rng: &mut Rng, [x0, x1]: [f64; 2], y: f64, [z0, z1]: [f64; 2]) {
    b.block([x0, y, z0], [x1, y + 0.1, z1], M::Soffit, rng.unit(), paneled(BOTTOM, 3.2, 3.2));
    if z1 - z0 < 2.5 {
        return;
    }
    let (n, w) = parts(x1 - x0, 3.6, 2);
    for i in 1..n {
        let x = x0 + f64::from(i) * w;
        let rib = Block { t: 0.2, b: Some(0.), ..only(HANGING) };
        b.block([x - 0.2, y - 0.55, z0], [x + 0.2, y, z1 - 0.7], M::Soffit, rng.unit(), rib);
    }
}

/// What stands on a roof, if there is room.
fn rooftop(b: &mut Builder, rng: &mut Rng, x: [f64; 2], y: f64, z: [f64; 2]) {
    let (w, d) = (x[1] - x[0], z[1] - z[0]);
    if w < 5. || d < 4. {
        return;
    }
    if y < 46. && w * d > 90. && rng.chance(0.5) {
        roof_garden(b, rng, x, y, z);
        return;
    }
    for _ in 0..rng.int(1, 3) {
        plant_room(b, rng, x, y, z);
    }
    for _ in 0..rng.int(1, 5) {
        flue(b, rng, x, y, z);
    }
    if rng.chance(0.4) {
        mast(b, rng, x, y, z);
    }
}

/// A lawn with trees and a hedge along the front, and a hut for the lift.
fn roof_garden(b: &mut Builder, rng: &mut Rng, [x0, x1]: [f64; 2], y: f64, [z0, z1]: [f64; 2]) {
    const TREES: [Plant; 3] = [Plant::Birch, Plant::Cherry, Plant::Cherry];
    const HEDGE: [Plant; 4] = [Plant::Bush, Plant::Bush, Plant::Grass, Plant::Flowers];
    let (w, d) = (x1 - x0, z1 - z0);
    let hut = (w * 0.3).min(6.);
    b.block([x0, y, z0], [x0 + hut, y + 3., z0 + d.min(5.)], M::Board, rng.unit(), only(STANDING));

    let (left, front) = (x0 + hut + 1., z1 - 1.2);
    let lawn = Block { top: Some(M::Lawn), ..paneled(STANDING, 4., 4.) };
    b.block([left, y, z0 + 0.6], [x1 - 0.6, y + 0.35, front], M::Cast, rng.unit(), lawn);
    let trees = round(w * d / 60.).min(5.) as i32;
    for _ in 0..trees {
        let kind = rng.pick(&TREES);
        let at = [rng.range(left + 1., x1 - 1.6), y + 0.3, rng.range(z0 + 1.6, front - 1.)];
        let size = rng.range(0.5, 0.75);
        plant(b, rng, kind, at, size);
    }
    let shrubs = round((x1 - left) / 1.6).min(12.) as i32;
    for k in 0..shrubs {
        let kind = rng.pick(&HEDGE);
        let size = rng.range(0.8, 1.2);
        let x = (left + 0.8 + f64::from(k) * 1.6).min(x1 - 1.);
        plant(b, rng, kind, [x, y + 0.3, front - 0.5], size);
    }
    if rng.chance(0.6) {
        for (z, shade) in [(z1 - 2., false), (z1 - 4.4, true)] {
            let x = rng.range(x0 + 1.5, x0 + hut);
            cafe_table(b, rng, [x, y, z], 0., shade);
        }
    }
}

/// A hut full of machines under a slab, now and then with a louvered front.
fn plant_room(b: &mut Builder, rng: &mut Rng, [x0, x1]: [f64; 2], y: f64, [z0, z1]: [f64; 2]) {
    let w = rng.range(3., ((x1 - x0) * 0.5).min(9.));
    let d = rng.range(3., ((z1 - z0) * 0.7).min(8.));
    let h = rng.range(2.2, 5.5);
    let x = rng.range(x0, x1 - w);
    let z = rng.range(z0, z1 - d);
    let mat = rng.pick(&[M::Board, M::Cast, M::Rib]);
    b.block([x, y, z], [x + w, y + h, z + d], mat, rng.unit(), only(STANDING));
    let slab = [[x - 0.25, y + h, z - 0.25], [x + w + 0.25, y + h + 0.35, z + d + 0.25]];
    b.block(slab[0], slab[1], M::Cast, rng.unit(), BLOCK);
    if rng.chance(0.5) {
        let louvers = [[x + w * 0.2, y + 0.5, z + d], [x + w * 0.8, y + h * 0.75, z + d + 0.08]];
        b.block(louvers[0], louvers[1], M::Rib, rng.unit(), only(STANDING));
    }
}

fn flue(b: &mut Builder, rng: &mut Rng, [x0, x1]: [f64; 2], y: f64, [z0, z1]: [f64; 2]) {
    let (x, z) = (rng.range(x0, x1), rng.range(z0, z1));
    let pipe = circle(x, z, rng.range(0.25, 0.6), 8);
    let top = y + rng.range(0.8, 2.4);
    b.loft((&pipe, y), (&pipe, top), M::Metal, rng.unit(), Loft { round: true, ..LOFT });
    b.cap(&pipe, top, true, M::Metal, 0.5, 1., 1.);
}

/// An aerial with a red light on top.
fn mast(b: &mut Builder, rng: &mut Rng, [x0, x1]: [f64; 2], y: f64, [z0, z1]: [f64; 2]) {
    let (x, z) = (rng.range(x0, x1), rng.range(z0, z1));
    let h = rng.range(8., 20.);
    let top = y + h;
    b.stick(v3(x, y, z), v3(x, top, z), 0.16, 0.05, M::Metal, 4);
    for i in 1..5 {
        let up = y + h * (0.4 + f64::from(i) * 0.12);
        let (dz, dx) = (rng.unit() * 3.).sin_cos();
        b.stick(v3(x - dx, up, z - dz), v3(x + dx, up, z + dz), 0.03, 0.03, M::Metal, 3);
    }
    b.block([x - 0.22, top, z - 0.22], [x + 0.22, top + 0.45, z + 0.22], M::Beacon, rng.unit(), BLOCK);
    b.light(x, top + 0.3, z, bright(RED, 60.), 26., 2);
}

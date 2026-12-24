//! A road on legs that crosses the avenue.

use super::Middle;
use crate::builder::{Block, Builder, Face, LOFT, Loft, M};
use crate::city::shapes::{BACK, BOTTOM, FRONT, TOP, outline, paneled};
use crate::city::street::{Bulb, lamp};
use crate::math::{Rng, v3};
use crate::path::HW;
use std::f64::consts::FRAC_PI_2;

/// Half its length and half its width.
const REACH: f64 = 66.;
const HALF: f64 = 9.;
/// The depth of the beams that carry it.
const BEAM: f64 = 1.8;

pub fn build(b: &mut Builder, rng: &mut Rng, middle: Middle) {
    let eye = middle.camera(0.).y;
    let y = if eye < 19. { eye + 9. } else { eye - 11. };
    let road = y + 0.5;
    b.block([-REACH, y, -HALF], [REACH, y + 1.1, HALF], M::BoardH, rng.unit(), paneled(FRONT | BACK, 6., 1.1));
    let lanes = Face::new([-HALF, 0., HALF, REACH * 2.], [1.; 2], M::Asphalt, 0.2).e([1., 0., 0., 1.]);
    let corners = [(-REACH, -HALF), (-REACH, HALF), (REACH, HALF), (REACH, -HALF)];
    b.quad(corners.map(|(x, z)| v3(x, road, z)), lanes);
    for side in [1., -1.] {
        let [from, to] = [-side, side].map(|end| v3(end * REACH, road, side * 2.1));
        b.way(false, from, to, 12., 21., rng.unit());
    }
    b.block([-REACH, y, -HALF], [REACH, y + 0.02, HALF], M::Soffit, rng.unit(), paneled(BOTTOM, 6., 3.));
    for side in [-1., 1.] {
        let z = side * HALF;
        let parapet = paneled(FRONT | BACK | TOP, 6., 1.1);
        b.block([-REACH, road, z - 0.18], [REACH, y + 1.55, z + 0.18], M::Cast, rng.unit(), parapet);
        let z = side * 4.;
        let beam = Block { bottom: Some(M::Soffit), ..paneled(FRONT | BACK | BOTTOM, 6., BEAM) };
        b.block([-REACH, y - BEAM, z - 0.6], [REACH, y, z + 0.6], M::BoardH, rng.unit(), beam);
    }
    for x in [-HW - 7., -HW + 1.5, HW - 1.5, HW + 7.] {
        leg(b, rng, x, y - BEAM);
    }
    for x in [-40., -14., 14., 40.] {
        b.push(x, road, HALF - 0.3, FRAC_PI_2);
        lamp(b, Bulb::Warm);
        b.pop();
    }
}

/// It widens at the top, to carry both beams.
fn leg(b: &mut Builder, rng: &mut Rng, x: f64, height: f64) {
    let foot = outline([x - 0.9, x + 0.9], [-2.2, 2.2]);
    let head = outline([x - 1.1, x + 1.1], [-6.4, 6.4]);
    let bend = height * 0.7;
    let skin = Loft { panel: Some(4.4), panel_h: Some(3.), ..LOFT };
    b.loft((&foot, 0.), (&foot, bend), M::Board, rng.unit(), skin);
    b.loft((&foot, bend), (&head, height), M::Board, rng.unit(), LOFT);
}

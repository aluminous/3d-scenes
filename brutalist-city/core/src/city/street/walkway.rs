//! A raised walkway along one side of the avenue.

use super::Street;
use crate::builder::{BLOCK, Block, Builder, M};
use crate::city::shapes::{BOTTOM, HANGING, LEFT, RIGHT, SIDES, TOP, on_side, only};
use crate::city::site::Site;
use crate::city::style::{WARM, bright};
use crate::kinds::Kind;
use crate::math::Rng;
use crate::path::{L, walkway};
use crate::people::leaner;
use std::f64::consts::FRAC_PI_2;

/// How far from the center line it runs, half its width, the height of its underside and of its floor.
const MIDDLE: f64 = 16.4;
const HALF: f64 = 1.7;
const UNDERSIDE: f64 = 5.2;
const FLOOR: f64 = UNDERSIDE + 0.45;
const PARAPET: f64 = FLOOR + 1.;
/// It is built in straight pieces.
const PIECES: i32 = 8;

/// All round a piece but for the ends, where it meets the next one.
const ALONG: u8 = LEFT | RIGHT | TOP | BOTTOM;

impl Street<'_> {
    pub fn raised_walkway(&self, b: &mut Builder, rng: &mut Rng) {
        let i = self.site.i;
        let side = walkway(i);
        if side == 0. {
            return;
        }
        let begins = walkway(i - 1) != side;
        let ends = walkway(i + 1) != side;
        for k in 0..PIECES {
            let [from, to] = [k, k + 1].map(|k| self.site.z0 + f64::from(k) / f64::from(PIECES) * L);
            // a little longer than need be, so that no gap opens where the avenue bends
            let length = self.site.at(side * MIDDLE, from).distance(self.site.at(side * MIDDLE, to)) + 0.12;
            self.site.stand(b, [side * MIDDLE, 0., (from + to) / 2.], 0.);
            piece(b, rng, side, k, length);
            if begins && k == 0 {
                end_wall(b, rng, -length / 2.);
            } else if ends && k == PIECES - 1 {
                end_wall(b, rng, length / 2.);
            }
            b.pop();
        }
        walkers(b, rng, self.site, side);
    }
}

/// One piece of it. x points to the left of the avenue.
fn piece(b: &mut Builder, rng: &mut Rng, side: f64, k: i32, length: f64) {
    let half = length / 2.;
    // the pieces overlap. Every other one is a little thinner, so that only one of them shows there
    let less = f64::from(k % 2) * 0.015;
    let deck = Block { top: Some(M::Pave), bottom: Some(M::Soffit), ..only(ALONG) };
    b.block([less - HALF, UNDERSIDE + less, -half], [HALF - less, FLOOR - less, half], M::BoardH, 0.3, deck);
    for edge in [-1., 1.] {
        let [x0, x1] = on_side(edge, [HALF - 0.25 + less, HALF - less]);
        b.block([x0, FLOOR - less, -half], [x1, PARAPET - less, half], M::Board, rng.unit(), only(ALONG));
        // something hangs over the edge towards the avenue
        if edge != side {
            for z in [-2.5, 0., 2.5] {
                if rng.chance(0.55) {
                    let at = [edge * (HALF - 0.02), PARAPET, z];
                    b.prop(Kind::Trail, at, edge * FRAC_PI_2, rng.range(0.9, 1.4), rng.unit(), 1.);
                }
            }
        }
    }
    if k % 2 == 0 {
        let head = UNDERSIDE - 0.7;
        b.block([-0.35, 0., -0.9], [0.35, head, 0.9], M::Board, rng.unit(), only(SIDES));
        let beam = [[-HALF + 0.1, head, -0.6], [HALF - 0.1, UNDERSIDE, 0.6]];
        b.block(beam[0], beam[1], M::Cast, rng.unit(), only(HANGING));
        return;
    }
    b.block([-0.5, UNDERSIDE - 0.1, -0.12], [0.5, UNDERSIDE - 0.02, 0.12], M::Lamp, 0.2, BLOCK);
    if k % 4 == 1 {
        b.light(0., UNDERSIDE - 0.6, 0., bright(WARM, 34.), 13., 0);
    }
    if rng.chance(0.4) {
        let at = [-side * (HALF - 0.62), FLOOR, rng.range(-2., 2.)];
        leaner(b, rng, at, -side * FRAC_PI_2);
    }
}

/// A wall from the ground up closes the walkway where it begins or ends. It stands out a little on all sides.
fn end_wall(b: &mut Builder, rng: &mut Rng, z: f64) {
    let half = HALF + 0.02;
    b.block([-half, 0., z - 0.4], [half, PARAPET + 0.02, z + 0.4], M::Board, rng.unit(), BLOCK);
}

fn walkers(b: &mut Builder, rng: &mut Rng, site: &Site, side: f64) {
    let ends = [site.z0, site.z0 + L / 2., site.z1()];
    for (off, speed, [from, over, to]) in [(0.5, 1.4, ends), (-0.5, 1.25, [ends[2], ends[1], ends[0]])] {
        let [from, over, to] = [from, over, to].map(|z| site.point(side * (MIDDLE + off), FLOOR, z));
        b.way(true, from, over, speed, 11., rng.unit());
        b.way(true, over, to, speed, 11., rng.unit());
    }
}

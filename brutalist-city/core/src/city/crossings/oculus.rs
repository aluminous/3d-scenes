//! A thick wall across the avenue with a round opening. At the foot it widens into a slot, so that the pavements run
//! through as well.

use super::Middle;
use crate::builder::{BLOCK, Block, Builder, Face, M};
use crate::city::shapes::{BACK, FRONT, LEFT, RIGHT, TOP, map_pattern, only, paneled};
use crate::city::style::{WARM, bright};
use crate::math::{Rng, TAU, Vec2, v2, v3};
use crate::path::{HW, Place, place};

/// Half the width of the wall, and the height of the slot.
const REACH: f64 = HW + 18.;
const SLOT: f64 = 4.;

pub fn build(b: &mut Builder, rng: &mut Rng, middle: Middle) {
    let eye = middle.camera(0.);
    let r = rng.range(12., 14.5);
    let half = rng.range(3., 5.);
    let top = rng.range(38., 58.).max(eye.y + r + 9.);
    let slot = if place(middle.i) == Place::Canal { 15. } else { 12.7 };
    let wall = Wall { eye: v2(eye.off, eye.y), r, half, top, slot, seed: rng.unit() };
    wall.build(b);
    for side in [-1., 1.] {
        lit_panels(b, rng, side * (HW + 10.), top * 0.62, half);
    }
    for z in [half + 6., -half - 6.] {
        b.light(0., 3., z, bright(WARM, 90.), 24., 0);
    }
}

struct Wall {
    /// The middle of the opening, where the camera flies through.
    eye: Vec2,
    r: f64,
    /// Half its thickness.
    half: f64,
    top: f64,
    /// Half the width of the slot.
    slot: f64,
    seed: f64,
}

impl Wall {
    fn build(&self, b: &mut Builder) {
        let turns = self.turns();
        for (k, &from) in turns.iter().enumerate() {
            self.wedge(b, from, turns[(k + 1) % turns.len()]);
        }
        let ends = paneled(LEFT | RIGHT | TOP, 5., 3.9);
        b.block([-REACH, 0., -self.half], [REACH, self.top, self.half], M::Board, self.seed, ends);
    }

    /// The rays that cut the wall into wedges, as angles in order. Besides those at equal steps there is one to each
    /// corner of the wall and of the slot, so that both stay sharp.
    fn turns(&self) -> Vec<f64> {
        const STEPS: i32 = 64;
        let to = |x: f64, y: f64| (y - self.eye.y).atan2(x - self.eye.x);
        let mut turns: Vec<f64> = (0..STEPS).map(|k| f64::from(k) / f64::from(STEPS) * TAU).collect();
        let mut add = |turn: f64| turns.push((turn + TAU) % TAU);
        for side in [REACH, -REACH] {
            add(to(side, self.top));
            add(to(side, 0.));
        }
        for side in [self.slot, -self.slot] {
            // here the edge jumps outwards
            add(to(side, SLOT) - 1e-5);
            add(to(side, SLOT) + 1e-5);
            add(to(side, 0.));
        }
        turns.sort_by(f64::total_cmp);
        turns
    }

    /// How far from its middle the opening reaches in this direction.
    fn opening(&self, turn: f64) -> f64 {
        let (s, c) = turn.sin_cos();
        let slot = (if c > 0. { self.slot } else { -self.slot } - self.eye.x) / c;
        if s < 0. && self.eye.y + slot * s < SLOT { slot.max(self.r) } else { self.r }
    }

    /// A point on the edge of the opening. Below the ground it ends.
    fn inner(&self, turn: f64) -> Vec2 {
        let at = self.eye + Vec2::from_angle(turn) * self.opening(turn);
        v2(at.x, at.y.max(0.))
    }

    /// The point where the wall ends in this direction.
    fn outer(&self, turn: f64) -> Vec2 {
        let ray = Vec2::from_angle(turn);
        let reach = |ray: f64, least: f64, most: f64| match ray {
            0. => f64::INFINITY,
            _ => (if ray > 0. { most } else { least }) / ray,
        };
        let sideways = reach(ray.x, -REACH - self.eye.x, REACH - self.eye.x);
        let upwards = reach(ray.y, -self.eye.y, self.top - self.eye.y);
        self.eye + ray * sideways.min(upwards)
    }

    /// The part of the wall between two rays: its front, its back and the inside of the opening.
    fn wedge(&self, b: &mut Builder, from: f64, to: f64) {
        let ([p, q], [r, s]) = ([from, to].map(|turn| self.inner(turn)), [from, to].map(|turn| self.outer(turn)));
        self.face(b, [p, r, s, q], self.half);
        self.face(b, [r, p, q, s], -self.half);
        // none where it would lie flat on the ground
        if p.y.max(q.y) > 1e-6 {
            let to = if to < from { to + TAU } else { to };
            let depth = self.half * 2.;
            let face = Face::new([from * self.r, 0., to * self.r, depth], [-3.2, -depth], M::Soffit, self.seed);
            let at = |p: Vec2, z: f64| v3(p.x, p.y, z);
            let corners = [at(p, -self.half), at(p, self.half), at(q, self.half), at(q, -self.half)];
            b.quad(corners, face.e([0.2; 4]));
        }
    }

    fn face(&self, b: &mut Builder, corners: [Vec2; 4], z: f64) {
        let [p, q, r, s] = corners;
        let area = |a: Vec2, b: Vec2, c: Vec2| (b - a).perp_dot(c - a).abs();
        if area(p, q, r) + area(p, r, s) < 0.01 {
            return;
        }
        let weather = corners.map(|p| ((p.y - self.top) / 8.).exp());
        let face = Face::new([0., 0., 1., 1.], [-5.2, -3.9], M::Board, self.seed).e(weather);
        b.quad(corners.map(|p| v3(p.x, p.y, z)), face);
        map_pattern(b, corners.map(|p| [p.x + 60., p.y]));
    }
}

/// On both faces of the wall, a glowing panel in a frame.
fn lit_panels(b: &mut Builder, rng: &mut Rng, x: f64, y: f64, half: f64) {
    for (face, z) in [(FRONT, [half, half + 0.5]), (BACK, [-half - 0.5, -half])] {
        b.block([x - 3., y, z[0]], [x + 3., y + 6., z[1]], M::Cast, rng.unit(), BLOCK);
        let z = if face == FRONT { [z[1], z[1] + 0.02] } else { [z[0] - 0.02, z[0]] };
        let glow = Block { t: 0.5, b: Some(0.5), ..only(face) };
        b.block([x - 2.2, y + 0.8, z[0]], [x + 2.2, y + 5.2, z[1]], M::Glow, rng.unit(), glow);
    }
}

//! Rooms that hang on a plain wall.

use super::Lot;
use crate::builder::{Builder, Corner, HOLE, Hole, LOFT, Loft, M, SKIN, Skin, Wall, corner, flag, pane};
use crate::city::facade::Facade::{Blind, Hidden, Shops};
use crate::city::facade::{facing, panels, parts, pier};
use crate::city::planting::plant;
use crate::city::shapes::{STANDING, inside_out, paneled};
use crate::city::style::{RED, Style, bright};
use crate::city::volume::Volume;
use crate::kinds::{Kind, Plant};
use crate::math::{Rng, Vec2, round, v2};
use std::f64::consts::FRAC_PI_2;

/// The height of a floor, and where the first one begins above the shops.
const FLOOR: f64 = 8.2;
const BASE: f64 = 6.;

pub fn build(b: &mut Builder, rng: &mut Rng, lot: Lot, style: &Style) {
    let (x0, x1) = (-lot.w / 2., lot.w / 2.);
    let (bays, w) = parts(lot.w, 8.4, 3);
    let floors = rng.int(5, 11);
    let top = BASE + f64::from(floors) * FLOOR;

    let shops = Volume::new([x0, x1], [0., BASE], [-lot.d, 0.], [Shops, Blind, Hidden, Blind]);
    Volume { parapet: 0., ..shops }.build(b, rng, &Style { story: 2., ..*style });

    let deep = (round(lot.d / 8.4) as i32).max(2);
    let [front_l, front_r, back_l, back_r] = [v2(x0, 0.), v2(x1, 0.), v2(x0, -lot.d), v2(x1, -lot.d)];
    for (from, to, bays) in [(front_l, front_r, bays), (back_l, front_l, deep), (front_r, back_r, deep)] {
        wall_with_pods(b, rng, &Wall::new(from, to, BASE, top, top + 1.), bays, floors, style);
    }
    let attic = Volume::new([x0, x1], [top, top + 0.6], [-lot.d, 0.], [Blind; 4]);
    Volume { roof: true, ..attic }.build(b, rng, style);

    // service shafts split the frontage
    for _ in 0..rng.int(1, 3) {
        let x = x0 + w * f64::from(rng.int(1, bays - 1));
        let half = rng.range(1.2, 2.4);
        let front = rng.range(0.8, 2.4);
        let height = top + rng.range(3., 12.);
        let mat = rng.pick(&[M::Board, M::Rib]);
        let skin = paneled(STANDING, half * 2., FLOOR);
        b.block([x - half, 0., -3.], [x + half, height, front], mat, rng.unit(), skin);
        b.clear([x - half - 1.5, x + half + 1.5], [-3., front + 0.95]);
    }
}

fn wall_with_pods(b: &mut Builder, rng: &mut Rng, wall: &Wall, bays: i32, floors: i32, style: &Style) {
    let w = wall.len / f64::from(bays);
    for j in 0..floors {
        for i in 0..bays {
            let (u, v) = (f64::from(i) * w, f64::from(j) * FLOOR);
            let field = [u, u + w, v, v + FLOOR];
            let r = rng.unit();
            // like the black squares of a chessboard, so that no pod touches the next
            if (i + j) % 2 == 1 && r < 0.72 {
                b.rect(wall, field, 0., M::Board, rng.unit(), panels(w / 2., FLOOR / 2.));
                let pod = Pod {
                    at: [u + w / 2. + rng.range(-0.5, 0.5), v + rng.range(0.8, 1.8)],
                    w: w * rng.range(0.78, 1.05),
                    h: rng.range(5.2, 6.6),
                    out: rng.range(2.6, 5.),
                    kind: if rng.chance(style.red + 0.06) { pane::RED } else { pane::FLAT },
                };
                pod.build(b, rng, wall);
            } else if r < 0.45 {
                recess(b, rng, wall, field, style);
            } else if r < 0.7 {
                window(b, rng, wall, field, style);
            } else {
                b.rect(wall, field, 0., M::Board, rng.unit(), panels(w / 2., FLOOR / 2.));
            }
        }
    }
}

/// A single window in the middle of a field.
fn window(b: &mut Builder, rng: &mut Rng, wall: &Wall, [u0, u1, v0, v1]: [f64; 4], style: &Style) {
    let (left, right) = (u0 + (u1 - u0) * 0.22, u0 + (u1 - u0) * 0.78);
    let (sill, head) = (v0 + 2.8, v0 + 6.);
    for around in [[u0, left, v0, v1], [right, u1, v0, v1], [left, right, v0, sill], [left, right, head, v1]] {
        b.rect(wall, around, 0., M::Board, rng.unit(), SKIN);
    }
    b.window(wall, [left, right, sill, head], 1.2, rng.unit(), style.window(rng), HOLE);
}

/// A deep balcony as wide and as high as the field.
fn recess(b: &mut Builder, rng: &mut Rng, wall: &Wall, field: [f64; 4], style: &Style) {
    let [left, right, floor, ceiling] = field;
    let h = ceiling - floor;
    let hole = Hole { head: Some(M::Soffit), dark: 0.3, seed: rng.unit(), ..HOLE };
    // where two of them meet at a corner, the floor and the ceiling of the one in front lie over those of the one at the
    // side
    let beyond = if wall.out.y > 0.5 { 0. } else { 0.04 };
    let ([u0, u1, v0, v1], d) = b.hole(wall, [left, right, floor - beyond, ceiling + beyond], 3., hole);
    let split = v0 + h * 0.42;
    let sheltered = Wall { top: wall.y0 + ceiling, flags: flag::SHELTER, ..*wall };
    b.rect(&sheltered, [u0, u1, v0, split], d, M::Board, rng.unit(), Skin { a: [0.45, 0.4], ..SKIN });
    let seed = rng.unit();
    let kind = if rng.chance(style.red) { pane::RED } else { pane::FLAT };
    b.glass(wall, [u0, u1, split, v1], d, seed, kind);
    let parapet = [left, right, floor, floor + h * 0.36];
    let front = rng.range(0.05, 0.9);
    pier(b, wall, parapet, [-0.4, front], M::Board, rng.unit(), true);
}

/// A room that hangs on a wall.
struct Pod {
    /// Where on the wall the middle of its lower edge is.
    at: [f64; 2],
    w: f64,
    h: f64,
    /// How far it sticks out.
    out: f64,
    /// The kind of its window: see `pane`.
    kind: i32,
}

/// Seen from above: how the walls run round it.
struct Outline {
    /// From the wall on the left round to the wall on the right.
    corners: Vec<Corner>,
    /// The front face begins at this corner.
    front: usize,
    round: bool,
}

/// The parapet round its roof, and how high its window begins.
const RIM: f64 = 0.95;
/// The roof lies this much below the upper edge.
const SUNK: f64 = 0.4;

impl Pod {
    /// In here, x runs along the wall from the middle of the pod, z out of the wall, and y from its lower edge.
    fn build(&self, b: &mut Builder, rng: &mut Rng, wall: &Wall) {
        let foot = wall.at(self.at[0], self.at[1], 0.);
        b.push(foot.x, foot.y, foot.z, facing(wall));
        let round = rng.chance(0.45);
        let bevel = rng.range(1., 1.7);
        let seed = rng.unit();
        let one_corner = rng.chance(0.35);
        let outline = self.outline(round, bevel, one_corner);
        self.walls(b, &outline, seed);
        self.front(b, rng, &outline, seed);
        self.roof(b, rng, &outline.corners, seed);
        self.underside(b, rng, &outline.corners, seed);
        b.pop();
    }

    /// The front corners are rounded or cut off; with `one_corner`, only the right one is.
    fn outline(&self, round: bool, bevel: f64, one_corner: bool) -> Outline {
        let half = self.w / 2.;
        let facing = |x: f64, z: f64, out: Vec2| Corner { at: v2(x, z), out: Some(out) };
        let bend = |x: f64, z: f64, from: f64| -> Vec<Corner> {
            let steps = if round { 6 } else { 1 };
            let one = |i| {
                let out = Vec2::from_angle(from - f64::from(i) / f64::from(steps) * FRAC_PI_2);
                Corner { at: v2(x, z) + out * bevel, out: Some(out) }
            };
            (0..=steps).map(one).collect()
        };
        let mut corners = vec![facing(-half, -0.3, v2(-1., 0.))];
        if one_corner {
            corners.push(facing(-half, self.out, v2(-1., 0.)));
            corners.push(facing(-half, self.out, v2(0., 1.)));
        } else {
            corners.extend(bend(-half + bevel, self.out - bevel, 2. * FRAC_PI_2));
        }
        let front = corners.len() - 1;
        corners.extend(bend(half - bevel, self.out - bevel, FRAC_PI_2));
        corners.push(facing(half, -0.3, v2(1., 0.)));
        Outline { corners, front, round }
    }

    /// The walls in three bands. The middle one leaves out the front.
    fn walls(&self, b: &mut Builder, outline: &Outline, seed: f64) {
        let is_front = |side: usize| side == outline.front;
        let skin = Loft {
            open: true,
            round: outline.round,
            panel: outline.round.then_some(6.),
            top: Some(self.h),
            hang: Some(0.),
            flags: if outline.round { flag::SOLID_SIDES } else { 0 },
            ..LOFT
        };
        let corners = &outline.corners;
        let (sill, head) = (RIM, self.h - RIM);
        b.loft((corners, 0.), (corners, sill), M::Board, seed, skin);
        b.loft((corners, sill), (corners, head), M::Board, seed + 0.2, Loft { skip: Some(&is_front), ..skin });
        b.loft((corners, head), (corners, self.h), M::Board, seed + 0.4, skin);
    }

    /// The front with its deep window, which often is not in the middle.
    fn front(&self, b: &mut Builder, rng: &mut Rng, outline: &Outline, seed: f64) {
        let [left, right] = [0, 1].map(|k| outline.corners[outline.front + k].at.x);
        let wall = Wall::new(v2(left, self.out), v2(right, self.out), RIM, self.h - RIM, self.h);
        let h = self.h - 2. * RIM;
        let w = rng.range(2., 3.4).min(wall.len * 0.66);
        let u0 = if rng.chance(0.6) { wall.len * 0.12 } else { (wall.len - w) / 2. };
        let u1 = u0 + w;
        b.rect(&wall, [0., u0, 0., h], 0., M::Board, seed + 0.5, SKIN);
        b.rect(&wall, [u1, wall.len, 0., h], 0., M::Board, seed + 0.6, SKIN);
        b.window(&wall, [u0, u1, 0., h], 0.95, rng.unit(), self.kind, HOLE);
        if self.kind == pane::RED {
            b.light(left + u0 + w / 2., self.h / 2., self.out + 0.3, bright(RED, 9.), 9., 1);
        }
    }

    /// A terrace behind a parapet, sometimes with a railing, sometimes planted.
    fn roof(&self, b: &mut Builder, rng: &mut Rng, corners: &[Corner], seed: f64) {
        let (half, h) = (self.w / 2., self.h);
        let shrink = |c: &Corner| corner(c.at.x * 0.94, if c.at.y > 0. { c.at.y - 0.35 } else { c.at.y });
        let inner: Vec<Corner> = corners.iter().map(shrink).collect();
        let open = Loft { open: true, ..LOFT };
        b.loft((corners, h), (&inner, h + 0.01), M::Cast, seed, Loft { e: [1., 1.], ..open });
        b.cap(&inner, h - SUNK, true, M::Pebble, seed, 1., 1.);
        let inside = inside_out(&inner);
        b.loft((&inside, h - SUNK), (&inside, h), M::Cast, seed, open);
        if rng.chance(0.45) {
            for side in inner[1..inner.len() - 1].windows(2) {
                let (from, to) = (side[0].at, side[1].at);
                if from.distance(to) > 1.2 {
                    b.rail(from, to, h, 1.05);
                }
            }
        }
        if rng.chance(0.55) {
            self.terrace_plants(b, rng, half);
        }
    }

    fn terrace_plants(&self, b: &mut Builder, rng: &mut Rng, half: f64) {
        let ground = self.h - SUNK;
        let tree = rng.pick(&[Plant::Ficus, Plant::Ball, Plant::Cherry]);
        let x = rng.range(-0.3, 0.3) * half;
        let size = rng.range(0.55, 0.9);
        plant(b, rng, tree, [x, ground, self.out * 0.4], size);
        for _ in 0..3 {
            let at = [rng.range(-0.75, 0.75) * half, ground, self.out - rng.range(0.8, 1.4)];
            let size = rng.range(0.8, 1.2);
            plant(b, rng, Plant::Bush, at, size);
        }
        if rng.chance(0.6) {
            let at = [rng.range(-0.4, 0.4) * half, self.h, self.out - 0.05];
            b.prop(Kind::Trail, at, 0., rng.range(0.9, 1.4), rng.unit(), 1.);
        }
    }

    /// It slopes back to the wall, always darker and warmer than the sides.
    fn underside(&self, b: &mut Builder, rng: &mut Rng, corners: &[Corner], seed: f64) {
        let drop = rng.range(1., 2.4);
        let taper = |c: &Corner| corner(c.at.x * 0.8, if c.at.y > 0. { c.at.y * 0.18 } else { c.at.y });
        let lower: Vec<Corner> = corners.iter().map(taper).collect();
        let skin = Loft { open: true, e: [0., 0.05], a: [0.55, 0.95], ..LOFT };
        b.loft((&lower, -drop), (corners, 0.), M::Soffit, seed, skin);
        b.cap(&lower, -drop, false, M::Soffit, seed, 0.6, 0.);
    }
}

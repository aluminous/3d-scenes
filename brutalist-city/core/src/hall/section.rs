//! The light in the cross-section of a hall. That is the same all along, so how the sky and the lamps light it, and how
//! walls, floors and ceilings pass that light on to each other, is worked out once.

use super::{DROP, EDGE, FLOOR, LAMPS, LAMPS_IN, LEVEL, OPENING, PARAPET, ROOF_LAMPS, SLAB, THICK, TOP, WALL, ceiling};
use crate::math::{TAU, Vec2, round, v2};

/// Light from the sky and from lamps.
pub type Light = [f64; 2];

/// A solid part of the cross-section, and how much of the light its faces pass on.
#[derive(Clone, Copy, Debug)]
struct Solid {
    min: Vec2,
    max: Vec2,
    albedo: f64,
}

#[derive(Clone, Copy, Debug)]
struct Lamp {
    at: Vec2,
    power: f64,
    reach: f64,
}

/// Where a ray meets a solid.
#[derive(Clone, Copy, Debug)]
struct Hit {
    distance: f64,
    solid: usize,
    /// Whether that is on its left or right face, not on the lower or upper one.
    sideways: bool,
}

/// The faces of a solid are cut into patches of this length.
const PATCH: f64 = 0.6;
/// The faces, in this order: left, right, bottom, top.
const FACING: [Vec2; 4] = [Vec2::NEG_X, Vec2::X, Vec2::NEG_Y, Vec2::Y];

/// How many rays look out from a surface, and how many all round.
const FAN: usize = 40;
const ROUND: usize = 48;

/// What a ray sees that hits nothing: the first two entries of `glow`.
const DARK: usize = 0;
const SKY: usize = 1;

pub struct Section {
    solids: Vec<Solid>,
    lamps: Vec<Lamp>,
    /// The light that comes from each patch. All patches of a face stand in a row that starts at `first`.
    glow: Vec<Light>,
    first: Vec<[usize; 4]>,
    /// Directions of rays, in the order of their angles and so that each counts the same: from a surface that faces
    /// along x, and all round.
    fan: [Vec2; FAN],
    round: [Vec2; ROUND],
}

/// To the nearest centimeter. The last digit of a sine must not decide whether a point is inside a wall.
fn centimeters(v: f64) -> f64 {
    round(v * 100.) / 100.
}

impl Section {
    pub fn solve() -> Self {
        let mut section = Self::new();
        let patches = section.patches();
        // light goes from patch to patch until next to nothing is left of it
        for _ in 0..7 {
            let arriving: Vec<Light> = patches.iter().map(|patch| section.average(&patch.sees)).collect();
            for (patch, [sky, lamps]) in patches.iter().zip(arriving) {
                section.glow[patch.index] = [patch.albedo * sky, patch.albedo * (lamps + patch.direct)];
            }
        }
        section
    }

    fn new() -> Self {
        let solids = solids();
        let mut patches = 2;
        let mut first = Vec::new();
        for solid in &solids {
            first.push([0, 1, 2, 3].map(|face| {
                let start = patches;
                patches += (length(solid, face) / PATCH).ceil() as usize;
                start
            }));
        }
        let mut glow = vec![[0.; 2]; patches];
        glow[SKY] = [0.6, 0.];
        let fan = std::array::from_fn(|k| {
            let s = (k as f64 + 0.5) / (FAN as f64 / 2.) - 1.;
            v2((1. - s * s).sqrt(), s)
        });
        let round = std::array::from_fn(|k| Vec2::from_angle((k as f64 + 0.5) / ROUND as f64 * TAU));
        Self { solids, lamps: lamps(), glow, first, fan, round }
    }

    /// Every patch that is not inside another solid, with all that it sees.
    fn patches(&self) -> Vec<Patch> {
        let mut patches = Vec::new();
        for (solid, first) in self.solids.iter().zip(&self.first) {
            for (face, normal) in FACING.into_iter().enumerate() {
                let length = length(solid, face);
                let corner = if face % 2 == 0 { solid.min } else { solid.max };
                let count = (length / PATCH).ceil() as usize;
                for k in 0..count {
                    let along = ((k as f64 + 0.5) * PATCH).min(length - 0.01);
                    let at =
                        if face < 2 { v2(corner.x, solid.min.y + along) } else { v2(solid.min.x + along, corner.y) };
                    let at = at + normal * 0.02;
                    if self.inside(at) || at.x.abs() > 14. || !(0. ..=20.).contains(&at.y) {
                        continue;
                    }
                    patches.push(Patch {
                        index: first[face] + k,
                        albedo: solid.albedo,
                        direct: self.direct(at, normal),
                        sees: self.look_out(at, normal),
                    });
                }
            }
        }
        patches
    }

    fn inside(&self, at: Vec2) -> bool {
        self.solids.iter().any(|solid| at.cmpgt(solid.min).all() && at.cmplt(solid.max).all())
    }

    /// Whether something is in the way between two points. What is close to the second does not count.
    fn blocked(&self, from: Vec2, to: Vec2) -> bool {
        let distance = (to - from).length();
        let inverse = inverse((to - from) / distance);
        self.solids.iter().any(|solid| solid.meet(from, inverse).is_some_and(|(near, _)| near < distance - 0.12))
    }

    /// What one sees from a surface, as indices into `glow`.
    fn look_out(&self, from: Vec2, normal: Vec2) -> [usize; FAN] {
        self.look(from, self.fan.map(|ray| normal.rotate(ray)), |way| {
            if way.dot(normal) <= 0. {
                return -1.;
            }
            (normal.perp_dot(way) / way.length() + 1.) * (FAN as f64 / 2.) - 0.5
        })
    }

    fn look_round(&self, from: Vec2) -> [usize; ROUND] {
        self.look(from, self.round, |way| way.to_angle() / TAU * ROUND as f64 - 0.5)
    }

    /// What all these rays see. `place` tells for any direction where it would stand among them.
    fn look<const N: usize>(&self, from: Vec2, rays: [Vec2; N], place: impl Fn(Vec2) -> f64) -> [usize; N] {
        let inverse = rays.map(inverse);
        let mut hits = [None::<Hit>; N];
        for (i, solid) in self.solids.iter().enumerate() {
            let mut meets = |k: usize| {
                let Some((distance, sideways)) = solid.meet(from, inverse[k]) else { return false };
                if hits[k].is_none_or(|hit| distance < hit.distance) {
                    hits[k] = Some(Hit { distance, solid: i, sideways });
                }
                true
            };
            // the rays that meet it stand side by side round the direction to its middle
            let n = N as i32;
            let middle = place((solid.min + solid.max) / 2. - from).floor() as i32;
            (1..=n).take_while(|k| meets((middle + k).rem_euclid(n) as usize)).count();
            (0..n).take_while(|k| meets((middle - k).rem_euclid(n) as usize)).count();
        }
        std::array::from_fn(|k| self.seen(from, rays[k], hits[k]))
    }

    /// What a ray sees, as an index into `glow`.
    fn seen(&self, from: Vec2, ray: Vec2, hit: Option<Hit>) -> usize {
        let Some(Hit { distance, solid, sideways }) = hit else {
            return if from.y + ray.y * 1e3 > TOP { SKY } else { DARK };
        };
        let at = from + ray * distance - self.solids[solid].min;
        let (face, along) =
            if sideways { (usize::from(ray.x <= 0.), at.y) } else { (2 + usize::from(ray.y <= 0.), at.x) };
        self.first[solid][face] + (along / PATCH) as usize
    }

    fn average(&self, seen: &[usize]) -> Light {
        let mut sum = [0.; 2];
        for &k in seen {
            sum[0] += self.glow[k][0];
            sum[1] += self.glow[k][1];
        }
        sum.map(|light| light / seen.len() as f64)
    }

    /// The light that falls straight from the lamps on a surface. They shine down in a cone.
    fn direct(&self, at: Vec2, normal: Vec2) -> f64 {
        const RIM: f64 = 0.45;
        let mut light = 0.;
        for lamp in &self.lamps {
            let way = lamp.at - at;
            let distance = way.length();
            if way.y < 0.05 || distance > lamp.reach {
                continue;
            }
            let ray = way / distance;
            let facing = ray.dot(normal);
            if facing <= 0. || ray.y < RIM || self.blocked(at, lamp.at) {
                continue;
            }
            light += facing * ((ray.y - RIM) / (1. - RIM)).powf(0.8) * lamp.power / (distance + 0.25);
        }
        light
    }

    /// The light on a small face at some point of the section. `normal` is shorter than 1 if the face looks along the
    /// hall more or less. On walls the light of the lamps is drawn elsewhere, so only on a `thing` that stands there it
    /// counts in full.
    pub fn at(&self, at: Vec2, normal: Vec2, thing: bool) -> Light {
        let from = self.outside(at, normal);
        let across = normal.length();
        let mut light = [0.; 2];
        if across > 0.3 {
            let normal = normal / across;
            light = self.average(&self.look_out(from, normal));
            if thing {
                light[1] += self.direct(from, normal);
            }
        }
        if across < 0.95 {
            let [sky, lamps] = self.average(&self.look_round(from));
            let share = across * across;
            light = [light[0] * share + sky * (1. - share), light[1] * share + (lamps + 0.02) * (1. - share)];
        }
        light
    }

    /// A free point near a surface: a little in front of it or, where that is inside something, next to that.
    fn outside(&self, at: Vec2, normal: Vec2) -> Vec2 {
        const IN_FRONT: [f64; 4] = [0.04, 0.18, 0.4, 0.8];
        // towards the middle of the hall, and up
        const BESIDE: [Vec2; 5] = [v2(-0.3, 0.3), v2(-0.3, -0.3), v2(-0.8, 0.5), v2(-1.4, 0.), v2(0., 0.9)];
        let side = if at.x > 0. { 1. } else { -1. };
        let in_front = IN_FRONT.iter().map(|&d| at + normal * d);
        let beside = BESIDE.iter().map(|&d| at + v2(d.x * side, d.y));
        let mut last = at;
        for point in in_front.chain(beside) {
            last = point;
            if !self.inside(point) {
                break;
            }
        }
        last
    }
}

/// For the slopes of a ray, without dividing by nothing.
fn inverse(ray: Vec2) -> Vec2 {
    let one = |v: f64| 1. / if v == 0. { 1e-9 } else { v };
    v2(one(ray.x), one(ray.y))
}

impl Solid {
    /// Where a ray meets it, and whether that is on its left or right face.
    fn meet(&self, from: Vec2, inverse: Vec2) -> Option<(f64, bool)> {
        let a = (self.min - from) * inverse;
        let b = (self.max - from) * inverse;
        let (near, far) = (a.min(b), a.max(b));
        let (enters, leaves) = (near.max_element(), far.min_element());
        (enters < leaves && enters > 1e-4).then_some((enters, near.x > near.y))
    }
}

/// A piece of a face, for working out the light.
struct Patch {
    /// Its place in `glow`.
    index: usize,
    albedo: f64,
    /// The light that falls on it straight from the lamps.
    direct: f64,
    sees: [usize; FAN],
}

fn length(solid: &Solid, face: usize) -> f64 {
    let size = solid.max - solid.min;
    if face < 2 { size.y } else { size.x }
}

/// The floor, the back walls, the edge of the roof, and the galleries with their parapets.
fn solids() -> Vec<Solid> {
    let mut solids = Vec::new();
    let mut add = |[x0, x1]: [f64; 2], [y0, y1]: [f64; 2], albedo: f64| {
        let [x0, x1, y0, y1] = [x0, x1, y0, y1].map(centimeters);
        solids.push(Solid { min: v2(x0, y0), max: v2(x1, y1), albedo });
        if x0 > 0. {
            solids.push(Solid { min: v2(-x1, y0), max: v2(-x0, y1), albedo });
        }
    };
    add([-16., 16.], [-2., FLOOR], 0.3);
    add([WALL, 16.], [-2., 21.], 0.24);
    add([OPENING, 16.], [TOP, 21.], 0.42);
    for (edge, y) in EDGE.into_iter().zip(LEVEL) {
        add([edge + 0.1, WALL + 1.], [y - SLAB, y], 0.34);
        add([edge, edge + THICK], [y - SLAB - DROP, y + PARAPET], 0.5);
    }
    solids
}

/// A row along the back wall under every ceiling, another near the edge of every gallery, and strong ones in the roof.
fn lamps() -> Vec<Lamp> {
    let mut lamps = Vec::new();
    for story in 0..4 {
        let y = ceiling(story) - 0.05;
        for side in [1., -1.] {
            for o in std::iter::once(LAMPS).chain(EDGE.get(story).map(|edge| edge + LAMPS_IN)) {
                lamps.push(Lamp { at: v2(side * o, y), power: 0.62, reach: 9. });
            }
        }
    }
    for side in [1., -1.] {
        lamps.push(Lamp { at: v2(side * ROOF_LAMPS, TOP - 0.45), power: 3.4, reach: 24. });
    }
    lamps
}

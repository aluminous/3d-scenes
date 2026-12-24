//! Rocks: the planes that cut them and the grain they split along. The shaders do the carving (`carve.wgsl`).

use crate::geometry::directions;
use crate::land::Land;
use crate::math::*;
use bytemuck::{Pod, Zeroable};

/// The most flat sides a rock can have, and the blocks it has cracked into. The shaders have the same.
pub const SIDES: usize = 26;
const BLOCKS: usize = 7;
/// How far flakes stand out at most, in mean radii (`rise` in `stone.wgsl`).
const PROUD: f64 = 0.1;
/// How many loose stones there are, each lying about in many poses.
pub const LOOSE: usize = 8;

/// How a rock splits.
#[derive(Clone, Copy)]
pub struct Grain {
    /// Directions along the beds and across them.
    pub along: V3,
    pub across: V3,
    /// Size of a flake: length, thickness, width.
    pub flake: V3,
    /// How far flakes stand out from one another, in thicknesses, and how unevenly they lie.
    pub relief: f64,
    pub tilt: f64,
    /// Depth of the cracks between blocks and how far blocks have slipped, in mean radii.
    pub crack: f64,
    pub step: f64,
}

pub const GRAIN: Grain = Grain {
    along: [1., 0., 0.],
    across: [0., 1., 0.],
    flake: [1.; 3],
    relief: 0.62,
    tilt: 0.72,
    crack: 0.05,
    step: 0.16,
};

/// What the shaders need to carve and paint a stone (`stone.wgsl`).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Carving {
    sides: [[f32; 4]; SIDES],
    /// Where the blocks sit, and how proud.
    blocks: [[f32; 4]; BLOCKS],
    /// Size of a flake, seed.
    flake: [f32; 4],
    /// Mean radius, relief, tilt, depth of the cracks.
    relief: [f32; 4],
    /// Turns a direction into the frame of the grain.
    grain: [[f32; 4]; 3],
}

pub struct Stone {
    /// Flat sides: which way they face, and their distance from the middle.
    pub sides: Vec<[f64; 4]>,
    /// Mean radius, and the radius of a ball that holds it all.
    pub mean: f64,
    pub reach: f64,
    pub carving: Carving,
}

/// How far out the faces of a stone lie along `d`. A power of 32 keeps the edges sharp.
fn surface(sides: &[[f64; 4]], d: V3) -> f64 {
    let s: f64 = sides
        .iter()
        .map(|p| (d[0] * p[0] + d[1] * p[1] + d[2] * p[2]) / p[3])
        .filter(|&c| c > 0.)
        .map(|c| c.powi(32))
        .sum();
    s.powf(-1. / 32.)
}

fn side(n: V3, distance: f64) -> [f64; 4] {
    let n = mul(n, 1. / len(n));
    [n[0], n[1], n[2], distance]
}

impl Stone {
    pub fn new(sides: &[[f64; 4]], grain: &Grain, seed: i64) -> Self {
        let mut rng = Rng::new(seed * 977 + 5);
        let sides: Vec<_> = sides.iter().take(SIDES).map(|p| side([p[0], p[1], p[2]], p[3])).collect();
        let mean = directions(60).map(|d| surface(&sides, d)).sum::<f64>() / 60.;
        let most = directions(500).map(|d| surface(&sides, d)).fold(0., f64::max);
        // a corner may lie between those directions
        let reach = most * 1.12 + PROUD * mean;
        let l = norm(grain.along);
        let t = norm(sub(grain.across, mul(l, dot(l, grain.across))));
        let w = cross(l, t);
        let f = |v: [f64; 4]| v.map(|v| v as f32);

        let mut carving = Carving::zeroed();
        for (out, p) in carving.sides.iter_mut().zip(&sides) {
            *out = f([p[0] / p[3] * mean, p[1] / p[3] * mean, p[2] / p[3] * mean, 0.]);
        }
        let (s, c) = rng.angle().sin_cos();
        for (out, d) in carving.blocks.iter_mut().zip(directions(BLOCKS)) {
            let e = norm([
                d[0] * c - d[2] * s + rng.around(0.7),
                d[1] + rng.around(0.7),
                d[0] * s + d[2] * c + rng.around(0.7),
            ]);
            let r = surface(&sides, e) * (0.65 + rng.next() * 0.3);
            *out = f([e[0] * r, e[1] * r, e[2] * r, rng.around(grain.step) * mean]);
        }
        let [long, thin, wide] = grain.flake;
        carving.flake = f([long, thin, wide, seed as f64]);
        carving.relief = f([mean, grain.relief * thin, grain.tilt, grain.crack * mean]);
        carving.grain = std::array::from_fn(|i| f([l[i], t[i], w[i], 0.]));
        Self { sides, mean, reach, carving }
    }

    /// One of the loose stones: blunt, a little longer than wide, its grain at a slant.
    pub fn loose(model: usize) -> Self {
        let seed = 50 + model as i64;
        let mut rng = Rng::new(seed * 131 + 7);
        let e = [1., 0.50 + rng.next() * 0.22, 0.70 + rng.next() * 0.22];
        let sides: Vec<_> = directions(13)
            .map(|d| {
                let n = norm([d[0] + rng.around(0.7), d[1] + rng.around(0.5), d[2] + rng.around(0.7)]);
                side(n, len([n[0] * e[0], n[1] * e[1], n[2] * e[2]]) * (0.76 + rng.next() * 0.24))
            })
            .collect();
        let (s, c) = rng.around(1.1).sin_cos();
        let grain = Grain {
            along: [c, s, rng.around(0.5)],
            across: [-s, c, rng.around(0.8)],
            flake: [0.85, 0.26, 0.46],
            relief: 0.7,
            crack: 0.04,
            ..GRAIN
        };
        Self::new(&sides, &grain, seed)
    }
}

/// How a hewn block is shaped: how far its sides draw in toward the top, how much of each corner is gone,
/// how uneven its top is and its sides are.
#[derive(Clone, Copy)]
pub struct Hew {
    pub taper: f64,
    pub cut: f64,
    pub top: f64,
    pub bow: f64,
}

pub const HEW: Hew = Hew { taper: 0.12, cut: 0.80, top: 0.35, bow: 0.25 };

/// The sides of a block of rock in its own frame, x along, y up, z out, before it is turned. `a`, `b`, `c`: half its size.
pub fn hewn(rng: &mut Rng, [a, b, c]: V3, Hew { taper, cut, top, bow }: Hew) -> Vec<[f64; 4]> {
    let mut out = Vec::with_capacity(17);
    let mut put = |n: V3, k: f64| {
        let n = norm(n);
        out.push([n[0], n[1], n[2], (n[0].abs() * a + n[1].abs() * b + n[2].abs() * c) * k]);
    };
    for [x, z] in [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]] {
        put([x + rng.around(bow), taper + rng.around(taper), z + rng.around(bow)], 1.);
    }
    for [x, z] in [[1., 1.], [-1., 1.], [1., -1.], [-1., -1.]] {
        let n = [x / a + rng.around(0.3 / a), taper * 0.6 / a + rng.around(0.1 / a), z / c + rng.around(0.3 / c)];
        put(n, cut + rng.around(0.14));
    }
    put([rng.around(top), 1., rng.around(top)], 1.);
    put([top + rng.around(0.2), 1., rng.around(top)], 0.93 + rng.around(0.08));
    put([-top + rng.around(0.2), 1., 0.2 + rng.around(top)], 0.90 + rng.around(0.10));
    for [x, z] in [[1., 0.2], [-1., 0.3], [0.1, 1.], [0.6, 0.8], [-0.6, 0.8]] {
        put([x + rng.around(0.4), 0.9 + rng.around(0.5), z + rng.around(0.4)], cut + 0.02 + rng.around(0.10));
    }
    put([0.1, -1., 0.1], 1.);
    out
}

/// A place, a size and a turn as a matrix. x runs along the bedding, y across it: yaw turns it, dip lifts its far end, roll rocks it.
pub fn pose(at: V3, size: V3, yaw: f64, dip: f64, roll: f64) -> Mat4 {
    let ((sy, cy), (sz, cz), (sx, cx)) = (yaw.sin_cos(), dip.sin_cos(), roll.sin_cos());
    let x = mul([cy * cz, sz, -sy * cz], size[0]);
    let y = mul([-cy * cx * sz + sy * sx, cx * cz, sy * cx * sz + cy * sx], size[1]);
    let z = mul([cy * sx * sz + sy * cx, -sx * cz, -sy * sx * sz + cy * cx], size[2]);
    [x[0], x[1], x[2], 0., y[0], y[1], y[2], 0., z[0], z[1], z[2], 0., at[0], at[1], at[2], 1.].map(|v| v as f32)
}

/// A rock in its place.
pub struct Rock {
    pub at: V3,
    /// Mean radius, and how far it stands out of the ground.
    pub radius: f64,
    pub height: f64,
    /// 0 warm to 1 grey, and how much grows on it.
    pub tone: f64,
    pub moss: f64,
    pub kind: Kind,
}

pub enum Kind {
    /// One of a kind. `detail`: how finely it is carved.
    Hero { stone: Box<Stone>, detail: u32 },
    /// One of the loose stones.
    Loose { model: usize, size: V3, yaw: f64, dip: f64, roll: f64 },
}

impl Rock {
    pub fn hero(&self) -> Option<&Stone> {
        match &self.kind {
            Kind::Hero { stone, .. } => Some(stone),
            Kind::Loose { .. } => None,
        }
    }

    /// Distance from the flat sides of a rock that is one of a kind, negative inside, and which way the nearest one faces.
    pub fn gap(&self, stone: &Stone, p: V3) -> (f64, V3) {
        let q = sub(p, self.at);
        let mut best = (-1e9, [0.; 3]);
        for s in &stone.sides {
            let n = [s[0], s[1], s[2]];
            let d = dot(q, n) - s[3];
            if d > best.0 {
                best = (d, n);
            }
        }
        best
    }

    /// Of a rock that is one of a kind.
    pub fn new(land: &Land, at: V3, stone: Stone, tone: f64, moss: f64, detail: Option<u32>) -> Self {
        let radius = stone.mean;
        let detail = detail.unwrap_or(if radius > 0.9 {
            6
        } else if radius > 0.4 {
            5
        } else {
            4
        });
        let height = at[1] + radius - land.height(at[0], at[2]);
        Self { at, radius, height, tone, moss, kind: Kind::Hero { stone: Box::new(stone), detail } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stones_stay_within_their_reach() {
        let world = crate::world::World::new();
        let heroes = world.places.rocks.iter().filter_map(|r| r.hero());
        let loose: Vec<_> = (0..LOOSE).map(Stone::loose).collect();
        for stone in heroes.chain(&loose) {
            let most = directions(20000).map(|d| surface(&stone.sides, d)).fold(0., f64::max);
            // the relief lets it stand out a little farther
            assert!(most + PROUD * stone.mean <= stone.reach);
        }
    }
}

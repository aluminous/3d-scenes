//! Procedural tropical plants. Every leaf is real geometry: no alpha cards.
//!
//! Each generator takes a detail level `q` (0 = close-up, 1 = mid, 2 = low).
//! Lower detail keeps a share of the same leaves (see `kept`) and makes them
//! wider, so the plant holds its shape and its mass. The level for far away is
//! made from the last of these, see `FMesh::far`.
pub mod broad;
pub mod palm;
pub mod tree;
pub mod vine;
pub mod water;

use crate::mesh::*;
use crate::util::*;
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

shared_ids!(
    /// Foliage materials; their colours are the rows of `palette()`.
    m, "LOOK_",
    SHRUB = 0, PALM = 1, BANANA = 2, MONSTERA = 3, GRASS = 4, BRACT = 5, BARK = 6, DRY = 7, FERN = 8,
    IVY = 9, CORDYLINE = 10, CANOPY = 11, STEM = 12, TARO = 13, BLOSSOM = 14, HELICONIA = 15,
    PALM_TRUNK = 16, POTHOS = 17, NEST = 18, CROTON = 19, BIRD = 21, BUTTERFLY = 22, PINK = 23,
);

/// Per-material look: three colour stops, plus light transport numbers.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct LeafLook {
    /// rgb + vein style (0 none, 1 pinnate, 2 parallel, 3 banana, 4 radial, 5 taro).
    pub dark: [f32; 4],
    /// rgb + vein density.
    pub light: [f32; 4],
    /// rgb of the vein/midrib + vein strength.
    pub vein: [f32; 4],
    /// translucency, roughness, dry-edge amount, variegation.
    pub opt: [f32; 4],
}

pub fn palette() -> Vec<LeafLook> {
    let l = |dark: [f32; 3], light: [f32; 3], vein: [f32; 3], style: f32, dens: f32, vs: f32, opt: [f32; 4]| LeafLook {
        dark: [dark[0], dark[1], dark[2], style],
        light: [light[0], light[1], light[2], dens],
        vein: [vein[0], vein[1], vein[2], vs],
        opt,
    };
    let mut p =
        vec![l([0.05, 0.12, 0.03], [0.14, 0.26, 0.05], [0.2, 0.3, 0.1], 1.0, 7.0, 0.5, [0.8, 0.45, 0.2, 0.0]); 24];
    p[m::SHRUB as usize] =
        l([0.030, 0.092, 0.018], [0.115, 0.235, 0.035], [0.20, 0.32, 0.09], 1.0, 7.0, 0.55, [0.85, 0.42, 0.15, 0.0]);
    p[m::PALM as usize] =
        l([0.038, 0.098, 0.020], [0.150, 0.245, 0.038], [0.30, 0.34, 0.10], 2.0, 5.0, 0.45, [0.80, 0.36, 0.35, 0.0]);
    p[m::BANANA as usize] =
        l([0.055, 0.145, 0.022], [0.165, 0.310, 0.045], [0.34, 0.42, 0.14], 3.0, 46.0, 0.40, [1.00, 0.38, 0.45, 0.0]);
    p[m::MONSTERA as usize] =
        l([0.016, 0.062, 0.016], [0.062, 0.165, 0.030], [0.14, 0.25, 0.07], 1.0, 7.0, 0.60, [0.60, 0.28, 0.06, 0.0]);
    p[m::GRASS as usize] =
        l([0.055, 0.112, 0.020], [0.200, 0.285, 0.055], [0.24, 0.32, 0.09], 2.0, 3.0, 0.25, [0.80, 0.55, 0.30, 0.0]);
    p[m::BRACT as usize] =
        l([0.420, 0.030, 0.150], [0.780, 0.090, 0.330], [0.50, 0.04, 0.22], 1.0, 5.0, 0.35, [1.00, 0.60, 0.00, 0.0]);
    p[m::BARK as usize] =
        l([0.075, 0.058, 0.042], [0.230, 0.195, 0.150], [0.1, 0.1, 0.1], 0.0, 0.0, 0.0, [0.0, 0.88, 0.0, 0.0]);
    p[m::DRY as usize] =
        l([0.120, 0.060, 0.022], [0.360, 0.215, 0.080], [0.28, 0.17, 0.07], 1.0, 6.0, 0.35, [0.45, 0.72, 0.0, 0.0]);
    p[m::FERN as usize] =
        l([0.045, 0.125, 0.020], [0.175, 0.325, 0.050], [0.22, 0.36, 0.08], 1.0, 5.0, 0.35, [0.95, 0.52, 0.12, 0.0]);
    p[m::IVY as usize] =
        l([0.022, 0.072, 0.016], [0.092, 0.195, 0.034], [0.19, 0.31, 0.10], 4.0, 5.0, 0.65, [0.70, 0.38, 0.10, 0.0]);
    p[m::CORDYLINE as usize] =
        l([0.085, 0.014, 0.022], [0.380, 0.050, 0.085], [0.52, 0.14, 0.14], 2.0, 4.0, 0.40, [0.95, 0.34, 0.05, 0.0]);
    p[m::CANOPY as usize] =
        l([0.026, 0.078, 0.014], [0.112, 0.215, 0.032], [0.18, 0.28, 0.07], 1.0, 6.0, 0.35, [0.95, 0.44, 0.12, 0.0]);
    p[m::STEM as usize] =
        l([0.090, 0.130, 0.030], [0.260, 0.290, 0.075], [0.2, 0.2, 0.1], 0.0, 0.0, 0.0, [0.15, 0.50, 0.2, 0.0]);
    p[m::TARO as usize] =
        l([0.026, 0.092, 0.024], [0.092, 0.225, 0.046], [0.26, 0.38, 0.14], 5.0, 7.0, 0.65, [0.85, 0.40, 0.10, 0.0]);
    p[m::BLOSSOM as usize] =
        l([0.700, 0.520, 0.250], [0.860, 0.830, 0.740], [0.8, 0.62, 0.2], 1.0, 4.0, 0.2, [0.95, 0.60, 0.0, 0.0]);
    p[m::HELICONIA as usize] =
        l([0.460, 0.040, 0.014], [0.800, 0.180, 0.022], [0.82, 0.52, 0.08], 2.0, 3.0, 0.3, [0.70, 0.32, 0.0, 0.0]);
    p[m::PALM_TRUNK as usize] =
        l([0.090, 0.072, 0.054], [0.290, 0.250, 0.200], [0.1, 0.1, 0.1], 0.0, 0.0, 0.0, [0.0, 0.85, 0.0, 0.0]);
    p[m::POTHOS as usize] =
        l([0.035, 0.115, 0.020], [0.120, 0.265, 0.040], [0.50, 0.52, 0.16], 1.0, 6.0, 0.30, [0.90, 0.32, 0.05, 0.75]);
    p[m::NEST as usize] =
        l([0.050, 0.145, 0.022], [0.155, 0.310, 0.050], [0.06, 0.05, 0.03], 3.0, 26.0, 0.30, [0.95, 0.34, 0.12, 0.0]);
    p[m::CROTON as usize] =
        l([0.040, 0.085, 0.018], [0.560, 0.210, 0.030], [0.72, 0.42, 0.05], 1.0, 8.0, 0.95, [0.80, 0.32, 0.0, 0.35]);
    p[m::BIRD as usize] =
        l([0.60, 0.58, 0.55], [0.85, 0.84, 0.82], [0.2, 0.2, 0.2], 0.0, 0.0, 0.0, [0.35, 0.8, 0.0, 0.0]);
    p[m::BUTTERFLY as usize] =
        l([0.02, 0.10, 0.42], [0.06, 0.38, 0.85], [0.01, 0.01, 0.02], 1.0, 3.0, 0.8, [0.6, 0.35, 0.0, 0.0]);
    p[m::PINK as usize] =
        l([0.700, 0.190, 0.400], [0.880, 0.580, 0.700], [0.62, 0.20, 0.32], 1.0, 6.0, 0.25, [1.00, 0.55, 0.0, 0.0]);
    p
}

/// Choose by detail level.
fn q3<T: Copy>(q: usize, v: [T; 3]) -> T {
    v[q.min(2)]
}

/// The limbs a detail level keeps of the `all` that the finest one has: a share of
/// them, spread evenly, and never one that a finer level lacks. Each brings random
/// numbers of its own, so limb `i` grows the same way at every level.
fn kept(all: usize, share: f32, rng: &mut Rng) -> impl Iterator<Item = (usize, Rng)> + use<> {
    let seed = (rng.u32() as u64) << 32 | rng.u32() as u64;
    // counted from the last, which is mostly the outermost: it stays longest
    let rank = move |i: usize| ((all - 1 - i) as u32).reverse_bits() as f32 / 2f32.powi(32);
    (0..all).filter(move |i| rank(*i) < share).map(move |i| (i, Rng::new(seed ^ i as u64)))
}

/// How much of the wind's push a plant `tall` metres high takes at height `y`.
fn give(y: f32, tall: f32, power: f32) -> f32 {
    (y / tall).clamp(0.0, 1.0).powf(power)
}

/// A point on a drooping curve with its local frame.
#[derive(Clone, Copy)]
pub struct Node {
    pub p: Vec3,
    pub d: Vec3,
    pub n: Vec3,
}

/// The bare points of a curve.
fn line(curve: &[Node]) -> Vec<Vec3> {
    curve.iter().map(|n| n.p).collect()
}

/// Grow a curve that starts along `dir` and bends toward gravity by `droop`
/// radians in total. `power` > 1 pushes the bend toward the tip.
pub fn arch(base: Vec3, dir: Vec3, up: Vec3, len: f32, segs: usize, droop: f32, power: f32) -> Vec<Node> {
    let bow = Bow::new(dir, up);
    let bend = |t: f32| droop * t.powf(power);
    let mut p = base;
    (0..=segs)
        .map(|k| {
            let (t, dt) = (k as f32 / segs as f32, 1.0 / segs as f32);
            if k > 0 {
                p += bow.at(bend(t - 0.5 * dt), 0.0).0 * (len * dt);
            }
            let (d, side) = bow.at(bend(t), 0.0);
            Node { p, d, n: side.cross(d) }
        })
        .collect()
}

/// Interpolate a frame along a node list.
pub fn at(nodes: &[Node], t: f32) -> Node {
    let f = t.clamp(0.0, 1.0) * (nodes.len() - 1) as f32;
    let i = (f as usize).min(nodes.len() - 2);
    let k = f - i as f32;
    let (a, b) = (nodes[i], nodes[i + 1]);
    Node { p: a.p.lerp(b.p, k), d: a.d.lerp(b.d, k).normalize_or(a.d), n: a.n.lerp(b.n, k).normalize_or(a.n) }
}

pub fn wind(bend: f32, flutter: f32, phase: f32, bob: f32) -> Wind {
    Wind { bend, flutter, phase, bob }
}
pub fn tint(hue: f32, ao: f32, mat: u8, dry: f32) -> Tint {
    Tint { hue, ao, mat, dry }
}

/// Bark of a stem with radius `r`. In place of a hue the shader gets how many
/// times four metres it measures around, to fit the cracks.
fn bark(r: f32, ao: f32) -> Tint {
    tint(TAU * r / 4.0, ao, m::BARK, 0.0)
}

/// Direction from azimuth and elevation (radians).
pub fn dir_ae(az: f32, el: f32) -> Vec3 {
    vec3(az.cos() * el.cos(), el.sin(), az.sin() * el.cos())
}

pub const GOLDEN: f32 = 2.399_963_2;

/// A pinnate frond: palms and ferns both come from here.
#[derive(Clone, Copy)]
pub struct Frond {
    pub len: f32,
    /// Pairs of leaflets on the finest level, and the share of them kept here.
    pub pairs: (usize, f32),
    pub leaflet: f32,
    pub width: f32,
    pub arch: f32,
    pub arch_pow: f32,
    /// Leading part of the rachis without leaflets.
    pub bare: f32,
    /// Leaflet lift out of the frond plane (V shape), radians.
    pub vee: f32,
    pub ldroop: f32,
    pub fold: f32,
    pub rows: usize,
    pub segs: usize,
    pub stem_r: f32,
    pub stem_sides: usize,
    pub mat: u8,
    pub stem_mat: u8,
    /// Leaflet length at the base and at the tip relative to the longest one.
    pub taper: (f32, f32),
    /// Leaflet angle from the rachis at base and tip, degrees.
    pub angles: (f32, f32),
    pub ragged: f32,
    pub shape: Shape,
}

impl Default for Frond {
    fn default() -> Self {
        Frond {
            len: 2.0,
            pairs: (36, 1.0),
            leaflet: 0.5,
            width: 0.04,
            arch: 1.0,
            arch_pow: 1.5,
            bare: 0.18,
            vee: 0.35,
            ldroop: 0.35,
            fold: 0.45,
            rows: 3,
            segs: 10,
            stem_r: 0.016,
            stem_sides: 4,
            mat: m::PALM,
            stem_mat: m::STEM,
            taper: (0.55, 0.34),
            angles: (66.0, 24.0),
            ragged: 0.12,
            shape: Shape::Lance,
        }
    }
}

/// Wind and tone context for a whole frond.
#[derive(Clone, Copy)]
pub struct FrondCtx {
    pub bend0: f32,
    pub bend1: f32,
    pub phase: f32,
    pub hue: f32,
    pub ao0: f32,
    pub ao1: f32,
    pub dry: f32,
}

impl FMesh {
    pub fn frond(&mut self, base: Vec3, dir: Vec3, up: Vec3, f: &Frond, c: &FrondCtx, rng: &mut Rng) {
        let nodes = arch(base, dir, up, f.len, f.segs, f.arch, f.arch_pow);
        let path = line(&nodes);
        // the rachis and what sits on it move as one; the wave needs time to run along
        let ride = |t: f32| wind(lerp(c.bend0, c.bend1, t * t), 0.0, c.phase + 0.09 * f.len * t, t * t);
        if f.stem_sides >= 3 {
            self.stem(
                &path,
                |t| f.stem_r * (1.0 - 0.86 * t),
                f.stem_sides,
                |t, _| ride(t),
                |t| tint(c.hue * 0.6 + 0.3, lerp(c.ao0, c.ao1, t), f.stem_mat, c.dry),
                f.len,
            );
        }
        let peak = 0.38;
        let (pairs, share) = f.pairs;
        for (k, mut rng) in kept(pairs, share, rng) {
            let u = (k as f32 + 0.5) / pairs as f32;
            for side in [-1.0f32, 1.0] {
                if rng.chance(f.ragged * 0.25) {
                    continue;
                }
                let uj = (u + rng.s(0.35 / pairs as f32)).clamp(0.0, 1.0);
                let t = f.bare + (1.0 - f.bare) * uj;
                let nd = at(&nodes, t);
                let s = nd.d.cross(nd.n).normalize_or(perp(nd.d)) * side;
                let ang = lerp(f.angles.0, f.angles.1, uj.powf(1.15)).to_radians() + rng.s(f.ragged * 0.6);
                let prof = if uj < peak {
                    lerp(f.taper.0, 1.0, smoothstep(0.0, peak, uj))
                } else {
                    lerp(1.0, f.taper.1, ((uj - peak) / (1.0 - peak)).powf(1.7))
                };
                let vee = f.vee + rng.s(f.ragged * 0.8);
                let flat = nd.d * ang.cos() + s * ang.sin();
                let dir = flat * vee.cos() + nd.n * vee.sin();
                let upv = nd.n * vee.cos() - s * vee.sin() * 0.8;
                let broken = rng.chance(f.ragged * 0.3);
                let len = f.leaflet * prof * rng.r(0.9, 1.06) * if broken { 0.5 } else { 1.0 };
                let leaf = Leaf {
                    len,
                    width: f.width * (0.55 + 0.45 * prof),
                    fold: f.fold,
                    droop: f.ldroop * rng.r(0.65, 1.35),
                    twist: rng.s(0.35),
                    rows: f.rows,
                    shape: f.shape,
                };
                let w = ride(t);
                let ao = lerp(c.ao0, c.ao1, t);
                let hue = (c.hue + rng.s(0.14)).clamp(0.0, 1.0);
                let dry = (c.dry + if broken { 0.35 } else { 0.0 } + rng.f().powi(6) * 0.5).min(1.0);
                self.leaf(
                    nd.p + s * f.stem_r * (1.0 - 0.8 * t),
                    dir,
                    upv,
                    &leaf,
                    w,
                    Wind { flutter: 0.7, phase: w.phase + 0.06 * rng.f(), bob: w.bob + 0.06, ..w },
                    tint(hue, ao, f.mat, dry),
                    None,
                );
            }
        }
    }

    /// Low-poly sphere, used for fruit and buds.
    pub fn ball(&mut self, c: Vec3, r: f32, sides: usize, w: Wind, t: Tint) {
        let b = self.v.len() as u32;
        let rings = (sides / 2).max(3);
        for (n, uv) in sphere(rings, sides) {
            self.push(c + n * r, n, [uv[0], uv[1] / STEM_UV], w, t);
        }
        grid(&mut self.i, b, rings, sides);
    }
}

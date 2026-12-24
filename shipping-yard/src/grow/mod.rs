//! Procedural tropical plants. Every leaf is real geometry: no alpha cards.
//!
//! Each generator takes a detail level `q` (0 = close-up, 1 = mid, 2 = low).
//! Lower detail uses fewer, wider leaves so the silhouette keeps its mass. The
//! level for far away is made from the last of these, see `FMesh::far`.
pub mod broad;
pub mod palm;
pub mod tree;
pub mod vine;
pub mod water;

use crate::mesh::*;
use crate::util::*;
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

/// Foliage material ids; the colours live in `palette()` and are read by the shader.
pub mod m {
    pub const SHRUB: u8 = 0;
    pub const PALM: u8 = 1;
    pub const BANANA: u8 = 2;
    pub const MONSTERA: u8 = 3;
    pub const GRASS: u8 = 4;
    pub const BRACT: u8 = 5;
    pub const BARK: u8 = 6;
    pub const DRY: u8 = 7;
    pub const FERN: u8 = 8;
    pub const IVY: u8 = 9;
    pub const CORDYLINE: u8 = 10;
    pub const CANOPY: u8 = 11;
    pub const STEM: u8 = 12;
    pub const TARO: u8 = 13;
    pub const BLOSSOM: u8 = 14;
    pub const HELICONIA: u8 = 15;
    pub const PALM_TRUNK: u8 = 16;
    pub const POTHOS: u8 = 17;
    pub const NEST: u8 = 18;
    pub const CROTON: u8 = 19;
    pub const MOSS: u8 = 20;
    pub const BIRD: u8 = 21;
    pub const BUTTERFLY: u8 = 22;
    pub const PINK: u8 = 23;
    pub const COUNT: usize = 24;
}

/// Per-material look: three colour stops, plus light transport numbers.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct LeafLook {
    /// rgb + vein style (0 none, 1 pinnate, 2 parallel, 3 banana, 4 radial).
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
    let mut p = vec![l([0.05, 0.12, 0.03], [0.14, 0.26, 0.05], [0.2, 0.3, 0.1], 1.0, 7.0, 0.5, [0.8, 0.45, 0.2, 0.0]); m::COUNT];
    p[m::SHRUB as usize] = l([0.030, 0.092, 0.018], [0.115, 0.235, 0.035], [0.20, 0.32, 0.09], 1.0, 7.0, 0.55, [0.85, 0.42, 0.15, 0.0]);
    p[m::PALM as usize] = l([0.038, 0.098, 0.020], [0.150, 0.245, 0.038], [0.30, 0.34, 0.10], 2.0, 5.0, 0.45, [0.80, 0.36, 0.35, 0.0]);
    p[m::BANANA as usize] = l([0.055, 0.145, 0.022], [0.165, 0.310, 0.045], [0.34, 0.42, 0.14], 3.0, 46.0, 0.40, [1.00, 0.38, 0.45, 0.0]);
    p[m::MONSTERA as usize] = l([0.016, 0.062, 0.016], [0.062, 0.165, 0.030], [0.14, 0.25, 0.07], 1.0, 7.0, 0.60, [0.60, 0.28, 0.06, 0.0]);
    p[m::GRASS as usize] = l([0.055, 0.112, 0.020], [0.200, 0.285, 0.055], [0.24, 0.32, 0.09], 2.0, 3.0, 0.25, [0.80, 0.55, 0.30, 0.0]);
    p[m::BRACT as usize] = l([0.420, 0.030, 0.150], [0.780, 0.090, 0.330], [0.50, 0.04, 0.22], 1.0, 5.0, 0.35, [1.00, 0.60, 0.00, 0.0]);
    p[m::BARK as usize] = l([0.075, 0.058, 0.042], [0.230, 0.195, 0.150], [0.1, 0.1, 0.1], 0.0, 0.0, 0.0, [0.0, 0.88, 0.0, 0.0]);
    p[m::DRY as usize] = l([0.120, 0.060, 0.022], [0.360, 0.215, 0.080], [0.28, 0.17, 0.07], 1.0, 6.0, 0.35, [0.45, 0.72, 0.0, 0.0]);
    p[m::FERN as usize] = l([0.045, 0.125, 0.020], [0.175, 0.325, 0.050], [0.22, 0.36, 0.08], 1.0, 5.0, 0.35, [0.95, 0.52, 0.12, 0.0]);
    p[m::IVY as usize] = l([0.022, 0.072, 0.016], [0.092, 0.195, 0.034], [0.19, 0.31, 0.10], 4.0, 5.0, 0.65, [0.70, 0.38, 0.10, 0.0]);
    p[m::CORDYLINE as usize] = l([0.085, 0.014, 0.022], [0.380, 0.050, 0.085], [0.52, 0.14, 0.14], 2.0, 4.0, 0.40, [0.95, 0.34, 0.05, 0.0]);
    p[m::CANOPY as usize] = l([0.026, 0.078, 0.014], [0.112, 0.215, 0.032], [0.18, 0.28, 0.07], 1.0, 6.0, 0.35, [0.95, 0.44, 0.12, 0.0]);
    p[m::STEM as usize] = l([0.090, 0.130, 0.030], [0.260, 0.290, 0.075], [0.2, 0.2, 0.1], 0.0, 0.0, 0.0, [0.15, 0.50, 0.2, 0.0]);
    p[m::TARO as usize] = l([0.026, 0.092, 0.024], [0.092, 0.225, 0.046], [0.26, 0.38, 0.14], 5.0, 7.0, 0.65, [0.85, 0.40, 0.10, 0.0]);
    p[m::BLOSSOM as usize] = l([0.700, 0.520, 0.250], [0.860, 0.830, 0.740], [0.8, 0.62, 0.2], 1.0, 4.0, 0.2, [0.95, 0.60, 0.0, 0.0]);
    p[m::HELICONIA as usize] = l([0.460, 0.040, 0.014], [0.800, 0.180, 0.022], [0.82, 0.52, 0.08], 2.0, 3.0, 0.3, [0.70, 0.32, 0.0, 0.0]);
    p[m::PALM_TRUNK as usize] = l([0.090, 0.072, 0.054], [0.290, 0.250, 0.200], [0.1, 0.1, 0.1], 0.0, 0.0, 0.0, [0.0, 0.85, 0.0, 0.0]);
    p[m::POTHOS as usize] = l([0.035, 0.115, 0.020], [0.120, 0.265, 0.040], [0.50, 0.52, 0.16], 1.0, 6.0, 0.30, [0.90, 0.32, 0.05, 0.75]);
    p[m::NEST as usize] = l([0.050, 0.145, 0.022], [0.155, 0.310, 0.050], [0.06, 0.05, 0.03], 3.0, 26.0, 0.30, [0.95, 0.34, 0.12, 0.0]);
    p[m::CROTON as usize] = l([0.040, 0.085, 0.018], [0.560, 0.210, 0.030], [0.72, 0.42, 0.05], 1.0, 8.0, 0.95, [0.80, 0.32, 0.0, 0.35]);
    p[m::MOSS as usize] = l([0.040, 0.075, 0.016], [0.130, 0.180, 0.035], [0.1, 0.1, 0.05], 0.0, 0.0, 0.0, [0.4, 0.95, 0.1, 0.0]);
    p[m::BIRD as usize] = l([0.60, 0.58, 0.55], [0.85, 0.84, 0.82], [0.2, 0.2, 0.2], 0.0, 0.0, 0.0, [0.35, 0.8, 0.0, 0.0]);
    p[m::BUTTERFLY as usize] = l([0.02, 0.10, 0.42], [0.06, 0.38, 0.85], [0.01, 0.01, 0.02], 1.0, 3.0, 0.8, [0.6, 0.35, 0.0, 0.0]);
    p[m::PINK as usize] = l([0.700, 0.190, 0.400], [0.880, 0.580, 0.700], [0.62, 0.20, 0.32], 1.0, 6.0, 0.25, [1.00, 0.55, 0.0, 0.0]);
    p
}

/// A point on a drooping curve with its local frame.
#[derive(Clone, Copy)]
pub struct Node {
    pub p: Vec3,
    pub d: Vec3,
    pub n: Vec3,
}

/// Grow a curve that starts along `dir` and bends toward gravity by `droop`
/// radians in total. `power` > 1 pushes the bend toward the tip.
pub fn arch(base: Vec3, dir: Vec3, up: Vec3, len: f32, segs: usize, droop: f32, power: f32) -> Vec<Node> {
    let mut out = Vec::with_capacity(segs + 1);
    let mut d = dir.normalize_or(Vec3::Y);
    let mut side = d.cross(up).normalize_or(perp(d));
    let mut p = base;
    for k in 0..=segs {
        let t = k as f32 / segs as f32;
        out.push(Node { p, d, n: side.cross(d) });
        p += d * (len / segs as f32);
        let g = droop / segs as f32 * power * (t + 0.5 / segs as f32).powf(power - 1.0);
        let down = (Vec3::NEG_Y - d * d.dot(Vec3::NEG_Y)).normalize_or(Vec3::ZERO);
        d = (d * g.cos() + down * g.sin()).normalize_or(d);
        side = (side - d * side.dot(d)).normalize_or(perp(d));
    }
    out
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

/// Direction from azimuth and elevation (radians).
pub fn dir_ae(az: f32, el: f32) -> Vec3 {
    vec3(az.cos() * el.cos(), el.sin(), az.sin() * el.cos())
}

pub const GOLDEN: f32 = 2.399_963_2;

/// A pinnate frond: palms and ferns both come from here.
#[derive(Clone, Copy)]
pub struct Frond {
    pub len: f32,
    pub pairs: usize,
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
            pairs: 36,
            leaflet: 0.5,
            width: 0.04,
            arch: 1.1,
            arch_pow: 1.5,
            bare: 0.18,
            vee: 0.35,
            ldroop: 0.7,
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
        let path: Vec<Vec3> = nodes.iter().map(|n| n.p).collect();
        let bend = |t: f32| c.bend0 + (c.bend1 - c.bend0) * t * t;
        if f.stem_sides >= 3 {
            self.stem(
                &path,
                |t| f.stem_r * (1.0 - 0.86 * t),
                f.stem_sides,
                |t| wind(bend(t), 0.0, c.phase, t * t),
                |t| tint(c.hue * 0.6 + 0.3, lerp(c.ao0, c.ao1, t), f.stem_mat, c.dry),
                f.len,
            );
        }
        let peak = 0.38;
        for k in 0..f.pairs {
            let u = (k as f32 + 0.5) / f.pairs as f32;
            for side in [-1.0f32, 1.0] {
                if rng.chance(f.ragged * 0.25) {
                    continue;
                }
                let uj = (u + rng.s(0.35 / f.pairs as f32)).clamp(0.0, 1.0);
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
                let b = bend(t);
                let ph = c.phase + uj * 0.35 + rng.f() * 0.06;
                let ao = lerp(c.ao0, c.ao1, t);
                let hue = (c.hue + rng.s(0.14)).clamp(0.0, 1.0);
                let dry = (c.dry + if broken { 0.35 } else { 0.0 } + rng.f().powi(6) * 0.5).min(1.0);
                self.leaf(
                    nd.p + s * f.stem_r * (1.0 - 0.8 * t),
                    dir,
                    upv,
                    &leaf,
                    wind(b, 0.05, ph, t * t),
                    wind(b, 0.7, ph, (t * t + 0.06).min(1.0)),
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
        for i in 0..=rings {
            let th = PI * i as f32 / rings as f32;
            for j in 0..=sides {
                let ph = TAU * j as f32 / sides as f32;
                let n = vec3(th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin());
                self.push(c + n * r, n, [j as f32 / sides as f32, i as f32 / rings as f32], w, t);
            }
        }
        let s = sides as u32 + 1;
        for i in 0..rings as u32 {
            for j in 0..sides as u32 {
                let a = b + i * s + j;
                self.i.extend([a, a + 1, a + s + 1, a, a + s + 1, a + s]);
            }
        }
    }
}

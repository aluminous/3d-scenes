//! The flowers near enough to be modelled petal by petal. Farther ones are drawn by `flower.wgsl`, which picks them by the same rules.

use crate::camera::Frustum;
use crate::fields::stir;
use crate::land::*;
use crate::math::*;
use crate::textures::Lookup;
use crate::views::*;
use std::collections::HashMap;
use std::ops::Range;

/// Eight numbers to a flower: x, z, height, chance, size, tint, how far open, and for a lily the height
/// of the water. For the others the graphics card notes there how the wind bends them (`blooms.rs`).
pub type Flower = [f32; 8];

/// The triangles of poppies, daisies, buds and water lilies, and where each kind begins. Corners are counted along the stem, on
/// from petal to petal, and round what stands in the middle, as `bloom.wgsl` does.
pub fn triangles() -> (Vec<u16>, [Range<u32>; KINDS + 1]) {
    let mut index = Vec::new();
    // petals, and quads along and across each; rings in the middle
    let kinds = [[4, 5, 6, 3], [14, 3, 1, 3], [0, 0, 0, 6], [24, 4, 2, 3]].map(|[petals, along, across, rings]| {
        let first = index.len() as u32;
        let mut corner = 0;
        let mut grid = |along: u16, across: u16| {
            for (row, i) in (0..along).flat_map(|row| (0..across).map(move |i| (row, i))) {
                let a = corner + row * (across + 1) + i;
                let c = a + across + 1;
                index.extend([a, a + 1, c + 1, a, c + 1, c]);
            }
            corner += (along + 1) * (across + 1);
        };
        grid(12, 1);
        (0..petals).for_each(|_| grid(along, across));
        grid(rings, 8);
        first..index.len() as u32
    });
    (index, kinds)
}

/// Kinds of flower. The shaders have the same numbers (`bloom.wgsl`).
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Poppy,
    /// Or a cornflower, by its tint.
    Daisy,
    /// Or a seed head.
    Bud,
}
/// Water lilies come after these.
pub const KINDS: usize = 3;

/// The poppy field: x, z, radius. The shaders have the same (`places.wgsl`).
const DRIFT: V3 = [194.5, 168.8, 9.5];
/// Flowers are sown in squares this wide, this many to a square, and more where the poppy field is.
pub const SQUARE: f64 = 8.;
const SOWN: u32 = 220;
const THICK: u32 = 2000;

/// How many are sown in one square.
pub fn sown(i: i32, j: i32) -> u32 {
    let beside = |k: i32, c: f64| (f64::from(k) * SQUARE - c).max(0.).max(c - f64::from(k) * SQUARE - SQUARE);
    if hypot(beside(i, DRIFT[0]), beside(j, DRIFT[1])) < DRIFT[2] {
        THICK
    } else {
        SOWN
    }
}

/// Three numbers from 0 to 1. The shaders have the same (`rnd3`).
fn dice(x: i32, y: i32, z: i32) -> V3 {
    let start = |v: i32| (v as u32).wrapping_mul(1664525).wrapping_add(1013904223);
    stir([start(x), start(y), start(z)]).map(|v| f64::from(v) / 4294967295.)
}

/// Some are placed by hand in front of the low viewpoint: kind, degrees right of the view, metres away, height, size, tint,
/// how far open, chance.
#[rustfmt::skip]
const POSED: [(Kind, [f64; 7]); 22] = {
    use Kind::*;
    [
        (Poppy, [-17., 0.56, 0.60, 0.060, 0.30, 0.86, 0.10]), (Poppy, [-29., 0.95, 0.90, 0.056, 0.90, 0.66, 0.40]),
        (Poppy, [-7., 1.25, 0.86, 0.055, 0.50, 0.55, 0.23]), (Poppy, [20., 0.72, 0.735, 0.058, 0.20, 0.72, 0.70]),
        (Poppy, [29., 0.98, 1.02, 0.056, 0.95, 0.92, 0.83]), (Poppy, [11., 1.30, 1.10, 0.052, 0.40, 0.40, 0.35]),
        (Poppy, [36., 0.70, 0.52, 0.057, 0.60, 0.95, 0.52]), (Poppy, [3., 1.75, 0.74, 0.055, 0.10, 0.90, 0.61]),
        (Poppy, [-38., 0.75, 0.55, 0.055, 0.30, 0.80, 0.93]),
        (Bud, [-23., 0.70, 0.78, 0.032, 0.10, 1., 0.35]), (Bud, [15., 0.86, 0.90, 0.030, 0.20, 1., 0.55]),
        (Bud, [33., 0.90, 0.80, 0.031, 0.80, 1., 0.15]), (Bud, [-2., 0.95, 0.66, 0.031, 0.75, 1., 0.77]),
        (Bud, [-11., 1.5, 1.05, 0.030, 0.30, 1., 0.47]),
        (Daisy, [-5., 0.70, 0.44, 0.030, 0.10, 0.80, 0.27]), (Daisy, [2., 0.82, 0.50, 0.029, 0.90, 1., 0.77]),
        (Daisy, [-25., 0.62, 0.40, 0.029, 0.20, 0.90, 0.61]), (Daisy, [9., 0.66, 0.39, 0.028, 0.30, 0.70, 0.42]),
        (Daisy, [13., 0.95, 0.56, 0.029, 0.85, 1., 0.93]), (Daisy, [26., 0.74, 0.47, 0.030, 0.40, 0.95, 0.13]),
        (Daisy, [-34., 0.85, 0.56, 0.028, 0.95, 1., 0.31]), (Daisy, [-13., 0.90, 0.52, 0.029, 0.50, 0.85, 0.89]),
    ]
};

pub struct Flowers {
    noise: Lookup,
    mask: Lookup,
    /// Squares that have been looked at lately.
    beds: HashMap<(i32, i32), Vec<(Kind, Flower)>>,
}

impl Flowers {
    pub fn new(noise: Lookup, mask: Lookup) -> Self {
        Self { noise, mask, beds: HashMap::new() }
    }

    /// The lilies on the tarn.
    pub fn lilies(&self) -> Vec<Flower> {
        let mut rng = Rng::new(66);
        let mut out = Vec::new();
        for _ in 0..400 {
            if out.len() == 26 {
                break;
            }
            let [x, z] = on_shore(rng.angle(), -2.2 - rng.next() * 7.);
            let n = self.noise.at(x / 31. + 0.13, z / 31. + 0.13, 2) + 0.10 * self.noise.at(x / 6., z / 6., 0);
            if n < 0.57 {
                continue;
            }
            let (chance, size) = (rng.next(), 0.115 + rng.next() * 0.05);
            let (tint, open) = (rng.next(), 0.7 + rng.next() * 0.3);
            out.push([x, z, 0.015, chance, size, tint, open, TARN.y].map(|v| v as f32));
        }
        out
    }

    /// The flowers of one square.
    fn bed(&self, land: &Land, i: i32, j: i32) -> Vec<(Kind, Flower)> {
        let mut out = Vec::new();
        let noise = |x: f64, y: f64, channel: usize| self.noise.at(x, y, channel);
        for n in 0..sown(i, j) as i32 {
            let [rx, rz, pick] = dice(n + 31337, i + 4096, j * 8 + 32768);
            let (x, z) = ((f64::from(i) + rx) * SQUARE, (f64::from(j) + rz) * SQUARE);
            if x.abs() > HALF - 4. || z.abs() > HALF - 4. {
                continue;
            }
            let drift = sstep(DRIFT[2], DRIFT[2] * 0.45, hypot(x - DRIFT[0], z - DRIFT[1]));
            let mut kind = None;
            if n < SOWN as i32 {
                let red = noise(x / 31., z / 31., 2) * 0.6 + noise(x / 12. + 0.21, z / 12. + 0.21, 0) * 0.4;
                let white = noise(x / 31., z / 31., 0) * 0.55 + noise(x / 12. + 0.21, z / 12. + 0.21, 2) * 0.45;
                if pick < sstep(0.50, 0.64, red) * 0.75 {
                    kind = Some(Kind::Poppy);
                } else if pick > 1. - sstep(0.57, 0.72, white) * 0.45 {
                    kind = Some(Kind::Daisy);
                }
            }
            if kind.is_none() && drift > 0. && (pick * 7.13).fract() < drift * 0.85 {
                kind = Some(if (pick * 31.7).fract() < 0.66 { Kind::Poppy } else { Kind::Daisy });
            }
            let Some(kind) = kind else { continue };
            let mask = |channel| self.mask.at((x + HALF) / (2. * HALF), (z + HALF) / (2. * HALF), channel);
            if mask(0) * 8. < 1.5 || mask(1) * 4. < 0.4 || land.bare(x, z) {
                continue;
            }
            let [a, tint, e] = dice(n + 555, i + 9, j + 777);
            let height = (0.34 + 0.30 * a) * (0.7 + 0.6 * noise(x / 3.3, z / 3.3, 0)) * (1. + 0.35 * drift);
            let size = 0.026 * (0.7 + 0.6 * tint) * if kind == Kind::Poppy { 1.45 } else { 1. };
            let mut put = |kind, f: [f64; 8]| out.push((kind, f.map(|v| v as f32)));
            put(kind, [x, z, height, e, size, tint, 0.35 + 0.65 * a, 0.]);
            if kind == Kind::Poppy && (e * 13.7).fract() < 0.55 {
                let (x, z) = (x + (e - 0.5) * 0.24, z + (a - 0.5) * 0.24);
                let height = height * (0.80 + 0.35 * tint);
                put(Kind::Bud, [x, z, height, (e * 7.7).fract(), 0.030, (e * 3.3).fract(), 1., 0.]);
            }
        }
        out
    }

    /// All flowers within reach of the eye that may be in sight, by kind.
    pub fn gather(&mut self, land: &Land, eye: V3, frustum: &Frustum) -> [Vec<Flower>; KINDS] {
        const REACH: f64 = 7.3;
        let mut out: [Vec<Flower>; KINDS] = Default::default();
        if eye[1] - land.height(eye[0], eye[2]) > REACH {
            return out;
        }
        // the wind bends them by less than their height
        let seen = |f: &Flower| {
            let [x, z, height] = [f[0], f[1], f[2]].map(f64::from);
            frustum.ball([x, land.height(x, z) + height / 2., z], height * 1.4 + 0.1)
        };
        let v = &VIEWS[POPPIES];
        let posed = hypot(eye[0] - v.x, eye[2] - v.z) < 14.;
        let squares = |c: f64| ((c - REACH) / SQUARE).floor() as i32..=((c + REACH) / SQUARE).floor() as i32;
        if self.beds.len() > 90 {
            self.beds.clear();
        }
        for j in squares(eye[2]) {
            for i in squares(eye[0]) {
                if !self.beds.contains_key(&(i, j)) {
                    let bed = self.bed(land, i, j);
                    self.beds.insert((i, j), bed);
                }
                for (kind, f) in &self.beds[&(i, j)] {
                    let (x, z) = (f64::from(f[0]), f64::from(f[1]));
                    let near = (x - eye[0]).powi(2) + (z - eye[2]).powi(2) < 53.;
                    // room for those that are placed by hand
                    if near && !(posed && hypot(x - v.x, z - v.z) < 0.62) && seen(f) {
                        out[*kind as usize].push(*f);
                    }
                }
            }
        }
        if posed {
            for (kind, [right, d, height, size, tint, open, chance]) in POSED {
                let (s, c) = (v.yaw + right * PI / 180.).sin_cos();
                let f = [v.x + s * d, v.z - c * d, height, chance, size, tint, open, 0.];
                let f = f.map(|v| v as f32);
                if seen(&f) {
                    out[kind as usize].push(f);
                }
            }
        }
        out
    }
}

//! The island: height, ground cover and queries. The water grid shares its lattice.

use crate::noise::*;
use glam::{Vec2, Vec3, Vec4, vec2, vec3};

pub const LAND_N: usize = 1024;
pub const LAND_SIZE: f32 = 256.0;
pub const LAND_MIN: Vec2 = vec2(-128.0, -112.0);
/// Ground cover map resolution.
pub const COVER_N: usize = 512;

/// Water grid: 128 m of the cove, open sea on the far edge.
pub const SIM_SIZE: f32 = 128.0;
pub const SIM_MIN: Vec2 = vec2(-64.0, -112.0);
/// Still-water depth along the open edge.
pub const OFFSHORE: f32 = 7.0;

pub struct Terrain {
    /// Metres above still water, LAND_N squared, row major in z.
    pub height: Vec<f32>,
    /// Per texel: soil and undergrowth, rock, canopy shade, reef.
    pub cover: Vec<[u8; 4]>,
    /// Boulders the water has to go round: x, z, radius, height of the top.
    pub solids: Vec<Vec4>,
    /// Trunks and rocks a visitor has to walk round: x, z, radius.
    pub posts: Vec<Vec3>,
}

/// Rocky arms on either side: points with radius and crest height.
const EAST: [[f32; 4]; 5] =
    [[104.0, 48.0, 34.0, 21.0], [74.0, 14.0, 25.0, 17.0], [54.0, -16.0, 15.0, 12.0], [44.0, -36.0, 8.5, 6.0], [39.0, -47.0, 4.5, 1.6]];
const WEST: [[f32; 4]; 4] =
    [[-104.0, 46.0, 30.0, 12.0], [-72.0, 14.0, 19.0, 8.5], [-54.0, -8.0, 10.0, 4.6], [-46.0, -21.0, 5.0, 1.3]];

/// Signed distance into a rocky arm (positive inside) and its crest height there.
fn arm(p: Vec2, pts: &[[f32; 4]]) -> (f32, f32) {
    let (mut best, mut crest) = (-1e9f32, 0.0);
    for w in pts.windows(2) {
        let (a, b) = (vec2(w[0][0], w[0][1]), vec2(w[1][0], w[1][1]));
        let ab = b - a;
        let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
        let d = mix(w[0][2], w[1][2], t) - p.distance(a + ab * t);
        if d > best {
            best = d;
            crest = mix(w[0][3], w[1][3], t);
        }
    }
    (best, crest)
}

/// Distance inland from the waterline of the beach, before rocks.
pub fn inland(p: Vec2) -> f32 {
    let wob = 3.0 * fbm2(p * 0.021, 3, 11);
    let cusps = 0.55 * (p.x * std::f32::consts::TAU / 12.5 + 1.4 * fbm2(vec2(p.x * 0.04, 0.0), 2, 5)).cos();
    let body = {
        let q = (p - vec2(0.0, 72.0)) / vec2(112.0, 70.0);
        (1.0 - q.length()) * 70.0 / (0.55 + 0.45 * (q.normalize_or_zero().y).abs().max(0.3))
    };
    let near = smooth(16.0, 2.0, (body).abs());
    // the bay: sand curves out towards the rocks at both ends
    let bay = 7.5 * smooth(6.0, 46.0, p.x.abs()) * smooth(45.0, 15.0, p.y);
    body + wob + cusps * near + bay
}

/// Height, and how much of the ground is rock and how much the worn path. Noise is only made where it counts.
fn sample(p: Vec2) -> (f32, f32, f32) {
    let s = inland(p);
    let n1 = fbm2(p * 0.07, 3, 21);
    // beach: steep face, berm, then dunes
    let mut h = if s < 0.0 {
        let d = -s;
        // trough, sand bar with a rip channel, then the drop-off
        let rip = 1.0 - 0.95 * (-((p.x - 9.0 - 0.12 * d) / 6.0).powi(2)).exp();
        // the bar swings in and out along the shore and is not equally high everywhere
        let bar_at = 32.0 + 6.5 * (p.x * 0.108 + 0.7).sin() + 6.0 * fbm2(vec2(p.x * 0.03, 4.0), 2, 31);
        let crest = 1.05 + 0.75 * fbm2(vec2(p.x * 0.045, 9.0), 2, 33);
        let bar = crest * (-((d - bar_at) / 7.5).powi(2)).exp() * rip;
        let face = 0.105 * d.min(17.0) + 0.050 * (d - 17.0).clamp(0.0, 26.0) + 0.085 * (d - 43.0).max(0.0);
        let deep = OFFSHORE + 0.3 * n1;
        -smin(face, deep, 1.8) + bar + 0.10 * n1 * smooth(1.0, 8.0, d)
    } else {
        let face = 0.118 * s;
        let berm = 1.32 + 0.022 * (s - 11.0).max(0.0);
        smin(face, berm, 0.5) + 0.06 * n1 * smooth(4.0, 12.0, s)
    };
    // dunes and the wooded hill behind
    let dune = if s > 19.0 { smooth(19.0, 30.0, s) * (0.7 + 1.3 * fbm2(p * 0.055, 3, 41).max(-0.4)) } else { 0.0 };
    let hill = if s > 30.0 { 20.0 * smooth(30.0, 76.0, s) * (0.8 + 0.6 * fbm2(p * 0.024, 3, 51)) } else { 0.0 };
    // a worn path from the trees down to the sand
    let path = (-((p.x - 0.6 - 2.2 * (p.y * 0.12).sin()) / 2.6).powi(2)).exp() * smooth(12.0, 20.0, s) * smooth(60.0, 34.0, s);
    h += (dune + hill) * (1.0 - 0.55 * path);

    // rocky arms
    let mut rock = 0.0;
    for (k, pts) in [(0u32, &EAST[..]), (1, &WEST[..])] {
        // the bends below move a point by less than 12 m, which brings it closer by less than 16
        if arm(p, pts).0 < -32.0 {
            continue;
        }
        let q = p + vec2(fbm2(p * 0.045, 3, 61 + k), fbm2(p * 0.045, 3, 71 + k)) * 9.0;
        let (d, crest) = arm(q, pts);
        if d > -16.0 {
            let crag = ridge2(p * 0.075, 4, 81 + k);
            let steps = fbm2(p * 0.23, 3, 91 + k);
            let rise = if d > 0.0 { crest * (1.0 - (-d / (crest * 0.42 + 0.6)).exp()) } else { d * 0.95 };
            let mut top = rise * (0.72 + 0.55 * crag) + steps * 1.1 * smooth(-4.0, 2.0, d) - 0.7;
            // beds of harder stone stand out as ledges, dipping towards the sea
            let dip = top + 0.16 * p.y + 0.10 * p.x + 1.3 * fbm2(p * 0.09, 2, 95 + k);
            let bed = dip / 1.7;
            let step = bed.floor() + smooth(0.30, 0.78, bed.fract());
            top += (step - bed) * 1.7 * 0.62 * smooth(0.2, 2.5, top);
            top += (ridge2(p * 0.34, 3, 97 + k) - 0.55) * 1.0 * smooth(0.0, 3.0, top);
            let was = h;
            h = smax(h, top, 0.9);
            rock = f32::max(rock, smooth(0.05, 0.7, h - was) * smooth(-9.0, -1.0, d));
        }
    }
    // the far side of the island simply falls away
    let edge = (p - (LAND_MIN + LAND_SIZE * 0.5)).abs().max_element();
    h = mix(h, h.min(-OFFSHORE), smooth(116.0, 127.0, edge));
    (h, rock, path)
}

/// One row of the ground: heights, and cover without the shade. A function of its own because browsers run a loop as slow
/// code for as long as it lasts, and put the fast code to work when a function is called anew.
#[inline(never)]
fn row(z: f32, cell: f32, height: &mut [f32], cover: &mut [[u8; 4]]) {
    for (i, (h, c)) in height.iter_mut().zip(cover).enumerate() {
        let p = vec2(LAND_MIN.x + (i as f32 + 0.5) * cell, z);
        let (rock, path);
        (*h, rock, path) = sample(p);
        let s = inland(p);
        let ragged = if (12.0..32.0).contains(&s) { 5.0 * fbm2(p * 0.16, 3, 101) } else { 0.0 };
        let soil = smooth(17.0, 27.0, s + ragged) * (1.0 - 0.9 * path) * (1.0 - 0.6 * rock);
        let reef = if (-72.0..-9.0).contains(&s) {
            smooth(0.10, 0.34, fbm2(p * 0.062, 4, 111)) * smooth(-9.0, -20.0, s) * smooth(-72.0, -50.0, s)
        } else {
            0.0
        };
        *c = [soil, rock, 0.0, reef].map(|v| (v * 255.0) as u8);
    }
}

impl Terrain {
    pub fn build() -> Self {
        // evaluate every other texel, then interpolate: the shape has no finer features
        let n = COVER_N;
        let mut cover = vec![[0u8; 4]; n * n];
        let mut coarse = vec![0f32; n * n];
        let cell = LAND_SIZE / n as f32;
        for (j, (h, c)) in coarse.chunks_mut(n).zip(cover.chunks_mut(n)).enumerate() {
            row(LAND_MIN.y + (j as f32 + 0.5) * cell, cell, h, c);
        }
        // cubic interpolation, one axis at a time; samples sit a quarter cell either side of each source
        let w = |t: f32| {
            let (t2, t3) = (t * t, t * t * t);
            [-0.5 * t3 + t2 - 0.5 * t, 1.5 * t3 - 2.5 * t2 + 1.0, -1.5 * t3 + 2.0 * t2 + 0.5 * t, 0.5 * t3 - 0.5 * t2]
        };
        let (wa, wb) = (w(0.75), w(0.25));
        let pick = |i: usize| if i.is_multiple_of(2) { (i as i32 / 2 - 2, wa) } else { (i as i32 / 2 - 1, wb) };
        let hi = n as i32 - 1;
        let mut wide = vec![0f32; n * LAND_N];
        for j in 0..n {
            for i in 0..LAND_N {
                let (o, w) = pick(i);
                wide[j * LAND_N + i] = (0..4).map(|k| w[k] * coarse[j * n + (o + k as i32).clamp(0, hi) as usize]).sum();
            }
        }
        let mut height = vec![0f32; LAND_N * LAND_N];
        for j in 0..LAND_N {
            let (o, w) = pick(j);
            let rows = [0, 1, 2, 3].map(|k| (o + k).clamp(0, hi) as usize * LAND_N);
            for i in 0..LAND_N {
                height[j * LAND_N + i] = (0..4).map(|k| w[k] * wide[rows[k] + i]).sum();
            }
        }
        Self { height, cover, solids: vec![], posts: vec![] }
    }

    /// Bilinear height.
    pub fn at(&self, p: Vec2) -> f32 {
        let q = ((p - LAND_MIN) * (LAND_N as f32 / LAND_SIZE) - 0.5).clamp(Vec2::ZERO, Vec2::splat(LAND_N as f32 - 1.001));
        let (i, f) = (q.floor(), q.fract());
        let k = i.y as usize * LAND_N + i.x as usize;
        let h = &self.height;
        mix(mix(h[k], h[k + 1], f.x), mix(h[k + LAND_N], h[k + LAND_N + 1], f.x), f.y)
    }

    pub fn normal(&self, p: Vec2) -> Vec3 {
        let e = 0.3;
        let dx = self.at(p + vec2(e, 0.0)) - self.at(p - vec2(e, 0.0));
        let dz = self.at(p + vec2(0.0, e)) - self.at(p - vec2(0.0, e));
        vec3(-dx, 2.0 * e, -dz).normalize()
    }

    /// Ground cover at a point, 0..1 per channel.
    pub fn cover_at(&self, p: Vec2) -> [f32; 4] {
        let q = ((p - LAND_MIN) * (COVER_N as f32 / LAND_SIZE)).clamp(Vec2::ZERO, Vec2::splat(COVER_N as f32 - 1.0));
        self.cover[q.y as usize * COVER_N + q.x as usize].map(|v| v as f32 / 255.0)
    }

    pub fn on_ground(&self, x: f32, z: f32) -> Vec3 {
        vec3(x, self.at(vec2(x, z)), z)
    }

    /// Darken the canopy-shade channel under a crown.
    pub fn shade(&mut self, c: Vec2, radius: f32, amount: f32) {
        self.paint(c, radius, amount, 2);
    }

    /// Scatter leaf litter on the sand.
    pub fn litter(&mut self, c: Vec2, radius: f32, amount: f32) {
        self.paint(c, radius, amount, 0);
    }

    fn paint(&mut self, c: Vec2, radius: f32, amount: f32, channel: usize) {
        let k = COVER_N as f32 / LAND_SIZE;
        let q = (c - LAND_MIN) * k;
        let r = radius * k * 1.25;
        let (x0, x1) = ((q.x - r).max(0.0) as usize, ((q.x + r) as usize).min(COVER_N - 1));
        let (y0, y1) = ((q.y - r).max(0.0) as usize, ((q.y + r) as usize).min(COVER_N - 1));
        for y in y0..=y1.max(y0) {
            for x in x0..=x1.max(x0) {
                let d = vec2(x as f32 + 0.5, y as f32 + 0.5).distance(q) / r;
                let c = &mut self.cover[y * COVER_N + x][channel];
                let open = (1.0 - *c as f32 / 255.0) * (1.0 - amount * smooth(1.0, 0.25, d));
                *c = ((1.0 - open) * 255.0) as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cove_has_a_beach_and_open_edge() {
        let t = Terrain::build();
        // dry camp, wet offshore edge close to the depth the swell is tuned for
        assert!(t.at(vec2(-1.0, 12.0)) > 0.7);
        for x in [-60.0, -20.0, 0.0, 20.0, 60.0] {
            let h = t.at(vec2(x, SIM_MIN.y + 2.0));
            assert!((h + OFFSHORE).abs() < 0.8, "x {x}: {h}");
        }
        // the waterline crosses the middle of the beach near z = 0
        let z = (-20..20).map(|z| z as f32).find(|z| t.at(vec2(0.0, *z)) > 0.0).unwrap();
        assert!((-4.0..6.0).contains(&z), "waterline at {z}");
    }
}

//! The shapes of what lies around (`things.rs`): bent sheets, each of them closed. Lengths are in tiles. `z` points to the front.
//! What floats has its middle at the origin, everything else stands on `y` 0.

use crate::math::*;
use crate::things::What;
use std::ops::Range;

/// A corner: where it is, and where its surface looks, times 127. Behind that, which of the four colours of the thing it has.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Point {
    pub at: [f32; 3],
    pub up: [i8; 4],
}

/// The corners of all things, and which of them belong to which.
#[derive(Default)]
pub struct Shapes {
    pub points: Vec<Point>,
    pub indices: Vec<u32>,
    parts: Vec<(What, Range<u32>)>,
}

/// From one float of a rope to the next.
const FLOAT: f64 = 1.1;
const FLOATS: i32 = 130;

impl Shapes {
    pub fn new() -> Self {
        let mut s = Self::default();
        for what in What::ALL {
            let from = s.indices.len() as u32;
            match what {
                What::Duck => s.duck(),
                What::Ball => s.ball(),
                What::Ring => s.ring(2.55, 0.95, 0.88, |i| i8::from(i * 10 / 40 % 2 == 1)),
                What::Bed => s.bed(),
                What::Noodle => s.noodle(),
                What::Ladder => s.ladder(),
                What::Buoy => s.buoy(),
                What::Lounger => s.lounger(),
                What::Rope => s.rope(),
            }
            s.parts.push((what, from..s.indices.len() as u32));
        }
        s
    }
    /// The indices of one of them, or of the first `long` tiles of a rope.
    pub fn of(&self, what: What, long: f64) -> Range<u32> {
        let all = self.parts.iter().find(|p| p.0 == what).map_or(0..0, |p| p.1.clone());
        if what != What::Rope {
            return all;
        }
        let each = (all.end - all.start) / FLOATS as u32;
        all.start..all.start + each * (long / FLOAT).clamp(0., f64::from(FLOATS)) as u32
    }

    /// A bent sheet of so many pieces that closes around something. `at`: where its places are, for numbers from 0 to 1; the first
    /// of them goes around. `skin`: which colour each piece has.
    fn sheet(&mut self, [n, m]: [i32; 2], at: impl Fn(f64, f64) -> V3, skin: impl Fn(i32, i32) -> i8) {
        let first = self.points.len();
        let mut full = 0.;
        for j in 0..m {
            for i in 0..n {
                let colour = skin(i, j);
                let corners = [[0, 0], [1, 0], [1, 1], [0, 1]].map(|[a, b]| {
                    let (u, v) = (f64::from(i + a) / f64::from(n), f64::from(j + b) / f64::from(m));
                    // where it runs together in one point it still looks somewhere, a little beside that
                    let w = clamp(v, 0.004, 0.996);
                    let e = 1e-3;
                    let along = sub(at(u + e, w), at(u - e, w));
                    let up = sub(at(u, w + e), at(u, w - e));
                    (at(u, v), norm(cross(along, up)))
                });
                let [a, b, c, d] = corners.map(|c| c.0);
                full += dot(a, cross(b, c)) + dot(a, cross(c, d));
                let k = self.points.len() as u32;
                self.points.extend(corners.map(|(p, up)| {
                    let [x, y, z] = up.map(|v| (v * 127.).round() as i8);
                    Point { at: p.map(|v| v as f32), up: [x, y, z, colour] }
                }));
                self.indices.extend([0, 1, 2, 0, 2, 3].map(|i| k + i));
            }
        }
        // seen from inside? then the other way round
        if full < 0. {
            for p in &mut self.points[first..] {
                for v in &mut p.up[..3] {
                    *v = -*v;
                }
            }
            let last = self.indices.len() - (n * m * 6) as usize;
            for three in self.indices[last..].chunks_mut(3) {
                three.swap(1, 2);
            }
        }
    }
    /// A ball, or an egg. `half`: how wide, high and long it is, half of it.
    fn egg(&mut self, at: V3, half: V3, pieces: [i32; 2], skin: i8) {
        self.sheet(pieces, |u, v| add(at, on_egg(half, 1., u, v)), |_, _| skin);
    }
    /// A box with round edges.
    fn slab(&mut self, at: V3, half: V3, lean: f64, skin: i8) {
        let (sin, cos) = lean.sin_cos();
        let place = |u, v| {
            let [x, y, z] = on_egg(half, 0.22, u, v);
            add(at, [x, y * cos + z * sin, z * cos - y * sin])
        };
        self.sheet([16, 8], place, |_, _| skin);
    }
    /// A tube along a way in the plane that `flat` looks out of, with round ends. `r`: half as thick as it is, along the way.
    fn tube(&mut self, [n, m]: [i32; 2], flat: V3, way: impl Fn(f64) -> V3, r: impl Fn(f64) -> f64, skin: i8) {
        const END: f64 = 4.;
        let m = m + 2 * END as i32;
        let long = len(sub(way(0.5), way(0.4))) * 10.;
        let place = |u: f64, v: f64| {
            // the first few pieces are for the round end, the last few for the other one
            let j = v * f64::from(m);
            let (from, to) = (clamp(j / END, 0., 1.), clamp((f64::from(m) - j) / END, 0., 1.));
            let t = clamp((j - END) / (f64::from(m) - 2. * END), 0., 1.);
            let end = |s: f64| (s * PI / 2.).sin_cos();
            let ((wide, back), (wide2, back2)) = (end(from), end(to));
            let ahead = norm(sub(way(t + 1e-3), way(t - 1e-3)));
            let thick = r(t);
            // where the round end is, the place itself is not at the end of the way yet
            let on = (t * long + thick * (1. - back)).min(long - thick * (1. - back2)).max(0.);
            let t = if j < END || j > f64::from(m) - END { on / long } else { mix(thick / long, 1. - thick / long, t) };
            let up = cross(ahead, flat);
            let (sin, cos) = (u * TAU).sin_cos();
            let thick = thick * wide.min(wide2);
            add(way(t), add(mul(flat, cos * thick), mul(up, sin * thick)))
        };
        self.sheet([n, m], place, |_, _| skin);
    }
    /// A ring of 40 pieces that lies flat. `flat`: how high it is, next to how thick.
    fn ring(&mut self, large: f64, small: f64, flat: f64, skin: impl Fn(i32) -> i8) {
        let place = |u: f64, v: f64| {
            let ((sin, cos), (up, out)) = ((u * TAU).sin_cos(), (v * TAU).sin_cos());
            let r = large + small * out;
            [sin * r, small * flat * up, cos * r]
        };
        self.sheet([40, 16], place, |i, _| skin(i));
    }

    fn ball(&mut self) {
        // six stripes from cap to cap
        let skin = |i: i32, j: i32| match i / 6 {
            _ if j == 0 || j == 17 => 0,
            1 => 1,
            3 => 2,
            5 => 3,
            _ => 0,
        };
        self.sheet([36, 18], |u, v| on_egg([1.35; 3], 1., u, v), skin);
    }

    /// Slices from the bottom up to the top of the head.
    fn duck(&mut self) {
        // how high, how wide, and how far it reaches to the front and to the back
        const SLICES: [[f64; 4]; 12] = [
            [-0.62, 0.02, 0.02, 0.02],
            [-0.55, 0.52, 0.62, 0.62],
            [-0.30, 0.90, 1.06, 1.10],
            [0.05, 1.02, 1.22, 1.32],
            [0.38, 0.92, 1.18, 1.40],
            [0.62, 0.62, 1.12, 0.95],
            [0.78, 0.50, 1.10, 0.02],
            [0.98, 0.62, 1.30, 0.02],
            [1.28, 0.74, 1.42, 0.06],
            [1.60, 0.62, 1.30, 0.04],
            [1.84, 0.34, 1.02, -0.26],
            [1.93, 0.02, 0.70, -0.66],
        ];
        let slice = |v: f64| -> [f64; 4] {
            let x = clamp(v, 0., 1.) * 11.;
            let i = (x.floor() as usize).min(10);
            let t = x - i as f64;
            let at = |i: isize, k: usize| SLICES[i.clamp(0, 11) as usize][k];
            let i = i as isize;
            // a smooth line through all of them
            std::array::from_fn(|k| {
                let [a, b, c, d] = [i - 1, i, i + 1, i + 2].map(|i| at(i, k));
                b + 0.5 * t * (c - a + t * (2. * a - 5. * b + 4. * c - d + t * (3. * (b - c) + d - a)))
            })
        };
        let place = |u: f64, v: f64| {
            let [y, wide, front, back] = slice(v);
            let (sin, cos) = (u * TAU).sin_cos();
            let (mid, half) = ((front - back) / 2., (front + back) / 2.);
            [wide.max(0.) * sin, y, mid + half * cos]
        };
        self.sheet([32, 44], place, |_, _| 0);
        // the tail points up
        let tail = |t: f64| [0., 0.12 + 0.72 * t * t, -0.72 - 1.02 * t];
        self.tube([16, 10], [1., 0., 0.], tail, |t| 0.52 * (1. - t).powf(0.8) + 0.06, 0);
        for side in [-1., 1.] {
            self.egg([0.84 * side, 0.22, -0.22], [0.26, 0.36, 0.78], [20, 12], 0);
            self.egg([0.44 * side, 1.44, 1.06], [0.11, 0.14, 0.11], [10, 8], 2);
        }
        self.egg([0., 1.23, 1.52], [0.36, 0.10, 0.42], [20, 10], 1);
        self.egg([0., 1.09, 1.46], [0.30, 0.08, 0.34], [20, 10], 1);
    }

    /// Six tubes side by side, and a pillow at the front.
    fn bed(&mut self) {
        let place = |u: f64, v: f64| {
            let on = 2. * v - 1.;
            // it is rounded towards both ends
            let end = (1. - on.abs().powi(14)).max(0.).powf(0.4);
            let (sin, cos) = (u * TAU).sin_cos();
            let x = sin.abs().powf(0.75).copysign(sin);
            let rib = 0.62 + 0.38 * (x * 3. * PI).sin().abs().powf(0.6);
            let pillow = sstep(0.62, 0.72, on);
            let seam = 1. - 0.45 * (-((on - 0.66) / 0.03).powi(2)).exp();
            let high = 0.42 * end * seam * mix(rib, 1.45, pillow);
            let y = cos.abs().powf(0.6).copysign(cos) * high;
            [x * 2.25 * mix(0.9, 1., end), y + 0.2 * pillow, on * 6. * mix(0.97, 1., end)]
        };
        let skin = |i: i32, j: i32| {
            let x = ((f64::from(i) + 0.5) / 72. * TAU).sin();
            let x = x.abs().powf(0.75).copysign(x);
            let tube = ((x + 1.) * 3.).floor() as i32;
            if j >= 40 {
                0
            } else {
                (tube.rem_euclid(2)) as i8
            }
        };
        self.sheet([72, 48], place, skin);
    }

    fn noodle(&mut self) {
        let way = |t: f64| {
            let z = (t - 0.5) * 10.;
            [0.9 * (1. - (z / 5.).powi(2)) - 0.5 + 0.18 * (z * 0.9).sin(), 0., z]
        };
        self.tube([12, 32], [0., 1., 0.], way, |_| 0.24, 0);
    }

    /// Two bent rails with steps between them. The edge of the pool is at `z` 0, and the floor at `y` 0, a tile above the water.
    fn ladder(&mut self) {
        let (r, up, down) = (1.15, 4.6, 11.4);
        let long = up + PI * r + down;
        for x in [-1.6, 1.6] {
            let way = |t: f64| {
                let s = t * long;
                if s < up {
                    [x, s, -1.3]
                } else if s < up + PI * r {
                    let (sin, cos) = ((s - up) / r).sin_cos();
                    [x, up + r * sin, -1.3 + r * (1. - cos)]
                } else {
                    [x, up - (s - up - PI * r), -1.3 + 2. * r]
                }
            };
            self.tube([12, 96], [1., 0., 0.], way, |_| 0.17, 0);
            self.egg([x, 0.03, -1.3], [0.42, 0.10, 0.42], [16, 8], 0);
        }
        for y in [-2.4, -4.2, -6.] {
            self.slab([0., y, -1.3 + 2. * r], [1.6, 0.08, 0.36], 0., 0);
        }
    }

    /// It hangs on a wall at `z` 0, with a line around it.
    fn buoy(&mut self) {
        let first = self.points.len();
        self.ring(1.8, 0.52, 0.8, |i| i8::from((i + 1) % 10 < 3));
        for k in 0..4 {
            let way = |t: f64| {
                let a = (f64::from(k) + 0.1 + t * 0.8) * PI / 2. + 0.08;
                let far = 2.24 + 0.34 * (t * PI).sin();
                [a.sin() * far, 0., a.cos() * far]
            };
            self.tube([8, 14], [0., 1., 0.], way, |_| 0.07, 2);
        }
        // upright
        for p in &mut self.points[first..] {
            let ([x, y, z], [a, b, c, skin]) = (p.at, p.up);
            (p.at, p.up) = ([x, -z, y + 0.42], [a, -c, b, skin]);
        }
    }

    /// Slats on two beams. The back is up.
    fn lounger(&mut self) {
        let lean = 0.62f64;
        let (sin, cos) = lean.sin_cos();
        let hinge = -1.4;
        let seat = 2.1;
        for x in [-2., 2.] {
            let beam = |t: f64| [x, seat, mix(hinge, 6., t)];
            self.tube([10, 4], [1., 0., 0.], beam, |_| 0.17, 0);
            let back = |t: f64| [x, seat + 5.4 * t * sin, hinge - 5.4 * t * cos];
            self.tube([10, 4], [1., 0., 0.], back, |_| 0.17, 0);
            for z in [5., -0.8] {
                let leg = |t: f64| [x, seat * (1. - t), z];
                self.tube([10, 3], [1., 0., 0.], leg, |_| 0.15, 0);
            }
            // what holds up the back
            let prop = |t: f64| [x, seat * (1. - t) + 1.9 * (1. - t), hinge - 2.9 + 1.1 * t];
            self.tube([10, 3], [1., 0., 0.], prop, |_| 0.12, 0);
        }
        for i in 0..10 {
            self.slab([0., seat + 0.2, hinge + 0.5 + 0.76 * f64::from(i)], [1.95, 0.07, 0.30], 0., 1);
        }
        for i in 0..7 {
            let on = 0.5 + 0.76 * f64::from(i);
            self.slab([0., seat + 0.2 * cos + on * sin, hinge + 0.2 * sin - on * cos], [1.95, 0.07, 0.30], lean, 1);
        }
    }

    /// Floats on a line, some red ones first.
    fn rope(&mut self) {
        for k in 0..FLOATS {
            let z = (f64::from(k) + 0.5) * FLOAT;
            let skin = match k {
                0..12 => 2,
                _ if k % 24 == 23 => 3,
                _ => (k / 3 % 2) as i8,
            };
            let place = |u: f64, v: f64| {
                let [x, y, on] = {
                    let [x, on, y] = on_egg([0.42, 0.48, 0.42], 0.35, u, v);
                    let r = x.hypot(y).max(1e-9);
                    // round the one way, and nearly square the other
                    let wide = (0.42f64).min(x.abs().max(y.abs()) * 1.2);
                    [(u * TAU).sin() * wide.min(r * 1.3), (u * TAU).cos() * wide.min(r * 1.3), on]
                };
                [x, y, z + on]
            };
            self.sheet([12, 6], place, |_, _| skin);
        }
    }
}

/// A place on a ball that is `half` as wide, high and long: around, and from the bottom up. `round`: 1 for a ball, less for a box.
fn on_egg(half: V3, round: f64, u: f64, v: f64) -> V3 {
    let part = |x: f64| x.abs().powf(round).copysign(x);
    let ((sin, cos), (up, out)) = ((u * TAU).sin_cos(), ((v - 0.5) * PI).sin_cos());
    [half[0] * part(sin) * part(out), half[1] * part(up), half[2] * part(cos) * part(out)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_is_seen_from_outside() {
        let s = Shapes::new();
        println!("{} corners, {} triangles", s.points.len(), s.indices.len() / 3);
        for what in What::ALL {
            let of = s.of(what, 1e9);
            assert!(!of.is_empty(), "{what:?}");
            let (mut area, mut wrong) = (0., 0.);
            for three in s.indices[of.start as usize..of.end as usize].chunks(3) {
                let [a, b, c] = [0, 1, 2].map(|i| s.points[three[i] as usize]);
                let at = [a, b, c].map(|p| p.at.map(f64::from));
                let face = cross(sub(at[1], at[0]), sub(at[2], at[0]));
                let up = [a, b, c].iter().fold([0.; 3], |sum, p| add(sum, [p.up[0], p.up[1], p.up[2]].map(f64::from)));
                area += len(face);
                assert!(at.iter().flatten().all(|v| v.is_finite()), "{what:?}");
                if dot(face, up) < 0. {
                    wrong += len(face);
                }
            }
            println!("{what:?}: {} triangles, {:.2} % look the wrong way", of.len() / 3, 100. * wrong / area);
            assert!(wrong < 0.01 * area, "{what:?}: {wrong} of {area}");
        }
    }
}

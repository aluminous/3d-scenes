//! In the air: the gulls' way round, hops from place to place, and the gulls themselves.

use crate::land::*;
use crate::math::*;
use crate::places::Places;

/// A closed way round: along the cliff, inside the stacks, over its edge and the hill, low across the tarn, down the river and
/// home over the fields. x, height, z.
#[rustfmt::skip]
const ROUTE: [V3; 28] = [
    [394., 8., 158.], [368., -5., 62.], [354., -9., -26.], [366., 1., -92.], [356., 28., -150.], [312., 54., -196.], [244., 74., -214.],
    [156., 88., -176.], [70., 100., -90.], [18., 99., 2.], [-52., 82., 66.], [-125., 62., 118.], [-200., 34., 180.], [-258., 14., 214.],
    [-300., 10.6, 223.], [-360., 15., 228.], [-450., 24., 250.], [-560., 30., 305.], [-622., 27., 380.], [-590., 26., 480.],
    [-490., 38., 560.], [-350., 50., 598.], [-190., 58., 560.], [-40., 56., 495.], [110., 50., 440.], [250., 42., 375.], [345., 30., 302.],
    [392., 18., 232.],
];
/// Metres a second.
pub const PACE: f64 = 15.;
/// Metres between the points of the finished route.
const STEP: f64 = 2.;

/// The same bearing, on the turn nearest to `to`.
pub fn near_turn(a: f64, to: f64) -> f64 {
    to + (a - to).sin().atan2((a - to).cos())
}

fn curve(a: V3, b: V3, c: V3, d: V3, t: f64) -> V3 {
    std::array::from_fn(|j| spline(a[j], b[j], c[j], d[j], t))
}

/// Where a camera is and where it looks. `roll`: how far it banks to the right.
#[derive(Clone, Copy, Default)]
pub struct Pose {
    pub at: V3,
    pub yaw: f64,
    pub pitch: f64,
    pub roll: f64,
}

pub struct Route {
    points: Vec<V3>,
}

impl Route {
    pub fn new() -> Self {
        let n = ROUTE.len();
        let mut fine = Vec::with_capacity(n * 60);
        for i in 0..n {
            for k in 0..60 {
                let p = |j: usize| ROUTE[(i + j) % n];
                fine.push(curve(p(n - 1), p(0), p(1), p(2), f64::from(k) / 60.));
            }
        }
        // walked in equal steps
        let mut points = vec![fine[0]];
        let mut left = STEP;
        for i in 0..fine.len() {
            let (mut a, b) = (fine[i], fine[(i + 1) % fine.len()]);
            let mut l = len(sub(b, a));
            while l >= left {
                a = lerp3(a, b, left / l);
                points.push(a);
                l -= left;
                left = STEP;
            }
            left -= l;
        }
        if len(sub(points[points.len() - 1], points[0])) < 1. {
            points.pop();
        }
        // rounded off, so that the bank of the turns grows and fades
        for _ in 0..3 {
            let n = points.len();
            points = (0..n)
                .map(|i| mul((0..19).fold([0.; 3], |s, k| add(s, points[(i + n + k - 9) % n])), 1. / 19.))
                .collect();
        }
        Self { points }
    }

    /// The point `s` metres along. It goes round for ever, backwards too.
    pub fn at(&self, s: f64) -> V3 {
        let n = self.points.len();
        let x = (s / STEP).rem_euclid(n as f64);
        let i = x as usize;
        let p = |j: usize| self.points[(i + j) % n];
        curve(p(n - 1), p(0), p(1), p(2), x - i as f64)
    }

    fn yaw(&self, s: f64) -> f64 {
        let (a, b) = (self.at(s - 6.), self.at(s + 6.));
        (b[0] - a[0]).atan2(a[2] - b[2])
    }

    /// Where the camera is, `s` metres along and `side` metres to the right.
    pub fn pose(&self, s: f64, side: f64) -> Pose {
        let (p, a, b) = (self.at(s), self.at(s - 5.), self.at(s + 20.));
        let yaw = (b[0] - a[0]).atan2(a[2] - b[2]);
        let turn = (near_turn(self.yaw(s + 18.), yaw) - near_turn(self.yaw(s - 18.), yaw)) / 36.;
        Pose {
            at: [p[0] + yaw.cos() * side, p[1], p[2] + yaw.sin() * side],
            yaw,
            pitch: (b[1] - a[1]).atan2(hypot(b[0] - a[0], b[2] - a[2])) * 0.6 - 0.13,
            roll: clamp((PACE * PACE * turn / 9.8).atan() * 0.85, -0.42, 0.42),
        }
    }

    /// How far along the point nearest to a place is.
    pub fn nearest(&self, x: f64, z: f64) -> f64 {
        let far = |p: &V3| (p[0] - x).powi(2) + (p[2] - z).powi(2);
        let i = (0..self.points.len()).min_by(|&a, &b| far(&self.points[a]).total_cmp(&far(&self.points[b])));
        i.unwrap_or(0) as f64 * STEP
    }
}

/// Going from one place to another by day: how much higher than the plain arc we must fly, so as to clear the ground and all that
/// stands on it, without a bump.
pub struct Hop([f64; Self::N + 1]);

impl Hop {
    const N: usize = 96;

    pub fn new(land: &Land, places: &Places, a: V3, b: V3, lift: f64) -> Self {
        let above = |p: V3| (p[1] - land.height(p[0], p[2])).min(3.);
        let (ha, hb) = (above(a), above(b));
        let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
        let d2 = if dx == 0. && dz == 0. { 1. } else { dx * dx + dz * dz };
        let step = d2.sqrt() / Self::N as f64;
        // what stands near the way: x, z, radius, height of its top
        let mut near = Vec::new();
        let mut put = |x: f64, z: f64, r: f64, top: f64| {
            let t = clamp(((x - a[0]) * dx + (z - a[2]) * dz) / d2, 0., 1.);
            if hypot(a[0] + dx * t - x, a[2] + dz * t - z) < r {
                near.push([x, z, r, top]);
            }
        };
        for r in places.rocks.iter().filter(|r| r.height > 1.) {
            let [x, y, z] = r.at;
            if hypot(x - a[0] - dx / 2., z - a[2] - dz / 2.) >= step * Self::N as f64 / 2. + 12. {
                continue;
            }
            match r.hero() {
                Some(stone) => {
                    let mut top = y + stone.reach;
                    while top > y && r.gap(stone, [x, top, z]).0 > 0. {
                        top -= 0.15;
                    }
                    put(x, z, stone.reach * 0.8 + 1.2 + step, top + 0.3);
                }
                None => put(x, z, r.radius + 1.2 + step, land.height(x, z) + r.height),
            }
        }
        for t in &places.trees {
            put(t.x, t.z, 5.5 * t.size + 1. + step, land.height(t.x, t.z) + 9.5 * t.size);
        }
        let more = std::array::from_fn(|i| {
            let k = i as f64 / Self::N as f64;
            let (x, z) = (a[0] + dx * k, a[2] + dz * k);
            let s = (PI * k).sin();
            let mut h = land.height(x, z) + mix(ha, hb, k) + (s * 4.).min(1.) * (1. + step * 3.).min(6.);
            if k > 0.02 && k < 0.98 {
                for o in near.iter().filter(|o| hypot(x - o[0], z - o[1]) < o[2]) {
                    h = h.max(o[3] + 1.3);
                }
            }
            (h - mix(a[1], b[1], k) - s * lift).max(0.)
        });
        // the highest within reach, then its mean, twice; the windows close toward the ends
        let window = |v: [f64; Self::N + 1], f: fn(&[f64]) -> f64| -> [f64; Self::N + 1] {
            std::array::from_fn(|i| {
                let w = i.min(Self::N - i).min(8);
                f(&v[i - w..=i + w])
            })
        };
        let highest = |v: &[f64]| v.iter().fold(f64::MIN, |a, &b| a.max(b));
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        Self(window(window(window(more, highest), mean), mean))
    }

    /// That height, `k` of the way along: a cubic through the stations, nothing at either end.
    pub fn at(&self, k: f64) -> f64 {
        let x = clamp(k * Self::N as f64, 0., Self::N as f64 - 0.0001);
        let i = x as i32;
        let (f, g) = (x - f64::from(i), 1. - x + f64::from(i));
        let e = |j: i32| match j {
            -1 => -self.0[1],
            j if j as usize > Self::N => -self.0[Self::N - 1],
            j => self.0[j as usize],
        };
        (g * g * g * e(i - 1)
            + (3. * f * f * f - 6. * f * f + 4.) * e(i)
            + (3. * g * g * g - 6. * g * g + 4.) * e(i + 1)
            + f * f * f * e(i + 2))
            / 6.
    }
}

/// Twelve numbers to a gull: place, size; heading, climb, bank, beat; how hard it beats, chance, turn of the head, nothing.
pub type Gull = [f32; 12];
/// The most that are drawn close to.
pub const GULLS: usize = 14;

/// Five keep us company in the air: metres to the right, up and ahead, size.
#[rustfmt::skip]
const MATES: [[f64; 4]; 5] =
    [[-1.9, -0.62, 4.4, 1.02], [2.7, 0.45, 6.0, 0.98], [-4.6, 1.3, 9.0, 1.0], [6.0, -1.2, 11.5, 1.03], [0.8, 2.0, 15., 0.97]];
/// Others wheel in the wind that the cliff throws up: where each one circles (x, height, z), how wide (east, south), how fast,
/// from where, and the wind it flies against. The first two hang in that wind instead, heads into it.
#[rustfmt::skip]
const RIDERS: [[f64; 8]; 8] = [
    [350.6, 12.3, 98.6, 1.5, 1.1, 0.31, 0.4, 7.], [348.2, 17.6, 91., 2.6, 1.6, -0.23, 2.2, 6.5], [351.2, 7.2, 87.5, 7., 7.5, 0.74, 5.2, 1.],
    [355., 12.4, 80., 11., 12., -0.56, 1.4, 1.2], [336., 19.5, 66., 11., 13., 0.47, 3.4, 1.4], [358., 3., 62., 12., 13., 0.52, 0.6, 1.2],
    [371., -7., 36., 14., 18., -0.44, 2.6, 1.2], [384., 9., 12., 17., 20., 0.36, 4.1, 1.4],
];

/// How one gull is to fly.
struct Flying {
    size: f64,
    /// How hard it beats its wings (0 glides), and how fast.
    effort: f64,
    rate: f64,
    chance: f64,
    head: f64,
    /// Metres a second it has to fly against to stay where it is.
    wind: f64,
}

/// The gulls that can be seen close to, `t` seconds in. `along`: how far along the route the camera is and how fast it goes,
/// if it is in the air.
pub fn gulls(route: &Route, t: f64, camera: V3, along: Option<(f64, f64)>) -> Vec<Gull> {
    let mut out = Vec::with_capacity(GULLS);
    let mut put = |place: &dyn Fn(f64) -> V3, g: Flying| {
        let p = place(0.);
        if len(sub(p, camera)) > 190. || out.len() == GULLS {
            return;
        }
        // which way it goes and how it turns, from where it was and will be
        let (a, b) = (place(-0.25), place(0.25));
        let v = add(mul(sub(b, a), 2.), [-0.86 * g.wind, 0., 0.51 * g.wind]);
        let pull = mul(add(add(a, b), mul(p, -2.)), 16.);
        let h = hypot(v[0], v[2]).max(1e-9);
        let side = (pull[0] * v[2] - pull[2] * v[0]) / h;
        let beat = (t * g.rate + g.chance * 7.) % TAU;
        let [heading, climb] = [v[0].atan2(-v[2]), v[1].atan2(h) * 0.8 + 0.03];
        let bank = clamp((-side / 9.8).atan(), -0.9, 0.9);
        out.push(
            [p[0], p[1], p[2], g.size, heading, climb, bank, beat, g.effort, g.chance, g.head, 0.].map(|v| v as f32),
        );
    };
    // beats its wings now and then
    let effort = |k: f64, p: f64, q: f64| sstep(q, q + 0.35, 0.5 + 0.5 * (t * k + p).sin());
    if let Some((s, pace)) = along {
        for (i, m) in MATES.iter().enumerate() {
            let k = i as f64;
            let place = |q: f64| {
                let t = t + q;
                let s = s + q * PACE * pace + m[2] + 1.3 * (t * 0.23 + k * 2.1).sin();
                let (p, yaw) = (route.at(s), route.yaw(s));
                let x = m[0] + 0.75 * (t * 0.31 + k * 1.7).sin() + 0.3 * (t * 0.83 + k).sin();
                let y = m[1] + 0.40 * (t * 0.47 + k * 2.6).sin() + 0.12 * (t * 1.3 + k).sin();
                [p[0] + yaw.cos() * x, p[1] + y, p[2] + yaw.sin() * x]
            };
            // and looks across at us
            let head = -0.75 * m[0].signum() * sstep(0.80, 0.95, (t * 0.29 + k * 2.9).sin());
            let effort = effort(0.37 + k * 0.05, k * 2.3, 0.45) * 0.85;
            put(&place, Flying { size: m[3] * 1.06, effort, rate: 13.5 + k * 0.7, chance: k, head, wind: 0. });
        }
    }
    if hypot(camera[0] - 344., camera[2] - 30.) < 260. {
        for (i, r) in RIDERS.iter().enumerate() {
            let k = i as f64;
            let hangs = i < 2;
            let place = |q: f64| {
                let t = t + q;
                let a = t * r[5] + r[6];
                let bob = 1.6 * (a * 0.5 + r[6]).sin() + 0.6 * (t * 0.6 + k).sin();
                [r[0] + r[3] * a.cos(), r[1] + if hangs { 0.35 } else { 1. } * bob, r[2] + r[4] * a.sin()]
            };
            let head = if hangs { 0.7 * (t * 0.37 + k * 2.).sin() * sstep(0.2, 0.6, (t * 0.23 + k).sin()) } else { 0. };
            let effort = effort(0.43 + k * 0.04, k * 1.9, if hangs { 0.80 } else { 0.62 }) * 0.8;
            let size = 1.12 + k * 0.037 % 0.12;
            put(&place, Flying { size, effort, rate: 13. + k * 0.6, chance: k + 9., head, wind: r[7] });
        }
    }
    out
}

/// Eight numbers to a bird in the distance: place, size; heading, beat, how far it beats, tilt.
pub type Bird = [f32; 8];

/// Flocks that wheel far off, each on its own ring ahead of the viewer; its members drift inside it.
pub struct Flocks(Vec<Member>);

struct Member {
    flock: usize,
    offset: V3,
    phase: f64,
    pace: f64,
    size: f64,
}

impl Flocks {
    pub fn new() -> Self {
        let mut rng = Rng::new(8);
        let mut member = |i: usize| Member {
            flock: i % 3,
            offset: [rng.around(46.), rng.around(20.), rng.around(46.)],
            phase: rng.angle(),
            pace: 0.8 + rng.next() * 0.5,
            size: 0.85 + rng.next() * 0.4,
        };
        Self((0..58).map(&mut member).collect())
    }

    /// `t` seconds in.
    pub fn at(&self, t: f64) -> Vec<Bird> {
        // middle, radius and height of each ring, and which way round
        const RINGS: [[f64; 5]; 3] =
            [[-175., -120., 52., 92., 1.], [150., -90., 62., 96., -1.], [-10., -190., 95., 150., 1.]];
        self.0
            .iter()
            .map(|b| {
                let [x, z, radius, height, way] = RINGS[b.flock];
                let f = b.flock as f64;
                let [ox, oy, oz] = b.offset;
                let place = |t: f64| {
                    let a = t * (0.050 + 0.013 * f) * way * 1.6 + f * 2.1 + ox * 0.012;
                    [
                        x + a.cos() * (radius + ox * 0.5) + (t * 0.37 * b.pace + b.phase).sin() * 5.,
                        z + a.sin() * (radius * 0.8 + oz * 0.5) + (t * 0.31 * b.pace + b.phase).cos() * 5.,
                    ]
                };
                let (p, q) = (place(t), place(t + 0.25));
                let glide = sstep(0.1, 0.7, (t * 0.35 * b.pace + b.phase * 3.).sin() * 0.5 + 0.5);
                [
                    p[0],
                    height + oy + (t * 0.45 * b.pace + b.phase).sin() * 3.5,
                    p[1],
                    b.size * 1.5,
                    (p[0] - q[0]).atan2(q[1] - p[1]),
                    (t * (6.5 + b.pace * 2.) + b.phase) % TAU,
                    mix(0.12, 0.85, glide),
                    (t * 0.4 + b.phase).sin() * 0.35,
                ]
                .map(|v| v as f32)
            })
            .collect()
    }
}

//! Things made by hand: the jetty, the rowing boat, and the swing in the great oak.

use crate::geometry::{frame, Mesh};
use crate::land::{Land, TARN};
use crate::math::*;
use crate::rocks::pose;

/// What a piece is made of. The shaders have the same numbers (`craft.wgsl`).
#[derive(Clone, Copy)]
enum Stuff {
    OldWood,
    Wood,
    Rope,
    White,
    Blue,
}

/// A heap of boards, posts and ropes that ends up as one mesh.
/// Ten numbers to a corner: place, normal, along, across, chance, stuff.
struct Joiner {
    data: Vec<f32>,
    index: Vec<u32>,
    rng: Rng,
}

impl Joiner {
    fn new(seed: i64) -> Self {
        Self { data: vec![], index: vec![], rng: Rng::new(seed) }
    }

    fn corner(&mut self, p: V3, n: V3, uv: [f64; 2], chance: f64, stuff: Stuff) {
        let corner = [p[0], p[1], p[2], n[0], n[1], n[2], uv[0], uv[1], chance, f64::from(stuff as u8)];
        self.data.extend(corner.map(|v| v as f32));
    }

    fn corners(&self) -> u32 {
        self.data.len() as u32 / 10
    }

    fn face(&mut self, p: [V3; 4], uv: [[f64; 2]; 4], chance: f64, stuff: Stuff) {
        let n = norm(cross(sub(p[1], p[0]), sub(p[3], p[0])));
        let o = self.corners();
        for (p, uv) in p.into_iter().zip(uv) {
            self.corner(p, n, uv, chance, stuff);
        }
        self.index.extend([o, o + 1, o + 2, o, o + 2, o + 3]);
    }

    /// Its middle, then its three half axes, the longest first.
    fn board(&mut self, c: V3, x: V3, y: V3, z: V3, stuff: Stuff) {
        let s = self.rng.next();
        let p = |i: f64, j: f64, k: f64| add(add(c, mul(x, i)), add(mul(y, j), mul(z, k)));
        let (lx, ly, lz) = (len(x), len(y), len(z));
        for e in [-1., 1.] {
            self.face(
                [p(-1., e, e), p(1., e, e), p(1., e, -e), p(-1., e, -e)],
                [[-lx, lz], [lx, lz], [lx, -lz], [-lx, -lz]],
                s,
                stuff,
            );
            self.face(
                [p(-1., -e, e), p(1., -e, e), p(1., e, e), p(-1., e, e)],
                [[-lx, -ly], [lx, -ly], [lx, ly], [-lx, ly]],
                s + 0.2,
                stuff,
            );
            self.face(
                [p(e, -1., -e), p(e, 1., -e), p(e, 1., e), p(e, -1., e)],
                [[0., -lz], [0.05, -lz], [0.05, lz], [0., lz]],
                s + 0.4,
                stuff,
            );
        }
    }

    /// A round post or a rope, closed at its far end. `sides`: how many corners go round.
    fn pole(&mut self, points: &[V3], radius: impl Fn(usize) -> f64, stuff: Stuff, sides: u32) {
        let s = self.rng.next();
        let o = self.corners();
        let mut length = 0.;
        for (i, &p) in points.iter().enumerate() {
            if i > 0 {
                length += len(sub(p, points[i - 1]));
            }
            let (_, a, c) = frame(points, i);
            let r = radius(i);
            for j in 0..=sides {
                let w = f64::from(j) / f64::from(sides) * TAU;
                let n = add(mul(a, w.cos()), mul(c, w.sin()));
                self.corner(add(p, mul(n, r)), n, [length, w * r], s, stuff);
            }
        }
        let rings = points.len() as u32 - 1;
        for i in 0..rings {
            for j in 0..sides {
                let a = o + i * (sides + 1) + j;
                self.index.extend([a, a + 1, a + sides + 1, a + 1, a + sides + 2, a + sides + 1]);
            }
        }
        let (e, last) = (self.corners(), points[points.len() - 1]);
        self.corner(last, norm(sub(last, points[points.len() - 2])), [0., 0.], s, stuff);
        let b = o + rings * (sides + 1);
        for j in 0..sides {
            self.index.extend([e, b + j, b + j + 1]);
        }
    }

    fn mesh(self) -> Mesh {
        Mesh { data: self.data, index: self.index }
    }
}

/// Runs `length` metres along -z from the shore. y = 0 is the water.
fn jetty(length: f64) -> Mesh {
    let mut j = Joiner::new(5);
    let (w, h) = (0.62, 0.46);
    let stuff = Stuff::OldWood;
    let every = |from: f64, to: f64, step: f64| {
        std::iter::successors(Some(from), move |z| Some(z + step)).take_while(move |z| *z < to)
    };
    for z in every(0.1, length, 0.235) {
        let s = j.rng.around(0.05);
        let c = [j.rng.around(0.05), h + j.rng.next() * 0.012, -z];
        let x = [w + j.rng.next() * 0.07, 0., s];
        j.board(c, x, [0., 0.022, 0.], [s * 0.5, 0., 0.104], stuff);
    }
    for x in [-0.48, 0.48] {
        j.board([x, h - 0.09, -length / 2.], [0., 0., length / 2.], [0., 0.06, 0.], [0.045, 0., 0.], stuff);
        for z in every(0.7, length + 0.1, 2.35) {
            let t = h + if j.rng.next() < 0.4 { 0.52 + j.rng.next() * 0.2 } else { 0.07 };
            let post = [
                [x * 1.22, -1.7, -z],
                [x * 1.2 + j.rng.around(0.05), t * 0.4, -z],
                [x * 1.2 + j.rng.around(0.07), t, -z + j.rng.around(0.05)],
            ];
            j.pole(&post, |i| [0.075, 0.07, 0.062][i], stuff, 8);
        }
    }
    for z in every(0.7, length + 0.1, 2.35) {
        j.board([0., h - 0.2, -z], [0.62, 0., 0.], [0., 0.05, 0.], [0., 0., 0.035], stuff);
    }
    j.mesh()
}

/// A clinker-built rowing boat, bow toward -z, 3.5 m long. y = 0 is the water.
fn rowboat() -> Mesh {
    const L: f64 = 3.5;
    const N: usize = 16;
    const M: usize = 6;
    /// The hull at one place along it: where, half its width, height of the gunwale and of the keel.
    struct Rib {
        z: f64,
        w: f64,
        s: f64,
        k: f64,
    }
    let q2 = |x: f64| x * x;
    let rib = |i: f64| {
        let t = i / N as f64;
        let w =
            if t > 0.38 { (1. - q2((t - 0.38) / 0.62)).max(0.).powf(0.55) } else { 1. - 0.36 * q2((0.38 - t) / 0.38) };
        Rib {
            z: L * (0.5 - t),
            w: (0.66 * w).max(0.012),
            s: 0.30 + if t > 0.42 { 0.30 * q2((t - 0.42) / 0.58) } else { 0.10 * q2((0.42 - t) / 0.42) },
            k: -0.17 + if t > 0.7 { 0.42 * q2((t - 0.7) / 0.3) } else { 0. } + (0.15 - t).max(0.) * 0.4,
        }
    };
    let mut j = Joiner::new(8);
    // the planks of the sides and of the stern, outside and then inside
    for inside in [false, true] {
        let off = if inside { 0.03 } else { 0. };
        let point = |i: usize, k: usize, lap: f64| {
            let (q, a) = (rib(i as f64), k as f64 / M as f64);
            let x = (q.w * (a * PI / 2.).sin().powf(0.72) + lap - off).max(0.);
            [x, mix(q.k, q.s, a.powf(1.5)) + off * 0.6, q.z]
        };
        let lap = if inside { 0. } else { 0.014 };
        for k in 0..M {
            let chance = 0.13 * k as f64 + 0.31 + if inside { 0.5 } else { 0. };
            let stuff = match (inside, k) {
                (true, _) => Stuff::Wood,
                (false, k) if k == M - 1 => Stuff::Blue,
                _ => Stuff::White,
            };
            let [[x, low, z], [x2, high, _]] = [k, k + 1].map(|k| point(0, k, 0.));
            let (x, z) = (x.max(0.01), z - off);
            let stern = [[-x, low, z], [x, low, z], [x2, high, z], [-x2, high, z]];
            j.face(stern, [[-x, 0.], [x, 0.], [x2, 0.13], [-x2, 0.13]], chance + 0.2, stuff);
            for i in 0..N {
                for e in [-1., 1.] {
                    let p = [point(i, k, lap), point(i + 1, k, lap), point(i + 1, k + 1, 0.), point(i, k + 1, 0.)]
                        .map(|p| [p[0] * e, p[1], p[2]]);
                    let (x, y) = (i as f64 / N as f64 * L, (i + 1) as f64 / N as f64 * L);
                    j.face(p, [[x, 0.], [y, 0.], [y, 0.13], [x, 0.13]], chance, stuff);
                }
            }
        }
    }
    // stem, keel, gunwales, thwarts, floor, oars
    let wood = Stuff::Wood;
    let (a, b) = (rib(0.), rib(N as f64));
    j.board(
        [0., (b.s + b.k) / 2. + 0.03, b.z - 0.02],
        [0., (b.s - b.k) / 2. + 0.08, -0.03],
        [0., 0.02, 0.035],
        [0.022, 0., 0.],
        wood,
    );
    j.board([0., -0.175, 0.05], [0., 0., 1.25], [0., 0.035, 0.], [0.02, 0., 0.], wood);
    let across = |x: f64, y: f64| [a.w * x, a.s + y, a.z];
    j.pole(&[across(-1., 0.01), across(-0.5, 0.03), across(0.5, 0.03), across(1., 0.01)], |_| 0.024, wood, 6);
    for e in [-1., 1.] {
        let rail: Vec<V3> = (0..=N)
            .map(|i| {
                let q = rib(i as f64);
                [(q.w + 0.005) * e, q.s + 0.01, q.z]
            })
            .collect();
        j.pole(&rail, |_| 0.024, wood, 6);
    }
    for (t, y) in [(0.16, 0.17), (0.47, 0.19), (0.76, 0.23)] {
        let q = rib(t * N as f64);
        j.board([0., y, q.z], [q.w * 0.90, 0., 0.], [0., 0.016, 0.], [0., 0., 0.12], wood);
    }
    for i in -2..3 {
        j.board([f64::from(i) * 0.12, -0.07, 0.15], [0., 0., 1.15], [0., 0.01, 0.], [0.052, 0., 0.], wood);
    }
    for e in [-1., 1.] {
        let oar = [[e * 0.30, 0.24, 1.25], [e * 0.26, 0.27, 0.1], [e * 0.17, 0.36, -1.25]];
        j.pole(&oar, |i| [0.018, 0.018, 0.022][i], wood, 6);
        j.board([e * 0.31, 0.235, 1.42], [0.01 * e, -0.01, 0.22], [0., 0.006, 0.], [0.062, 0., 0.], wood);
    }
    j.mesh()
}

/// A plank on two ropes. The bough is at y = 0. `w`: half the distance between the ropes, `tilt`: how much higher the bough is
/// at one of them than in the middle.
fn swing(length: f64, w: f64, tilt: f64) -> Mesh {
    let mut j = Joiner::new(14);
    let rope = Stuff::Rope;
    for e in [-1., 1.] {
        let (x, y, low) = (e * w, e * tilt, e * w * 0.92);
        let hangs = [
            [x, y, 0.],
            [e * w * 0.98, -length * 0.5, 0.012 * e],
            [low, -length + 0.05, 0.],
            [low, -length - 0.05, 0.],
        ];
        j.pole(&hangs, |_| 0.021, rope, 6);
        // round the bough, and the knots
        let round: [V3; 11] = std::array::from_fn(|i| {
            let (s, c) = (i as f64 / 10. * TAU).sin_cos();
            [x + (i as f64 - 5.) * 0.004, y + 0.12 + c * 0.14, s * 0.14]
        });
        j.pole(&round, |_| 0.017, rope, 6);
        j.pole(&[[x, y - 0.02, 0.], [x, y - 0.14, 0.]], |_| 0.030, rope, 6);
        j.pole(&[[low, -length - 0.03, 0.], [low, -length - 0.10, 0.]], |_| 0.030, rope, 6);
    }
    j.board([0., -length, 0.], [w + 0.10, 0., 0.], [0., 0.024, 0.], [0., 0., 0.14], Stuff::Wood);
    j.mesh()
}

/// How a thing moves.
enum Motion {
    Still(Mat4),
    /// Rocks at its mooring.
    Boat,
    Swing {
        at: V3,
        yaw: f64,
        length: f64,
    },
}

pub struct Thing {
    pub mesh: Mesh,
    /// Radius of a ball round its origin that holds it all.
    pub reach: f64,
    motion: Motion,
}

impl Thing {
    fn new(mesh: Mesh, motion: Motion) -> Self {
        let far = |p: &[f32]| len([p[0], p[1], p[2]].map(f64::from));
        let reach = mesh.data.chunks_exact(10).map(far).fold(0f64, f64::max);
        Self { mesh, reach, motion }
    }

    /// Where it is, `t` seconds in, in this wind (0 to 1).
    pub fn pose(&self, t: f64, wind: f64) -> Mat4 {
        match self.motion {
            Motion::Still(m) => m,
            Motion::Boat => pose(
                [-302.2 + (t * 0.31).sin() * 0.05, TARN.y + (t * 0.9).sin() * 0.018, 230.1 + (t * 0.23).sin() * 0.06],
                [1.; 3],
                -0.21 + (t * 0.27).sin() * 0.035,
                (t * 0.8 + 1.).sin() * 0.022,
                (t * 1.1).sin() * 0.012,
            ),
            Motion::Swing { at, yaw, length } => {
                let beat = (0.035 + 0.14 * wind) * (t * (9.8 / length).sqrt()).sin();
                pose(at, [1.; 3], yaw, 0., beat + 0.05 * wind * (t * 0.61 + 1.).sin())
            }
        }
    }
}

/// `hang`: where the ropes of the swing go round the bough of the great oak.
pub fn things(land: &Land, hang: Option<[V3; 2]>) -> Vec<Thing> {
    let still = pose([JETTY.x, TARN.y, JETTY.z], [1.; 3], JETTY.yaw, 0., 0.);
    let mut out = vec![Thing::new(jetty(10.), Motion::Still(still)), Thing::new(rowboat(), Motion::Boat)];
    if let Some([a, b]) = hang {
        let at = lerp3(a, b, 0.5);
        let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
        let length = at[1] - land.height(at[0], at[2]) - 0.62;
        let mesh = swing(length, hypot(dx, dz) / 2., (b[1] - a[1]) / 2.);
        out.push(Thing::new(mesh, Motion::Swing { at, yaw: (-dz).atan2(dx), length }));
    }
    out
}

struct Jetty {
    x: f64,
    z: f64,
    yaw: f64,
}

/// Where the jetty begins and how it is turned.
const JETTY: Jetty = Jetty { x: -302.5, z: 237.3, yaw: -0.25 };
/// Height of its boards above the water.
pub const DECK: f64 = 0.48;

/// A point in the frame of the jetty: across it, and toward the shore.
fn from_jetty(x: f64, z: f64) -> [f64; 2] {
    let (s, c) = JETTY.yaw.sin_cos();
    let (a, b) = (x - JETTY.x, z - JETTY.z);
    [a * c - b * s, a * s + b * c]
}

pub fn on_jetty(x: f64, z: f64) -> bool {
    let [u, v] = from_jetty(x, z);
    u.abs() < 0.55 && v < 0.9 && v > -9.9
}

/// Whoever walks on the jetty stops at its edge.
pub fn hold_on(x: f64, z: f64) -> [f64; 2] {
    let (s, c) = JETTY.yaw.sin_cos();
    let [u, v] = from_jetty(x, z);
    let (u, v) = (clamp(u, -0.54, 0.54), v.max(-9.86));
    [u * c + v * s + JETTY.x, v * c - u * s + JETTY.z]
}

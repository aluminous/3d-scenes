//! The islands off the headland: turf on their cliffs, stacks beside them, and a lighthouse.

use crate::country::{COPSE, HEDGE, PLANT};
use crate::geometry::{finish, Mesh};
use crate::land::SEA;
use crate::math::*;

/// What a corner is part of. The shader has the same numbers (`isle.wgsl`).
#[derive(Clone, Copy)]
enum Stuff {
    Turf,
    Rock,
    White,
    Red,
    Slate,
    Glass,
}

struct Isle {
    x: f64,
    z: f64,
    /// Half its size from west to east, and from north to south.
    size: [f64; 2],
    /// Metres above the sea: the crown of its turf, and about where its cliffs end. Round a small stack they may stand higher.
    top: f64,
    edge: f64,
    /// Where the crown is, as shares of its half sizes.
    peak: [f64; 2],
}

const fn isle([x, z]: [f64; 2], size: [f64; 2], top: f64, edge: f64, peak: [f64; 2]) -> Isle {
    Isle { x, z, size, top, edge, peak }
}

/// The first one bears the lighthouse: `LAMP` in `places.wgsl` is 30 metres above its crown. `land.rs` has the shoals round the three
/// large ones.
const ISLES: [Isle; 9] = [
    isle([640., -2500.], [120., 72.], 26., 14., [0., 0.]),
    isle([1030., -2060.], [255., 135.], 52., 25., [-0.34, -0.1]),
    isle([1400., -2125.], [230., 120.], 42., 19., [0.3, 0.]),
    isle([738., -2022.], [15., 12.], 27., 23., [0.2, 0.]),
    isle([706., -2040.], [9., 8.], 13., 11., [0., 0.]),
    isle([1206., -1990.], [11., 10.], 14., 12., [-0.2, 0.]),
    isle([497., -2478.], [13., 10.], 11., 9., [0., 0.]),
    isle([476., -2490.], [7., 6.], 6., 5., [0., 0.]),
    isle([776., -2470.], [11., 9.], 13., 11., [0.2, 0.]),
];

/// The stretch of sea where they are.
pub fn there(x: f64, z: f64) -> bool {
    x > 200. && z < -1700. && z > -3000.
}

impl Isle {
    /// Its shore in one direction, seen from its middle, and how high the edge of the cliff is there.
    fn shore(&self, way: f64) -> ([f64; 2], f64) {
        let (s, c) = way.sin_cos();
        let bend = |k: f64, seed: i32| noise(c * k + self.x, s * k + self.z, seed, 0) - 0.5;
        let r = 1. + 0.62 * bend(1.3, 121) + 0.34 * bend(3.4, 122) + 0.12 * bend(9., 123);
        let high = mix(0.45, 1.4, sstep(0.25, 0.75, bend(1.7, 124) + 0.5)) + 0.35 * bend(6., 125);
        ([c * self.size[0] * r, s * self.size[1] * r], self.edge * high)
    }

    /// The turf from the highest point (0) to the edge of the cliff (1).
    fn turf(&self, way: f64, out: f64) -> V3 {
        let i = 1. - out;
        // ridges and hollows run down from the highest point in curves
        let ([x, z], edge) = self.shore(way + 0.9 * i * (2.5 * out).sin());
        let o = 0.96 * out;
        let (x, z) =
            (self.x + self.peak[0] * self.size[0] * i + x * o, self.z + self.peak[1] * self.size[1] * i + z * o);
        let fold = (noise(x / 74., z / 74., 126, 0) - 0.5) * 0.42 + (noise(x / 27., z / 27., 127, 0) - 0.5) * 0.16;
        let y = mix(edge, self.top, (1. - out * out).powf(1.25)) + self.top * fold * 4. * out * (1. - out);
        [x, SEA + y, z]
    }

    /// The rock from the edge of the cliff (0) to below the water (1), and how many metres that is below the edge.
    fn cliff(&self, way: f64, down: f64) -> (V3, f64) {
        let ([x, z], edge) = self.shore(way);
        let from = self.turf(way, 1.);
        // buttresses, and gullies between them
        let (px, pz) = (self.x + x, self.z + z);
        let rib = (noise(px / 13., pz / 13., 128, 0) - 0.5) * 1.5 + (noise(px / 6., pz / 6., 129, 0) - 0.5) * 0.4;
        let out = down * (0.32 * edge * (1. + rib) + 1.5) / hypot(x, z);
        let fall = down * (edge + 3.);
        ([from[0] + x * out, SEA + edge - fall, from[2] + z * out], fall)
    }
}

/// Eight numbers to a corner: place, normal, what it is part of, metres below the edge of the cliff.
#[derive(Default)]
struct Maker {
    points: Vec<V3>,
    own: Vec<f32>,
    index: Vec<u32>,
}

impl Maker {
    fn corner(&mut self, p: V3, stuff: Stuff, below: f64) {
        self.points.push(p);
        self.own.extend([f32::from(stuff as u8), below as f32]);
    }

    /// Rings of `n` corners, from the middle outward and down.
    fn rings(&mut self, n: u32, stuff: Stuff, rings: &[f64], corner: impl Fn(f64, f64) -> (V3, f64)) {
        let first = self.points.len() as u32;
        for &ring in rings {
            for i in 0..n {
                let (p, below) = corner(f64::from(i) / f64::from(n) * TAU, ring);
                self.corner(p, stuff, below);
            }
        }
        for k in 0..rings.len() as u32 - 1 {
            for i in 0..n {
                let (a, b) = (first + k * n + i, first + k * n + (i + 1) % n);
                self.index.extend([a, b, a + n, b, b + n, a + n]);
            }
        }
    }

    /// Four corners, against the clock as seen from outside.
    fn face(&mut self, corners: [V3; 4], stuff: Stuff) {
        let o = self.points.len() as u32;
        for p in corners {
            self.corner(p, stuff, 0.);
        }
        self.index.extend([o, o + 1, o + 2, o, o + 2, o + 3]);
    }

    fn isle(&mut self, isle: &Isle) {
        let n = clamp(TAU * isle.size[0] / 3.2, 20., 330.) as u32;
        self.rings(n, Stuff::Turf, &[0., 0.2, 0.4, 0.58, 0.74, 0.87, 0.95, 1.], |way, out| (isle.turf(way, out), 0.));
        self.rings(n, Stuff::Rock, &[0., 0.12, 0.35, 0.62, 0.85, 1.], |way, down| isle.cliff(way, down));
    }

    /// Something turned on a lathe, whose foot is at `at`. Each ring: its radius and its height, from the top down.
    fn turned(&mut self, at: V3, stuff: Stuff, rings: &[[f64; 2]]) {
        for pair in rings.windows(2) {
            self.rings(20, stuff, &[0., 1.], |way, k| {
                let [r, y] = pair[k as usize];
                ([at[0] + way.cos() * r, at[1] + y, at[2] + way.sin() * r], 0.)
            });
        }
    }

    fn lighthouse(&mut self, at: V3) {
        // its tower gets thinner in a curve
        let r = |y: f64| 2.7 + 2.1 * (1. - y / 27.).powi(2);
        let bands = [
            (27., Stuff::White),
            (21.5, Stuff::Red),
            (15.5, Stuff::White),
            (9.5, Stuff::Red),
            (4., Stuff::White),
            (-3., Stuff::White),
        ];
        for w in bands.windows(2) {
            let middle = (w[0].0 + w[1].0) / 2.;
            self.turned(at, w[0].1, &[w[0].0, middle, w[1].0].map(|y| [r(y), y]));
        }
        // the gallery, the lamp behind its glass (see `ISLES`), and the roof
        self.turned(at, Stuff::Slate, &[[0., 28.2], [3.9, 28.2], [3.9, 27.2], [2.7, 26.6]]);
        self.turned(at, Stuff::Glass, &[[2., 31.8], [2., 28.2]]);
        self.turned(at, Stuff::Red, &[[0., 34.6], [0.35, 33.9], [1.7, 32.8], [2.5, 31.6], [0., 31.6]]);
    }

    /// The house of the keeper: `at` is the middle of its floor.
    fn house(&mut self, at: V3) {
        let (w, h, l) = (6.5, 4.6, 3.4);
        let p = |x: f64, y: f64, z: f64| [at[0] + x, at[1] + y, at[2] + z];
        let low = -3.;
        self.face([p(-w, low, l), p(w, low, l), p(w, h, l), p(-w, h, l)], Stuff::White);
        self.face([p(w, low, -l), p(-w, low, -l), p(-w, h, -l), p(w, h, -l)], Stuff::White);
        for e in [-1., 1.] {
            let side = [p(e * w, low, e * l), p(e * w, low, -e * l), p(e * w, h, -e * l), p(e * w, h, e * l)];
            self.face(side, Stuff::White);
            let gable = [p(e * w, h, e * l), p(e * w, h, -e * l), p(e * w, h + 3., 0.), p(e * w, h + 3., 0.)];
            self.face(gable, Stuff::White);
            let eaves = [[-e, l * 1.12, -0.36], [e, l * 1.12, -0.36], [e, 0., 3.], [-e, 0., 3.]];
            self.face(eaves.map(|[x, z, y]| p(x * (w + 0.5), h + y, z * e)), Stuff::Slate);
        }
        // three windows and the door, well in front of the wall: that far out the depth of a pixel is only known to some metres
        for (x, y, half, height, stuff) in [
            (-4., 1.2, 0.7, 2., Stuff::Glass),
            (-1.2, 1.2, 0.7, 2., Stuff::Glass),
            (4., 1.2, 0.7, 2., Stuff::Glass),
            (1.65, 0., 0.65, 3., Stuff::Red),
        ] {
            let q = |a: f64, b: f64| p(x + a * half, y + b * height, l + 4.);
            self.face([q(-1., 0.), q(1., 0.), q(1., 1.), q(-1., 1.)], stuff);
        }
    }
}

pub fn isles() -> Mesh {
    let mut maker = Maker::default();
    for isle in &ISLES {
        maker.isle(isle);
    }
    let on = |way: f64, out: f64| ISLES[0].turf(way, out);
    maker.lighthouse(on(0., 0.));
    maker.house(on(0.55, 0.36));
    finish(&maker.points, maker.index, &maker.own)
}

/// What grows there, as numbers for [`Grove`](crate::country::Grove): thickets in the lee of the highest points.
pub fn plants() -> Vec<f32> {
    let mut rng = Rng::new(57);
    let mut out: Vec<f32> = Vec::new();
    for (isle, count) in [(1, 60), (2, 40)] {
        for _ in 0..count {
            let (way, far) = (1.3 + rng.around(1.2), 0.66 + rng.around(0.2));
            let [x, y, z] = ISLES[isle].turf(way, far);
            // two in the same place, as seen from the hill, would flicker
            let away = hypot(x, z);
            if out.chunks_exact(PLANT).any(|p| {
                let [px, pz] = [p[0], p[2]].map(f64::from);
                (px - x).abs() < 26. && (hypot(px, pz) - away).abs() < 5.
            }) {
                continue;
            }
            let tall = rng.next() < 0.35;
            let (height, first, pictures) =
                if tall { (9. + rng.next() * 5., COPSE, 4) } else { (4. + rng.next() * 4., HEDGE, 2) };
            let picture = first + f64::from(rng.below(pictures));
            let chance = f64::from(rng.below(8)) + rng.next() * 0.98;
            out.extend([x, y - 0.4, z, height, picture, chance, 0., 0.].map(|v| v as f32));
        }
    }
    out
}

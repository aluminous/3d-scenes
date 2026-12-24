//! The lie of the land: the hill, the coast and its cliff, the river, the tarn and the path. x runs east, z south, metres.

use crate::isles;
use crate::math::*;

/// The detailed ground is a square that reaches this far from the middle, in `HN` by `HN` cells.
pub const HALF: f64 = 400.;
pub const HN: usize = 512;
/// Height of the sea.
pub const SEA: f64 = -40.;

fn bump(x: f64, z: f64, cx: f64, cz: f64, s: f64, h: f64, e: f64) -> f64 {
    h * (-0.5 * ((x - cx).powi(2) + ((z - cz) * e).powi(2)) / (s * s)).exp()
}

/// Shoulders and hollows fitted so that the skylines of the first and third views follow the drawings: x, z, width, height.
#[rustfmt::skip]
const SHAPE: [[f64; 4]; 21] = [
    [-154., -51., 18., 2.8], [-119., -49., 18., -2.4], [-165., -77., 31., -2.3], [-145., -82., 31., 3.5], [-125., -81., 31., 1.],
    [-90., -62., 31., -4.4], [-150., -128., 53., 4.1], [-116., -127., 53., 1.7], [-84., -116., 53., -3.8], [-57., -96., 53., -9.8],
    [-168., 60., 18., -2.3], [-157., 57., 18., 3.], [-145., 56., 18., 8.3], [-134., 59., 18., -4.4], [-124., 66., 18., -5.6],
    [-162., 29., 31., -2.8], [-123., 34., 31., 1.3], [-106., 45., 31., -0.9], [-202., -6., 53., -4.9], [-103., -9., 53., -4.8],
    [-75., 9., 53., -4.2],
];

/// Height of the bare ground anywhere, the bottom of the sea included.
pub fn raw(x: f64, z: f64) -> f64 {
    let r = hypot(x, z);
    let mut h = 84. * (-0.5 * ((x / 150.).powi(2) + (z / 205.).powi(2))).exp();
    h += bump(x, z, -86., -52., 45., 7., 1.)
        + bump(x, z, -40., -190., 60., 16., 1.)
        + bump(x, z, 92., -150., 55., 11., 1.)
        - bump(x, z, -175., -120., 60., 8., 1.)
        + bump(x, z, 250., -60., 70., 10., 1.)
        + bump(x, z, 345., -262., 88., 31., 1.)
        + bump(x, z, 470., -430., 120., 24., 1.);
    let near = sstep(700., 250., r);
    if near > 0. {
        h += (fbm(x / 62., z / 62., 3, 3) - 0.5) * 9. * near + (fbm(x / 15., z / 15., 2, 8) - 0.5) * 1.5 * near;
    }
    if x > -420. && x < 170. && z > -330. && z < 200. {
        for b in SHAPE {
            let q = ((x - b[0]).powi(2) + (z - b[1]).powi(2)) / (b[2] * b[2]);
            if q < 18. {
                h += b[3] * (-0.5 * q).exp();
            }
        }
    }
    // the country beyond rolls away in long folds that lie across the view, steeper and higher to the west
    h += (fbm(x / 900., z / 900., 4, 21) - 0.5) * mix(10., 40., sstep(300., 2500., r));
    let east = sstep(-1100., 250., x);
    let shore = coast(x, z, east);
    if r > 395. {
        let w = noise(x / 640., z / 640., 51, 0) - 0.5;
        let (xw, zw) = (x + w * 230., z + w * 150.);
        let crest = |a: f64, b: f64, c: f64, d: f64, s: i32| 1. - (2. * noise(xw / a + c, zw / b + d, s, 0) - 1.).abs();
        let a = crest(1150., 430., 5.2, 1.7, 71);
        let b = crest(560., 210., 2.1, 7.3, 73);
        let c = crest(3100., 1150., 0.4, 3.3, 75);
        h += (a * a * 24. * sstep(440., 900., r)
            + b * b * 8. * sstep(420., 600., r)
            + c * c * 26. * sstep(1200., 3000., r))
            * mix(1., 0.28, east * sstep(-1500., -500., shore));
        // the river has levelled its valley floor
        let e = sstep(395., 470., r);
        let v = river(x, z);
        h += fold(x, z) * e;
        h -= (h + 7.) * (-v * v / 9000.).exp() * 0.8 * e;
    }
    if r > 3500. {
        let rise = sstep(3500., 11000., r);
        h += rise * (fbm(x / 3800., z / 3800., 4, 33) - 0.42).max(0.) * 620. * mix(0.4, 1., sstep(1000., -6000., x));
    }
    if r > 4200. {
        // blue hills along the horizon
        let r1 = 1. - (2. * noise(x / 4300. + 3.1, z / 2300. + 8.7, 75, 0) - 1.).abs();
        let r2 = 1. - (2. * noise(x / 2700. + 7.4, z / 1500. + 2.2, 76, 0) - 1.).abs();
        h += (r1 * r1 * 150. * sstep(6500., 12500., r) + r2 * r2 * 70. * sstep(4200., 7500., r))
            * mix(0.10, 1., sstep(1200., -2600., x))
            + bump(x, z, -9200., -9800., 1500., 250., 1.6)
            + bump(x, z, -3600., -13800., 2100., 190., 1.7);
    }
    // where the coast is near, the land leans down to it, and there is land again across the bay
    h -= 26. * east * sstep(-1050., -120., shore);
    h = mix(
        h,
        h.min(SEA - 6.),
        sstep(mix(-700., -240., east), mix(500., 130., east), shore)
            * (1. - sstep(8600., 10200., r) * sstep(1500., -900., x)),
    );
    // the turf rises to the edge of the cliff on the east side, and breaks off
    let d = past_cliff(x, z);
    if d > -130. {
        h += 8. * (-(d.min(0.) / 46.).powi(2)).exp() * sstep(-250., -120., z) * sstep(330., 230., z);
        let q = d + 4.4 * (noise(x / 6.7, z / 6.7, 91, 0) - 0.5) + 1.6 * (noise(x / 2.6, z / 2.6, 92, 0) - 0.5);
        h = mix(h, h.min(SEA - 4. - (d.max(0.) * 0.09).min(20.)), sstep(-1.2, 8., q));
    }
    // shoals off the headland, which bear the islands (`isles.rs`). Where they reach above the water nothing is drawn of them, but
    // chance decides about the plants of the whole country in the same order as on the page
    if isles::there(x, z) {
        let s = bump(x, z, 1020., -2050., 170., 52., 1.9)
            + bump(x, z, 1330., -2120., 150., 44., 1.8)
            + bump(x, z, 640., -2500., 120., 38., 2.);
        h = h.max(SEA - 6. + s);
    }
    // a shelf on the south-west shoulder holds the tarn
    let t = tarn(x, z);
    if t < 74. {
        let g = if t < 0. {
            TARN.y - 0.12 - (-t * 0.24).min(2.4)
        } else {
            TARN.y + 0.10 + t * 0.028 + (noise(x / 9., z / 9., 93, 0) - 0.4) * 0.9 * sstep(0., 14., t)
        };
        h = mix(h, g, sstep(74., 20., t));
    }
    h
}

/// The east coast: z, and how far east the edge of the cliff lies there.
#[rustfmt::skip]
const COAST: [[f64; 2]; 27] = [
    [-9000., 2400.], [-3000., 1250.], [-1500., 770.], [-900., 640.], [-600., 562.], [-430., 522.], [-330., 497.], [-262., 456.], [-200., 392.],
    [-140., 338.], [-92., 312.], [-40., 299.], [10., 295.], [52., 303.], [86., 325.], [112., 345.], [140., 350.], [170., 338.], [215., 329.],
    [270., 345.], [330., 385.], [400., 450.], [520., 560.], [800., 830.], [1500., 1500.], [6000., 6000.], [60000., 60000.],
];

pub fn cliff_edge(z: f64) -> f64 {
    let mut i = 1;
    while i < COAST.len() - 3 && z > COAST[i + 1][0] {
        i += 1;
    }
    let (a, b, c, d) = (COAST[i - 1], COAST[i], COAST[i + 1], COAST[i + 2]);
    let w = c[0] - b[0];
    let t = clamp((z - b[0]) / w, 0., 1.);
    let m = (c[1] - a[1]) / (c[0] - a[0]) * w;
    let n = (d[1] - b[1]) / (d[0] - b[0]) * w;
    let u = t * t;
    let v = u * t;
    (2. * v - 3. * u + 1.) * b[1]
        + (v - 2. * u + t) * m
        + (3. * u - 2. * v) * c[1]
        + (v - u) * n
        + 6.5 * (z / 19. + 1.).sin()
        + 3.2 * (z / 7.7).sin()
        + (sstep(230., 420., z) + sstep(-480., -640., z)) * (38. * (z / 118. + 1.).sin() + 17. * (z / 47.).sin())
}

/// Metres past that edge, less than zero on land.
pub fn past_cliff(x: f64, z: f64) -> f64 {
    if x < 190. {
        return -1e3;
    }
    let e = cliff_edge(z);
    let k = (cliff_edge(z + 4.) - cliff_edge(z - 4.)) / 8.;
    (x - e) / (1. + k * k).sqrt()
}

/// The tarn: where it lies, its level, and how it is turned.
pub struct Tarn {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    turn: f64,
}

pub const TARN: Tarn = Tarn { x: -296., y: 7.6, z: 216., turn: 0.42 };

fn lobes(a: f64) -> f64 {
    20.5 + 3.2 * (a * 2. + 0.6).sin()
        + 2.1 * (a * 3. + 2.).sin()
        + 1.1 * (a * 5. + 0.4).sin()
        + 0.5 * (a * 9. + 1.).sin()
}

/// The point `t` metres outside the bank of the tarn, in the direction `a`.
pub fn on_shore(a: f64, t: f64) -> [f64; 2] {
    let r = t / 1.12 + lobes(a);
    let (s, c) = TARN.turn.sin_cos();
    let (u, v) = (r * a.cos() * 1.42, r * a.sin());
    [TARN.x + u * c - v * s, TARN.z + u * s + v * c]
}

/// Metres from the bank of the tarn, less than zero in the water; 99 anywhere far from it. The shaders have the same.
pub fn tarn(x: f64, z: f64) -> f64 {
    let (dx, dz) = (x - TARN.x, z - TARN.z);
    if dx * dx + dz * dz > 15000. {
        return 99.;
    }
    let (s, c) = TARN.turn.sin_cos();
    let (u, v) = ((dx * c + dz * s) / 1.42, dz * c - dx * s);
    (hypot(u, v) - lobes(v.atan2(u))) * 1.12
}

/// A few folds are placed by hand, so that the first and third views step back the way the drawings do:
/// two ends with their heights, and the width.
#[rustfmt::skip]
const FOLDS: [[f64; 7]; 8] = [
    [-262., -405., 27., -640., -262., 5., 58.], [-120., -810., 25., -880., -600., 15., 92.], [-60., -1290., 24., -1250., -1120., 21., 135.],
    [-420., -1900., 21., -1900., -1700., 27., 190.], [-440., 120., 13., -640., 330., 20., 75.], [-160., 520., 18., 260., 640., 24., 85.],
    [-900., 300., 30., -1050., 760., 38., 130.], [-300., 950., 34., 500., 1100., 28., 140.],
];

fn fold(x: f64, z: f64) -> f64 {
    let mut h = 0.;
    for f in FOLDS {
        let (dx, dz) = (f[3] - f[0], f[4] - f[1]);
        let t = clamp(((x - f[0]) * dx + (z - f[1]) * dz) / (dx * dx + dz * dz), 0., 1.);
        let d = hypot(x - f[0] - dx * t, z - f[1] - dz * t) / f[6];
        if d < 3. {
            h += mix(f[2], f[5], t) * ((-0.5 * d * d).exp() * 0.7 + (1. - d * 0.62).max(0.) * 0.3);
        }
    }
    h
}

/// Distance to the middle of the river that winds round the west of the hill to the sea. The shaders have the same.
pub fn river(x: f64, z: f64) -> f64 {
    let (a, b, c) = (z / 390. + 0.6, z / 143. + 2.1, z / 61.);
    let mid = -690. + 150. * a.sin() + 62. * b.sin() + 22. * c.sin();
    let k = 0.385 * a.cos() + 0.434 * b.cos() + 0.36 * c.cos();
    (x - mid).abs() / (1. + k * k).sqrt()
}

/// Metres past the tide line. The coast swings in close on the Sea slope side and stays far out to the west.
fn coast(x: f64, z: f64, east: f64) -> f64 {
    -z - mix(5200., 1450., east)
        - (fbm(x / mix(2600., 900., east), 3.3, 3, 41) - 0.5) * mix(4200., 1300., east)
        - (-x - 2500.).max(0.) * 0.9
}

/// The ground as it is drawn and walked on: heights on a grid near the hill, worked out on the spot farther away.
pub struct Land {
    /// Row by row from the north-west corner, `HN + 1` to a row.
    pub heights: Vec<f32>,
}

impl Land {
    pub fn new() -> Self {
        let at = |k: usize| k as f64 / HN as f64 * 2. * HALF - HALF;
        let heights = (0..=HN).flat_map(|j| (0..=HN).map(move |i| raw(at(i), at(j)) as f32)).collect();
        Self { heights }
    }

    /// The four heights around a point of the detailed square, and where it lies between them.
    fn cell(&self, x: f64, z: f64) -> ([f64; 4], f64, f64) {
        let to = |v: f64| (v + HALF) / (2. * HALF) * HN as f64;
        let (gx, gz) = (to(x), to(z));
        let (i, j) = ((gx as usize).min(HN - 1), (gz as usize).min(HN - 1));
        let k = j * (HN + 1) + i;
        ([k, k + 1, k + HN + 1, k + HN + 2].map(|k| f64::from(self.heights[k])), gx - i as f64, gz - j as f64)
    }

    /// Height of the ground, or of the sea where that is higher.
    pub fn height(&self, x: f64, z: f64) -> f64 {
        if x.abs() >= HALF || z.abs() >= HALF {
            return raw(x, z).max(SEA);
        }
        let ([a, b, c, d], f, g) = self.cell(x, z);
        mix(mix(a, b, f), mix(c, d, f), g).max(SEA)
    }

    /// Sand, cliff faces and the rim of the tarn grow nothing. The shaders have the same. Only for the detailed square.
    pub fn bare(&self, x: f64, z: f64) -> bool {
        let ([a, b, c, d], f, g) = self.cell(x, z);
        let h = mix(mix(a, b, f), mix(c, d, f), g);
        let s = HN as f64 / (2. * HALF);
        let u = mix(b - a, d - c, g) * s;
        let v = mix(c - a, d - b, f) * s;
        x > 250. && (h < -34. || u * u + v * v > 1.1) || h < 7.66 && (x - TARN.x).powi(2) + (z - TARN.z).powi(2) < 2600.
    }
}

/// The path loops round the hill and passes the first three viewpoints. x, z, and 0 beaten earth, 0.5 shale, 1 paved.
#[rustfmt::skip]
const PATH: [V3; 30] = [
    [-150., 190., 0.], [-142., 150., 0.], [-146., 118., 0.], [-149.5, 97., 0.], [-151., 84., 0.], [-156., 72., 0.], [-161., 58., 0.1], [-157., 40., 0.6],
    [-147., 22., 1.], [-139., 4., 1.], [-137., -14., 1.], [-136., -26., 1.], [-131., -38., 1.], [-122., -52., 1.], [-108., -68., 0.9], [-86., -84., 0.7],
    [-50., -104., 0.5], [-8., -116., 0.3], [40., -108., 0.3], [84., -82., 0.4], [116., -50., 0.5], [136., -22., 0.5], [150., -2., 0.5], [157., 16., 0.5],
    [155., 30., 0.5], [151., 42., 0.5], [150., 58., 0.5], [144., 90., 0.5], [120., 130., 0.3], [70., 165., 0.2],
];
/// Tracks run off it: up to the stones, out to the cliff, down to the tarn.
#[rustfmt::skip]
const TRACKS: [&[V3]; 3] = [
    &[[96., 150., 0.2], [78., 128., 0.1], [70., 98., 0.], [63., 66., 0.], [55., 38., 0.], [48., 20., 0.], [45., 10., 0.]],
    &[[146., 80., 0.4], [172., 92., 0.2], [208., 96., 0.1], [250., 99., 0.], [288., 107., 0.], [318., 117., 0.], [333., 122., 0.]],
    &[[-150., 186., 0.], [-170., 203., 0.], [-202., 211., 0.], [-230., 226., 0.], [-256., 243., 0.], [-280., 246., 0.], [-300., 240., 0.], [-305., 238.5, 0.]],
];

/// Points about half a metre apart along the loop and then along the tracks.
pub struct Paths {
    pub points: Vec<V3>,
    /// How many of them belong to the loop itself.
    pub in_loop: usize,
}

impl Paths {
    pub fn new() -> Self {
        let mut points = Vec::new();
        run(&PATH, &mut points);
        let in_loop = points.len();
        for t in TRACKS {
            run(t, &mut points);
        }
        Self { points, in_loop }
    }

    pub fn main(&self) -> &[V3] {
        &self.points[..self.in_loop]
    }

    pub fn tracks(&self) -> &[V3] {
        &self.points[self.in_loop..]
    }
}

fn run(p: &[V3], out: &mut Vec<V3>) {
    for i in 0..p.len() - 1 {
        let (a, b, c, d) = (p[i.max(1) - 1], p[i], p[i + 1], p[(i + 2).min(p.len() - 1)]);
        let n = (hypot(c[0] - b[0], c[1] - b[1]) / 0.5).ceil() as usize;
        for k in 0..n {
            let t = k as f64 / n as f64;
            out.push([spline(a[0], b[0], c[0], d[0], t), spline(a[1], b[1], c[1], d[1], t), mix(b[2], c[2], t)]);
        }
    }
}

/// A smooth curve through `b` and `c`, `t` of the way from one to the other; `a` and `d` are their neighbours.
pub fn spline(a: f64, b: f64, c: f64, d: f64, t: f64) -> f64 {
    0.5 * (2. * b + (c - a) * t + (2. * a - 5. * b + 4. * c - d) * t * t + (3. * b - a - 3. * c + d) * t * t * t)
}

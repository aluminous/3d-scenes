//! The clouds: each is a heap of balls that the cloud painter melts into one tower.

use crate::math::*;

/// The painter looks at no more balls of a cloud than this.
pub const LOBES: usize = 16;

pub struct Cloud {
    /// Middle and radius of a ball that holds it all.
    pub bound: [f64; 4],
    /// Height of its flat base, its size, and a number that sets it apart.
    pub base: f64,
    pub size: f64,
    pub seed: f64,
    /// Middle and radius of each ball.
    pub lobes: Vec<[f64; 4]>,
    distance: f64,
}

/// Bearing in degrees from north, distance, width, height, height of the base, which side the tower stands on, seed.
#[rustfmt::skip]
const CLOUDS: [[f64; 7]; 34] = [
    [17., 8200., 4700., 4300., 820., -0.6, 1.], [-33., 8000., 5000., 4500., 800., -1., 2.], [-9., 12500., 4300., 2700., 900., -0.7, 3.],
    [43., 9600., 4600., 3500., 820., 0.8, 4.], [-70., 9000., 5200., 4100., 800., 0.7, 5.], [78., 8600., 5000., 4300., 800., -0.8, 6.],
    [112., 10500., 5200., 3600., 850., 0.6, 7.], [150., 8800., 5000., 4200., 800., -0.5, 8.], [-160., 9800., 5200., 3900., 820., 0.9, 9.],
    [-112., 8600., 4800., 4000., 800., -0.9, 10.], [2., 17500., 4600., 2500., 950., 0.5, 11.], [-21., 18500., 5600., 2900., 950., 0.8, 12.],
    [30., 16500., 5200., 2800., 950., -0.7, 13.], [-48., 17000., 5400., 2700., 950., -0.6, 14.], [60., 16000., 5600., 3000., 950., 0.6, 15.],
    [95., 17500., 5400., 2800., 950., 0.7, 16.], [130., 17000., 5600., 2900., 950., -0.6, 17.], [172., 18000., 5600., 2700., 950., 0.6, 18.],
    [-135., 16500., 5600., 3000., 950., 0.7, 19.], [-90., 17500., 5400., 2700., 950., -0.7, 20.], [9., 26000., 6200., 2200., 1150., -0.4, 21.],
    [-14., 27000., 6400., 2100., 1150., 0.5, 22.], [-38., 26000., 6400., 2300., 1150., 0.6, 23.], [38., 27000., 6400., 2200., 1150., -0.6, 24.],
    [70., 26000., 6400., 2200., 1150., 0.5, 25.], [-62., 27000., 6400., 2200., 1150., -0.5, 26.],
    // a few loose puffs higher up
    [-4., 7600., 1000., 560., 3000., 0.4, 31.], [-17., 8800., 820., 420., 4700., -0.4, 32.], [31., 8000., 900., 480., 4500., 0.4, 33.],
    [57., 8200., 1100., 560., 3300., -0.4, 34.], [-52., 9000., 1000., 480., 4800., 0.4, 35.], [100., 8000., 1100., 560., 3800., 0.4, 36.],
    [-88., 8200., 1000., 520., 4200., -0.4, 37.], [180., 8200., 1100., 560., 3900., 0.4, 38.],
];

/// All clouds, the nearest first.
pub fn clouds() -> Vec<Cloud> {
    let mut all: Vec<Cloud> = CLOUDS.iter().map(heap).collect();
    all.sort_by(|a, b| a.distance.total_cmp(&b.distance));
    all
}

fn heap(&[bearing, distance, w, h, base, skew, seed]: &[f64; 7]) -> Cloud {
    let (w, h) = if distance < 11000. { (w * 0.84, h * 0.90) } else { (w, h) };
    let a = bearing * PI / 180.;
    let (forward, right) = ([a.sin(), 0., -a.cos()], [a.cos(), 0., a.sin()]);
    let mut lobes = Vec::new();
    // u to the right, y above the base, d farther away
    let mut put = |u: f64, y: f64, d: f64, r: f64| {
        let p = add(add(mul(forward, distance + d), mul(right, u)), [0., base + y, 0.]);
        lobes.push([p[0], p[1], p[2], r]);
    };
    let mut q = Rng::new(seed as i64 * 31 + 7);
    if w < 1200. {
        for _ in 0..9 {
            let u = q.next() * 2. - 1.;
            put(
                u * w * 0.46,
                h * (0.25 + 0.55 * q.next() * (1. - u * u)),
                q.around(1.) * w * 0.2,
                w * (0.09 + 0.13 * q.next() * (1. - u.abs() * 0.7)),
            );
        }
    } else {
        // skirts
        for i in 0..5 {
            let u = (f64::from(i) / 4. - 0.5) * w * 0.86;
            put(u, h * 0.10 + q.around(1.) * h * 0.04, q.around(1.) * w * 0.14, w * (0.135 + 0.05 * q.next()));
        }
        // the tower
        let tx = skew * w * 0.24;
        put(tx, h * 0.30, 0., w * 0.225);
        put(tx + q.around(1.) * w * 0.10, h * 0.50, q.around(1.) * w * 0.08, w * 0.200);
        put(tx + w * 0.07 * skew + q.around(1.) * w * 0.10, h * 0.68, q.around(1.) * w * 0.06, w * 0.20);
        put(tx - w * (0.07 + 0.06 * q.next()), h * 0.80, q.around(1.) * w * 0.05, w * 0.155);
        put(tx + w * (0.08 + 0.07 * q.next()), h * 0.84, 0., w * 0.165);
        // steps down the other side
        for i in 0..4 {
            let t = f64::from(i + 1) / 4.4;
            put(
                tx - skew * w * (0.12 + 0.52 * t) + q.around(1.) * w * 0.05,
                h * mix(0.52, 0.12, t) + q.around(1.) * h * 0.05,
                q.around(1.) * w * 0.12,
                w * (0.16 - 0.06 * t),
            );
        }
        put(tx + skew * w * 0.2, h * 0.40, q.around(1.) * w * 0.1, w * 0.125);
    }
    let c = add(mul(forward, distance), [0., base + h * 0.45, 0.]);
    let r = lobes.iter().fold(0f64, |r, l| r.max(len(sub([l[0], l[1], l[2]], c)) + l[3]));
    Cloud { bound: [c[0], c[1], c[2], r * 1.12], base, size: w.max(h) * 0.92, seed: seed * 0.137 % 1., lobes, distance }
}

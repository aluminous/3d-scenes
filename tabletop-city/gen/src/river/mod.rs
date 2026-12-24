//! The river city: a curvilinear street grid follows the river. "Columns" run along the banks, "rows" cross them.

mod banks;
mod ground;
mod streets;

pub use banks::{Bank, Crossing, RiverGrid};

use crate::prelude::*;

/// The course of the river, a sum of sines, so that it can be smoothed in closed form for streets further from the bank.
#[derive(Clone, Debug, Default)]
pub struct River {
    /// amplitude, wave number, phase
    w: [[f64; 3]; 2],
    /// what the sum is at z = 0
    f0: f64,
    /// phases for whatever else swings along the river
    ph: P2,
}
impl River {
    fn raw(&self, z: f64, s: f64) -> f64 {
        self.w.iter().fold(0.0, |v, [a, k, p]| v + a * exp(-k * k * s * s / 2.0) * sin(k * z + p))
    }
    fn new(w: [[f64; 3]; 2], ph: P2) -> Self {
        let mut r = Self { w, f0: 0.0, ph };
        r.f0 = r.raw(0.0, 0.0);
        r
    }
    /// Draws its course from the random numbers.
    pub fn draw(rng: &mut Rng, tuned: bool) -> Self {
        let ph = [rng.next() * TAU, rng.next() * TAU];
        if tuned {
            return Self::new([[232.0, TAU / 2350.0, 2.55], [40.0, TAU / 1050.0, 1.1]], ph);
        }
        let mut wave = |a: P2, l: P2, ph| [rng.range(a[0], a[1]), TAU / rng.range(l[0], l[1]), ph];
        let w = [wave([150.0, 250.0], [2200.0, 2900.0], ph[0]), wave([20.0, 42.0], [1000.0, 1300.0], ph[1])];
        Self::new(w, ph)
    }
    /// x of its middle, smoothed over s metres.
    pub fn f(&self, z: f64, s: f64) -> f64 {
        self.raw(z, s) - self.f0
    }
    /// How that changes with z.
    pub fn df(&self, z: f64, s: f64) -> f64 {
        self.w.iter().fold(0.0, |v, [a, k, p]| v + a * k * exp(-k * k * s * s / 2.0) * cos(k * z + p))
    }
    /// Half its width.
    pub fn hw(&self, z: f64) -> f64 {
        66.0 + 13.0 * sin(z * 0.0031 + self.ph[0]) + 40.0 * smooth(-1700.0, -4200.0, z)
    }
    /// x at d metres from the bank on side s.
    pub fn x(&self, s: f64, d: f64, z: f64) -> f64 {
        let g = self.df(z, 40.0 + d * 0.8);
        self.f(z, d * 0.55) + s * (self.hw(z) + d) * (1.0 + g * g).sqrt()
    }
    /// The same as a point of the plan.
    fn at(&self, s: f64, d: f64, z: f64) -> P2 {
        [self.x(s, d, z), z]
    }
    /// The expressway: from the south-west to the river, along its east bank, over it and away to the north-west.
    fn expressway(&self) -> Path {
        let f = |z| self.f(z, 0.0);
        let east = |d, z| self.at(1.0, d, z);
        let plan = [
            [-6000.0, 1500.0],
            [-3200.0, 1080.0],
            [-1500.0, 720.0],
            [-760.0, 500.0],
            [-380.0, 300.0],
            [f(120.0) - 70.0, 120.0],
            [f(-30.0) + 95.0, -40.0],
            east(78.0, -240.0),
            east(74.0, -480.0),
            east(74.0, -760.0),
            east(80.0, -1060.0),
            [f(-1330.0) + 70.0, -1330.0],
            [f(-1560.0) - 100.0, -1520.0],
            self.at(-1.0, 150.0, -1840.0),
            [-1000.0, -2500.0],
            [-1700.0, -3400.0],
            [-2600.0, -5600.0],
        ];
        Path::smooth(&plan.map(|q| up(q, 21.0 + 3.0 * sin(q[1] / 300.0))), false, 14.0)
    }
    /// The railway, a loop round the middle of the city.
    fn railway(&self) -> Path {
        let points: Vec<P3> = (0..18)
            .map(|i| {
                let a = i as f64 / 18.0 * TAU;
                let r = 1.0 + 0.1 * sin(2.0 * a + self.ph[0]) + 0.07 * sin(3.0 * a + self.ph[1]);
                [self.f(-230.0, 0.0) + cos(a) * 830.0 * r, 12.5, -300.0 + sin(a) * 700.0 * r]
            })
            .collect();
        Path::smooth(&points, true, 12.0)
    }
}

/// Where the skyline rises.
#[derive(Clone, Copy, Debug)]
struct Peak {
    c: P2,
    /// how far it spreads
    r: f64,
    /// 1 for the tallest
    h: f64,
}
struct Skyline {
    peaks: [Peak; 6],
    seed: f64,
}
impl Skyline {
    fn draw(rng: &mut Rng, seed: f64, tuned: bool) -> Self {
        // `by` is how far x and z may be shifted
        let mut peak = |c: P2, by: P2, r: f64, h: f64| {
            let shift = by.map(|by| if tuned { 0.0 } else { rng.range(-by, by) });
            Peak { c: [c[0] + shift[0], c[1] + shift[1]], r, h }
        };
        let peaks = [
            peak([560.0, -560.0], [120.0, 160.0], 330.0, 1.0),
            peak([-640.0, -1050.0], [120.0, 200.0], 330.0, 0.85),
            peak([1350.0, -1750.0], [200.0, 200.0], 430.0, 0.9),
            peak([-1900.0, -2100.0], [300.0, 300.0], 520.0, 0.75),
            peak([-900.0, 330.0], [200.0, 100.0], 200.0, 0.42),
            Peak { c: [900.0, -3400.0], r: 700.0, h: 0.7 },
        ];
        Self { peaks, seed }
    }
    fn at(&self, x: f64, z: f64) -> f64 {
        let m = self.peaks.iter().fold(0.0, |m: f64, p| {
            let (dx, dz) = (x - p.c[0], z - p.c[1]);
            m.max(p.h * exp(-(dx * dx + dz * dz) / (2.0 * p.r * p.r)))
        });
        clamp(m * 0.95 + (noise2(x / 260.0 + self.seed, z / 260.0) - 0.45) * 0.28, 0.0, 1.0)
    }
}

/// The river city as a `Place`. Only this much is asked for, for its streets are not laid like those of other places.
struct RiverPlace {
    facts: Facts,
    skyline: Skyline,
}
impl Place for RiverPlace {
    fn facts(&self) -> &Facts {
        &self.facts
    }
    fn dens(&self, x: f64, z: f64) -> f64 {
        self.skyline.at(x, z)
    }
    fn front(&self, _x: f64, z: f64) -> f64 {
        if z > 420.0 {
            0.72
        } else {
            1.0
        }
    }
}

/// Builds the river city.
pub fn build_city(seed: f64) -> (City, Ctx) {
    step!("buildCity", begin(seed));
    let (mut city, mut cx) = begin(seed);
    ground::lay_ground(&mut city, &mut cx);
    (city, cx)
}
/// The river, the skyline and the plan of the streets; nothing is built yet.
fn begin(seed: f64) -> (City, Ctx) {
    let (mut rng, tuned) = (Rng::new(seed), seed == DEFAULT_SEED);
    let river = River::draw(&mut rng, tuned);
    let skyline = Skyline::draw(&mut rng, seed, tuned);
    let grid = RiverGrid::draw(&mut rng, river, tuned);
    let facts = Facts { air: [1500.0, 5600.0], ..Facts::default() };
    let mut cx = Ctx::new(Rc::new(RiverPlace { facts, skyline }));
    cx.road = Some(grid.road.clone());
    cx.track = Some(grid.track.clone());
    cx.hway = Near::Path(grid.road.clone());
    cx.rail = Near::Path(grid.track.clone());
    cx.river = Some(Rc::new(grid));
    (City::new(PlaceId::River, seed, rng), cx)
}

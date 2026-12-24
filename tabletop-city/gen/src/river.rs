//! The river city: a curvilinear street grid follows the river. "Columns" run along the banks, "rows" cross them.

use crate::prelude::*;

/// The course of the river, a sum of sines, so that it can be smoothed in closed form for streets further from the bank.
#[derive(Clone, Debug, Default)]
pub struct River {
    /// amplitude, wave number, phase
    pub w: [[f64; 3]; 2],
    pub f0: f64,
    pub ph: f64,
}
impl River {
    fn raw(&self, z: f64, s: f64) -> f64 {
        self.w.iter().fold(0.0, |v, [a, k, p]| v + a * exp(-k * k * s * s / 2.0) * sin(k * z + p))
    }
    pub fn new(w: [[f64; 3]; 2], ph: f64) -> Self {
        let mut r = Self { w, f0: 0.0, ph };
        r.f0 = r.raw(0.0, 0.0);
        r
    }
    /// Draws its course from the random numbers.
    pub fn draw(rng: &mut Rng, tuned: bool) -> Self {
        let (ph, ph2) = (rng.next() * TAU, rng.next() * TAU);
        if tuned {
            return Self::new([[232.0, TAU / 2350.0, 2.55], [40.0, TAU / 1050.0, 1.1]], ph);
        }
        let mut wave = |a: P2, l: P2, ph| [rng.range(a[0], a[1]), TAU / rng.range(l[0], l[1]), ph];
        let w = [wave([150.0, 250.0], [2200.0, 2900.0], ph), wave([20.0, 42.0], [1000.0, 1300.0], ph2)];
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
        66.0 + 13.0 * sin(z * 0.0031 + self.ph) + 40.0 * smooth(-1700.0, -4200.0, z)
    }
    /// x at d metres from the bank on side s.
    pub fn x(&self, s: f64, d: f64, z: f64) -> f64 {
        let g = self.df(z, 40.0 + d * 0.8);
        self.f(z, d * 0.55) + s * (self.hw(z) + d) * (1.0 + g * g).sqrt()
    }
}

/// The street grid of the river city.
pub struct RiverGrid {
    pub river: River,
}
impl RiverGrid {
    /// Only the river, without streets.
    pub fn of(river: River) -> Self {
        Self { river }
    }
    pub fn over_water(&self, x: f64, z: f64, m: f64) -> bool {
        let _ = (x, z, m);
        false
    }
    pub fn blocked(&self, p: &[P2], m: f64) -> bool {
        let _ = (p, m);
        false
    }
    pub fn dens(&self, x: f64, z: f64) -> f64 {
        let _ = (x, z);
        0.0
    }
}

/// The river city as a `Place`: only its facts, density and heights are asked for.
pub struct RiverPlace {
    pub facts: Facts,
}
impl Place for RiverPlace {
    fn facts(&self) -> &Facts {
        &self.facts
    }
    fn dens(&self, _x: f64, _z: f64) -> f64 {
        0.0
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
    let city = City::new(PlaceId::River, seed, Rng::new(seed));
    let facts = Facts { air: [1500.0, 5600.0], ..Facts::default() };
    let cx = Ctx::new(Rc::new(RiverPlace { facts }));
    unported!("buildCity", (city, cx))
}

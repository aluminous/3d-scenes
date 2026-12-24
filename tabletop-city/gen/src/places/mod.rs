//! The places other than the river city: a module for each, and what several of them build.

pub mod canals;
pub mod harbour;
pub mod hills;
pub mod islands;
pub mod mountains;

pub mod cableway;
pub mod rows;
pub mod spans;
pub mod tunnels;
pub mod waterside;

use crate::prelude::*;

/// Draws the layout of a place. `tuned` is true for the seed whose cities were tuned by hand.
pub fn make(id: PlaceId, rng: &mut Rng, tuned: bool) -> Rc<dyn Place> {
    match id {
        PlaceId::Harbour => Rc::new(harbour::Harbour::make(rng, tuned)),
        PlaceId::Hills => Rc::new(hills::Hills::make(rng, tuned)),
        PlaceId::Islands => Rc::new(islands::Islands::make(rng, tuned)),
        PlaceId::Canals => Rc::new(canals::Canals::make(rng, tuned)),
        PlaceId::Mountains => Rc::new(mountains::Mountains::make(rng, tuned)),
        PlaceId::River => unreachable!("the river city has a builder of its own"),
    }
}

/// Random shifts for the untuned layouts: up to k either way, and nothing for the tuned one.
pub fn shift(rng: &mut Rng, tuned: bool, k: f64) -> f64 {
    if tuned {
        0.0
    } else {
        rng.range(-k, k)
    }
}
/// A round hill.
pub fn bump(x: f64, z: f64, c: P2, r: f64, h: f64) -> f64 {
    let (dx, dz) = (x - c[0], z - c[1]);
    h * exp(-(dx * dx + dz * dz) / (r * r))
}
/// Density of a town with several centres: x, z, radius, height.
#[derive(Clone, Debug)]
pub struct Peaks {
    pub list: Vec<[f64; 4]>,
    pub seed: f64,
}
impl Peaks {
    pub fn at(&self, x: f64, z: f64) -> f64 {
        let mut m = 0.0f64;
        for [px, pz, r, h] in &self.list {
            let (dx, dz) = (x - px, z - pz);
            m = m.max(h * exp(-(dx * dx + dz * dz) / (2.0 * r * r)));
        }
        clamp(m * 0.95 + (noise2(x / 260.0 + self.seed, z / 260.0) - 0.45) * 0.26, 0.0, 1.0)
    }
}
/// A street grid that is turned and gently bent.
pub fn turned(rot: f64, w1: f64, w2: f64, p1: f64, p2: f64) -> impl Fn(f64, f64) -> P2 + Clone + 'static {
    let (c, s) = (cos(rot), sin(rot));
    move |a, b| {
        let (x, z) = (a + w1 * sin(b / 760.0 + p1), b + w2 * sin(a / 840.0 + p2));
        [x * c - z * s, x * s + z * c]
    }
}
/// A line in the air through points of the plan, each with its height.
pub fn lifted(p: &[P3], step: f64) -> Path {
    Path::smooth(&p.iter().map(|q| [q[0], q[2], q[1]]).collect::<Vec<_>>(), false, step)
}
/// The same with one height for all points.
pub fn lifted_at(p: &[P2], y: f64, step: f64) -> Path {
    Path::smooth(&p.iter().map(|q| [q[0], y, q[1]]).collect::<Vec<_>>(), false, step)
}
/// The course of a boat, round and round.
pub fn cruise(city: &mut City, kind: u8, p: &[P2], v: f64, s0: f64, scale: f64) {
    let path = Path::smooth(&flat3(p), true, 16.0);
    city.cruises.push(Cruise { kind, path, v, s0, scale });
}
/// Sailing boats on n rounds within a rectangle x0, z0, x1, z1; they keep away from the circles x, z, r.
pub fn sailing(city: &mut City, cx: &Ctx, n: usize, area: [f64; 4], avoid: &[P3]) {
    step!("sailing");
    let [x0, z0, x1, z1] = area;
    let blocked = |&[x, z]: &P2| {
        cx.d.at(x, z) > -30.0
            || cx.hway.dist(x, z) < 34.0
            || cx.rail.dist(x, z) < 26.0
            || avoid.iter().any(|k| hypot(k[0] - x, k[1] - z) < k[2])
    };
    let mut left = n;
    for _ in 0..500 {
        if left == 0 {
            break;
        }
        let rng = &mut city.rng;
        let c = [rng.range(x0, x1), rng.range(z0, z1)];
        let a = rng.range(50.0, 170.0);
        let r = [a, a * rng.range(0.35, 0.7)];
        let turn = rng.next() * TAU;
        let round = blob(c, r, turn, rng, 0.12, 12);
        if round.iter().any(blocked) {
            continue;
        }
        let v = rng.range(2.2, 4.0) * if rng.chance(0.5) { 1.0 } else { -1.0 };
        let (s0, scale) = (rng.next() * 900.0, rng.range(0.9, 1.3));
        cruise(city, boat::SAILING_BOAT, &round, v, s0, scale);
        left -= 1;
    }
}

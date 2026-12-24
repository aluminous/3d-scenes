//! The islands: four towns joined by bridges, an airport on an island of its own, and wild islands around them.

pub mod airport;
mod car_park;
mod coast;
mod planes;
mod shore;
mod straits;
mod terraces;

use std::cell::RefCell;

use super::tunnels::tunnels;
use super::*;
use crate::landmarks::*;
use crate::lay::line_field;
use airport::{HALF_LEN, HALF_WIDE};

pub use car_park::car_park;
pub use planes::{plane, Airport};
pub use shore::{beach_life, lagoon_huts};
pub use straits::{link_bridge, Strait};
pub use terraces::terraces;

/// An ellipse on the plan.
#[derive(Clone, Copy, Debug)]
struct Oval {
    c: P2,
    /// half axes
    r: P2,
    turn: f64,
    /// direction of the first axis
    u: P2,
}
impl Oval {
    fn new(c: P2, r: P2, turn: f64) -> Self {
        Self { c, r, turn, u: [cos(turn), sin(turn)] }
    }
    /// How far out a spot lies: 0 in the middle, 1 at the edge.
    fn out(&self, x: f64, z: f64) -> f64 {
        let ([c, s], dx, dz) = (self.u, x - self.c[0], z - self.c[1]);
        hypot((dx * c + dz * s) / self.r[0], (-dx * s + dz * c) / self.r[1])
    }
    /// A quick test: far more than k times as far away as the edge.
    fn beyond(&self, x: f64, z: f64, k: f64) -> bool {
        let far = 1.01 * k * self.r[0].max(self.r[1]);
        (x - self.c[0]).abs() > far || (z - self.c[1]).abs() > far
    }
}
/// An island with a town.
#[derive(Clone, Copy, Debug)]
struct Town {
    oval: Oval,
    /// turn of its streets
    streets: f64,
    /// where its beach begins and ends, as shares of the way round
    beach: P2,
}
impl Town {
    fn sandy(&self, t: f64) -> bool {
        let [a, b] = self.beach;
        if a < b {
            t > a && t < b
        } else {
            t > a || t < b
        }
    }
    fn grid(self, i: usize, seed: f64, rng: &mut Rng) -> GridPlan {
        let (o, i) = (self.oval, i as f64);
        let half = o.r[0].max(o.r[1]) * 1.22;
        let (c, s) = (cos(self.streets), sin(self.streets));
        GridPlan {
            a0: -half,
            b0: -half,
            si: spaced(rng, 2.0 * half, 78.0, 108.0),
            sj: spaced(rng, 2.0 * half, 74.0, 100.0),
            map: Box::new(move |a, b| {
                let x = a + 16.0 * sin(b / 420.0 + seed + i);
                let z = b + 14.0 * sin(a / 460.0 + i);
                [o.c[0] + x * c - z * s, o.c[1] + x * s + z * c]
            }),
            av_i: Box::new(|k| k % 5 == 2),
            av_j: Box::new(|k| k % 4 == 2),
            inside: Box::new(move |x, z| o.out(x, z) < 1.24),
            ..GridPlan::default()
        }
    }
}
/// An island without a town.
#[derive(Clone, Copy, Debug)]
struct Wild {
    oval: Oval,
    /// height of its peak
    h: f64,
}
impl Wild {
    fn height(&self, x: f64, z: f64, seed: f64) -> f64 {
        const END: f64 = 1.25;
        if self.oval.beyond(x, z, END) {
            return 0.0;
        }
        let (h, q) = (self.h, self.oval.out(x, z));
        if q > END {
            return 0.0;
        }
        let rough = 0.72 + 0.62 * rolling(x / (150.0 + h) + seed, z / (150.0 + h), 4) + 0.35;
        let y = h * pow((1.0 - q * q * 0.86).max(0.0), 1.25) * rough;
        if h > 400.0 {
            // a crater
            y.min(0.72 * h + 1.6 * h * (q - 0.1).max(0.0))
        } else {
            y
        }
    }
}

/// The rock with the lighthouse.
const ROCK: P2 = [-130.0, 1240.0];

/// Blocks for landmarks and parks: kind, place, size in cells, how far away it may lie.
const SITES: [(&str, P2, [i32; 2], f64); 13] = [
    ("terraces", [80.0, -340.0], [1, 1], 320.0),
    ("twist", [-60.0, -400.0], [1, 1], 320.0),
    ("halo", [190.0, -430.0], [1, 1], 320.0),
    ("basalt", [1090.0, -260.0], [1, 1], 320.0),
    ("dome", [-170.0, -230.0], [2, 1], 320.0),
    ("square", [-90.0, -200.0], [1, 1], 320.0),
    ("wheel", [560.0, -270.0], [1, 2], 260.0),
    ("stadium", [420.0, -1500.0], [3, 3], 420.0),
    ("park", [-430.0, -430.0], [2, 2], 320.0),
    ("park", [310.0, -230.0], [2, 2], 320.0),
    ("park", [1220.0, -20.0], [2, 2], 320.0),
    ("park", [120.0, -1450.0], [2, 2], 320.0),
    ("park", [-860.0, 620.0], [2, 2], 320.0),
];
/// The railway runs round the main island, the eastern and the northern one.
const TRACK: [P2; 16] = [
    [-560.0, -210.0],
    [-300.0, -110.0],
    [60.0, -80.0],
    [380.0, -110.0],
    [690.0, -120.0],
    [980.0, -110.0],
    [1220.0, -190.0],
    [1300.0, -480.0],
    [1180.0, -860.0],
    [980.0, -1220.0],
    [700.0, -1420.0],
    [380.0, -1390.0],
    [60.0, -1330.0],
    [-220.0, -1080.0],
    [-450.0, -800.0],
    [-600.0, -520.0],
];

pub struct Islands {
    facts: Facts,
    towns: [Town; 4],
    wild: Vec<Wild>,
    peaks: Peaks,
    seed: f64,
    loops: RefCell<Vec<Loop>>,
    grids: RefCell<Vec<GridPlan>>,
}
impl Islands {
    pub fn make(rng: &mut Rng, tuned: bool) -> Self {
        let seed = rng.next() * 9.0;
        let mut near = |c: P2, k: f64| {
            let x = c[0] + shift(rng, tuned, k);
            [x, c[1] + shift(rng, tuned, k)]
        };
        let mut town = |c: P2, k: f64, r: P2, turn: f64, streets: f64, beach: P2| {
            let c = if k > 0.0 { near(c, k) } else { c };
            Town { oval: Oval::new(c, r, turn), streets, beach }
        };
        let towns = [
            town([-20.0, -330.0], 0.0, [750.0, 480.0], -0.1, -0.14, [0.3, 0.49]),
            town([1200.0, -40.0], 40.0, [385.0, 610.0], 0.24, 0.3, [0.86, 0.2]),
            town([-900.0, 690.0], 40.0, [500.0, 310.0], 0.36, 0.42, [0.12, 0.66]),
            town([430.0, -1470.0], 40.0, [660.0, 310.0], 0.1, 0.06, [0.52, 0.98]),
        ];
        let mut isle = |x: f64, z: f64, a: f64, b: f64, turn: f64, h: f64| Wild {
            oval: Oval::new(near([x, z], 60.0), [a, b], turn),
            h,
        };
        let wild = vec![
            isle(330.0, 830.0, 210.0, 140.0, 0.2, 24.0),
            isle(1800.0, -1240.0, 380.0, 260.0, 0.5, 105.0),
            isle(-2050.0, 1130.0, 380.0, 250.0, -0.3, 88.0),
            isle(-560.0, -1720.0, 330.0, 210.0, 0.15, 92.0),
            isle(2060.0, 760.0, 270.0, 410.0, 0.2, 104.0),
            isle(830.0, 1290.0, 260.0, 170.0, -0.4, 40.0),
            isle(-2350.0, -1900.0, 420.0, 300.0, 0.4, 120.0),
            isle(-3100.0, -3100.0, 980.0, 760.0, 0.3, 470.0),
            isle(2700.0, -3300.0, 1150.0, 600.0, -0.2, 300.0),
            isle(-3950.0, -200.0, 520.0, 900.0, 0.15, 260.0),
            isle(3900.0, -640.0, 520.0, 820.0, -0.1, 270.0),
            isle(600.0, -3500.0, 700.0, 380.0, 0.1, 190.0),
        ];
        let loops = Self::outlines(&towns, &wild, seed, rng);
        let mut j = |k: f64| shift(rng, tuned, k);
        let list = vec![
            [30.0 + j(70.0), -330.0 + j(60.0), 205.0, 1.0],
            [-330.0 + j(60.0), -470.0 + j(60.0), 190.0, 0.55],
            [1110.0 + j(60.0), -250.0, 200.0, 0.52],
            [330.0, -1490.0, 210.0, 0.46],
        ];
        let grids = towns.iter().enumerate().map(|(i, t)| t.grid(i, seed, rng)).collect();
        Self {
            facts: Self::facts(),
            towns,
            wild,
            peaks: Peaks { list, seed },
            seed,
            loops: RefCell::new(loops),
            grids: RefCell::new(grids),
        }
    }
    fn facts() -> Facts {
        Facts {
            steep: 0.24,
            palms: 0.42,
            balloons: vec![
                [-260.0, 270.0, 40.0, 1.0],
                [470.0, 300.0, -560.0, 1.0],
                [-560.0, 320.0, -640.0, 1.1],
                [420.0, 190.0, 520.0, 0.8],
                [1250.0, 300.0, -480.0, 1.1],
            ],
            view: View {
                label: String::new(),
                target: [30.0, 20.0, -60.0],
                az: 0.34,
                el: 0.4,
                dist: 1780.0,
                was: None,
            },
            air: [1900.0, 7000.0],
            ..Facts::default()
        }
    }
    fn outlines(towns: &[Town], wild: &[Wild], seed: f64, rng: &mut Rng) -> Vec<Loop> {
        let mut loops = Vec::new();
        for &t in towns {
            let pts = blob(t.oval.c, t.oval.r, t.oval.turn, rng, 0.075, 34);
            loops.push(Loop::new(pts, move |_, _, q| Coast::beach_if(t.sandy(q))));
        }
        loops.push(Loop::new(airport::outline(), |_, _, _| Coast::Low));
        for &w in wild {
            let pts = blob(w.oval.c, w.oval.r, w.oval.turn, rng, 0.16, 30);
            let cliff = move |x: f64, z: f64| w.h > 60.0 && noise2(x / 260.0 + seed, z / 260.0) > 0.6;
            loops.push(Loop::new(pts, move |x, z, _| if cliff(x, z) { Coast::Cliff } else { Coast::Beach }));
        }
        loops.push(Loop::new(blob(ROCK, [74.0, 52.0], 0.4, rng, 0.12, 18), |_, _, _| Coast::Cliff));
        loops
    }
}
impl Place for Islands {
    fn facts(&self) -> &Facts {
        &self.facts
    }
    fn loops(&self) -> Vec<Loop> {
        self.loops.take()
    }
    fn grids(&self) -> Vec<GridPlan> {
        self.grids.take()
    }
    fn hill(&self, x: f64, z: f64, _d: f64) -> f64 {
        let h = self.wild.iter().fold(3.0, |h: f64, w| h.max(3.0 + w.height(x, z, self.seed)));
        let rock = if dist2([x, z], ROCK) < 90.0 { 7.0 } else { 0.0 };
        h + bump(x, z, [1345.0, 335.0], 165.0, 58.0)
            + bump(x, z, [-1040.0, 760.0], 190.0, 46.0)
            + bump(x, z, [760.0, -1600.0], 130.0, 42.0)
            + bump(x, z, [-545.0, 70.0], 95.0, 24.0)
            + rock
    }
    fn dens(&self, x: f64, z: f64) -> f64 {
        self.peaks.at(x, z)
    }
    fn front(&self, x: f64, z: f64) -> f64 {
        if self.towns[2].oval.out(x, z) < 1.2 {
            0.5
        } else if z > -60.0 && x < 800.0 {
            0.7
        } else {
            1.0
        }
    }
    fn lines(&self, city: &mut City, cx: &mut Ctx) {
        step!("R.lines");
        let f = airport::axes();
        cx.paved = vec![f.rect(-HALF_LEN + 40.0, HALF_LEN - 40.0, -HALF_WIDE + 40.0, HALF_WIDE - 40.0)];
        let by_airport = |a: f64, b: f64, h: f64| {
            let p = f.at(a, HALF_WIDE + b);
            [p[0], p[1], h]
        };
        let road = lifted(
            &[
                by_airport(-250.0, -78.0, 1.2),
                by_airport(-60.0, -78.0, 1.6),
                by_airport(140.0, -78.0, 5.0),
                by_airport(300.0, -68.0, 10.0),
                by_airport(420.0, 20.0, 15.0),
                [-860.0, -760.0, 18.0],
                [-600.0, -700.0, 19.0],
                [-250.0, -650.0, 19.0],
                [150.0, -640.0, 19.0],
                [520.0, -560.0, 20.0],
                [820.0, -470.0, 23.0],
                [1080.0, -400.0, 22.0],
                [1400.0, -430.0, 20.0],
                [1900.0, -500.0, 17.0],
                [2700.0, -580.0, 16.0],
                [3500.0, -640.0, 16.0],
                [4300.0, -700.0, 16.0],
            ],
            14.0,
        );
        let track = Path::smooth(&TRACK.map(|p| [p[0], 14.0, p[1]]), true, 12.0);
        cx.hway = line_field(&road, |p| cx.relief(p[0], p[2]) < p[1] + 11.0 && p[1] > 7.0);
        cx.rail = line_field(&track, |_| true);
        cx.road = Some(Rc::new(road));
        cx.track = Some(Rc::new(track));
        city.trains = 4;
    }
    fn reserve(&self, city: &mut City, cx: &mut Ctx) {
        step!("R.reserve");
        for (kind, at, [m, n], reach) in SITES {
            cx.reserve(kind, at, m, n, Wish { reach, ..Wish::default() });
        }
        for i in 0..16 {
            let o = self.towns[i % 4].oval;
            let x = o.c[0] + city.rng.range(-0.6, 0.6) * o.r[0];
            let z = o.c[1] + city.rng.range(-0.6, 0.6) * o.r[1];
            cx.reserve("pocket", [x, z], 1, 1, Wish { reach: 160.0, ..Wish::default() });
        }
    }
    fn quay(&self, x: f64, z: f64) -> bool {
        airport::near(x, z, 30.0)
    }
    fn plain_quay(&self, x: f64, z: f64) -> bool {
        airport::near(x, z, 30.0)
    }
    fn bridges(&self, city: &mut City, cx: &Ctx) {
        step!("R.bridges");
        let crossings = [
            ([790.0, -270.0], Bridge::Arch, Strait { max: 480.0, s: 0.8, ..Strait::default() }),
            ([800.0, 40.0], Bridge::Suspension, Strait { max: 520.0, s: 1.05, rise: 10.0, ..Strait::default() }),
            ([-650.0, 270.0], Bridge::Cable, Strait { max: 560.0, s: 1.1, rise: 9.0, ..Strait::default() }),
            ([260.0, -980.0], Bridge::Arch, Strait { max: 620.0, s: 1.05, rise: 9.0, ..Strait::default() }),
        ];
        let links = crossings.map(|(at, kind, o)| link_bridge(city, cx, at, kind, o));
        if let Some(l) = links.iter().flatten().next() {
            city.view("bridge", "Island bridges", [l.c[0], 10.0, l.c[2]], 0.75, 0.3, 480.0);
        }
        // to the road round the airport
        let e = airport::axes().at(-170.0, HALF_WIDE - 31.0);
        let o = Strait { max: 620.0, rise: 7.0, reach: 700.0, to: Some(e), ..Strait::default() };
        link_bridge(city, cx, e, Bridge::Girder, o);
    }
    fn build(&self, city: &mut City, cx: &Ctx) {
        step!("R.build");
        let (Some(road), Some(track)) = (&cx.road, &cx.track) else { return };
        airport::airport(city, cx, &airport::axes());
        airport_road(city, cx, road);
        rails(city, cx, track);
        coast::coast(city, cx, self.towns.len());
    }
    fn wood(&self, x: f64, z: f64, h: f64, sl: f64, d: f64) -> f64 {
        if airport::near(x, z, 20.0) || d < 22.0 {
            return 0.0;
        }
        if h <= 8.0 && d <= 70.0 {
            return 0.1;
        }
        let n = noise2(x / 130.0 + self.seed, z / 130.0) * 0.6 + noise2(x / 44.0, z / 44.0) * 0.3;
        smooth(0.36, 0.56, n + (sl * 0.3).min(0.14)) * 0.85
    }
    fn pine(&self, _x: f64, _z: f64, _h: f64) -> f64 {
        0.1
    }
}

/// The expressway, which ends in the car park of the airport.
fn airport_road(city: &mut City, cx: &Ctx, road: &Line) {
    let f = airport::axes();
    expressway(city, cx, road, &|_, _| false);
    let [a, b] = airport::CAR_PARK;
    car_park(city, &Axes::new(f.at(a, b), f.u), 1.2);
    // no parked cars where the road comes down to the ground
    let low = NearLine::new(road, 20.0);
    city.parked_cars.retain(|l| {
        let [x, y, z] = l.p;
        low.at(x, z).is_none_or(|(d, h, _)| d > 14.0 || y > h || h - 2.8 > y + 2.0)
    });
}
/// The railway with its stations, and the tunnels of both lines.
fn rails(city: &mut City, cx: &Ctx, track: &Line) {
    railway(city, cx, track, &|_| false);
    tunnels(city, cx, Way::Road, 27.0, 9.4);
    tunnels(city, cx, Way::Track, 11.6, 8.8);
    city.stations = pick_stations(cx, track, 3, &|_, _| true);
    for d in city.stations.clone() {
        station(city, cx, track, d, 170.0, 22);
    }
}

/// Colours of parked cars.
pub const LOT: [Rgb; 7] = [
    [236.0, 238.0, 240.0],
    [210.0, 214.0, 216.0],
    [52.0, 58.0, 66.0],
    [150.0, 156.0, 162.0],
    [178.0, 44.0, 38.0],
    [40.0, 86.0, 152.0],
    [226.0, 182.0, 60.0],
];

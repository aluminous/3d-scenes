//! The islands: four towns joined by bridges, an airport on an island of its own, and wild islands around them.

pub mod airport;
mod car_park;
mod planes;
mod shore;
mod straits;
mod terraces;

use std::cell::RefCell;

use super::harbour::{lighthouse, marina, Light};
use super::hills::tunnels;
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
}
impl Oval {
    /// How far out a spot lies: 0 in the middle, 1 at the edge.
    fn out(&self, x: f64, z: f64) -> f64 {
        let (c, s) = (cos(self.turn), sin(self.turn));
        let (dx, dz) = (x - self.c[0], z - self.c[1]);
        hypot((dx * c + dz * s) / self.r[0], (-dx * s + dz * c) / self.r[1])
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
        let (h, q) = (self.h, self.oval.out(x, z));
        if q > 1.25 {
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
            Town { oval: Oval { c, r, turn }, streets, beach }
        };
        let towns = [
            town([-20.0, -330.0], 0.0, [750.0, 480.0], -0.1, -0.14, [0.3, 0.49]),
            town([1200.0, -40.0], 40.0, [385.0, 610.0], 0.24, 0.3, [0.86, 0.2]),
            town([-900.0, 690.0], 40.0, [500.0, 310.0], 0.36, 0.42, [0.12, 0.66]),
            town([430.0, -1470.0], 40.0, [660.0, 310.0], 0.1, 0.06, [0.52, 0.98]),
        ];
        let mut isle = |x: f64, z: f64, a: f64, b: f64, turn: f64, h: f64| Wild {
            oval: Oval { c: near([x, z], 60.0), r: [a, b], turn },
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
            loops.push(Loop::new(pts, move |_, _, q| u8::from(t.sandy(q))));
        }
        loops.push(Loop::new(airport::outline(), |_, _, _| 0));
        for &w in wild {
            let pts = blob(w.oval.c, w.oval.r, w.oval.turn, rng, 0.16, 30);
            let cliff = move |x: f64, z: f64| w.h > 60.0 && noise2(x / 260.0 + seed, z / 260.0) > 0.6;
            loops.push(Loop::new(pts, move |x, z, _| if cliff(x, z) { 2 } else { 1 }));
        }
        loops.push(Loop::new(blob(ROCK, [74.0, 52.0], 0.4, rng, 0.12, 18), |_, _, _| 2));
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
        let f = airport::axes();
        airport::airport(city, cx, &f);
        expressway(city, cx, road, &|_, _| false);
        car_park(city, &Axes::new(f.at(-250.0, HALF_WIDE - 78.0), f.u), 1.2);
        // no cars where the expressway comes down to the ground
        let low = Shelf::new(road, 20.0);
        city.lots.retain(|l| {
            let [x, y, z] = l.p;
            low.at(x, z).is_none_or(|(d, h, _)| d > 14.0 || y > h || h - 2.8 > y + 2.0)
        });
        railway(city, cx, track, &|_| false);
        tunnels(city, cx, Way::Road, 27.0, 9.4);
        tunnels(city, cx, Way::Track, 11.6, 8.8);
        city.stations = pick_stations(cx, track, 3, &|_, _| true);
        for d in city.stations.clone() {
            station(city, cx, track, d, 170.0, 22);
        }
        let islet = tower_islet(city, cx);
        if let Some((o, n)) = landing(cx, [-230.0, 160.0], -23.0) {
            city.moor(4, o[0], o[1], atan2(-n[0], n[1]), 1.0);
            city.view("liner", "Cruise ship", up(o, 14.0), 0.5, 0.3, 360.0);
        }
        let light = Light { h: 30.0, name: Some("Lighthouse"), ..Light::default() };
        lighthouse(city, ROCK, cx.ground(ROCK[0], ROCK[1]).max(2.0), light);
        lagoon(city, cx);
        for shore in cx.shores.iter().take(self.towns.len()) {
            beach_life(city, cx, shore, &|_, _| true, 15.0);
        }
        if let Some(shore) = cx.shores.first() {
            let i = round(shore.n as f64 * 0.4) as i32;
            let n = shore.normal(i);
            city.view("beach", "Beach", up(shore.at(i, 20.0), 3.0), atan2(-n[0], -n[1]) - 0.4, 0.34, 260.0);
        }
        if let Some((c, n)) = landing(cx, [-560.0, 860.0], -120.0) {
            marina(city, cx, c, n, 4, 60.0, 170.0);
        }
        for (kind, course, v, s0) in COURSES {
            lane(city, kind, course, v, s0, 1.0);
        }
        let keep = [[-130.0, 1240.0, 130.0], [-250.0, 180.0, 150.0], [150.0, 900.0, 190.0]];
        let avoid: Vec<P3> = islet.iter().map(|c| [c[0], c[1], 150.0]).chain(keep).collect();
        sailing(city, cx, 24, [-1500.0, 200.0, 1900.0, 1900.0], &avoid);
        sailing(city, cx, 12, [-600.0, -1300.0, 1900.0, -760.0], &[]);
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

/// Boats on their rounds: kind, course, speed, where it starts.
const COURSES: [(u8, &[P2], f64, f64); 8] = [
    (
        0,
        &[
            [-300.0, 330.0],
            [60.0, 420.0],
            [560.0, 420.0],
            [760.0, 640.0],
            [500.0, 680.0],
            [40.0, 620.0],
            [-330.0, 520.0],
        ],
        8.0,
        0.0,
    ),
    (
        0,
        &[
            [-190.0, 1080.0],
            [-180.0, 760.0],
            [-150.0, 470.0],
            [420.0, 470.0],
            [650.0, 700.0],
            [640.0, 1040.0],
            [200.0, 1100.0],
        ],
        7.0,
        300.0,
    ),
    (2, &[[620.0, 180.0], [760.0, 120.0], [830.0, 330.0], [700.0, 560.0], [480.0, 520.0], [470.0, 330.0]], 10.0, 0.0),
    (
        0,
        &[[700.0, 360.0], [860.0, 760.0], [1200.0, 940.0], [1500.0, 1050.0], [1100.0, 1120.0], [700.0, 900.0]],
        8.0,
        500.0,
    ),
    (
        2,
        &[[-300.0, -960.0], [160.0, -1010.0], [640.0, -960.0], [900.0, -880.0], [560.0, -1060.0], [60.0, -1090.0]],
        11.0,
        200.0,
    ),
    (1, &[[1700.0, 300.0], [1720.0, -200.0], [1900.0, -900.0], [2300.0, -700.0], [2000.0, 0.0]], 5.0, 0.0),
    (
        0,
        &[
            [-700.0, 260.0],
            [-1000.0, 180.0],
            [-1330.0, 330.0],
            [-1560.0, 640.0],
            [-1500.0, 1080.0],
            [-1000.0, 1150.0],
            [-560.0, 1190.0],
            [-215.0, 1060.0],
            [-200.0, 720.0],
            [-420.0, 400.0],
        ],
        6.0,
        900.0,
    ),
    (
        3,
        &[
            [2500.0, 2300.0],
            [1500.0, 1700.0],
            [300.0, 1720.0],
            [-900.0, 1700.0],
            [-2300.0, 1800.0],
            [-1500.0, 2500.0],
            [600.0, 2700.0],
        ],
        5.0,
        2600.0,
    ),
];

/// The spot d metres inland from the shore nearest to a place, and the direction inland.
fn landing(cx: &Ctx, at: P2, d: f64) -> Option<(P2, P2)> {
    let l = near_shore(cx, at[0], at[1])?;
    let shore = &cx.shores[l.s];
    Some((shore.at(l.i, d), shore.normal(l.i)))
}

/// The observation tower on a round islet of its own, which a footbridge leads to. Returns the middle of the islet.
fn tower_islet(city: &mut City, cx: &Ctx) -> Option<P2> {
    let (o, n) = landing(cx, [330.0, 130.0], 0.0)?;
    let f = Axes::new(o, [-n[0], -n[1]]);
    let c = f.at(178.0, 0.0);
    let (quay, walk, sea) = (city.mats.quay, city.mats.walk, city.sea);
    let (rim, step) = (ngon(c, 84.0, 84.0, 64), ngon(c, 87.0, 87.0, 64));
    city.at(c);
    city.b.walls(&rim, sea - 4.0, 1.4, &quay);
    city.g.cap(&rim, 1.4, &walk.tone(250.0));
    city.b.walls(&step, sea - 4.0, sea + 1.4, &quay);
    city.g.cap(&step, sea + 1.4, &walk);
    let p = ngon(c, 68.0, 68.0, 40);
    at_level(city, 1.0, |city| landmark(city, cx, "tower", &Plot { p: &p, c, site: None, gf: None }));
    // a ring of palms, open where the bridge arrives
    let gate = atan2(-f.u[1], -f.u[0]);
    for i in 0..34 {
        let a = i as f64 / 34.0 * TAU;
        if atan2(sin(a - gate), cos(a - gate)).abs() > 0.12 {
            city.tree_at(c[0] + cos(a) * 77.0, c[1] + sin(a) * 77.0, 1.0, PALM, 1.4);
        }
    }
    let (a, b) = (f.at(-8.0, 0.0), f.at(97.0, 0.0));
    let deck = (0..=20).map(|i| i as f64 / 20.0).map(|t| up(mix2(a, b, t), 1.5 + 5.0 * sin(PI * t))).collect();
    let deck = Rc::new(Path::new(deck));
    bridge(city, cx, &BridgePlan { kind: Bridge::Girder, deck, a, b, w: 4.4, s: 1.0, posts: 30, piers: 2 });
    city.top(rim, 1.4);
    Some(c)
}

/// The lagoon between two sandy islands, with huts on stilts and a beach.
fn lagoon(city: &mut City, cx: &Ctx) {
    let Some((o, n)) = landing(cx, [150.0, 890.0], 6.0) else { return };
    let f = Axes::new(o, [-n[0], -n[1]]);
    let pier = [[0.0, 0.0], [40.0, 0.0], [86.0, 14.0], [128.0, 52.0], [150.0, 108.0], [146.0, 170.0], [112.0, 218.0]];
    lagoon_huts(city, cx, &pier.map(|p| f.at(p[0], p[1])));
    city.view("huts", "Lagoon huts", f.up(100.0, 90.0, 3.0), atan2(f.u[0], f.u[1]) + 0.5, 0.34, 270.0);
    if let Some(l) = near_shore(cx, 330.0, 960.0) {
        beach_life(city, cx, &cx.shores[l.s], &|_, _| true, 11.0);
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

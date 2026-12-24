//! The hills: a town on a strait, ringed by steep green hills. A castle, an observatory and a cable car look down on it.

use std::cell::OnceCell;

use super::cableway::cableway;
use super::rows::{row_houses, Rows};
use super::spans::stayed;
use super::tunnels::tunnels;
use super::waterside::finger_piers;
use super::*;
use crate::landmarks::{expressway, pick_stations, railway, station};
use crate::lay::line_field;

mod cascade;
mod castle;
mod observatory;

pub use cascade::cascade;
pub use castle::castle;
pub use observatory::observatory;

/// A round hill: where its top is, how high it rises, how wide it is.
#[derive(Clone, Copy, Debug)]
struct Hill {
    top: P2,
    h: f64,
    r: f64,
}
const fn hill(x: f64, z: f64, h: f64, r: f64) -> Hill {
    Hill { top: [x, z], h, r }
}
/// All hills. Every seed moves and stretches them a little, except the castle rock and those across the strait.
const HILLS: [Hill; 16] = [
    hill(430.0, -780.0, 125.0, 225.0),
    hill(-620.0, -430.0, 158.0, 295.0),
    hill(690.0, 250.0, 118.0, 320.0),
    hill(-390.0, 650.0, 98.0, 255.0),
    hill(1500.0, -300.0, 175.0, 520.0),
    hill(-1250.0, 500.0, 112.0, 300.0),
    hill(-620.0, 1560.0, 140.0, 460.0),
    hill(1050.0, 1250.0, 160.0, 480.0),
    hill(2500.0, 900.0, 230.0, 640.0),
    hill(2600.0, -1000.0, 190.0, 560.0),
    hill(300.0, 2900.0, 180.0, 620.0),
    hill(-1390.0, -700.0, 26.0, 210.0),
    hill(-2150.0, -2560.0, 270.0, 430.0),
    hill(-3000.0, -2800.0, 330.0, 620.0),
    hill(-2500.0, -3800.0, 380.0, 800.0),
    hill(-4300.0, -3200.0, 420.0, 900.0),
];
/// Hills with something special on them.
const OBSERVATORY: usize = 0;
const CASTLE: usize = 1;
const CASCADE: usize = 2;
/// The first hill across the strait.
const ACROSS: usize = 12;

/// How far away the sides of the map are.
const FAR: f64 = 14000.0;
/// The land south of the strait.
const COAST: [P2; 17] = [
    [-2400.0, FAR],
    [-2300.0, 4000.0],
    [-2100.0, 1800.0],
    [-1900.0, 900.0],
    [-1750.0, 200.0],
    [-1600.0, -500.0],
    [-1300.0, -1050.0],
    [-800.0, -1330.0],
    [-200.0, -1420.0],
    [400.0, -1380.0],
    [950.0, -1480.0],
    [1500.0, -1800.0],
    [2100.0, -2300.0],
    [3000.0, -2900.0],
    [5000.0, -3500.0],
    [FAR, -4200.0],
    [FAR, FAR],
];
/// The headland across the strait.
const HEADLAND: [P2; 11] = [
    [-FAR, -2600.0],
    [-5000.0, -2300.0],
    [-3400.0, -2050.0],
    [-2500.0, -1900.0],
    [-1900.0, -1950.0],
    [-1500.0, -2250.0],
    [-1350.0, -2700.0],
    [-1700.0, -3200.0],
    [-2300.0, -4200.0],
    [-2600.0, -FAR],
    [-FAR, -FAR],
];

/// The expressway: x, z, height. It passes under the castle and crosses the strait.
const ROAD: [P3; 22] = [
    [420.0, 4300.0, 90.0],
    [230.0, 3000.0, 60.0],
    [130.0, 1950.0, 26.0],
    [120.0, 1200.0, 24.0],
    [140.0, 700.0, 24.0],
    [120.0, 300.0, 25.0],
    [0.0, 20.0, 25.0],
    [-200.0, -190.0, 23.0],
    [-400.0, -310.0, 21.0],
    [-640.0, -400.0, 21.0],
    [-900.0, -430.0, 23.0],
    [-1110.0, -480.0, 28.0],
    [-1250.0, -610.0, 35.0],
    [-1369.0, -860.0, 42.0],
    [-1500.0, -1133.0, 47.0],
    [-1630.0, -1405.0, 49.0],
    [-1760.0, -1677.0, 47.0],
    [-1890.0, -1950.0, 43.0],
    [-2010.0, -2200.0, 40.0],
    [-2200.0, -2550.0, 40.0],
    [-2700.0, -3000.0, 60.0],
    [-3700.0, -3500.0, 80.0],
];
/// The railway goes round the town, 15 m up.
const TRACK: [P2; 13] = [
    [-330.0, 190.0],
    [-60.0, 330.0],
    [230.0, 330.0],
    [480.0, 180.0],
    [720.0, -60.0],
    [800.0, -420.0],
    [700.0, -800.0],
    [420.0, -1090.0],
    [0.0, -1130.0],
    [-420.0, -1010.0],
    [-700.0, -760.0],
    [-800.0, -420.0],
    [-620.0, -60.0],
];

/// The rounds of ships on the strait: kind, speed, how far along the round they start, course.
#[rustfmt::skip]
const ROUNDS: [(u8, f64, f64, &[P2]); 4] = [
    (boat::FERRY, 8.0, 0.0, &[
        [-100.0, -1600.0], [-700.0, -1900.0], [-1100.0, -2600.0], [-600.0, -2900.0], [100.0, -2300.0], [200.0, -1700.0],
    ]),
    (boat::CONTAINER_SHIP, 6.0, 2700.0, &[
        [-4200.0, -1200.0], [-2600.0, -1420.0], [-1640.0, -1430.0], [-900.0, -1700.0], [-100.0, -2100.0],
        [800.0, -2400.0], [900.0, -2900.0], [0.0, -2700.0], [-900.0, -2100.0], [-1640.0, -1560.0], [-2600.0, -1640.0],
        [-4200.0, -1700.0],
    ]),
    (boat::FERRY, 7.0, 500.0, &[
        [300.0, -1580.0], [900.0, -1750.0], [1300.0, -2200.0], [700.0, -2500.0], [250.0, -1900.0],
    ]),
    (boat::TUG, 4.0, 0.0, &[[-300.0, -1670.0], [-60.0, -1800.0], [300.0, -1700.0], [60.0, -1590.0]]),
];

/// The open country before beaches and cliffs shape it.
#[derive(Clone, Debug)]
struct Relief {
    hills: [Hill; 16],
    /// makes the noise of every seed its own
    phase: f64,
}
impl Relief {
    fn at(&self, x: f64, z: f64) -> f64 {
        let mut h = 4.0 + 5.0 * noise2(x / 300.0 + self.phase, z / 300.0);
        for k in &self.hills {
            h += bump(x, z, k.top, k.r, k.h);
        }
        let range = smooth(2300.0, 5200.0, (x + z) * 0.707);
        if range > 0.0 {
            h += range * (90.0 + 420.0 * ridged(x / 2600.0 + self.phase, z / 2600.0, 5));
        }
        h
    }
}

pub struct Hills {
    facts: Facts,
    relief: Relief,
    coast: Vec<P2>,
    peaks: Peaks,
    /// distances between the lines of the street grid, and how far it is turned
    si: Vec<f64>,
    sj: Vec<f64>,
    turn: f64,
    /// where the cable car starts in the town and ends at the castle, if both found room
    cable: OnceCell<[P2; 2]>,
}
impl Hills {
    pub fn make(rng: &mut Rng, tuned: bool) -> Self {
        let phase = rng.next() * 9.0;
        let mut coast = COAST.to_vec();
        for p in coast.iter_mut().filter(|p| hypot(p[0], p[1]) <= 3000.0) {
            *p = moved(rng, tuned, *p, 50.0);
        }
        let mut hills = HILLS;
        for (i, k) in hills.iter_mut().enumerate().take(ACROSS) {
            if i != CASTLE {
                k.top = moved(rng, tuned, k.top, 70.0);
                k.h *= if tuned { 1.0 } else { rng.range(0.75, 1.2) };
            }
        }
        let centre = moved(rng, tuned, [10.0, -260.0], 60.0);
        let list = vec![
            [centre[0], centre[1], 215.0, 1.0],
            [230.0, -520.0, 170.0, 0.62],
            [-120.0 + shift(rng, tuned, 80.0), -960.0, 220.0, 0.4],
            [950.0 + shift(rng, tuned, 100.0), -950.0, 240.0, 0.42],
        ];
        let usual = Facts::default();
        let facts = Facts {
            steep: 0.3,
            balloons: vec![
                [-260.0, 300.0, 120.0, 1.0],
                [520.0, 330.0, -420.0, 1.0],
                [-1000.0, 330.0, -160.0, 1.1],
                [330.0, 230.0, 480.0, 0.8],
                [900.0, 380.0, -900.0, 1.1],
            ],
            view: View { target: [-190.0, 50.0, -180.0], az: 0.6, el: 0.31, dist: 1560.0, ..usual.view },
            air: [1900.0, 7600.0],
            ..usual
        };
        Self {
            facts,
            relief: Relief { hills, phase },
            coast,
            peaks: Peaks { list, seed: phase },
            si: spaced(rng, 5400.0, 80.0, 112.0),
            sj: spaced(rng, 4900.0, 76.0, 102.0),
            turn: 0.157 + shift(rng, tuned, 0.2),
            cable: OnceCell::new(),
        }
    }
}
/// A spot moved by up to k either way, except in the tuned layout.
fn moved(rng: &mut Rng, tuned: bool, p: P2, k: f64) -> P2 {
    [p[0] + shift(rng, tuned, k), p[1] + shift(rng, tuned, k)]
}

impl Place for Hills {
    fn facts(&self) -> &Facts {
        &self.facts
    }
    fn loops(&self) -> Vec<Loop> {
        let town = |x, z, _| {
            if x > 1750.0 || (x < -1480.0 && z > -420.0) {
                Coast::Beach
            } else if x < -1050.0 && z < -400.0 {
                Coast::Cliff
            } else {
                Coast::Low
            }
        };
        vec![Loop::new(self.coast.clone(), town), Loop::new(HEADLAND.to_vec(), |_, _, _| Coast::Cliff)]
    }
    fn grids(&self) -> Vec<GridPlan> {
        let (relief, phase) = (self.relief.clone(), self.relief.phase);
        vec![GridPlan {
            a0: -2700.0,
            b0: -2500.0,
            si: self.si.clone(),
            sj: self.sj.clone(),
            map: Box::new(turned(self.turn, 14.0, 16.0, phase, phase * 2.0)),
            av_i: Box::new(|i| i % 6 == 2),
            av_j: Box::new(|j| j % 5 == 2),
            inside: Box::new(move |x, z| {
                let edge = 1900.0 + 240.0 * noise2(x / 380.0 + phase, z / 380.0);
                let cliffs = x < -1060.0 && z < -330.0;
                hypot(x, (z + 150.0) * 1.04) < edge && !cliffs && relief.at(x, z) < 175.0
            }),
            ..GridPlan::default()
        }]
    }
    fn hill(&self, x: f64, z: f64, _d: f64) -> f64 {
        self.relief.at(x, z)
    }
    fn dens(&self, x: f64, z: f64) -> f64 {
        self.peaks.at(x, z)
    }
    /// Houses stay low below the cable car.
    fn front(&self, x: f64, z: f64) -> f64 {
        if self.cable.get().is_some_and(|c| off_line(*c, x, z) < 60.0) {
            0.36
        } else {
            1.0
        }
    }
    fn lines(&self, city: &mut City, cx: &mut Ctx) {
        step!("R.lines");
        let road = lifted(&ROAD, 12.0);
        let track = Path::smooth(&TRACK.map(|p| up(p, 15.0)), true, 12.0);
        let open = |p: P3| cx.relief(p[0], p[2]) < p[1] + 11.0;
        let (hway, rail) = (line_field(&road, open), line_field(&track, open));
        (cx.hway, cx.rail) = (hway, rail);
        (cx.road, cx.track) = (Some(Rc::new(road)), Some(Rc::new(track)));
        city.trains = 4;
    }
    fn reserve(&self, city: &mut City, cx: &mut Ctx) {
        step!("R.reserve");
        let usual = Wish::default;
        let within = |reach: f64| Wish { reach, ..usual() };
        let [lookout, castle, garden] = [OBSERVATORY, CASTLE, CASCADE].map(|k| self.relief.hills[k].top);
        let keep = cx.reserve("castle", castle, 2, 2, Wish { over: true, h: Some(146.0), ..usual() });
        cx.reserve("observatory", lookout, 1, 1, Wish { over: true, ..usual() });
        let base = cx.reserve("pocket", [-330.0, 90.0], 1, 1, usual());
        cx.reserve("trio", [30.0, -330.0], 1, 1, usual());
        cx.reserve("twist", [150.0, -230.0], 1, 1, usual());
        cx.reserve("halo", [-90.0, -420.0], 1, 1, usual());
        cx.reserve("basalt", [260.0, -470.0], 1, 1, usual());
        cx.reserve("dome", [260.0, -60.0], 2, 1, usual());
        cx.reserve("square", [90.0, -120.0], 1, 1, usual());
        let foot = [garden[0] - 31.0, garden[1] + 200.0];
        cx.reserve("cascade", foot, 1, 1, Wish { drape: true, ..within(260.0) });
        cx.reserve("wheel", [60.0, -1240.0], 1, 1, usual());
        cx.reserve("park", [-80.0, 420.0], 2, 2, usual());
        cx.reserve("park", [980.0, -760.0], 2, 2, within(420.0));
        cx.reserve("stadium", [1150.0, -1180.0], 3, 3, within(520.0));
        cx.reserve("park", [-900.0, 60.0], 2, 2, within(380.0));
        for _ in 0..16 {
            let at = [city.rng.range(-1500.0, 1700.0), city.rng.range(-1300.0, 1500.0)];
            cx.reserve("pocket", at, 1, 1, usual());
        }
        if let (Some(base), Some(keep)) = (base, keep) {
            self.cable.get_or_init(|| [base.c, keep.c]);
        }
    }
    /// Rows of small houses round a green, away from the centre.
    fn slope(&self, city: &mut City, cx: &Ctx, _p: &[P2], inner: &[P2], gf: Slope, c: P2, d: f64) -> bool {
        step!("R.slope", false);
        if cx.dens(c[0], c[1]) > 0.24 || city.rng.chance(0.2) || poly_area(inner) < 900.0 {
            return false;
        }
        let grass = city.mats.grass;
        city.g.buf().drape(inner, gf, 0.42, &grass, 0.25);
        row_houses(city, cx, inner, false, gf, Rows { h: [8.5, 13.5], fine: d < 1050.0, ..Rows::default() });
        let f = obb(inner);
        for _ in 0..7 {
            let mut some = |k: f64| city.rng.range(-k, k);
            let x = c[0] + some(0.24) * f.w * f.u[0] - some(0.2) * f.d * f.u[1];
            let z = c[1] + some(0.24) * f.w * f.u[1] + some(0.2) * f.d * f.u[0];
            if !cx.blocked(&[[x, z]; 3], 2.0) {
                let (s, conifer) = (city.rng.range(0.55, 1.0), city.rng.chance(0.2));
                city.tree_at(x, z, s, if conifer { CONIFER } else { BROADLEAF }, gf(x, z) + 0.3);
            }
        }
        true
    }
    fn build(&self, city: &mut City, cx: &Ctx) {
        step!("R.build");
        let (Some(road), Some(track)) = (&cx.road, &cx.track) else { return };
        let bridge = stayed(city, road, along(road, -1232.0, -580.0), along(road, -2004.0, -2185.0), 176.0);
        expressway(city, cx, road, &*bridge.skip);
        railway(city, cx, track, &|_| false);
        tunnels(city, cx, Way::Road, 27.0, 9.4);
        tunnels(city, cx, Way::Track, 11.6, 8.8);
        let c = bridge.c;
        city.view("bridge", "Strait bridge", [c[0] + 120.0, 40.0, c[2] + 120.0], 1.15, 0.2, 900.0);

        let clear = |p: P3, _| hypot(p[0], p[2]) < 1500.0 && cx.ground(p[0], p[2]) < p[1] - 4.0;
        city.stations = pick_stations(cx, track, 2, &clear);
        for d in city.stations.clone() {
            station(city, cx, track, d, 170.0, 22);
        }
        if let Some(d) = city.stations.first() {
            let p = track.at(*d);
            city.view("station", "Rail station", [p[0], 14.0, p[2]], 0.8, 0.42, 260.0);
        }
        if let Some([base, keep]) = self.cable.get() {
            let (u, l) = (unit(*base, *keep), dist2(*keep, *base));
            let stop = |k: f64, h: f64| [base[0] + u[0] * k, base[1] + u[1] * k, h];
            let stops = [stop(0.0, 11.0), stop(l * 0.3, 36.0), stop(l * 0.6, 30.0), stop(l - 88.0, 11.0)];
            cableway(city, cx, &stops, 10);
        }
        let mut piers = Vec::new();
        if let Some(near) = near_shore(cx, 100.0, -1400.0) {
            let shore = &cx.shores[near.s];
            let at: Vec<i32> = PIERS.iter().filter_map(|x| north_shore(shore, *x)).collect();
            finger_piers(city, shore, &at, 110.0, 24.0);
            piers = at.iter().map(|i| shore.at(*i, -70.0)).map(|[x, z]| [x, z, 75.0]).collect();
        }
        boats(city, cx, &piers);
    }
    fn wood(&self, x: f64, z: f64, _h: f64, sl: f64, d: f64) -> f64 {
        if d < 26.0 {
            return 0.0;
        }
        let n = noise2(x / 150.0 + self.relief.phase, z / 150.0) * 0.62 + noise2(x / 47.0, z / 47.0) * 0.3;
        smooth(0.42, 0.62, n + (sl * 0.3).min(0.16)) * 0.85
    }
    fn pine(&self, _x: f64, _z: f64, _h: f64) -> f64 {
        0.34
    }
    /// Level, low ground in the south-east, outside the town.
    fn field(&self, x: f64, z: f64, h: f64, sl: f64, _d: f64) -> f64 {
        if x + z <= 0.0 {
            return 0.0;
        }
        smooth(90.0, 40.0, h) * smooth(0.14, 0.07, sl) * smooth(1700.0, 2300.0, hypot(x, z))
    }
}

/// Distance from the straight line between two spots.
fn off_line([a, b]: [P2; 2], x: f64, z: f64) -> f64 {
    let (ex, ez) = (b[0] - a[0], b[1] - a[1]);
    let t = clamp(((x - a[0]) * ex + (z - a[1]) * ez) / (ex * ex + ez * ez), 0.0, 1.0);
    hypot(x - a[0] - ex * t, z - a[1] - ez * t)
}

/// Where piers stand on the shore of the town: x.
const PIERS: [f64; 7] = [-420.0, -300.0, -180.0, 260.0, 380.0, 500.0, 720.0];
/// The point of the north shore that is closest to x.
fn north_shore(shore: &Shore, x: f64) -> Option<i32> {
    let north = shore.p.iter().enumerate().filter(|(_, p)| p[1] < -900.0);
    let near = north.min_by(|(_, p), (_, q)| (p[0] - x).abs().total_cmp(&(q[0] - x).abs()));
    near.map(|(i, _)| i as i32)
}
/// Sailing boats keep away from the piers: x, z, r.
fn boats(city: &mut City, cx: &Ctx, piers: &[P3]) {
    for (kind, v, s0, course) in ROUNDS {
        cruise(city, kind, course, v, s0, 1.0);
    }
    sailing(city, cx, 26, [-1500.0, -2600.0, 1500.0, -1500.0], piers);
    sailing(city, cx, 6, [-2900.0, -900.0, -1900.0, 700.0], &[]);
}

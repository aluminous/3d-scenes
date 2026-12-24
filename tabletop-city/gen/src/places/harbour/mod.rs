//! The harbour: two arms of the sea reach into the town. By the water there are a container port, piers with halls, a
//! marina, a concert hall and two breakwaters.

mod hall;
mod port;

use std::cell::OnceCell;

use super::spans::suspend;
use super::tunnels::tunnels;
use super::waterside::{breakwater, finger_piers, marina, Light};
use super::*;
use crate::landmarks::{expressway, pick_stations, railway, station, Bridge};
use crate::lay::{join_bridge, line_field, Join};

pub use hall::concert_hall;
pub use port::{box_paint, container_port};

/// How far out the land reaches.
const FAR: f64 = 14000.0;
/// The shore from the west round the inner harbour to the container port.
#[rustfmt::skip]
const WEST: [P2; 30] = [
    [-3300.0, 1420.0], [-2450.0, 1120.0], [-1900.0, 1010.0], [-1560.0, 1120.0], [-1300.0, 1190.0], [-1110.0, 1060.0],
    [-1040.0, 800.0], [-1060.0, 520.0], [-960.0, 270.0], [-760.0, 190.0], [-610.0, 330.0], [-520.0, 540.0],
    [-360.0, 680.0], [-190.0, 610.0], [-90.0, 400.0], [-50.0, 150.0], [-10.0, -130.0], [60.0, -400.0], [50.0, -690.0],
    [-60.0, -950.0], [-170.0, -1230.0], [-190.0, -1480.0], [-90.0, -1660.0], [60.0, -1600.0], [120.0, -1380.0],
    [150.0, -1120.0], [270.0, -880.0], [450.0, -640.0], [570.0, -420.0], [640.0, -220.0],
];
/// The shore east of the port.
const EAST: [P2; 6] =
    [[880.0, 850.0], [1090.0, 960.0], [1420.0, 990.0], [1800.0, 930.0], [2350.0, 1080.0], [3300.0, 1330.0]];

/// The course of the expressway: x, z, height.
#[rustfmt::skip]
const ROAD: [P3; 14] = [
    [-5600.0, -1700.0, 13.0], [-3400.0, -1250.0, 13.0], [-2200.0, -760.0, 13.0], [-1350.0, -420.0, 13.0],
    [-760.0, -300.0, 19.0], [-360.0, -268.0, 28.0], [-30.0, -262.0, 34.0], [330.0, -262.0, 38.0], [700.0, -284.0, 34.0],
    [1010.0, -330.0, 27.0], [1380.0, -460.0, 19.0], [2200.0, -900.0, 13.0], [3400.0, -1500.0, 13.0],
    [5600.0, -2300.0, 13.0],
];
/// The course of the railway along which the town is laid out.
#[rustfmt::skip]
const TRACK: [P2; 13] = [
    [-5600.0, -2500.0], [-3400.0, -1900.0], [-2250.0, -1350.0], [-1400.0, -940.0], [-760.0, -770.0], [-180.0, -742.0],
    [220.0, -748.0], [600.0, -770.0], [1150.0, -900.0], [1750.0, -860.0], [2500.0, -1040.0], [3600.0, -1700.0],
    [5600.0, -2600.0],
];
/// Where the railway really runs from the eastern edge of the town on: well away from the expressway.
const TRACK_EAST: [P2; 4] = [[2120.0, -1010.0], [2620.0, -1370.0], [3600.0, -2200.0], [5600.0, -3300.0]];
const TRACK_HEIGHT: f64 = 13.5;

/// Blocks for landmarks and parks: kind, place, size in cells, how far away it may lie.
const SITES: [(&str, P2, [i32; 2], f64); 12] = [
    ("wheel", [-800.0, 90.0], [1, 2], 320.0),
    ("trio", [-470.0, 40.0], [1, 1], 320.0),
    ("twist", [-330.0, -110.0], [1, 1], 320.0),
    ("basalt", [-640.0, -90.0], [1, 1], 320.0),
    ("halo", [800.0, -760.0], [1, 1], 320.0),
    ("dome", [-350.0, 300.0], [2, 1], 320.0),
    ("square", [-250.0, 130.0], [1, 1], 320.0),
    ("stadium", [-1330.0, -40.0], [3, 3], 520.0),
    ("park", [-900.0, -560.0], [3, 3], 420.0),
    ("park", [640.0, -1150.0], [2, 3], 420.0),
    ("park", [1250.0, -760.0], [2, 2], 420.0),
    ("park", [-250.0, -480.0], [2, 2], 320.0),
];

/// The rounds of ships and boats: kind, speed, how far along the round they start, course.
#[rustfmt::skip]
const ROUNDS: [(u8, f64, f64, &[P2]); 6] = [
    (boat::FERRY, 7.0, 0.0, &[
        [40.0, 330.0], [180.0, 420.0], [420.0, 300.0], [560.0, 60.0], [470.0, -120.0], [250.0, -160.0], [175.0, -60.0],
        [160.0, 60.0],
    ]),
    (boat::CONTAINER_SHIP, 5.5, 700.0, &[
        [60.0, 1180.0], [240.0, 760.0], [400.0, 430.0], [500.0, 120.0], [440.0, -90.0], [290.0, -120.0], [180.0, 40.0],
        [120.0, 380.0], [20.0, 800.0], [-60.0, 1180.0], [-250.0, 2000.0], [-100.0, 3000.0], [400.0, 3200.0],
        [500.0, 2400.0], [200.0, 1600.0],
    ]),
    (boat::FERRY, 8.0, 600.0, &[
        [160.0, 180.0], [240.0, 700.0], [120.0, 1300.0], [-500.0, 1700.0], [-1100.0, 1800.0], [-600.0, 2100.0],
        [260.0, 1600.0], [330.0, 1190.0], [420.0, 800.0], [330.0, 300.0],
    ]),
    (boat::TUG, 4.0, 100.0, &[[380.0, 500.0], [560.0, 250.0], [470.0, 40.0], [300.0, 260.0]]),
    (boat::LAUNCH, 9.0, 0.0, &[
        [-640.0, 640.0], [-560.0, 860.0], [-260.0, 980.0], [160.0, 900.0], [100.0, 640.0], [-60.0, 900.0],
        [-420.0, 1060.0], [-700.0, 900.0],
    ]),
    // between the columns of the railway and through the middle of the bridge
    (boat::FREIGHTER, 5.0, 300.0, &[
        [200.0, -430.0], [162.5, -745.0], [-20.0, -1250.0], [-90.0, -1480.0], [0.0, -1480.0], [5.0, -1250.0],
        [140.0, -910.0], [216.5, -745.0], [300.0, -440.0],
    ]),
];

/// Quays and meadows in the town, a cliff on the cape west of it, beaches further out.
fn shore_kind(x: f64, z: f64) -> Coast {
    if z <= 600.0 || (-1180.0..=1500.0).contains(&x) {
        Coast::Low
    } else if x > -1720.0 && x < 0.0 {
        Coast::Cliff
    } else {
        Coast::Beach
    }
}

pub struct Harbour {
    facts: Facts,
    /// shifts the noise, so that every seed has hills and woods of its own
    phase: f64,
    shore: Vec<P2>,
    centres: Peaks,
    /// distances between the streets, and how far their grid is turned
    columns: Vec<f64>,
    rows: Vec<f64>,
    turn: f64,
    /// tells how far the railway is
    track: OnceCell<NearLine>,
}
impl Harbour {
    pub fn make(rng: &mut Rng, tuned: bool) -> Self {
        let phase = rng.next() * 9.0;
        let mut j = |k: f64| shift(rng, tuned, k);
        let mut near = |p: &P2| [p[0] + j(45.0), p[1] + j(45.0)];
        let mut shore = vec![[-FAR, 2600.0], [-6200.0, 2100.0]];
        shore.extend(WEST.iter().map(&mut near));
        shore.extend(port::quay());
        shore.extend(EAST.iter().map(&mut near));
        shore.extend([[6200.0, 1900.0], [FAR, 2500.0], [FAR, -FAR], [-FAR, -FAR]]);
        let centres = vec![
            [-470.0 + j(60.0), 40.0 + j(80.0), 230.0, 1.0],
            [-560.0 + j(80.0), -560.0 + j(100.0), 250.0, 0.7],
            [760.0 + j(80.0), -760.0 + j(80.0), 300.0, 0.72],
            [-1500.0 + j(200.0), -1300.0 + j(200.0), 420.0, 0.6],
            [1500.0, -1900.0, 520.0, 0.6],
            [100.0, -2300.0, 480.0, 0.55],
        ];
        Self {
            facts: Self::facts(),
            phase,
            shore,
            centres: Peaks { list: centres, seed: phase },
            columns: spaced(rng, 5500.0, 82.0, 120.0),
            rows: spaced(rng, 4350.0, 78.0, 112.0),
            turn: 0.06 + shift(rng, tuned, 0.12),
            track: OnceCell::new(),
        }
    }
    fn facts() -> Facts {
        Facts {
            balloons: vec![
                [-330.0, 250.0, -150.0, 1.0],
                [420.0, 330.0, -900.0, 1.0],
                [-900.0, 300.0, -700.0, 1.1],
                [300.0, 210.0, 420.0, 0.8],
                [900.0, 340.0, -1350.0, 1.1],
            ],
            view: View {
                label: String::new(),
                target: [70.0, 10.0, 130.0],
                az: -0.1,
                el: 0.36,
                dist: 1700.0,
                was: None,
            },
            ..Facts::default()
        }
    }
}
impl Place for Harbour {
    fn facts(&self) -> &Facts {
        &self.facts
    }
    fn loops(&self) -> Vec<Loop> {
        vec![Loop::new(self.shore.clone(), |x, z, _| shore_kind(x, z))]
    }
    fn grids(&self) -> Vec<GridPlan> {
        let ph = self.phase;
        let inside = move |x: f64, z: f64| {
            let edge = 2350.0 + 260.0 * noise2(x / 420.0 + ph, z / 420.0);
            let cape = x < -1150.0 && z > 560.0;
            let beach = x > 1350.0 && z > 640.0;
            hypot(x - 100.0, (z + 500.0) * 1.02) < edge && !port::covers(x, z) && !cape && !beach
        };
        vec![GridPlan {
            a0: -2750.0,
            b0: -3000.0,
            si: self.columns.clone(),
            sj: self.rows.clone(),
            map: Box::new(turned(self.turn, 70.0, 80.0, ph, ph * 2.0)),
            av_i: Box::new(|i| i % 5 == 2),
            av_j: Box::new(|j| j % 5 == 3),
            inside: Box::new(inside),
            ..GridPlan::default()
        }]
    }
    fn hill(&self, x: f64, z: f64, _d: f64) -> f64 {
        let (q, ph) = (hypot(x - 200.0, z - 100.0), self.phase);
        let low = smooth(1500.0, 3600.0, q) * (40.0 + 150.0 * rolling(x / 1300.0 + ph, z / 1300.0, 4)).max(0.0);
        let north = smooth(3200.0, 7600.0, q) * smooth(400.0, -2600.0, z);
        let high = north * (120.0 + 620.0 * ridged(x / 3100.0 + ph, z / 3100.0, 5));
        low + high + bump(x, z, [-1420.0, 930.0], 230.0, 46.0)
    }
    fn dens(&self, x: f64, z: f64) -> f64 {
        self.centres.at(x, z)
    }
    fn front(&self, _x: f64, z: f64) -> f64 {
        if z > 330.0 {
            0.7
        } else {
            1.0
        }
    }
    fn lines(&self, _city: &mut City, cx: &mut Ctx) {
        step!("R.lines");
        let (road, first) = (lifted(&ROAD, 14.0), lifted_at(&TRACK, TRACK_HEIGHT, 12.0));
        cx.hway = line_field(&road, |_| true);
        cx.rail = line_field(&first, |_| true);
        let mut course: Vec<P2> = first.p.iter().filter(|p| p[0] < 1700.0).map(|p| [p[0], p[2]]).collect();
        course.extend(TRACK_EAST);
        let track = Rc::new(lifted_at(&course, TRACK_HEIGHT, 12.0));
        self.track.get_or_init(|| NearLine::new(&track, 40.0));
        cx.road = Some(Rc::new(road));
        cx.track = Some(track);
        cx.paved = vec![port::axes().rect(-13.0, 739.0, -26.0, 311.0)];
    }
    fn reserve(&self, city: &mut City, cx: &mut Ctx) {
        step!("R.reserve");
        for (kind, at, [m, n], reach) in SITES {
            cx.reserve(kind, at, m, n, Wish { reach, ..Wish::default() });
        }
        for _ in 0..24 {
            let at = [city.rng.range(-1700.0, 1700.0), city.rng.range(-2200.0, 700.0)];
            cx.reserve("pocket", at, 1, 1, Wish::default());
        }
    }
    fn bridges(&self, city: &mut City, cx: &Ctx) {
        step!("R.bridges");
        join_bridge(city, cx, 10.0, -1130.0, Bridge::Arch, Join { max: 460.0, s: 0.95, ..Join::default() });
        cx.gate(-20.0, -262.0, 34.0);
        cx.gate(640.0, -278.0, 34.0);
    }
    /// No street runs through the container port.
    fn no_street(&self, x: f64, z: f64, w: f64) -> bool {
        let [a, b] = port::axes().local(x, z);
        a > -14.0 - w && a < 740.0 + w && b > -30.0 && b < 283.0 + w
    }
    /// Beyond the edge of the town the railway leaves the course along which the blocks are laid out.
    fn no_block(&self, p: &[P2]) -> bool {
        let (c, n) = (centroid(p), p.len());
        let Some(track) = self.track.get().filter(|_| c[0] >= 1640.0) else { return false };
        let near = |q: P2| track.at(q[0], q[1]).is_some_and(|(d, ..)| d < 10.0);
        (0..n).any(|i| [0.0, 0.25, 0.5, 0.75].iter().any(|&t| near(mix2(p[i], p[(i + 1) % n], t)))) || near(c)
    }
    fn build(&self, city: &mut City, cx: &Ctx) {
        step!("R.build");
        let (Some(road), Some(track)) = (cx.road.clone(), cx.track.clone()) else { return };
        long_lines(city, cx, &road, &track);
        container_port(city);
        waterfront(city, cx);
        boats(city, cx);
    }
    fn wood(&self, x: f64, z: f64, _h: f64, _sl: f64, _d: f64) -> f64 {
        if port::covers(x, z) || (x > 640.0 && x < 1110.0 && z > -240.0 && z < -40.0) {
            return 0.0;
        }
        let n = noise2(x / 190.0 + self.phase, z / 190.0) * 0.75 + noise2(x / 60.0, z / 60.0) * 0.35;
        smooth(0.5, 0.66, n) * 0.85
    }
    fn field(&self, _x: f64, _z: f64, h: f64, sl: f64, _d: f64) -> f64 {
        smooth(70.0, 30.0, h) * smooth(0.16, 0.08, sl)
    }
}

/// The expressway with its suspension bridge, the railway with its stations, and the tunnels of both.
fn long_lines(city: &mut City, cx: &Ctx, road: &Line, track: &Line) {
    let bridge = suspend(city, cx, road, along(road, -118.0, -262.0), along(road, 772.0, -290.0));
    expressway(city, cx, road, &*bridge.skip);
    railway(city, cx, track, &|_| false);
    tunnels(city, cx, Way::Road, 27.0, 9.4);
    tunnels(city, cx, Way::Track, 11.6, 8.8);
    city.view("bridge", "Suspension bridge", [bridge.c[0], 34.0, bridge.c[2]], 0.62, 0.24, 620.0);
    let stations = pick_stations(cx, track, 3, &|p, _| p[0].abs() < 1700.0);
    for &d in &stations {
        station(city, cx, track, d, 170.0, 22);
    }
    if let Some(&d) = stations.first() {
        let p = track.at(d);
        city.view("station", "Rail station", [p[0], 14.0, p[2]], 0.8, 0.42, 260.0);
    }
    city.stations = stations;
}
/// What stands along the inner harbour and off the shore: concert hall, piers, a cruise ship, a marina, breakwaters.
fn waterfront(city: &mut City, cx: &Ctx) {
    // the spot on the shore nearest to another, and the direction from there out to sea
    let bank = |x: f64, z: f64| {
        near_shore(cx, x, z).map(|l| {
            let (shore, n) = (&cx.shores[l.s], cx.shores[l.s].normal(l.i));
            (shore.at(l.i, 0.0), [-n[0], -n[1]])
        })
    };
    if let Some((p, out)) = bank(-335.0, 690.0) {
        concert_hall(city, p, out);
    }
    if let Some(shore) = near_shore(cx, -100.0, 400.0).map(|l| cx.shores[l.s].clone()) {
        let west_bank = |z: f64| {
            let near = |p: &P2| p[0] > -230.0 && p[0] < 30.0 && (p[1] - z).abs() < 14.0;
            let spots = (0..shore.n).filter(|&i| near(&shore.p[i]));
            spots.min_by(|&i, &j| (shore.p[i][1] - z).abs().total_cmp(&(shore.p[j][1] - z).abs())).map(|i| i as i32)
        };
        let at: Vec<i32> = [40.0, -40.0, -120.0, -390.0, -470.0, -550.0].into_iter().filter_map(west_bank).collect();
        finger_piers(city, &shore, &at, 118.0, 26.0);
    }
    if let Some((p, out)) = bank(-92.0, 330.0) {
        let q = [p[0] + out[0] * 23.0, p[1] + out[1] * 23.0];
        city.moor(boat::CRUISE_SHIP, q[0], q[1], atan2(out[0], -out[1]), 1.0);
        city.view("liner", "Cruise ship", [q[0], 14.0, q[1]], 0.9, 0.3, 340.0);
    }
    marina(city, cx, [-780.0, 560.0], [0.0, -1.0], 5, 66.0, 235.0);
    let west = [[-1078.0, 980.0], [-1010.0, 1075.0], [-880.0, 1140.0], [-700.0, 1180.0], [-500.0, 1185.0]];
    breakwater(city, &west, Light { h: 30.0, name: Some("Lighthouse"), ..Light::default() });
    let east = [[930.0, 900.0], [905.0, 1010.0], [800.0, 1110.0], [620.0, 1170.0], [400.0, 1185.0]];
    breakwater(city, &east, Light { h: 22.0, red: false, ..Light::default() });
}
/// Ships and boats on their rounds, and sailing boats outside and in the inner harbour.
fn boats(city: &mut City, cx: &Ctx) {
    for (kind, v, s0, course) in ROUNDS {
        cruise(city, kind, course, v, s0, 1.0);
    }
    // clear of the concert hall, of the breakwaters and of the way in between them
    let quiet = [
        [-335.0, 780.0, 160.0],
        [260.0, 1500.0, 260.0],
        [-1000.0, 1060.0, 130.0],
        [-700.0, 1180.0, 200.0],
        [650.0, 1160.0, 260.0],
        [910.0, 960.0, 110.0],
    ];
    sailing(city, cx, 26, [-1500.0, 880.0, 1900.0, 2300.0], &quiet);
    let quiet = [[380.0, 300.0, 170.0], [-30.0, -20.0, 210.0], [-60.0, 330.0, 170.0]];
    sailing(city, cx, 5, [-100.0, -200.0, 600.0, 900.0], &quiet);
}

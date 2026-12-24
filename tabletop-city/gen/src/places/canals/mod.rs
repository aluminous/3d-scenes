//! The canals: an old town in half circles round a square by the harbour, with ring canals between its belts, ramparts
//! and a moat. Round it lie polders with mills and flowers, a modern town, villages, and a district on the far bank.

mod boats;
pub mod bridges;
pub mod country;
mod landmarks;
pub mod mills;
pub mod rings;
pub mod station;
pub mod town;
pub mod works;

use std::cell::{OnceCell, RefCell};

use super::rows::{row_houses, Rows};
use super::*;
use crate::landmarks::{expressway, pick_stations, railway};
use crate::lay::line_field;
use boats::harbour_boats;
use bridges::bowstring;
use station::{island, station_island, Isle, ISLE};
use town::*;

pub use landmarks::{church, market};

/// How far land and water reach beyond what can be seen.
const FAR: f64 = 14000.0;

/// The course of the expressway: x, z, height.
const ROAD: [P3; 17] = [
    [-4300.0, -1620.0, 11.0],
    [-2600.0, -1130.0, 11.0],
    [-1500.0, -930.0, 11.0],
    [-700.0, -830.0, 11.0],
    [0.0, -800.0, 11.0],
    [480.0, -700.0, 11.0],
    [800.0, -400.0, 11.0],
    [935.0, -20.0, 15.0],
    [985.0, 230.0, 27.0],
    [1010.0, 420.0, 34.0],
    [1040.0, 640.0, 38.0],
    [1070.0, 860.0, 38.0],
    [1095.0, 1080.0, 32.0],
    [1130.0, 1350.0, 22.0],
    [1250.0, 1800.0, 14.0],
    [1700.0, 2700.0, 11.0],
    [2600.0, 4300.0, 11.0],
];
/// The course of the railway.
const TRACK: [P2; 16] = [
    [-4300.0, 1640.0],
    [-2500.0, 940.0],
    [-1500.0, 640.0],
    [-900.0, 500.0],
    [-420.0, ISLE.z0 + 50.0],
    [0.0, ISLE.z0 + 50.0],
    [420.0, ISLE.z0 + 50.0],
    [760.0, 430.0],
    [1000.0, 340.0],
    [1230.0, 170.0],
    [1400.0, -70.0],
    [1480.0, -380.0],
    [1500.0, -760.0],
    [1620.0, -1300.0],
    [2100.0, -2400.0],
    [3200.0, -4300.0],
];

pub struct Canals {
    facts: Facts,
    town: Town,
    /// middle of the modern town
    modern: P2,
    villages: Vec<P2>,
    /// shifts the patterns of noise
    phase: f64,
    peaks: Peaks,
    loops: RefCell<Vec<Loop>>,
    grids: RefCell<Vec<GridPlan>>,
    /// one for each main street, known once the streets are laid
    country: OnceCell<Vec<CountryRoad>>,
}
impl Canals {
    pub fn make(rng: &mut Rng, tuned: bool) -> Self {
        const ROWS: [&[usize]; 5] =
            [&[2, 1, 1, 1, 1], &[1, 1, 2, 1, 1], &[2, 1, 1, 2], &[1, 1, 1, 1, 2], &[2, 2, 1, 1]];
        let phase = rng.next() * 9.0;
        let sectors = if tuned { 6 } else { rng.pick(&[5, 6, 6, 7]) };
        let rows = if tuned { ROWS[0] } else { rng.pick(&ROWS) };
        let wind = 2.3 + shift(rng, tuned, 0.6);
        let town = Town::new(sectors, rows, wind);
        let mut near = |x: f64, z: f64, k: P2| [x + shift(rng, tuned, k[0]), z + shift(rng, tuned, k[1])];
        let modern = near(1240.0, -400.0, [60.0, 80.0]);
        let villages =
            [([-1440.0, -300.0], 0.35, 185.0), ([-860.0, -1330.0], -0.2, 200.0), ([360.0, -1420.0], 0.12, 190.0)]
                .map(|(c, turn, r)| (near(c[0], c[1], [70.0, 70.0]), turn, r));

        let mut loops = town.shores();
        loops.push(island());
        loops.push(far_bank(rng, tuned));

        let mut grids = town.belts();
        let every = |n: usize, i: usize| Box::new(move |k: usize| k % n == i);
        let lay = Lay { c: modern, turn: 0.3, half: [480.0, 540.0], across: [84.0, 112.0], along: [78.0, 104.0] };
        grids.push(GridPlan {
            av_i: every(4, 2),
            av_j: every(4, 2),
            inside: Box::new(move |x, z| in_modern(modern, x, z, 1.0)),
            ..lay.grid(rng, phase)
        });
        let lay =
            Lay { c: [420.0, 1410.0], turn: 0.05, half: [1150.0, 400.0], across: [86.0, 116.0], along: [78.0, 106.0] };
        grids.push(GridPlan {
            av_i: every(5, 2),
            av_j: every(4, 2),
            inside: Box::new(|x, z| x > -620.0 && x < 1420.0 && z < 1760.0),
            ..lay.grid(rng, phase)
        });
        for (i, (c, turn, r)) in villages.into_iter().enumerate() {
            let lay = Lay { c, turn, half: [r * 1.4; 2], across: [64.0, 84.0], along: [56.0, 72.0] };
            let edge = move |x: f64, z: f64| 0.8 + 0.5 * noise2(x / 120.0 + i as f64 * 7.0, z / 120.0);
            grids.push(GridPlan {
                half: 4.6,
                no_long: true,
                village: true,
                inside: Box::new(move |x, z| dist2([x, z], c) < r * edge(x, z)),
                ..lay.grid(rng, phase)
            });
        }

        let peaks = vec![
            [modern[0] - 20.0, modern[1] - 20.0, 190.0, 1.0],
            [modern[0] + 90.0, modern[1] + 270.0, 150.0, 0.5],
            [350.0 + shift(rng, tuned, 200.0), 1330.0, 260.0, 0.42],
        ];
        Self {
            facts: facts(),
            town,
            modern,
            villages: villages.map(|v| v.0).to_vec(),
            phase,
            peaks: Peaks { list: peaks, seed: phase },
            loops: RefCell::new(loops),
            grids: RefCell::new(grids),
            country: OnceCell::new(),
        }
    }
}
fn facts() -> Facts {
    let view = View { label: String::new(), target: [10.0, 0.0, 60.0], az: -0.3, el: 0.62, dist: 1620.0, was: None };
    let balloons = vec![
        [-260.0, 230.0, 40.0, 1.0],
        [330.0, 290.0, -260.0, 1.0],
        [-560.0, 250.0, -560.0, 1.1],
        [150.0, 180.0, 560.0, 0.8],
        [820.0, 330.0, -760.0, 1.1],
    ];
    Facts { sea: -2.4, sink: 6.0, balloons, view, air: [2300.0, 8600.0], ..Facts::default() }
}
/// The land across the harbour.
fn far_bank(rng: &mut Rng, tuned: bool) -> Loop {
    let bank = [
        [-FAR, 2400.0],
        [-4200.0, 1780.0],
        [-2500.0, 1440.0],
        [-1500.0, 1215.0],
        [-800.0, 1090.0],
        [-200.0, 1050.0],
        [400.0, 1040.0],
        [1000.0, 1055.0],
        [1500.0, 1130.0],
        [2300.0, 1340.0],
        [4000.0, 1800.0],
        [FAR, 2500.0],
        [FAR, FAR],
        [-FAR, FAR],
    ];
    let pts = bank.map(|[x, z]| if x.abs() > 3000.0 { [x, z] } else { [x, z + shift(rng, tuned, 40.0)] });
    Loop::new(pts.to_vec(), |x, _, _| Coast::beach_if(x <= -700.0 || x >= 1600.0))
}
/// How a grid of ordinary streets lies in the land.
struct Lay {
    c: P2,
    turn: f64,
    /// half its size
    half: P2,
    /// from … to: distances between its lines, both ways
    across: P2,
    along: P2,
}
impl Lay {
    /// Gently bent streets with random distances between them.
    fn grid(&self, rng: &mut Rng, phase: f64) -> GridPlan {
        let (c, s, o, [w, h]) = (cos(self.turn), sin(self.turn), self.c, self.half);
        let si = spaced(rng, 2.0 * w, self.across[0], self.across[1]);
        let sj = spaced(rng, 2.0 * h, self.along[0], self.along[1]);
        let map = move |a: f64, b: f64| {
            let (x, z) = (a + 10.0 * sin(b / 330.0 + phase), b + 9.0 * sin(a / 300.0 + phase));
            [o[0] + x * c - z * s, o[1] + x * s + z * c]
        };
        GridPlan { a0: -w, b0: -h, si, sj, map: Box::new(map), ..GridPlan::default() }
    }
}
/// Whether a spot lies in the modern town round c, made k times as large.
fn in_modern(c: P2, x: f64, z: f64, k: f64) -> bool {
    hypot((x - c[0]) / 330.0, (z - c[1]) / 410.0) < k
}

impl Place for Canals {
    fn facts(&self) -> &Facts {
        &self.facts
    }
    fn loops(&self) -> Vec<Loop> {
        self.loops.take()
    }
    fn grids(&self) -> Vec<GridPlan> {
        self.grids.take()
    }
    fn hill(&self, x: f64, z: f64, _: f64) -> f64 {
        let far = smooth(3000.0, 7000.0, hypot(x, z)) * smooth(900.0, -2500.0, z);
        if far == 0.0 {
            return 0.0;
        }
        far * (40.0 + 260.0 * (0.35 + rolling(x / 1900.0 + self.phase, z / 1900.0, 4)).max(0.0))
    }
    fn dens(&self, x: f64, z: f64) -> f64 {
        self.peaks.at(x, z)
    }
    fn lines(&self, city: &mut City, cx: &mut Ctx) {
        step!("R.lines");
        let (road, track) = (lifted(&ROAD, 12.0), lifted_at(&TRACK, 8.0, 12.0));
        cx.hway = line_field(&road, |_| true);
        cx.rail = line_field(&track, |_| true);
        cx.road = Some(Rc::new(road));
        cx.track = Some(Rc::new(track));
        city.trains = 6;
        let Isle { x0, x1, z0, z1 } = ISLE;
        let isle = Axes::new([0.0, 0.0], [1.0, 0.0]).rect(x0 - 16.0, x1 + 16.0, z0 - 8.0, z1 + 16.0);
        cx.paved = vec![self.town.outline(), isle];
    }
    fn reserve(&self, city: &mut City, cx: &mut Ctx) {
        step!("R.reserve");
        let near = |grid: usize, reach: f64| Wish { grid: Some(grid), reach, ..Wish::default() };
        let spire = |grid: usize, tall: f64, reach: f64| Wish { tall: Some(tall), ..near(grid, reach) };
        let (town, last) = (&self.town, self.town.lines.len() - 1);
        let mid = (town.sectors / 2) as f64 * town.angle;
        cx.reserve("market", town.within(0, mid + town.angle * 0.5), 3, town.lines[0].len() as i32 - 1, near(0, 90.0));
        cx.reserve("church", town.within(1, mid - town.angle * 0.75), 2, 1, spire(1, 1.3, 200.0));
        cx.reserve("church", town.within(2, PI * 0.82), 2, 1, spire(2, 1.0, 200.0));
        cx.reserve("church", town.within(last, PI * 0.14), 2, 1, spire(last, 0.9, 260.0));
        cx.reserve("dome", town.within(last.min(3), PI * 0.58), 2, 1, near(last.min(3), 260.0));
        cx.reserve("park", town.within(last, PI * 0.36), 4, 1, near(last, 300.0));
        cx.reserve("park", town.within(last, PI * 0.74), 4, 1, near(last, 300.0));
        for t in 1..=last {
            let a = city.rng.range(0.1, 0.9) * PI;
            cx.reserve("pocket", town.within(t, a), 2, 1, near(t, 200.0));
        }

        let (modern, bank) = (last + 1, last + 2);
        let mut centre = |kind, dx: f64, dz: f64, m, n, reach| {
            cx.reserve(kind, [self.modern[0] + dx, self.modern[1] + dz], m, n, near(modern, reach));
        };
        centre("halo", -30.0, -50.0, 1, 1, 260.0);
        centre("twist", -110.0, 40.0, 1, 1, 260.0);
        centre("basalt", 60.0, 60.0, 1, 1, 260.0);
        centre("trio", 70.0, -130.0, 1, 1, 260.0);
        centre("terraces", -150.0, -100.0, 1, 1, 260.0);
        centre("stadium", 40.0, 330.0, 3, 2, 420.0);
        centre("park", -20.0, 170.0, 2, 2, 360.0);
        cx.reserve("wheel", [120.0, 1130.0], 1, 2, near(bank, 380.0));
        cx.reserve("park", [640.0, 1330.0], 2, 2, near(bank, 420.0));
        cx.reserve("dome", [380.0, 1250.0], 2, 1, near(bank, 420.0));
        for (i, c) in self.villages.iter().enumerate() {
            cx.reserve("church", *c, 1, 1, spire(bank + 1 + i, 0.75, 190.0));
        }
    }
    fn bridges(&self, city: &mut City, cx: &Ctx) {
        step!("R.bridges");
        let country = self.country.get_or_init(|| self.country_roads(city, cx));
        self.town.build(city, country);
    }
    fn block(&self, city: &mut City, cx: &Ctx, p: &[P2], c: P2, d: f64, cell: Cell) {
        step!("R.block");
        let plan = &cx.grids[cell.g].plan;
        let rows = match (plan.old, plan.village) {
            (true, _) => Rows { w: [5.8, 8.2], d: [10.5, 13.0], h: [10.5, 17.0], fine: d < 1250.0, ..Rows::default() },
            (_, true) => {
                Rows { w: [7.5, 11.0], d: [9.0, 11.0], h: [6.0, 8.5], gap: 0.3, fine: d < 1000.0, ..Rows::default() }
            }
            _ => return crate::buildings::fill_block(city, cx, p, c, d),
        };
        row_houses(city, cx, p, plan.old, &|_, _| 0.0, Rows { dutch: true, ..rows });
        yard(city, p, c);
    }
    fn build(&self, city: &mut City, cx: &Ctx) {
        step!("R.build");
        let (Some(road), Some(track)) = (&cx.road, &cx.track) else { return };
        let bridge = bowstring(city, road, along(road, 1016.0, 474.0), along(road, 1082.0, 934.0));
        expressway(city, cx, road, &bridge.skip);
        railway(city, cx, track, &|_| false);
        city.view("bridge", "Harbour bridge", [bridge.c[0], 40.0, bridge.c[2]], -0.95, 0.22, 760.0);
        self.town.ramparts(city);
        city.stations = vec![station_island(city, cx, track, self.town.side_bridges())];
        for d in pick_stations(cx, track, 1, &|p, _| in_modern(self.modern, p[0], p[2], 1.1)) {
            crate::landmarks::station(city, cx, track, d, 170.0, 22);
            city.stations.push(d);
        }
        self.build_country(city, cx);
        self.town.canal_boats(city);
        self.town.moat_boats(city);
        harbour_boats(city, cx);
        // clear of the station's island and of the cruise ship
        let quiet = [[0.0, 440.0, 260.0], [700.0, 1010.0, 120.0]];
        sailing(city, cx, 22, [-1300.0, 560.0, 900.0, 960.0], &quiet);
        self.town.views(city);
    }
    fn wood(&self, x: f64, z: f64, _: f64, _: f64, _: f64) -> f64 {
        self.woods(x, z)
    }
    fn pine(&self, _: f64, _: f64, _: f64) -> f64 {
        0.1
    }
    fn field(&self, _: f64, _: f64, h: f64, _: f64, d: f64) -> f64 {
        smooth(40.0, 80.0, d) * smooth(40.0, 14.0, h)
    }
    fn mend(&self, _: f64, z: f64) -> bool {
        z > 620.0
    }
}
impl Canals {
    /// How thick the woods are: two of their own, and more of them far from the town.
    fn woods(&self, x: f64, z: f64) -> f64 {
        let q = dist2([x, z], CENTRE);
        if q < self.town.ring + 40.0 {
            return 0.0;
        }
        let ragged = 0.5 * (noise2(x / 130.0, z / 130.0) - 0.5);
        let north = smooth(1.0, 0.8, hypot((x + 330.0) / 420.0, (z + 1960.0) / 260.0) + ragged);
        let west = smooth(1.0, 0.8, hypot((x + 1960.0) / 230.0, (z + 1000.0) / 420.0) + ragged);
        let far = smooth(1500.0, 2300.0, q) * smooth(0.6, 0.72, noise2(x / 300.0 + self.phase, z / 300.0));
        0.85 * north.max(west).max(far)
    }
}

/// Grass and trees behind the houses of a block.
fn yard(city: &mut City, p: &[P2], c: P2) {
    let lawn = inset(p, 13.6);
    if lawn.len() < 3 {
        return;
    }
    let (b, n) = (obb(&lawn), round(poly_area(&lawn) / 85.0) as usize);
    city.g.cap(&lawn, 0.46, &city.mats.grass);
    for _ in 0..n {
        let mut some = |l: f64| (city.rng.next() - 0.5) * l;
        let x = c[0] + some(b.w) * b.u[0] - some(b.d) * b.u[1];
        let z = c[1] + some(b.w) * b.u[1] + some(b.d) * b.u[0];
        if inside_poly(&lawn, x, z) {
            let size = city.rng.range(0.55, 1.05);
            city.tree(x, z, size, BROADLEAF);
        }
    }
}

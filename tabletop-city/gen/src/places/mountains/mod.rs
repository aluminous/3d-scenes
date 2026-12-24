//! The mountains: a town where a river reaches a lake, with a castle on a rock. Above them a waterfall, a pass road
//! with hairpins and a dam.

mod build;
mod dam;
mod fortress;
mod houses;
mod lakefront;
mod relief;
mod roads;
mod viaduct;
mod water;

use std::cell;

use super::*;
use crate::buildings::fill_block;
use crate::lay::line_field;
use relief::Relief;

pub use dam::{arch_dam, DamPlan};
pub use fortress::citadel;
pub use houses::{chalet, chalet_block, covered_bridge, hamlets, lookout};
pub use lakefront::{hotel, saddle};
pub use roads::pass_road;
pub use viaduct::stone_arches;
pub use water::{plume, waterfall};

/// Course of the expressway and of the railway, which goes round: x, z, height.
const ROAD: [P3; 11] = [
    [-4600.0, -200.0, 60.0],
    [-3000.0, -700.0, 84.0],
    [-1900.0, -900.0, 104.0],
    [-1000.0, -965.0, 108.0],
    [-540.0, -945.0, 108.0],
    [-80.0, -925.0, 108.0],
    [400.0, -905.0, 108.0],
    [800.0, -880.0, 106.0],
    [1900.0, -700.0, 90.0],
    [2900.0, -200.0, 74.0],
    [4600.0, 300.0, 60.0],
];
const TRACK: [P3; 22] = [
    [-150.0, -1560.0, 18.0],
    [-800.0, -1480.0, 22.0],
    [-1400.0, -1150.0, 28.0],
    [-1700.0, -600.0, 36.0],
    [-1620.0, -60.0, 42.0],
    [-1400.0, 190.0, 44.0],
    [-1180.0, 205.0, 43.0],
    [-980.0, 165.0, 40.0],
    [-800.0, 112.0, 35.0],
    [-620.0, 50.0, 29.0],
    [-420.0, -10.0, 24.0],
    [-200.0, -55.0, 19.5],
    [40.0, -88.0, 16.0],
    [290.0, -98.0, 15.0],
    [520.0, -60.0, 15.0],
    [760.0, 0.0, 16.0],
    [1050.0, 40.0, 18.0],
    [1400.0, -80.0, 21.0],
    [1650.0, -420.0, 22.0],
    [1600.0, -900.0, 22.0],
    [1200.0, -1250.0, 21.0],
    [600.0, -1520.0, 19.0],
];

/// From this density on, blocks are filled as in any town; below it stand the old town and the chalets.
const TOWN: f64 = 0.36;

pub struct Mountains {
    facts: Facts,
    land: Rc<Relief>,
    dens: Peaks,
    /// direction of the streets, and the distances between them
    rot: f64,
    si: Vec<f64>,
    sj: Vec<f64>,
    /// where the cable car starts
    base: cell::Cell<Option<P2>>,
}
impl Mountains {
    pub fn make(rng: &mut Rng, tuned: bool) -> Self {
        let ph = rng.next() * 9.0;
        let land = Rc::new(Relief::make(rng, tuned, ph));
        let rot = 0.05 + shift(rng, tuned, 0.12);
        let si = spaced(rng, 2100.0, 70.0, 92.0);
        let sj = spaced(rng, 1330.0, 60.0, 78.0);
        let dens = Peaks { list: vec![[300.0, -230.0, 150.0, 0.46], [190.0, -100.0, 170.0, 0.4]], seed: ph };
        Self { facts: facts(), land, dens, rot, si, sj, base: cell::Cell::new(None) }
    }
    /// The streets west or east of the river. Both grids have the same lines, so that bridges can join them.
    fn streets(&self, west: bool) -> GridPlan {
        let (ph, land) = (self.dens.seed, self.land.clone());
        let bend = turned(self.rot, 20.0, 18.0, ph, ph * 2.0);
        GridPlan {
            a0: -1150.0,
            b0: -770.0,
            si: self.si.clone(),
            sj: self.sj.clone(),
            map: Box::new(move |a, b| {
                let [x, z] = bend(a, b);
                [
                    x + 17.0 * sin(z / 128.0 + ph) + 9.0 * sin(z / 61.0 + 2.0 * ph),
                    z + 15.0 * sin(x / 141.0 + ph * 3.0) + 8.0 * sin(x / 66.0),
                ]
            }),
            av_i: Box::new(|i| i % 7 == 3),
            av_j: Box::new(|j| j % 6 == 2),
            half: 4.8,
            wide: 9.4,
            inside: Box::new(move |x, z| (x < land.river_x(z)) == west && land.in_town(x, z)),
            twin: true,
            brick: west.then_some([158.0, 146.0, 132.0]),
            ..GridPlan::default()
        }
    }
}
fn facts() -> Facts {
    Facts {
        sea: -3.2,
        steep: 0.24,
        snow: 520.0,
        pine_tone: 1.0,
        card: 14.0,
        crags: 0.07,
        suns: Some([[0.80, 0.52, 0.26], [0.86, 0.33, -0.10]]),
        tree_step: 15.0,
        tree_size: [1.05, 2.05],
        max_trees: 27000,
        street_trees: 0.7,
        arches: true,
        homes: true,
        reach: Some(1900.0),
        balloons: vec![
            [-190.0, 300.0, 160.0, 1.0],
            [430.0, 330.0, -330.0, 1.0],
            [-620.0, 380.0, -620.0, 1.0],
            [120.0, 230.0, 620.0, 0.8],
            [820.0, 420.0, 60.0, 1.1],
        ],
        view: View { label: String::new(), target: [-20.0, 40.0, -270.0], az: 0.2, el: 0.25, dist: 1980.0, was: None },
        air: [2700.0, 10500.0],
        ..Facts::default()
    }
}

impl Place for Mountains {
    fn facts(&self) -> &Facts {
        &self.facts
    }
    fn loops(&self) -> Vec<Loop> {
        const FAR: f64 = 14000.0;
        let edge = vec![[-FAR, -FAR], [FAR, -FAR], [FAR, FAR], [-FAR, FAR]];
        let land = self.land.clone();
        vec![
            Loop { step: 800.0, ..Loop::new(edge, |_, _, _| Coast::Cliff) },
            Loop::new(self.land.lake.clone(), move |x, z, _| land.shore_kind(x, z)),
        ]
    }
    fn grids(&self) -> Vec<GridPlan> {
        vec![self.streets(true), self.streets(false)]
    }
    fn hill(&self, x: f64, z: f64, _d: f64) -> f64 {
        self.land.height(x, z)
    }
    fn dens(&self, x: f64, z: f64) -> f64 {
        self.dens.at(x, z)
    }
    fn front(&self, _x: f64, z: f64) -> f64 {
        if z > 250.0 {
            0.6
        } else {
            1.0
        }
    }
    fn lines(&self, city: &mut City, cx: &mut Ctx) {
        step!("R.lines");
        let road = Rc::new(lifted(&ROAD, 14.0));
        let track = Rc::new(Path::smooth(&TRACK.map(|[x, z, y]| [x, y, z]), true, 11.0));
        let open = |p: P3| cx.relief(p[0], p[2]) < p[1] + 11.0;
        let (hway, rail) = (line_field(&road, open), line_field(&track, open));
        (cx.hway, cx.rail) = (hway, rail);
        (cx.road, cx.track) = (Some(road), Some(track));
        city.trains = 8;
    }
    fn reserve(&self, city: &mut City, cx: &mut Ctx) {
        step!("R.reserve");
        let (land, near) = (&self.land, |reach: f64| Wish { reach, ..Wish::default() });
        let castle = Wish { over: true, h: Some(relief::ROCK), gate: Some(0.95), az: Some(0.5), ..near(90.0) };
        if let Some(site) = cx.reserve("citadel", land.massif.rock.get(), 2, 2, castle) {
            land.massif.rock.set(site.c);
        }
        cx.reserve("hotel", [400.0, 330.0], 2, 1, Wish::default());
        cx.reserve("saddle", [-350.0, 335.0], 2, 1, Wish::default());
        cx.reserve("church", [-205.0, 170.0], 1, 1, Wish::default());
        cx.reserve("square", [-120.0, 40.0], 1, 1, Wish::default());
        self.base.set(cx.reserve("pocket", [430.0, -170.0], 1, 1, Wish::default()).map(|site| site.c));
        cx.reserve("park", [230.0, 215.0], 2, 2, near(260.0));
        cx.reserve("park", [-470.0, 160.0], 2, 1, near(260.0));
        for _ in 0..7 {
            let at = [city.rng.range(-600.0, 640.0), city.rng.range(-420.0, 330.0)];
            cx.reserve("pocket", at, 1, 1, Wish::default());
        }
        let [x, y, z] = land.inn();
        cx.flats.push(Flat { x, z, r: 30.0, h: y - 0.6 });
    }
    fn bridges(&self, city: &mut City, cx: &Ctx) {
        step!("R.bridges");
        self.cross_river(city, cx);
    }
    fn block(&self, city: &mut City, cx: &Ctx, p: &[P2], c: P2, d: f64, _: Cell) {
        step!("R.block");
        if self.dens(c[0], c[1]) > TOWN {
            return fill_block(city, cx, p, c, d);
        }
        city.g.cap(&inset(p, 2.4), 0.46, &city.mats.grass);
        let lots = inset(p, 1.6);
        if lots.len() > 2 {
            self.homes(city, cx, &lots, &|_, _| 0.4, c, d);
        }
    }
    fn slope(&self, city: &mut City, cx: &Ctx, _p: &[P2], inner: &[P2], gf: Slope, c: P2, d: f64) -> bool {
        step!("R.slope", false);
        if self.dens(c[0], c[1]) > TOWN {
            return false;
        }
        city.g.buf().drape(inner, gf, 0.44, &city.mats.grass, 0.25);
        self.homes(city, cx, inner, &|x, z| gf(x, z) + 0.1, c, d);
        true
    }
    fn build(&self, city: &mut City, cx: &Ctx) {
        step!("R.build");
        self.motorway(city, cx);
        self.rail_line(city, cx);
        self.mountain_roads(city, cx);
        self.waters(city, cx);
        self.summit(city, cx);
        self.footbridge(city, cx);
        self.outskirts(city, cx);
        self.lake(city, cx);
    }
    fn wood(&self, x: f64, z: f64, h: f64, sl: f64, d: f64) -> f64 {
        let massif = &self.land.massif;
        let valley = h < 186.0 && z < -1690.0 && z > -3300.0 && (x + 200.0).abs() < 640.0;
        if self.land.near_road(x, z, 15.0) || (valley && massif.dam.local(x, z)[1] < 0.0) {
            return 0.0;
        }
        let n = noise2(x / 170.0 + self.dens.seed, z / 170.0) * 0.62 + noise2(x / 52.0, z / 52.0) * 0.32;
        let thick = smooth(0.32, 0.5, n + (sl * 0.45).min(0.3) - 0.2 * smooth(60.0, 10.0, h));
        thick * (1.0 - smooth(300.0, 430.0, h + 170.0 * (n - 0.45))) * smooth(14.0, 34.0, d) * 0.92
    }
    fn pine(&self, _x: f64, _z: f64, h: f64) -> f64 {
        0.55 + 0.45 * smooth(20.0, 120.0, h)
    }
    fn field(&self, _x: f64, z: f64, h: f64, sl: f64, d: f64) -> f64 {
        smooth(46.0, 24.0, h) * smooth(0.12, 0.06, sl) * smooth(40.0, 90.0, d) * smooth(-430.0, -620.0, z)
    }
    fn firm(&self, x: f64, z: f64) -> f64 {
        self.land.firm(x, z)
    }
}

//! What is built in and around the town, once its streets are laid.

use super::relief::{SHELF, SPRING, SUMMIT};
use super::*;
use crate::landmarks::{expressway, railway, station, Bridge};
use crate::lay::{join_bridge, Join};
use crate::places::cableway::cableway;
use crate::places::islands::beach_life;
use crate::places::rows::{row_houses, Rows};
use crate::places::spans::stayed;
use crate::places::tunnels::tunnels;
use crate::places::waterside::marina;

/// Colours of the old town: walls and roofs.
const ALPINE: &[Rgb] = &[
    [242.0, 230.0, 202.0],
    [232.0, 206.0, 160.0],
    [224.0, 182.0, 142.0],
    [212.0, 220.0, 198.0],
    [238.0, 238.0, 232.0],
    [226.0, 196.0, 180.0],
    [198.0, 210.0, 216.0],
    [236.0, 214.0, 120.0],
];
const ROOFS: &[Rgb] = &[
    [158.0, 74.0, 50.0],
    [140.0, 66.0, 48.0],
    [122.0, 70.0, 54.0],
    [96.0, 78.0, 70.0],
    [92.0, 96.0, 104.0],
    [172.0, 92.0, 62.0],
];
/// The shore of the lake behind the dam.
#[rustfmt::skip]
const BASIN: [P2; 11] = [
    [180.0, -1800.0], [340.0, -2050.0], [430.0, -2400.0], [350.0, -2800.0], [120.0, -3120.0], [-160.0, -3200.0],
    [-470.0, -3100.0], [-680.0, -2800.0], [-790.0, -2400.0], [-690.0, -2050.0], [-500.0, -1800.0],
];
/// The rounds of the boats on the lake: kind, speed, how far along the round they start, course.
#[rustfmt::skip]
const ROUNDS: [(u8, f64, f64, &[P2]); 4] = [
    (boat::LAKE_STEAMER, 5.0, 260.0, &[
        [-240.0, 560.0], [240.0, 580.0], [800.0, 640.0], [1400.0, 820.0], [1500.0, 1050.0], [900.0, 1240.0],
        [0.0, 1330.0], [-800.0, 1220.0], [-1250.0, 960.0], [-900.0, 700.0],
    ]),
    (boat::LAUNCH, 9.0, 0.0, &[
        [-930.0, 300.0], [-1010.0, 60.0], [-1130.0, -190.0], [-1010.0, -20.0], [-860.0, 200.0], [-700.0, 620.0],
        [-960.0, 720.0],
    ]),
    (boat::LAKE_STEAMER, 4.4, 900.0, &[
        [1900.0, 900.0], [1000.0, 760.0], [420.0, 620.0], [900.0, 900.0], [1700.0, 1250.0], [2300.0, 1300.0],
    ]),
    (boat::LAUNCH, 8.0, 300.0, &[[300.0, 640.0], [700.0, 560.0], [1100.0, 660.0], [800.0, 900.0], [200.0, 860.0]]),
];

impl Mountains {
    /// The old town on both banks has closed rows of houses round green courts, the rest of the valley has chalets in
    /// gardens.
    pub fn homes(&self, city: &mut City, cx: &Ctx, p: &[P2], gf: Slope, c: P2, d: f64) {
        let east = c[0] - self.land.river_x(c[1]);
        let old = (east < 0.0 && east > -560.0 && c[1] > -330.0) || (east > 0.0 && east < 350.0 && c[1] > -190.0);
        if !old && !city.rng.chance(0.12) {
            return chalet_block(city, cx, &inset(p, 1.4), gf);
        }
        let h = if east < 0.0 { [10.0, 17.0] } else { [11.0, 18.0] };
        let (w, d, fine) = ([7.0, 10.4], [10.5, 13.5], d < 1500.0);
        let (pal, roofs) = (Some(ALPINE), Some(ROOFS));
        row_houses(city, cx, p, false, gf, Rows { w, d, h, fine, pitch: true, pal, roofs, ..Rows::default() });
        let court = inset(p, 15.5);
        if court.len() < 3 {
            return;
        }
        for i in 0..4 {
            let [x, z] = mix2(c, court[i % court.len()], city.rng.range(0.2, 0.9));
            if !cx.blocked(&[[x, z]; 3], 2.0) {
                let size = city.rng.range(0.6, 1.0);
                let kind = if city.rng.chance(0.3) { CONIFER } else { BROADLEAF };
                city.tree_at(x, z, size, kind, gf(x, z));
            }
        }
    }
    /// Three bridges over the river.
    pub fn cross_river(&self, city: &mut City, cx: &Ctx) {
        let low = Join { any: true, max: 190.0, s: 0.7, rise: 4.0 };
        let plain = Join { s: 1.0, rise: 3.0, ..low };
        for (z, kind, join) in [(330.0, Bridge::Arch, low), (60.0, Bridge::Arch, low), (-330.0, Bridge::Girder, plain)]
        {
            join_bridge(city, cx, self.land.river_x(z), z, kind, join);
        }
    }

    /// The expressway on its great bridge across the valley.
    pub fn motorway(&self, city: &mut City, cx: &Ctx) {
        let Some(road) = &cx.road else { return };
        let ends = [along(road, -545.0, -945.0), along(road, 420.0, -905.0)];
        let span = stayed(city, road, ends[0], ends[1], 236.0);
        expressway(city, cx, road, &span.skip);
        city.view("bridge", "Valley bridge", [span.c[0], 118.0, span.c[2]], 0.5, 0.2, 760.0);
    }
    /// The railway: on stone arches through the town, with its station.
    pub fn rail_line(&self, city: &mut City, cx: &Ctx) {
        let Some(track) = &cx.track else { return };
        let mid = along(track, 290.0, -98.0);
        let clear = |s: f64| {
            let p = track.at(s);
            cx.ground(p[0], p[2]) < p[1] - 1.0
        };
        let (mut s0, mut s1) = (mid, mid);
        while clear(s0 - 6.0) && mid - s0 < 2200.0 {
            s0 -= 6.0;
        }
        while clear(s1 + 6.0) && s1 - mid < 1600.0 {
            s1 += 6.0;
        }
        stone_arches(city, cx, track, s0, s1);
        railway(city, cx, track, &|d| d > s0 - 6.0 && d < s1 + 6.0);
        tunnels(city, cx, Way::Road, 27.0, 9.4);
        tunnels(city, cx, Way::Track, 11.6, 8.8);
        city.stations = vec![mid];
        station(city, cx, track, mid, 150.0, 20);
        let (p, q) = (track.at(mid), track.at(along(track, -900.0, 140.0)));
        city.view("station", "Rail station", [p[0], 14.0, p[2]], 0.7, 0.4, 250.0);
        city.view("viaduct", "Stone viaduct", [q[0], 22.0, q[2]], 0.5, 0.2, 470.0);
    }
    /// The road with hairpins up to the inn, and the one up the side valley.
    pub fn mountain_roads(&self, city: &mut City, cx: &Ctx) {
        let (pass, wall) = (&self.land.pass, &self.land.wall);
        pass_road(city, cx, pass);
        pass_road(city, cx, &self.land.glen);
        let [x, z] = wall.at(0.0, -190.0);
        city.view("road", "Mountain road", [x, cx.ground(x, z) + 4.0, z], 0.75, 0.42, 520.0);
        // the inn and its barns stand round the end of the pass road, each at the nearest free spot
        for (from, size) in [([-26.0, -8.0], 1.7), ([18.0, -24.0], 1.2), ([26.0, 16.0], 1.1), ([-8.0, 30.0], 1.0)] {
            let [x, z] = self.free_spot(city, cx, from, size);
            chalet(city, cx, [x, z], atan2(wall.u[1], wall.u[0]), size, &|x, z| cx.ground(x, z));
            cx.keep.borrow_mut().push(Keep { x, z, r: 9.0 * size, inn: true });
        }
    }
    /// The free spot for a house of the inn that is nearest to where it should stand, seen from the inn.
    fn free_spot(&self, city: &City, cx: &Ctx, from: P2, size: f64) -> P2 {
        let ([x0, _, z0], need) = (self.land.inn(), 11.0 * size + 5.0);
        let taken = |[x, z]: P2| {
            self.land.pass.dist(x, z) < need
                || city.circles.first().is_some_and(|c| hypot(x - c[0], z - c[2]) < need + 4.0)
                || cx.keep.borrow().iter().any(|k| k.inn && hypot(k.x - x, k.z - z) < k.r + 9.0 * size)
        };
        let (reach, angle) = (hypot(from[0], from[1]), atan2(from[1], from[0]));
        let mut at = [x0 + from[0], z0 + from[1]];
        for i in 0..80 {
            if !taken(at) {
                break;
            }
            let side = if i % 2 == 1 { 1.0 } else { -1.0 };
            let (a, r) = (angle + side * f64::from(i / 2) * 0.2, reach + f64::from(i / 8) * 4.0);
            at = [x0 + cos(a) * r, z0 + sin(a) * r];
        }
        at
    }
    /// The dam, and the river that falls from there into the valley.
    pub fn waters(&self, city: &mut City, cx: &Ctx) {
        let massif = &self.land.massif;
        let (dam, lip, rock) = (&massif.dam, &massif.lip, massif.rock.get());
        for (a, b, r) in [(0.0, 20.0, 84.0), (-66.0, 34.0, 60.0), (0.0, 90.0, 46.0), (10.0, 140.0, 34.0)] {
            let [x, z] = dam.at(a, b);
            cx.keep(x, z, r);
        }
        cx.keep(rock[0], rock[1], 104.0);
        let (a, b) = (dam.at(-232.0, 0.0), dam.at(232.0, 0.0));
        arch_dam(city, cx, &DamPlan { a, b, top: 190.0, foot: 60.0, basin: &BASIN });

        let above = [[-170.0, 6.0], [-90.0, -8.0], [-20.0, 2.0], [3.0, 0.0]].map(|[a, b]| lip.at(a, b));
        waterfall(city, cx, &above, 11.0, 15.0);
        plume(city, cx, lip.at(1.0, 0.0), lip.at(74.0, 0.0), 15.0, 27.0);
        let mut below = [[96.0, 0.0], [150.0, 8.0], [240.0, -8.0], [330.0, 4.0]].map(|[a, b]| lip.at(a, b)).to_vec();
        below.extend([[-330.0, -1040.0], [-220.0, -1032.0], [self.land.river_x(-1010.0) - 16.0, -1006.0]]);
        waterfall(city, cx, &below, 18.0, 26.0);
        let source = [[-166.0, -1622.0], [-150.0, -1560.0], [-158.0, -1500.0], [SPRING[0], -1424.0]];
        waterfall(city, cx, &source, 15.0, 22.0);
        city.view("falls", "Waterfall", up(lip.at(24.0, 0.0), 140.0), 1.0, 0.16, 440.0);
        let [x, z] = lip.at(34.0, 0.0);
        cx.keep(x, z, 58.0);
    }
    /// The restaurant on the summit, and the cable car that leads there.
    pub fn summit(&self, city: &mut City, cx: &Ctx) {
        lookout(city, cx, SUMMIT, atan2(560.0, -900.0));
        let Some(base) = self.base.get() else { return };
        let (f, len) = (Axes::new(base, unit(base, SUMMIT)), dist2(SUMMIT, base) - 58.0);
        let at = |share: f64| f.at(len * share, 0.0);
        let stops = [(0.0, 11.0), (0.27, 40.0), (0.56, 34.0), (0.8, 26.0), (1.0, 10.0)];
        let stops = stops.map(|(share, h)| {
            let [x, z] = at(share);
            [x, z, h]
        });
        cableway(city, cx, &stops, 10);
        let y = cx.ground(stops[2][0], stops[2][1]) + 38.0;
        city.view("cable", "Cable car", up(at(0.62), y), atan2(f.u[0], f.u[1]) - 1.82, 0.25, 400.0);
    }
    /// A covered footbridge over the river.
    pub fn footbridge(&self, city: &mut City, cx: &Ctx) {
        let bank = |x: f64, z: f64| {
            let l = near_shore(cx, x, z)?;
            let shore = cx.shores.get(l.s)?;
            Some((shore.at(l.i, 4.0), shore.normal(l.i)))
        };
        let Some((a, n)) = bank(self.land.river_x(205.0) - 60.0, 205.0) else { return };
        if let Some((b, _)) = bank(a[0] - n[0] * 90.0, a[1] - n[1] * 90.0) {
            covered_bridge(city, cx, a, b);
        }
    }
    /// Hamlets on the slopes, away from the roads and from the castle.
    pub fn outskirts(&self, city: &mut City, cx: &Ctx) {
        let massif = &self.land.massif;
        let rock = massif.rock.get();
        hamlets(city, cx, 60, |x, z| {
            massif.floor(x, z).0 < 330.0 && !self.land.near_road(x, z, SHELF) && hypot(x - rock[0], z - rock[1]) > 240.0
        });
    }
    /// Boats and bathers.
    pub fn lake(&self, city: &mut City, cx: &Ctx) {
        for (kind, v, s0, course) in ROUNDS {
            cruise(city, kind, course, v, s0, 1.0);
        }
        marina(city, cx, [560.0, 560.0], [0.1, -1.0], 3, 58.0, 170.0);
        sailing(city, cx, 30, [-1700.0, 560.0, 2000.0, 1800.0], &[[560.0, 560.0, 150.0]]);
        if let Some(shore) = near_shore(cx, 1000.0, 370.0).and_then(|l| cx.shores.get(l.s)) {
            let bay = |x: f64, z: f64| x > 780.0 && x < 1210.0 && z > 250.0 && z < 520.0;
            beach_life(city, cx, shore, &bay, 11.0);
        }
        city.view("lake", "Lakefront", [-60.0, 8.0, 440.0], -0.2, 0.26, 420.0);
    }
}

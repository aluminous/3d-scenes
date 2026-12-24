//! The land round the old town: roads with rows of trees, mills, and polders with farms and fields of flowers.

use super::mills::{turbine, windmill};
use super::town::*;
use super::Canals;
use crate::prelude::*;

/// Plots of land lie in a lattice; the shader of the land paints the same one. This is the direction of their long side.
const PLOT: P2 = [0.93, -0.37];
fn plot_at(i: i32, j: i32) -> P2 {
    let (a, b) = (210.0 * (i as f64 + 0.5 - 0.37 * j as f64), 126.0 * (j as f64 + 0.5));
    [0.93 * a + 0.37 * b, -0.37 * a + 0.93 * b]
}
/// What a plot is used for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Crop {
    Grass,
    Flowers,
    Farm,
    Greenhouses,
}

impl Canals {
    /// How far each main street runs on into the country, and whether it meets another street there.
    pub(super) fn country_roads(&self, city: &City, cx: &Ctx) -> Vec<CountryRoad> {
        let town = &self.town;
        let road = |k: usize| {
            if k.is_multiple_of(town.sectors) {
                return CountryRoad { reach: 0.0, meets: None };
            }
            let a = k as f64 * town.angle;
            let open = |r: f64| {
                let p = on_arc(r, a);
                cx.d.at(p[0], p[1]) > 40.0 && !cx.in_built(p[0], p[1])
            };
            let mut reach = town.ring + 30.0;
            while reach < 2150.0 && open(reach + 24.0) {
                reach += 12.0;
            }
            let ahead = street_ahead(city, on_arc(reach, a), [cos(a), -sin(a)], 150.0);
            CountryRoad { reach, meets: ahead.map(|s| Meeting { r: reach + s.t, y: s.y, w: s.w }) }
        };
        (0..=town.sectors).map(road).collect()
    }
    /// Whether a circle in the open country is free.
    fn clear(&self, cx: &Ctx, [x, z]: P2, m: f64) -> bool {
        let town = &self.town;
        let (dx, dz) = (x - CENTRE[0], z - CENTRE[1]);
        if hypot(dx, dz) < town.ring + 30.0 + m
            || z > 330.0
            || cx.d.at(x, z) < 50.0
            || cx.hway.dist(x, z) < 20.0 + m
            || cx.rail.dist(x, z) < 12.0 + m
            || cx.built.near(x, z) > 0.0
        {
            return false;
        }
        let on_road = self.country.get().into_iter().flatten().enumerate().any(|(k, road)| {
            let a = k as f64 * town.angle;
            let (c, s) = (cos(a), -sin(a));
            let t = dx * c + dz * s;
            road.reach > 0.0 && t > 0.0 && t < road.reach + 10.0 && (dx * s - dz * c).abs() < 11.0 + m
        });
        !on_road && !cx.keep.borrow().iter().any(|k| dist2([k.x, k.z], [x, z]) < k.r + m)
    }
    /// Roads, mills, turbines, and what grows on the plots between them.
    pub(super) fn build_country(&self, city: &mut City, cx: &Ctx) {
        for (k, road) in self.country.get().into_iter().flatten().enumerate() {
            if road.reach > 0.0 {
                self.country_road(city, cx, k as f64 * self.town.angle, road);
            }
        }
        self.mills(city, cx);
        self.fields(city, cx);
    }
    /// A row of windmills west of the town, and a row of wind turbines in the north.
    fn mills(&self, city: &mut City, cx: &Ctx) {
        for i in 0..6 {
            let c = [-960.0 - i as f64 * 118.0, 170.0 - i as f64 * 14.0 + f64::from(i % 2) * 22.0];
            if self.clear(cx, c, 8.0) {
                windmill(city, c, 0.2, self.town.wind, 1.25);
                cx.keep(c[0], c[1], 24.0);
            }
        }
        for i in 0..9 {
            let c = [-2050.0 + i as f64 * 330.0, -1830.0 - 90.0 * sin(i as f64 * 0.7)];
            if self.clear(cx, c, 4.0) {
                turbine(city, c, self.town.wind);
                cx.keep(c[0], c[1], 12.0);
            }
        }
    }
    fn fields(&self, city: &mut City, cx: &Ctx) {
        let mut flowers = Vec::new();
        polder(city, &|p, m| self.clear(cx, p, m), &mut |i, j, c| {
            let crop = self.crop(i, j, c);
            if crop == Crop::Flowers {
                flowers.push(c);
            }
            crop
        });
        let far = |c: &P2| dist2(*c, [-760.0, -420.0]);
        if let Some(c) = flowers.iter().min_by(|a, b| far(a).total_cmp(&far(b))) {
            city.view("flowers", "Flower fields", [c[0], 4.0, c[1]], -0.75, 0.42, 520.0);
        }
    }
    fn crop(&self, i: i32, j: i32, c: P2) -> Crop {
        if self.woods(c[0], c[1]) > 0.15 {
            return Crop::Grass;
        }
        let q = dist2(c, CENTRE);
        let n = noise2(c[0] / 460.0 + self.phase, c[1] / 460.0 + 3.0);
        let h = hash2i(i * 3 + 1, j * 5 + 2);
        let fertile = n > 0.4 + 0.12 * smooth(1000.0, 1700.0, q) || h > 0.8;
        if q < 1750.0 && c[0] < 760.0 && fertile && h > 0.12 {
            Crop::Flowers
        } else if h < 0.17 {
            Crop::Farm
        } else if c[0] > 500.0 && h > 0.7 {
            Crop::Greenhouses
        } else {
            Crop::Grass
        }
    }
    /// The surface of a road into the country, and a row of trees on either side.
    fn country_road(&self, city: &mut City, cx: &Ctx, a: f64, road: &CountryRoad) {
        let asphalt = mat(layer::ASPHALT, tint::ASPHALT).seed(5.0).tone(222.0);
        let (mut line, mut r) = (Vec::new(), self.town.ring + 8.0);
        while r <= road.reach {
            let p = on_arc(r, a);
            line.push(up(p, 0.3));
            for s in [-1.0, 1.0] {
                let (x, z) = (p[0] + sin(a) * 8.6 * s, p[1] + cos(a) * 8.6 * s);
                if r > self.town.ring + 40.0 && cx.hway.dist(x, z) > 18.0 && cx.rail.dist(x, z) > 10.0 {
                    let size = city.rng.range(0.9, 1.25);
                    city.tree_at(x, z, size, BROADLEAF, 0.0);
                }
            }
            r += 12.0;
        }
        match &road.meets {
            Some(m) => line.extend((1..=4).map(|i| {
                let t = i as f64 / 4.0;
                up(on_arc(lerp(road.reach, m.r - m.w + 0.5, t), a), lerp(0.3, m.y + 0.02, t))
            })),
            None => {
                let c = on_arc(road.reach - 9.0, a);
                city.turn_circle(c[0], 0.3, c[1], 10.0, &asphalt);
            }
        }
        if line.len() > 3 {
            city.g.chunk_ribbon(&Path::smooth(&line, false, 12.0), 9.0, 0.0, &asphalt.kind(kind::STREET));
        }
    }
}

/// Plots with ditches between them. `clear` tells whether a circle in the open country is free, `crop` what a plot is
/// used for, by its number and its middle.
pub fn polder(city: &mut City, clear: &dyn Fn(P2, f64) -> bool, crop: &mut dyn FnMut(i32, i32, P2) -> Crop) {
    step!("polder");
    /// spots that must be free before anything is put on a plot
    const SPOTS: [P2; 7] =
        [[-100.0, -58.0], [100.0, -58.0], [100.0, 58.0], [-100.0, 58.0], [0.0, 0.0], [0.0, 58.0], [0.0, -58.0]];
    for j in -22..20 {
        for i in -18..18 {
            let c = plot_at(i, j);
            if hypot(c[0], c[1] + 250.0) > 2300.0 {
                continue;
            }
            let f = Axes::new(c, PLOT);
            ditches(city, &f, clear);
            if SPOTS.iter().all(|p| clear(f.at(p[0], p[1]), 10.0)) {
                cultivate(city, &f, crop(i, j, c));
            }
        }
    }
}
/// Ditches along two sides of a plot, in pieces, wherever the land is free.
fn ditches(city: &mut City, f: &Axes, clear: &dyn Fn(P2, f64) -> bool) {
    let across = (0..5).map(|k| (-107.0 + k as f64 * 42.0, -65.0, 42.0, 4.0));
    let along = (0..3).map(|k| (-107.0, -61.0 + k as f64 * 42.0, 4.0, 42.0));
    for (a, b, w, d) in across.chain(along) {
        let spots = [f.at(a, b), f.at(a + w, b + d), f.at(a + w / 2.0, b + d / 2.0)];
        if spots.iter().all(|p| clear(*p, 6.0)) {
            city.ponds.push(Pool { p: f.rect(a, a + w, b, b + d), y: Some(0.22) });
        }
    }
}
/// Puts to use a plot with its middle at f; one that a road runs through stays grass.
fn cultivate(city: &mut City, f: &Axes, crop: Crop) {
    let (len, wide) = match crop {
        Crop::Grass => return,
        Crop::Flowers => (200.0, 114.0),
        Crop::Farm => (180.0, 112.0),
        Crop::Greenhouses => (168.0, 93.0),
    };
    let build = |city: &mut City| match crop {
        Crop::Grass => {}
        Crop::Flowers => flower_field(city, f.o, f.u, len, wide),
        Crop::Farm => farm(city, f.o, f.u),
        Crop::Greenhouses => greenhouses(city, f.o, f.u, 11, len),
    };
    let streets = city.on_streets();
    let steps = |l: f64| (0..=(l / 6.0) as i32).map(move |i| -l / 2.0 + i as f64 * 6.0);
    let on_road = |a: f64, b: f64| {
        let p = f.at(a, b);
        streets.hit(p[0], p[1], 2.0, 1e9)
    };
    if steps(len).any(|a| steps(wide).any(|b| on_road(a, b))) {
        unseen(city, build);
    } else {
        build(city);
    }
}
/// A farmhouse under one big pyramid of thatch, a long barn, and a ring of trees against the wind.
pub fn farm(city: &mut City, c: P2, u: P2) {
    step!("farm");
    let rng = &mut city.rng;
    let s = if rng.chance(0.5) { 1.0 } else { -1.0 };
    let o = Axes::new(c, u).at(rng.range(-60.0, 60.0), s * 30.0);
    let tint = rng.pick(&[[150.0, 84.0, 64.0], [206.0, 196.0, 176.0], [120.0, 70.0, 56.0]]);
    let wall = mat(layer::BRICK, tint).seed(rng.int(0, 255) as f64).tone(246.0);
    let thatch = mat(layer::TILES, if rng.chance(0.6) { [126.0, 108.0, 78.0] } else { [150.0, 74.0, 56.0] });
    let (door, silo) = (plain([242.0, 240.0, 234.0]).tone(253.0), metal([214.0, 220.0, 224.0], 250.0));
    let f = Axes::new(o, [u[0] * -s, u[1] * -s]);

    let (grass, yard) = (city.mats.grass, city.mats.walk.tint([196.0, 180.0, 156.0]));
    city.at(o);
    city.g.cap(&f.rect(-34.0, 34.0, -22.0, 24.0), 0.3, &grass);
    city.g.cap(&f.rect(-12.0, 26.0, -20.0, -2.0), 0.36, &yard);
    let b = &mut city.b;
    let (p, u) = (f.at(-14.0, 8.0), f.u);
    let house = rect_poly(p, u, 19.0, 19.0);
    b.walls(&house, 0.3, 4.6, &wall);
    b.loft(&grow(&house, 0.8), &rect_poly(p, u, 1.6, 1.6), 4.2, 15.5, &thatch);
    b.cuboid(p, u, 1.6, 1.6, 14.5, 17.0, &mat(layer::STONE, pal::BRICK[1]));
    b.cuboid(f.at(-14.0, -2.4), u, 3.4, 1.2, 0.3, 3.4, &door);
    let (p, wood) = (f.at(16.0, 9.0), wall.layer(layer::STONE));
    let barn = rect_poly(p, u, 32.0, 14.0);
    b.walls(&barn, 0.3, 5.0, &wood);
    b.gable(p, u, 32.0, 14.0, u, 5.0, &wood, &thatch);
    for a in [32.0, 38.4] {
        b.lathe(f.at(a, 5.0), &[[2.8, 0.2], [2.8, 11.0], [1.6, 12.6], [0.1, 13.2]], 14, &silo);
    }
    city.top(house, 9.0);
    city.top(barn, 8.0);
    for i in 0..26 {
        let t = i as f64 / 26.0 * 4.0;
        let e = (t - t.floor()) * 2.0 - 1.0;
        let p = match t as i32 {
            0 if e.abs() < 0.3 => continue, // the way in
            0 => f.at(e * 42.0, -25.0),
            1 => f.at(44.0, e * 26.0),
            2 => f.at(-e * 42.0, 27.0),
            _ => f.at(-40.0, -e * 26.0),
        };
        let size = city.rng.range(0.8, 1.35);
        city.tree_at(p[0], p[1], size, BROADLEAF, 0.2);
    }
}
/// Strips of flowers between ditches.
pub fn flower_field(city: &mut City, c: P2, u: P2, len: f64, wide: f64) {
    step!("flowerField");
    const Y: f64 = 0.5;
    const BLOOM: [Rgb; 8] = [
        [206.0, 42.0, 38.0],
        [238.0, 186.0, 44.0],
        [226.0, 96.0, 148.0],
        [128.0, 70.0, 168.0],
        [240.0, 238.0, 232.0],
        [236.0, 122.0, 44.0],
        [168.0, 30.0, 66.0],
        [248.0, 214.0, 120.0],
    ];
    let (rng, g, f) = (&mut city.rng, &mut city.g, Axes::new(c, u));
    g.at(c[0], c[1]).cap(&rect_poly(c, u, len, wide), Y, &plain([92.0, 104.0, 52.0]).tone(236.0));
    let (mut b, mut k) = (-wide / 2.0 + 1.5, rng.int(0, 7));
    while b < wide / 2.0 - 4.0 {
        let w = rng.range(5.0, 9.5).min(wide / 2.0 - 1.5 - b);
        let bloom = plain(BLOOM[k as usize % 8]);
        for a in every(-len / 2.0 + 2.0, len / 2.0 - 3.0, 78.0) {
            let r = f.rect(a, (len / 2.0 - 2.0).min(a + 77.0), b, b + w - 1.1);
            g.at(r[0][0], r[0][1]).walls(&r, Y, Y + 0.55, &bloom.tone(230.0));
            g.cap(&r, Y + 0.55, &bloom.tone(if k % 2 == 1 { 252.0 } else { 242.0 }));
        }
        if rng.chance(0.72) {
            k += rng.int(1, 3);
        }
        b += w;
    }
}
/// n long greenhouses side by side.
pub fn greenhouses(city: &mut City, c: P2, u: P2, n: usize, len: f64) {
    step!("greenhouses");
    const Y: f64 = 0.4;
    const WIDTH: f64 = 8.4;
    let glass = plain([176.0, 214.0, 214.0]).kind(kind::GLASSPANE).flag(flag::WARM).tone(240.0).seed(1.0);
    let (rib, f, half) = (metal([232.0, 238.0, 240.0], 253.0), Axes::new(c, u), len / 2.0);
    for i in 0..n {
        let b = (i as f64 - (n as f64 - 1.0) / 2.0) * WIDTH;
        // a along the house, k from -1 to 1 across it
        let at = |a: f64, k: f64, h: f64| f.up(a, b + k * WIDTH / 2.0, Y + h);
        let p = f.at(0.0, b);
        let o = city.b.at(p[0], p[1]);
        for q in 0..4 {
            let a0 = -half + q as f64 * len / 4.0;
            let a1 = a0 + len / 4.0;
            for s in [-1.0, 1.0] {
                let roof = [at(a0, s, 4.6), at(a1, s, 4.6), at(a1, 0.0, 7.0), at(a0, 0.0, 7.0)];
                o.face_uv(&roof, [0.0, 1.0, 0.0], &glass, [0.0, 0.0, 6.0, 1.0]);
            }
        }
        for s in [-1.0, 1.0] {
            let (e, out) = (s * len / 2.0, [u[0] * s, 0.0, u[1] * s]);
            let front = [at(e, -1.0, 0.0), at(e, 1.0, 0.0), at(e, 1.0, 4.6), at(e, -1.0, 4.6)];
            o.face_uv(&front, out, &glass, [0.0, 0.0, 2.0, 1.0]);
            o.face(&[at(e, -1.0, 4.6), at(e, 1.0, 4.6), at(e, 0.0, 7.0)], out, &glass);
        }
        o.beam(at(-half, 0.0, 7.0), at(half, 0.0, 7.0), 0.3, &rib);
        o.beam(at(-half, 1.0, 4.6), at(half, 1.0, 4.6), 0.4, &rib);
    }
    for s in [-1.0, 1.0] {
        let b = s * n as f64 * WIDTH / 2.0;
        let side = [f.up(-half, b, Y), f.up(half, b, Y), f.up(half, b, Y + 4.6), f.up(-half, b, Y + 4.6)];
        city.b.face_uv(&side, [f.v[0] * s, 0.0, f.v[1] * s], &glass, [0.0, 0.0, 24.0, 1.0]);
    }
    city.top(rect_poly(c, u, len, n as f64 * WIDTH), Y + 6.0);
}

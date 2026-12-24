//! The mountains: the lie of the land, and single builders.

use super::*;
use crate::landmarks::Plot;
use crate::places::mountains::*;
use crate::prelude::*;

pub const CASES: &[Case] = &[
    ("mountainPlace", place),
    ("mountainWater", water),
    ("mountainDam", dam),
    ("mountainHouses", houses),
    ("mountainRoads", roads),
    ("mountainSights", sights),
    ("mountainBlocks", blocks),
];

/// Steep open country.
struct Steep(Facts);
impl Place for Steep {
    fn facts(&self) -> &Facts {
        &self.0
    }
    fn dens(&self, _: f64, _: f64) -> f64 {
        0.6
    }
    fn hill(&self, x: f64, z: f64, _: f64) -> f64 {
        70.0 + 60.0 * sin(x / 210.0 + 0.4) + 25.0 * cos(z / 130.0 + x / 300.0) + 4.0 * sin(z / 31.0)
    }
}
fn climb(cx: &mut Ctx) {
    cx.place = Rc::new(Steep(Facts::default()));
}
fn kept(cx: &Ctx, out: &mut Dump) {
    let circles: Vec<_> = cx.keep.borrow().iter().map(|k| ([k.x, k.z, k.r], k.inn)).collect();
    out.say("case/keep", circles);
}

/// Everything that describes the place, for a tuned layout and for two others.
fn place(city: &mut City, _: &mut Ctx, out: &mut Dump) {
    for (i, tuned) in [true, false, false].into_iter().enumerate() {
        let place = crate::places::make(PlaceId::Mountains, &mut city.rng, tuned);
        let mut cx = Ctx::new(place.clone());
        let far = Frame(-4352.0, -4752.0, 2176.0, 5, 5);
        cx.d = Field::new(far, 300.0);
        cx.t = Field::new(far, 0.0);
        place.lines(city, &mut cx);
        let mut r = Rng::new(50.0 + i as f64);
        let mut spots = Vec::new();
        for _ in 0..6000 {
            let (x, z) = (r.range(-3600.0, 3600.0), r.range(-4300.0, 2900.0));
            let h = place.hill(x, z, 300.0);
            spots.extend([x, z, h, place.dens(x, z), place.front(x, z), place.firm(x, z), place.pine(x, z, h)]);
            spots.extend([place.wood(x, z, h, 0.1, 200.0), place.field(x, z, h, 0.07, 80.0)]);
            spots.extend([cx.hway.dist(x, z), cx.rail.dist(x, z)]);
        }
        out.put(format!("case/spots{i}"), &spots);
        for (k, l) in place.loops().into_iter().enumerate() {
            let kinds: Vec<u8> = l.pts.iter().map(|p| (l.kind)(p[0], p[1], 0.0)).collect();
            out.say(format!("case/loop{i}.{k}"), (l.pts, kinds, l.step));
        }
        for (k, g) in place.grids().into_iter().enumerate() {
            let mut o = Vec::new();
            for _ in 0..1500 {
                let (a, b) = (r.range(-1150.0, 950.0), r.range(-770.0, 560.0));
                let [x, z] = (g.map)(a, b);
                o.extend([x, z, f64::from((g.inside)(x, z))]);
            }
            out.put(format!("case/streets{i}.{k}"), &o);
            let lines: Vec<_> = (0..30).map(|i| (u8::from((g.av_i)(i)), u8::from((g.av_j)(i)))).collect();
            out.say(format!("case/grid{i}.{k}"), (g.a0, g.b0, g.si, g.sj, lines, g.half, g.wide, g.brick));
        }
        let line = |p: &Option<Line>| p.as_ref().map(|p| p.p.clone());
        out.say(format!("case/lines{i}"), (line(&cx.road), line(&cx.track)));
    }
}

fn water(city: &mut City, cx: &mut Ctx, out: &mut Dump) {
    climb(cx);
    let mut r = Rng::new(8.0);
    for i in 0..5 {
        let (a, x, z) = (r.range(-3.0, 3.0), r.range(-900.0, 900.0), r.range(-900.0, 900.0));
        let f = Axes::new([x, z], [cos(a), sin(a)]);
        let course: Vec<P2> = (0..4 + i % 2).map(|k| f.at(k as f64 * 70.0, r.range(-20.0, 20.0))).collect();
        waterfall(city, cx, &course, 9.0 + i as f64, 14.0 + 2.0 * i as f64);
        plume(city, cx, f.at(-20.0, 200.0), f.at(40.0 + 4.0 * i as f64, 210.0), 12.0 + i as f64, 25.0);
    }
    kept(cx, out);
}

fn dam(city: &mut City, cx: &mut Ctx, _: &mut Dump) {
    climb(cx);
    let basin = [[60.0, -700.0], [240.0, -900.0], [60.0, -1200.0], [-300.0, -1100.0], [-340.0, -760.0]];
    arch_dam(city, cx, &DamPlan { a: [-262.0, -420.0], b: [190.0, -330.0], top: 190.0, foot: 60.0, basin: &basin });
}

/// Outlines of blocks: from four to seven corners, of all sizes.
fn outline(r: &mut Rng, i: usize) -> (Vec<P2>, P2) {
    let c = [r.range(-1200.0, 1200.0), r.range(-1200.0, 1200.0)];
    let (rx, rz) = (r.range(40.0, 90.0), r.range(34.0, 70.0));
    let p = ngon_turned(c, rx, rz, 4 + i % 4, r.range(0.0, 3.0));
    let c = centroid(&p);
    (p, c)
}

fn houses(city: &mut City, cx: &mut Ctx, out: &mut Dump) {
    climb(cx);
    let (mut r, up) = (Rng::new(12.0), cx.place.clone());
    let gf = |x: f64, z: f64| up.hill(x, z, 300.0);
    for _ in 0..12 {
        let (c, a) = ([r.range(-900.0, 900.0), r.range(-900.0, 900.0)], r.range(-3.0, 3.0));
        chalet(city, cx, c, a, r.range(0.9, 1.7), &gf);
    }
    for i in 0..16 {
        let (p, _) = outline(&mut r, i);
        chalet_block(city, cx, &p, if i % 3 == 0 { &|_, _| 0.4 } else { &gf });
    }
    lookout(city, cx, [200.0, 300.0], 0.7);
    lookout(city, cx, [-500.0, 100.0], -2.2);
    let mut built = Field::new(Frame(-2688.0, -3088.0, 16.0, 337, 337), 0.0);
    for (i, v) in built.a.iter_mut().enumerate() {
        *v = if i % 7 < 2 { 1.0 } else { 0.0 };
    }
    cx.built = built;
    hamlets(city, cx, 40, |x, z| x + z < 1500.0);
    cx.d.a.fill(-20.0);
    covered_bridge(city, cx, [-30.0, 14.0], [31.0, 40.0]);
    cx.d.a.fill(9.0);
    covered_bridge(city, cx, [100.0, 14.0], [80.0, 90.0]);
    kept(cx, out);
}

/// A railway above streets and footpaths, over land and water, and roads that begin near a street or far from all.
fn roads(city: &mut City, cx: &mut Ctx, out: &mut Dump) {
    climb(cx);
    let mut r = Rng::new(21.0);
    for _ in 0..90 {
        let (x, z) = (r.range(-900.0, 900.0), r.range(-500.0, 500.0));
        let (a, l, y) = (r.range(-3.0, 3.0), r.range(60.0, 300.0), r.range(0.0, 90.0));
        let b = [x + cos(a) * l, y + r.range(-3.0, 3.0), z + sin(a) * l];
        city.street(vec![[x, y, z], b], r.range(4.0, 10.0), Street::default());
        let p = vec![[x + 30.0, y, z], [b[0], b[1], b[2] + 40.0]];
        city.walk(p, r.range(0.8, 2.0), WalkKind::Block, false);
    }
    let track =
        [[-900.0, 96.0, -200.0], [-400.0, 90.0, 60.0], [0.0, 84.0, 20.0], [500.0, 92.0, -90.0], [900.0, 88.0, 200.0]];
    let track = Path::smooth(&track, false, 11.0);
    stone_arches(city, cx, &track, 60.0, 800.0);
    cx.d.a.fill(-9.0);
    stone_arches(city, cx, &track, 1000.0, 1010.0);
    stone_arches(city, cx, &track, 1100.0, 1500.0);
    cx.d.a.fill(300.0);
    for k in 0..6 {
        let (x, z, a) = (r.range(-700.0, 700.0), r.range(-400.0, 400.0), r.range(-3.0, 3.0));
        let x = if k == 5 { 5000.0 } else { x };
        let point = |i: usize| {
            let (l, a) = (i as f64 * 60.0, a + i as f64 * 0.2);
            let (x, z) = (x + cos(a) * l, z + sin(a) * l);
            [x, cx.ground(x, z) + 2.0, z]
        };
        let path = Path::smooth(&(0..7).map(point).collect::<Vec<_>>(), false, 7.0);
        pass_road(city, cx, &path);
    }
    kept(cx, out);
}

/// The landmarks, on blocks of many shapes, with the water now on one side and now on the other.
fn sights(city: &mut City, cx: &mut Ctx, _: &mut Dump) {
    let far = Frame(-4352.0, -4752.0, 16.0, 545, 545);
    cx.d = Field::new(far, 0.0);
    for i in 0..far.3 * far.4 {
        let (x, z) = (far.0 + (i % far.3) as f64 * far.2, far.1 + (i / far.3) as f64 * far.2);
        cx.d.a[i] = (100.0 * sin(x / 150.0) + 80.0 * cos(z / 170.0)) as f32;
    }
    let mut r = Rng::new(31.0);
    for i in 0..5 {
        let (mut plans, mut wish) = (Vec::new(), Wish::default());
        for k in 0..3 {
            let (p, c) = outline(&mut r, i + k);
            let (size, w) = (r.range(1.0, 1.9), r.range(-0.2, 0.2));
            plans.push((
                p.iter().map(|q| [c[0] + (q[0] - c[0]) * size, c[1] + (q[1] - c[1]) * (size + w)]).collect(),
                c,
            ));
        }
        let plot = |k: usize| -> (&Vec<P2>, P2) { (&plans[k].0, plans[k].1) };
        if i % 2 == 0 {
            (wish.gate, wish.az) = (Some(0.95 + i as f64), Some(0.5));
        }
        let site = Site { kind: "citadel", i: 0, j: 0, m: 2, n: 2, id: 0, c: plans[1].1, wish, h: None, side: 0 };
        let ((p, c), none) = (plot(0), None);
        hotel(city, cx, &Plot { p, c, site: none, gf: None });
        let (p, c) = plot(1);
        citadel(city, cx, &Plot { p, c, site: (i != 3).then_some(&site), gf: None });
        let (p, c) = plot(2);
        saddle(city, cx, &Plot { p, c, site: none, gf: None });
    }
}

/// What fills the blocks, level and sloping, away from the middle of the town.
fn blocks(city: &mut City, cx: &mut Ctx, out: &mut Dump) {
    let place = Rc::new(Mountains::make(&mut city.rng, true));
    let (steep, cell) = (Steep(Facts::default()), Cell { g: 0, i: 0, j: 0 });
    cx.place = place.clone();
    let (mut r, mut sloped) = (Rng::new(77.0), Vec::new());
    for i in 0..60 {
        let (p, c) = outline(&mut r, i);
        let d = r.range(0.0, 3000.0);
        if place.dens(c[0], c[1]) > 0.36 {
            sloped.push(place.slope(city, cx, &p, &p, &|_, _| 0.0, c, d));
        } else if i % 2 == 0 {
            place.block(city, cx, &p, c, d, cell);
        } else {
            sloped.push(place.slope(city, cx, &p, &p, &|x, z| steep.hill(x, z, 300.0), c, d));
        }
    }
    out.say("case/sloped", sloped);
}

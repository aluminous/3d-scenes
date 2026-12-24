//! The canals: their plan, and their builders one at a time.

use super::*;
use crate::landmarks::Plot;
use crate::places::canals::bridges::bowstring;
use crate::places::canals::country::{farm, flower_field, greenhouses, polder, Crop};
use crate::places::canals::mills::{turbine, windmill};
use crate::places::canals::station::terminus;
use crate::places::canals::town::{CountryRoad, Meeting, Town};
use crate::places::canals::{church, market, Canals};
use crate::places::{lifted, lifted_at};
use crate::prelude::*;

pub const CASES: &[Case] = &[
    ("canals-place", place),
    ("canals-town", town),
    ("canals-mills", mills),
    ("canals-country", country),
    ("canals-landmarks", landmarks),
    ("canals-lines", lines),
];

fn place(city: &mut City, cx: &mut Ctx, out: &mut Dump) {
    let mut rng = Rng::new(city.seed + 7919.0 * 5.0);
    let place = Canals::make(&mut rng, city.seed == DEFAULT_SEED);
    let after = rng.next();
    let mut r = Rng::new(9.0);
    let spots: Vec<P2> = (0..4000).map(|_| [r.range(-7000.0, 7000.0), r.range(-7000.0, 3000.0)]).collect();
    let loops: Vec<_> = place
        .loops()
        .into_iter()
        .map(|l| {
            let kinds: Vec<u8> = spots[..200].iter().map(|p| (l.kind)(p[0] * 0.4, p[1] * 0.4, 0.5)).collect();
            (l.pts, l.step, l.own, kinds)
        })
        .collect();
    out.say("case/loops", loops);
    let grids: Vec<_> = place
        .grids()
        .into_iter()
        .map(|g| {
            let map: Vec<P2> = spots[..50].iter().map(|p| (g.map)(p[0] * 0.05, p[1] * 0.05)).collect();
            let near: Vec<bool> = spots.iter().map(|p| (g.inside)(p[0] * 0.3, p[1] * 0.3)).collect();
            let lines: Vec<_> = (0..40).map(|i| ((g.av_i)(i), (g.av_j)(i))).collect();
            let flags = [g.no_shore, g.no_long, g.old, g.village, g.twin, g.first, g.last];
            ((g.a0, g.b0, g.si, g.sj, map, near, lines, flags), (g.half, g.wide, g.min_area, g.join, g.brick))
        })
        .collect();
    out.say("case/grids", grids);
    let country: Vec<_> = spots
        .iter()
        .map(|p| {
            let (x, z) = (p[0] * 0.5, p[1] * 0.5);
            let (h, d) = (r.range(0.0, 60.0), r.range(0.0, 120.0));
            let spot =
                [place.hill(p[0], p[1], 90.0), place.dens(x, z), place.front(x, z), place.wood(x, z, 0.0, 0.0, 0.0)];
            (spot, place.pine(x, z, h), place.field(x, z, h, 0.0, d), place.mend(x, z), place.firm(x, z))
        })
        .collect();
    out.say("case/country", country);
    place.lines(city, cx);
    let line = |p: &Option<Line>| p.as_ref().map(|p| p.p.clone());
    let far: Vec<_> = spots.iter().map(|p| (cx.hway.dist(p[0], p[1]), cx.rail.dist(p[0], p[1]))).collect();
    out.say("case/lines", (line(&cx.road), line(&cx.track), far, &cx.paved, after));
    let f = place.facts();
    out.say("case/facts", (f.sea, f.sink, &f.balloons, (f.view.target, f.view.az, f.view.el, f.view.dist), f.air));
}

fn town(city: &mut City, _: &mut Ctx, _: &mut Dump) {
    for (sectors, rows) in [(6, vec![2, 1, 1, 1, 1]), (5, vec![2, 1, 1, 2]), (7, vec![1, 1, 1, 1, 2])] {
        let town = Town::new(sectors, &rows, 2.0 + sectors as f64 * 0.1);
        let mut country = Vec::new();
        for k in 0..=sectors {
            let reach = if k % sectors == 0 { 0.0 } else { town.ring + 30.0 + 12.0 * city.rng.int(0, 60) as f64 };
            let meets = (k == 2).then_some(Meeting { r: reach + 40.0, y: 1.5, w: 6.5 });
            country.push(CountryRoad { reach, meets });
        }
        town.build(city, &country);
        town.ramparts(city);
    }
}

fn mills(city: &mut City, _: &mut Ctx, _: &mut Dump) {
    for i in 0..12 {
        let c = [city.rng.range(-900.0, 900.0), city.rng.range(-900.0, 900.0)];
        let (y, face, s) = (city.rng.range(0.0, 6.0), city.rng.range(-3.0, 3.0), 1.0 + i as f64 * 0.03);
        windmill(city, c, y, face, s);
        turbine(city, [c[1], c[0]], face);
    }
}

fn country(city: &mut City, _: &mut Ctx, _: &mut Dump) {
    for _ in 0..6 {
        let a = city.rng.range(-3.0, 3.0);
        let (u, x, z) = ([cos(a), sin(a)], city.rng.range(-900.0, 900.0), city.rng.range(-900.0, 900.0));
        farm(city, [x, z], u);
        let (len, wide) = (city.rng.range(100.0, 200.0), city.rng.range(60.0, 114.0));
        flower_field(city, [z, x], u, len, wide);
        let (n, len) = (city.rng.int(3, 11), city.rng.range(80.0, 168.0));
        greenhouses(city, [x + 300.0, z], u, n as usize, len);
    }
    for i in 0..5 {
        let a = i as f64;
        let line = (0..60).map(|k| [k as f64 * 40.0 * cos(a), 0.3, k as f64 * 40.0 * sin(a)]).collect();
        city.street(line, 4.5, Street::default());
    }
    let free = |p: P2, m: f64| hypot(p[0], p[1]) > 400.0 + m && noise2(p[0] / 300.0, p[1] / 300.0) < 0.8;
    polder(city, &free, &mut |i, j, _| match (hash2i(i, j) * 4.0) as i32 {
        0 => Crop::Grass,
        1 => Crop::Flowers,
        2 => Crop::Farm,
        _ => Crop::Greenhouses,
    });
}

/// Churches and markets on uneven plots of many sizes.
fn landmarks(city: &mut City, cx: &mut Ctx, _: &mut Dump) {
    let mut r = Rng::new(17.0);
    for i in 0..30 {
        let (c, a) = ([r.range(-900.0, 900.0), r.range(-900.0, 900.0)], r.range(0.0, TAU));
        let (w, d) = (r.range(45.0, 190.0), r.range(40.0, 130.0));
        let mut p = rect_poly(c, [cos(a), sin(a)], w, d);
        p.iter_mut().flatten().for_each(|v| *v += r.range(-6.0, 6.0));
        let c = centroid(&p);
        let wish = Wish { tall: Some(1.2), ..Wish::default() };
        let site = Site { kind: "church", i: 0, j: 0, m: 1, n: 1, id: 1, c, wish, h: None, side: 0 };
        let plot = Plot { p: &p, c, site: (i % 3 == 0).then_some(&site), gf: None };
        if i % 2 == 0 {
            church(city, cx, &plot);
        } else {
            market(city, cx, &plot);
        }
    }
}

/// The bridge of the expressway, and the terminus.
fn lines(city: &mut City, cx: &mut Ctx, out: &mut Dump) {
    let road = [[-900.0, -700.0, 11.0], [-300.0, -500.0, 27.0], [200.0, 0.0, 38.0], [400.0, 700.0, 22.0]];
    let road = Rc::new(lifted(&road, 12.0));
    let mut spans = Vec::new();
    for (s0, s1) in [(300.0, 760.0), (900.0, 1080.0)] {
        let span = bowstring(city, &road, s0, s1);
        let skip: Vec<bool> = (0..200).map(|i| (span.skip)([0.0; 3], i as f64 * 8.0)).collect();
        spans.push((span.c, span.dir, skip));
    }
    out.say("case/spans", spans);
    let track = Rc::new(lifted_at(&[[-900.0, 500.0], [-420.0, 446.0], [420.0, 446.0], [760.0, 430.0]], 8.0, 12.0));
    terminus(city, cx, &track, 700.0, 196.0);
    terminus(city, cx, &track, 1200.0, 150.0);
}

//! What describes the harbour, and what stands by the water there and elsewhere.

use super::*;
use crate::places::harbour::*;
use crate::places::spans::{stayed, suspend, Span};
use crate::places::waterside::*;
use crate::places::{lifted, sailing};
use crate::prelude::*;

pub const CASES: &[Case] = &[
    ("harbour_tuned", tuned),
    ("harbour_free", free),
    ("harbour_waterside", waterside),
    ("harbour_spans", spans),
    ("harbour_port", port),
    ("harbour_hall", hall),
];

fn tuned(city: &mut City, cx: &mut Ctx, out: &mut Dump) {
    describe(city, cx, true, out);
}
fn free(city: &mut City, cx: &mut Ctx, out: &mut Dump) {
    describe(city, cx, false, out);
}
fn describe(city: &mut City, cx: &mut Ctx, tuned: bool, out: &mut Dump) {
    let place = Harbour::make(&mut city.rng, tuned);
    out.say("case/next", city.rng.next());
    let mut r = Rng::new(9.0);
    let mut spots = Vec::new();
    for _ in 0..20000 {
        spots.push([r.range(-4000.0, 4000.0), r.range(-4500.0, 3500.0)]);
    }
    let l = &place.loops()[0];
    out.say("case/shore", (&l.pts, spots.iter().map(|p| (l.kind)(p[0], p[1], 0.0) as u8).collect::<Vec<_>>()));
    let g = &place.grids()[0];
    out.say("case/grid", (g.a0, g.b0, &g.si, &g.sj));
    out.say("case/avenues", (0..20).map(|i| [(g.av_i)(i), (g.av_j)(i)]).collect::<Vec<_>>());
    out.put("case/map", &spots.iter().flat_map(|p| (g.map)(p[0], p[1])).collect::<Vec<_>>());
    out.put("case/inside", &spots.iter().map(|p| f64::from((g.inside)(p[0], p[1]))).collect::<Vec<_>>());
    place.lines(city, cx);
    let (road, track) = (cx.road.clone().unwrap(), cx.track.clone().unwrap());
    out.say("case/lines", (&road.p, &track.p, &cx.paved));
    let mut o = Vec::new();
    for [x, z] in spots {
        let (h, sl, d) = (r.range(0.0, 90.0), r.range(0.0, 0.3), r.range(0.0, 120.0));
        o.extend([place.hill(x, z, d), place.dens(x, z), place.front(x, z), place.wood(x, z, h, sl, d)]);
        o.extend([place.field(x, z, h, sl, d), cx.hway.dist(x, z), cx.rail.dist(x, z)]);
        o.push(f64::from(place.no_street(x, z, 6.5)));
        o.push(f64::from(place.no_block(&rect_poly([x, z], [0.6, 0.8], 90.0, 60.0))));
    }
    out.put("case/spots", &o);
}

/// An island in the sea of the small cases.
fn island(cx: &mut Ctx) {
    let mut r = Rng::new(5.0);
    let land = Loop::new(blob([100.0, -100.0], [520.0, 380.0], 0.3, &mut r, 0.12, 40), |_, _, _| Coast::Low);
    let (d, t, shores) = make_shore(&[land], Frame { x0: -1352.0, z0: -1352.0, cell: 16.0, nx: 170, nz: 170 });
    (cx.d, cx.t) = (d, t);
    cx.shores = shores.into_iter().map(Rc::new).collect();
}
fn waterside(city: &mut City, cx: &mut Ctx, _: &mut Dump) {
    island(cx);
    let shore = cx.shores[0].clone();
    finger_piers(city, &shore, &[5, 30, 60, 90], 118.0, 26.0);
    finger_piers(city, &shore, &[20, 45], 110.0, 24.0);
    for (i, n, gap, max) in [(40, 5, 66.0, 235.0), (75, 4, 60.0, 170.0), (110, 3, 62.0, 250.0)] {
        marina(city, cx, shore.at(i, -150.0), shore.normal(i), n, gap, max);
    }
    marina(city, cx, [1300.0, 900.0], [0.6, 0.8], 3, 62.0, 250.0);
    lighthouse(city, [900.0, 900.0], 2.0, Light::default());
    lighthouse(city, [-900.0, 700.0], 1.4, Light { h: 30.0, name: Some("Lighthouse"), ..Light::default() });
    lighthouse(city, [-700.0, -900.0], 1.4, Light { h: 22.0, red: false, ..Light::default() });
    sailing(city, cx, 20, [-1200.0, -1200.0, 1200.0, 1200.0], &[[800.0, 800.0, 200.0], [-900.0, 0.0, 150.0]]);
    for i in 0..200 {
        let m = box_paint(i as f64 / 200.0);
        city.b.cap(&ngon([i as f64 * 5.0, 1100.0], 2.0, 2.0, 5), 3.0, &m);
    }
}
fn spans(city: &mut City, cx: &mut Ctx, out: &mut Dump) {
    island(cx);
    let course = [[-1300.0, 300.0, 13.0], [-600.0, 120.0, 30.0], [100.0, -60.0, 38.0], [1200.0, -400.0, 15.0]];
    let line = Rc::new(lifted(&course, 14.0));
    let level = Rc::new(lifted(&[[-900.0, -1100.0, 60.0], [900.0, -900.0, 60.0]], 12.0));
    let list = [
        suspend(city, cx, &line, 420.0, 1500.0),
        suspend(city, cx, &level, 200.0, 1100.0),
        stayed(city, &line, 300.0, 1300.0, 176.0),
        stayed(city, &level, 150.0, 1000.0, 236.0),
    ];
    let skips = |s: &Span| (0..500).map(|i| (s.skip)([0.0; 3], i as f64 * 5.0)).collect::<Vec<_>>();
    out.say("case/spans", list.iter().map(|s| (s.c, skips(s))).collect::<Vec<_>>());
}
/// Once with open country behind the yard, once with streets close to its back.
fn port(city: &mut City, _: &mut Ctx, _: &mut Dump) {
    container_port(city);
    let f = Axes::new([772.0, 660.0], unit([772.0, 660.0], [676.0, -60.0]));
    for (a, b, w) in [(300.0, 296.0, 9.0), (200.0, 251.0, 5.0), (500.0, 230.0, 7.0)] {
        city.street(vec![f.up(a, b, 1.0), f.up(a + 300.0, b + 40.0, 2.0)], w, Street::default());
    }
    container_port(city);
}
fn hall(city: &mut City, cx: &mut Ctx, _: &mut Dump) {
    island(cx);
    let shore = cx.shores[0].clone();
    for i in [12, 70] {
        let n = shore.normal(i);
        concert_hall(city, shore.at(i, 0.0), [-n[0], -n[1]]);
    }
    let course = [[-1078.0, 980.0], [-1010.0, 1075.0], [-880.0, 1140.0], [-700.0, 1180.0], [-500.0, 1185.0]];
    breakwater(city, &course, Light { h: 30.0, name: Some("Lighthouse"), ..Light::default() });
    let short = [[930.0, 900.0], [905.0, 1010.0]];
    breakwater(city, &short, Light { h: 22.0, red: false, ..Light::default() });
}

//! What describes the islands, and what is built only there.

use super::*;
use crate::landmarks::{Bridge, Plot};
use crate::places::islands::{airport::airport, *};
use crate::prelude::*;

pub const CASES: &[Case] = &[
    ("islands_tuned", tuned),
    ("islands_free", free),
    ("airport", flights),
    ("lagoon", lagoon),
    ("beach", beach),
    ("terraces", tower),
    ("link_bridge", links),
];

fn tuned(city: &mut City, _: &mut Ctx, out: &mut Dump) {
    describe(city, true, out);
}
fn free(city: &mut City, _: &mut Ctx, out: &mut Dump) {
    describe(city, false, out);
}
fn describe(city: &mut City, tuned: bool, out: &mut Dump) {
    let place = Islands::make(&mut city.rng, tuned);
    out.say("case/next", city.rng.next());
    let loops = place.loops();
    let kinds = |l: &Loop| (0..200).map(|i| (l.kind)(i as f64 * 9.0, i as f64 * -7.0, i as f64 / 200.0)).collect();
    let rows: Vec<(Vec<P2>, Vec<u8>)> = loops.iter().map(|l| (l.pts.clone(), kinds(l))).collect();
    out.say("case/loops", rows);
    let mut grids = Vec::new();
    for g in place.grids() {
        let line: Vec<P2> = (0..60).map(|i| (g.map)(i as f64 * 30.0 - 900.0, i as f64 * 17.0 - 400.0)).collect();
        let avenues: Vec<bool> = (0..12).flat_map(|i| [(g.av_i)(i), (g.av_j)(i)]).collect();
        let inside: Vec<bool> = line.iter().map(|p| (g.inside)(p[0], p[1])).collect();
        grids.push((g.a0, g.b0, g.si.clone(), g.sj.clone(), line, avenues, inside));
    }
    out.say("case/grids", grids);
    let mut r = Rng::new(9.0);
    let mut o = Vec::new();
    for _ in 0..20000 {
        let (x, z) = (r.range(-4000.0, 4000.0), r.range(-4500.0, 3500.0));
        let (h, sl, d) = (r.range(0.0, 30.0), r.range(0.0, 1.0), r.range(0.0, 120.0));
        o.extend([place.hill(x, z, d), place.dens(x, z), place.front(x, z)]);
        o.extend([f64::from(place.quay(x, z)), f64::from(place.plain_quay(x, z))]);
        o.extend([place.wood(x, z, h, sl, d), place.pine(x, z, h), place.field(x, z, h, sl, d)]);
    }
    out.put("case/spots", &o);
}

/// Open water all round, for what stands in it.
fn flood(cx: &mut Ctx) {
    cx.d.a.fill(-20.0);
}
fn flights(city: &mut City, cx: &mut Ctx, out: &mut Dump) {
    flood(cx);
    airport(city, cx, &airport::axes());
    out.buf("case/plane0", &plane(0), (0, 0));
    out.buf("case/plane1", &plane(1), (0, 0));
    let mut parked = city.airport.as_ref().map(|a| a.parked.clone()).unwrap_or_default();
    parked.sort_by_key(|p| p.kind);
    out.say("case/parked", parked.iter().map(|p| (p.p, p.dir, p.kind)).collect::<Vec<_>>());
    car_park(city, &Axes::new([200.0, 90.0], [0.6, 0.8]), 1.2);
}
fn lagoon(city: &mut City, cx: &mut Ctx, _: &mut Dump) {
    flood(cx);
    lagoon_huts(city, cx, &[[0.0, 0.0], [40.0, 0.0], [86.0, 14.0], [128.0, 52.0], [150.0, 108.0], [146.0, 170.0]]);
}
fn beach(city: &mut City, cx: &mut Ctx, _: &mut Dump) {
    let mut r = Rng::new(5.0);
    let outline = blob([300.0, -200.0], [900.0, 700.0], 0.4, &mut r, 0.3, 40);
    let kind = |x: f64, _: f64, _: f64| u8::from(x > 100.0);
    let (_, _, shores) = make_shore(&[Loop::new(outline, kind)], Frame(-4352.0, -4752.0, 16.0, 545, 545));
    beach_life(city, cx, &shores[0], &|_, _| true, 11.0);
    beach_life(city, cx, &shores[0], &|_, z| z < 0.0, 15.0);
}
fn tower(city: &mut City, cx: &mut Ctx, _: &mut Dump) {
    let (p, c) = (ngon([30.0, -50.0], 48.0, 40.0, 7), [30.0, -50.0]);
    terraces(city, cx, &Plot { p: &p, c, site: None, gf: None });
}
/// Streets that end round a circle of water.
fn links(city: &mut City, cx: &mut Ctx, out: &mut Dump) {
    flood(cx);
    for i in 0..9 {
        let a = i as f64 * 0.7;
        let at = |r: f64| [cos(a) * r, 0.06, sin(a + 0.05 * i as f64) * r];
        let p = vec![at(170.0), at(200.0), at(240.0)];
        cx.runs.push(Run { p, wide: i % 3 == 0, a: true, b: i % 4 == 0, dir_j: false, q: i, grid: 0 });
    }
    let usual = Strait::default();
    let straits = [
        ([20.0, 10.0], Strait { max: 480.0, s: 0.8, ..usual }),
        ([-60.0, 90.0], Strait { max: 520.0, rise: 10.0, reach: 700.0, ..usual }),
        ([0.0, 0.0], Strait { max: 100.0, ..usual }),
        ([30.0, 0.0], Strait { to: Some([30.0, 0.0]), reach: 700.0, ..usual }),
    ];
    let mut found = Vec::new();
    for (at, o) in straits {
        let l = link_bridge(city, cx, at, Bridge::Arch, o);
        found.push(l.map(|l| (l.deck.p.clone(), l.c, l.len, l.dir)));
    }
    out.say("case/links", found);
}

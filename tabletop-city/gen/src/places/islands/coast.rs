//! Along the coast: the tower on its islet, a cruise ship, the lighthouse, the lagoon, beaches and boats.

use super::super::*;
use super::{beach_life, lagoon_huts, ROCK};
use crate::landmarks::*;
use crate::places::waterside::{lighthouse, marina, Light};

/// Builds all of it; the shores of the islands with towns come first in the list of shores.
pub fn coast(city: &mut City, cx: &Ctx, towns: usize) {
    let islet = tower_islet(city, cx);
    liner(city, cx);
    let light = Light { h: 30.0, name: Some("Lighthouse"), ..Light::default() };
    lighthouse(city, ROCK, cx.ground(ROCK[0], ROCK[1]).max(2.0), light);
    lagoon(city, cx);
    beaches(city, cx, towns);
    boats(city, cx, islet);
}

/// The spot d metres inland from the shore nearest to a place, and the direction inland.
fn landing(cx: &Ctx, at: P2, d: f64) -> Option<(P2, P2)> {
    let l = near_shore(cx, at[0], at[1])?;
    let shore = &cx.shores[l.s];
    Some((shore.at(l.i, d), shore.normal(l.i)))
}

/// Radius of the tower's islet.
const ISLET: f64 = 87.0;
/// The observation tower on a round islet of its own, which a footbridge leads to. Returns the middle of the islet.
fn tower_islet(city: &mut City, cx: &Ctx) -> Option<P2> {
    let (o, n) = landing(cx, [330.0, 130.0], 0.0)?;
    let f = Axes::new(o, [-n[0], -n[1]]);
    let c = f.at(178.0, 0.0);
    let (quay, walk, sea) = (city.mats.quay, city.mats.walk, city.sea);
    let (rim, step) = (ngon(c, 84.0, 84.0, 64), ngon(c, ISLET, ISLET, 64));
    city.at(c);
    city.b.walls(&rim, sea - 4.0, 1.4, &quay);
    city.g.cap(&rim, 1.4, &walk.tone(250.0));
    city.b.walls(&step, sea - 4.0, sea + 1.4, &quay);
    city.g.cap(&step, sea + 1.4, &walk);
    let p = ngon(c, 68.0, 68.0, 40);
    at_level(city, 1.0, |city| landmark(city, cx, "tower", &Plot { p: &p, c, site: None, gf: None }));
    // a ring of palms, open where the bridge arrives
    let gate = atan2(-f.u[1], -f.u[0]);
    for i in 0..34 {
        let a = i as f64 / 34.0 * TAU;
        if atan2(sin(a - gate), cos(a - gate)).abs() > 0.12 {
            city.tree_at(c[0] + cos(a) * 77.0, c[1] + sin(a) * 77.0, 1.0, PALM, 1.4);
        }
    }
    let (a, b) = (f.at(-8.0, 0.0), f.at(97.0, 0.0));
    let deck = (0..=20).map(|i| i as f64 / 20.0).map(|t| up(mix2(a, b, t), 1.5 + 5.0 * sin(PI * t))).collect();
    let deck = Rc::new(Path::new(deck));
    bridge(city, cx, &BridgePlan { kind: Bridge::Girder, deck, a, b, w: 4.4, s: 1.0, posts: 30, piers: 2 });
    city.top(rim, 1.4);
    Some(c)
}

/// The lagoon between two sandy islands, with huts on stilts and a beach.
fn lagoon(city: &mut City, cx: &Ctx) {
    let Some((o, n)) = landing(cx, [150.0, 890.0], 6.0) else { return };
    let f = Axes::new(o, [-n[0], -n[1]]);
    let pier = [[0.0, 0.0], [40.0, 0.0], [86.0, 14.0], [128.0, 52.0], [150.0, 108.0], [146.0, 170.0], [112.0, 218.0]];
    lagoon_huts(city, cx, &pier.map(|p| f.at(p[0], p[1])));
    city.view("huts", "Lagoon huts", f.up(100.0, 90.0, 3.0), atan2(f.u[0], f.u[1]) + 0.5, 0.34, 270.0);
    if let Some(l) = near_shore(cx, 330.0, 960.0) {
        beach_life(city, cx, &cx.shores[l.s], &|_, _| true, 11.0);
    }
}

/// A cruise ship at its berth.
fn liner(city: &mut City, cx: &Ctx) {
    let Some((o, n)) = landing(cx, [-230.0, 160.0], -23.0) else { return };
    city.moor(boat::CRUISE_SHIP, o[0], o[1], atan2(-n[0], n[1]), 1.0);
    city.view("liner", "Cruise ship", up(o, 14.0), 0.5, 0.3, 360.0);
}
/// Parasols on the beaches of the towns, and a view of the largest beach.
fn beaches(city: &mut City, cx: &Ctx, towns: usize) {
    for shore in cx.shores.iter().take(towns) {
        beach_life(city, cx, shore, &|_, _| true, 15.0);
    }
    if let Some(shore) = cx.shores.first() {
        let i = round(shore.n as f64 * 0.4) as i32;
        let n = shore.normal(i);
        city.view("beach", "Beach", up(shore.at(i, 20.0), 3.0), atan2(-n[0], -n[1]) - 0.4, 0.34, 260.0);
    }
}
/// The marina, boats on their rounds, and sailing boats, which keep clear of the tower and the lighthouse, the cruise
/// ship and the lagoon.
fn boats(city: &mut City, cx: &Ctx, islet: Option<P2>) {
    if let Some((c, n)) = landing(cx, [-560.0, 860.0], -120.0) {
        marina(city, cx, c, n, 4, 60.0, 170.0);
    }
    for (kind, v, s0, course) in ROUNDS {
        cruise(city, kind, &offshore(cx, islet, course), v, s0, 1.0);
    }
    let mut avoid = vec![[ROCK[0], ROCK[1], 130.0], [-250.0, 180.0, 150.0], [150.0, 900.0, 190.0]];
    avoid.extend(islet.map(|c| [c[0], c[1], 150.0]));
    sailing(city, cx, 24, [-1500.0, 200.0, 1900.0, 1900.0], &avoid);
    sailing(city, cx, 12, [-600.0, -1300.0, 1900.0, -760.0], &[]);
}

/// A boat's round, kept 25 m off the shore and off the tower's islet.
fn offshore(cx: &Ctx, islet: Option<P2>, course: &[P2]) -> Vec<P2> {
    let line = |step: f64| curve2(course, true, step).p.into_iter().map(|p| [p[0], p[2]]);
    let near = |p: P2| cx.d.at(p[0], p[1]) > -25.0 || islet.is_some_and(|c| dist2(p, c) < ISLET + 25.0);
    if !line(16.0).any(near) {
        return course.to_vec();
    }
    let mut round: Vec<P2> = line(48.0).collect();
    round.pop(); // the first point once more
    let back = |p: P2, d: f64, u: P2| [p[0] - u[0] * d.max(0.0), p[1] - u[1] * d.max(0.0)];
    for k in 0..8 {
        for p in &mut round {
            *p = back(*p, cx.d.at(p[0], p[1]) + 30.0, cx.d.grad(p[0], p[1]));
            if let Some(c) = islet {
                *p = back(*p, ISLET + 30.0 - dist2(*p, c), unit(*p, c));
            }
        }
        if k < 6 {
            round = relaxed(&round);
        }
    }
    round
}
/// A closed line with its kinks smoothed: every point moves towards the middle between its neighbours.
fn relaxed(line: &[P2]) -> Vec<P2> {
    let n = line.len();
    (0..n).map(|i| mix2(line[i], mid(line[(i + n - 1) % n], line[(i + 1) % n]), 0.4)).collect()
}

/// The rounds of the boats: kind, speed, how far along the round they start, course.
#[rustfmt::skip]
const ROUNDS: [(u8, f64, f64, &[P2]); 8] = [
    (boat::FERRY, 8.0, 0.0, &[
        [-300.0, 330.0], [60.0, 420.0], [560.0, 420.0], [760.0, 640.0], [500.0, 680.0], [40.0, 620.0], [-330.0, 520.0],
    ]),
    (boat::FERRY, 7.0, 300.0, &[
        [-190.0, 1080.0], [-180.0, 760.0], [-150.0, 470.0], [420.0, 470.0], [650.0, 700.0], [640.0, 1040.0],
        [200.0, 1100.0],
    ]),
    (boat::LAUNCH, 10.0, 0.0, &[
        [620.0, 180.0], [760.0, 120.0], [830.0, 330.0], [700.0, 560.0], [480.0, 520.0], [470.0, 330.0],
    ]),
    (boat::FERRY, 8.0, 500.0, &[
        [700.0, 360.0], [860.0, 760.0], [1200.0, 940.0], [1500.0, 1050.0], [1100.0, 1120.0], [700.0, 900.0],
    ]),
    (boat::LAUNCH, 11.0, 200.0, &[
        [-300.0, -960.0], [160.0, -1010.0], [640.0, -960.0], [900.0, -880.0], [560.0, -1060.0], [60.0, -1090.0],
    ]),
    (boat::FREIGHTER, 5.0, 0.0, &[
        [1700.0, 300.0], [1720.0, -200.0], [1900.0, -900.0], [2300.0, -700.0], [2000.0, 0.0],
    ]),
    (boat::FERRY, 6.0, 900.0, &[
        [-700.0, 260.0], [-1000.0, 180.0], [-1330.0, 330.0], [-1560.0, 640.0], [-1500.0, 1080.0], [-1000.0, 1150.0],
        [-560.0, 1190.0], [-215.0, 1060.0], [-200.0, 720.0], [-420.0, 400.0],
    ]),
    (boat::CONTAINER_SHIP, 5.0, 2600.0, &[
        [2500.0, 2300.0], [1500.0, 1700.0], [300.0, 1720.0], [-900.0, 1700.0], [-2300.0, 1800.0], [-1500.0, 2500.0],
        [600.0, 2700.0],
    ]),
];

//! The concert hall, on a round terrace in the water.

use crate::prelude::*;

/// Builds it off the shore; u points out to sea.
pub fn concert_hall(city: &mut City, shore: P2, u: P2) {
    step!("concertHall");
    let (f, sea, quay) = (Axes::new(shore, u), city.sea, city.mats.quay);
    let (paving, podium) = (city.mats.walk.tone(250.0), mat(layer::STONE, [212.0, 200.0, 182.0]).seed(7.0).tone(246.0));
    let c = f.at(84.0, 0.0);
    city.at(c);
    let terrace = ngon(c, 84.0, 84.0, 64);
    city.b.walls(&terrace, sea - 4.0, 2.0, &quay);
    city.g.cap(&terrace, 2.0, &paving);
    let way = f.rect(-9.0, 26.0, -26.0, 26.0);
    city.b.walls(&way, sea - 4.0, 1.9, &quay);
    city.g.at(shore[0], shore[1]).cap(&way, 1.9, &paving);
    for i in 0..6 {
        let (r, y) = (70.0 - i as f64 * 1.9, 2.7 + i as f64 * 0.7);
        city.b.prism(&ngon(c, r, r, 64), 2.0, y, &podium);
    }
    let (great, small, rot) = (f.at(80.0, -8.0), f.at(134.0, 40.0), atan2(u[1], u[0]));
    folded_star(&mut city.b, up(great, 6.2), rot + 0.13, 12, 52.0, 33.0);
    folded_star(&mut city.b, up(small, 2.0), rot + 0.4, 9, 17.0, 13.0);
    for p in ngon_turned(c, 78.0, 78.0, 26, 0.1) {
        if dist2(p, small) > 24.0 {
            city.tree_at(p[0], p[1], 0.75, BROADLEAF, 2.0);
        }
    }
    city.top(ngon(great, 38.0, 38.0, 16), 30.0);
    city.view("hall", "Concert hall", [c[0], 18.0, c[1]], atan2(u[0], u[1]) - 0.75, 0.32, 330.0);
}
/// A roof folded from flat facets, like a paper star: ridges run out to its n points, and valleys lie between them.
/// `foot` is the middle of its floor, r its radius, h the height at which the ridges begin.
fn folded_star(b: &mut Builder, foot: P3, rot: f64, n: usize, r: f64, h: f64) {
    step!("foldedStar");
    let tile = mat(layer::STONE, [244.0, 244.0, 240.0]).tone(254.0);
    let lining = plain([214.0, 216.0, 214.0]).tone(236.0);
    let glass = plain([112.0, 146.0, 160.0]).kind(kind::GLASSPANE).flag(flag::WARM).tone(216.0).seed(1.0);
    let edge = metal([232.0, 236.0, 238.0], 253.0);
    let p = |r: f64, a: f64, y: f64| [foot[0] + cos(a) * r, foot[1] + y, foot[2] + sin(a) * r];
    let tri = |b: &mut Builder, [u, v, w]: [P3; 3], m: &Mat| b.quad_uv([u, v, w, w], m, [0.0, 0.0, 6.0, 6.0]);
    let below = |q: P3| [q[0], q[1] - 0.9, q[2]];
    // half the angle between two points, and the radius of the lantern in the middle
    let (s, r0) = (PI / n as f64, 0.24 * r);
    for i in 0..n {
        let a = rot + i as f64 * 2.0 * s;
        let (left, right) = (a - s, a + s);
        let (tip, top) = (p(r, a, h * 0.58), p(r0, a, h));
        for (valley, first) in [(left, true), (right, false)] {
            let (low, dip) = (p(r * 0.74, valley, h * 0.07), p(r0 * 0.96, valley, h * 0.74));
            let facets = if first { [[dip, top, tip], [dip, tip, low]] } else { [[top, dip, low], [top, low, tip]] };
            for [u, v, w] in facets {
                tri(b, [u, v, w], &tile);
                tri(b, [below(w), below(v), below(u)], &lining);
            }
            b.beam(tip, low, 0.9, &edge);
            b.beam(low, [low[0], foot[1] - 0.5, low[2]], 1.6, &edge);
        }
        b.beam(tip, top, 0.55, &edge);
        // a glass gable under the ridge
        let out = r * 0.7;
        let half = out * cos(s);
        let peak = p(half, a, lerp(h * 0.58, h, (r - half) / (r - r0)) - 1.2);
        let (sill, eave) = ([left, right].map(|a| p(out, a, 0.0)), [left, right].map(|a| p(out, a, h * 0.09)));
        b.quad_uv([sill[1], sill[0], eave[0], eave[1]], &glass, [0.0, 0.0, 5.0, 1.0]);
        b.quad_uv([eave[1], eave[0], peak, peak], &glass, [0.0, 1.0, 5.0, 6.0]);
        // one side of the lantern, and its share of the roof above
        let pane = |a: f64, y: f64| p(r0 * 0.9, a, h * y);
        b.quad_uv(
            [pane(right, 0.7), pane(left, 0.7), pane(left, 1.12), pane(right, 1.12)],
            &glass,
            [0.0, 0.0, 1.0, 3.0],
        );
        b.beam(pane(right, 0.7), pane(right, 1.12), 0.5, &edge);
        b.beam(pane(right, 1.12), pane(left, 1.12), 0.6, &edge);
        let (point, crest) = (p(r0 * 1.12, a, h * 1.16), p(0.0, 0.0, h * 1.36));
        tri(b, [crest, point, p(r0 * 0.96, left, h * 1.1)], &tile);
        tri(b, [crest, p(r0 * 0.96, right, h * 1.1), point], &tile);
    }
}

//! Windmills and wind turbines. Only what stands still is built here; sails and blades are listed in the city.

use crate::prelude::*;

/// A windmill at height y that looks along the angle `face`, s times the usual size.
pub fn windmill(city: &mut City, c: P2, y: f64, face: f64, s: f64) {
    step!("windmill");
    let brick = mat(layer::MASONRY, pal::BRICK[1]).seed(9.0).tone(244.0);
    let thatch = mat(layer::TILES, [104.0, 88.0, 66.0]).tone(226.0);
    let white = plain([242.0, 240.0, 232.0]).tone(253.0);
    let eight = |r: f64| ngon_turned(c, r * s, r * s, 8, face + PI / 8.0);
    let at = |h: f64| y + h * s;
    let round = |a: f64, r: f64, h: f64| [c[0] + cos(a) * r * s, at(h), c[1] + sin(a) * r * s];
    let ring = |l: &[P2]| l.iter().map(|[r, h]| [r * s, at(*h)]).collect::<Vec<_>>();

    let b = city.b.at(c[0], c[1]);
    b.prism(&eight(5.5), y - 1.0, at(6.4), &brick);
    // the stage from which the sails are set
    b.lathe(c, &ring(&[[4.8, 6.0], [8.2, 6.3], [8.2, 6.8], [4.8, 6.8]]), 16, &white);
    for i in 0..16 {
        let [a, next] = [i, i + 1].map(|i| i as f64 / 16.0 * TAU);
        b.beam(round(a, 8.0, 6.8), round(a, 8.0, 8.0), 0.16, &white);
        b.beam(round(a, 8.0, 8.0), round(next, 8.0, 8.0), 0.16, &white);
        if i % 2 == 1 {
            b.beam(round(a, 8.0, 6.3), round(a, 5.0, 3.2), 0.22, &white);
        }
    }
    b.loft(&eight(4.7), &eight(2.8), at(6.8), at(17.4), &thatch);
    for h in [9.6, 13.0] {
        for k in [0.0, 2.0, 4.0, 6.0] {
            let (a, r) = (face + k * PI / 4.0, lerp(4.7, 2.8, (h - 6.8) / 10.6) * s * 0.95);
            let u = [cos(a), sin(a)];
            b.cuboid([c[0] + u[0] * r, c[1] + u[1] * r], u, 0.4, 1.1 * s, at(h), at(h + 1.5), &white);
        }
    }
    let mut cap = ring(&[[3.1, 17.2], [3.5, 17.7], [3.4, 19.0], [2.6, 20.6], [1.1, 21.6]]);
    cap.push([0.05, at(21.9)]);
    b.lathe(c, &cap, 14, &thatch);
    // the shaft in front, and two poles behind to turn the cap by
    let u = [cos(face), sin(face)];
    let hub = [c[0] + u[0] * 5.0 * s, at(19.2), c[1] + u[1] * 5.0 * s];
    b.beam(up(c, at(19.0)), hub, 0.8 * s, &white);
    let tail = [c[0] - u[0] * 8.0 * s, at(7.6), c[1] - u[1] * 8.0 * s];
    for k in [-1.0, 1.0] {
        b.beam([c[0] - u[1] * k * 2.0 * s, at(18.4), c[1] + u[0] * k * 2.0 * s], tail, 0.3, &white);
    }
    city.top(eight(4.6), at(20.0));
    city.mills.push(Mill { p: hub, u, scale: s, v: 0.55 });
}
/// A modern wind turbine on level ground.
pub fn turbine(city: &mut City, c: P2, face: f64) {
    step!("turbine");
    const HUB: f64 = 92.0;
    let (white, u) = (metal([240.0, 242.0, 243.0], 254.0), [cos(face), sin(face)]);
    let ahead = |d: f64| [c[0] + u[0] * d, c[1] + u[1] * d];
    let mast = [[5.4, -2.0], [5.2, 0.8], [2.5, 0.9], [1.9, HUB * 0.5], [1.3, HUB]];
    let b = city.b.at(c[0], c[1]);
    b.lathe(c, &mast, 16, &white);
    b.cuboid(ahead(1.5), u, 9.0, 3.4, HUB - 1.6, HUB + 1.8, &white);
    city.turbines.push(Turbine { p: up(ahead(6.4), HUB), u });
}

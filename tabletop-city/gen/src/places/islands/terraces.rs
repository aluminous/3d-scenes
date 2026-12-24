//! A tower of planted terraces.

use crate::landmarks::Plot;
use crate::prelude::*;

/// A tower of round floors that swell, shrink and drift as they rise, with planting round every edge.
pub fn terraces(city: &mut City, _: &Ctx, plot: &Plot) {
    step!("L_.terraces");
    const FLOORS: usize = 34;
    const GREEN: Mat = plain([84.0, 122.0, 58.0]).tone(236.0);
    let glass = mat(layer::GLASS, [150.0, 190.0, 204.0]).seed(33.0).tone(248.0).round(1.0);
    let white = mat(layer::STONE, pal::WHITE[0]).tone(254.0);
    let r = fit_rect(plot.p);
    let size = r.w.min(r.d) * 0.4;
    let base = chamfer(&rect_poly(r.c, r.u, r.w * 0.94, r.d * 0.94), 0.2);
    let b = city.b.at(plot.c[0], plot.c[1]);
    b.shop_base(&base, &white, 7.0);
    b.roof_with(&base, 7.0, &white, &mat(layer::GRASS, tint::GRASS).tone(230.0), 1.0, 0.7);
    city.top(base, 7.0);
    planted(city, r.c, size, 7.0, &Ring { n: 9, out: 1.02, s: 0.5, turn: 0.37 });
    // middle, radius and height of a floor
    let floor = |i: usize| {
        let t = i as f64 / FLOORS as f64;
        let (a, q) = (0.9 + t * 5.2, size * (0.16 * sin(t * 3.1)));
        let wide = size * (0.8 - 0.34 * t + 0.13 * sin(t * 11.5 + 0.6));
        ([r.c[0] + cos(a) * q, r.c[1] + sin(a) * q], wide, 8.0 + i as f64 * 6.1)
    };
    for i in 0..FLOORS {
        let (c, w, y) = floor(i);
        let p = ngon_turned(c, w * 0.84, w * 0.84, 20, i as f64 * 0.13);
        city.b.walls(&p, y, y + 6.1, &glass);
        let edge = [
            [w * 0.8, y - 0.7],
            [w, y - 0.5],
            [w * 1.01, y + 0.9],
            [w * 0.97, y + 0.9],
            [w * 0.97, y + 0.1],
            [w * 0.8, y + 0.1],
        ];
        city.b.lathe(c, &edge, 32, &white);
        if i % 2 == 0 {
            for _ in 0..9 {
                let a = city.rng.next() * TAU;
                let (long, high) = (city.rng.range(2.0, 5.0), city.rng.range(1.2, 2.2));
                let at = [c[0] + cos(a) * w * 0.92, c[1] + sin(a) * w * 0.92];
                city.b.cuboid(at, [-sin(a), cos(a)], long, 1.6, y, y + high, &GREEN);
            }
        }
        if i % 5 == 2 {
            city.top(scale_poly(&p, 1.1), y + 6.0);
        }
    }
    let (c, w, y) = floor(FLOORS);
    let b = &mut city.b;
    b.lathe(c, &[[w, y - 0.5], [w, y + 1.4], [0.1, y + 1.5]], 32, &white);
    b.prism_top(&ngon(c, w * 0.5, w * 0.5, 20), y, y + 7.0, &glass, &white);
    b.beam(up(c, y + 7.0), up(c, y + 40.0), 1.0, &metal([236.0, 239.0, 241.0], 253.0));
    planted(city, c, w, y + 1.4, &Ring { n: 6, out: 0.74, s: 0.42, turn: 0.29 });
    city.top(ngon(c, w * 0.8, w * 0.8, 12), y + 6.0);
    city.beacons2.push(up(c, y + 40.0));
}
/// Small trees in a ring round a floor.
struct Ring {
    n: usize,
    /// where they stand, as a share of the floor's radius
    out: f64,
    /// their size
    s: f64,
    /// makes them differ from each other
    turn: f64,
}
fn planted(city: &mut City, c: P2, radius: f64, y: f64, ring: &Ring) {
    for i in 0..ring.n {
        let a = i as f64 / ring.n as f64 * TAU;
        city.trees.push(Tree {
            x: c[0] + cos(a) * radius * ring.out,
            z: c[1] + sin(a) * radius * ring.out,
            s: ring.s,
            kind: BROADLEAF,
            r: (i as f64 * ring.turn) % 1.0,
            y: Some(y),
            gone: false,
        });
    }
}

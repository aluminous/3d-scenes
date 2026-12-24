//! A tower of planted terraces.

use crate::landmarks::Plot;
use crate::prelude::*;

const WHITE: Mat = mat(layer::STONE, pal::WHITE[0]).tone(254.0);
const GLASS: Mat = mat(layer::GLASS, [150.0, 190.0, 204.0]).seed(33.0).tone(248.0).round(1.0);
const FLOORS: usize = 34;
/// From floor to floor.
const RISE: f64 = 6.1;

/// A round floor.
struct Floor {
    c: P2,
    r: f64,
    y: f64,
}

/// A tower of round floors that swell, shrink and drift as they rise, with planting round every edge.
pub fn terraces(city: &mut City, _: &Ctx, plot: &Plot) {
    step!("L_.terraces");
    let site = fit_rect(plot.p);
    let size = site.w.min(site.d) * 0.4;
    let base = chamfer(&rect_poly(site.c, site.u, site.w * 0.94, site.d * 0.94), 0.2);
    let b = city.b.at(plot.c[0], plot.c[1]);
    b.shop_base(&base, &WHITE, 7.0);
    b.roof_with(&base, 7.0, &WHITE, &mat(layer::GRASS, tint::GRASS).tone(230.0), 1.0, 0.7);
    city.top(base, 7.0);
    planted(city, &Floor { c: site.c, r: size, y: 7.0 }, &Ring { n: 9, out: 1.02, s: 0.5, turn: 0.37 });
    let floor = |i: usize| {
        let t = i as f64 / FLOORS as f64;
        let (a, off) = (0.9 + t * 5.2, size * (0.16 * sin(t * 3.1)));
        Floor {
            c: [site.c[0] + cos(a) * off, site.c[1] + sin(a) * off],
            r: size * (0.8 - 0.34 * t + 0.13 * sin(t * 11.5 + 0.6)),
            y: 8.0 + i as f64 * RISE,
        }
    };
    for i in 0..FLOORS {
        storey(city, i, &floor(i));
    }
    crown(city, &floor(FLOORS));
}
/// Glass behind a white edge; on every other floor shrubs grow along it.
fn storey(city: &mut City, i: usize, floor: &Floor) {
    const GREEN: Mat = plain([84.0, 122.0, 58.0]).tone(236.0);
    let &Floor { c, r, y } = floor;
    let wall = ngon_turned(c, r * 0.84, r * 0.84, 20, i as f64 * 0.13);
    let edge = [
        [r * 0.8, y - 0.7],
        [r, y - 0.5],
        [r * 1.01, y + 0.9],
        [r * 0.97, y + 0.9],
        [r * 0.97, y + 0.1],
        [r * 0.8, y + 0.1],
    ];
    city.b.walls(&wall, y, y + RISE, &GLASS);
    city.b.lathe(c, &edge, 32, &WHITE);
    if i.is_multiple_of(2) {
        for _ in 0..9 {
            let a = city.rng.next() * TAU;
            let (long, high) = (city.rng.range(2.0, 5.0), city.rng.range(1.2, 2.2));
            let at = [c[0] + cos(a) * r * 0.92, c[1] + sin(a) * r * 0.92];
            city.b.cuboid(at, [-sin(a), cos(a)], long, 1.6, y, y + high, &GREEN);
        }
    }
    if i % 5 == 2 {
        city.top(scale_poly(&wall, 1.1), y + 6.0);
    }
}
/// The roof with a small pavilion, a mast and six trees.
fn crown(city: &mut City, roof: &Floor) {
    let &Floor { c, r, y } = roof;
    let b = &mut city.b;
    b.lathe(c, &[[r, y - 0.5], [r, y + 1.4], [0.1, y + 1.5]], 32, &WHITE);
    b.prism_top(&ngon(c, r * 0.5, r * 0.5, 20), y, y + 7.0, &GLASS, &WHITE);
    b.beam(up(c, y + 7.0), up(c, y + 40.0), 1.0, &metal([236.0, 239.0, 241.0], 253.0));
    planted(city, &Floor { y: y + 1.4, ..*roof }, &Ring { n: 6, out: 0.74, s: 0.42, turn: 0.29 });
    city.top(ngon(c, r * 0.8, r * 0.8, 12), y + 6.0);
    city.beacons2.push(up(c, y + 40.0));
}

/// Small trees in a ring on a floor.
struct Ring {
    n: usize,
    /// where they stand, as a share of the floor's radius
    out: f64,
    /// their size
    s: f64,
    /// makes them differ from each other
    turn: f64,
}
fn planted(city: &mut City, floor: &Floor, ring: &Ring) {
    for i in 0..ring.n {
        let a = i as f64 / ring.n as f64 * TAU;
        city.trees.push(Tree {
            x: floor.c[0] + cos(a) * floor.r * ring.out,
            z: floor.c[1] + sin(a) * floor.r * ring.out,
            s: ring.s,
            kind: BROADLEAF,
            r: (i as f64 * ring.turn) % 1.0,
            y: Some(floor.y),
            gone: false,
        });
    }
}

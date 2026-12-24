//! How blocks and lots are filled with houses.

use crate::buildings::building;
use crate::prelude::*;

/// Fills a level block with houses: outline, centre, distance from the middle of the map.
pub fn fill_block(city: &mut City, cx: &Ctx, p: &[P2], c: P2, d: f64) {
    step!("fillBlock");
    let dens = cx.dens(c[0], c[1]);
    let front = cx.front(c[0], c[1]);
    let lod = if d < 1750.0 {
        0
    } else if d < 2800.0 {
        1
    } else {
        2
    };
    let inner = inset(p, if lod < 2 { 3.4 } else { 1.0 });
    if inner.len() < 3 {
        return;
    }
    let rng = &mut city.rng;
    let area = match lod {
        2 => 3400.0,
        1 => 1700.0,
        _ if dens > 0.55 => rng.range(1100.0, 2300.0),
        _ if dens > 0.28 => rng.range(620.0, 1300.0),
        _ => rng.range(420.0, 900.0),
    };
    let lots = subdivide(&inner, area, rng);
    let family = rng.int(0, 5);
    for lot in &lots {
        let c = centroid(lot);
        city.at(c);
        if d < 3400.0 && cx.blocked(lot, 2.0) {
            if lod == 0 {
                verge(city, cx, lot, c);
            }
        } else {
            fill_lot(city, cx, lot, c, lod, family, front);
        }
    }
}
/// Lawn and a few trees on a lot below the expressway or the railway.
fn verge(city: &mut City, cx: &Ctx, lot: &[P2], c: P2) {
    city.g.cap(&inset(lot, 0.6), 0.5, &city.mats.grass);
    let r = obb(lot);
    for _ in 0..city.rng.int(2, 5) {
        let x = c[0] + city.rng.range(-0.4, 0.4) * r.w;
        let z = c[1] + city.rng.range(-0.4, 0.4) * r.d;
        if inside_poly(lot, x, z) && cx.hway.dist(x, z) > 18.0 && cx.rail.dist(x, z) > 10.0 {
            let size = city.rng.range(0.7, 1.2);
            city.tree(x, z, size, BROADLEAF);
        }
    }
}
/// Fills one lot; `front` lowers houses near the shore. `_family` is a number that all lots of a block have in common;
/// nothing depends on it.
#[allow(clippy::too_many_arguments)]
pub fn fill_lot(city: &mut City, cx: &Ctx, lot: &[P2], c: P2, lod: u8, _family: i32, front: f64) {
    step!("fillLot");
    let rng = &mut city.rng;
    let dens = clamp(cx.dens(c[0], c[1]) + rng.range(-0.08, 0.08), 0.0, 1.0);
    let some = 26.0 * pow(rng.next(), 1.4);
    let town = 205.0 * pow(dens, 1.7) * rng.range(0.32, 1.15);
    let mut h = (13.0 + some + town) * front;
    if rng.chance(0.045) && dens > 0.12 {
        h *= rng.range(1.35, 1.8);
    }
    if lod == 0 && rng.chance(0.05) {
        green(city, lot);
    } else {
        building(city, lot, h.min(250.0), dens, lod);
    }
}
/// A lot that is left green.
fn green(city: &mut City, lot: &[P2]) {
    step!("pocketGreen");
    let q = inset(lot, 1.5);
    if q.len() < 3 {
        return;
    }
    city.g.cap(&q, 0.5, &city.mats.grass);
    let (r, c) = (obb(&q), centroid(&q));
    for _ in 0..round(poly_area(&q) / 90.0) as i32 {
        let x = c[0] + city.rng.range(-0.5, 0.5) * r.w;
        let z = c[1] + city.rng.range(-0.5, 0.5) * r.d;
        if inside_poly(&q, x, z) {
            let size = city.rng.range(0.7, 1.35);
            city.tree(x, z, size, BROADLEAF);
        }
    }
}

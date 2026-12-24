//! Houses, lots and blocks.

use super::*;
use crate::buildings::{building, fill_block, fill_lot, Detail};
use crate::prelude::*;

pub const CASES: &[Case] = &[("buildings", buildings), ("blocks", blocks)];

/// A direction without sines, whose last digits are not the same on both sides.
fn direction(r: &mut Rng) -> P2 {
    let x = r.range(-1.0, 1.0);
    unit([0.0; 2], [x, r.range(-1.0, 1.0)])
}
/// A lot of one of several shapes.
fn lot(r: &mut Rng, i: usize, c: P2) -> Vec<P2> {
    let (w, d) = (r.range(12.0, 90.0), r.range(10.0, 80.0));
    let p = rect_poly(c, direction(r), w, d);
    match i % 5 {
        0 | 1 => p,
        2 => chamfer(&p, r.range(0.05, 0.4)),
        3 => clip_half(&p, [c[0] + w * 0.2, c[1]], direction(r)),
        _ => clip_half(&chamfer(&p, 0.3), [c[0], c[1] + d * 0.1], direction(r)),
    }
}

const DETAILS: [Detail; 3] = [Detail::Full, Detail::Plain, Detail::Rough];

/// Many lots of all kinds, at all heights and levels of detail.
fn buildings(city: &mut City, _: &mut Ctx, _: &mut Dump) {
    let mut r = Rng::new(21.0);
    for i in 0..1500 {
        let c = [r.range(-1500.0, 1500.0), r.range(-1500.0, 1500.0)];
        let p = lot(&mut r, i, c);
        let top = r.pick(&[21.0, 42.0, 95.0, 95.0, 250.0]);
        let (h, dens) = (r.range(8.0, top), r.range(0.0, 1.0) * r.range(0.0, 1.0));
        let detail = r.pick(&[0, 0, 0, 0, 1, 2]);
        city.at(c);
        building(city, &p, h, dens, DETAILS[detail]);
    }
}
/// Blocks near and far, and single lots.
fn blocks(city: &mut City, cx: &mut Ctx, _: &mut Dump) {
    let mut r = Rng::new(22.0);
    for i in 0..60 {
        let c = [r.range(-1500.0, 1500.0), r.range(-1500.0, 1500.0)];
        let (w, d) = (r.range(60.0, 190.0), r.range(50.0, 100.0));
        let p = rect_poly(c, direction(&mut r), w, d);
        let d = r.pick(&[300.0, 900.0, 1500.0, 2000.0, 3000.0, 4000.0]);
        fill_block(city, cx, &p, c, d);
        let q = lot(&mut r, i, [c[0] + 200.0, c[1]]);
        fill_lot(city, cx, &q, centroid(&q), DETAILS[i % 3], r.range(0.3, 1.0));
    }
}

//! The kinds of houses and towers. Each builds one on its lot, height and materials included.

use super::roofs::*;
use super::{House, MIDDLE, TALL};
use crate::prelude::*;

/// Height of a ground floor with shops, and where walls begin.
const SHOPS: f64 = 5.6;
const FOOT: f64 = 0.4;
/// Seen from the middle of a lot: to the right and to the left.
const SIDES: [f64; 2] = [-1.0, 1.0];

/// Shops, the floors above them, and a flat roof.
fn block(b: &mut Builder, p: &[P2], h: f64, m: &Mat, roof: &Mat) {
    b.shop_base(p, m, SHOPS);
    b.walls(p, SHOPS, h, m);
    b.roof(p, h, m, roof);
}

/// A plain block, perhaps with a ledge or two.
pub fn slab(city: &mut City, o: &House) -> Option<f64> {
    step!("T.box", None);
    let (b, rng, h) = (&mut city.b, &mut city.rng, o.h);
    let p = inset(o.lot, rng.range(0.3, 1.6));
    if p.len() < 3 {
        return None;
    }
    let m = o.look.facade(rng, MIDDLE);
    b.shop_base(&p, &m, SHOPS);
    b.walls(&p, SHOPS, h, &m);
    if rng.chance(0.55) {
        b.ledge(&p, h - 1.0, 1.0, rng.range(0.6, 1.3), &m);
    }
    if h > 34.0 && rng.chance(0.5) {
        b.ledge(&p, SHOPS + (h - SHOPS) * rng.range(0.2, 0.35), 0.8, 0.6, &m);
    }
    b.roof(&p, h, &m, &o.roof);
    rooftop(city, o, &p, h, h > 60.0);
    Some(h)
}

/// Two volumes of different heights side by side.
pub fn notch(city: &mut City, o: &House) -> Option<f64> {
    step!("T.notch", None);
    let (rng, h) = (&mut city.rng, o.h);
    let p = inset(o.lot, 1.0);
    if p.len() < 3 {
        return None;
    }
    let (r, t) = (obb(&p), rng.range(-0.14, 0.14));
    let n = if r.w > r.d { r.u } else { [-r.u[1], r.u[0]] };
    let k = r.w.max(r.d);
    let at = [r.c[0] + n[0] * k * t, r.c[1] + n[1] * k * t];
    let m = o.look.facade(rng, MIDDLE);
    let m2 = if rng.chance(0.5) { m } else { o.look.facade(rng, if h > 80.0 { TALL } else { MIDDLE }) };
    let swap = rng.chance(0.5);
    let low = h * rng.range(0.55, 0.8);
    let heights = if swap { [h, low] } else { [low, h] };
    let half = House { area: o.area / 2.0, ..*o };
    let mut top: f64 = 0.0;
    for (n, h, m) in [(n, heights[0], m), ([-n[0], -n[1]], heights[1], m2)] {
        let q = tidy(&clip_half(&p, at, n), 0.4);
        if q.len() > 2 && poly_area(&q) > 50.0 {
            block(&mut city.b, &q, h, &m, &o.roof);
            rooftop(city, &half, &q, h, h > 70.0);
            top = top.max(h);
        }
    }
    (top > 0.0).then_some(top)
}

/// A tower that steps back as it rises. Stone ones may end in a crown.
pub fn setback(city: &mut City, o: &House) -> Option<f64> {
    step!("T.setback", None);
    let mut p = inset(o.lot, 0.8);
    if p.len() < 3 {
        return None;
    }
    let (rng, mut h) = (&mut city.rng, o.h);
    let stone = rng.chance(0.75);
    let m = if stone {
        let layers = &[layer::PIERS, layer::PIERS, layer::MASONRY, layer::BRICK];
        o.look.mat(rng, layers, &[pal::STONE, pal::STONE, pal::BRICK, pal::WHITE])
    } else {
        o.look.facade(rng, TALL)
    };
    let steps = if h > 110.0 {
        rng.int(3, 5)
    } else if h > 60.0 {
        rng.int(2, 4)
    } else {
        2
    };
    let (mut y, mut top) = (SHOPS, h * rng.range(0.28, 0.45));
    city.b.shop_base(&p, &m, SHOPS);
    for i in 1..steps {
        city.b.walls(&p, y, top, &m);
        if i == 1 && city.rng.chance(0.4) {
            edge_trees(city, &p, top);
        }
        let q = scale_poly(&p, city.rng.range(0.7, 0.84));
        y = top;
        if poly_area(&q).sqrt() < 9.0 {
            // too slim to go on: it ends here
            h = top;
            break;
        }
        city.b.roof_with(&p, top, &m, &o.roof, 1.1, 0.6);
        p = q;
        top = lerp(y, h, city.rng.range(0.4, 0.62));
    }
    city.b.walls(&p, y, h, &m);
    if stone && h > 90.0 && city.rng.chance(0.6) {
        crown(city, &p, h, &m);
    } else {
        city.b.ledge(&p, h - 1.2, 1.2, 0.7, &m);
        city.b.roof(&p, h, &m, &o.roof);
        rooftop(city, o, &p, h, true);
    }
    Some(h)
}
/// Six small trees along the edges of a roof.
fn edge_trees(city: &mut City, p: &[P2], y: f64) {
    let r = obb(p);
    for i in 0..6 {
        let t = city.rng.range(0.2, 0.8);
        let q = mix2(mix2(p[i % p.len()], p[(i + 1) % p.len()], t), r.c, 0.09);
        city.tree_at(q[0], q[1], 0.32, BROADLEAF, y);
    }
}

/// A slimmer block or tower on a broad base.
pub fn podium(city: &mut City, o: &House) -> Option<f64> {
    step!("T.podium", None);
    let p = inset(o.lot, 0.6);
    if p.len() < 3 {
        return None;
    }
    let (b, rng, h) = (&mut city.b, &mut city.rng, o.h);
    let base = o.look.facade(rng, MIDDLE);
    let m = o.look.facade(rng, if h > 70.0 { TALL } else { MIDDLE });
    let y = rng.range(11.0, 22.0);
    let roof = if rng.chance(0.35) { city.mats.grass } else { o.roof };
    block(b, &p, y, &base, &roof);
    let mut q = if o.fill > 0.6 {
        let (w, d) = (o.r.w * rng.range(0.6, 0.86), o.r.d * rng.range(0.62, 0.88));
        o.rect(w, d)
    } else {
        scale_poly(&p, 0.72)
    };
    if rng.chance(0.3) {
        q = chamfer(&q, 0.16);
    }
    b.walls(&q, y, h, &m);
    if rng.chance(0.4) {
        b.ledge(&q, h - 1.0, 1.0, 0.8, &m);
    }
    b.roof_with(&q, h, &m, &o.roof, rng.range(1.2, 4.0), 0.7);
    rooftop(city, o, &q, h, true);
    Some(h)
}

/// A glass tower over a set-back lobby, with a band of louvres halfway up.
pub fn glass(city: &mut City, o: &House) -> Option<f64> {
    step!("T.glass", None);
    let (b, rng, h) = (&mut city.b, &mut city.rng, o.h);
    let layers = &[layer::GLASS, layer::GLASS, layer::GLASSDARK];
    let m = o.look.mat(rng, layers, &[pal::GLASS, pal::GLASS, pal::BRONZE]);
    let mut p = o.rect(o.r.w * 0.92, o.r.d * 0.92);
    if rng.chance(0.5) {
        p = chamfer(&p, rng.range(0.1, 0.24));
    }
    let (lobby, band) = (9.0, h * rng.range(0.45, 0.6));
    let above = band + 3.6;
    b.walls(&scale_poly(&p, 0.94), FOOT, lobby, &m.layer(layer::SHOP));
    b.under(&p, lobby, &m);
    b.walls(&p, lobby, band, &m);
    b.walls(&scale_poly(&p, 0.97), band, above, &m.layer(layer::LOUVER));
    b.cap(&p, band, &m);
    b.under(&p, above, &m);
    b.walls(&p, above, h, &m);
    b.roof_with(&p, h, &m, &o.roof, rng.range(2.0, 7.0), 0.5);
    rooftop(city, o, &p, h, true);
    Some(h)
}

/// A round tower.
pub fn cylinder(city: &mut City, o: &House) -> Option<f64> {
    step!("T.round", None);
    let (b, rng, h) = (&mut city.b, &mut city.rng, o.h);
    let k = rng.range(0.44, 0.48);
    let ribbons = rng.chance(0.5);
    let (layer, palette) = if ribbons { (layer::RIBBON, pal::WHITE) } else { (layer::GLASS, pal::GLASS) };
    let m = o.look.mat(rng, &[layer], &[palette]).round(1.0);
    let (rx, rz) = (o.r.w.min(o.r.d * 1.5), o.r.d.min(o.r.w));
    let ring = |s: f64| -> Vec<P2> {
        let axes = o.axes();
        ngon([0.0; 2], rx * k * s, rz * k * s, 28).iter().map(|q| axes.at(q[0], q[1])).collect()
    };
    let (p, lobby) = (ring(1.0), 6.0);
    b.walls(&ring(0.93), FOOT, lobby, &m.layer(layer::SHOP));
    b.under(&p, lobby, &m);
    b.walls(&p, lobby, h, &m);
    let mut y = 14.0;
    while ribbons && y < h {
        b.ledge(&p, y, 0.5, 0.7, &m);
        y += FLOOR[layer::RIBBON as usize] * 2.0;
    }
    b.roof_with(&p, h, &m, &o.roof, 1.6, 0.7);
    let (q, top) = (ring(0.62), h + 7.0);
    b.walls(&q, h, top, &m);
    b.roof(&q, top, &m, &o.roof);
    if h > 80.0 {
        let tip = up(o.r.c, h + 26.0);
        b.beam(up(o.r.c, top), tip, 0.7, &metal([220.0; 3], 240.0));
        city.mast_light(tip);
    }
    Some(h)
}

/// A glass tower with ribs that lean inwards.
pub fn taper(city: &mut City, o: &House) -> Option<f64> {
    step!("T.taper", None);
    let (b, rng, h) = (&mut city.b, &mut city.rng, o.h);
    let m = o.look.mat(rng, &[layer::GLASS], &[pal::GLASS, pal::BRONZE]);
    let p = chamfer(&o.rect(o.r.w * 0.94, o.r.d * 0.94), 0.12);
    let q = scale_poly(&p, rng.range(0.5, 0.7));
    b.loft(&p, &q, FOOT, h, &m);
    b.roof_with(&q, h, &m, &o.roof, 3.0, 0.7);
    rooftop(city, o, &q, h, true);
    let ribs = o.look.mat(&mut city.rng, &[layer::STONE], &[pal::WHITE]).tone(250.0);
    for (foot, top) in p.iter().zip(&q) {
        city.b.beam(up(*foot, FOOT), up(*top, h + 3.0), 0.9, &ribs);
    }
    Some(h)
}

/// Flats: a long block with balconies on both sides, and trees if there is room for them.
pub fn balcony(city: &mut City, o: &House) -> Option<f64> {
    step!("T.balcony", None);
    let (b, rng, r, h) = (&mut city.b, &mut city.rng, o.r, o.h);
    let (w, d, shops, axes) = (r.w * 0.93, (r.d * 0.9).min(24.0), 5.2, o.axes());
    let m = o.look.mat(rng, &[layer::BALCONY], &[pal::STUCCO, pal::WHITE, pal::CONCRETE]);
    let p = o.rect(w, d - 3.0);
    b.shop_base(&p, &m, shops);
    b.walls(&p, shops, h, &m);
    let floors = round((h - shops) / FLOOR[layer::BALCONY as usize]);
    let storey = (h - shops) / floors;
    let floor = m.layer(layer::STONE).tone(250.0);
    let colour = rng.pick(&[[210.0, 210.0, 206.0], [150.0, 170.0, 176.0], [90.0, 96.0, 100.0]]);
    let rail = plain(jitter(rng, colour, 14.0)).tone(242.0);
    // one long balcony for each floor, or one for each bay: where they are, and how long
    let spots: Vec<(f64, f64)> = if rng.chance(0.5) {
        vec![(0.0, w * 0.98)]
    } else {
        let bays = round(w / 11.0).max(2.0);
        (0..bays as i32).map(|i| (((i as f64 + 0.5) / bays - 0.5) * w, w / bays * 0.62)).collect()
    };
    for i in 1..floors as i32 {
        let y = shops + i as f64 * storey;
        for s in SIDES {
            let side = axes.at(0.0, s * (d / 2.0 - 0.7));
            for &(a, len) in &spots {
                let c = [side[0] + r.u[0] * a, side[1] + r.u[1] * a];
                b.cuboid(c, r.u, len, 1.7, y - 0.25, y, &floor);
                let edge = [c[0] + axes.v[0] * s * 0.8, c[1] + axes.v[1] * s * 0.8];
                b.cuboid(edge, r.u, len, 0.14, y, y + 1.1, &rail);
            }
        }
    }
    b.roof(&p, h, &m, &o.roof);
    rooftop(city, o, &p, h, false);
    if r.d > d + 8.0 {
        let far = ((r.d - d) / 2.0).max(2.6);
        for s in [SIDES; 5].concat() {
            let rng = &mut city.rng;
            let (a, k) = (rng.range(-0.45, 0.45) * w, d / 2.0 + rng.range(2.5, far));
            let (q, size) = (axes.at(a, s * k), rng.range(0.6, 1.0));
            city.tree(q[0], q[1], size, BROADLEAF);
        }
    }
    Some(h)
}

/// A block that steps down to one side, with planted terraces.
pub fn terrace(city: &mut City, o: &House) -> Option<f64> {
    step!("T.terrace", None);
    let (rng, r) = (&mut city.rng, o.r);
    let steps = rng.int(3, 5);
    let layers = &[layer::RIBBON, layer::GRID, layer::BALCONY];
    let m = o.look.mat(rng, layers, &[pal::WHITE, pal::CONCRETE, pal::STUCCO]);
    let s = if rng.chance(0.5) { 1.0 } else { -1.0 };
    let green = mat(layer::GRASS, tint::GRASS).tone(232.0);
    let (full, n) = (r.w * 0.96, steps as f64);
    let mut y = FOOT;
    for i in 0..steps {
        let (k, last) = (i as f64, i == steps - 1);
        let w = full * (1.0 - k / n * 0.72);
        let c = [r.c[0] + r.u[0] * s * (full - w) / 2.0, r.c[1] + r.u[1] * s * (full - w) / 2.0];
        let p = rect_poly(c, r.u, w, r.d * 0.94);
        let top = o.h * (k + 1.0) / n;
        city.b.walls(&p, y, top, &m);
        let roof = if !last && city.rng.chance(0.7) { green } else { o.roof };
        // the middle of the strip that the next storeys leave free
        let a = full * (0.5 - (k + 0.5) / n * 0.72);
        let free = if last { p.clone() } else { rect_poly(o.axes().at(-s * a, 0.0), r.u, full * 0.72 / n, r.d * 0.94) };
        city.b.roof_with(&free, top, &m, &roof, 1.0, 0.6);
        if last {
            rooftop(city, o, &p, top, false);
        } else {
            for _ in 0..3 {
                let b = city.rng.range(-0.38, 0.38) * r.d;
                let q = o.axes().at(-s * a, b);
                city.tree_at(q[0], q[1], 0.35, BROADLEAF, top);
            }
        }
        y = top;
    }
    Some(o.h)
}

/// Four wings round a garden.
pub fn court(city: &mut City, o: &House) -> Option<f64> {
    step!("T.court", None);
    let (b, rng, r) = (&mut city.b, &mut city.rng, o.r);
    let layers = &[layer::STUCCO, layer::MASONRY, layer::ARCH, layer::BRICK];
    let m = o.look.mat(rng, layers, &[pal::STUCCO, pal::STONE, pal::BRICK]);
    let (t, h) = (clamp(o.thin * 0.26, 8.0, 13.0), clamp(o.h, 15.0, 30.0));
    let p = o.rect(r.w * 0.97, r.d * 0.97);
    let q = o.rect(r.w * 0.97 - 2.0 * t, r.d * 0.97 - 2.0 * t);
    b.shop_base(&p, &m, SHOPS);
    b.walls(&p, SHOPS, h, &m);
    b.walls_in(&q, FOOT, h, &m);
    b.ledge(&p, h - 0.6, 0.6, 0.8, &m);
    let mut top = h;
    if rng.chance(0.72) {
        let tiles = o.look.pitched(rng, 0.7);
        let ridge = o.rect(r.w * 0.97 - t, r.d * 0.97 - t);
        top = h + t * 0.36;
        let eaves = grow(&p, 0.7);
        for i in 0..4 {
            let j = (i + 1) % 4;
            let uv = [0.0, 0.0, dist2(p[j], p[i]) / 4.0, t / 8.0];
            b.quad_uv([up(eaves[j], h), up(eaves[i], h), up(ridge[i], top), up(ridge[j], top)], &tiles, uv);
            b.quad_uv([up(q[i], h), up(q[j], h), up(ridge[j], top), up(ridge[i], top)], &tiles, uv);
        }
        chimneys(b, rng, &ridge, top, &m, 5);
    } else {
        // a little lower than the stone edge, which reaches over it
        b.ring(&p, &q, h - 0.02, &o.roof);
    }
    city.g.cap(&q, 0.5, &city.mats.grass);
    let trees = clamp(round(poly_area(&q) / 70.0), 1.0, 9.0);
    for _ in 0..trees as i32 {
        let rng = &mut city.rng;
        let (a, b) = (rng.range(-0.4, 0.4) * (r.w - 2.0 * t), rng.range(-0.4, 0.4) * (r.d - 2.0 * t));
        let (c, size) = (o.axes().at(a, b), rng.range(0.55, 1.0));
        city.tree(c[0], c[1], size, BROADLEAF);
    }
    Some(top)
}

/// An old block of flats under a steep roof with dormers.
pub fn mansard(city: &mut City, o: &House) -> Option<f64> {
    step!("T.mansard", None);
    let (b, rng, r) = (&mut city.b, &mut city.rng, o.r);
    let m = o.look.mat(rng, &[layer::STUCCO, layer::ARCH, layer::MASONRY], &[pal::STUCCO, pal::STONE]);
    let h = clamp(o.h, 12.0, 34.0);
    let p = o.rect(r.w * 0.96, r.d * 0.96);
    b.shop_base(&p, &m, SHOPS);
    b.walls(&p, SHOPS, h, &m);
    b.ledge(&p, h - 0.7, 0.7, 0.9, &m);
    let tiles = o.look.pitched(rng, 0.5);
    let k = (o.thin * 0.3).min(5.0);
    let q = o.rect(r.w * 0.96 - k, r.d * 0.96 - k);
    let rise = rng.range(3.4, 5.4);
    b.loft(&p, &q, h, h + rise, &tiles);
    let top = hip(b, &q, &r, h + rise, &tiles);
    chimneys(b, rng, &q, h + rise - 1.0, &m, 4);
    let (side, stone) = (r.d * 0.48 - k * 0.32, m.layer(layer::STONE));
    let mut a = -r.w / 2.0 + 4.0;
    while a < r.w / 2.0 - 3.0 {
        for s in SIDES {
            b.cuboid_top(o.axes().at(a, s * side), r.u, 2.0, k * 0.55, h, h + rise * 0.72, &stone, &tiles);
        }
        a += 6.0;
    }
    Some(top)
}

/// Row houses, in two rows with trees between them if the lot is deep.
pub fn row(city: &mut City, o: &House) -> Option<f64> {
    step!("T.row", None);
    let r = o.r;
    let n = round(r.w / city.rng.range(7.5, 10.0)).max(1.0);
    let (w, d) = (r.w / n, (r.d * 0.9).min(15.0));
    let two = r.d > 32.0;
    let mut top: f64 = 0.0;
    for s in if two { &SIDES[..] } else { &[0.0] } {
        for i in 0..n as i32 {
            let c = o.axes().at((i as f64 + 0.5) * w - r.w / 2.0, s * (r.d * 0.49 - d / 2.0));
            top = top.max(row_house(city, o, c, w, d));
        }
    }
    if two {
        // how far the trees may stand from the middle line between the rows
        let free = (r.d * 0.98 - 2.0 * d - 4.0).max(0.0);
        for _ in 0..n as i32 {
            let rng = &mut city.rng;
            let (a, b) = (rng.range(-0.45, 0.45) * r.w, rng.range(-0.45, 0.45) * free);
            let (q, size) = (o.axes().at(a, b), rng.range(0.5, 0.9));
            city.tree(q[0], q[1], size, BROADLEAF);
        }
    }
    Some(top)
}
/// One house of a row, with its middle at c. Gives the height of its roof.
fn row_house(city: &mut City, o: &House, c: P2, w: f64, d: f64) -> f64 {
    let (b, rng, axes) = (&mut city.b, &mut city.rng, Axes::new(c, o.r.u));
    let (u, v) = (axes.u, axes.v);
    let h = clamp(o.h, 8.0, 16.0) * rng.range(0.85, 1.2);
    let wall = rng.pick(&[layer::STUCCO, layer::BRICK, layer::STUCCO]);
    let palette = if rng.chance(0.6) { pal::STUCCO } else { pal::BRICK };
    let m = o.look.mat(rng, &[wall], &[palette]).seed(rng.int(0, 255) as f64);
    let p = rect_poly(c, u, w * 0.985, d);
    b.walls(&p, FOOT, h, &m);
    let tiles = o.look.pitched(rng, 0.8);
    let top = if rng.chance(0.75) {
        let ridge = if rng.chance(0.55) { u } else { v };
        b.gable(c, ridge, w, d, u, h, &m, &tiles)
    } else {
        b.roof_with(&p, h, &m, &o.roof, 0.9, 0.5);
        h
    };
    if rng.chance(0.6) {
        let q = [c[0] + v[0] * d * 0.22 + u[0] * w * 0.3, c[1] + v[1] * d * 0.22 + u[1] * w * 0.3];
        b.cuboid(q, u, 1.2, 1.0, h, h + 4.4, &m.layer(layer::STONE));
    }
    top
}

/// Works under a saw-tooth roof with glazed steps.
pub fn shed(city: &mut City, o: &House) -> Option<f64> {
    step!("T.shed", None);
    let (b, rng, axes) = (&mut city.b, &mut city.rng, o.axes());
    let m = o.look.mat(rng, &[layer::LOUVER, layer::BRICK], &[pal::CONCRETE, pal::BRICK]);
    let (w, d, h) = (o.r.w * 0.94, o.r.d * 0.92, rng.range(8.0, 12.0));
    b.walls(&o.rect(w, d), FOOT, h, &m);
    let metal = o.look.mat(rng, &[layer::SEAM], &[pal::COPPER]);
    let (window, end) = (m.layer(layer::GLASS).tint(pal::GLASS[0]), m.layer(layer::STONE));
    let teeth = round(w / 10.0).max(2.0);
    let (top, side) = (h + 3.4, d / 2.0);
    for i in 0..teeth as i32 {
        let x0 = -w / 2.0 + i as f64 * w / teeth;
        let x1 = x0 + w / teeth;
        let at = |a: f64, b: f64, y: f64| axes.up(a, b, y);
        let slope = [at(x0, -side, h), at(x0, side, h), at(x1, side, top), at(x1, -side, top)];
        b.quad_uv(slope, &metal, [0.0, 0.0, d / 4.0, 2.5]);
        let step = [at(x1, -side, h), at(x1, -side, top), at(x1, side, top), at(x1, side, h)];
        b.quad_uv(step, &window, [0.0, 0.0, 4.0, 1.0]);
        for s in SIDES {
            let mut t = [at(x0, s * side, h), at(x1, s * side, h), at(x1, s * side, top)];
            if s < 0.0 {
                t.reverse();
            }
            b.quad_n([t[0], t[1], t[2], t[2]], &end, UNIT_UV, [axes.v[0] * s, 0.0, axes.v[1] * s]);
        }
    }
    Some(top)
}

/// A concrete frame under construction, with its crane.
pub fn unfinished(city: &mut City, o: &House) -> Option<f64> {
    step!("T.crane", None);
    let (b, rng, r, axes) = (&mut city.b, &mut city.rng, o.r, o.axes());
    let (w, d, storey) = (r.w * 0.8, r.d * 0.8, 4.6);
    let concrete = o.look.mat(rng, &[layer::STONE], &[pal::CONCRETE]).tone(246.0);
    let floors = (o.h / storey).floor();
    let top = floors * storey;
    b.cuboid(r.c, r.u, r.w * 0.22, r.d * 0.3, FOOT, top + 7.0, &concrete);
    let p = o.rect(w, d);
    for i in 1..=floors as i32 {
        let y = i as f64 * storey;
        b.prism(&p, y - 0.45, y, &concrete);
        b.under(&p, y - 0.45, &concrete);
    }
    // columns along the edges
    let (nx, nz) = (round(w / 9.0).max(2.0), round(d / 9.0).max(2.0));
    for i in 0..=nx as i32 {
        for j in 0..=nz as i32 {
            let (i, j) = (i as f64, j as f64);
            if i == 0.0 || j == 0.0 || i == nx || j == nz {
                let q = axes.at((i / nx - 0.5) * r.w * 0.77, (j / nz - 0.5) * r.d * 0.77);
                b.cuboid(q, r.u, 0.8, 0.8, FOOT, top + 3.4, &concrete);
            }
        }
    }
    let foot = axes.at(-r.w * 0.46, r.d * 0.1);
    tower_crane(b, foot, top + 26.0, rng.next() * TAU);
    Some(top + 3.4)
}
/// A tower crane of height h whose jib points in direction a.
fn tower_crane(b: &mut Builder, c: P2, h: f64, a: f64) {
    step!("towerCrane");
    let (yellow, red) =
        (plain([232.0, 176.0, 44.0]).tone(236.0), plain([190.0, 60.0, 40.0]).flag(flag::RED).tone(236.0));
    let axes = Axes::new(c, [cos(a), sin(a)]);
    let at = |a: f64, y: f64, b: f64| axes.up(a, b, y);
    // the mast
    let w = 0.9;
    for i in [-w, w] {
        for j in [-w, w] {
            b.beam(at(i, FOOT, j), at(i, h, j), 0.28, &yellow);
        }
    }
    let mut y = 0.0;
    while y < h {
        let next = h.min(y + 3.6);
        for s in [-w, w] {
            b.beam(at(-w, y, s), at(w, next, s), 0.16, &yellow);
            b.beam(at(s, y, -w), at(s, next, w), 0.16, &yellow);
        }
        y += 3.6;
    }
    // the jib: two rails below and one above, with bracing between them
    let (reach, rail) = (44.0, 0.7);
    b.beam(at(-14.0, h, -rail), at(reach, h, -rail), 0.3, &yellow);
    b.beam(at(-14.0, h, rail), at(reach, h, rail), 0.3, &yellow);
    b.beam(at(0.0, h + 1.8, 0.0), at(reach, h + 1.6, 0.0), 0.26, &yellow);
    let mut x = 0.0;
    while x < reach {
        let middle = at(x + 1.3, h + 1.7, 0.0);
        b.beam(at(x, h, -rail), middle, 0.14, &yellow);
        b.beam(middle, at(x + 2.6, h, rail), 0.14, &yellow);
        x += 2.6;
    }
    // the peak and its ties
    let peak = at(0.0, h + 7.0, 0.0);
    b.beam(at(0.0, h, 0.0), peak, 0.7, &yellow);
    b.beam(peak, at(reach * 0.7, h + 1.7, 0.0), 0.12, &yellow);
    b.beam(peak, at(-13.0, h, 0.0), 0.12, &yellow);
    // counterweight, cab and rope
    b.cuboid(axes.at(-12.0, 0.0), axes.u, 3.6, 2.0, h - 2.6, h, &plain([140.0; 3]));
    b.cuboid(axes.at(1.8, 0.0), axes.u, 2.0, 1.6, h - 2.4, h, &red);
    b.beam(at(reach * 0.6, h, 0.0), at(reach * 0.6, h - 16.0, 0.0), 0.08, &yellow);
}

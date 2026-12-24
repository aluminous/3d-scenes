//! What stands on roofs, and roofs that are not flat.

use super::House;
use crate::prelude::*;

/// A louvred plant room, for houses further out.
pub fn plant_room(b: &mut Builder, rng: &mut Rng, p: &[P2], y: f64, m: &Mat, roof: &Mat) {
    step!("box");
    let r = fit_rect(p);
    if r.w.min(r.d) <= 9.0 {
        return;
    }
    let (along, across) = (rng.range(-0.15, 0.15) * r.w, rng.range(-0.15, 0.15) * r.d);
    let c = Axes::new(r.c, r.u).at(along, across);
    let (w, d) = (r.w * rng.range(0.25, 0.45), r.d * rng.range(0.3, 0.5));
    let top = y + rng.range(2.5, 5.0);
    b.cuboid_top(c, r.u, w, d, y, top, &m.layer(layer::LOUVER).tint(roof.tint), roof);
}

/// A flat roof and the lift house on it.
struct Deck {
    r: Rect,
    y: f64,
    /// the lift house: where it stands along the roof, as a share of its length, and how wide it is
    side: f64,
    wide: f64,
}
impl Deck {
    /// A spot on the roof, by shares of its length and its depth.
    fn at(&self, a: f64, b: f64) -> P2 {
        let Rect { c, u, w, d } = self.r;
        [c[0] + u[0] * a * w - u[1] * b * d, c[1] + u[1] * a * w + u[0] * b * d]
    }
    /// Whether the lift house leaves `m` metres free on either side of a spot.
    fn clear(&self, a: f64, m: f64) -> bool {
        (a - self.side).abs() * self.r.w >= self.wide / 2.0 + m
    }
    /// 1 or -1: the side with more room.
    fn free(&self) -> f64 {
        if self.side > 0.0 {
            -1.0
        } else {
            1.0
        }
    }
}

/// Plant rooms, tanks, solar panels, gardens and helipads on a flat roof.
pub fn rooftop(city: &mut City, o: &House, p: &[P2], y: f64, tall: bool) {
    step!("rooftop");
    city.roof_lights(p, y);
    let q = inset(p, 1.5);
    let r = fit_rect(if q.len() > 2 { &q } else { p });
    if r.w < 6.0 || r.d < 6.0 {
        return;
    }
    let rng = &mut city.rng;
    let plant = o.look.mat(rng, &[layer::LOUVER], &[pal::CONCRETE]);
    let core = o.look.mat(rng, &[layer::STONE], &[pal::CONCRETE]);
    let style = rng.next();
    if tall && r.w > 17.0 && r.d > 17.0 && style < 0.16 {
        return helipad(&mut city.b, r.c, y, &core);
    }
    let b = &mut city.b;
    let wide = clamp(r.w * rng.range(0.2, 0.38), 4.0, 14.0);
    let deep = clamp(r.d * rng.range(0.25, 0.42), 4.0, 11.0);
    let deck = Deck { r, y, side: rng.range(-0.22, 0.22), wide };
    let top = y + rng.range(3.0, 5.5);
    b.cuboid_top(deck.at(deck.side, 0.0), r.u, wide, deep, y, top, &core, &o.roof);
    if rng.chance(0.5) {
        let h = rng.range(1.2, 3.0);
        b.cuboid_top(deck.at(deck.side, 0.05), r.u, wide * 0.5, deep * 0.55, top, top + h, &plant, &o.roof);
    }
    let most = (1.0 + (o.area / 260.0).floor()).min(7.0);
    let n = rng.int(1, most as i32);
    if style < 0.5 {
        cooling(b, rng, &deck, n, &plant);
    } else if style < 0.64 && !tall {
        tank(b, rng, &deck);
    } else if style < 0.78 {
        solar(b, &deck);
    } else if style < 0.9 {
        garden(city, &deck, &core);
    }
    if tall && city.rng.chance(0.4) {
        let c = deck.at(deck.side, 0.0);
        let h = city.rng.range(8.0, 22.0);
        city.b.beam(up(c, top), up(c, top + h), 0.5, &metal([210.0; 3], 248.0));
    }
}
const GALVANISED: Mat = metal([178.0, 182.0, 184.0], 244.0);

/// A round pad with its marking.
fn helipad(b: &mut Builder, c: P2, y: f64, core: &Mat) {
    b.prism(&ngon(c, 8.6, 8.6, 20), y, y + 2.0, core);
    let m = mat(layer::ASPHALT, tint::ASPHALT).kind(kind::HELIPAD).tone(236.0);
    let b = b.buf();
    let i0 = b.n();
    let pad = ngon(c, 8.0, 8.0, 20);
    for q in &pad {
        b.v(up(*q, y + 2.1), [0.0, 1.0, 0.0], [q[0] - c[0], q[1] - c[1]], &m);
    }
    b.fan(i0, pad.len());
}
/// Up to n cooling units, where they do not stand in the way of the lift house.
fn cooling(b: &mut Builder, rng: &mut Rng, deck: &Deck, n: i32, plant: &Mat) {
    for _ in 0..n {
        let (s, t) = (rng.range(-0.42, 0.42), rng.range(-0.4, 0.4));
        if deck.clear(s, 2.2) {
            let (w, d, h) = (rng.range(2.0, 4.0), rng.range(1.6, 3.0), rng.range(1.2, 2.2));
            b.cuboid_top(deck.at(s, t), deck.r.u, w, d, deck.y, deck.y + h, plant, &GALVANISED);
        }
    }
}
/// A wooden water tank on four legs.
fn tank(b: &mut Builder, rng: &mut Rng, deck: &Deck) {
    let (c, y) = (deck.at(deck.free() * 0.3, rng.range(-0.25, 0.25)), deck.y);
    let r = rng.range(1.8, 2.5);
    for [i, j] in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
        let q = [c[0] + i * r * 0.6, c[1] + j * r * 0.6];
        b.beam(up(q, y), up(q, y + 3.0), 0.3, &GALVANISED);
    }
    let shape = [[0.1, y + 2.8], [r, y + 2.8], [r, y + 6.4], [r * 1.08, y + 6.4], [0.05, y + 8.0]];
    b.lathe(c, &shape, 12, &plain([142.0, 104.0, 74.0]).tone(236.0));
}
/// Three by three tilted solar panels.
fn solar(b: &mut Builder, deck: &Deck) {
    let (r, y) = (deck.r, deck.y);
    let m = plain([34.0, 48.0, 84.0]).kind(kind::SOLAR).tone(214.0);
    for i in 0..3 {
        let s = deck.free() * (0.12 + i as f64 * 0.13);
        if !deck.clear(s, r.w * 0.06) {
            continue;
        }
        for t in [-0.27, 0.0, 0.27] {
            let q = rect_poly(deck.at(s, t), r.u, r.w * 0.1, r.d * 0.22);
            let (low, high) = (y + 0.5, y + 1.6);
            b.quad_uv([up(q[3], low), up(q[2], low), up(q[1], high), up(q[0], high)], &m, [0.0, 0.0, 4.0, 3.0]);
        }
    }
}
/// A raised bed with small trees.
fn garden(city: &mut City, deck: &Deck, core: &Mat) {
    let (r, y, s) = (deck.r, deck.y, deck.free() * 0.24);
    let green = mat(layer::GRASS, tint::GRASS).tone(230.0);
    city.b.cuboid_top(deck.at(s, 0.0), r.u, r.w * 0.36, r.d * 0.8, y, y + 0.7, core, &green);
    for _ in 0..5 {
        let (a, b) = (s + city.rng.range(-0.15, 0.15), city.rng.range(-0.34, 0.34));
        let (q, size) = (deck.at(a, b), city.rng.range(0.28, 0.45));
        city.tree_at(q[0], q[1], size, BROADLEAF, y + 0.6);
    }
}

/// n chimneys at random spots along the edges of p.
pub fn chimneys(b: &mut Builder, rng: &mut Rng, p: &[P2], y: f64, m: &Mat, n: usize) {
    step!("chimneys");
    for _ in 0..n {
        let k = rng.int(0, p.len() as i32 - 1) as usize;
        let (s, e, t) = (p[k], p[(k + 1) % p.len()], rng.range(0.1, 0.9));
        b.cuboid(mix2(s, e, t), unit(s, e), 1.8, 1.0, y - 1.5, y + 2.2, &m.layer(layer::STONE));
    }
}
/// The low hipped roof that closes a rectangle q round the middle of r. Gives the height of its ridge.
pub fn hip(b: &mut Builder, q: &[P2], r: &Rect, y: f64, m: &Mat) -> f64 {
    step!("hip", y);
    let (w, d) = (dist2(q[1], q[0]), dist2(q[2], q[1]));
    let mut e: Vec<P3> = q.iter().map(|q| up(*q, y)).collect();
    let mut u = r.u;
    if w < d {
        e.rotate_left(1);
        u = [-r.u[1], r.u[0]];
    }
    // the ends of the ridge
    let (s, top) = ((w - d).abs() / 2.0, y + w.min(d) * 0.16);
    let k = [[r.c[0] - u[0] * s, top, r.c[1] - u[1] * s], [r.c[0] + u[0] * s, top, r.c[1] + u[1] * s]];
    let (long, short) = (w.max(d) / 4.0, w.min(d) / 8.0);
    b.quad_uv([e[1], e[0], k[0], k[1]], m, [0.0, 0.0, long, short]);
    b.quad_uv([e[3], e[2], k[1], k[0]], m, [0.0, 0.0, long, short]);
    b.quad_uv([e[2], e[1], k[1], k[1]], m, [0.0, 0.0, short * 2.0, short]);
    b.quad_uv([e[0], e[3], k[0], k[0]], m, [0.0, 0.0, short * 2.0, short]);
    top
}
/// Three steps, a steep metal roof and a needle on top of a stone tower.
pub fn crown(city: &mut City, p: &[P2], h: f64, m: &Mat) {
    step!("crown");
    let (b, rng) = (&mut city.b, &mut city.rng);
    let stone = m.layer(layer::STONE);
    b.ledge(p, h - 1.0, 1.0, 0.8, m);
    b.cap(p, h, &stone);
    let (mut y, mut q) = (h, p.to_vec());
    for _ in 0..3 {
        q = scale_poly(&q, 0.76);
        let t = rng.range(4.0, 8.0);
        b.walls(&q, y, y + t, m);
        b.ledge(&q, y + t - 0.7, 0.7, 0.5, m);
        y += t;
        b.cap(&q, y, &stone);
    }
    let roof = mat(layer::SEAM, rng.pick(pal::COPPER)).tone(246.0);
    let t = rng.range(10.0, 20.0);
    b.loft(&scale_poly(&q, 0.9), &scale_poly(&q, 0.12), y, y + t, &roof);
    let (c, needle) = (centroid(&q), rng.range(12.0, 26.0));
    let tip = up(c, y + t + needle);
    b.beam(up(c, y + t - 1.0), tip, 0.6, &metal([220.0; 3], 240.0));
    city.mast_light(tip);
}

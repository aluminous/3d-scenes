//! A multi-storey car park.

use super::LOT;
use crate::prelude::*;

/// From where to where the car park stands along the road, and half its width.
const A0: f64 = -40.0;
const A1: f64 = 17.0;
const W: f64 = 14.2;
const LEN: f64 = A1 - A0;
const MID: f64 = (A0 + A1) / 2.0;
/// How far the upper floors lie above the ground.
const FLOORS: [f64; 4] = [5.4, 8.7, 12.0, 15.3];
/// The colour of its signs.
const BLUE: Mat = plain([22.0, 104.0, 196.0]).flag(flag::BLUE).tone(246.0);

/// A car park over the end of an expressway: f runs along the road, whose surface lies at y0. Cars come and go through
/// its open ground floor.
pub fn car_park(city: &mut City, f: &Axes, y0: f64) {
    step!("carPark");
    let (con, roof) = (concrete().tone(252.0), y0 + FLOORS[3]);
    let c = f.at(MID, 0.0);
    let b = city.b.at(c[0], c[1]);
    ground_floor(b, f, y0, &con);
    for h in FLOORS {
        floor(b, f, y0 + h, &con);
    }
    sign(b, f, y0 + FLOORS[0]);
    stairs(b, f, roof + 5.6, &con);
    parked(city, f, roof);
    city.top(f.rect(A0, A1, -W, W), roof);
}
/// Solid sides, pillars, and a wide dark mouth towards the road.
fn ground_floor(b: &mut Builder, f: &Axes, y0: f64, con: &Mat) {
    const DARK: Mat = plain([20.0, 23.0, 28.0]).tone(74.0);
    let (first, roof) = (y0 + FLOORS[0], y0 + FLOORS[3]);
    b.walls(&f.rect(A0 + 1.3, A1 - 1.3, -W + 1.3, W - 1.3), -0.5, roof - 0.4, &DARK);
    for s in [-1.0, 1.0] {
        b.cuboid(f.at(MID, s * (W - 0.35)), f.u, LEN, 0.7, -0.5, y0 + 1.3, con);
    }
    b.cuboid(f.at(A0 + 0.35, 0.0), f.u, 0.7, 2.0 * W, -0.5, y0 + 1.3, con);
    let mouth = |side: f64, y: f64| f.up(A1 - 1.2, side * (W - 1.3), y);
    let q = [mouth(-1.0, y0 + 0.08), mouth(1.0, y0 + 0.08), mouth(1.0, first), mouth(-1.0, first)];
    b.face(&q, [f.u[0], 0.0, f.u[1]], &DARK);
    for i in 0..=7 {
        let a = lerp(A0 + 0.5, A1 - 0.5, i as f64 / 7.0);
        for s in [-1.0, 1.0] {
            b.cuboid(f.at(a, s * (W - 0.5)), f.u, 0.7, 0.7, -0.5, roof, con);
        }
    }
    for s in [-12.9, 0.0, 12.9] {
        b.cuboid(f.at(A1 - 0.6, s), f.u, 1.0, 0.9, -0.5, first, con);
    }
}
/// A floor whose upper side lies at y, with a parapet all round.
fn floor(b: &mut Builder, f: &Axes, y: f64, con: &Mat) {
    b.cuboid(f.at(MID, 0.0), f.u, LEN + 0.5, 2.0 * W + 0.5, y - 0.45, y, con);
    for s in [-1.0, 1.0] {
        b.cuboid(f.at(MID, s * W), f.u, LEN + 0.5, 0.35, y, y + 1.05, con);
    }
    for a in [A0, A1] {
        b.cuboid(f.at(a, 0.0), f.u, 0.35, 2.0 * W, y, y + 1.05, con);
    }
}
/// A blue band over the way in.
fn sign(b: &mut Builder, f: &Axes, y: f64) {
    b.cuboid(f.at(A1 + 0.35, 0.0), f.u, 0.4, 21.0, y - 1.1, y + 0.5, &BLUE);
}
/// Four rows of cars on the roof, with gaps.
fn parked(city: &mut City, f: &Axes, roof: f64) {
    for (row, s) in [(-10.6, 1.0), (-3.2, -1.0), (3.2, 1.0), (10.6, -1.0)] {
        for i in 0..17 {
            let q = hash2(i as f64 * 7.0 + row * 13.0, 31.0);
            if q < 0.3 {
                continue;
            }
            let tint = LOT[(q * 997.0) as usize % LOT.len()];
            let p = f.up(A0 + 5.0 + i as f64 * 3.05, row, roof + 0.02);
            city.parked_cars.push(ParkedCar { p, u: [f.v[0] * s, f.v[1] * s], tint });
        }
    }
}
/// The stair tower at one corner, up to height t, with a white P on a blue board.
fn stairs(b: &mut Builder, f: &Axes, t: f64, con: &Mat) {
    const GLASS: Mat = plain([112.0, 150.0, 168.0]).kind(kind::GLASSPANE).flag(flag::WARM).tone(222.0).seed(1.0);
    const LETTER: Mat = plain([246.0, 247.0, 248.0]).tone(254.0);
    b.cuboid(f.at(A0 + 5.0, -W - 2.2), f.u, 7.0, 5.0, -0.5, t, con);
    b.cuboid(f.at(A0 + 5.0, -W - 4.75), f.u, 4.6, 0.3, 1.0, t - 1.0, &GLASS);
    b.cuboid(f.at(A0 + 8.6, -W - 2.2), f.u, 0.3, 3.6, t - 5.4, t - 1.4, &BLUE);
    for [b0, b1, h0, h1] in
        [[0.55, 0.95, 0.7, 3.3], [-0.75, 0.6, 2.9, 3.3], [-0.75, 0.6, 1.7, 2.1], [-0.95, -0.55, 1.8, 3.2]]
    {
        b.cuboid(f.at(A0 + 8.8, -W - 2.2 + (b0 + b1) / 2.0), f.u, 0.2, b1 - b0, t - 5.4 + h0, t - 5.4 + h1, &LETTER);
    }
}

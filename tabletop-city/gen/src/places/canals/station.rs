//! The railway station on an island of its own.

use super::bridges::canal_bridge;
use super::landmarks::clock_faces;
use super::rings::{quay_brick, quay_wall};
use super::town::*;
use crate::landmarks::station;
use crate::prelude::*;

/// An island with sides along the axes.
pub struct Isle {
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
}
/// The island lies across a narrow channel from the town.
pub const ISLE: Isle = Isle { x0: -218.0, x1: 218.0, z0: FRONT + 28.0, z1: FRONT + 118.0 };

/// The outline of the island.
pub fn island() -> Loop {
    let Isle { x0, x1, z0, z1 } = ISLE;
    built_shore(vec![[x0, z0], [0.0, z0], [x1, z0], [x1, z1], [0.0, z1], [x0, z1]])
}
/// Builds the island with its walls, bridges, trees and yachts, and the station. The outer bridges stand `side` metres
/// from its middle. Returns how far along the railway the station is.
pub fn station_island(city: &mut City, cx: &Ctx, track: &Line, side: f64) -> f64 {
    let Isle { x0, x1, z0, z1 } = ISLE;
    let corners = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]];
    let paving = city.mats.walk.tint([200.0, 188.0, 170.0]);
    city.g.at(0.0, z0).cap(&orient(corners.to_vec()), 0.05, &paving);
    for (i, out) in [[0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]].into_iter().enumerate() {
        let (p, q) = (corners[i], corners[(i + 1) % 4]);
        let n = round(dist2(q, p) / 14.0) as usize;
        let at = |k: usize| mix2(p, q, k as f64 / n as f64);
        for k in 0..n {
            quay_wall(city, at(k), at(k + 1), out, 0.4, &quay_brick());
        }
    }
    for (x, w) in [(0.0, 18.0), (-side, 11.0), (side, 11.0)] {
        canal_bridge(city, [x, FRONT], [x, z0], w, false);
    }
    let d = along(track, 0.0, z0 + 50.0);
    terminus(city, cx, track, d, 196.0);
    city.view("station", "Central station", [0.0, 14.0, z0 + 40.0], 0.35, 0.36, 350.0);
    for i in 0..30 {
        let x = lerp(x0 + 9.0, x1 - 9.0, i as f64 / 29.0);
        let size = city.rng.range(0.8, 1.0);
        city.tree_at(x, z1 - 6.0, size, BROADLEAF, 0.2);
        let at_bridge = x.abs() <= 26.0 || (x.abs() - side).abs() <= 12.0;
        if !at_bridge {
            let size = city.rng.range(0.7, 0.9);
            city.tree_at(x, z0 + 5.0, size, BROADLEAF, 0.2);
        }
    }
    // clear of the railway, which leaves the island on both sides
    for x in [-239.0, -226.0, 226.0, 239.0] {
        city.moor(boat::YACHT, x, z0 + 75.0, PI / 2.0, 2.1);
    }
    d
}
/// A terminus: a brick front with round gables and a clock tower, and a glazed hall over the track, `len` metres long
/// with its middle d metres along it.
pub fn terminus(city: &mut City, cx: &Ctx, track: &Line, d: f64, len: f64) {
    step!("terminus");
    station(city, cx, track, d, len, round(len / 8.0) as usize);
    let wall = mat(layer::ARCH, [180.0, 108.0, 80.0]).seed(31.0).tone(246.0);
    let trim = mat(layer::STONE, [232.0, 222.0, 202.0]).tone(253.0);
    let roof = mat(layer::SEAM, [98.0, 104.0, 114.0]);
    let (p, w) = (track.at(d), len * 0.86);
    let f = Axes::new([p[0], p[2] - 27.0], [1.0, 0.0]);
    let (hall, t) = (rect_poly(f.o, f.u, w, 17.0), f.at(w * 0.3, -2.0));
    let b = city.b.at(f.o[0], f.o[1]);
    b.walls(&hall, 0.4, 16.5, &wall);
    for y in [6.4, 15.8] {
        b.ledge(&hall, y, 0.8, 0.7, &trim);
    }
    b.loft(&grow(&hall, 0.5), &rect_poly(f.o, f.u, w - 9.0, 0.8), 16.6, 25.0, &roof);
    for (k, r) in [(-0.41, 9.0), (-0.2, 7.0), (0.0, 14.0), (0.2, 7.0), (0.41, 9.0)] {
        round_gable(b, &f, k * w, r, [&wall, &trim, &roof]);
    }

    let tower = |k: f64| rect_poly(t, f.u, k, k);
    b.walls(&tower(8.4), 0.4, 44.0, &wall.layer(layer::MASONRY));
    for y in [22.0, 33.0, 43.4] {
        b.ledge(&tower(8.4), y, 0.9, 0.8, &trim);
    }
    clock_faces(b, &Axes::new(t, f.u), 4.3, 5.4, [36.0, 41.4]);
    b.loft(&tower(9.4), &tower(0.1), 44.2, 60.0, &roof);
    city.top(tower(8.4), 52.0);
    city.top(hall, 21.0);
}
/// A gable in the front of the station, its middle a metres along it: a round window of radius r over a door.
fn round_gable(b: &mut Builder, f: &Axes, a: f64, r: f64, [wall, trim, roof]: [&Mat; 3]) {
    const PIECES: usize = 16;
    let glass = plain([112.0, 146.0, 160.0]).kind(kind::GLASSPANE).flag(flag::WARM).tone(216.0).seed(1.0);
    let door = plain([44.0, 56.0, 66.0]).kind(kind::GLASSPANE).flag(flag::WARM).tone(170.0);
    let front = [-f.v[0], 0.0, -f.v[1]];
    // a point of the arch by its angle, its share of the radius, and how far it lies behind the glass
    let at = |t: f64, k: f64, back: f64| f.up(a - cos(t) * r * k, -10.1 + back, 12.0 + sin(t) * r * k);
    b.cuboid(f.at(a, -8.8), f.u, r * 2.1, 2.4, 0.4, 15.0, wall);
    for i in 0..PIECES {
        let [t, e] = [i, i + 1].map(|i| PI * i as f64 / PIECES as f64);
        b.face(&[at(t, 0.8, 0.0), at(e, 0.8, 0.0), f.up(a, -10.1, 12.0)], front, &glass);
        b.face(&[at(t, 1.02, -0.4), at(e, 1.02, -0.4), at(e, 0.78, -0.4), at(t, 0.78, -0.4)], front, trim);
        b.face(&[at(t, 1.04, -0.4), at(e, 1.04, -0.4), at(e, 1.04, 8.0), at(t, 1.04, 8.0)], [0.0, 1.0, 0.0], roof);
    }
    b.cuboid(f.at(a, -10.6), f.u, r * 0.7, 0.8, 0.4, 7.0, &door);
}

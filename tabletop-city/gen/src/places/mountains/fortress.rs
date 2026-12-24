//! The round fortress above the town.

use super::*;
use crate::landmarks::{park_ground, Plot};

const WALL: Mat = mat(layer::STONE, [206.0, 192.0, 168.0]).seed(3.0).tone(246.0);
const ARCADE: Mat = WALL.layer(layer::ARCH).seed(11.0);
const TILES: Mat = mat(layer::TILES, [150.0, 78.0, 58.0]).tone(240.0);
const SLIT: Mat = plain([48.0, 46.0, 50.0]).flag(flag::WARM).tone(120.0);

/// Where it stands, how large it is (1 is the size it was drawn at), and the direction of its gate.
struct Fort {
    c: P2,
    k: f64,
    gate: f64,
}
impl Fort {
    fn at(&self, r: f64, angle: f64) -> P2 {
        on_ring(self.c, r, self.k, angle)
    }
}
/// A spot on a circle of k times the radius r.
fn on_ring(c: P2, r: f64, k: f64, angle: f64) -> P2 {
    [c[0] + cos(angle) * r * k, c[1] + sin(angle) * r * k]
}
/// A block of the battlements, w metres long and d thick.
fn merlon(b: &mut Builder, at: P2, angle: f64, [w, d]: P2, [y0, y1]: P2) {
    b.cuboid(at, [-sin(angle), cos(angle)], w, d, y0, y1, &WALL);
}

/// A ring wall with drum towers, a curved palace inside it, and a tall round keep.
pub fn citadel(city: &mut City, cx: &Ctx, plot: &Plot) {
    step!("L_.citadel");
    let (c, room) = (plot.c, fit_rect(plot.p));
    let wish = |pick: fn(&Wish) -> Option<f64>| plot.site.and_then(|s| pick(&s.wish));
    let fort = Fort { c, k: room.w.min(room.d) / 146.0, gate: wish(|w| w.gate).unwrap_or(2.2) };
    let k = fort.k;
    park_ground(city, cx, plot.p, 0.5, &[[c[0], c[1], 74.0 * k, 74.0 * k]]);
    let court = city.mats.walk.tint([204.0, 190.0, 166.0]);
    city.g.at(c[0], c[1]).cap(&ngon(c, 62.0 * k, 62.0 * k, 36), 0.62, &court);
    let b = city.b.at(c[0], c[1]);
    ring_wall(b, &fort);
    palace(b, &fort);
    let top = keep(b, &fort);
    city.top(top, 50.0);
    city.top(ngon(c, 62.0 * k, 62.0 * k, 20), 13.0);
    city.view("castle", "Round castle", up(c, 16.0), wish(|w| w.az).unwrap_or(-0.55), 0.26, 350.0);
}
/// The outer wall with its towers, the gate, and the bridge that leads to it.
fn ring_wall(b: &mut Builder, fort: &Fort) {
    const TOWERS: usize = 12;
    const MERLONS: usize = 88;
    let Fort { c, k, gate } = *fort;
    let (outer, inner) = (ngon(c, 62.0 * k, 62.0 * k, 48), ngon(c, 59.0 * k, 59.0 * k, 48));
    b.walls(&outer, -4.0, 10.0, &WALL);
    b.walls_in(&inner, 0.5, 10.0, &WALL);
    b.ring(&outer, &inner, 10.0, &WALL.tone(252.0));
    let r = 61.6 * k;
    for i in 0..MERLONS {
        let a = i as f64 / MERLONS as f64 * TAU;
        merlon(b, on_ring(c, r, 1.0, a), a, [TAU * r / MERLONS as f64 * 0.55, 0.9], [10.0, 11.7]);
    }
    for i in 0..TOWERS {
        let at = fort.at(62.0, gate + (i as f64 + 0.5) / TOWERS as f64 * TAU);
        if i == 0 || i == TOWERS - 1 {
            // the two beside the gate
            drum(b, at, 4.6 * k, [-4.0, 18.0], None);
        } else if i % 2 == 0 {
            drum(b, at, 6.4 * k, [-4.0, 14.0 + (i % 4) as f64], None);
        }
    }
    let (out, side) = ([cos(gate), sin(gate)], [-sin(gate), cos(gate)]);
    let door = plain([44.0, 34.0, 28.0]).tone(92.0);
    b.cuboid(fort.at(62.0, gate), side, 24.0 * k, 5.0, -3.0, 14.5, &WALL);
    b.cuboid(fort.at(62.0, gate), side, 6.0, 5.6, 0.5, 8.0, &door);
    b.cuboid(fort.at(72.0, gate), out, 22.0 * k, 6.0, -0.4, 0.8, &WALL);
}
/// A round tower from one height to another, with arrow slits. It ends in battlements, or in a cone of the given height.
fn drum(b: &mut Builder, c: P2, r: f64, [y0, y1]: P2, cone: Option<f64>) {
    b.prism_top(&ngon(c, r, r, 16), y0, y1, &WALL.round(1.0), &WALL);
    let rim = [[r, y1 - 2.4], [r * 1.16, y1 - 1.0], [r * 1.16, y1 + 0.4], [r * 0.9, y1 + 0.4]];
    b.lathe(c, &rim, 16, &WALL);
    for i in 0..9 {
        let a = i as f64 / 9.0 * TAU;
        if cone.is_none() {
            merlon(b, on_ring(c, r, 1.08, a), a, [r * 0.42, 0.7], [y1 + 0.4, y1 + 1.9]);
        }
        if i % 2 == 1 {
            let y = lerp(y0, y1, 0.66);
            b.cuboid(on_ring(c, r, 1.0, a), [cos(a), sin(a)], 0.3, 0.8, y, y + 2.4, &SLIT);
        }
    }
    if let Some(h) = cone {
        b.lathe(c, &[[r * 1.3, y1 + 0.4], [r * 0.7, y1 + h * 0.42], [0.1, y1 + h]], 16, &TILES);
        b.beam(up(c, y1 + h - 0.5), up(c, y1 + h + 3.4), 0.2, &metal([226.0, 206.0, 150.0], 252.0));
    }
}
/// The palace is a ring with a gap towards the gate; the ridge of its roof runs all the way round.
fn palace(b: &mut Builder, fort: &Fort) {
    const PARTS: usize = 40;
    const OUTER: f64 = 45.0;
    const INNER: f64 = 31.0;
    const RIDGE: f64 = 38.0;
    const H: f64 = 17.0;
    let angle = |i: f64| lerp(fort.gate + 0.62, fort.gate + TAU - 0.62, i / PARTS as f64);
    let arc = |r: f64, i: f64, y: f64| up(fort.at(r, angle(i)), y);
    for part in 0..PARTS {
        let (i, j) = (part as f64, (part + 1) as f64);
        let a = angle(i + 0.5);
        let out = [cos(a), sin(a)];
        for (r, s) in [(OUTER, 1.0), (INNER, -1.0)] {
            let wall = [arc(r, i, 0.5), arc(r, j, 0.5), arc(r, j, H), arc(r, i, H)];
            b.face_uv(&wall, [out[0] * s, 0.0, out[1] * s], &ARCADE, [i, 0.0, j, 3.0]);
        }
        for (r, s, tiles) in [(OUTER + 1.0, 1.0, 1.4), (INNER - 1.0, -1.0, 1.1)] {
            let slope = [arc(r, i, H - 0.6), arc(r, j, H - 0.6), arc(RIDGE, j, H + 7.4), arc(RIDGE, i, H + 7.4)];
            b.face_uv(&slope, [out[0] * s, 1.0, out[1] * s], &TILES, [0.0, 0.0, tiles, 2.0]);
        }
        if part % 4 == 2 {
            b.cuboid_top(fort.at(42.4, a), out, 3.0, 2.0, H, H + 4.0, &WALL, &TILES);
        }
    }
    // a gable and a tower at each end
    for (i, s) in [(0.0, -1.0), (PARTS as f64, 1.0)] {
        let out = [-sin(angle(i)) * s, 0.0, cos(angle(i)) * s];
        b.face(&[arc(OUTER, i, 0.5), arc(INNER, i, 0.5), arc(INNER, i, H), arc(OUTER, i, H)], out, &WALL);
        b.face(&[arc(OUTER, i, H), arc(INNER, i, H), arc(RIDGE, i, H + 7.4)], out, &WALL);
        drum(b, fort.at(RIDGE, angle(i)), 5.4 * fort.k, [0.5, 24.0], Some(13.0));
    }
}
/// The keep, with a turret on top and a stair tower at its side. Returns its outline.
fn keep(b: &mut Builder, fort: &Fort) -> Vec<P2> {
    let (c, r) = (fort.at(10.0, fort.gate + PI), 12.5 * fort.k);
    let round = |r: f64| ngon(c, r, r, 28);
    b.loft(&round(r * 1.16), &round(r), 0.4, 14.0, &WALL);
    b.prism_top(&round(r), 14.0, 47.0, &ARCADE.round(1.0), &WALL);
    b.lathe(c, &[[r, 43.0], [r * 1.18, 46.0], [r * 1.18, 49.0], [r * 0.98, 49.0]], 28, &WALL);
    for i in 0..18 {
        let a = i as f64 / 18.0 * TAU;
        merlon(b, on_ring(c, r, 1.13, a), a, [r * 0.21, 0.9], [49.0, 51.0]);
    }
    drum(b, c, r * 0.62, [49.0, 60.0], Some(17.0));
    drum(b, on_ring(c, r, 1.05, fort.gate + 1.9), 3.4 * fort.k, [0.4, 62.0], Some(14.0));
    ngon(c, r, r, 14)
}

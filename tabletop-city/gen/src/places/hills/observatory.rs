//! The observatory on a hill above the town.

use crate::landmarks::{park_ground, Plot};
use crate::prelude::*;

const STONE: Mat = mat(layer::STONE, pal::WHITE[0]).tone(252.0);
const SHELL: Mat = metal([240.0, 242.0, 243.0], 254.0);
const PANE: Mat = plain([104.0, 138.0, 156.0]).kind(kind::GLASSPANE).flag(flag::WARM).tone(214.0).seed(1.0);

/// A cluster of domes joined by glazed galleries, and a radio dish, on a round terrace in a park.
pub fn observatory(city: &mut City, cx: &Ctx, plot: &Plot) {
    step!("L_.observatory");
    let c = plot.c;
    let f = Axes::new(c, fit_rect(plot.p).u);
    park_ground(city, cx, plot.p, 0.8, &[[c[0], c[1], 34.0, 30.0]]);
    let paving = city.mats.walk;
    city.b.at(c[0], c[1]).prism(&ngon(c, 33.0, 29.0, 40), -2.0, 1.4, &paving);
    dome(city, f.at(-6.0, 2.0), 14.5, 15.0, 2.5);
    dome(city, f.at(16.0, -11.0), 8.2, 9.5, 0.6);
    dome(city, f.at(17.0, 9.5), 5.4, 7.4, 4.2);
    for [p, q] in [[[4.0, -4.0], [12.0, -9.0]], [[16.0, -4.0], [17.0, 5.0]], [[3.0, 6.0], [13.0, 9.0]]] {
        gallery(&mut city.b, f.at(p[0], p[1]), f.at(q[0], q[1]));
    }
    let o = f.at(-24.0, -17.0);
    dish(&mut city.b, &Axes::new(o, unit(o, f.at(-60.0, -60.0))));
    city.view("observatory", "Observatory", [c[0], 14.0, c[1]], -0.6, 0.3, 190.0);
}

/// A dome of radius r on a drum h high, open towards the angle `face`, with a telescope in the slit.
fn dome(city: &mut City, c: P2, r: f64, h: f64, face: f64) {
    let b = &mut city.b;
    b.lathe(c, &[[r * 1.06, 1.4], [r * 1.06, 2.6], [r * 0.98, 2.7], [r * 0.98, h - 2.4]], 32, &STONE);
    b.lathe(c, &[[r * 0.985, h - 6.6], [r * 0.985, h - 3.0]], 32, &PANE);
    b.lathe(c, &[[r * 1.08, h - 2.4], [r * 1.12, h - 1.4], [r * 1.12, h], [r, h + 0.1]], 32, &STONE);
    let shell: Vec<P2> = (0..=14)
        .map(|i| {
            let a = i as f64 / 14.0 * PI / 2.0;
            [(cos(a) * r).max(0.05), h + 0.1 + sin(a) * r * 1.02]
        })
        .collect();
    b.lathe(c, &shell, 36, &SHELL);

    // a spot over the slit: angle above the horizon, distance from its middle, distance from the dome's centre
    let u = [cos(face), sin(face)];
    let at = |a: f64, s: f64, k: f64| {
        let q = (r * r - s * s).max(0.0).sqrt() * k;
        [c[0] + u[0] * cos(a) * q - u[1] * s, h + 0.1 + sin(a) * q * 1.02, c[1] + u[1] * cos(a) * q + u[0] * s]
    };
    let (w, dark) = (r * 0.17, plain([34.0, 40.0, 50.0]).tone(90.0));
    for i in 0..12 {
        let [a, e] = [i, i + 1].map(|i| lerp(0.14, 1.72, i as f64 / 12.0));
        for [p, q] in [[w, w / 3.0], [w / 3.0, -w / 3.0], [-w / 3.0, -w]] {
            b.quad([at(a, p, 1.02), at(a, q, 1.02), at(e, q, 1.02), at(e, p, 1.02)], &dark);
        }
        for s in [-w, w] {
            b.beam(at(a, s, 1.024), at(e, s, 1.024), r * 0.05, &SHELL);
        }
    }
    b.beam(at(0.75, 0.0, 0.7), at(0.75, 0.0, 1.16), r * 0.17, &metal([210.0, 214.0, 218.0], 248.0));
    city.top(ngon(c, r, r, 12), h + r * 0.8);
}
/// A glazed way from one dome to another.
fn gallery(b: &mut Builder, p: P2, q: P2) {
    let (u, l, m) = (unit(p, q), dist2(q, p), mid(p, q));
    b.cuboid(m, u, l + 5.0, 5.0, 1.4, 6.0, &PANE);
    b.cuboid(m, u, l + 5.6, 5.8, 6.0, 6.8, &STONE);
}
/// A radio dish that is tipped along g towards the sky.
fn dish(b: &mut Builder, g: &Axes) {
    let (o, u) = (up(g.o, 16.5), g.u);
    // its axis, and two directions across it
    let axis = [u[0] * 0.62, 0.785, u[1] * 0.62];
    let side = [-u[1], 0.0, u[0]];
    let rise = cross3(axis, side);
    let along = |k: f64| -> P3 { std::array::from_fn(|i| o[i] + axis[i] * k) };
    // a spot on the dish: distance from its middle, angle, and how far before or behind its surface
    let at = |r: f64, a: f64, off: f64| -> P3 {
        let (k, x, y) = (0.032 * r * r + off, cos(a) * r, sin(a) * r);
        std::array::from_fn(|i| o[i] + axis[i] * k + side[i] * x + rise[i] * y)
    };
    b.cuboid(g.o, u, 9.0, 9.0, 0.0, 4.0, &STONE);
    for s in [-1.0, 1.0] {
        for k in [-1.0, 1.0] {
            let head = [o[0] + side[0] * s * 2.0, o[1] - 1.4, o[2] + side[2] * s * 2.0];
            b.beam(g.up(k * 3.0, s * 3.4, 4.0), head, 0.8, &SHELL);
        }
    }
    for j in 0..5 {
        let (r0, r1) = (j as f64 * 2.3, (j + 1) as f64 * 2.3);
        for i in 0..24 {
            let [a, e] = [i, i + 1].map(|i| i as f64 / 24.0 * TAU);
            b.quad([at(r0, a, 0.0), at(r1, a, 0.0), at(r1, e, 0.0), at(r0, e, 0.0)], &SHELL);
            b.quad([at(r0, e, -0.4), at(r1, e, -0.4), at(r1, a, -0.4), at(r0, a, -0.4)], &SHELL);
            if j == 4 {
                b.beam(at(r1, a, 0.0), at(r1, e, 0.0), 0.4, &SHELL);
            }
        }
    }
    for i in 0..3 {
        b.beam(at(10.0, i as f64 / 3.0 * TAU + 0.5, 0.0), along(11.0), 0.35, &SHELL);
    }
    b.beam(along(10.0), along(11.6), 1.8, &STONE);
}

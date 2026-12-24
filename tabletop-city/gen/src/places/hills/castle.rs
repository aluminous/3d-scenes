//! The castle on its rock.

use crate::landmarks::{park_ground, Plot};
use crate::prelude::*;

/// Corners of the ring of walls, in a square of 150 m. The gate lies between the last two.
const RING: [P2; 7] =
    [[-64.0, -34.0], [-24.0, -62.0], [36.0, -58.0], [66.0, -16.0], [56.0, 38.0], [6.0, 62.0], [-52.0, 42.0]];
/// Height of the walls and of the keep.
const WALL: f64 = 11.0;
const KEEP: f64 = 40.0;

/// A castle on its own level terrace: a ring of walls with round towers, halls, a chapel and a square keep.
pub fn castle(city: &mut City, cx: &Ctx, plot: &Plot) {
    step!("L_.castle");
    let (c, fit) = (plot.c, fit_rect(plot.p));
    let s = fit.w.min(fit.d) / 150.0;
    let (f, u) = (Axes::new(c, fit.u), fit.u);
    let at = |x: f64, z: f64| f.at(x * s, z * s);
    park_ground(city, cx, plot.p, 0.55, &[[c[0], c[1], 74.0 * s, 74.0 * s]]);

    let ring = RING.map(|p| at(p[0], p[1]));
    let sand = city.mats.walk.tint([198.0, 186.0, 162.0]);
    city.g.at(c[0], c[1]).cap_any(&scale_poly(&ring, 0.99), 0.6, &sand, 0.25);

    let mut m = Mason { b: city.b.at(c[0], c[1]), u, s };
    for (i, p) in ring.iter().enumerate() {
        let q = ring[(i + 1) % ring.len()];
        m.rampart(*p, q);
        m.turret(*p, 5.6 * s, [-3.0, 16.0 + (i % 3) as f64 * 2.4], 9.0);
    }
    m.gatehouse(ring[5], ring[6]);
    m.hall(at(-8.0, -28.0), [62.0, 17.0], 17.0);
    m.hall(at(30.0, 2.0), [15.0, 46.0], 15.0);
    m.hall(at(-34.0, 6.0), [14.0, 34.0], 13.0);
    let keep = rect_poly(at(4.0, -8.0), u, 19.2 * s, 19.2 * s);
    m.keep(at(4.0, -8.0), &keep);
    m.turret(at(24.0, -36.0), 4.6 * s, [0.4, 34.0], 16.0);
    // the chapel and its tower
    m.hall(at(-14.0, 26.0), [26.0, 11.0], 11.0);
    m.turret(at(-28.0, 26.0), 3.0, [0.4, 24.0], 15.0);

    city.top(scale_poly(&ring, 1.05), WALL + 2.0);
    city.top(keep, KEEP);
    let az = plot.site.and_then(|s| s.wish.az).unwrap_or(-0.7);
    city.view("castle", "Castle", [c[0], 16.0, c[1]], az, 0.3, 330.0);
}

const STONE: Mat = mat(layer::STONE, [196.0, 184.0, 162.0]).seed(3.0).tone(246.0);
const WINDOWS: Mat = STONE.layer(layer::ARCH).seed(11.0);
const ROOF: Mat = mat(layer::SEAM, [112.0, 84.0, 72.0]).tone(236.0);
const GOLD: Mat = metal([226.0, 206.0, 150.0], 252.0);

/// Builds the parts of the castle.
struct Mason<'a> {
    b: &'a mut Builder,
    /// direction of its halls, and its size
    u: P2,
    s: f64,
}
impl Mason<'_> {
    /// Battlements along a wall whose top is at height y.
    fn merlons(&mut self, p: P2, q: P2, y: f64) {
        let l = dist2(q, p);
        let n = round(l / 4.0).max(2.0);
        for i in 0..n as usize {
            let c = mix2(p, q, (i as f64 + 0.5) / n);
            self.b.cuboid(c, unit(p, q), l / n * 0.55, 0.8, y, y + 1.7, &STONE);
        }
    }
    /// A round tower between two heights with a pointed roof, h high.
    fn turret(&mut self, c: P2, r: f64, [y0, y1]: P2, h: f64) {
        let b = &mut *self.b;
        b.prism(&ngon(c, r, r, 14), y0, y1, &STONE.round(1.0));
        b.lathe(c, &[[r, y1 - 1.6], [r * 1.18, y1 - 0.5], [r * 1.18, y1 + 0.5], [r, y1 + 0.5]], 14, &STONE);
        let window = plain([50.0, 48.0, 52.0]).flag(flag::WARM).tone(120.0);
        for i in 0..6 {
            let a = i as f64 / 6.0 * TAU + 0.4;
            let u = [cos(a), sin(a)];
            for k in [0.45, 0.78] {
                let y = lerp(y0, y1, k);
                b.cuboid([c[0] + u[0] * r, c[1] + u[1] * r], u, 0.3, 0.8, y, y + 2.2, &window);
            }
        }
        let y = y1 + 0.5;
        b.lathe(c, &[[r * 1.16, y], [r * 0.72, y + h * 0.34], [r * 0.3, y + h * 0.72], [0.12, y + h]], 14, &ROOF);
        b.beam(up(c, y + h - 0.6), up(c, y + h + 3.4), 0.22, &GOLD);
    }
    /// A wall from tower to tower, with battlements on its outer side.
    fn rampart(&mut self, p: P2, q: P2) {
        let u = unit(p, q);
        let out = |p: P2| [p[0] + u[1] * 1.25, p[1] - u[0] * 1.25];
        self.b.cuboid(mid(p, q), u, dist2(q, p), 3.0, -3.0, WALL, &STONE);
        self.merlons(out(p), out(q), WALL);
    }
    /// A gate between two towers in the wall from p to q, and a ramp that leads up to it.
    fn gatehouse(&mut self, p: P2, q: P2) {
        let g = Axes::new(mid(p, q), unit(p, q));
        for s in [-1.0, 1.0] {
            self.turret(g.at(s * 6.4, 0.0), 4.0, [-3.0, 17.0], 7.0);
        }
        self.b.cuboid(g.o, g.u, 10.0, 6.0, -2.0, 15.0, &STONE);
        self.merlons(g.at(-4.0, -2.6), g.at(4.0, -2.6), 15.0);
        self.b.cuboid(g.at(0.0, -1.4), g.u, 5.0, 3.6, 0.4, 7.0, &plain([40.0, 32.0, 26.0]).tone(96.0));
        self.b.cuboid(g.at(0.0, -9.0), g.u, 5.6, 14.0, -0.6, 0.7, &STONE);
    }
    /// A hall with a gabled roof; long ones have dormers.
    fn hall(&mut self, c: P2, [w, d]: P2, h: f64) {
        let (b, u, s) = (&mut *self.b, self.u, self.s);
        let outline = rect_poly(c, u, w * s, d * s);
        b.walls(&outline, 0.4, h, &WINDOWS);
        b.ledge(&outline, h - 0.6, 0.6, 0.5, &STONE);
        let ridge = if w > d { u } else { [-u[1], u[0]] };
        b.gable(c, ridge, w * s, d * s, u, h, &STONE, &ROOF);
        if w > d {
            let g = Axes::new(c, u);
            for side in [-1.0, 1.0] {
                for i in [-1.0, 0.0, 1.0] {
                    let at = g.at(i * w * s * 0.28, side * d * s * 0.36);
                    b.cuboid_top(at, u, 1.8, 2.2, h, h + 3.2, &STONE, &ROOF);
                }
            }
        }
    }
    /// The square tower in the middle, with a small one at each corner.
    fn keep(&mut self, c: P2, p: &[P2]) {
        self.b.walls(p, 0.4, KEEP, &WINDOWS.seed(40.0));
        let crown = grow(p, 0.9);
        self.b.walls(&crown, KEEP - 2.4, KEEP, &STONE);
        self.b.under(&crown, KEEP - 2.4, &STONE);
        self.b.cap(&crown, KEEP, &STONE);
        for i in 0..4 {
            self.merlons(crown[i], crown[(i + 1) % 4], KEEP);
            self.turret(p[i], 2.4, [KEEP - 9.0, KEEP + 5.0], 8.0);
        }
        let (b, y) = (&mut *self.b, KEEP + 5.0);
        let lantern = scale_poly(p, 0.66);
        b.prism(&lantern, KEEP, y, &STONE);
        b.loft(&scale_poly(&lantern, 1.12), &scale_poly(&lantern, 0.02), y, y + 15.0, &ROOF);
        b.beam(up(c, KEEP + 18.0), up(c, KEEP + 28.0), 0.35, &GOLD);
    }
}

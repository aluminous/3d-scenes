//! Shapes of signals, lamps, benches and the like.
//!
//! x points where a thing faces, y up and z to the right.

use crate::prelude::*;

const STEEL: Mat = metal([92.0, 98.0, 106.0], 208.0);
const PALE: Mat = metal([206.0, 210.0, 214.0], 240.0);
const DARK: Mat = plain([30.0, 32.0, 36.0]).tone(150.0);
const WOOD: Mat = plain([150.0, 106.0, 70.0]).tone(226.0);
const BLUE: Mat = plain([22.0, 104.0, 196.0]).flag(flag::BLUE);
const WHITE: Mat = plain([240.0, 240.0, 236.0]).tone(252.0);
const STONE: Mat = plain([172.0, 168.0, 160.0]).tone(226.0);
const YELLOW: Mat = plain([228.0, 178.0, 40.0]).tone(230.0);
const GLASS: Mat = plain([150.0, 178.0, 190.0]).kind(kind::GLASSPANE).tone(230.0);
const GLOW: Mat = plain([255.0, 226.0, 176.0]).flag(flag::HEAD).tone(250.0);
const LIT_ROOM: Mat = plain([255.0, 222.0, 170.0]).flag(flag::WARM).tone(226.0);
/// Seed 1 stands for the colour of the single thing.
const PAINT: Mat = plain([255.0; 3]).seed(1.0).tone(244.0);

/// Posts reach into the ground, which may slope.
const FOOT: f64 = -0.6;
const MIDDLE: P2 = [0.0, 0.0];
const AHEAD: P2 = [1.0, 0.0];
const RIGHT: P2 = [0.0, 1.0];

/// Shape of a thing; `fine` for close by.
pub fn prop(kind: &str, fine: bool) -> Buf {
    step!("propGeometry", Buf::default());
    single(|b| {
        let mut s = Shape { b, fine };
        match kind {
            "mast" => s.mast(5.6, &[5.25]),
            "mastL" => s.mast(8.2, &[4.45, 7.75]),
            "stand" => s.stand(),
            "lamp" => s.lamp(),
            "banner" => {
                s.lamp();
                s.banner();
            }
            "lantern" => s.lantern(),
            "post" => s.post(),
            "bench" => s.bench(),
            "cafe" => s.cafe(),
            "stop" => s.bus_stop(),
            "kiosk" => s.kiosk(),
            "bike" => s.bike(),
            _ => {}
        }
    })
}

/// A thing under construction.
struct Shape<'a> {
    b: &'a mut Builder,
    fine: bool,
}

impl Shape<'_> {
    /// Number of corners of something round.
    fn corners(&self, fine: usize, plain: usize) -> usize {
        if self.fine {
            fine
        } else {
            plain
        }
    }
    /// A box with sides [ahead, across].
    fn block(&mut self, at: P2, size: P2, y: P2, m: &Mat) {
        self.b.cuboid(at, AHEAD, size[0], size[1], y[0], y[1], m);
    }
    /// A round face that looks in direction f of the plan.
    fn disc(&mut self, c: P3, f: P2, r: f64, m: &Mat) {
        let n = self.corners(9, 4);
        let corner = |i: usize| {
            let a = (i as f64 + 0.5) / n as f64 * TAU;
            [c[0] - f[1] * cos(a) * r, c[1] + sin(a) * r, c[2] + f[0] * cos(a) * r]
        };
        for i in 1..n - 1 {
            let (a, b) = (corner(i), corner(i + 1));
            self.b.quad_n([corner(0), b, a, a], m, UNIT_UV, [f[0], 0.0, f[1]]);
        }
    }
    /// A round bar with n sides.
    fn tube(&mut self, from: P3, to: P3, r: f64, n: usize, m: &Mat) {
        let d: P3 = std::array::from_fn(|k| to[k] - from[k]);
        let l = hypot3(d[0], d[1], d[2]);
        let u = d.map(|v| v / l);
        let x = unit3(cross3(u, if u[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }));
        let y = cross3(u, x);
        let corner = |i: usize, end: P3| -> P3 {
            let a = i as f64 / n as f64 * TAU;
            let (c, s) = (cos(a) * r, sin(a) * r);
            std::array::from_fn(|k| end[k] + x[k] * c + y[k] * s)
        };
        for i in 0..n {
            self.b.quad([corner(i, from), corner(i + 1, from), corner(i + 1, to), corner(i, to)], m);
        }
    }

    /// Three lamps in a dark case that looks in direction f.
    fn signal(&mut self, c: P3, f: P2) {
        let [x, y, z] = c;
        let ahead = |d: f64| [x + f[0] * d, z + f[1] * d];
        self.b.cuboid([x, z], f, 0.28, 0.5, y - 0.72, y + 0.72, &DARK);
        if self.fine {
            self.b.cuboid(ahead(-0.13), f, 0.03, 0.8, y - 0.88, y + 0.88, &DARK);
        }
        for (o, lamp) in [(0.44, flag::SIGNAL_RED), (0.0, flag::SIGNAL_AMBER), (-0.44, flag::SIGNAL_GREEN)] {
            self.disc(up(ahead(0.155), y + o), f, if self.fine { 0.17 } else { 0.21 }, &lens(lamp));
            if self.fine {
                self.b.cuboid(ahead(0.24), f, 0.2, 0.4, y + o + 0.17, y + o + 0.2, &DARK);
            }
        }
    }
    /// The small signal with two lamps for people.
    fn walk_signal(&mut self, c: P3) {
        let [x, y, z] = c;
        self.b.cuboid([x, z], RIGHT, 0.24, 0.36, y - 0.4, y + 0.4, &DARK);
        self.disc([x, y + 0.19, z + 0.13], RIGHT, 0.135, &lens(flag::SIGNAL_WAIT));
        self.disc([x, y - 0.19, z + 0.13], RIGHT, 0.135, &lens(flag::SIGNAL_WALK));
    }
    /// A signal for the traffic with an arm over the lanes, which carries further signals.
    fn mast(&mut self, arm: f64, over_lanes: &[f64]) {
        self.tube([0.0, FOOT, 0.0], [0.0, 6.4, 0.0], 0.12, self.corners(8, 4), &STEEL);
        self.tube([0.0, 6.1, 0.0], [0.0, 6.55, arm], 0.08, self.corners(6, 3), &STEEL);
        if self.fine {
            self.block(MIDDLE, [0.42, 0.42], [FOOT, 0.5], &STEEL);
            self.tube([0.0, 5.2, 0.0], [0.0, 6.2, 1.4], 0.04, 4, &STEEL);
        }
        for &z in over_lanes {
            self.signal([0.02, 6.1, z], AHEAD);
        }
        self.signal([0.12, 3.35, 0.36], AHEAD);
        self.walk_signal([0.16, 2.35, 0.34]);
    }
    /// A small post with a signal for people, and a button to press.
    fn stand(&mut self) {
        self.tube([0.0, FOOT, 0.0], [0.0, 3.1, 0.0], 0.07, self.corners(6, 3), &STEEL);
        self.walk_signal([0.0, 2.7, 0.2]);
        if self.fine {
            self.block([0.0, 0.12], [0.2, 0.12], [1.05, 1.35], &YELLOW);
        }
    }

    /// A tall street lamp with an arm.
    fn lamp(&mut self) {
        let (n, k) = (self.corners(7, 4), self.corners(5, 3));
        self.tube([0.0, FOOT, 0.0], [0.0, 8.3, 0.0], 0.085, n, &STEEL);
        if self.fine {
            self.b.lathe(MIDDLE, &[[0.2, FOOT], [0.2, 0.7], [0.12, 1.0], [0.09, 1.1]], 8, &STEEL);
        }
        self.tube([0.0, 8.25, 0.0], [0.8, 8.95, 0.0], 0.06, k, &STEEL);
        self.tube([0.8, 8.95, 0.0], [2.2, 9.05, 0.0], 0.055, k, &STEEL);
        let head = [2.3, 0.0];
        if self.fine {
            self.b.lathe(head, &[[0.38, 9.0], [0.36, 9.08], [0.05, 9.24]], 9, &STEEL);
            self.b.lathe(head, &[[0.0, 8.7], [0.2, 8.76], [0.29, 8.9], [0.31, 9.0]], 9, &GLOW);
        } else {
            self.block(head, [0.7, 0.55], [9.0, 9.16], &STEEL);
            self.block(head, [0.5, 0.42], [8.78, 9.0], &GLOW);
        }
    }
    /// A blue flag along the road, between two rods on the lamp post.
    fn banner(&mut self) {
        for y in [7.2, 4.9] {
            self.tube([0.0, y, 0.1], [0.0, y, 1.15], 0.025, 3, &STEEL);
        }
        for side in [-1.0, 1.0] {
            let mut sheet = |x: f64, y: P2, z: P2, m: &Mat| {
                let [a, b, c, d] = [[x, y[0], z[0]], [x, y[0], z[1]], [x, y[1], z[1]], [x, y[1], z[0]]];
                self.b.quad(if side > 0.0 { [d, c, b, a] } else { [a, b, c, d] }, m);
            };
            sheet(side * 0.012, [4.9, 7.2], [0.18, 1.1], &BLUE);
            if self.fine {
                sheet(side * 0.024, [5.9, 6.5], [0.42, 0.86], &WHITE);
            }
        }
    }
    /// A lantern on a wire across a lane, which is 8.4 m wide.
    fn lantern(&mut self) {
        for side in [-1.0, 1.0] {
            self.tube([0.0, 5.7, side * 4.2], [0.0, 5.3, 0.0], 0.022, 3, &STEEL);
        }
        self.tube([0.0, 5.3, 0.0], [0.0, 5.0, 0.0], 0.03, 3, &STEEL);
        let n = self.corners(6, 4);
        self.b.lathe(MIDDLE, &[[0.0, 4.36], [0.17, 4.42], [0.26, 4.86]], n, &GLOW);
        self.b.lathe(MIDDLE, &[[0.34, 4.86], [0.06, 5.08]], n, &DARK);
    }
    /// A low lamp post for paths and quays.
    fn post(&mut self) {
        self.tube([0.0, FOOT, 0.0], [0.0, 3.35, 0.0], 0.055, self.corners(7, 4), &DARK);
        if self.fine {
            self.b.lathe(MIDDLE, &[[0.17, FOOT], [0.16, 0.35], [0.09, 0.6], [0.06, 0.7]], 8, &DARK);
        }
        let n = self.corners(6, 4);
        self.b.lathe(MIDDLE, &[[0.05, 3.3], [0.13, 3.4], [0.21, 3.85]], n, &GLOW);
        self.b.lathe(MIDDLE, &[[0.27, 3.85], [0.1, 4.05], [0.03, 4.18]], n, &DARK);
    }

    fn bench(&mut self) {
        if self.fine {
            for x in [-0.14, 0.02, 0.18] {
                self.block([x, 0.0], [0.13, 1.8], [0.46 - 0.05, 0.46], &WOOD);
            }
            for y in [0.7, 0.88] {
                self.block([-0.27, 0.0], [0.05, 1.8], [y - 0.06, y + 0.07], &WOOD);
            }
        } else {
            self.block([0.02, 0.0], [0.46, 1.8], [0.46 - 0.05, 0.46], &WOOD);
            self.block([-0.27, 0.0], [0.05, 1.8], [0.8 - 0.14, 0.8 + 0.07], &WOOD);
        }
        for z in [-0.7, 0.7] {
            self.block([0.0, z], [0.46, 0.06], [0.0, 0.42], &DARK);
            if self.fine {
                self.block([-0.26, z], [0.05, 0.05], [0.42, 0.95], &DARK);
            }
        }
    }
    /// A table with four chairs below a striped parasol.
    fn cafe(&mut self) {
        self.tube([0.0; 3], [0.0, 2.75, 0.0], 0.035, 4, &PALE);
        const RIBS: usize = 8;
        for i in 0..RIBS {
            let m = if i % 2 == 1 { WHITE } else { PAINT.flag(flag::CLOTH) };
            // both ends of a line round the parasol from this rib to the next
            let edge = |r: f64, y: f64| {
                [i, i + 1].map(|k| {
                    let a = k as f64 / RIBS as f64 * TAU;
                    [cos(a) * r, y, sin(a) * r]
                })
            };
            let ([a, b], [c, d]) = (edge(1.75, 2.2), edge(0.02, 2.78));
            self.b.quad([b, a, c, d], &m);
            let ([e, f], [g, h]) = (edge(1.75, 2.18), edge(0.02, 2.74));
            self.b.quad([e, f, h, g], &m);
            if self.fine {
                let [e, f] = edge(1.76, 2.0);
                self.b.quad([f, e, a, b], &m);
            }
        }
        if !self.fine {
            return self.block(MIDDLE, [1.6, 1.6], [0.42, 0.72], &WOOD);
        }
        self.b.lathe(MIDDLE, &[[0.5, 0.7], [0.52, 0.74], [0.0, 0.75]], 10, &WHITE);
        self.b.lathe(MIDDLE, &[[0.26, 0.0], [0.24, 0.05], [0.04, 0.08]], 8, &DARK);
        for i in 0..4 {
            let a = i as f64 / 4.0 * TAU + 0.4;
            self.chair([cos(a), sin(a)]);
        }
    }
    /// A chair that stands in direction u of the table.
    fn chair(&mut self, u: P2) {
        let c = u.map(|v| v * 0.95);
        self.b.cuboid(c, u, 0.4, 0.4, 0.42, 0.47, &WOOD);
        self.b.cuboid(u.map(|v| v * 1.15), u, 0.04, 0.4, 0.5, 0.88, &WOOD);
        for s in [-0.17, 0.17] {
            for t in [-0.17, 0.17] {
                let leg = [c[0] + u[0] * s - u[1] * t, c[1] + u[1] * s + u[0] * t];
                self.b.cuboid(leg, u, 0.04, 0.04, 0.0, 0.42, &DARK);
            }
        }
    }
    /// A shelter with a bench and a sign, on a base that shows only where the ground falls away from the road.
    fn bus_stop(&mut self) {
        self.block([0.0, 0.4], [1.8, 5.6], [-1.8, -0.06], &STONE);
        self.block(MIDDLE, [1.6, 4.4], [2.5, 2.64], &WHITE);
        for z in [-2.0, 2.0] {
            for x in [-0.62, 0.6] {
                self.tube([x, 0.0, z], [x, 2.5, z], 0.045, 4, &STEEL);
            }
        }
        let (x, z) = (-0.64, 1.95);
        self.b.both_sides([[x, 0.3, -z], [x, 0.3, z], [x, 2.3, z], [x, 2.3, -z]], &GLASS);
        let z = 2.02;
        self.b.both_sides([[-0.6, 0.35, z], [0.55, 0.35, z], [0.55, 2.25, z], [-0.6, 2.25, z]], &BLUE);
        self.block([-0.34, -0.2], [0.4, 2.6], [0.42, 0.48], &WOOD);
        let sign = [0.7, 3.0];
        self.tube(up(sign, 0.0), up(sign, 3.0), 0.045, 4, &STEEL);
        self.block(sign, [0.06, 0.62], [2.35, 3.0], &BLUE);
        if self.fine {
            self.block(sign, [0.075, 0.42], [2.62, 2.8], &WHITE);
        }
    }
    /// An eight-sided stall with a pointed roof.
    fn kiosk(&mut self) {
        let ring = |r: f64| ngon_turned(MIDDLE, r, r, 8, PI / 8.0);
        self.b.prism_top(&ring(1.55), 0.0, 0.95, &BLUE, &WHITE);
        self.b.walls(&ring(1.4), 0.95, 2.1, &LIT_ROOM);
        self.b.walls(&ring(1.6), 2.1, 2.5, &WHITE);
        self.b.loft(&ring(2.05), &ring(1.5), 2.35, 2.75, &PAINT);
        self.b.loft(&ring(1.62), &ring(0.1), 2.7, 3.7, &BLUE);
        self.b.lathe(MIDDLE, &[[0.09, 3.6], [0.14, 3.85], [0.0, 4.05]], 6, &WHITE);
    }
    fn bike(&mut self) {
        const SPOKES: usize = 8;
        for hub in [-0.52, 0.52] {
            let rim = |i: usize, r: f64| {
                let a = i as f64 / SPOKES as f64 * TAU;
                [hub + cos(a) * r, 0.34 + sin(a) * r, 0.0]
            };
            for i in 0..SPOKES {
                let q = [rim(i, 0.34), rim(i, 0.28), rim(i + 1, 0.28), rim(i + 1, 0.34)];
                self.b.quad(q, &DARK);
                self.b.quad([q[0], q[3], q[2], q[1]], &DARK);
            }
        }
        // hubs, pedals, saddle, steering head and handlebar
        let (rear, front, crank) = ([-0.52, 0.34], [0.52, 0.34], [-0.12, 0.34]);
        for (a, b) in [
            (rear, crank),
            (crank, [-0.22, 0.86]),
            (crank, [0.36, 0.8]),
            ([-0.2, 0.76], [0.36, 0.8]),
            (front, [0.34, 1.0]),
            (rear, [-0.2, 0.74]),
        ] {
            self.tube([a[0], a[1], 0.0], [b[0], b[1], 0.0], 0.022, 3, &PAINT);
        }
        self.block([-0.24, 0.0], [0.24, 0.12], [0.86, 0.92], &DARK);
        self.block([0.33, 0.0], [0.04, 0.5], [0.99, 1.03], &DARK);
    }
}

/// The glass of a lamp in a signal.
fn lens(lamp: u8) -> Mat {
    plain([90.0; 3]).flag(lamp).tone(160.0)
}
impl Builder {
    /// A thin sheet that is seen from both sides.
    fn both_sides(&mut self, q: [P3; 4], m: &Mat) {
        let [a, b, c, d] = q;
        self.quad(q, m);
        self.quad([d, c, b, a], m);
    }
}

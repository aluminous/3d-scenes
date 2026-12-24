//! Shapes of the things that move. Each lies round the origin; what moves forward points towards +x.

use crate::prelude::*;

const EAST: P2 = [1.0, 0.0];
const PANE: Mat = plain([34.0, 44.0, 56.0]).flag(flag::WARM).tone(130.0);

/// Side view of a railway car, half its length, and how far its walls are from the middle.
const HALF: f64 = 9.7;
const SIDE: f64 = 1.5;

/// A railway car; the first one of a train has a windscreen and headlights.
pub fn railway_car(first: bool) -> Buf {
    const DARK: Mat = plain([52.0, 56.0, 62.0]).tone(190.0);
    const LIGHT: Mat = plain([255.0, 244.0, 214.0]).flag(flag::HEAD).tone(252.0);
    let white = metal([238.0, 240.0, 242.0], 252.0);
    let blue = metal([24.0, 104.0, 190.0], 236.0).flag(flag::BLUE);
    let outline = [
        [-1.35, 0.7],
        [1.35, 0.7],
        [1.5, 1.3],
        [1.5, 3.0],
        [1.2, 3.7],
        [0.6, 3.95],
        [-0.6, 3.95],
        [-1.2, 3.7],
        [-1.5, 3.0],
        [-1.5, 1.3],
    ];
    single(|b| {
        b.sweep(&Path::new(vec![[-HALF, 0.0, 0.0], [HALF, 0.0, 0.0]]), &outline, &white);
        for s in [-1.0, 1.0] {
            let end = outline.map(|[z, y]| [s * HALF, y, z]);
            for w in end[1..].windows(2) {
                let [p, q] = if s > 0.0 { [w[1], w[0]] } else { [w[0], w[1]] };
                b.quad_n([end[0], p, q, q], &white, UNIT_UV, [s, 0.0, 0.0]);
            }
        }
        for s in [-1.0, 1.0] {
            b.cuboid([0.0, s * SIDE], EAST, 19.4, 0.06, 1.25, 1.62, &blue);
            for i in 0..6 {
                b.cuboid([-7.6 + f64::from(i) * 3.04, s * SIDE], EAST, 2.2, 0.08, 1.95, 2.95, &PANE);
            }
        }
        b.cuboid([-4.0, 0.0], EAST, 3.6, 1.7, 3.9, 4.3, &DARK);
        b.cuboid([4.0, 0.0], EAST, 3.6, 1.7, 3.9, 4.3, &DARK);
        b.cuboid([0.0, 0.0], EAST, 18.0, 2.0, 0.1, 0.75, &DARK);
        if first {
            b.cuboid([HALF + 0.05, 0.0], EAST, 0.1, 2.3, 2.0, 3.2, &PANE);
            b.cuboid([HALF + 0.05, 0.0], EAST, 0.1, 2.7, 1.2, 1.62, &blue);
            for s in [-1.0, 1.0] {
                b.cuboid([HALF + 0.08, s * 1.05], EAST, 0.12, 0.45, 1.0, 1.3, &LIGHT);
            }
        }
    })
}

/// A hot-air balloon with stripes in two colours, two gores each.
pub fn balloon(a: &Mat, c: &Mat) -> Buf {
    const GORES: usize = 16;
    const RINGS: usize = 12;
    const BASKET: Mat = plain([140.0, 96.0, 60.0]).tone(200.0);
    const ROPE: Mat = plain([90.0, 80.0, 70.0]);
    const FLAME: Mat = plain([255.0, 170.0, 80.0]).flag(flag::HEAD).tone(230.0);
    // radius and height of its rings
    let rings: [P2; RINGS + 1] = std::array::from_fn(|i| {
        let t = i as f64 / RINGS as f64;
        let r = if t < 0.45 {
            lerp(1.5, 9.6, pow(sin(t / 0.45 * PI / 2.0), 0.9))
        } else {
            9.6 * pow(cos((t - 0.45) / 0.55 * PI / 2.0), 0.62)
        };
        [r, -9.0 + 20.0 * t]
    });
    let angle = |k: f64| k / GORES as f64 * TAU;
    single(|b| {
        for i in 0..GORES {
            let (m, mid) = (if i / 2 % 2 == 1 { a } else { c }, angle(i as f64 + 0.5));
            let at = |k: usize, [r, y]: P2| [cos(angle(k as f64)) * r, y, sin(angle(k as f64)) * r];
            for ring in rings.windows(2) {
                let (low, high) = (ring[0], ring[1]);
                let (dr, dy) = (high[0] - low[0], high[1] - low[1]);
                let l = hypot(dy, dr);
                let out = [cos(mid) * dy / l, -dr / l, sin(mid) * dy / l];
                b.quad_n([at(i + 1, low), at(i, low), at(i, high), at(i + 1, high)], m, UNIT_UV, out);
            }
        }
        b.cuboid([0.0; 2], EAST, 2.2, 2.2, -14.0, -12.0, &BASKET);
        for x in [-1.0, 1.0] {
            for z in [-1.0, 1.0] {
                b.beam([x, -12.0, z], [x * 1.4, -8.6, z * 1.4], 0.1, &ROPE);
            }
        }
        b.cuboid([0.0; 2], EAST, 0.8, 0.8, -11.0, -10.2, &FLAME);
    })
}

/// The big wheel of radius r, upright in the plane of x and y, with coloured lamps along its rim.
pub fn big_wheel(r: f64) -> Buf {
    const PARTS: usize = 60;
    const STEEL: Mat = metal([240.0, 242.0, 244.0], 252.0);
    const HUES: [Rgb; 3] = [[60.0, 150.0, 255.0], [255.0, 90.0, 160.0], [255.0, 200.0, 80.0]];
    let at = |i: f64, r: f64, z: f64| {
        let a = i / PARTS as f64 * TAU;
        [cos(a) * r, sin(a) * r, z]
    };
    let inner = r - 4.5;
    single(|b| {
        for z in [-2.4, 2.4] {
            for i in (0..PARTS).map(|i| i as f64) {
                b.beam(at(i, r, z), at(i + 1.0, r, z), 0.8, &STEEL);
                b.beam(at(i, inner, z), at(i + 1.0, inner, z), 0.45, &STEEL);
                b.beam(at(i, r, z), at(i + 1.0, inner, z), 0.28, &STEEL);
            }
        }
        for i in (0..PARTS).step_by(2) {
            let (a, s) = (i as f64, if i % 4 == 0 { -1.0 } else { 1.0 });
            b.beam(at(a, r, -2.4), at(a, r, 2.4), 0.4, &STEEL);
            b.beam(at(0.0, 0.0, s * 3.0), at(a, inner, s * 2.4), 0.24, &STEEL);
        }
        for i in 0..PARTS * 2 {
            let lamp = plain(HUES[i / 4 % 3]).flag(flag::COLOUR).tone(238.0);
            for z in [-2.9, 2.9] {
                let [x, y, z] = at(i as f64 / 2.0, r - 1.6, z);
                b.cuboid([x, z], EAST, 0.8, 0.3, y - 0.4, y + 0.4, &lamp);
            }
        }
        b.beam([0.0, 0.0, -4.0], [0.0, 0.0, 4.0], 5.0, &STEEL);
    })
}
/// A cabin that hangs from the big wheel.
pub fn gondola() -> Buf {
    const GLASS: Mat = plain([60.0, 86.0, 108.0]).kind(kind::GLASSPANE).tone(190.0);
    const WHITE: Mat = plain([244.0, 245.0, 246.0]).tone(252.0);
    single(|b| {
        b.lathe([0.0; 2], &[[0.1, -4.6], [1.6, -4.4], [2.1, -3.6]], 10, &WHITE);
        b.lathe([0.0; 2], &[[2.1, -3.6], [2.2, -1.9]], 10, &GLASS);
        b.lathe([0.0; 2], &[[2.25, -1.9], [1.7, -0.9], [0.1, -0.6]], 10, &WHITE);
        b.beam([0.0, -0.8, 0.0], [0.0; 3], 0.4, &WHITE);
    })
}
/// A cabin that hangs from a rope.
pub fn rope_cabin() -> Buf {
    const GLASS: Mat = plain([44.0, 64.0, 82.0]).kind(kind::GLASSPANE).tone(170.0);
    const WHITE: Mat = plain([244.0, 246.0, 247.0]).tone(253.0);
    let blue = metal([28.0, 108.0, 186.0], 240.0).flag(flag::BLUE);
    let p = chamfer(&rect_poly([0.0; 2], EAST, 5.4, 4.0), 0.22);
    let roof = scale_poly(&p, 0.8);
    single(|b| {
        b.prism(&p, -8.6, -7.2, &blue);
        b.under(&p, -8.6, &blue);
        b.walls(&p, -7.2, -5.2, &GLASS);
        b.loft(&p, &roof, -5.2, -4.4, &WHITE);
        b.cap(&roof, -4.4, &WHITE);
        b.beam([0.0, -4.5, 0.0], [0.0, 0.2, 0.0], 0.4, &WHITE);
        b.cuboid([0.0; 2], EAST, 2.2, 0.6, 0.0, 0.6, &WHITE);
    })
}

/// A point of an arm that turns round the x axis: x, r metres out along the arm and w metres to its side.
fn on_arm(angle: f64) -> impl Fn(f64, f64, f64) -> P3 {
    let (c, s) = (cos(angle), sin(angle));
    move |x, r, w| [x, r * c - w * s, r * s + w * c]
}
/// Hub and blades of a wind turbine.
pub fn blades() -> Buf {
    const RED: Mat = plain([206.0, 66.0, 48.0]).tone(250.0);
    const LONG: f64 = 7.4;
    let white = metal([242.0, 244.0, 245.0], 254.0);
    let width = |r: f64| (0.9 + r * 0.14).min(1.6) * (1.0 - r / 52.0) + 0.35;
    single(|b| {
        b.beam([-0.4, 0.0, 0.0], [1.6, 0.0, 0.0], 2.8, &white);
        for k in 0..3 {
            let at = on_arm(f64::from(k) / 3.0 * TAU);
            for i in 0..6 {
                let r0 = 1.0 + f64::from(i) * LONG;
                let r1 = r0 + LONG;
                for o in [1.0, -1.0] {
                    let q = [
                        at(0.5 + o * 0.25, r0, -width(r0) * 0.5),
                        at(0.5 + o * 0.25, r1, -width(r1) * 0.5),
                        at(0.5 + o * 0.12, r1, width(r1) * 1.6),
                        at(0.5 + o * 0.12, r0, width(r0) * 1.6),
                    ];
                    b.face(&q, [o, 0.0, 0.0], if i == 4 { &RED } else { &white });
                }
            }
        }
    })
}
/// The four sails of a windmill: a lattice, and cloth on one side of each arm.
pub fn sails() -> Buf {
    const WHITE: Mat = plain([244.0, 242.0, 236.0]).tone(254.0);
    const CLOTH: Mat = plain([236.0, 228.0, 206.0]).tone(250.0);
    const RED: Mat = plain([196.0, 62.0, 44.0]);
    single(|b| {
        for k in 0..4 {
            let at = on_arm(f64::from(k) * PI / 2.0);
            b.beam(at(0.0, 0.0, 0.0), at(0.0, 14.0, 0.0), 0.42, &WHITE);
            for i in 0..9 {
                let r = 3.0 + f64::from(i) * 1.32;
                b.beam(at(0.05, r, -0.7), at(0.05, r, 2.3), 0.12, &WHITE);
            }
            for w in [0.8, 2.3] {
                b.beam(at(0.05, 3.0, w), at(0.05, 13.6, w), 0.14, &WHITE);
            }
            for o in [1.0, -1.0] {
                let q = [at(0.12, 3.2, 0.2), at(0.12, 13.4, 0.2), at(0.12, 13.4, 2.2), at(0.12, 3.2, 2.2)];
                b.face(&q, [o, 0.0, 0.0], &CLOTH);
            }
            b.beam(at(0.1, 12.6, -0.5), at(0.1, 13.8, -0.5), 0.5, &RED);
        }
        b.beam([-1.0, 0.0, 0.0], [0.9, 0.0, 0.0], 1.1, &RED);
    })
}

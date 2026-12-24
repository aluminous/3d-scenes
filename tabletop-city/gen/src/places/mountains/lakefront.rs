//! The two large houses at the lake: the hotel and the hall.

use super::*;
use crate::landmarks::{park_ground, Plot};

/// The grand hotel: walls of the ground floor and above it, trim, slates, copper, dark windows.
mod paint {
    use super::*;
    const CREAM: Rgb = [240.0, 224.0, 190.0];
    pub const ARCADE: Mat = mat(layer::ARCH, CREAM).seed(33.0).tone(251.0);
    pub const PLASTER: Mat = mat(layer::STUCCO, CREAM).seed(33.0).tone(251.0);
    pub const TRIM: Mat = mat(layer::STONE, [250.0, 246.0, 236.0]).tone(254.0);
    pub const SLATE: Mat = mat(layer::SEAM, [78.0, 100.0, 122.0]).tone(238.0);
    pub const COPPER: Mat = mat(layer::SEAM, pal::COPPER[1]).tone(248.0);
    pub const PANE: Mat = plain([54.0, 62.0, 72.0]).flag(flag::WARM).tone(130.0);
}
fn conservatory(tint: Rgb) -> Mat {
    plain(tint).kind(kind::GLASSPANE).flag(flag::WARM).tone(220.0).seed(1.0)
}

/// A long front with a domed middle, corner towers and steep slate roofs. It faces the water.
pub fn hotel(city: &mut City, cx: &Ctx, plot: &Plot) {
    step!("L_.hotel");
    use paint::*;
    let o = long_box(plot.p);
    let inland = |b: f64| {
        let [x, z] = Axes::new(o.c, o.u).at(0.0, b);
        cx.d.at(x, z)
    };
    let u = if inland(45.0) > inland(-45.0) { [-o.u[0], -o.u[1]] } else { o.u };
    // half its length, and how far its middle line lies behind that of the block
    let (f, half, z) = (Axes::new(o.c, u), (o.w * 0.88).min(168.0) / 2.0, -(o.d * 0.2).min(14.0));
    let hole = f.at(0.0, z);
    park_ground(city, cx, plot.p, 0.5, &[[hole[0], hole[1], half * 1.1, 32.0]]);
    let walk = city.mats.walk.tint([222.0, 206.0, 178.0]);
    city.g.at(o.c[0], o.c[1]).cap(&f.rect(-half * 0.9, half * 0.9, z + 12.0, z + 30.0), 0.52, &walk);
    city.b.at(o.c[0], o.c[1]);

    wing(city, &f, [-half + 12.0, half - 12.0], [z - 8.0, z + 8.0], 21.0);
    for s in [-1.0, 1.0] {
        let ends = if s > 0.0 { [half - 20.0, half] } else { [-half, -half + 20.0] };
        wing(city, &f, ends, [z - 11.0, z + 12.0], 24.6);
        for side in [-11.0, 12.0] {
            corner_tower(&mut city.b, f.at(s * half, z + side));
        }
    }
    wing(city, &f, [-16.0, 16.0], [z - 10.0, z + 15.0], 28.4);
    let b = &mut city.b;
    great_dome(b, f.at(0.0, z + 2.5));
    let hall = f.rect(-half * 0.72, half * 0.72, z + 15.0, z + 24.0);
    b.walls(&hall, 0.5, 5.2, &conservatory([120.0, 154.0, 166.0]));
    b.prism(&grow(&hall, 0.8), 5.2, 5.9, &TRIM);
    let pond = f.at(0.0, z + 40.0);
    if inside_poly(plot.p, pond[0], pond[1]) {
        b.prism(&ngon(pond, 9.0, 6.0, 24), 0.4, 1.3, &TRIM);
        city.ponds.push(Pool { p: ngon(pond, 8.2, 5.2, 24), y: Some(1.35) });
    }
    for s in [-1.0, 1.0] {
        for i in 0..6 {
            let [x, z] = f.at(s * (12.0 + i as f64 * 9.0), z + 34.0);
            city.tree(x, z, 0.5, CONIFER);
        }
    }
    city.view("hotel", "Grand hotel", up(o.c, 16.0), atan2(f.v[0], f.v[1]) + 0.45, 0.24, 300.0);
}
/// A wing from a0 to a1 and b0 to b1, h metres high to its eaves, with dormers on both sides of its roof.
fn wing(city: &mut City, f: &Axes, [a0, a1]: P2, [b0, b1]: P2, h: f64) {
    use paint::*;
    let (r, b) = (f.rect(a0, a1, b0, b1), &mut city.b);
    let ridge = grow(&r, -3.8);
    b.walls(&r, 0.4, 6.0, &ARCADE);
    b.ledge(&r, 5.6, 0.8, 0.7, &TRIM);
    b.walls(&r, 6.4, h, &PLASTER);
    b.ledge(&r, h - 0.7, 1.0, 1.0, &TRIM);
    b.loft(&grow(&r, 0.7), &ridge, h + 0.3, h + 7.6, &SLATE);
    b.cap(&ridge, h + 7.6, &mat(layer::GRAVEL, pal::ROOF[1]).tone(244.0));
    let n = round((a1 - a0) / 5.4).max(2.0) as usize;
    for i in 0..n {
        let a = lerp(a0, a1, (i as f64 + 0.5) / n as f64);
        for (edge, s) in [(b0, -1.0), (b1, 1.0)] {
            b.cuboid_top(f.at(a, edge - s * 1.1), f.u, 2.0, 2.0, h + 1.0, h + 4.2, &TRIM, &SLATE);
            b.cuboid(f.at(a, edge + s * 0.02), f.u, 1.3, 0.3, h + 1.7, h + 3.6, &PANE);
        }
    }
    city.top(r, h + 6.0);
}
fn corner_tower(b: &mut Builder, c: P2) {
    b.prism(&ngon(c, 3.9, 3.9, 14), 0.4, 29.0, &paint::PLASTER.round(1.0));
    let roof = [[4.6, 28.0], [4.7, 29.4], [3.9, 29.6], [3.6, 32.0], [2.0, 36.0], [0.6, 41.0], [0.06, 46.0]];
    b.lathe(c, &roof, 16, &paint::COPPER);
}
/// The dome over the middle, on a drum with windows, with a lantern on top.
fn great_dome(b: &mut Builder, c: P2) {
    b.lathe(c, &[[10.0, 35.0], [10.0, 40.0]], 28, &paint::TRIM);
    for i in 0..12 {
        let a = i as f64 / 12.0 * TAU;
        let u = [cos(a), sin(a)];
        b.cuboid([c[0] + u[0] * 9.9, c[1] + u[1] * 9.9], u, 0.6, 2.2, 36.0, 39.0, &paint::PANE);
    }
    let roof = [
        [10.9, 39.8],
        [10.9, 40.8],
        [10.0, 41.0],
        [9.6, 44.0],
        [7.6, 48.4],
        [4.4, 51.4],
        [2.0, 52.6],
        [2.0, 56.0],
        [2.6, 56.3],
        [0.8, 59.0],
        [0.08, 66.0],
    ];
    b.lathe(c, &roof, 28, &paint::COPPER);
}

/// A hall by the lake: a saddle-shaped timber roof on thin columns round a glass drum.
pub fn saddle(city: &mut City, _: &Ctx, plot: &Plot) {
    step!("L_.saddle");
    const N: usize = 56;
    const RINGS: usize = 7;
    let (c, o) = (plot.c, long_box(plot.p));
    let (f, long, deep) = (Axes::new(c, o.u), (o.w * 0.42).min(54.0), (o.d * 0.42).min(36.0));
    let (glass, white) = (conservatory([112.0, 150.0, 168.0]), metal([240.0, 242.0, 243.0], 254.0));
    let timber = plain([184.0, 134.0, 86.0]).flag(flag::WARM).tone(240.0);
    let roof = mat(layer::SEAM, [214.0, 220.0, 222.0]).tone(253.0);
    // a spot of the roof: r from 0 in the middle to 1 at the rim, i of N steps round, d metres above it
    let at = |r: f64, i: usize, d: f64| {
        let a = i as f64 / N as f64 * TAU;
        let (x, z) = (cos(a) * r, sin(a) * r);
        f.up(x * long, z * deep, 15.0 + 11.0 * x * x - 8.5 * z * z + d)
    };
    let walk = city.mats.walk.tint([214.0, 202.0, 180.0]).tone(248.0);
    city.g.at(c[0], c[1]).cap_any(&scale_poly(plot.p, 0.97), 0.45, &walk, 0.25);
    let b = city.b.at(c[0], c[1]);
    for i in 0..N {
        let u = i as f64 * 0.6;
        for j in 0..RINGS {
            let (r0, r1) = (j as f64 / RINGS as f64, (j + 1) as f64 / RINGS as f64);
            let sheet = |d: f64| [at(r0, i, d), at(r0, i + 1, d), at(r1, i + 1, d), at(r1, i, d)];
            b.face_uv(&sheet(0.0), [0.0, 1.0, 0.0], &roof, [u, r0 * 6.0, u + 0.6, r1 * 6.0]);
            b.face(&sheet(-1.3), [0.0, -1.0, 0.0], &timber);
        }
        let a = (i as f64 + 0.5) / N as f64 * TAU;
        let (x, z) = (cos(a) / long, sin(a) / deep);
        let out = [f.u[0] * x + f.v[0] * z, 0.0, f.u[1] * x + f.v[1] * z];
        b.face(&[at(1.0, i, -1.3), at(1.0, i + 1, -1.3), at(1.0, i + 1, 0.0), at(1.0, i, 0.0)], out, &white);
        let (p, q) = (at(0.8, i, -1.2), at(0.8, i + 1, -1.2));
        let pane = [[p[0], 0.5, p[2]], [q[0], 0.5, q[2]], q, p];
        b.face_uv(&pane, out, &glass, [i as f64, 0.0, (i + 1) as f64, 2.0]);
        if i % 2 == 0 {
            let foot = at(0.99, i, 0.0);
            b.beam([foot[0], 0.4, foot[2]], at(0.93, i, -1.2), 0.5, &white);
        }
    }
    // two trees at each end and on each side
    for quarter in [0, 2, 1, 3] {
        let a = (quarter * N / 4) as f64 / N as f64 * TAU;
        let (x, z) = (cos(a) * long * 1.13, sin(a) * deep * 1.2);
        for s in [-1.0, 1.0] {
            let [x, z] = if quarter % 2 == 0 { f.at(x, z + s * 15.0) } else { f.at(x + s * 12.0, z) };
            city.tree(x, z, 0.8, BROADLEAF);
        }
    }
    let round = ngon(c, 1.0, 1.0, 24).iter().map(|p| f.at((p[0] - c[0]) * long, (p[1] - c[1]) * deep)).collect();
    city.top(round, 15.0);
    city.view("hall", "Lakeside hall", up(c, 11.0), atan2(f.v[0], f.v[1]) + 0.55, 0.24, 210.0);
}

//! Church and market square.

use crate::landmarks::Plot;
use crate::prelude::*;

/// Keeps a plan on its plot. `spots` are its corners along and across u, at scale 1. Where some fall outside, it moves a
/// little, and only then shrinks. Returns its middle and its scale.
fn fit_plan(plot: &[P2], c: P2, u: P2, s: f64, spots: &[P2]) -> (P2, f64) {
    for k in [1.0, 0.94, 0.88, 0.82, 0.76, 0.7, 0.64] {
        for r in (0..16).step_by(2) {
            for i in 0..if r > 0 { 16 } else { 1 } {
                let (a, r) = (i as f64 / 16.0 * TAU, r as f64);
                let f = Axes::new([c[0] + cos(a) * r, c[1] + sin(a) * r], u);
                let fits = |p: &P2| {
                    let q = f.at(p[0] * s * k, p[1] * s * k);
                    inside_poly(plot, q[0], q[1])
                };
                if spots.iter().all(fits) {
                    return (f.o, s * k);
                }
            }
        }
    }
    (c, s)
}
/// Clock faces on the four sides of a square tower: `out` from its middle, `size` wide, between two heights.
pub(super) fn clock_faces(b: &mut Builder, f: &Axes, out: f64, size: f64, [y0, y1]: P2) {
    let white = plain([250.0, 244.0, 226.0]).flag(flag::HEAD).tone(252.0);
    for s in [-out, out] {
        b.cuboid(f.at(s, 0.0), f.u, 0.3, size, y0, y1, &white);
    }
    for s in [-out, out] {
        b.cuboid(f.at(0.0, s), f.u, size, 0.3, y0, y1, &white);
    }
}

/// Where a church stands, how large it is, and what it is made of.
struct Church {
    f: Axes,
    s: f64,
    wall: Mat,
    trim: Mat,
    roof: Mat,
}
/// A parish church: a long nave with aisles and a transept, and a tall spire in stages.
pub fn church(city: &mut City, _: &Ctx, plot: &Plot) {
    step!("L_.church");
    const CORNERS: [P2; 13] = [
        [-27.6, -5.6],
        [-27.6, 5.6],
        [-14.0, -13.4],
        [-14.0, 13.4],
        [6.0, -18.0],
        [18.0, -18.0],
        [18.0, 18.0],
        [6.0, 18.0],
        [30.0, 13.4],
        [30.0, -13.4],
        [37.0, 4.0],
        [37.0, -4.0],
        [38.6, 0.0],
    ];
    let (b, c, ground) = (long_box(plot.p), plot.c, scale_poly(plot.p, 0.97));
    let usual = clamp((b.w * 0.9 / 78.0).min(b.d * 0.86 / 40.0), 0.55, 1.25);
    let (mid, s) = fit_plan(&ground, c, b.u, usual, &CORNERS);
    let paving = city.mats.walk.tint([196.0, 176.0, 150.0]).tone(246.0);
    city.at(c);
    city.g.cap_any(&ground, 0.45, &paving, 0.25);

    let (stone, copper) = if city.rng.chance(0.5) {
        ([176.0, 112.0, 84.0], pal::COPPER[0])
    } else {
        ([214.0, 204.0, 184.0], [92.0, 98.0, 108.0])
    };
    let wall = mat(layer::ARCH, stone).seed(city.rng.int(0, 255) as f64).tone(246.0);
    let church = Church {
        f: Axes::new(mid, b.u),
        s,
        wall,
        trim: wall.layer(layer::STONE).tint([222.0, 212.0, 192.0]).tone(252.0),
        roof: mat(layer::SEAM, copper),
    };
    let tall = plot.site.and_then(|s| s.wish.tall).unwrap_or_else(|| city.rng.range(0.8, 1.05));
    church.nave(&mut city.b);
    let (tower, top) = church.tower(&mut city.b, tall);
    city.top(church.part(-28.0, 36.0, 24.0), 18.0 * s);
    city.top(tower, top);

    let room = |f: &Axes, s: f64, m: f64| grow(&f.rect(-30.0 * s, 40.0 * s, -18.0 * s, 18.0 * s), m);
    let (planned, built) = (room(&Axes::new(c, b.u), usual, 4.0), room(&church.f, s, 1.0));
    let edge = scale_poly(plot.p, 0.93);
    for i in 0..26 {
        let a = i as f64 / 26.0 * TAU;
        let (x, z) = (c[0] + cos(a) * b.w * 0.46 * 0.98, c[1] + sin(a) * b.d * 0.46 * 0.98);
        if !inside_poly(&planned, x, z) && inside_poly(&edge, x, z) {
            // a size also for trees that the church stands in the way of, so that all that follows stays as it is
            let size = city.rng.range(0.6, 0.9);
            if !inside_poly(&built, x, z) {
                city.tree(x, z, size, BROADLEAF);
            }
        }
    }
    if !city.views.contains_key("church") {
        city.view("church", "Church", [c[0], 30.0, c[1]], -0.5, 0.34, 270.0);
    }
}
impl Church {
    /// A piece of the plan: from … to along the nave, and its width, at scale 1.
    fn part(&self, a0: f64, a1: f64, w: f64) -> Vec<P2> {
        let s = self.s;
        self.f.rect(a0 * s, a1 * s, -w / 2.0 * s, w / 2.0 * s)
    }
    /// The nave with its aisles, transept, choir and buttresses.
    fn nave(&self, b: &mut Builder) {
        let Self { f, s, wall, trim, roof } = self;
        let aisles = self.part(-14.0, 30.0, 25.0);
        b.walls(&aisles, 0.4, 8.0 * s, wall);
        b.loft(&aisles, &self.part(-14.0, 30.0, 13.0), 8.0 * s, 12.0 * s, roof);
        let nave = self.part(-16.0, 32.0, 13.0);
        b.walls(&nave, 0.4, 17.0 * s, wall);
        b.ledge(&nave, 17.0 * s - 0.6, 0.6, 0.5, trim);
        b.gable(f.at(8.0 * s, 0.0), f.u, 48.0 * s, 13.0 * s, f.u, 17.0 * s, trim, roof);
        b.walls(&self.part(6.0, 18.0, 36.0), 0.4, 17.0 * s, wall);
        b.gable(f.at(12.0 * s, 0.0), f.v, 36.0 * s, 12.0 * s, f.v, 17.0 * s, trim, roof);
        let choir = ngon(f.at(32.0 * s, 0.0), 6.5 * s, 6.5 * s, 10);
        b.walls(&choir, 0.4, 16.0 * s, wall);
        b.loft(&choir, &scale_poly(&choir, 0.04), 16.0 * s, 23.0 * s, roof);
        for i in 0..6 {
            for side in [-13.2, 13.2] {
                b.cuboid(f.at((-12.0 + i as f64 * 7.6) * s, side * s), f.u, 1.2, 1.8, 0.4, 7.0 * s, trim);
            }
        }
    }
    /// The tower with its spire, `tall` times as high as usual. Returns its plan, and how high the spire begins.
    fn tower(&self, b: &mut Builder, tall: f64) -> (Vec<P2>, f64) {
        let (s, u) = (self.s, self.f.u);
        let (c, w, mut y) = (self.f.at(-22.0 * s, 0.0), 11.0 * s, 40.0 * s * tall);
        let foot = rect_poly(c, u, w, w);
        b.walls(&foot, 0.4, y, &self.wall);
        for k in [0.33, 0.66, 1.0] {
            b.ledge(&foot, y * k - 0.8, 1.0, 0.8, &self.trim);
        }
        clock_faces(b, &Axes::new(c, u), w * 0.505, 4.4 * s, [y - 7.4 * s, y - 2.8 * s]);
        // two smaller storeys with eight openings each
        let dark = plain([44.0, 48.0, 54.0]).tone(110.0);
        for (k, h) in [(0.78, 11.0), (0.52, 8.0)] {
            let p = ngon(c, w * k * 0.56, w * k * 0.56, 8);
            b.walls(&p, y, y + h * s, &self.trim);
            for i in 0..8 {
                let (a, e) = (p[i], p[(i + 1) % 8]);
                b.cuboid(mid(a, e), unit(a, e), w * k * 0.2, 0.3, y + 1.4 * s, y + (h - 2.0) * s, &dark);
            }
            y += h * s;
            b.ledge(&p, y - 0.6, 0.8, 0.9, &self.trim);
        }
        let spire = [
            [w * 0.33, y],
            [w * 0.36, y + 2.0 * s],
            [w * 0.2, y + 5.0 * s],
            [w * 0.1, y + 9.0 * s],
            [w * 0.05, y + 22.0 * s],
            [0.08, y + 32.0 * s],
        ];
        b.lathe(c, &spire, 10, &self.roof);
        b.beam(up(c, y + 30.0 * s), up(c, y + 36.0 * s), 0.3, &metal([226.0, 206.0, 150.0], 252.0));
        (foot, y)
    }
}

/// A market square: rows of striped stalls, and a town hall along one side.
pub fn market(city: &mut City, _: &Ctx, plot: &Plot) {
    step!("L_.market");
    let (b, c) = (fit_rect(plot.p), plot.c);
    let paving = city.mats.walk.tint([206.0, 186.0, 156.0]).tone(248.0);
    city.at(c);
    city.g.cap_any(&scale_poly(plot.p, 0.97), 0.45, &paving, 0.25);
    let f = Axes::new(b.c, b.u);
    let (w, d, back) = (b.w * 0.9, (b.d * 0.3).min(24.0), -b.d * 0.5);
    town_hall(city, &Axes::new(f.at(0.0, back + d * 0.62), b.u), w, d);
    let edge = scale_poly(plot.p, 0.9);
    // short enough not to reach into the next one of the row
    let fit = ((w / 9.4 - 0.5) / 6.4).min(1.0);
    for i in 0..9 {
        for j in 0..4 {
            let p = f.at((i as f64 - 4.0) * w / 9.4, back + d * 1.24 + 9.0 + j as f64 * 10.5);
            if inside_poly(&edge, p[0], p[1]) && !city.rng.chance(0.14) {
                stall(city, &Axes::new(p, b.u), fit);
            }
        }
    }
    let az = atan2(f.v[0], f.v[1]) + 0.4;
    city.view("market", "Market square", [c[0], 12.0, c[1]], az, 0.4, 270.0);
}
/// A town hall, w by d, with stepped gables, dormers and a clock tower. `f` stands in its middle.
fn town_hall(city: &mut City, f: &Axes, w: f64, d: f64) {
    let wall = mat(layer::ARCH, [192.0, 132.0, 96.0]).seed(21.0).tone(248.0);
    let trim = mat(layer::STONE, [230.0, 220.0, 200.0]).tone(253.0);
    let roof = mat(layer::SEAM, pal::COPPER[0]);
    let (hall, tower) = (rect_poly(f.o, f.u, w, d), rect_poly(f.o, f.u, 9.0, 9.0));
    let b = &mut city.b;
    b.walls(&hall, 0.4, 20.0, &wall);
    for y in [7.0, 13.6, 19.4] {
        b.ledge(&hall, y, 0.8, 0.7, &trim);
    }
    b.loft(&grow(&hall, 0.6), &rect_poly(f.o, f.u, w - 7.0, 1.0), 20.2, 32.0, &roof);
    for (s, wide) in [(-1.0, 10.0), (0.0, 15.0), (1.0, 10.0)] {
        let c = f.at(s * w * 0.36, d / 2.0 + 0.3);
        b.cuboid(c, f.u, wide, 1.6, 0.4, 21.1, &wall.tint([206.0, 150.0, 112.0]));
        for k in 1..6 {
            let k = k as f64;
            b.cuboid(c, f.u, wide * (1.0 - k * 0.16), 1.6, 19.0 + k * 2.1, 21.1 + k * 2.1, &trim);
        }
    }
    for i in 0..7 {
        for s in [-1.0, 1.0] {
            let c = f.at((i as f64 - 3.0) * w / 7.6, s * d * 0.26);
            b.cuboid_top(c, f.u, 2.2, 3.0, 21.0, 26.0, &trim, &roof);
        }
    }
    b.walls(&tower, 20.0, 50.0, &wall.layer(layer::MASONRY));
    b.ledge(&tower, 49.0, 1.2, 1.0, &trim);
    clock_faces(b, f, 4.6, 5.0, [42.0, 47.0]);
    b.walls(&ngon(f.o, 3.8, 3.8, 8), 50.0, 58.0, &trim);
    let helm = [[4.2, 58.0], [4.0, 60.0], [2.2, 63.0], [2.4, 65.0], [0.8, 68.0], [0.08, 80.0]];
    b.lathe(f.o, &helm, 12, &roof);
    city.top(hall, 26.0);
    city.top(tower, 60.0);
}
/// A market stall under a striped cloth, 6.4 m long at `fit` 1.
fn stall(city: &mut City, f: &Axes, fit: f64) {
    /// height of the lower edges of the cloth
    const EAVES: f64 = 2.6;
    const CLOTH: [Mat; 4] = [
        plain([196.0, 58.0, 46.0]).tone(246.0),
        plain([40.0, 112.0, 178.0]).flag(flag::BLUE).tone(246.0),
        plain([236.0, 184.0, 72.0]).tone(246.0),
        plain([70.0, 130.0, 96.0]).tone(246.0),
    ];
    let (cloth, white, b) = (city.rng.pick(&CLOTH), plain([244.0, 242.0, 236.0]).tone(254.0), &mut city.b);
    b.cuboid(f.o, f.u, 5.4 * fit, 2.4, 0.45, 1.3, &plain([176.0, 142.0, 98.0]));
    for i in 0..5 {
        let (a0, a1) = (fit * (-3.2 + i as f64 * 1.28), fit * (-1.92 + i as f64 * 1.28));
        for side in [-2.3, 2.3] {
            let strip =
                [f.up(a0, 0.0, EAVES + 1.0), f.up(a1, 0.0, EAVES + 1.0), f.up(a1, side, EAVES), f.up(a0, side, EAVES)];
            b.face(&strip, [0.0, 1.0, 0.0], if i % 2 == 1 { &white } else { &cloth });
        }
    }
    for a in [-3.0 * fit, 3.0 * fit] {
        for side in [-2.0, 2.0] {
            b.beam(f.up(a, side, 0.45), f.up(a, side, EAVES + 0.1), 0.14, &white);
        }
    }
}

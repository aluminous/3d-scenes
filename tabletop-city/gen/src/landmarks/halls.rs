//! Large buildings and works that stand in a park: the big wheel, the stadium, the city hall.

use super::*;

/// The big wheel: its stand and the hall below it. The wheel turns, so it is drawn on its own.
pub fn wheel(city: &mut City, cx: &Ctx, plot: &Plot) {
    step!("L_.wheel");
    const R: f64 = 58.0;
    const HUB: f64 = R + 9.0;
    const TURNED: f64 = 0.62;
    let c = plot.c;
    park_ground(city, cx, plot.p, 0.45, &[[c[0], c[1], 34.0, 60.0]]);
    let f = Axes::new(c, [cos(TURNED), sin(TURNED)]);
    city.wheel = Some(Wheel { c: up(c, HUB), r: R, u: f.u, v: f.v, n: 30 });

    let steel = metal([238.0, 240.0, 242.0], 252.0);
    let shop = mat(layer::SHOP, pal::WHITE[0]).seed(4.0);
    let b = city.b.at(c[0], c[1]);
    b.cuboid(c, f.u, 62.0, 30.0, 0.4, 1.6, &conc().tone(246.0));
    b.cuboid_top(c, f.u, 26.0, 20.0, 1.6, 6.5, &shop, &mat(layer::STONE, pal::WHITE[0]));
    for s in [-1.0, 1.0] {
        for a in [-27.0, 27.0] {
            b.beam(f.up(a, s * 13.0, 1.0), f.up(0.0, s * 5.0, HUB), 1.9, &steel);
        }
        b.beam(f.up(-14.0, s * 9.2, HUB * 0.52), f.up(14.0, s * 9.2, HUB * 0.52), 0.9, &steel);
    }
    b.beam(f.up(0.0, -7.0, HUB), f.up(0.0, 7.0, HUB), 3.0, &steel);
    city.top(ngon_turned(c, 40.0, 12.0, 12, TURNED), 30.0);
    city.view("wheel", "Ferris wheel", up(c, 48.0), -0.45, 0.21, 350.0);
}

/// The oval outlines of a stadium: k is their size compared with that of its outer wall.
struct Oval {
    f: Axes,
    size: f64,
}
impl Oval {
    const N: usize = 64;
    fn at(&self, k: f64) -> Vec<P2> {
        self.with(k, Self::N)
    }
    fn with(&self, k: f64, corners: usize) -> Vec<P2> {
        let ring = ngon([0.0; 2], 98.0 * k * self.size, 80.0 * k * self.size, corners);
        ring.into_iter().map(|q| self.f.at(q[0], q[1])).collect()
    }
    /// A wall from outline k0 at height y0 up to outline k1 at height y1.
    fn wall(&self, b: &mut Builder, (k0, y0): (f64, f64), (k1, y1): (f64, f64), m: &Mat) {
        let (p, q) = (self.at(k0), self.at(k1));
        for i in 0..Self::N {
            b.quad_uv(side_of(&p, y0, &q, y1, i), m, [0.0, 0.0, 1.0, 2.0]);
        }
    }
}
/// Side number i of the walls between two outlines, seen from outside.
fn side_of(p: &[P2], y0: f64, q: &[P2], y1: f64, i: usize) -> [P3; 4] {
    let j = (i + 1) % p.len();
    [up(p[j], y0), up(p[i], y0), up(q[i], y1), up(q[j], y1)]
}
/// An oval stadium: stands, outer wall and a roof held by cables.
pub fn stadium(city: &mut City, cx: &Ctx, plot: &Plot) {
    step!("L_.stadium");
    let c = plot.c;
    park_ground(city, cx, plot.p, 0.55, &[[c[0], c[1], 122.0, 104.0]]);
    let r = fit_rect(plot.p);
    let size = (r.w / 2.0 / 100.0).min(r.d / 2.0 / 82.0).min(1.15) * 0.97;
    let oval = Oval { f: Axes::new(c, r.u), size };
    city.g.cap(&oval.at(1.12), 0.55, &city.mats.walk);
    let y = 0.55 + city.g.yo;
    city.walk(oval.with(1.065, 40).into_iter().map(|q| up(q, y)).collect(), 1.6, WalkKind::Plaza, true);

    let b = city.b.at(c[0], c[1]);
    stands(b, &oval);
    outer_wall(b, &oval);
    stadium_roof(b, &oval);
    city.top(oval.at(1.0), 26.0);
    city.view("stadium", "Stadium", up(c, 10.0), 0.7, 0.62, 400.0);
}
/// The pitch and nine rows of seats round it.
fn stands(b: &mut Builder, oval: &Oval) {
    let grass = mat(layer::GRASS, [92.0, 146.0, 62.0]).tone(226.0);
    b.cap_scaled(&oval.at(0.6), 0.7, &grass, 0.12);
    let (w, d) = (62.0 * oval.size, 40.0 * oval.size);
    let q = rect_poly(oval.f.o, oval.f.u, w * 1.55, d * 1.6);
    let field = [3, 2, 1, 0].map(|i| up(q[i], 0.85));
    b.quad_uv(field, &grass.kind(kind::PITCH), [-52.0, -34.0, 52.0, 34.0]);

    let (blue, white) = (plain([60.0, 108.0, 176.0]).tone(214.0), plain([226.0; 3]).tone(250.0));
    for i in 0..9 {
        let k = 0.61 + i as f64 * 0.026;
        let y = 2.0 + i as f64 * 1.7;
        let seats = if i % 3 == 2 { white } else { blue };
        oval.wall(b, (k, y - 1.7), (k, y), &seats);
        b.ring(&oval.at(k + 0.026), &oval.at(k), y, &seats);
    }
    oval.wall(b, (0.845, 15.0), (0.86, 21.0), &WHITE);
    b.ring(&oval.at(0.93), &oval.at(0.86), 21.0, &WHITE);
}
/// The facade, which leans inwards, with a buttress at every other corner.
fn outer_wall(b: &mut Builder, oval: &Oval) {
    let (foot, top, eaves) = (oval.at(1.0), oval.at(0.97), oval.at(1.01));
    let piers = mat(layer::PIERS, pal::WHITE[0]).seed(9.0).tone(250.0);
    for i in 0..Oval::N {
        b.quad_uv(side_of(&foot, 0.5, &top, 27.0, i), &piers, [0.0, 0.0, 2.0, 5.0]);
        if i % 2 == 0 {
            b.beam(up(foot[i], 0.5), up(eaves[i], 34.0), 1.4, &WHITE);
        }
    }
}
/// A ring of a roof that slopes down towards the pitch.
fn stadium_roof(b: &mut Builder, oval: &Oval) {
    let (p, q) = (oval.at(1.01), oval.at(0.7));
    let sheet = mat(layer::SEAM, [226.0, 230.0, 232.0]).tone(252.0);
    oval.wall(b, (1.01, 33.6), (1.01, 34.8), &WHITE);
    for i in 0..Oval::N {
        b.quad_uv(side_of(&p, 34.8, &q, 30.0, i), &sheet, [0.0, 0.0, 2.0, 6.0]);
        // seen from below
        let side = side_of(&p, 33.6, &q, 29.4, i);
        b.quad([1, 0, 3, 2].map(|k| side[k]), &WHITE);
        if i % 4 == 0 {
            b.beam(up(p[i], 42.0), up(q[i], 31.0), 0.5, &WHITE);
            b.beam(up(p[i], 33.0), up(p[i], 42.5), 0.8, &WHITE);
        }
    }
    oval.wall(b, (0.7, 29.4), (0.7, 30.4), &WHITE);
}

/// The city hall: a dome over the middle, two wings with columns, and a tower at each end.
pub fn dome(city: &mut City, cx: &Ctx, plot: &Plot) {
    step!("L_.dome");
    let c = plot.c;
    park_ground(city, cx, plot.p, 0.7, &[[c[0], c[1], 62.0, 40.0]]);
    let r = fit_rect(plot.p);
    let hall = Hall { c, u: r.u, s: (r.w / 120.0).min(r.d / 62.0).min(1.1) };
    let b = city.b.at(c[0], c[1]);
    hall.wings(b);
    hall.colonnades(b);
    hall.dome(b);
    for end in [-1.0, 1.0] {
        hall.tower(b, hall.at(end * 47.0, 0.0));
    }
    city.top(hall.rect(c, 100.0, 40.0), 24.0);
    city.view("dome", "City hall", up(c, 22.0), 0.35, 0.42, 250.0);
}
/// The city hall while it is built: centre, direction, and how large it is compared with the drawing.
struct Hall {
    c: P2,
    u: P2,
    s: f64,
}
impl Hall {
    const STONE: Mat = mat(layer::STONE, pal::STONE[2]).tone(250.0);
    const ARCHES: Mat = mat(layer::ARCH, pal::STONE[2]).seed(11.0).tone(248.0);
    const COPPER: Mat = mat(layer::SEAM, pal::COPPER[1]).tone(248.0);

    fn at(&self, a: f64, d: f64) -> P2 {
        let Self { c, u, s } = self;
        [c[0] + u[0] * a * s - u[1] * d * s, c[1] + u[1] * a * s + u[0] * d * s]
    }
    fn rect(&self, c: P2, w: f64, d: f64) -> Vec<P2> {
        rect_poly(c, self.u, w * self.s, d * self.s)
    }
    fn wings(&self, b: &mut Builder) {
        let (stone, arches) = (Self::STONE, Self::ARCHES);
        b.prism(&self.rect(self.c, 104.0, 44.0), 0.4, 2.4, &stone);
        let middle = self.rect(self.c, 34.0, 36.0);
        b.prism_top(&middle, 2.4, 26.0, &arches, &stone);
        for side in [-32.0, 32.0] {
            let p = self.at(side, 0.0);
            let wing = self.rect(p, 32.0, 26.0);
            b.prism_top(&wing, 2.4, 18.0, &arches, &stone);
            b.ledge(&wing, 17.0, 1.0, 0.8, &stone);
            b.prism_top(&self.rect(p, 22.0, 16.0), 18.0, 21.0, &stone, &Self::COPPER.tint(pal::COPPER[0]));
        }
        b.ledge(&middle, 25.0, 1.2, 1.0, &stone);
    }
    /// Columns before both fronts, with steps that lead up to them.
    fn colonnades(&self, b: &mut Builder) {
        let stone = Self::STONE;
        for side in [-1.0, 1.0] {
            for i in 0..8 {
                let p = self.at(-14.0 + i as f64 * 4.0, side * 21.0);
                b.lathe(p, &[[1.1, 2.4], [0.95, 3.4], [0.8, 18.0], [1.2, 19.0]], 8, &stone);
            }
            b.prism(&self.rect(self.at(0.0, side * 20.5), 32.0, 5.5), 19.0, 21.5, &stone);
            for i in 0..6 {
                let i = i as f64;
                let step = self.rect(self.at(0.0, side * (24.0 + i * 1.1)), 30.0, 1.2);
                b.prism(&step, 0.4, 2.4 - i * 0.33, &stone);
            }
        }
    }
    /// The dome on its drum, with columns round it and a lantern on top.
    fn dome(&self, b: &mut Builder) {
        let (c, stone) = (self.c, Self::STONE);
        let drum = [[13.5, 26.0], [13.5, 28.0], [12.4, 28.0], [12.4, 39.0], [13.6, 39.6], [13.6, 41.0], [12.2, 41.05]];
        b.lathe(c, &drum, 32, &stone);
        for i in 0..20 {
            let a = i as f64 / 20.0 * TAU;
            b.beam(on_circle(c, a, 13.2, 28.0), on_circle(c, a, 13.2, 39.4), 0.8, &stone);
        }
        let shell: Vec<P2> = (0..=12)
            .map(|i| {
                let a = i as f64 / 12.0 * PI / 2.0;
                [(cos(a) * 12.4).max(1.6), 41.0 + sin(a) * 14.5]
            })
            .collect();
        b.lathe(c, &shell, 32, &Self::COPPER.tone(250.0).ur(0.5));
        b.lathe(c, &[[2.2, 55.0], [2.2, 59.5], [2.7, 60.0], [0.3, 64.0], [0.1, 70.0]], 12, &stone);
    }
    /// A clock tower.
    fn tower(&self, b: &mut Builder, c: P2) {
        let (u, s, stone) = (self.u, self.s, Self::STONE);
        let shaft = self.rect(c, 9.5, 9.5);
        b.walls(&shaft, 0.4, 34.0, &Self::ARCHES);
        b.ledge(&shaft, 33.0, 1.0, 0.8, &stone);
        let belfry = self.rect(c, 7.6, 7.6);
        b.prism(&belfry, 34.0, 41.0, &Self::ARCHES.layer(layer::STONE));
        let clock = plain([250.0, 244.0, 226.0]).flag(flag::HEAD).tone(252.0);
        for (out, w, d) in [(u, 0.2, 4.6 * s), ([-u[1], u[0]], 4.6 * s, 0.2)] {
            for side in [-1.0, 1.0] {
                let o = [c[0] + out[0] * side * 3.86 * s, c[1] + out[1] * side * 3.86 * s];
                b.cuboid(o, u, w, d, 35.2, 39.8, &clock);
            }
        }
        b.ledge(&belfry, 40.4, 0.7, 0.7, &stone);
        b.loft(&self.rect(c, 8.6, 8.6), &rect_poly(c, u, 0.3, 0.3), 41.1, 54.0, &Self::COPPER);
    }
}

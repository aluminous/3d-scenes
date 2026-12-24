//! The water garden at the foot of a hill.

use crate::landmarks::Plot;
use crate::prelude::*;

/// Number of terraces.
const N: usize = 7;
const STONE: Mat = mat(layer::STONE, pal::STONE[2]).seed(4.0).tone(250.0);
const WATER: Mat = plain([148.0, 206.0, 240.0]).flag(flag::BLUE).tone(244.0);
const HEDGE: Mat = plain([72.0, 108.0, 52.0]).tone(226.0);
const BLOOM: [Rgb; 5] =
    [[220.0, 92.0, 130.0], [240.0, 240.0, 242.0], [154.0, 100.0, 194.0], [240.0, 194.0, 74.0], [222.0, 66.0, 62.0]];

/// Terraces that step down the slope: a chain of pools in the middle, stairs and flower beds beside it, and a temple
/// at the top.
pub fn cascade(city: &mut City, _cx: &Ctx, plot: &Plot) {
    step!("L_.cascade");
    let (c, Some(gf)) = (plot.c, plot.gf) else { return };
    let garden = Garden::new(plot.p, c, gf);
    city.at(c);
    for i in 0..N {
        garden.terrace(city, i);
    }
    garden.temple(&mut city.b);
    let u = garden.f.u;
    city.view("cascade", "Water garden", up(c, gf(c[0], c[1]) + 3.0), atan2(u[0], u[1]) + 0.35, 0.46, 185.0);
}

struct Garden<'a> {
    /// from its middle: down the slope, and across it
    f: Axes,
    /// its length down the slope, and its width
    la: f64,
    lb: f64,
    gf: Slope<'a>,
}
/// One terrace.
#[derive(Clone, Copy)]
struct Step {
    /// where it begins and ends down the slope
    a0: f64,
    a1: f64,
    y: f64,
    /// height of the next one
    next: f64,
}
impl<'a> Garden<'a> {
    fn new(p: &[P2], c: P2, gf: Slope<'a>) -> Self {
        let (fit, e) = (fit_rect(p), 6.0);
        let g = [gf(c[0] + e, c[1]) - gf(c[0] - e, c[1]), gf(c[0], c[1] + e) - gf(c[0], c[1] - e)];
        let up = |u: P2| g[0] * u[0] + g[1] * u[1];
        let v = [-fit.u[1], fit.u[0]];
        let (u, la, lb) = if up(fit.u).abs() > up(v).abs() { (fit.u, fit.w, fit.d) } else { (v, fit.d, fit.w) };
        let u = if up(u) > 0.0 { [-u[0], -u[1]] } else { u };
        Self { f: Axes::new(fit.c, u), la: la * 0.95, lb: lb * 0.95, gf }
    }
    fn ground(&self, a: f64, b: f64) -> f64 {
        let p = self.f.at(a, b);
        (self.gf)(p[0], p[1])
    }
    /// Height of a terrace.
    fn level(&self, i: usize) -> f64 {
        let a = (-0.5 + (i as f64 + 0.35) / N as f64) * self.la;
        [-0.5, 0.0, 0.5].map(|k| self.ground(a, k * self.lb)).into_iter().fold(f64::NEG_INFINITY, f64::max)
    }
    fn terrace(&self, city: &mut City, i: usize) {
        let (f, half) = (&self.f, self.lb / 2.0);
        let a0 = (-0.5 + i as f64 / N as f64) * self.la;
        let last = i == N - 1;
        let next = if last { self.ground(self.la / 2.0, 0.0) } else { self.level(i + 1) };
        let t = Step { a0, a1: a0 + self.la / N as f64, y: self.level(i), next };
        let Step { a1, y, .. } = t;

        let low = next.min(self.ground(a1, -half)).min(self.ground(a1, half));
        let (grass, walk) = (city.mats.grass, city.mats.walk);
        let outline = f.rect(a0, a1, -half, half);
        city.b.walls(&outline, low - 3.0, y + 0.5, &STONE);
        city.g.cap(&outline, y + 0.5, &grass);
        city.g.cap(&f.rect(a0 + 0.3, a1 - 0.3, -13.0, 13.0), y + 0.56, &walk);
        city.b.cuboid(f.at(a1 - 0.35, 0.0), f.u, 0.7, self.lb, y + 0.5, y + 1.3, &STONE);

        let rim = f.rect(a0 + 2.0, a1 - 1.4, -5.4, 5.4);
        let basin = scale_poly(&rim, 0.86);
        city.b.ring(&rim, &basin, y + 1.1, &STONE);
        city.b.walls(&rim, y + 0.5, y + 1.1, &STONE);
        city.b.walls_in(&basin, y + 0.5, y + 1.1, &STONE);
        city.ponds.push(Pool { p: scale_poly(&rim, 0.87), y: Some(y + 0.95) });
        if !last {
            self.fall(&mut city.b, &t);
        }
        for side in [-1.0, 1.0] {
            self.beds(city, &t, side);
        }
    }
    /// Water that falls to the next pool, between two flights of stairs.
    fn fall(&self, b: &mut Builder, t: &Step) {
        let (f, Step { a1, y, next, .. }) = (&self.f, *t);
        let edge = |b: f64, y: f64| f.up(a1 + 0.05, b, y);
        b.quad([edge(4.0, next + 0.9), edge(-4.0, next + 0.9), edge(-4.0, y + 1.1), edge(4.0, y + 1.1)], &WATER);
        b.cuboid(f.at(a1 - 0.7, 0.0), f.u, 1.5, 8.0, y + 0.95, y + 1.12, &WATER);
        let n = round((y - next) / 0.5).max(3.0);
        for side in [-1.0, 1.0] {
            for i in 0..n as usize {
                let i = i as f64;
                let top = y + 0.5 - (i + 0.5) * (y - next) / n;
                b.cuboid(f.at(a1 + 0.3 + i * 0.55, side * 10.0), f.u, 0.6, 5.0, next, top, &STONE);
            }
        }
    }
    /// Flowers inside a hedge, and a cypress at either end.
    fn beds(&self, city: &mut City, t: &Step, side: f64) {
        let (f, Step { a0, a1, y, .. }) = (&self.f, *t);
        let (deep, w, half) = (self.la / N as f64, self.lb / 2.0 - 17.0, (a0 + a1) / 2.0);
        if w < 8.0 {
            return;
        }
        let City { b, rng, .. } = city;
        let hedge = rect_poly(f.at(half, side * (15.0 + w / 2.0)), f.u, deep - 4.0, w - 3.0);
        for i in 0..4 {
            let (p, q) = (hedge[i], hedge[(i + 1) % 4]);
            b.cuboid(mid(p, q), unit(p, q), dist2(q, p), 0.8, y + 0.4, y + 1.5, &HEDGE);
        }
        let bloom = |c: Rgb| plain(c).tone(248.0);
        let most = rng.pick(&BLOOM);
        for _ in 0..26 {
            let a = half + rng.range(-0.5, 0.5) * (deep - 6.0);
            let c = f.at(a, side * (15.0 + w / 2.0 + rng.range(-0.5, 0.5) * (w - 6.0)));
            let top = y + rng.range(1.0, 1.5);
            let colour = if rng.chance(0.8) { most } else { rng.pick(&BLOOM) };
            b.cuboid(c, f.u, 1.0, 1.0, y + 0.4, top, &bloom(colour));
        }
        for z in [14.6, 15.0 + w] {
            let (p, s) = (f.at(half, side * z), city.rng.range(0.42, 0.52));
            city.tree_at(p[0], p[1], s, CONIFER, y + 0.4);
        }
    }
    /// A round temple between two colonnades, above the first pool.
    fn temple(&self, b: &mut Builder) {
        let (f, top, y) = (&self.f, -self.la / 2.0, self.level(0) + 0.5);
        for s in [-1.0, 1.0] {
            for i in 0..6 {
                let i = i as f64;
                let column = [[0.7, y], [0.55, y + 0.6], [0.5, y + 5.4], [0.8, y + 5.8]];
                b.lathe(f.at(top + 2.0 + 0.3 * i, s * (8.0 + i * 3.0)), &column, 8, &STONE);
            }
        }
        for s in [-1.0, 1.0] {
            b.cuboid(f.at(top + 2.8, s * 15.5), f.u, 3.0, 18.0, y + 5.8, y + 7.0, &STONE);
        }
        let o = f.at(top + 4.4, 0.0);
        b.prism(&ngon(o, 6.2, 6.2, 20), y, y + 1.4, &STONE);
        for i in 0..8 {
            let a = i as f64 / 8.0 * TAU;
            let c = [o[0] + cos(a) * 5.0, o[1] + sin(a) * 5.0];
            b.lathe(c, &[[0.55, y + 1.4], [0.45, y + 7.4]], 8, &STONE);
        }
        let roof = [[5.8, 7.4], [5.8, 8.4], [5.2, 8.5], [4.4, 10.6], [2.6, 12.2], [0.4, 13.0], [0.1, 15.0]];
        b.lathe(o, &roof.map(|p| [p[0], y + p[1]]), 22, &mat(layer::SEAM, pal::COPPER[1]).tone(248.0));
    }
}

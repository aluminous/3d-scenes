//! Builds the old town between its houses: canal banks with trees, cars and boats, the square in front of the station,
//! bridges, and the main streets.

use super::bridges::{canal_bridge, hump};
use super::town::*;
use crate::places::islands::LOT;
use crate::prelude::*;

/// Brick of the walls along the water.
pub fn quay_brick() -> Mat {
    mat(layer::STONE, [164.0, 120.0, 100.0]).seed(5.0).tone(238.0)
}
/// Brick paving behind them, and on the roads through the works.
pub fn paving() -> Mat {
    mat(layer::PAVERS, BRICKROAD).tone(226.0)
}

/// A wall from p to q, from the bottom of the water up to height y (0.4 as a rule), with a coping stone; `out` points
/// at the water.
pub fn quay_wall(city: &mut City, p: P2, q: P2, out: P2, y: f64, m: &Mat) {
    step!("quayWall");
    let cope = mat(layer::STONE, pal::STONE[2]).tone(252.0);
    let foot = city.sea - 3.0;
    let [a, b] = [p, q].map(|v| [v[0] - out[0] * 0.8, v[1] - out[1] * 0.8]);
    let g = city.g.at(p[0], p[1]);
    let front = [up(p, foot), up(q, foot), up(q, y), up(p, y)];
    g.face_uv(&front, [out[0], 0.0, out[1]], m, [0.0, 0.0, dist2(q, p) / 4.0, 0.8]);
    g.cap(&orient(vec![p, q, b, a]), y, &cope);
    g.face(&[up(a, y - 0.4), up(b, y - 0.4), up(b, y), up(a, y)], [-out[0], 0.0, -out[1]], &cope);
}
/// How far the paving reaches back from the walls.
const PAVED: f64 = 13.0;

/// A straight quay wall in pieces, along the harbour.
fn harbour_wall(city: &mut City, x0: f64, x1: f64) {
    let n = round((x1 - x0).abs() / 12.0).max(1.0) as usize;
    let at = |i: usize| [lerp(x0, x1, i as f64 / n as f64), FRONT];
    for i in 0..n {
        quay_wall(city, at(i), at(i + 1), [0.0, 1.0], 0.4, &quay_brick());
    }
}
/// The end of a canal bank or of the ramparts at the harbour, with the paving behind it.
fn end_wall(city: &mut City, x: f64, s: f64) {
    quay_wall(city, [x, CENTRE[1]], [x, FRONT], [s, 0.0], 0.4, &quay_brick());
    let (inland, z0, z1) = (x - s * PAVED, CENTRE[1], FRONT - 0.8);
    city.g.cap(&orient(vec![[x, z0], [inland, z0], [inland, z1], [x, z1]]), 0.03, &paving());
}

/// Two boats, or one that somebody lives in.
fn boats(city: &mut City, c: P2, u: P2, out: P2) {
    if city.rng.chance(0.6) {
        return houseboat(city, c, u);
    }
    for k in [-5.0, 5.0] {
        let turned = if city.rng.chance(0.5) { PI } else { 0.0 };
        let scale = city.rng.range(0.42, 0.58);
        let p = [c[0] + u[0] * k - out[0] * 1.2, c[1] + u[1] * k - out[1] * 1.2];
        city.moor(2, p[0], p[1], atan2(u[1], u[0]) + turned, scale);
    }
}
fn houseboat(city: &mut City, c: P2, u: P2) {
    const HULL: [Mat; 3] = [
        plain([60.0, 52.0, 48.0]).tone(206.0),
        plain([30.0, 78.0, 128.0]).flag(flag::BLUE).tone(236.0),
        plain([98.0, 44.0, 36.0]).tone(222.0),
    ];
    const CABIN: [Rgb; 5] =
        [[236.0, 232.0, 222.0], [70.0, 104.0, 92.0], [186.0, 92.0, 58.0], [92.0, 120.0, 146.0], [214.0, 190.0, 150.0]];
    const WIDTH: f64 = 4.8;
    let (rng, sea) = (&mut city.rng, city.sea);
    let len = rng.range(15.0, 21.0);
    let cabin = plain(rng.pick(&CABIN)).tone(248.0);
    let hull = rng.pick(&HULL);
    let room = len * rng.range(0.6, 0.76);
    let garden = rng.chance(0.5);
    let window = plain([40.0, 52.0, 64.0]).flag(flag::WARM).tone(140.0);
    let o = [c[0] - u[0] * len * 0.08, c[1] - u[1] * len * 0.08];
    let b = city.b.at(c[0], c[1]);
    b.cuboid(c, u, len, WIDTH, sea - 0.5, sea + 0.9, &hull);
    b.cuboid(o, u, room, WIDTH * 0.8, sea + 0.9, sea + 3.2, &cabin);
    b.walls(&rect_poly(o, u, room * 0.92, WIDTH * 0.82), sea + 1.7, sea + 2.7, &window);
    b.cuboid(o, u, room + 0.5, WIDTH * 0.9, sea + 3.2, sea + 3.45, &plain([228.0, 228.0, 222.0]).tone(252.0));
    if garden {
        let bow = [c[0] + u[0] * len * 0.38, c[1] + u[1] * len * 0.38];
        b.cuboid(bow, u, 1.6, 2.6, sea + 0.9, sea + 1.7, &plain([84.0, 122.0, 58.0]).tone(232.0));
    }
}

impl Town {
    /// Builds banks, bridges and main streets. `country` tells how far each main street runs on beyond the works.
    pub fn build(&self, city: &mut City, country: &[CountryRoad]) {
        step!("canalTown");
        let canals = self.banks.len() - 1;
        for t in 0..canals {
            for (r, bank) in [(self.banks[t] - 3.7, 1.0), (self.banks[t] + CANAL + 3.7, -1.0)] {
                let n = round(PI * r / 9.0) as usize;
                let p = half_circle(r, n).into_iter().map(|p| up(p, 0.07)).collect();
                city.walks.push(Walk { p, w: 0.35, kind: WalkKind::Lane, closed: false, bank });
            }
        }
        for t in 0..=canals {
            if t > 0 {
                self.bank(city, t - 1, -1.0);
            }
            if t < canals {
                self.bank(city, t, 1.0);
            }
            self.harbour_side(city, t);
        }
        self.square(city);
        self.bridges(city);
        for s in [-1.0, 1.0] {
            let at = |i: usize| [CENTRE[0] + s * lerp(4.0, self.wall - 6.0, i as f64 / 39.0), 0.09, FRONT - 2.3];
            city.walk((0..40).map(at).collect(), 0.4, WalkKind::Lane, false);
        }
        self.main_streets(city, country);
    }
    /// How far a spot at angle a is from the nearest main street, as an angle.
    pub fn off_main(&self, a: f64) -> f64 {
        (a / self.angle - round(a / self.angle)).abs() * self.angle
    }
    /// One bank of a canal: wall, paving, trees, parked cars and boats. `s` is 1 on the side of the town's middle, where
    /// the water lies outside the wall, and -1 on the other side.
    fn bank(&self, city: &mut City, canal: usize, s: f64) {
        let r = self.bank_radius(canal, s);
        let mouths = self.mouths(canal, r);
        let n = round(PI * r / 9.0) as usize;
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|i| i as f64 / n as f64 * PI);
            let m = (a + b) / 2.0;
            let mut cuts = vec![a];
            let edges = mouths.iter().flat_map(|[c, w]| [c - w, c + w]);
            cuts.extend(edges.filter(|q| *q > a + 1e-4 && *q < b - 1e-4));
            cuts.push(b);
            for q in cuts.windows(2) {
                let h = (q[0] + q[1]) / 2.0;
                let y = if mouths.iter().any(|[c, w]| (h - c).abs() < *w) { 0.05 } else { 0.4 };
                quay_wall(city, on_arc(r, q[0]), on_arc(r, q[1]), [cos(m) * s, -sin(m) * s], y, &quay_brick());
            }
            let inland = r - s * PAVED;
            let strip = orient(vec![on_arc(r, a), on_arc(r, b), on_arc(inland, b), on_arc(inland, a)]);
            city.g.cap(&strip, 0.03, &paving());
            self.along_bank(city, canal, s, m, i % 3 == 0);
        }
    }
    fn bank_radius(&self, canal: usize, s: f64) -> f64 {
        self.banks[canal] + if s > 0.0 { 0.0 } else { CANAL }
    }
    /// Where bridges begin along a bank of radius r: their angle, and half their width. The first canal has only those of
    /// the main streets.
    fn mouths(&self, canal: usize, r: f64) -> Vec<P2> {
        let half = |k: usize| match k % 2 {
            0 => WIDE - 1.2,
            _ if canal > 0 => 4.1,
            _ => 0.0,
        };
        (0..=2 * self.sectors).map(|k| [k as f64 * self.angle / 2.0, half(k) / r]).collect()
    }
    /// A tree, a parked car and a mooring at angle m of a bank, each with some luck and clear of the bridges.
    fn along_bank(&self, city: &mut City, canal: usize, s: f64, m: f64, mooring: bool) {
        let r = self.bank_radius(canal, s);
        let (away, u) = (self.off_main(m) * r, [-sin(m), -cos(m)]);
        if away > 14.0 && city.rng.chance(0.9) {
            let p = on_arc(r - s * 2.1, m + city.rng.range(-1.0, 1.0) / r);
            let size = city.rng.range(0.72, 1.08);
            city.tree_at(p[0], p[1], size, BROADLEAF, 0.1);
        }
        if away > 16.0 && city.rng.chance(0.62) {
            let tint = city.rng.pick(&LOT);
            city.parked_cars.push(ParkedCar { p: up(on_arc(r - s * 2.0, m + 4.4 / r), 0.03), u, tint });
        }
        if away > 22.0 && mooring && city.rng.chance(0.62) {
            let (c, out) = (on_arc(r + s * 3.4, m), [cos(m) * s, -sin(m) * s]);
            let under_bridge = canal > 0 && (m / self.angle % 1.0 - 0.5).abs() * self.angle * r < 17.0;
            if under_bridge {
                unseen(city, |city| boats(city, c, u, out));
            } else {
                boats(city, c, u, out);
            }
        }
    }
    /// The walls of a belt along the harbour.
    fn harbour_side(&self, city: &mut City, belt: usize) {
        let (x, last) = (CENTRE[0], belt == self.banks.len() - 1);
        let r1 = if last { self.wall } else { self.banks[belt] };
        if belt == 0 {
            harbour_wall(city, x - r1, x + r1);
            end_wall(city, x - r1, -1.0);
            end_wall(city, x + r1, 1.0);
        } else {
            let r0 = self.banks[belt - 1] + CANAL;
            for s in [-1.0, 1.0] {
                harbour_wall(city, x + s * r0, x + s * r1);
                end_wall(city, x + s * r0, -s);
                end_wall(city, x + s * r1, s);
            }
        }
        if last {
            for s in [-1.0, 1.0] {
                let (a, b) = (x + s * (self.end - 8.0), x + s * self.wall);
                let (z0, z1) = (CENTRE[1] - 9.0, FRONT - 0.8);
                let g = city.g.at(x + s * self.end, CENTRE[1]);
                g.cap(&orient(vec![[a, z0], [b, z0], [b, z1], [a, z1]]), 0.03, &paving());
            }
        }
    }
    /// The square in front of the station, with a fountain.
    fn square(&self, city: &mut City) {
        let (r, z) = (self.lines[0][0] - 3.0, FRONT - 0.8);
        let mut p = vec![[CENTRE[0] - r, z]];
        p.extend(half_circle(r, 24).iter().rev());
        p.push([CENTRE[0] + r, z]);
        let c = [CENTRE[0], CENTRE[1] - r * 0.42];
        let ground = city.mats.walk.tint([204.0, 188.0, 164.0]).tone(248.0);
        city.at(c);
        city.g.cap(&orient(p), 0.03, &ground);
        let stone = mat(layer::STONE, pal::STONE[2]);
        city.b.prism(&ngon(c, 9.0, 9.0, 24), 0.0, 1.1, &stone);
        city.ponds.push(Pool { p: ngon(c, 8.0, 8.0, 24), y: Some(1.2) });
        let column = [[2.4, 0.4], [1.8, 2.4], [0.7, 3.0], [0.6, 11.0], [1.3, 11.6], [0.2, 12.0], [0.1, 15.0]];
        city.b.lathe(c, &column, 14, &stone);
        for i in 0..17 {
            let a = (i as f64 + 0.5) / 17.0 * PI;
            if self.off_main(a) * r > 9.0 {
                let (p, size) = (on_arc(r - 7.0, a), city.rng.range(0.8, 1.0));
                city.tree_at(p[0], p[1], size, BROADLEAF, 0.1);
            }
        }
    }
    /// A bridge on every main street, and narrower ones between them on the outer canals. Where a canal meets the harbour
    /// there are drawbridges.
    fn bridges(&self, city: &mut City) {
        for t in 0..self.banks.len() - 1 {
            let r = self.banks[t];
            // a line across this canal, x to the side, y above the banks
            let across = |r0: f64, r1: f64, a: f64, x: f64, y: f64| -> Vec<P3> {
                let at = |i: usize| {
                    let q = lerp(r0, r1, i as f64 / 14.0);
                    let p = on_arc(q, a);
                    [p[0] + sin(a) * x, y + hump(clamp((q - r) / CANAL, 0.0, 1.0)), p[1] + cos(a) * x]
                };
                (0..=14).map(at).collect()
            };
            for k in 0..=2 * self.sectors {
                let main = k % 2 == 0;
                if !main && t == 0 {
                    continue;
                }
                let (a, end) = (k as f64 * self.angle / 2.0, k % (2 * self.sectors) == 0);
                let w = if main { 2.0 * WIDE - 1.6 } else { 9.0 };
                canal_bridge(city, on_arc(r, a), on_arc(r + CANAL, a), w, end);
                if !main {
                    let p = across(self.lines[t][self.lines[t].len() - 1], self.lines[t + 1][0], a, 0.0, 0.07);
                    let one = if t % 2 == 1 { 1 } else { -1 };
                    city.street(p, 4.4, Street { brick: true, deck: true, one, ..Street::default() });
                }
                if !end {
                    // inside the parapets
                    let x = w / 2.0 - 1.25;
                    for s in [-1.0, 1.0] {
                        city.walk(across(r - 3.7, r + CANAL + 3.7, a, x * s, 0.09), 0.25, WalkKind::Deck, false);
                    }
                }
            }
        }
    }
    /// The main streets, up and over the bridges and out into the country.
    fn main_streets(&self, city: &mut City, country: &[CountryRoad]) {
        let wall = self.wall;
        // where bridges begin and how long they are: over the canals, and over both arms of the moat
        let mut spans: Vec<P2> = self.banks[..self.banks.len() - 1].iter().map(|r| [*r, CANAL]).collect();
        spans.extend([[wall - 1.0, 41.0], [wall + 118.0, 48.0]]);
        let height = |r: f64| {
            let y = match r - wall {
                d if d > 170.0 => 0.32,
                d if d > 39.0 && d < 119.0 => 0.44,
                _ => 0.07,
            };
            spans.iter().map(|[r0, l]| (r - r0) / l).filter(|t| *t > 0.0 && *t < 1.0).fold(y, |y, t| y + hump(t))
        };
        for (k, road) in country.iter().enumerate() {
            let a = k as f64 * self.angle;
            let quay = k % self.sectors == 0; // along the harbour the bridges are flat
            let end = if road.reach > 0.0 { road.reach } else { self.end - 4.0 };
            let (mut p, mut r) = (Vec::new(), self.lines[0][0]);
            while r < end {
                p.push(up(on_arc(r, a), if quay { 0.07 } else { height(r) }));
                r += if r > wall + 200.0 { 14.0 } else { 5.0 };
            }
            if road.reach > 0.0 {
                let (r, y) = road.meets.as_ref().map_or((end, 0.32), |m| (m.r, m.y));
                p.push(up(on_arc(r, a), y));
            }
            let brick = || Street { brick: true, ..Street::default() };
            match p.iter().position(|q| hypot(q[0] - CENTRE[0], q[2] - CENTRE[1]) > wall - 4.0) {
                Some(n) => {
                    city.street(p[..=n].to_vec(), WIDE, brick());
                    city.street(p[n..].to_vec(), 4.5, brick());
                }
                None => city.street(p, WIDE, brick()),
            }
        }
    }
}

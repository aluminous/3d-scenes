//! The ground of the river city: both banks with their quays and promenades, and the blocks between the streets.

use super::streets::lay_streets;
use super::{Bank, River, RiverGrid};
use crate::buildings::fill_block;
use crate::landmarks::{infrastructure, landmark, Plot};
use crate::prelude::*;

/// Lays the ground of the river city and builds on it.
pub fn lay_ground(city: &mut City, cx: &mut Ctx) {
    step!("layGround");
    let Some(grid) = cx.river.clone() else { return };
    let decks: Vec<Straight> = grid.crossings.iter().map(|c| c.strip()).collect();
    for s in [-1.0, 1.0] {
        lay_bank(city, &grid.river, s, &decks);
    }
    for s in [-1.0, 1.0] {
        promenade(city, &grid, s, &decks);
    }
    for s in [-1.0, 1.0] {
        strolls(city, &grid.river, s);
    }
    lay_streets(city, &grid);
    for bank in &grid.banks {
        lay_blocks(city, cx, &grid, bank);
    }
    infrastructure(city, cx);
}

/// Builds a short stretch of a bank between two lines across it.
struct Stretch {
    /// -1 west of the river, 1 east of it
    s: f64,
    len: f64,
}
impl Stretch {
    /// A wall that faces the water.
    fn wall(&self, g: &mut Builder, [p, q]: [P2; 2], y0: f64, y1: f64, m: &Mat) {
        let (p, q) = if self.s > 0.0 { (q, p) } else { (p, q) };
        let uv = [0.0, 0.0, self.len / 4.0, (y1 - y0) / 4.0];
        g.quad_uv([up(p, y0), up(q, y0), up(q, y1), up(p, y1)], m, uv);
    }
    /// A level strip between two lines along the bank; the texture repeats v times along it.
    fn strip(&self, g: &mut Builder, near: [P2; 2], far: [P2; 2], y: f64, m: &Mat, v: f64) {
        let (p, q) = if self.s > 0.0 { (near, far) } else { (far, near) };
        g.quad_n([up(p[0], y), up(q[0], y), up(q[1], y), up(p[1], y)], m, [0.0, 0.0, 1.0, v], [0.0, 1.0, 0.0]);
    }
}
/// The flat land on one side, which stops exactly at the water, and the quay with a low walk at its foot.
fn lay_bank(city: &mut City, river: &River, s: f64, decks: &[Straight]) {
    let land = mat(layer::ASPHALT, tint::ASPHALT).kind(kind::GROUND).tone(222.0);
    let (quay, walk) = (city.mats.quay, city.mats.walk);
    let mut z = 9000.0;
    while z > -9000.0 {
        let len = if z > 2200.0 || z <= -2600.0 { 200.0 } else { 20.0 };
        let z2 = z - len;
        let line = |d| [river.at(s, d, z), river.at(s, d, z2)];
        let (part, edge) = (Stretch { s, len }, line(0.0));
        let g = city.g.at(edge[0][0], (z + z2) / 2.0);
        let across = [
            edge,
            edge.map(|e| [s * 1400.0 + e[0], e[1]]),
            [[s * 3600.0, z], [s * 3600.0, z2]],
            [[s * 9000.0, z], [s * 9000.0, z2]],
        ];
        for w in across.windows(2) {
            part.strip(g, w[0], w[1], 0.0, &land, 1.0);
        }
        if z < 2400.0 && z > -5600.0 {
            let (inner, foot) = (line(1.4), line(-3.2));
            for (t0, t1, under) in parted(edge[0], edge[1], decks) {
                let cut = |l: [P2; 2]| [mix2(l[0], l[1], t0), mix2(l[0], l[1], t1)];
                let (p, q) = (cut(edge), cut(inner));
                if under {
                    part.wall(g, p, -5.2, 0.0, &quay);
                    continue;
                }
                part.wall(g, p, -5.2, 1.3, &quay);
                part.strip(g, p, q, 1.3, &quay.tone(250.0), len / 4.0);
                part.wall(g, [q[1], q[0]], 0.3, 1.3, &quay);
            }
            part.wall(g, foot, -8.0, -3.3, &quay);
            part.strip(g, foot, edge, -3.3, &walk, len / 4.0);
        } else {
            part.wall(g, edge, -8.0, 0.0, &quay);
        }
        z = z2;
    }
}

/// Paving, lawns and trees along the water.
fn promenade(city: &mut City, grid: &RiverGrid, s: f64, decks: &[Straight]) {
    let river = &grid.river;
    let (walk, grass) = (city.mats.walk, city.mats.grass);
    let kerb = walk.layer(layer::STONE);
    for i in 0..=250 {
        let z = 2000.0 - i as f64 * 20.0;
        for (d0, d1, y, m) in [(1.0, 23.5, 0.35, &walk), (3.5, 8.5, 0.42, &grass), (14.0, 19.0, 0.42, &grass)] {
            let p = [(d0, z), (d1, z), (d1, z - 20.0), (d0, z - 20.0)].map(|(d, z)| river.at(s, d, z));
            for q in beside(&orient(p.to_vec()), decks) {
                let g = city.g.at(q[0][0], z);
                g.cap(&q, y, m);
                g.walls(&q, 0.0, y, &kerb);
            }
        }
        let (x, z1) = (river.x(s, 11.0, z - 10.0), z - 10.0);
        let bridge = grid.crossings.iter().any(|c| (c.z - z1).abs() < 19.0);
        if bridge || grid.road.dist(x, z1) < 22.0 || grid.track.dist(x, z1) <= 12.0 {
            continue;
        }
        for d in [6.0, 16.5] {
            for o in [0.0, 10.0] {
                let rng = &mut city.rng;
                if rng.chance(0.86) {
                    let d = d + rng.range(-1.0, 1.0);
                    rng.next(); // not used, but every later draw of the city depends on it
                    let (z, size) = (z - o - rng.range(0.0, 6.0), rng.range(0.85, 1.35));
                    city.tree(river.x(s, d, z), z, size, BROADLEAF);
                }
            }
        }
    }
}
/// People stroll along the paved strips. Short paths lead across the grass between them, where no tree is in the way.
fn strolls(city: &mut City, river: &River, s: f64) {
    for (d, w) in [(2.5, 0.7), (11.25, 2.2), (21.2, 1.6)] {
        let p = (0..=175).map(|i| up(river.at(s, d, 1500.0 - i as f64 * 20.0), 0.35)).collect();
        city.walk(p, w, WalkKind::Quay, false);
    }
    // where trees stand on the promenade
    let near = |t: &&Tree| t.x * s > river.f(t.z, 0.0) * s && (t.x - river.x(s, 11.0, t.z)).abs() < 11.0;
    let trees: Vec<f64> = city.trees.iter().filter(near).map(|t| t.z).collect();
    let walk = city.mats.walk;
    for i in 0..44 {
        let z = 1420.0 - i as f64 * 76.0;
        let clear = |z: &f64| trees.iter().all(|t| (t - z).abs() >= 3.2);
        let spots = [0.0, 4.0, -4.0, 8.0, -8.0, 12.0, -12.0, 16.0, -16.0];
        let Some(z) = spots.iter().map(|o| z + o).find(clear) else { continue };
        for (d0, d1) in [(3.3, 8.7), (13.8, 19.2)] {
            let q = [(d0, z - 1.3), (d1, z - 1.3), (d1, z + 1.3), (d0, z + 1.3)].map(|(d, z)| river.at(s, d, z));
            let q = orient(q.to_vec());
            city.g.at(q[0][0], q[0][1]).cap(&q, 0.45, &walk);
        }
        let across = [2.0, 12.0, 21.8].map(|d| up(river.at(s, d, z), 0.35));
        city.walk(across.to_vec(), 0.7, WalkKind::Link, false);
    }
}

/// Pavements, and what stands on them: a landmark or houses.
fn lay_blocks(city: &mut City, cx: &Ctx, grid: &RiverGrid, bank: &Bank) {
    for j in 0..bank.columns() - 1 {
        for k in 0..grid.rows.len() - 1 {
            if !bank.first(j, k) {
                continue;
            }
            let special = grid.reserved(bank.region(j, k));
            let [m, n] = match special {
                Some(r) => r.cells,
                None if bank.joined([j, k], [j, k + 1]) => [1, 2],
                None => [1, 1],
            };
            let p = grid.outline(bank, [j, k], [m, n]);
            if p.len() < 3 {
                continue;
            }
            let c = centroid(&p);
            let d = radius(c[0], c[1]);
            if d > 5200.0 {
                continue;
            }
            city.at(c);
            if d < 3400.0 {
                pavement(city, &p, m * n > 1);
                if d < 1750.0 {
                    city.footway(&p, |_, _| 0.4, 2.65, 0.5);
                }
            }
            match special {
                Some(r) => landmark(city, cx, r.kind, &Plot { p: &p, c, site: None, gf: None }),
                None => fill_block(city, cx, &p, c, d),
            }
        }
    }
}
fn pavement(city: &mut City, p: &[P2], concave: bool) {
    let m = city.mats.walk;
    city.g.walls(p, 0.0, 0.4, &m.layer(layer::STONE));
    if concave {
        city.g.cap_any(p, 0.4, &m, 0.25);
    } else {
        city.g.cap(p, 0.4, &m);
    }
}

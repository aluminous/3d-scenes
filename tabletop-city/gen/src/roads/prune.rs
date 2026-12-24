//! Which trees have to give way to the roads.

use super::*;
use crate::walks::cells::{Bounds, Cells};
use crate::walks::Roofs;

/// Nothing that grows stands in a lane or a turning place, or reaches up through the deck of an expressway or a
/// railway. Trees that go are only marked as `gone`.
pub fn prune_trees(city: &mut City, cx: &Ctx, net: &RoadNet, roofs: &Roofs) {
    step!("pruneTrees");
    clear_lanes(&mut city.trees, net);
    let lines: Vec<(Shelf, f64, f64)> = [(&cx.road, 13.4, 2.8), (&cx.track, 5.8, 2.2)]
        .into_iter()
        .filter_map(|(line, w, deep)| Some((Shelf::new(line.as_ref()?, 30.0), w, deep)))
        .collect();
    let City { trees, circles, lakes, .. } = city;
    for t in trees.iter_mut().filter(|t| !t.gone) {
        let (x, z, y) = (t.x, t.z, t.y());
        let on_circle = |c: &[f64; 4]| hypot(c[0] - x, c[2] - z) < c[3] + 1.2 && (c[1] - y).abs() < 5.0;
        let in_lake = |p: &Pool| p.y.is_some_and(|q| (q - y).abs() < 3.0) && inside_any(&p.p, x, z);
        // between the ground below a deck and the traffic on it
        let through = |(shelf, w, deep): &(Shelf, f64, f64)| {
            shelf.at(x, z).is_some_and(|(d, top, _)| d < *w && y < top && y + 9.2 * t.s > top - deep)
        };
        t.gone = circles.iter().any(on_circle)
            || lakes.iter().any(in_lake)
            || roofs.wet_at(x, y + 0.3, z)
            || lines.iter().any(through);
    }
    clear_crossings(trees, net);
}

/// Takes out the trees that stand in a lane, or in the middle of an avenue where it has no median.
fn clear_lanes(trees: &mut [Tree], net: &RoadNet) {
    // each tree is listed in all squares that a spot within reach of it can lie in
    const REACH: f64 = 1.8;
    let around = |t: &Tree| Bounds::of([[t.x - REACH, t.z - REACH], [t.x + REACH, t.z + REACH]]);
    let near = Cells::new(6.0, &trees.iter().map(around).collect::<Vec<_>>());
    let mut clear = |p: P3| {
        for i in near.at(p[0], p[2]) {
            let t = &mut trees[i];
            let (x, z) = (p[0] - t.x, p[2] - t.z);
            if (p[1] - t.y()).abs() < 4.0 && x * x + z * z < 2.9 {
                t.gone = true;
            }
        }
    };
    for t in 0..net.n {
        let points = net.pts[net.p0[t] as usize * 6..][..(net.m[t] as usize + 1) * 6].chunks_exact(6);
        let mut points = points.map(|p| [p[0] as f64, p[1] as f64, p[2] as f64]);
        let Some(mut a) = points.next() else { continue };
        for b in points {
            let n = (hyp(b, a) / 2.0).ceil().max(1.0);
            (0..n as usize).for_each(|k| clear([0, 1, 2].map(|i| lerp(a[i], b[i], k as f64 / n))));
            a = b;
        }
    }
    for (i, e) in net.edges.iter().enumerate().filter(|(_, e)| e.av) {
        let mut bare = |a: f64, b: f64| {
            let n = ((b - a) / 1.5).ceil();
            (0..=n as usize).for_each(|k| clear(e.spot(if n > 0.0 { lerp(a, b, k as f64 / n) } else { a })));
        };
        match net.median(i) {
            Some([s0, s1]) => {
                bare(0.0, (s0 - 1.7).max(0.0));
                bare((s1 + 1.7).min(e.len), e.len);
            }
            None => bare(0.0, e.len),
        }
    }
}

/// Nothing grows where a crossing begins: such a tree moves along the street, or goes if there is no room.
fn clear_crossings(trees: &mut [Tree], net: &RoadNet) {
    const SIDE: f64 = 24.0;
    let around = |z: &Zebra| {
        let r = z.half + z.deep + 3.0;
        Bounds::of([[z.x - r, z.z - r], [z.x + r, z.z + r]])
    };
    let zones = Cells::new(SIDE, &net.zebras.iter().map(around).collect::<Vec<_>>());
    // the crossing that a spot belongs to, and how far along the street it lies from the middle of it
    let zone = |x: f64, y: f64, z: f64| {
        zones.at(x, z).map(|i| &net.zebras[i]).filter(|c| (c.y - y).abs() <= 3.0).find_map(|c| {
            let [across, along] = c.measure(x, z);
            (across.abs() < c.half + 2.4 && along.abs() < c.deep + 0.35).then_some((c, along))
        })
    };
    let wood = Cells::new(SIDE, &trees.iter().map(|t| Bounds::of((!t.gone).then_some([t.x, t.z]))).collect::<Vec<_>>());
    for i in 0..trees.len() {
        let t = trees[i];
        let Some((c, along)) = zone(t.x, t.y(), t.z).filter(|_| !t.gone) else { continue };
        let m = c.deep + 2.6 - along;
        let (x, z) = (t.x + c.o[0] * m, t.z + c.o[1] * m);
        let close = |o: usize| o != i && !trees[o].gone && hypot(trees[o].x - x, trees[o].z - z) < 5.5;
        let free = c.measure(t.x, t.z)[0].abs() > c.half
            && zone(x, t.y(), z).is_none()
            && !(-1..2).any(|i| (-1..2).any(|j| wood.at(x + i as f64 * SIDE, z + j as f64 * SIDE).any(close)));
        trees[i] = if free { Tree { x, z, ..t } } else { Tree { s: 0.0, gone: true, ..t } };
    }
}

impl Zebra {
    /// Where a spot lies as seen from the middle of the crossing: how far along the way that people walk, and how far
    /// along the street.
    fn measure(&self, x: f64, z: f64) -> P2 {
        let (u, v, d, o) = (x - self.x, z - self.z, self.d, self.o);
        let q = d[0] * o[1] - d[1] * o[0];
        [(u * o[1] - v * o[0]) / q, (d[0] * v - d[1] * u) / q]
    }
}

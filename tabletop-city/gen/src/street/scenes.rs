//! Two places worth walking up to: where people sit and stroll, and a busy junction with signals.

use indexmap::IndexMap;

use super::Kit;
use crate::prelude::*;
use crate::roads::RoadNet;
use crate::walks::cells::{Bounds, Cells};
use crate::walks::Roofs;

/// Towards the sun by day, where a place does not say otherwise.
const SUN: P3 = [-0.62, 0.56, 0.56];
/// So many of the most promising spots are looked at closely.
const TRIES: usize = 26;

/// A spot that might be shown, and how good it looks from what stands there.
struct Spot {
    worth: f64,
    p: P3,
}
/// How the camera looks at a spot: elevation, distance, and the size of the ground that should lie in the sun.
struct Shot {
    el: f64,
    dist: f64,
    wide: f64,
}

/// Views at eye level: a street and a crossroads.
pub fn scenes(city: &City, cx: &Ctx, net: &RoadNet, roofs: &Roofs, kit: &Kit) -> IndexMap<String, View> {
    step!("scenes", IndexMap::new());
    let sun = cx.facts.suns.map_or(SUN, |s| s[0]);
    let l = hypot3(sun[0], sun[1], sun[2]);
    let scout = Scout { cx, roofs, sun: sun.map(|v| v / l) };
    let street = Shot { el: 0.4, dist: 64.0, wide: 7.0 };
    let cross = Shot { el: 0.58, dist: 118.0, wide: 12.0 };
    let found = [
        ("street", "Street life", scout.pick(scout.lively_spots(kit), &street)),
        ("cross", "Crossroads", scout.pick(scout.busy_junctions(city, net), &cross)),
    ];
    let named = |(key, label, view): (&str, &str, Option<View>)| {
        view.map(|v| (key.to_string(), View { label: label.to_string(), ..v }))
    };
    found.into_iter().filter_map(named).collect()
}

/// Looks for good views.
struct Scout<'a> {
    cx: &'a Ctx,
    roofs: &'a Roofs,
    sun: P3,
}
impl Scout<'_> {
    /// Where people sit, and how many are near.
    fn lively_spots(&self, kit: &Kit) -> Vec<Spot> {
        let folk: Vec<_> = kit.folk.iter().map(|f| Bounds::of([[f.p[0], f.p[2]]])).collect();
        let cells = Cells::new(14.0, &folk);
        let people_near = |x: f64, z: f64| {
            let [i, j] = cells.square(x, z);
            let squares = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| [i, j]));
            squares.map(|s| cells.list(s).count()).sum::<usize>()
        };
        let below_towers = |x: f64, z: f64| {
            (0..8).any(|i| {
                let a = i as f64 * TAU / 8.0;
                self.roofs.tall_at(self.cx, x + cos(a) * 26.0, z + sin(a) * 26.0) > 34.0
            })
        };
        let mut spots = Vec::new();
        for (kind, worth) in [("cafe", 3.0), ("kiosk", 5.0), ("stop", 0.0), ("bench", -1.0)] {
            for o in kit.list.get(kind).into_iter().flatten() {
                let [x, y, z] = o.p;
                let life = people_near(x, z).min(14) as f64 * 0.42;
                let gloom = if below_towers(x, z) { 2.5 } else { 0.0 };
                spots.push(Spot { worth: worth + life - radius(x, z) / 420.0 - gloom, p: [x, y + 1.0, z] });
            }
        }
        spots
    }
    /// Junctions with signals: the more lanes and houses around them the better, but not below a line on stilts.
    fn busy_junctions(&self, city: &City, net: &RoadNet) -> Vec<Spot> {
        let value = |j: &crate::roads::Junction| {
            let below = |line: &Path, m: f64| line.p.iter().any(|p| (p[0] - j.x).abs() < m && (p[2] - j.z).abs() < m);
            let hidden = if city.highways.iter().any(|h| below(&h.path, 62.0)) {
                -5.0
            } else if self.cx.track.as_ref().is_some_and(|t| below(t, 34.0)) {
                -1.0
            } else {
                0.0
            };
            let lanes = |&a: &usize| net.edges[net.arms[a].edge].lanes.iter().map(Vec::len).sum::<usize>();
            let lanes = j.arms.iter().map(lanes).sum::<usize>() as f64;
            let mut worth = hidden + (lanes * 0.35 - j.r / 420.0);
            for i in 0..16 {
                let (m, a) = (if i % 2 == 1 { 34.0 } else { 46.0 }, i as f64 * TAU / 16.0);
                if self.roofs.roof_at(self.cx, j.x + cos(a) * m, j.z + sin(a) * m) > j.y + 3.0 {
                    worth += 0.22;
                }
            }
            Spot { worth, p: [j.x, j.y + 1.0, j.z] }
        };
        net.junctions.iter().filter(|j| j.sig && j.arms.len() > 2).map(value).collect()
    }

    /// The best of the most promising spots.
    fn pick(&self, mut spots: Vec<Spot>, shot: &Shot) -> Option<View> {
        spots.sort_by(|a, b| b.worth.total_cmp(&a.worth));
        let mut best: Option<(f64, View)> = None;
        for s in spots.iter().take(TRIES) {
            let (cost, az) = self.best_side(s.p, shot);
            let worth = s.worth - cost + self.sunny(s.p, shot.wide) * 3.0;
            if best.as_ref().is_none_or(|b| worth > b.0) {
                let (el, dist) = (shot.el, shot.dist);
                best = Some((worth, View { label: String::new(), target: s.p, az, el, dist, was: None }));
            }
        }
        best.map(|b| b.1)
    }
    /// The best of twelve directions, and what is wrong with it: nothing should stand in front of the spot, few roofs
    /// and treetops in the foreground, and it is a little better with the sun behind one shoulder.
    fn best_side(&self, p: P3, shot: &Shot) -> (f64, f64) {
        let (cx, roofs, el, d) = (self.cx, self.roofs, shot.el, shot.dist);
        let mut best = (f64::INFINITY, 0.0);
        for i in 0..12 {
            let az = i as f64 / 12.0 * TAU - PI + 0.13;
            let climb = (roofs.sight(cx, p, az, el, d, false) - el).max(0.0);
            let sun = 0.7 * (sin(az) * self.sun[0] + cos(az) * self.sun[2]);
            // the foreground only adds to this, and takes longest to look at
            if climb * 9.0 - sun >= best.0 {
                continue;
            }
            let [roof, leaf] = roofs.hidden(cx, p, az, el, d);
            let cost = climb * 9.0 + roof * 16.0 + leaf * 9.0 + roofs.leaves(p, az, el, d) * 0.4 - sun;
            if cost < best.0 {
                best = (cost, az);
            }
        }
        best
    }
    /// The share of the ground around a spot that lies in the sun.
    fn sunny(&self, [x, y, z]: P3, wide: f64) -> f64 {
        let ground = (-1..=1).flat_map(|j| (-1..=1).map(move |i| [i as f64 * wide, j as f64 * wide]));
        ground.filter(|[u, v]| self.lit([x + u, y + 0.5, z + v])).count() as f64 / 9.0
    }
    fn lit(&self, [x, y, z]: P3) -> bool {
        let s = self.sun;
        !(1..30).map(|k| k as f64).any(|k| {
            let l = k * 2.0 + k * k * 0.35;
            let (x, z) = (x + s[0] * l, z + s[2] * l);
            let crown = if l > 5.0 { self.roofs.crown_at(x, z) } else { 0.0 };
            self.roofs.roof_at(self.cx, x, z).max(crown) > y + s[1] * l
        })
    }
}

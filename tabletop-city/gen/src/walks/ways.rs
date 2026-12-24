//! Where people walk: pavements, promenades, paths and bridge sides are lines with a little width, and gates lead from
//! one to another.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::roofs::Roofs;
use crate::cells::{Bounds, Cells};
use crate::landmarks::bridge_end;
use crate::prelude::*;
use crate::roads::*;

/// People walk no further than this from the middle of the map.
const REACH: f64 = 1750.0;
/// Side of the squares by which roads and lines are found.
const SIDE: f64 = 24.0;

/// From one line to another: over a zebra crossing, or straight across where two lines meet.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Gate {
    /// how far along its line it lies; line and place it leads to
    pub s: f64,
    pub to: usize,
    pub ts: f64,
    /// number of the zebra crossing
    pub z: Option<usize>,
    pub side: f64,
    /// how likely people are to take it; more than 1 if they would walk over a street otherwise
    pub p: f64,
    pub id: usize,
    /// number of the gate that leads back
    pub mate: usize,
}
/// A line to walk along. A closed one repeats its first point at the end.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WayLine {
    pub p: Vec<P3>,
    pub s: Vec<f64>,
    pub len: f64,
    pub closed: bool,
    pub w: f64,
    pub kind: WalkKind,
    pub bank: f64,
    pub gates: Vec<Gate>,
    /// the direction in which each corner widens
    pub m: Vec<P2>,
}
/// The point of a line closest to a spot.
#[derive(Clone, Copy, Debug)]
pub struct NearWay {
    pub d: f64,
    /// side of the line on which the spot lies
    pub e: f64,
    pub w: usize,
    pub s: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
/// Pavements, promenades, paths and bridge sides.
#[derive(Clone, Debug, Default)]
pub struct Ways {
    pub w: Vec<WayLine>,
    /// numbers of the zebra crossings that lead nowhere
    pub lost: Vec<usize>,
    /// all pieces of the lines: the line and the number of the point at which the piece ends
    pieces: Vec<(usize, usize)>,
    cells: Cells,
    roads: Roads,
}

/// The pieces of all listed streets, or of the expressways.
#[derive(Clone, Debug, Default)]
struct Roads {
    /// from where to where, and half the width
    pieces: Vec<(P3, P3, f64)>,
    cells: Cells,
    /// what lies less than this above or below them is in their way
    room: f64,
}

/// A piece of a line on the plan with `by` metres around it.
fn around(a: P3, b: P3, by: f64) -> Bounds {
    Bounds::of([[a[0], a[2]], [b[0], b[2]]]).grown(by)
}
/// How far a spot is from the piece between two points, and where the piece is closest to it, as a share.
fn beside(x: f64, z: f64, a: P3, b: P3) -> (f64, f64) {
    let (ex, ez) = (b[0] - a[0], b[2] - a[2]);
    let t = clamp(((x - a[0]) * ex + (z - a[2]) * ez) / or1(ex * ex + ez * ez), 0.0, 1.0);
    (hypot(x - a[0] - ex * t, z - a[2] - ez * t), t)
}
fn mix3(a: P3, b: P3, t: f64) -> P3 {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)]
}

impl Roads {
    fn new(streets: &[Street]) -> Self {
        Self::of(streets.iter().map(|s| (&s.p[..], s.w)), 2.6)
    }
    fn of<'a>(lines: impl Iterator<Item = (&'a [P3], f64)>, room: f64) -> Self {
        let pieces: Vec<_> = lines.flat_map(|(line, w)| line.windows(2).map(move |p| (p[0], p[1], w))).collect();
        let bounds: Vec<_> = pieces.iter().map(|&(a, b, w)| around(a, b, w + 1.0)).collect();
        Self { pieces, cells: Cells::new(SIDE, &bounds), room }
    }
    fn cover(&self, x: f64, y: f64, z: f64) -> bool {
        self.cells.at(x, z).any(|i| {
            let (a, b, w) = self.pieces[i];
            let (d, t) = beside(x, z, a, b);
            d < w + 0.2 && (lerp(a[1], b[1], t) - y).abs() < self.room
        })
    }
}

impl WayLine {
    fn new(walk: Walk) -> Self {
        let Walk { mut p, w, kind, closed, bank } = walk;
        if closed {
            p.push(p[0]);
        }
        let mut s = vec![0.0];
        for q in p.windows(2) {
            s.push(s[s.len() - 1] + hyp(q[1], q[0]));
        }
        let across = |a: P3, b: P3| {
            let l = or1(hyp(a, b));
            [-(b[2] - a[2]) / l, (b[0] - a[0]) / l]
        };
        let sides: Vec<P2> = p.windows(2).map(|q| across(q[0], q[1])).collect();
        let n = sides.len();
        let corner = |i: usize| {
            let (before, after) = match i {
                1.. if i < n => (i - 1, i),
                _ if closed => (n - 1, 0),
                0 => (0, 0),
                _ => (n - 1, n - 1),
            };
            let (a, b) = (sides[before], sides[after]);
            let k = 1.0 / (1.0 + a[0] * b[0] + a[1] * b[1]).max(0.42);
            [(a[0] + b[0]) * k, (a[1] + b[1]) * k]
        };
        let m = (0..=n).map(corner).collect();
        Self { len: s[n], p, s, closed, w, kind, bank, gates: Vec::new(), m }
    }
}

/// Both sides of every bridge that has room for people.
fn bridge_sides(streets: &[Street]) -> Vec<Walk> {
    let mut list = Vec::new();
    for s in streets.iter().filter(|s| s.deck && s.w >= 6.5) {
        if s.p.first().is_none_or(|p| radius(p[0], p[2]) >= REACH) {
            continue;
        }
        let path = Path::new(s.p.clone());
        let start = (bridge_end(path.len) + 2.5).min(17.0);
        for side in [-1.0, 1.0] {
            let off = side * (s.w - 0.95);
            let spot = |i: i32| {
                let d = lerp(start, path.len - start, i as f64 / 24.0);
                let (q, t) = (path.at(d), path.dir(d));
                let l = or1(hypot(t[0], t[2]));
                [q[0] - t[2] / l * off, q[1] + 0.36, q[2] + t[0] / l * off]
            };
            let p = (0..=24).map(spot).collect();
            list.push(Walk { p, w: 0.4, kind: WalkKind::Deck, closed: false, bank: 0.0 });
        }
    }
    list
}

/// Cuts a line where something is in the way. Parts that are too short are left out.
fn free_parts(walk: &Walk, blocked: impl Fn(P3) -> bool) -> Vec<Walk> {
    struct Spot {
        p: P3,
        blocked: bool,
        corner: bool,
    }
    let (p, n) = (&walk.p, walk.p.len());
    let step = if walk.kind == WalkKind::Park { 1.8 } else { 5.0 };
    let mut spots = Vec::new();
    let mut look = |p: P3, corner: bool| spots.push(Spot { p, blocked: blocked(p), corner });
    for i in 0..n - usize::from(!walk.closed) {
        let (a, b) = (p[i], p[(i + 1) % n]);
        let m = (hyp(a, b) / step).ceil().max(1.0);
        for k in 0..m as usize {
            look(mix3(a, b, k as f64 / m), k == 0);
        }
    }
    if !walk.closed {
        look(p[n - 1], true);
    }

    let least = if walk.kind == WalkKind::Link { 5.0 } else { 11.0 };
    let part = |p: Vec<P3>, closed: bool| {
        let mut q: Vec<P3> = (0..p.len()).filter(|&i| i == 0 || hyp(p[i], p[i - 1]) > 0.3).map(|i| p[i]).collect();
        if closed && hyp(q[0], q[q.len() - 1]) < 0.3 {
            q.pop();
        }
        let len = q.windows(2).fold(0.0, |l, q| l + hyp(q[1], q[0]));
        (q.len() > 1 && len > least).then_some(Walk { p: q, closed, ..*walk })
    };
    let Some(first) = spots.iter().position(|s| s.blocked) else {
        let corners = spots.iter().filter(|s| s.corner).map(|s| s.p).collect();
        return part(corners, walk.closed).into_iter().collect();
    };
    if walk.closed {
        spots.rotate_left(first);
    }
    let runs = spots.split(|s| s.blocked).filter(|run| run.len() > 1);
    let ends_and_corners = |run: &[Spot]| {
        let last = run.len() - 1;
        run.iter().enumerate().filter(|(i, s)| s.corner || *i == 0 || *i == last).map(|(_, s)| s.p).collect()
    };
    runs.filter_map(|run| part(ends_and_corners(run), false)).collect()
}

/// Whether two zebra crossings of a junction are in each other's way.
fn tight(a: &Zebra, b: &Zebra) -> bool {
    [(a, b), (b, a)].iter().any(|(p, q)| {
        [-1.0, 0.0, 1.0].iter().any(|k| {
            let (x, z) = (p.x + p.d[0] * p.half * k - q.x, p.z + p.d[1] * p.half * k - q.z);
            let (along, across) = (x * q.d[0] + z * q.d[1], x * q.d[1] - z * q.d[0]);
            along.abs() < q.half + 0.6 && across.abs() < q.deep + p.deep
        })
    })
}

/// Two places on lines, given as the line and the distance along it, that a pair of gates joins.
struct Link {
    ends: [(usize, f64); 2],
    zebra: Option<usize>,
    side: f64,
    p: f64,
}

/// Joins all listed lines, and opens the zebra crossings that can be reached.
pub fn walk_net(city: &City, net: &mut RoadNet, roofs: &Roofs) -> Ways {
    step!("walkNet", Ways::default());
    let roads = Roads::new(&city.streets);
    // lorries pass below people on a bridge over an expressway, and nobody walks through its deck
    let express = Roads::of(city.highways.iter().map(|h| (&h.path.p[..], 12.5)), 4.5);
    let mut lines = Vec::new();
    for walk in city.walks.iter().chain(&bridge_sides(&city.streets)) {
        if walk.p.len() < 2 || radius(walk.p[0][0], walk.p[0][2]) > REACH + 250.0 {
            continue;
        }
        let strict = matches!(walk.kind, WalkKind::Quay | WalkKind::Park | WalkKind::Plaza | WalkKind::Link);
        let blocked = |[x, y, z]: P3| {
            roofs.built(x, y, z)
                || express.cover(x, y, z)
                || (strict && (roads.cover(x, y, z) || roofs.wet_at(x, y, z)))
        };
        lines.extend(free_parts(walk, blocked).into_iter().map(WayLine::new));
    }
    let mut ways = Ways::with(lines, Vec::new(), roads);
    let mut links = ways.over_zebras(net);
    let over_streets = ways.over_streets(net);
    let at_ends = ways.at_ends(roofs, &over_streets);
    links.extend(over_streets);
    links.extend(at_ends);
    links.extend(ways.where_crossing());
    ways.open(&links);
    ways
}

impl Ways {
    /// Lines whose lengths and gates are known.
    pub fn of(w: Vec<WayLine>, lost: Vec<usize>, streets: &[Street]) -> Self {
        Self::with(w, lost, Roads::new(streets))
    }
    fn with(w: Vec<WayLine>, lost: Vec<usize>, roads: Roads) -> Self {
        let pieces: Vec<_> = w.iter().enumerate().flat_map(|(id, w)| (1..w.p.len()).map(move |i| (id, i))).collect();
        let bounds: Vec<_> = pieces.iter().map(|&(id, i)| around(w[id].p[i - 1], w[id].p[i], 9.0)).collect();
        Self { cells: Cells::new(SIDE, &bounds), w, lost, pieces, roads }
    }
    /// The closest line less than `max` metres away (9 at most) and at about this height; `skip` leaves one out.
    pub fn nearest(&self, p: P3, max: f64, skip: Option<usize>) -> Option<NearWay> {
        self.nearest_of(p, max, |id| Some(id) != skip)
    }
    /// The same, but only of the lines that fit.
    fn nearest_of(&self, [x, y, z]: P3, max: f64, fits: impl Fn(usize) -> bool) -> Option<NearWay> {
        let mut best: Option<NearWay> = None;
        for (id, i) in self.cells.at(x, z).map(|k| self.pieces[k]).filter(|&(id, _)| fits(id)) {
            let w = &self.w[id];
            let (a, b) = (w.p[i - 1], w.p[i]);
            let (d, t) = beside(x, z, a, b);
            if d < best.map_or(max, |b| b.d) && (lerp(a[1], b[1], t) - y).abs() < 2.0 {
                let left = (b[0] - a[0]) * (z - a[2]) < (b[2] - a[2]) * (x - a[0]);
                let [x, y, z] = mix3(a, b, t);
                best = Some(NearWay {
                    d,
                    e: if left { -1.0 } else { 1.0 },
                    w: id,
                    s: lerp(w.s[i - 1], w.s[i], t),
                    x,
                    y,
                    z,
                });
            }
        }
        best
    }
    /// Whether a road covers the spot at about this height.
    pub fn on_road(&self, x: f64, y: f64, z: f64) -> bool {
        self.roads.cover(x, y, z)
    }

    /// Opens every zebra crossing with a line at both ends, unless another one of the junction is in its way.
    fn over_zebras(&mut self, net: &mut RoadNet) -> Vec<Link> {
        let mut links = Vec::new();
        for i in 0..net.zebras.len() {
            let (before, z) = (&net.zebras[..i], &net.zebras[i]);
            if radius(z.x, z.z) > REACH {
                continue;
            }
            let end = |k: f64| {
                let d = k * (z.half + 1.2);
                self.nearest([z.x + z.d[0] * d, z.y + 0.3, z.z + z.d[1] * d], 7.5, None)
            };
            let free = !before.iter().rev().take_while(|q| q.junction == z.junction).any(|q| tight(z, q));
            match (free, end(-1.0), end(1.0)) {
                (true, Some(a), Some(b)) if a.w != b.w || (a.s - b.s).abs() >= z.half => {
                    links.push(Link { ends: [(a.w, a.s), (b.w, b.s)], zebra: Some(i), side: -1.0, p: 0.35 });
                    net.zebras[i].open = true;
                }
                _ => self.lost.push(i),
            }
        }
        links
    }
    /// Lanes that run across a street beside a zebra crossing, or end in the middle of the street: there everybody turns
    /// aside to the crossing.
    fn over_streets(&self, net: &RoadNet) -> Vec<Link> {
        let lane = |id: usize| self.w[id].kind == WalkKind::Lane && !self.w[id].closed;
        let mut links = Vec::new();
        for (i, z) in net.zebras.iter().enumerate().filter(|(_, z)| z.open) {
            // on the lane, which passes between crossing and junction, just before it meets the lines along the sides of
            // a bridge
            let end = |k: f64| {
                let across = k * z.half * 0.7;
                let p = [z.x - z.o[0] * 4.5 + z.d[0] * across, z.y, z.z - z.o[1] * 4.5 + z.d[1] * across];
                self.nearest_of(p, 1.5, lane)
            };
            if let Some((a, b)) = end(-1.0).zip(end(1.0)) {
                links.push(Link { ends: [(a.w, a.s), (b.w, b.s)], zebra: Some(i), side: -1.0, p: 9.0 });
            }
        }
        links
    }
    /// From the ends of open lines to the nearest line, where nothing stands between. Ends in the middle of a street,
    /// close to one of these ways over it, are left alone.
    fn at_ends(&self, roofs: &Roofs, over_streets: &[Link]) -> Vec<Link> {
        let clear = |a: P3, b: P3| {
            let l = hyp(a, b);
            let mut d = 0.8;
            while d < l - 0.5 {
                let [x, y, z] = mix3(a, b, d / l);
                if roofs.built(x, y, z) || self.on_road(x, y, z) {
                    return false;
                }
                d += 0.9;
            }
            true
        };
        let on_street =
            |id: usize, s: f64| over_streets.iter().flat_map(|l| l.ends).any(|(w, t)| w == id && (t - s).abs() < 8.0);
        let mut links = Vec::new();
        for (id, w) in self.w.iter().enumerate().filter(|(_, w)| !w.closed) {
            for (p, s) in [(w.p[0], 0.0), (w.p[w.p.len() - 1], w.len)] {
                let Some(b) = self.nearest(p, 9.0, Some(id)).filter(|_| !on_street(id, s)) else { continue };
                let easy = matches!(w.kind, WalkKind::Lane | WalkKind::Deck) || self.w[b.w].kind == WalkKind::Lane;
                if easy || clear(p, [b.x, b.y, b.z]) {
                    links.push(Link { ends: [(id, s), (b.w, b.s)], zebra: None, side: 1.0, p: 0.8 });
                }
            }
        }
        links
    }
    /// Where two lines cross at the same height, once for every three metres.
    fn where_crossing(&self) -> Vec<Link> {
        let (mut links, mut seen) = (Vec::new(), HashSet::new());
        for list in self.cells.lists() {
            for (k, &p) in list.iter().enumerate() {
                for &q in &list[k + 1..] {
                    let ((a, i), (b, j)) = (self.pieces[p as usize], self.pieces[q as usize]);
                    let (v, w) = (&self.w[a], &self.w[b]);
                    let blocks = v.kind == WalkKind::Block && w.kind == WalkKind::Block;
                    if a == b || blocks || (v.closed && w.closed) {
                        continue;
                    }
                    let Some([t, u]) = crossing(v.p[i - 1], v.p[i], w.p[j - 1], w.p[j]) else { continue };
                    let ends = [(a, lerp(v.s[i - 1], v.s[i], t)), (b, lerp(w.s[j - 1], w.s[j], u))];
                    let gap = lerp(v.p[i - 1][1], v.p[i][1], t) - lerp(w.p[j - 1][1], w.p[j][1], u);
                    if gap.abs() <= 1.0 && seen.insert((a, b, round(ends[0].1 / 3.0) as i64)) {
                        links.push(Link { ends, zebra: None, side: 1.0, p: 0.3 });
                    }
                }
            }
        }
        links
    }
    /// Puts gates at both ends of all links and numbers them from line to line, each line from its start on.
    fn open(&mut self, links: &[Link]) {
        for (i, link) in links.iter().enumerate() {
            let [a, b] = link.ends;
            for (k, from, to, side) in [(i * 2, a, b, link.side), (i * 2 + 1, b, a, -link.side)] {
                let gate = Gate { s: from.1, to: to.0, ts: to.1, z: link.zebra, side, p: link.p, id: k, mate: k ^ 1 };
                self.w[from.0].gates.push(gate);
            }
        }
        for w in &mut self.w {
            w.gates.sort_by(|a, b| a.s.total_cmp(&b.s));
        }
        let mut number = vec![0; links.len() * 2];
        for (i, g) in self.w.iter().flat_map(|w| &w.gates).enumerate() {
            number[g.id] = i;
        }
        for g in self.w.iter_mut().flat_map(|w| &mut w.gates) {
            (g.id, g.mate) = (number[g.id], number[g.mate]);
        }
    }
}

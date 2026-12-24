//! Streets as a network.
//!
//! `City::streets` lists every stretch of road that is drawn. Here the stretches are joined where they meet, the
//! meeting points become junctions, and lanes and turns are laid through them as "tracks": evenly spaced points that
//! vehicles run along.

use crate::prelude::*;

mod conflicts;
mod curves;
mod junctions;
mod lines;
mod marks;
mod prune;
mod signals;
mod tracks;
mod turns;

pub use marks::road_marks;
pub use prune::prune_trees;

/// One cycle of the traffic lights in seconds, shared by the whole city; amber, and the pause in which all are red.
pub const CYCLE: f64 = 48.0;
pub const AMBER: f64 = 3.0;
pub const CLEAR: f64 = 1.5;

/// A piece of street between two junctions.
#[derive(Clone, Debug, Default)]
pub struct Edge {
    pub p: Vec<P3>,
    /// distance on the plan from its start, for each point
    pub c: Vec<f64>,
    pub len: f64,
    /// see `Street`
    pub w: f64,
    pub av: bool,
    pub deck: bool,
    pub one: i8,
    pub off: f64,
    pub brick: bool,
    pub quay: bool,
    pub trucks: bool,
    /// a ring without a junction
    pub ring: bool,
    /// how far along its grid line it starts
    pub u0: f64,
    /// the point halfway
    pub mid: P3,
    /// numbers of the lanes along it and against it, from the centre line outwards
    pub lanes: [Vec<i32>; 2],
    /// numbers of the arms at its start and its end
    pub ja: Option<usize>,
    pub jb: Option<usize>,
}
/// One end of an edge at a junction. Distances are measured from the junction outwards.
#[derive(Clone, Copy, Debug, Default)]
pub struct Arm {
    pub edge: usize,
    /// 0 for the start of the edge, 1 for its end
    pub end: usize,
    pub w: f64,
    /// direction away from the junction, and the point where it starts
    pub o: P2,
    pub p: P3,
    /// where the crossing road ends, and how skew its edge lies
    pub t: f64,
    pub k: f64,
    /// from where to where the zebra crossing runs
    pub zebra: Option<P2>,
    /// where vehicles stop
    pub ds: f64,
    /// 0 for the main road, 1 for the side road
    pub g: u8,
    /// number of the zebra crossing in `RoadNet::zebras`
    pub z: Option<usize>,
    /// this crossing was not listed with the street and still has to be painted; a plain one is not painted at all
    pub fresh: bool,
    pub plain: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Junction {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    /// distance from the middle of the map
    pub r: f64,
    pub arms: Vec<usize>,
    /// it has traffic lights
    pub sig: bool,
    /// its place in the cycle, and how long the main road and the side road have green
    pub off: f64,
    pub ga: f64,
    pub gb: f64,
    /// side roads as wide as the main one: everybody gives way
    pub even: bool,
    /// number of ways through it
    pub ways: usize,
}
#[derive(Clone, Debug, Default)]
pub struct Zebra {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    /// direction of walking, and along the road away from the junction
    pub d: P2,
    pub o: P2,
    /// half its length and half its depth
    pub half: f64,
    pub deep: f64,
    /// it is divided into m cells from number `cell` on, that either walkers or vehicles may hold
    pub cell: usize,
    pub m: usize,
    pub size: f64,
    pub junction: usize,
    pub sig: bool,
    pub g: u8,
    pub arm: usize,
    pub av: bool,
    /// people can reach it from both sides
    pub open: bool,
}

/// The network. A track is a lane of an edge or a way through a junction; -1 stands for none.
#[derive(Clone, Debug, Default)]
pub struct RoadNet {
    /// number of tracks
    pub n: usize,
    /// six numbers for every point of every track: x, y, z, direction x, 0, direction z
    pub pts: Vec<f32>,
    /// first point and number of steps of each track
    pub p0: Vec<i32>,
    pub m: Vec<i32>,
    pub len: Vec<f32>,
    /// usual speed
    pub v: Vec<f32>,
    /// 1 for lanes, 0 for ways through a junction
    pub lane: Vec<i32>,
    /// the ways that leave a lane: out_n of them in `outs` from number out0 on
    pub outs: Vec<i32>,
    pub out0: Vec<i32>,
    pub out_n: Vec<i32>,
    /// the track that follows, where there is only one
    pub next: Vec<i32>,
    /// a vehicle has to ask before it enters
    pub gate: Vec<i32>,
    pub from: Vec<i32>,
    pub to: Vec<i32>,
    pub jun: Vec<i32>,
    /// phase of the lights that lets it in
    pub grp: Vec<i32>,
    pub prio: Vec<f32>,
    /// 0 straight on, 1 right, -1 left
    pub turn: Vec<i32>,
    /// ways that come too close: cf_n of them in `cf_t` from number cf0 on, and up to where they do in `cf_b`
    pub cf0: Vec<i32>,
    pub cf_n: Vec<i32>,
    pub cf_t: Vec<i32>,
    pub cf_b: Vec<f32>,
    /// cells of the zebra crossings it passes on the way in and out: first cell * 64 + number of further ones
    pub zi: Vec<i32>,
    pub zo: Vec<i32>,
    pub zr: Vec<f32>,
    pub div: Vec<f32>,
    /// neighbouring lanes in the same direction
    pub left: Vec<i32>,
    pub right: Vec<i32>,
    pub tight: Vec<f32>,
    /// vehicles to the metre
    pub want: Vec<f32>,
    pub stage: Vec<i32>,
    pub big: Vec<i32>,
    pub fast: Vec<i32>,
    pub port: Vec<i32>,
    pub wrap: Vec<i32>,
    /// distance to the next lane
    pub apart: Vec<f32>,
    pub dead: Vec<i32>,
    /// where buses stop, set by `street::furnish`
    pub stop: Vec<f32>,
    pub edges: Vec<Edge>,
    pub arms: Vec<Arm>,
    pub junctions: Vec<Junction>,
    pub zebras: Vec<Zebra>,
    /// number of cells of all zebra crossings
    pub cells: usize,
}

/// Lanes of one direction, measured from the centre line.
pub fn lanes_for(one: bool, av: bool, w: f64) -> Vec<f64> {
    match (one, av) {
        (true, _) => vec![0.0],
        (_, true) if w > 12.0 => vec![2.85, 6.15, 9.45],
        (_, true) => vec![2.35, 5.95],
        _ if w > 8.5 => vec![3.0],
        _ if w > 6.0 => vec![w * 0.5 - 1.2],
        _ => vec![w * 0.48],
    }
}
/// Distance on the plan.
pub fn hyp(a: P3, b: P3) -> f64 {
    hypot(a[0] - b[0], a[2] - b[2])
}
/// Where two segments cross on the plan, as shares of both.
pub fn crossing(a: P3, b: P3, c: P3, d: P3) -> Option<P2> {
    let (rx, rz, sx, sz) = (b[0] - a[0], b[2] - a[2], d[0] - c[0], d[2] - c[2]);
    let q = rx * sz - rz * sx;
    if q.abs() < 1e-6 {
        return None;
    }
    let t = ((c[0] - a[0]) * sz - (c[2] - a[2]) * sx) / q;
    let u = ((c[0] - a[0]) * rz - (c[2] - a[2]) * rx) / q;
    ((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)).then_some([t, u])
}
/// A line set off from a curved shore ties itself into loops at tight corners: cuts them out.
pub fn unloop(mut p: Vec<P3>) -> Vec<P3> {
    let mut i = 0;
    while i + 2 < p.len() {
        for j in (i + 2..=(p.len() - 2).min(i + 12)).rev() {
            if let Some([t, _]) = crossing(p[i], p[i + 1], p[j], p[j + 1]) {
                let (a, b) = (p[i], p[i + 1]);
                p.splice(i + 1..=j, [[lerp(a[0], b[0], t), a[1], lerp(a[2], b[2], t)]]);
                break;
            }
        }
        i += 1;
    }
    p
}

impl Edge {
    /// An edge with the properties of a street.
    fn of(s: &Street, p: Vec<P3>) -> Self {
        let mut c = vec![0.0; p.len()];
        for i in 1..p.len() {
            c[i] = c[i - 1] + hyp(p[i], p[i - 1]);
        }
        let len = c.last().copied().unwrap_or_default();
        let Street { w, av, deck, one, off, brick, quay, trucks, u0, .. } = *s;
        Self { p, c, len, w, av, deck, one, off, brick, quay, trucks, u0, ..Self::default() }
    }
    /// How far the lanes along it, or back, lie to the right of its centre line as seen by their drivers.
    fn offsets(&self, back: bool) -> Vec<f64> {
        match self.one {
            0 => lanes_for(false, self.av, self.w),
            _ if back => vec![-self.off],
            _ => vec![self.off],
        }
    }
    /// The point s metres along it.
    pub fn spot(&self, s: f64) -> P3 {
        let s = clamp(s, 0.0, self.len);
        let (mut a, mut b) = (0, self.c.len() - 1);
        while b - a > 1 {
            let m = (a + b) >> 1;
            if self.c[m] <= s {
                a = m;
            } else {
                b = m;
            }
        }
        let t = (s - self.c[a]) / or1(self.c[b] - self.c[a]);
        let (p, q) = (self.p[a], self.p[b]);
        [lerp(p[0], q[0], t), lerp(p[1], q[1], t), lerp(p[2], q[2], t)]
    }
    /// Its direction on the plan there.
    pub fn heading(&self, s: f64) -> P2 {
        let (a, b) = (self.spot(s - 2.5), self.spot(s + 2.5));
        let n = or1(hyp(a, b));
        [(b[0] - a[0]) / n, (b[2] - a[2]) / n]
    }
    /// The point d metres from one of its ends (0 or 1), and the direction away from that end.
    fn at_end(&self, end: usize, d: f64) -> (P3, P2) {
        let s = if end == 1 { self.len - d } else { d };
        let h = self.heading(s);
        (self.spot(s), if end == 1 { [-h[0], -h[1]] } else { h })
    }
    /// Height of the drawn road between two arms, `lat` metres to the right of its centre line: the slope begins at the
    /// edge of the crossing, which may lie askew.
    fn level(&self, a: &Arm, b: &Arm, s: f64, lat: f64) -> f64 {
        let (u0, u1) = (a.t, self.len - b.t);
        let (v0, v1) = (u0 + a.k * lat, u1 + b.k * lat);
        let s = if v1 - v0 < 1.0 || u1 - u0 < 1.0 {
            s
        } else if s <= v0 {
            s.min(u0)
        } else if s >= v1 {
            s.max(u1)
        } else {
            lerp(u0, u1, (s - v0) / (v1 - v0))
        };
        self.spot(s)[1]
    }
}
impl RoadNet {
    /// The point d metres from one end of an edge, and the direction away from that end.
    pub fn at(&self, edge: usize, end: usize, d: f64) -> (P3, P2) {
        self.edges[edge].at_end(end, d)
    }
    /// Height of the drawn road, `lat` metres to the right of its centre line.
    pub fn level(&self, edge: usize, s: f64, lat: f64) -> f64 {
        let e = &self.edges[edge];
        match (e.ja, e.jb) {
            (Some(a), Some(b)) => e.level(&self.arms[a], &self.arms[b], s, lat),
            _ => e.spot(s)[1],
        }
    }
    /// Lanes that lead to the junction along an arm, and those that leave it, from the centre line outwards.
    pub fn lanes_in(&self, arm: usize) -> &[i32] {
        let a = &self.arms[arm];
        &self.edges[a.edge].lanes[1 - a.end]
    }
    pub fn lanes_out(&self, arm: usize) -> &[i32] {
        let a = &self.arms[arm];
        &self.edges[a.edge].lanes[a.end]
    }
    /// A green median runs between the stop lines of an avenue that is wide enough: from where to where.
    pub fn median(&self, edge: usize) -> Option<P2> {
        let e = &self.edges[edge];
        if !e.av || e.w < 12.0 || e.deck || e.ring || radius(e.mid[0], e.mid[2]) > 2300.0 {
            return None;
        }
        let (s0, s1) = (self.arms[e.ja?].ds + 0.7, e.len - self.arms[e.jb?].ds - 0.7);
        (s1 - s0 >= 8.0).then_some([s0, s1])
    }
}

/// Joins all listed streets.
pub fn road_net(city: &City) -> RoadNet {
    step!("roadNet", RoadNet::default());
    let (mut pieces, mut meets) = lines::pieces(&city.streets);
    let nodes = junctions::survey(&mut pieces, &mut meets, &city.circles);
    let used = junctions::used(&pieces, &meets);
    let (mut net, sites) = junctions::connect(&pieces, &used, &nodes, &city.circles);

    let mut tracks = tracks::Tracks::default();
    for e in &mut net.edges {
        let arms = e.ja.zip(e.jb).map(|(a, b)| [&net.arms[a], &net.arms[b]]);
        e.lanes = tracks.lanes(e, arms).map(|l| l.into_iter().map(|t| t as i32).collect());
    }
    for h in &city.highways {
        tracks.expressway(h);
    }
    for (j, site) in sites.into_iter().enumerate() {
        signals::rank(&mut net, j);
        signals::zebras(&mut net, j);
        let ground = curves::Surface::new(site.node, &pieces);
        let layout = turns::Layout { net: &net, tracks: &tracks, ground, turn: site.turn };
        let ways = layout.ways(&net.junctions[j].arms);
        let mut conflicts = conflicts::Conflicts::new(&net, j, &ways);
        conflicts.lay(&mut tracks);
        conflicts.list(&mut tracks);
        net.junctions[j].ways = ways.len();
    }
    tracks.close_dead_ends();
    tracks.finish(&mut net);
    net
}

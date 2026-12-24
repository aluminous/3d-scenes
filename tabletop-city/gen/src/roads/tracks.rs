//! The lines that vehicles run along, and the lanes of streets and expressways.

use super::*;

/// A point of a track, and the direction there on the plan.
#[derive(Clone, Copy, Debug, Default)]
pub struct Bead {
    pub p: P3,
    pub d: P2,
}
impl Bead {
    /// Between two of them; the direction is only blended.
    pub fn mix(a: &Self, b: &Self, t: f64) -> Self {
        let (p, q) = (a.p, b.p);
        Self { p: [lerp(p[0], q[0], t), lerp(p[1], q[1], t), lerp(p[2], q[2], t)], d: mix2(a.d, b.d, t) }
    }
}

/// The tracks while the network is built.
#[derive(Default)]
pub struct Tracks {
    pub list: Vec<Track>,
    points: Vec<Point>,
    /// the first and the last bead of each track, with full precision
    ends: Vec<[Bead; 2]>,
    pub outs: Vec<u32>,
    pub conflicts: Vec<Conflict>,
}
impl Tracks {
    /// Adds a track and returns its number.
    pub fn add(&mut self, line: &[Bead], t: Track) -> usize {
        let len = line.windows(2).fold(0.0, |len, w| {
            let [x, y, z] = [0, 1, 2].map(|k| w[1].p[k] - w[0].p[k]);
            len + (x * x + y * y + z * z).sqrt()
        });
        self.list.push(Track { points: Span::new(self.points.len(), line.len()), len: len as f32, ..t });
        self.points.extend(line.iter().map(|b| Point { p: b.p.map(|v| v as f32), d: b.d.map(|v| v as f32) }));
        self.ends.push([line[0], line[line.len() - 1]]);
        self.list.len() - 1
    }
    /// The beads at both ends of a track.
    pub fn start(&self, t: usize) -> Bead {
        self.ends[t][0]
    }
    pub fn end(&self, t: usize) -> Bead {
        self.ends[t][1]
    }
    /// Tells lanes that run side by side of each other; they are listed from the centre line outwards.
    fn neighbours(&mut self, lanes: &[usize]) {
        for w in lanes.windows(2) {
            self.list[w[0]].right = w[1].into();
            self.list[w[1]].left = w[0].into();
        }
    }

    /// Lays the lanes of an edge; `arms` are those at its ends. Returns their numbers, along the edge and against it.
    pub fn lanes(&mut self, e: &Edge, arms: Option<[&Arm; 2]>) -> [Vec<usize>; 2] {
        let fewer = lerp(1.0, 0.42, smooth(700.0, 1900.0, radius(e.mid[0], e.mid[2])));
        let plain = Track {
            width: match e {
                _ if e.w < 6.0 || e.brick => Width::Narrow,
                _ if e.av => Width::Wide,
                _ => Width::Usual,
            },
            trucks: e.trucks,
            apart: if e.av && e.w < 12.0 { 3.6 } else { 3.3 },
            density: (usual_traffic(e) * fewer) as f32,
            lane: true,
            ..Track::default()
        };
        [false, true].map(|back| {
            if e.one != 0 && (e.one < 0) != back {
                return Vec::new();
            }
            let mut lanes = Vec::new();
            for (n, lat) in e.offsets(back).into_iter().enumerate() {
                let v = usual_speed(e) - if e.av { n as f64 * 0.6 } else { 0.0 };
                lanes.push(self.add(&lane_line(e, arms, back, lat), Track { v: v as f32, ..plain }));
            }
            if e.ring {
                lanes.iter().for_each(|&id| self.list[id].next = id.into());
            }
            self.neighbours(&lanes);
            lanes
        })
    }

    /// Lays the lanes of an expressway: long ones that begin and end far out in the haze.
    pub fn expressway(&mut self, h: &Highway) {
        let (path, m) = (&h.path, (h.path.len / 15.0).ceil() as usize);
        for back in [false, true] {
            let lanes = [2.7, 6.2, 9.8].map(|off| {
                let bead = |i: usize| {
                    let part = i as f64 / m as f64;
                    let x = if back { 1.0 - part } else { part } * path.len;
                    let (q, d, k) = (path.at(x), path.dir(x), if back { -1.0 } else { 1.0 });
                    let g = or1(hypot(d[0], d[2]));
                    let p = [q[0] - d[2] / g * k * off, q[1], q[2] + d[0] / g * k * off];
                    Bead { p, d: [d[0] / g * k, d[2] / g * k] }
                };
                (0..=m).map(bead).collect::<Vec<_>>()
            });
            let mut ids = Vec::with_capacity(3);
            for (l, line) in lanes.iter().enumerate() {
                let (v, density) = (25.0 - l as f64 * 2.6, h.n / path.len / 6.0);
                let t = Track {
                    v: v as f32,
                    density: density as f32,
                    width: Width::Wide,
                    apart: 3.55,
                    lane: true,
                    expressway: true,
                    ..Track::default()
                };
                let id = self.add(line, t);
                self.list[id].next = id.into();
                ids.push(id);
            }
            self.neighbours(&ids);
        }
    }

    /// Lanes that lead nowhere stay empty.
    pub fn close_dead_ends(&mut self) {
        for t in &mut self.list {
            t.dead = t.lane && t.outs.is_empty() && t.next == Id::NONE;
        }
        loop {
            let mut found = false;
            for i in 0..self.list.len() {
                let t = &self.list[i];
                let open = t.lane && !t.outs.is_empty() && !t.dead;
                if open && self.outs[t.outs.range()].iter().all(|&k| self.leads_nowhere(k)) {
                    self.list[i].dead = true;
                    found = true;
                }
            }
            if !found {
                break;
            }
        }
        for t in self.list.iter_mut().filter(|t| t.dead) {
            t.density = 0.0;
        }
    }
    fn leads_nowhere(&self, way: u32) -> bool {
        self.list[way as usize].to.get().is_some_and(|t| self.list[t].dead)
    }
    /// Hands them over to the network.
    pub fn finish(self, net: &mut RoadNet) {
        (net.tracks, net.points, net.outs, net.conflicts) = (self.list, self.points, self.outs, self.conflicts);
    }
}

/// How fast the innermost lane is.
fn usual_speed(e: &Edge) -> f64 {
    match e {
        _ if e.trucks => 6.0,
        _ if e.quay => 11.0,
        _ if e.av => 13.5,
        _ if e.brick => 7.0,
        _ if e.deck => 12.0,
        _ if e.w < 4.4 => 9.0,
        _ => 10.5,
    }
}
/// Vehicles to the metre on every lane, in the middle of the town.
fn usual_traffic(e: &Edge) -> f64 {
    match e {
        _ if e.av => 0.0128,
        _ if e.quay => 0.0095,
        _ if e.brick => 0.004,
        _ if e.trucks => 0.011,
        _ if e.deck => 0.009,
        _ => 0.0052,
    }
}

/// A lane from stop line to stop line, `lat` metres to the right of the centre line as seen by the driver.
fn lane_line(e: &Edge, arms: Option<[&Arm; 2]>, back: bool, lat: f64) -> Vec<Bead> {
    let (s0, s1) = match (arms, back) {
        (None, false) => (0.0, e.len),
        (None, true) => (e.len, 0.0),
        (Some([a, b]), false) => (a.ds + a.k * lat, e.len - (b.ds - b.k * lat)),
        (Some([a, b]), true) => (e.len - (b.ds + b.k * lat), a.ds - a.k * lat),
    };
    let bead = |s: f64| {
        let (p, h) = (e.spot(s), e.heading(s));
        let d = if back { [-h[0], -h[1]] } else { h };
        let y = match arms {
            Some([a, b]) => e.level(a, b, s, if back { -lat } else { lat }),
            None => p[1],
        };
        Bead { p: [p[0] - d[1] * lat, y, p[2] + d[0] * lat], d }
    };
    let part = |t: f64| bead(lerp(s0, s1, t));
    let (a, b) = (bead(s0), bead(s1));
    let bend = |t: f64| {
        let (m, l) = (part(t).p, Bead::mix(&a, &b, t).p);
        (m[0] - l[0]).abs() + (m[1] - l[1]).abs() + (m[2] - l[2]).abs()
    };
    if [0.12, 0.3, 0.5, 0.7, 0.88].iter().all(|t| bend(*t) < 0.06) {
        // a straight one needs no points between its ends
        let l = or1(hyp(a.p, b.p));
        let d = [(b.p[0] - a.p[0]) / l, (b.p[2] - a.p[2]) / l];
        return [0.0, 1.0].map(|t| Bead { d, ..part(t) }).to_vec();
    }
    let n = ((s1 - s0).abs() / 6.0).ceil().max(2.0);
    (0..=n as usize).map(|i| part(i as f64 / n)).collect()
}

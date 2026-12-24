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

/// A track while the network is built; see `RoadNet` for the meaning of the fields.
#[derive(Clone, Debug)]
pub struct Track {
    pub first: usize,
    pub steps: usize,
    pub len: f64,
    pub v: f64,
    pub lane: bool,
    /// from which of the `outs` on, and how many
    pub outs: (usize, usize),
    pub next: Option<usize>,
    pub gate: bool,
    pub from: Option<usize>,
    pub to: Option<usize>,
    pub junction: Option<usize>,
    pub grp: Option<u8>,
    pub prio: f64,
    pub turn: i32,
    /// from which of the conflicts on, and how many
    pub conflicts: (usize, usize),
    /// first cell of a zebra crossing, and number of further ones
    pub zi: Option<(usize, usize)>,
    pub zo: Option<(usize, usize)>,
    pub zr: f64,
    pub div: f64,
    pub left: Option<usize>,
    pub right: Option<usize>,
    pub tight: f64,
    pub want: f64,
    pub stage: i32,
    pub big: i32,
    pub fast: bool,
    pub port: bool,
    pub wrap: bool,
    pub apart: f64,
    pub dead: bool,
}
impl Default for Track {
    fn default() -> Self {
        Self {
            first: 0,
            steps: 0,
            len: 0.0,
            v: 11.0,
            lane: true,
            outs: (0, 0),
            next: None,
            gate: false,
            from: None,
            to: None,
            junction: None,
            grp: None,
            prio: 0.0,
            turn: 0,
            conflicts: (0, 0),
            zi: None,
            zo: None,
            zr: 0.0,
            div: 0.0,
            left: None,
            right: None,
            tight: 99.0,
            want: 0.0,
            stage: 0,
            big: 0,
            fast: false,
            port: false,
            wrap: false,
            apart: 3.3,
            dead: false,
        }
    }
}

/// All tracks, with full precision until the network is finished.
#[derive(Default)]
pub struct Tracks {
    pub list: Vec<Track>,
    pub beads: Vec<Bead>,
    pub outs: Vec<usize>,
    /// tracks that come too close, and up to where they do
    pub conflicts: Vec<(usize, f64)>,
}
impl Tracks {
    /// Adds a track and returns its number.
    pub fn add(&mut self, line: &[Bead], t: Track) -> usize {
        let len = line.windows(2).fold(0.0, |len, w| {
            let [x, y, z] = [0, 1, 2].map(|k| w[1].p[k] - w[0].p[k]);
            len + (x * x + y * y + z * z).sqrt()
        });
        self.list.push(Track { first: self.beads.len(), steps: line.len() - 1, len, ..t });
        self.beads.extend_from_slice(line);
        self.list.len() - 1
    }
    /// The bead at the start of a track.
    pub fn start(&self, t: usize) -> Bead {
        self.beads[self.list[t].first]
    }
    pub fn end(&self, t: usize) -> Bead {
        self.beads[self.list[t].first + self.list[t].steps]
    }
    /// Tells lanes that run side by side of each other; they are listed from the centre line outwards.
    fn neighbours(&mut self, lanes: &[usize]) {
        for w in lanes.windows(2) {
            self.list[w[0]].right = Some(w[1]);
            self.list[w[1]].left = Some(w[0]);
        }
    }

    /// Lays the lanes of an edge; `arms` are those at its ends. Returns their numbers, along the edge and against it.
    pub fn lanes(&mut self, e: &Edge, arms: Option<[&Arm; 2]>) -> [Vec<usize>; 2] {
        let plain = Track {
            big: match e {
                _ if e.w < 6.0 || e.brick => 0,
                _ if e.av => 2,
                _ => 1,
            },
            port: e.trucks,
            apart: if e.av && e.w < 12.0 { 3.6 } else { 3.3 },
            v: usual_speed(e),
            want: usual_traffic(e) * lerp(1.0, 0.42, smooth(700.0, 1900.0, radius(e.mid[0], e.mid[2]))),
            ..Track::default()
        };
        [false, true].map(|back| {
            if e.one != 0 && (e.one < 0) != back {
                return Vec::new();
            }
            let mut lanes = Vec::new();
            for (n, lat) in e.offsets(back).into_iter().enumerate() {
                let v = if e.av { plain.v - n as f64 * 0.6 } else { plain.v };
                lanes.push(self.add(&lane_line(e, arms, back, lat), Track { v, ..plain.clone() }));
            }
            if e.ring {
                lanes.iter().for_each(|&id| self.list[id].next = Some(id));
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
                let v = 25.0 - l as f64 * 2.6;
                let want = h.n / path.len / 6.0;
                let id =
                    self.add(line, Track { v, want, big: 2, fast: true, wrap: true, apart: 3.55, ..Track::default() });
                self.list[id].next = Some(id);
                ids.push(id);
            }
            self.neighbours(&ids);
        }
    }

    /// Lanes that lead nowhere stay empty.
    pub fn close_dead_ends(&mut self) {
        for t in &mut self.list {
            t.dead = t.lane && t.outs.1 == 0 && t.next.is_none();
        }
        loop {
            let mut found = false;
            for i in 0..self.list.len() {
                let t = &self.list[i];
                let (o, n) = t.outs;
                if t.lane && n > 0 && !t.dead && self.outs[o..o + n].iter().all(|&k| self.leads_nowhere(k)) {
                    self.list[i].dead = true;
                    found = true;
                }
            }
            if !found {
                break;
            }
        }
        for t in self.list.iter_mut().filter(|t| t.dead) {
            t.want = 0.0;
        }
    }
    fn leads_nowhere(&self, way: usize) -> bool {
        self.list[way].to.is_some_and(|t| self.list[t].dead)
    }

    /// Writes all tracks into the lists of the network.
    pub fn finish(self, net: &mut RoadNet) {
        let list = &self.list;
        net.n = list.len();
        net.pts =
            self.beads.iter().flat_map(|b| [b.p[0], b.p[1], b.p[2], b.d[0], 0.0, b.d[1]]).map(|v| v as f32).collect();
        net.outs = self.outs.iter().map(|&t| t as i32).collect();
        net.cf_t = self.conflicts.iter().map(|c| c.0 as i32).collect();
        net.cf_b = self.conflicts.iter().map(|c| c.1 as f32).collect();
        let whole = |f: fn(&Track) -> i32| -> Vec<i32> { list.iter().map(f).collect() };
        let float = |f: fn(&Track) -> f64| -> Vec<f32> { list.iter().map(|t| f(t) as f32).collect() };
        fn number(t: Option<usize>) -> i32 {
            t.map_or(-1, |t| t as i32)
        }
        fn cells(z: Option<(usize, usize)>) -> i32 {
            z.map_or(-1, |(first, more)| (first * 64 + more) as i32)
        }
        net.p0 = whole(|t| t.first as i32);
        net.m = whole(|t| t.steps as i32);
        net.len = float(|t| t.len);
        net.v = float(|t| t.v);
        net.lane = whole(|t| t.lane.into());
        net.out0 = whole(|t| t.outs.0 as i32);
        net.out_n = whole(|t| t.outs.1 as i32);
        net.next = whole(|t| number(t.next));
        net.gate = whole(|t| t.gate.into());
        net.from = whole(|t| number(t.from));
        net.to = whole(|t| number(t.to));
        net.jun = whole(|t| number(t.junction));
        net.grp = whole(|t| t.grp.map_or(-1, i32::from));
        net.prio = float(|t| t.prio);
        net.turn = whole(|t| t.turn);
        net.cf0 = whole(|t| t.conflicts.0 as i32);
        net.cf_n = whole(|t| t.conflicts.1 as i32);
        net.zi = whole(|t| cells(t.zi));
        net.zo = whole(|t| cells(t.zo));
        net.zr = float(|t| t.zr);
        net.div = float(|t| t.div);
        net.left = whole(|t| number(t.left));
        net.right = whole(|t| number(t.right));
        net.tight = float(|t| t.tight);
        net.want = float(|t| t.want);
        net.stage = whole(|t| t.stage);
        net.big = whole(|t| t.big);
        net.fast = whole(|t| t.fast.into());
        net.port = whole(|t| t.port.into());
        net.wrap = whole(|t| t.wrap.into());
        net.apart = float(|t| t.apart);
        net.dead = whole(|t| t.dead.into());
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

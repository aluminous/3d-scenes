//! Which ways through a junction come too close to each other, and where vehicles may wait inside it.

use super::curves::SPACING;
use super::junctions::along;
use super::tracks::{Bead, Tracks};
use super::turns::{Turn, Way};
use super::*;

/// The middle lines of two vehicles that pass each other are at least this far apart.
const GAP: f64 = 3.02;

/// Another way that comes too close.
struct Hit {
    other: usize,
    /// where the marks begin that tell for each point of this way, and of the other one, whether it lies there
    mine: usize,
    theirs: usize,
}
/// How vehicles pass along a way.
#[derive(Default)]
struct Passage {
    hits: Vec<Hit>,
    /// how far it runs beside another way from the same lane
    fork: f64,
    /// vehicles have to ask before they enter
    gate: bool,
    /// where its stages begin, and where the last one ends
    cuts: Vec<f64>,
    /// the tracks of its stages
    ids: Vec<usize>,
}

/// All that the ways through a junction have to do with each other.
pub struct Conflicts<'a> {
    net: &'a RoadNet,
    number: usize,
    ways: &'a [Way],
    passages: Vec<Passage>,
    marks: Vec<bool>,
}
impl<'a> Conflicts<'a> {
    pub fn new(net: &'a RoadNet, number: usize, ways: &'a [Way]) -> Self {
        let passages = ways.iter().map(|_| Passage::default()).collect();
        let mut c = Self { net, number, ways, passages, marks: Vec::new() };
        if c.junction().arms.len() > 1 {
            c.compare();
        }
        c
    }
    fn junction(&self) -> &'a Junction {
        &self.net.junctions[self.number]
    }

    /// Finds the ways that come too close.
    fn compare(&mut self) {
        let boxes: Vec<[P2; 2]> = self.ways.iter().map(|w| bounds(&w.curve.line)).collect();
        for i in 0..self.ways.len() {
            for j in i + 1..self.ways.len() {
                let ([a0, a1], [b0, b1]) = (boxes[i], boxes[j]);
                if (0..2).any(|k| a0[k] > b1[k] + 2.7 || b0[k] > a1[k] + 2.7) {
                    continue;
                }
                let (a, b) = (&self.ways[i], &self.ways[j]);
                let (na, nb) = (a.curve.line.len(), b.curve.line.len());
                let mine = self.marks.len();
                let theirs = mine + na;
                self.marks.resize(theirs + nb, false);
                let (first, second) = self.marks[mine..].split_at_mut(na);
                if !mark(&a.curve.line, &b.curve.line, boxes[j], first, second) {
                    self.marks.truncate(mine);
                } else if a.from == b.from {
                    let together = first[..na.min(nb) - 1].iter().take_while(|m| **m).count();
                    let d = together as f64 / (na - 1) as f64 * a.curve.len + 2.0;
                    for c in [i, j] {
                        self.passages[c].fork = self.passages[c].fork.max(d);
                    }
                } else {
                    self.passages[i].hits.push(Hit { other: j, mine, theirs });
                    self.passages[j].hits.push(Hit { other: i, mine: theirs, theirs: mine });
                }
            }
        }
    }

    /// Divides the ways into stages and lays a track for each: turning vehicles may wait inside the junction, before the
    /// lanes that come towards them or before the crossing of the road into which they turn.
    pub fn lay(&mut self, tracks: &mut Tracks) {
        for i in 0..self.ways.len() {
            let stop = self.stop(i);
            let line = &self.ways[i].curve;
            let cuts: Vec<f64> = [0.0].into_iter().chain(stop).chain([line.len]).collect();
            let plain = self.track(i, tracks);
            let mut ids: Vec<usize> = Vec::with_capacity(2);
            for (s, c) in cuts.windows(2).enumerate() {
                let t = self.stage(i, s, s == cuts.len() - 2, plain);
                let id = tracks.add(&line.part(c[0], c[1]), t);
                if let Some(before) = ids.last() {
                    tracks.list[*before].next = id.into();
                }
                ids.push(id);
            }
            (self.passages[i].cuts, self.passages[i].ids) = (cuts, ids);
        }
    }
    /// What the tracks of all stages of way i have in common.
    fn track(&self, i: usize, tracks: &Tracks) -> Track {
        let (w, passage) = (&self.ways[i], &self.passages[i]);
        let v = clamp((2.7 * w.curve.tight).sqrt(), 3.1, 13.5) as f32;
        Track {
            v: v.min(tracks.list[w.from].v.max(tracks.list[w.to].v)),
            gate: passage.gate,
            from: w.from.into(),
            to: w.to.into(),
            next: w.to.into(),
            junction: self.number.into(),
            prio: self.priority(w),
            turn: match w.turn {
                Turn::Ahead => 0,
                Turn::Right => 1,
                Turn::Left | Turn::Back => -1,
            },
            fork: passage.fork as f32,
            ..Track::default()
        }
    }
    /// One stage of way i: the first one waits for the lights and passes the crossing on the way in, the last one that on
    /// the way out.
    fn stage(&self, i: usize, stage: usize, last: bool, mut t: Track) -> Track {
        let w = &self.ways[i];
        let (a, b) = (&self.net.arms[w.a], &self.net.arms[w.b]);
        t.stage = stage as u8;
        if stage == 0 {
            t.phase = self.junction().sig.then_some(a.g);
            if t.gate {
                t.enter = self.cells(a, w.lat[0]);
                t.entered = a.zebra.map_or(0.0, |z| a.ds - z[0] + 0.4) as f32;
            }
        }
        if t.gate && last {
            t.exit = self.cells(b, w.lat[1]);
        }
        t
    }
    /// Whether vehicles have to ask before they enter way i, and where they may stop on it to ask once more.
    fn stop(&mut self, i: usize) -> Option<f64> {
        let (net, w, j) = (self.net, &self.ways[i], self.junction());
        let (a, b, len) = (&net.arms[w.a], &net.arms[w.b], w.curve.len);
        let c = &mut self.passages[i];
        c.gate = j.arms.len() > 2 || a.z.is_some() || b.z.is_some();
        if !c.gate {
            // at a plain bend, only lanes that merge take turns
            c.hits.retain(|h| self.ways[h.other].to == w.to);
            c.gate = !c.hits.is_empty();
        }
        if !c.gate {
            return None;
        }
        if j.arms.len() > 2 && w.turn == Turn::Left && j.sig {
            let n = w.curve.line.len();
            let mut s = len;
            for h in &c.hits {
                let o = &self.ways[h.other];
                if o.turn != Turn::Left && along(&net.arms[o.a], a) < -0.7 {
                    let first = self.marks[h.mine..h.mine + n].iter().take_while(|m| !**m).count();
                    s = s.min((first as f64 - 0.5) / (n - 1) as f64 * len);
                }
            }
            return (s > 9.6 && s < len - 5.0).then_some(s);
        }
        let s = len - (b.ds - b.zebra?[0]) - 0.7;
        (w.turn == Turn::Right && s > 9.2 && s < len - 3.0).then_some(s)
    }
    /// Main roads come first, and those who go straight on before those who turn.
    fn priority(&self, w: &Way) -> f32 {
        let j = self.junction();
        let main = !j.sig && !j.even && j.arms.len() > 2 && self.net.arms[w.a].g == 0;
        let turn = match w.turn {
            Turn::Ahead => 2.0,
            Turn::Right => 1.5,
            Turn::Left | Turn::Back => 1.0,
        };
        if main {
            4.0 + turn
        } else {
            turn
        }
    }
    /// The cells of the zebra crossing on an arm that a vehicle needs, `lat` metres beside the middle of the road.
    fn cells(&self, a: &Arm, lat: f64) -> Span {
        let Some(z) = a.z.map(|z| &self.net.zebras[z]) else { return Span::default() };
        let (c, m) = (lat * z.half / a.w + z.half, if z.sig { 1.6 } else { 2.6 });
        let cell = |c: f64| clamp((c / z.size).floor(), 0.0, z.m as f64 - 1.0) as usize;
        let (first, last) = (cell(c - m), cell(c + m));
        Span::new(z.cell + first, last - first + 1)
    }

    /// Lists for every track the others that come too close, and for every lane the ways that leave it.
    pub fn list(&self, tracks: &mut Tracks) {
        let signals = self.junction().sig;
        let phase = |w: &Way| self.net.arms[w.a].g;
        for (w, c) in self.ways.iter().zip(&self.passages) {
            for (s, &id) in c.ids.iter().enumerate() {
                let start = tracks.conflicts.len();
                for h in &c.hits {
                    let (o, oc) = (&self.ways[h.other], &self.passages[h.other]);
                    let both_left = w.turn == Turn::Left && o.turn == Turn::Left;
                    let from_start = s == 0 && (!signals || phase(o) != phase(w) || both_left);
                    if !from_start && self.reach(w, h.mine, &c.cuts[s..]).is_none() {
                        continue;
                    }
                    for (t, &id2) in oc.ids.iter().enumerate() {
                        if let Some(e) = self.reach(o, h.theirs, &oc.cuts[t..]).filter(|e| *e >= 0.0) {
                            tracks.conflicts.push(Conflict { way: id2 as u32, until: (e + 1.4) as f32 });
                        }
                    }
                }
                tracks.list[id].conflicts = Span::new(start, tracks.conflicts.len() - start);
            }
        }
        for (i, w) in self.ways.iter().enumerate() {
            if self.ways[..i].iter().any(|o| o.from == w.from) {
                continue;
            }
            let start = tracks.outs.len();
            let same = self.ways.iter().zip(&self.passages).filter(|(o, _)| o.from == w.from);
            tracks.outs.extend(same.map(|(_, c)| c.ids[0] as u32));
            tracks.list[w.from].outs = Span::new(start, tracks.outs.len() - start);
        }
    }
    /// Up to where the marks on a way lie in the stage that begins at cuts[0] and ends at cuts[1], measured from its start.
    fn reach(&self, w: &Way, marks: usize, cuts: &[f64]) -> Option<f64> {
        let n = w.curve.line.len();
        let at = |k: usize| k as f64 / (n - 1) as f64 * w.curve.len;
        let inside = |k: &usize| self.marks[marks + k] && at(*k) >= cuts[0] - 0.8 && at(*k) <= cuts[1] + 0.8;
        (0..n).rev().find(inside).map(|k| at(k) - cuts[0])
    }
}

/// The rectangle round a line: least and greatest x and z.
fn bounds(line: &[Bead]) -> [P2; 2] {
    line.iter().fold([[1e9; 2], [-1e9; 2]], |[lo, hi], b| {
        [[lo[0].min(b.p[0]), lo[1].min(b.p[2])], [hi[0].max(b.p[0]), hi[1].max(b.p[2])]]
    })
}
/// Marks the points of two lines that lie closer than `GAP` to the other one; tells whether there are any. The second
/// line lies between the corners lo and hi.
fn mark(a: &[Bead], b: &[Bead], [lo, hi]: [P2; 2], on_a: &mut [bool], on_b: &mut [bool]) -> bool {
    let mut any = false;
    for (p, on) in a.iter().zip(on_a) {
        let p = [p.p[0], p.p[2]];
        if (0..2).any(|k| p[k] < lo[k] - GAP || p[k] > hi[k] + GAP) {
            continue;
        }
        let mut i = 0;
        while i < b.len() {
            let (x, z) = (p[0] - b[i].p[0], p[1] - b[i].p[2]);
            let far = x * x + z * z;
            if far < GAP * GAP {
                (*on, on_b[i], any) = (true, true, true);
                i += 1;
            } else {
                // The distance changes by at most `SPACING` from one point to the next, so some need no look.
                i += (((far.sqrt() - GAP) / SPACING) as usize).max(1);
            }
        }
    }
    any
}

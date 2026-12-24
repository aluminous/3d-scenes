//! Who may enter a junction.

use std::ops::RangeInclusive;

use super::*;

// what a traffic light shows
pub(super) const RED: u8 = 0;
const YELLOW: u8 = 1;
const GREEN: u8 = 2;

/// The claim that counts for a way: number of its junction and whether it comes from the main road or the side road.
pub(super) fn claim_of(net: &RoadNet, way: usize) -> usize {
    net.jun[way] as usize * 2 + usize::from(net.grp[way] > 0)
}
/// The cells of a zebra crossing, from a number as in `RoadNet::zi`.
fn cells(code: i32) -> RangeInclusive<usize> {
    let first = (code >> 6) as usize;
    first..=first + (code & 63) as usize
}

impl Traffic {
    /// Sets all traffic lights.
    pub(super) fn set_lights(&mut self, net: &RoadNet) {
        for (lights, j) in self.sig.chunks_exact_mut(2).zip(&net.junctions).filter(|(_, j)| j.sig) {
            let p = (((self.time - j.off) % CYCLE) + CYCLE) % CYCLE;
            let light = |from: f64, green: f64| match p {
                _ if p < from => RED,
                _ if p < from + green => GREEN,
                _ if p < from + green + AMBER => YELLOW,
                _ => RED,
            };
            lights[0] = light(0.0, j.ga);
            lights[1] = light(j.ga + AMBER + CLEAR, j.gb);
        }
    }
    /// The light for a way; none if there are no traffic lights.
    pub(super) fn light(&self, net: &RoadNet, way: usize) -> Option<u8> {
        some(net.grp[way]).map(|g| self.sig[net.jun[way] as usize * 2 + g])
    }
    /// Whether the light is green, if there is one.
    pub(super) fn is_open(&self, net: &RoadNet, way: usize) -> bool {
        self.light(net, way).is_none_or(|l| l == GREEN)
    }
    /// Asks for a stage of a way that begins d metres ahead of vehicle c. If it may enter, all that it needs is kept free
    /// for it.
    pub(super) fn grant(&mut self, net: &RoadNet, c: usize, way: usize, d: f64) -> bool {
        let (q, first) = (net.to[way] as usize, net.stage[way] == 0);
        if !self.is_open(net, way) || (first && !self.has_room(net, c, q)) || !self.is_clear(net, c, way) {
            return false;
        }
        let (enter, exit) = (net.zi[way], net.zo[way]);
        if (enter >= 0 && self.is_crossed(net, c, enter)) || (exit >= 0 && self.is_crossed(net, c, exit)) {
            return false;
        }
        let l = self.l[c] as f64;
        self.rows[way].due += 1;
        if first {
            add(&mut self.rows[q].promised, l + 2.0);
        }
        if enter >= 0 {
            self.keep(c, enter, d + net.zr[way] as f64 + l + if net.turn[way] != 0 { 1.5 } else { 0.0 });
        }
        if exit >= 0 {
            let rest = some(net.next[way]).filter(|&k| net.lane[k] == 0).map_or(0.0, |k| net.len[k] as f64);
            self.keep(c, exit, d + net.len[way] as f64 + rest + l);
        }
        self.drop_claim(c, claim_of(net, way));
        if self.rows[q].kept_for == c as i32 {
            self.rows[q].kept_for = -1;
        }
        true
    }
    /// Gives back what was granted.
    pub(super) fn revoke(&mut self, net: &RoadNet, c: usize) {
        let mut next = some(self.drivers[c].next);
        if let Some(way) = next {
            add(&mut self.rows[net.to[way] as usize].promised, -(self.l[c] as f64 + 2.0));
        }
        for _ in 0..std::mem::take(&mut self.drivers[c].granted) {
            let Some(way) = next else { return };
            self.rows[way].due -= 1;
            for code in [net.zi[way], net.zo[way]].into_iter().filter(|z| *z >= 0) {
                let held = &mut self.drivers[c].crossings;
                if let Some(h) = held.iter_mut().rev().find(|h| h.cells == code) {
                    h.cells = -1;
                    self.free(code);
                }
            }
            next = some(net.next[way]);
        }
    }
    pub(super) fn drop_claim(&mut self, c: usize, claim: usize) {
        if self.claims[claim].by == c as i32 {
            self.claims[claim].by = -1;
        }
    }

    /// Room at the start of lane q that is not promised to anybody.
    pub(super) fn room(&self, net: &RoadNet, q: usize) -> f64 {
        some(self.rows[q].first).map_or(net.len[q] as f64, |o| self.rear(o)) - self.rows[q].promised as f64
    }
    /// The room that vehicle c needs there.
    pub(super) fn needed(&self, net: &RoadNet, c: usize, q: usize) -> f64 {
        (self.l[c] as f64 + 1.5).min(net.len[q] as f64 - 0.5)
    }
    /// Whether vehicle c can leave the junction on lane q. The last one there will have moved on a little by then; a
    /// place that is kept for somebody else does not count.
    fn has_room(&self, net: &RoadNet, c: usize, q: usize) -> bool {
        let row = &self.rows[q];
        let free = some(row.first).map_or(net.len[q] as f64, |o| self.rear(o) + (self.v[o] as f64 * 1.5).min(18.0));
        let bound_for = |h: usize| some(self.drivers[h].next).is_some_and(|k| net.to[k] as usize == q);
        let kept = some(row.kept_for).filter(|&h| h != c && self.wait[h] > 22.0 && bound_for(h));
        free - row.promised as f64 - kept.map_or(0.0, |h| self.l[h] as f64 + 2.0) >= self.needed(net, c, q)
    }

    /// Whether nobody is, or will soon be, in the way of vehicle c.
    fn is_clear(&self, net: &RoadNet, c: usize, way: usize) -> bool {
        let (first, lights) = (net.stage[way] == 0, net.grp[way] >= 0);
        let claim = self.claims[claim_of(net, way)];
        // The way of a vehicle whose turn it is stays free for it. With traffic lights only those bound for the same lane
        // hold back, and everyone once it has missed a whole green.
        let holds = |h: usize| !lights || self.wait[h] >= 44.0 || net.to[claim.way as usize] == net.to[way];
        let reserved = some(claim.by).filter(|&h| first && h != c && holds(h)).map(|_| claim.way);
        // once it is the turn of this one, others no longer go first
        let insists = if first {
            claim.by == c as i32 && (!lights || self.wait[c] > 44.0)
        } else {
            !net.junctions[net.jun[way] as usize].sig && self.wait[c] > 12.0
        };
        let prio = if insists { 9.0 } else { net.prio[way] };
        let from = net.cf0[way] as usize;
        let list = from..from + net.cf_n[way] as usize;
        net.cf_t[list.clone()].iter().zip(&net.cf_b[list]).all(|(&other, &until)| {
            let k = other as usize;
            let taken = reserved == Some(other) || self.is_taken(net, k, until as f64);
            !taken && !(net.prio[k] > prio && net.stage[k] == 0 && self.is_expected(net, k))
        })
    }
    /// Whether somebody is on the first `until` metres of a way, or may enter it.
    fn is_taken(&self, net: &RoadNet, way: usize, until: f64) -> bool {
        let row = &self.rows[way];
        row.due > 0
            || some(row.first).is_some_and(|o| self.rear(o) < until)
            || self.tail(net, way).is_some_and(|x| x < until)
    }
    /// Where the rear end of the vehicle that left a way last is, if it has not gone far.
    fn tail(&self, net: &RoadNet, way: usize) -> Option<f64> {
        let o = some(self.rows[way].gone)?;
        let len = net.len[way] as f64;
        let len = match self.trail[o].was {
            [a, _] if a == way as i32 => len,
            [a, b] if b == way as i32 => len + net.len[some(a)?] as f64,
            _ => return None,
        };
        Some(len + self.s[o] as f64 - self.l[o] as f64)
    }
    /// Whether one of the first two vehicles on the lane before a way is about to take it.
    fn is_expected(&self, net: &RoadNet, way: usize) -> bool {
        let lane = net.from[way] as usize;
        let mut next = some(self.rows[lane].last);
        for _ in 0..2 {
            let Some(o) = next else { return false };
            let v = self.v[o] as f64;
            if v < 0.6 && self.wait[o] > 1.5 {
                return false;
            }
            let close = net.len[lane] as f64 - (self.s[o] as f64) < 7.0 + v.max(3.0) * 3.4;
            if close && self.drivers[o].next == way as i32 && self.is_open(net, way) {
                return true;
            }
            next = some(self.drivers[o].behind);
        }
        false
    }

    /// Whether people are near the cells of a zebra crossing that vehicle c needs, or want to walk there. Without traffic
    /// lights it no longer lets those go first once it has waited for a while.
    fn is_crossed(&mut self, net: &RoadNet, c: usize, code: i32) -> bool {
        let (first, last) = cells(code).into_inner();
        let number = self.zebra_of[first] as usize;
        let z = &net.zebras[number];
        let near = first.saturating_sub(2).max(z.cell)..=(last + 2).min(z.cell + z.m - 1);
        if self.cell_ped[near].iter().any(|n| *n > 0) {
            return true;
        }
        if self.time - (self.want[number] as f64) < 0.35 {
            if z.sig || self.wait[c] < 5.0 {
                return true;
            }
            self.held[number] = self.time as f32;
        }
        false
    }
    /// Keeps the cells of a crossing free for vehicle c until it has gone another `dist` metres.
    fn keep(&mut self, c: usize, code: i32, dist: f64) {
        self.cell_car[cells(code)].iter_mut().for_each(|n| *n += 1);
        let held = &mut self.drivers[c].crossings;
        let i = held.iter().position(|h| h.cells < 0).unwrap_or(held.len() - 1);
        let old = std::mem::replace(&mut held[i], Kept { cells: code, dist: dist as f32 });
        if old.cells >= 0 {
            self.free(old.cells);
        }
    }
    /// One vehicle less needs these cells.
    fn free(&mut self, code: i32) {
        self.cell_car[cells(code)].iter_mut().for_each(|n| *n -= 1);
    }
    /// Frees the crossings that vehicle c has left behind after another `m` metres.
    pub(super) fn leave_crossings(&mut self, c: usize, m: f64) {
        for i in 0..self.drivers[c].crossings.len() {
            let h = &mut self.drivers[c].crossings[i];
            let (code, left) = (h.cells, h.dist as f64 - m);
            if code < 0 {
                continue;
            }
            h.dist = left as f32;
            if left <= 0.0 {
                h.cells = -1;
                self.free(code);
            }
        }
    }
}

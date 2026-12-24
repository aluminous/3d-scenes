//! Who may enter a junction.

use super::*;

// what a traffic light shows
pub(super) const RED: u8 = 0;
const YELLOW: u8 = 1;
const GREEN: u8 = 2;

/// The claim that counts for a way through a junction: there is one for the main road and one for the side road.
pub(super) fn claim_of(way: &Track) -> Option<usize> {
    way.junction.get().map(|j| j * 2 + usize::from(way.phase == Some(1)))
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
        let way = &net.tracks[way];
        way.junction.get().zip(way.phase).map(|(j, p)| self.sig[j * 2 + p as usize])
    }
    /// Whether the light is green, if there is one.
    pub(super) fn is_open(&self, net: &RoadNet, way: usize) -> bool {
        self.light(net, way).is_none_or(|l| l == GREEN)
    }
    /// Asks for a stage of a way that begins d metres ahead of vehicle c. If it may enter, all that it needs is kept free
    /// for it.
    pub(super) fn grant(&mut self, net: &RoadNet, c: usize, k: usize, d: f64) -> bool {
        let way = &net.tracks[k];
        let Some(q) = way.to.get() else { return false };
        let first = way.stage == 0;
        if !self.is_open(net, k) || (first && !self.has_room(net, c, q)) || !self.is_clear(net, c, k) {
            return false;
        }
        if self.is_crossed(net, c, way.enter) || self.is_crossed(net, c, way.exit) {
            return false;
        }
        let l = self.vehicles[c].length();
        self.rows[k].due += 1;
        if first {
            add(&mut self.rows[q].promised, l + 2.0);
        }
        if !way.enter.is_empty() {
            self.keep(c, way.enter, d + way.entered as f64 + l + if way.turn != 0 { 1.5 } else { 0.0 });
        }
        if !way.exit.is_empty() {
            let rest = way.next.get().map(|k| &net.tracks[k]).filter(|t| !t.lane).map_or(0.0, |t| t.len as f64);
            self.keep(c, way.exit, d + way.len as f64 + rest + l);
        }
        self.drop_claim(c, way);
        if self.rows[q].kept_for == c {
            self.rows[q].kept_for = Id::NONE;
        }
        true
    }
    /// Gives back what was granted.
    pub(super) fn revoke(&mut self, net: &RoadNet, c: usize) {
        let mut next = self.drivers[c].next.get();
        let l = self.vehicles[c].length();
        if let Some(q) = next.and_then(|k| net.tracks[k].to.get()) {
            add(&mut self.rows[q].promised, -(l + 2.0));
        }
        for _ in 0..std::mem::take(&mut self.vehicles[c].granted) {
            let Some(k) = next else { return };
            self.rows[k].due -= 1;
            let way = &net.tracks[k];
            for cells in [way.enter, way.exit] {
                if let Some(i) = self.kept.iter().rposition(|k| k.by as usize == c && k.cells == cells) {
                    self.kept.remove(i);
                    free(&mut self.cell_car, cells);
                }
            }
            next = way.next.get();
        }
    }
    /// It is no longer the turn of vehicle c, if it was.
    pub(super) fn drop_claim(&mut self, c: usize, way: &Track) {
        if let Some(claim) = claim_of(way).map(|i| &mut self.claims[i]).filter(|x| x.by == c) {
            claim.by = Id::NONE;
        }
    }

    /// Room at the start of lane q that is not promised to anybody.
    pub(super) fn room(&self, net: &RoadNet, q: usize) -> f64 {
        let row = &self.rows[q];
        row.first.get().map_or(net.tracks[q].len as f64, |o| self.vehicles[o].rear()) - row.promised as f64
    }
    /// The room that vehicle c needs there.
    pub(super) fn needed(&self, net: &RoadNet, c: usize, q: usize) -> f64 {
        (self.vehicles[c].length() + 1.5).min(net.tracks[q].len as f64 - 0.5)
    }
    /// Whether vehicle c can leave the junction on lane q. The last one there will have moved on a little by then; a
    /// place that is kept for somebody else does not count.
    fn has_room(&self, net: &RoadNet, c: usize, q: usize) -> bool {
        let row = &self.rows[q];
        let free = row
            .first
            .get()
            .map(|o| &self.vehicles[o])
            .map_or(net.tracks[q].len as f64, |o| o.rear() + (o.v as f64 * 1.5).min(18.0));
        let bound_for = |h: usize| self.drivers[h].next.get().is_some_and(|k| net.tracks[k].to == q);
        let kept = row.kept_for.get().filter(|&h| h != c && self.vehicles[h].wait > 22.0 && bound_for(h));
        free - row.promised as f64 - kept.map_or(0.0, |h| self.vehicles[h].length() + 2.0) >= self.needed(net, c, q)
    }

    /// Whether nobody is, or will soon be, in the way of vehicle c.
    fn is_clear(&self, net: &RoadNet, c: usize, k: usize) -> bool {
        let way = &net.tracks[k];
        let (first, lights) = (way.stage == 0, way.phase.is_some());
        let claim = claim_of(way).map(|i| self.claims[i]).unwrap_or_default();
        // The way of a vehicle whose turn it is stays free for it. With traffic lights only those bound for the same lane
        // hold back, and everyone once it has missed a whole green.
        let same_lane = || claim.way.get().is_some_and(|k| net.tracks[k].to == way.to);
        let holds = |h: usize| !lights || self.vehicles[h].wait >= 44.0 || same_lane();
        let reserved = claim.by.get().filter(|&h| first && h != c && holds(h)).and(claim.way.get());
        // once it is the turn of this one, others no longer go first
        let insists = if first {
            claim.by == c && (!lights || self.vehicles[c].wait > 44.0)
        } else {
            self.vehicles[c].wait > 12.0 && way.junction.get().is_some_and(|j| !net.junctions[j].sig)
        };
        let prio = if insists { 9.0 } else { way.prio };
        // Two that turn left must not meet inside if they cannot pass each other: another vehicle is, or soon will be,
        // waiting there for the second stage of its way.
        let waits_before = |k: usize| self.rows[k - 1].count + self.rows[k - 1].due > 0;
        let meets = |k: usize| {
            let other = &net.tracks[k];
            first && way.turn < 0 && other.turn < 0 && other.stage > 0 && waits_before(k)
        };
        // whoever still gets stuck goes past others that stand still as well
        let stuck = !first && self.vehicles[c].wait > 60.0;
        net.conflicts[way.conflicts.range()].iter().all(|other| {
            let k = other.way as usize;
            let taken = reserved == Some(k) || meets(k) || self.is_taken(net, k, other.until as f64, stuck);
            !taken && !(net.tracks[k].prio > prio && net.tracks[k].stage == 0 && self.is_expected(net, k))
        })
    }
    /// Whether somebody is on the first `until` metres of a way, or may enter it. Those who have been standing there for
    /// a long time need not count.
    fn is_taken(&self, net: &RoadNet, way: usize, until: f64, past_standing: bool) -> bool {
        let row = &self.rows[way];
        let first = row.first.get().map(|o| &self.vehicles[o]);
        row.due > 0
            || first.is_some_and(|o| o.rear() < until && !(past_standing && o.wait > 30.0))
            || self.tail(net, way).is_some_and(|x| x < until)
    }
    /// Where the rear end of the vehicle that left a way last is, if it has not gone far.
    fn tail(&self, net: &RoadNet, way: usize) -> Option<f64> {
        let o = self.rows[way].gone.get()?;
        let len = net.tracks[way].len as f64;
        let len = match self.trail[o].was {
            [a, _] if a == way => len,
            [a, b] if b == way => len + net.tracks[a.get()?].len as f64,
            _ => return None,
        };
        let o = &self.vehicles[o];
        Some(len + o.s as f64 - o.length())
    }
    /// Whether one of the first two vehicles on the lane before a way is about to take it.
    fn is_expected(&self, net: &RoadNet, way: usize) -> bool {
        let Some(lane) = net.tracks[way].from.get() else { return false };
        let mut next = self.rows[lane].last;
        for _ in 0..2 {
            let Some(o) = next.get() else { return false };
            let (other, driver) = (&self.vehicles[o], &self.drivers[o]);
            let v = other.v as f64;
            if v < 0.6 && other.wait > 1.5 {
                return false;
            }
            let close = net.tracks[lane].len as f64 - (other.s as f64) < 7.0 + v.max(3.0) * 3.4;
            if close && driver.next == way && self.is_open(net, way) {
                return true;
            }
            next = driver.behind;
        }
        false
    }

    /// Whether people are near the cells of a zebra crossing that vehicle c needs, or want to walk there. Without traffic
    /// lights it no longer lets those go first once it has waited for a while.
    fn is_crossed(&mut self, net: &RoadNet, c: usize, cells: Span) -> bool {
        if cells.is_empty() {
            return false;
        }
        let (first, end) = (cells.first as usize, cells.range().end);
        let number = self.zebra_of[first] as usize;
        let z = &net.zebras[number];
        let near = first.saturating_sub(2).max(z.cell)..(end + 2).min(z.cell + z.m);
        if self.cell_ped[near].iter().any(|n| *n > 0) {
            return true;
        }
        if self.time - self.want[number] < 0.35 {
            if z.sig || self.vehicles[c].wait < 5.0 {
                return true;
            }
            self.held[number] = self.time;
        }
        false
    }
    /// Keeps the cells of a crossing free for vehicle c until it has gone another `dist` metres.
    fn keep(&mut self, c: usize, cells: Span, dist: f64) {
        self.cell_car[cells.range()].iter_mut().for_each(|n| *n += 1);
        self.kept.push(Kept { by: c as u32, cells, dist: dist as f32 });
    }
    /// Frees the crossings that have been left behind in this step.
    pub(super) fn leave_crossings(&mut self) {
        let Self { kept, trail, cell_car, .. } = self;
        kept.retain_mut(|k| {
            k.dist -= trail[k.by as usize].ds;
            if k.dist <= 0.0 {
                free(cell_car, k.cells);
            }
            k.dist > 0.0
        });
    }
}
/// One vehicle less needs these cells.
fn free(cell_car: &mut [u8], cells: Span) {
    cell_car[cells.range()].iter_mut().for_each(|n| *n -= 1);
}

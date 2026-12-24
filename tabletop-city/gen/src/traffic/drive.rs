//! What one vehicle does in one step.

use super::turns::{claim_of, RED};
use super::*;

/// A vehicle at the beginning of a step.
struct Here {
    /// its track, how far along it is, and how far it is to the end
    t: usize,
    x: f64,
    d: f64,
    /// speed
    v: f64,
    /// how far ahead its driver looks
    look: f64,
}
/// What its driver sees.
struct View {
    /// distance to the closest thing in the way, and how fast that moves
    gap: f64,
    v: f64,
    /// the speed that suits the road
    limit: f64,
}
impl View {
    /// Something stands or moves in the way.
    fn see(&mut self, gap: f64, v: f64) {
        if gap < self.gap {
            self.gap = gap;
            self.v = v;
        }
    }
    /// The vehicle has to stop a little before a line.
    fn stop_at(&mut self, d: f64) {
        self.see(d + 1.6, 0.0);
    }
}

impl Traffic {
    /// Goes on by one step.
    pub(super) fn tick(&mut self, net: &RoadNet) {
        self.time += TICK;
        self.ticks += 1;
        self.set_lights(net);
        for c in 0..self.n {
            self.drive(net, c);
        }
    }
    fn drive(&mut self, net: &RoadNet, c: usize) {
        let (t, x, v) = (self.tr[c] as usize, self.s[c] as f64, self.v[c] as f64);
        let here = Here { t, x, d: net.len[t] as f64 - x, v, look: v * v / 4.2 + v * 1.6 + 14.0 };
        let limit = net.v[t] as f64 * self.drivers[c].pace as f64;
        let mut view = View { gap: 1e9, v: 0.0, limit };
        if let Some(o) = some(self.drivers[c].ahead) {
            view.see(self.rear(o) - x, self.v[o] as f64);
        }
        if here.d < here.look {
            self.look_ahead(net, c, &here, &mut view);
        }
        self.mind_the_lead(net, c, &here, &mut view);
        self.call_at_stop(net, c, &here, &mut view);
        let (m, v) = self.follow(c, &here, &view);
        self.queue(net, c, &here, &view, v);
        if (c + self.ticks).is_multiple_of(16) {
            self.overtake(net, c, &here, &view, limit);
        }
        self.leave_crossings(c, m);
        self.go_on(net, c);
        self.blink[c] = self.blinker(net, c);
    }

    /// Looks beyond the end of the track.
    fn look_ahead(&mut self, net: &RoadNet, c: usize, here: &Here, view: &mut View) {
        if self.drivers[c].next < 0 {
            self.choose(net, c);
        }
        let Driver { next, ahead, .. } = self.drivers[c];
        let Some(k) = some(next) else { return };
        let gated = net.gate[k] > 0;
        let asks = gated && here.d < here.v * here.v / 5.0 + here.v * 0.6 + 5.0;
        if gated {
            self.ask(net, c, k, here, asks);
        }
        let may_enter = !gated || self.drivers[c].granted > 0;
        if asks && !may_enter {
            view.stop_at(here.d);
        }
        if ahead >= 0 {
            return;
        }
        if net.lane[here.t] > 0 {
            // the one that has just left the lane: its rear may still be in the way, even if it goes elsewhere
            let gone = some(self.rows[here.t].gone).filter(|&w| w != c && self.drivers[w].left == here.t as i32);
            if let Some(w) = gone {
                let (b, way) = (self.cleared(w), self.drivers[w].way);
                if b < if way == next { 0.0 } else { self.fork(net, way) } {
                    view.see(here.d + b, self.v[w] as f64);
                }
            }
        }
        if may_enter {
            self.look_along(net, c, k, here, asks, view);
        }
    }
    /// How far the rear end of a vehicle has gone from the lane that it left last.
    fn cleared(&self, c: usize) -> f64 {
        self.drivers[c].since as f64 - self.l[c] as f64
    }
    /// Up to where a way runs beside others from the same lane.
    fn fork(&self, net: &RoadNet, way: i32) -> f64 {
        some(way).map_or(0.0, |k| net.div[k] as f64)
    }
    /// Asks for the way ahead, or gives it back if the light has changed in time.
    fn ask(&mut self, net: &RoadNet, c: usize, k: usize, here: &Here, asks: bool) {
        let Driver { granted, ahead, .. } = self.drivers[c];
        if granted > 0 && !self.is_open(net, k) {
            let can_stop = here.d > here.v * here.v / 6.0 + 0.6;
            if can_stop || (here.v < 2.0 && self.light(net, k) == Some(RED)) {
                self.revoke(net, c);
            }
        }
        let leads = some(ahead).is_none_or(|o| self.drivers[o].granted > 0);
        if asks && leads && self.drivers[c].granted == 0 && self.grant(net, c, k, here.d) {
            self.drivers[c].granted = 1;
        }
    }
    /// Goes along the tracks beyond the end of this one, up to the next vehicle. It has to slow down for bends in time, and
    /// may have to stop inside the junction.
    fn look_along(&mut self, net: &RoadNet, c: usize, k: usize, here: &Here, asks: bool, view: &mut View) {
        let pace = self.drivers[c].pace as f64;
        let (mut d, mut q) = (here.d, k);
        for i in 0..5 {
            let v = net.v[q] as f64 * pace;
            view.limit = view.limit.min((v * v + 4.4 * (d - 0.5).max(0.0)).sqrt());
            if let Some(o) = some(self.rows[q].first).filter(|&o| o != c) {
                view.see(d + self.s[o] as f64 - self.l[o] as f64, self.v[o] as f64);
                return;
            }
            d += net.len[q] as f64;
            if net.lane[q] > 0 || d > here.look + 8.0 {
                return;
            }
            let Some(next) = some(net.next[q]) else { return };
            if i == 0 && net.gate[next] > 0 && net.stage[next] > 0 {
                if asks && self.drivers[c].granted == 1 && self.grant(net, c, next, d) {
                    self.drivers[c].granted = 2;
                }
                if self.drivers[c].granted < 2 {
                    view.stop_at(d);
                    return;
                }
            }
            q = next;
        }
    }
    /// Two vehicles that left a lane one after the other for different ways keep their distance until the ways part.
    fn mind_the_lead(&mut self, net: &RoadNet, c: usize, here: &Here, view: &mut View) {
        let me = &self.drivers[c];
        let Some(w) = some(me.lead).filter(|_| net.lane[here.t] == 0) else { return };
        let (other, b) = (&self.drivers[w], self.cleared(w));
        if other.left != me.left || other.way == me.way || b >= self.fork(net, other.way) {
            self.drivers[c].lead = -1;
        } else {
            view.see(b - me.since as f64, self.v[w] as f64);
        }
    }
    /// Buses call at the stops along the outer lane.
    fn call_at_stop(&mut self, net: &RoadNet, c: usize, here: &Here, view: &mut View) {
        let (me, lane) = (&mut self.drivers[c], here.t as i32);
        let stop = net.stop.get(here.t).copied().unwrap_or_default();
        if self.kind[c] as usize != BUS || stop <= 0.0 || me.called == lane {
            return;
        }
        let d = stop as f64 - here.x;
        if d < -1.0 {
            me.called = lane;
        } else if d < here.look {
            view.stop_at(d);
            if here.v < 0.2 && d < 3.0 {
                add(&mut me.dwell, TICK);
                if me.dwell > 9.0 {
                    me.dwell = 0.0;
                    me.called = lane;
                }
            }
        }
    }

    /// Speeds up as long as the road is clear, less what is needed to keep a safe distance. Returns how far the vehicle
    /// goes, and its new speed.
    fn follow(&mut self, c: usize, here: &Here, view: &View) -> (f64, f64) {
        let (v, gap, me) = (here.v, view.gap, &mut self.drivers[c]);
        let pull = me.pull as f64;
        let u = v / view.limit;
        let mut a = if v > view.limit { ((view.limit - v) * 1.8).max(-3.4) } else { pull * (1.0 - u * u * u * u) };
        if gap < 160.0 {
            let safe = 2.2 + (v * 1.05 + v * (v - view.v) / (2.0 * (pull * 2.8).sqrt())).max(0.0);
            let q = safe / gap.max(0.15);
            a -= pull * q * q;
        }
        a = a.max(-8.0);
        let e = v + a * TICK;
        let (mut m, mut e) = if e < 0.0 { (v * v / (-2.0 * a), 0.0) } else { ((v + e) / 2.0 * TICK, e) };
        if m > gap - 0.25 {
            m = (gap - 0.25).max(0.0);
            e = e.min(m / TICK);
        }
        if e < 0.05 && gap < 3.2 {
            e = 0.0;
            m = m.min(0.004);
        }
        let trail = &mut self.trail[c];
        (trail.v0, trail.ds) = (self.v[c], m as f32);
        add(&mut trail.lat_t, TICK);
        add(&mut me.since, m);
        self.v[c] = e as f32;
        self.s[c] = (here.x + m) as f32;
        self.brake[c] = (a < -0.7 || (e < 0.4 && gap < 6.0)).into();
        (m, e)
    }

    /// Counts how long the first vehicle on a track has been waiting.
    fn queue(&mut self, net: &RoadNet, c: usize, here: &Here, view: &View, v: f64) {
        let Driver { next, ahead, granted, .. } = self.drivers[c];
        if v < 0.5 && view.gap < 9.0 && ahead < 0 {
            add(&mut self.wait[c], TICK);
            if let Some(k) = some(next).filter(|&k| net.gate[k] > 0 && granted == 0 && here.d < 9.0) {
                self.claim(net, c, here.t, k);
            }
        } else if v > 1.5 {
            if let Some(k) = some(next).filter(|&k| net.jun[k] >= 0 && self.wait[c] > 7.0) {
                self.drop_claim(c, claim_of(net, k));
            }
            self.wait[c] = 0.0;
        }
    }
    /// After a while it is this one's turn; if there is no room beyond the junction, a place is kept free for it there.
    /// In the end it goes another way.
    fn claim(&mut self, net: &RoadNet, c: usize, t: usize, way: usize) {
        let (number, q, wait) = (claim_of(net, way), net.to[way] as usize, self.wait[c] as f64);
        let waited_less = |by: i32, than: f64| some(by).is_none_or(|h| (self.wait[h] as f64) < than);
        if self.room(net, q) < self.needed(net, c, q) {
            if wait > 22.0 && waited_less(self.rows[q].kept_for, wait) {
                self.rows[q].kept_for = c as i32;
            }
            self.drop_claim(c, number);
        } else if wait > 7.0 {
            let by = self.claims[number].by;
            if by == c as i32 || waited_less(by, wait - 1.0) {
                self.claims[number] = Claim { by: c as i32, way: way as i32 };
            }
        }
        let patience = if net.grp[way] < 0 { 22.0 } else { 100.0 };
        if wait > patience && net.out_n[t] > 1 && net.lane[t] > 0 && (wait - patience) % 15.0 < TICK {
            self.drop_claim(c, number);
            self.choose(net, c);
        }
    }

    /// Changes to the next lane if there is clearly more room.
    fn overtake(&mut self, net: &RoadNet, c: usize, here: &Here, view: &View, pace: f64) {
        let &Here { t, x, d, v, .. } = here;
        let (me, gap, l) = (&self.drivers[c], view.gap, self.l[c] as f64);
        let held_up = me.ahead >= 0 && gap < 12.0 + v * 1.7 && view.v < pace * 0.86 && v > 2.5;
        let settled = me.granted == 0 && self.trail[c].lat_t > 3.0 && x > l + 3.0 && d > 26.0;
        if net.lane[t] == 0 || !held_up || !settled {
            return;
        }
        for (u, side) in [(net.left[t], 1.0), (net.right[t], -1.0)] {
            let Some(u) = some(u) else { continue };
            let y = x * net.len[u] as f64 / net.len[t] as f64;
            let (behind, ahead) = self.around(u, y);
            let before = ahead.map_or(1e9, |o| self.rear(o) - y);
            let after = behind.map_or(1e9, |o| y - l - self.s[o] as f64);
            let next_v = self.v[behind.unwrap_or(c)] as f64;
            if before < (gap + 7.0).max(5.0 + v * 0.8) || after < 5.0 + (next_v - v).max(0.0) * 2.5 + next_v * 0.45 {
                continue;
            }
            self.leave(c);
            self.enter(c, u, behind, ahead);
            self.s[c] = y as f32;
            self.drivers[c].left = -1;
            let lat = (side * net.apart[t] as f64) as f32;
            self.trail[c] = Trail { was: [-1; 2], lat, lat_t: 0.0, ..self.trail[c] };
            self.choose(net, c);
            return;
        }
    }

    /// The vehicles before and after a spot on a track.
    fn around(&self, t: usize, x: f64) -> (Option<usize>, Option<usize>) {
        let (mut behind, mut ahead) = (None, some(self.rows[t].first));
        while let Some(o) = ahead.filter(|&o| self.s[o] as f64 <= x) {
            behind = ahead;
            ahead = some(self.drivers[o].ahead);
        }
        (behind, ahead)
    }

    /// At the end of its track, a vehicle passes on to the next one or stops.
    fn go_on(&mut self, net: &RoadNet, c: usize) {
        while self.s[c] >= net.len[self.tr[c] as usize] {
            let t = self.tr[c] as usize;
            let may_enter = |k: &usize| net.gate[*k] == 0 || self.drivers[c].granted > 0;
            let Some(k) = some(self.drivers[c].next).filter(may_enter) else {
                self.s[c] = (net.len[t] as f64 - 0.01) as f32;
                self.v[c] = 0.0;
                return;
            };
            self.pass(net, c, t, k);
        }
    }
    /// Vehicle c passes on from track t to track k.
    fn pass(&mut self, net: &RoadNet, c: usize, t: usize, k: usize) {
        self.leave(c);
        add(&mut self.s[c], -(net.len[t] as f64));
        let gone = std::mem::replace(&mut self.rows[t].gone, c as i32);
        let other = some(gone).filter(|&w| w != c && self.drivers[w].left == t as i32);
        let (me, trail) = (&mut self.drivers[c], &mut self.trail[c]);
        trail.was = [t as i32, trail.was[0]];
        if net.wrap[t] > 0 {
            trail.was = [-1; 2];
            me.since = 1e4;
        }
        if net.gate[k] > 0 {
            me.granted -= 1;
            self.rows[k].due -= 1;
        }
        if net.lane[t] > 0 {
            me.lead = number(other);
            if net.lane[k] == 0 {
                (me.left, me.way, me.since) = (t as i32, k as i32, self.s[c]);
            }
        } else if net.lane[k] > 0 && net.gate[t] > 0 {
            let promised = &mut self.rows[k].promised;
            *promised = (*promised as f64 - self.l[c] as f64 - 2.0).max(0.0) as f32;
        }
        self.enter(c, k, None, some(self.rows[k].first));
        if net.lane[k] > 0 {
            self.choose(net, c);
            self.wait[c] = 0.0;
        } else {
            self.drivers[c].next = net.next[k];
        }
    }

    /// Blinks before a turn and in it, and after changing to another lane.
    fn blinker(&self, net: &RoadNet, c: usize) -> i8 {
        let (t, trail) = (self.tr[c] as usize, &self.trail[c]);
        let turn = if net.lane[t] == 0 {
            net.turn[t]
        } else {
            let close = net.len[t] as f64 - (self.s[c] as f64) < 42.0;
            some(self.drivers[c].next).filter(|_| close).map_or(0, |k| net.turn[k])
        };
        match turn {
            0 if (trail.lat_t as f64) < 1.6 && trail.lat > 0.0 => -1,
            0 if (trail.lat_t as f64) < 1.6 && trail.lat < 0.0 => 1,
            _ => turn.signum() as i8,
        }
    }
}

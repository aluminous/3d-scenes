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
        for c in 0..self.vehicles.len() {
            self.drive(net, c);
        }
        self.leave_crossings();
    }
    fn drive(&mut self, net: &RoadNet, c: usize) {
        let (me, driver) = (&self.vehicles[c], &self.drivers[c]);
        let (t, x, v) = (me.track as usize, me.s as f64, me.v as f64);
        let track = &net.tracks[t];
        let here = Here { t, x, d: track.len as f64 - x, v, look: v * v / 4.2 + v * 1.6 + 14.0 };
        let limit = track.v as f64 * driver.pace as f64;
        let mut view = View { gap: 1e9, v: 0.0, limit };
        if let Some(o) = driver.ahead.get() {
            let o = &self.vehicles[o];
            view.see(o.rear() - x, o.v as f64);
        }
        if here.d < here.look {
            self.look_ahead(net, c, &here, &mut view);
        }
        if !track.lane {
            self.mind_the_lead(net, c, &mut view);
        }
        if self.vehicles[c].kind == BUS {
            self.call_at_stop(track.stop as f64, c, &here, &mut view);
        }
        let v = self.follow(c, &here, &view);
        self.queue(net, c, &here, &view, v);
        if (c + self.ticks).is_multiple_of(16) {
            self.overtake(net, c, &here, &view, limit);
        }
        self.go_on(net, c);
        self.vehicles[c].blink = self.blinker(net, c);
    }

    /// Looks beyond the end of the track.
    fn look_ahead(&mut self, net: &RoadNet, c: usize, here: &Here, view: &mut View) {
        if self.drivers[c].next == Id::NONE {
            self.choose(net, c);
        }
        let Driver { next, ahead, .. } = self.drivers[c];
        let Some(k) = next.get() else { return };
        let gated = net.tracks[k].gate;
        let asks = gated && here.d < here.v * here.v / 5.0 + here.v * 0.6 + 5.0;
        if gated {
            self.ask(net, c, k, here, asks);
        }
        let may_enter = !gated || self.vehicles[c].granted > 0;
        if asks && !may_enter {
            view.stop_at(here.d);
        }
        if ahead != Id::NONE {
            return;
        }
        if net.tracks[here.t].lane {
            // the one that has just left the lane: its rear may still be in the way, even if it goes elsewhere
            let gone = self.rows[here.t].gone.get().filter(|&w| w != c && self.drivers[w].left == here.t);
            if let Some(w) = gone {
                let (b, way) = (self.cleared(w), self.drivers[w].way);
                if b < if way == next { 0.0 } else { fork(net, way) } {
                    view.see(here.d + b, self.vehicles[w].v as f64);
                }
            }
        }
        if may_enter {
            self.look_along(net, c, k, here, asks, view);
        }
    }
    /// How far the rear end of a vehicle has gone from the lane that it left last.
    fn cleared(&self, c: usize) -> f64 {
        self.drivers[c].since as f64 - self.vehicles[c].length()
    }
    /// Asks for the way ahead, or gives it back if the light has changed in time.
    fn ask(&mut self, net: &RoadNet, c: usize, k: usize, here: &Here, asks: bool) {
        let (granted, ahead) = (self.vehicles[c].granted, self.drivers[c].ahead);
        if granted > 0 && !self.is_open(net, k) {
            let can_stop = here.d > here.v * here.v / 6.0 + 0.6;
            if can_stop || (here.v < 2.0 && self.light(net, k) == Some(RED)) {
                self.revoke(net, c);
            }
        }
        let leads = ahead.get().is_none_or(|o| self.vehicles[o].granted > 0) && !self.is_held_up(net, c, k, here.t);
        if asks && leads && self.vehicles[c].granted == 0 && self.grant(net, c, k, here.d) {
            self.vehicles[c].granted = 1;
        }
    }
    /// Whether the last vehicle that left lane t for another way stands inside the junction, where this one could not get
    /// past it. Then it does not drive in either: others may need that room before anybody can move on.
    fn is_held_up(&self, net: &RoadNet, c: usize, way: usize, t: usize) -> bool {
        self.rows[t].gone.get().is_some_and(|w| {
            let other = &self.drivers[w];
            let beside = other.left == t && other.way != way && self.cleared(w) < fork(net, other.way);
            w != c && beside && self.vehicles[w].v < 0.3
        })
    }
    /// Goes along the tracks beyond the end of this one, up to the next vehicle. It has to slow down for bends in time, and
    /// may have to stop inside the junction.
    fn look_along(&mut self, net: &RoadNet, c: usize, k: usize, here: &Here, asks: bool, view: &mut View) {
        let pace = self.drivers[c].pace as f64;
        let (mut d, mut q) = (here.d, k);
        for i in 0..5 {
            let track = &net.tracks[q];
            let v = track.v as f64 * pace;
            view.limit = view.limit.min((v * v + 4.4 * (d - 0.5).max(0.0)).sqrt());
            if let Some(o) = self.rows[q].first.get().filter(|&o| o != c) {
                let o = &self.vehicles[o];
                view.see(d + o.s as f64 - o.length(), o.v as f64);
                return;
            }
            d += track.len as f64;
            if track.lane || d > here.look + 8.0 {
                return;
            }
            let Some(next) = track.next.get() else { return };
            if i == 0 && net.tracks[next].gate && net.tracks[next].stage > 0 {
                if asks && self.vehicles[c].granted == 1 && self.grant(net, c, next, d) {
                    self.vehicles[c].granted = 2;
                }
                if self.vehicles[c].granted < 2 {
                    view.stop_at(d);
                    return;
                }
            }
            q = next;
        }
    }
    /// Two vehicles that left a lane one after the other for different ways keep their distance until the ways part.
    fn mind_the_lead(&mut self, net: &RoadNet, c: usize, view: &mut View) {
        let me = &self.drivers[c];
        let Some(w) = me.lead.get() else { return };
        let (other, b) = (&self.drivers[w], self.cleared(w));
        if other.left != me.left || other.way == me.way || b >= fork(net, other.way) {
            self.drivers[c].lead = Id::NONE;
        } else {
            view.see(b - me.since as f64, self.vehicles[w].v as f64);
        }
    }
    /// Buses call at the stops along the outer lane.
    fn call_at_stop(&mut self, stop: f64, c: usize, here: &Here, view: &mut View) {
        let me = &mut self.drivers[c];
        if stop <= 0.0 || me.called == here.t {
            return;
        }
        let d = stop - here.x;
        if d < -1.0 {
            me.called = here.t.into();
        } else if d < here.look {
            view.stop_at(d);
            if here.v < 0.2 && d < 3.0 {
                add(&mut me.dwell, TICK);
                if me.dwell > 9.0 {
                    me.dwell = 0.0;
                    me.called = here.t.into();
                }
            }
        }
    }

    /// Speeds up as long as the road is clear, less what is needed to keep a safe distance. Returns the new speed.
    fn follow(&mut self, c: usize, here: &Here, view: &View) -> f64 {
        let (v, gap, driver) = (here.v, view.gap, &mut self.drivers[c]);
        let pull = driver.pull as f64;
        let mut a = if v > view.limit {
            ((view.limit - v) * 1.8).max(-3.4)
        } else {
            let u = v / view.limit;
            pull * (1.0 - u * u * u * u)
        };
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
        add(&mut driver.since, m);
        let (me, trail) = (&mut self.vehicles[c], &mut self.trail[c]);
        (trail.v0, trail.ds) = (me.v, m as f32);
        add(&mut trail.lat_t, TICK);
        me.v = e as f32;
        me.s = (here.x + m) as f32;
        // once lit, brake lights stay on until it is clearly over: they must not flicker
        me.brake = if me.brake { a < -0.4 || (e < 0.8 && gap < 8.0) } else { a < -0.7 || (e < 0.4 && gap < 6.0) };
        e
    }

    /// Counts how long the first vehicle on a track has been waiting.
    fn queue(&mut self, net: &RoadNet, c: usize, here: &Here, view: &View, v: f64) {
        let (me, driver) = (&mut self.vehicles[c], &self.drivers[c]);
        if v < 0.5 && view.gap < 9.0 && driver.ahead == Id::NONE {
            add(&mut me.wait, TICK);
            if let Some(k) = driver.next.get().filter(|_| me.granted == 0 && here.d < 9.0) {
                if net.tracks[k].gate {
                    self.claim(net, c, here.t, k);
                }
            }
        } else if v > 1.5 {
            let waited = std::mem::take(&mut me.wait);
            if let Some(k) = driver.next.get().filter(|_| waited > 7.0) {
                self.drop_claim(c, &net.tracks[k]);
            }
        }
    }
    /// After a while it is this one's turn; if there is no room beyond the junction, a place is kept free for it there.
    /// In the end it goes another way.
    fn claim(&mut self, net: &RoadNet, c: usize, t: usize, way: usize) {
        let track = &net.tracks[way];
        let (Some(q), Some(number)) = (track.to.get(), claim_of(track)) else { return };
        let wait = self.vehicles[c].wait as f64;
        let waited_less = |by: Id, than: f64| by.get().is_none_or(|h| (self.vehicles[h].wait as f64) < than);
        if self.room(net, q) < self.needed(net, c, q) {
            if wait > 22.0 && waited_less(self.rows[q].kept_for, wait) {
                self.rows[q].kept_for = c.into();
            }
            self.drop_claim(c, track);
        } else if wait > 7.0 {
            let by = self.claims[number].by;
            if by == c || waited_less(by, wait - 1.0) {
                self.claims[number] = Claim { by: c.into(), way: way.into() };
            }
        }
        let patience = if track.phase.is_none() { 22.0 } else { 100.0 };
        let lane = &net.tracks[t];
        if wait > patience && lane.outs.n > 1 && lane.lane && (wait - patience) % 15.0 < TICK {
            self.drop_claim(c, track);
            self.choose(net, c);
        }
    }

    /// Changes to the next lane if there is clearly more room.
    fn overtake(&mut self, net: &RoadNet, c: usize, here: &Here, view: &View, pace: f64) {
        let &Here { t, x, d, v, .. } = here;
        let (me, gap, l) = (&self.vehicles[c], view.gap, self.vehicles[c].length());
        let held_up = self.drivers[c].ahead != Id::NONE && gap < 12.0 + v * 1.7 && view.v < pace * 0.86 && v > 2.5;
        let settled = me.granted == 0 && self.trail[c].lat_t > 3.0 && x > l + 3.0 && d > 26.0;
        let track = &net.tracks[t];
        if !track.lane || !held_up || !settled {
            return;
        }
        for (u, side) in [(track.left, 1.0), (track.right, -1.0)] {
            let Some(u) = u.get() else { continue };
            let y = net.beside(t, me.s as f64, u);
            let (behind, ahead) = self.around(u, y);
            let before = ahead.get().map_or(1e9, |o| self.vehicles[o].rear() - y);
            let after = behind.get().map_or(1e9, |o| y - l - self.vehicles[o].s as f64);
            let next_v = self.vehicles[behind.get().unwrap_or(c)].v as f64;
            if before < (gap + 7.0).max(5.0 + v * 0.8) || after < 5.0 + (next_v - v).max(0.0) * 2.5 + next_v * 0.45 {
                continue;
            }
            self.leave(c);
            self.enter(c, u, behind, ahead);
            self.vehicles[c].s = y as f32;
            self.drivers[c].left = Id::NONE;
            let lat = (side * track.apart as f64) as f32;
            self.trail[c] = Trail { was: [Id::NONE; 2], lat, lat_t: 0.0, ..self.trail[c] };
            self.choose(net, c);
            return;
        }
    }

    /// The vehicles before and after a spot on a track.
    fn around(&self, t: usize, x: f64) -> (Id, Id) {
        let (mut behind, mut ahead) = (Id::NONE, self.rows[t].first);
        while let Some(o) = ahead.get().filter(|&o| self.vehicles[o].s as f64 <= x) {
            behind = ahead;
            ahead = self.drivers[o].ahead;
        }
        (behind, ahead)
    }

    /// At the end of its track, a vehicle passes on to the next one or stops.
    fn go_on(&mut self, net: &RoadNet, c: usize) {
        loop {
            let me = &mut self.vehicles[c];
            let t = me.track as usize;
            let len = net.tracks[t].len;
            if me.s < len {
                return;
            }
            let may_enter = |k: &usize| !net.tracks[*k].gate || me.granted > 0;
            let Some(k) = self.drivers[c].next.get().filter(may_enter) else {
                me.s = (len as f64 - 0.01) as f32;
                me.v = 0.0;
                return;
            };
            self.pass(net, c, t, k);
        }
    }
    /// Vehicle c passes on from track t to track k.
    fn pass(&mut self, net: &RoadNet, c: usize, t: usize, k: usize) {
        let (old, new) = (&net.tracks[t], &net.tracks[k]);
        self.leave(c);
        let gone = std::mem::replace(&mut self.rows[t].gone, c.into());
        let other = gone.get().filter(|&w| w != c && self.drivers[w].left == t);
        let (me, driver, trail) = (&mut self.vehicles[c], &mut self.drivers[c], &mut self.trail[c]);
        add(&mut me.s, -(old.len as f64));
        trail.was = [t.into(), trail.was[0]];
        if old.expressway {
            trail.was = [Id::NONE; 2];
            driver.since = 1e4;
        }
        if new.gate {
            me.granted -= 1;
            self.rows[k].due -= 1;
        }
        if old.lane {
            driver.lead = other.into();
            if !new.lane {
                (driver.left, driver.way, driver.since) = (t.into(), k.into(), me.s);
            }
        } else if new.lane && old.gate {
            let promised = &mut self.rows[k].promised;
            *promised = (*promised as f64 - me.length() - 2.0).max(0.0) as f32;
        }
        self.enter(c, k, Id::NONE, self.rows[k].first);
        if new.lane {
            self.choose(net, c);
            self.vehicles[c].wait = 0.0;
        } else {
            self.drivers[c].next = new.next;
        }
    }

    /// Blinks before a turn and in it, and after changing to another lane.
    fn blinker(&self, net: &RoadNet, c: usize) -> i8 {
        let (me, trail) = (&self.vehicles[c], &self.trail[c]);
        let track = &net.tracks[me.track as usize];
        let turn = if !track.lane {
            track.turn
        } else {
            let close = track.len as f64 - (me.s as f64) < 42.0;
            self.drivers[c].next.get().filter(|_| close).map_or(0, |k| net.tracks[k].turn)
        };
        match turn {
            0 if (trail.lat_t as f64) < 1.6 && trail.lat > 0.0 => -1,
            0 if (trail.lat_t as f64) < 1.6 && trail.lat < 0.0 => 1,
            _ => turn,
        }
    }
}
/// Up to where a way runs beside others from the same lane.
fn fork(net: &RoadNet, way: Id) -> f64 {
    way.get().map_or(0.0, |k| net.tracks[k].fork as f64)
}

//! What people on foot do: walk along, take the bus, cross the street.

use super::Life;
use super::crossings::nearest_crossing;
use super::crowd::{Doing, Id, Walker};
use super::stops::Stop;
use crate::clips::Clip;
use crate::math::*;
use crate::path::cross_at;

/// Meters from the middle of the street to where people wait to cross.
const CURB: f64 = 6.35;
/// No queue at a stop gets longer than this.
const QUEUE: usize = 5;

/// What somebody is about to do in one step.
#[derive(Clone, Copy, Debug)]
pub(super) struct Intent {
    /// Where to, as meters across the street and along it. None for those who stand.
    pub to: Option<Vec2>,
    pub speed: f64,
    /// Which way to turn, if not the way they go.
    pub face: Option<f64>,
    /// How far to turn the head.
    pub look: f64,
    /// Whether the footway is too narrow here for two side by side.
    pub is_narrow: bool,
    /// Whether they are on the footway and have already chosen a line past the others.
    pub has_line: bool,
}

/// The next point that somebody goes to who does not just walk along.
#[derive(Clone, Copy, Debug)]
struct Leg {
    to: Vec2,
    /// From how many meters on they count as there.
    near: f64,
    /// Whether they stop there.
    stops: bool,
}

impl Doing {
    fn leg(self) -> Option<Leg> {
        let leg = |to, near, stops| Some(Leg { to, near, stops });
        match self {
            Doing::ToQueue { to, .. } | Doing::ToCurb { to, .. } | Doing::Crossing { to, .. } => leg(to, 0.16, true),
            Doing::Boarding { curb: Some(to), .. } | Doing::Alighting { to } => leg(to, 0.5, false),
            Doing::Boarding { door, .. } => leg(door, 0.16, false),
            Doing::Walking | Doing::Queuing { .. } | Doing::AtCurb { .. } | Doing::Gone => None,
        }
    }
}

impl Life {
    /// Everybody on foot moves on.
    pub(super) fn walk(&mut self, dt: f64) {
        self.crowd.line_up();
        for i in 0..self.crowd.len() {
            let id = self.crowd.at(i);
            if self.crowd[id].lead.is_some() {
                // they are taken along by whoever leads them
                continue;
            }
            let mut w = self.crowd[id];
            self.fade(&mut w, dt);
            let is_viewer = self.viewer == Some(id);
            if !is_viewer && (w.is_walking() && w.still < 0.1 || w.umbrella.open < 1.) {
                self.mind_umbrella(&mut w, dt);
            }
            let mut intent = self.decide(&mut w, i, is_viewer, dt);
            if !intent.has_line {
                self.dodge(&w, id, i, &mut intent);
            }
            w.go(&intent, is_viewer, dt);
            if let Some(mate) = w.mate {
                self.take_along(&mut w, mate, &intent, dt);
            }
            self.crowd[id] = w;
        }
    }

    /// More people are out by day and in good weather. Close to a viewer on foot nobody appears or vanishes, except by
    /// bus.
    fn fade(&self, w: &mut Walker, dt: f64) {
        let is_close = |viewer: Id| {
            let z = self.crowd[viewer].z;
            w.z > z - 9. && w.z < z + 60.
        };
        let gets_off = matches!(w.doing, Doing::Alighting { .. });
        let is_out = if w.is_gone() {
            false
        } else if self.viewer.is_some_and(is_close) && !gets_off {
            w.shown > 0.5
        } else {
            // whoever waits for a bus does not mind the weather that much
            let takes_bus = matches!(w.doing, Doing::Queuing { .. } | Doing::Boarding { .. });
            w.rank < self.day.crowd * if takes_bus { 1.2 } else { 1. }
        };
        let goal = if is_out { 1. } else { 0. };
        w.shown += (goal - w.shown).clamp(-2.2 * dt, 2.2 * dt);
    }

    fn decide(&mut self, w: &mut Walker, i: usize, is_viewer: bool, dt: f64) -> Intent {
        let mut intent = Intent { to: None, speed: w.pace, face: None, look: 0., is_narrow: false, has_line: false };
        let now = w.off_middle();
        w.course.now = Some(now);
        if w.is_walking() {
            self.walk_along(w, i, now, dt, &mut intent);
            if !is_viewer && w.shown > 0.5 {
                self.consider_bus(w);
                self.consider_crossing(w);
            }
        } else {
            w.course.aim = None;
        }
        if let Doing::AtCurb { waited, .. } = &mut w.doing {
            *waited += dt;
        }
        if let Some(leg) = w.doing.leg() {
            self.go_there(w, leg, &mut intent);
        }
        match w.doing {
            Doing::AtCurb { .. } => self.wait_at_curb(w, &mut intent),
            Doing::Queuing { face, .. } => {
                intent.speed = 0.;
                intent.face = Some(face);
                intent.look = 0.5 * w.side * (self.now * 0.23 + w.seed * 30.).sin();
            }
            Doing::Gone => intent.speed = 0.,
            _ => {}
        }
        if !is_viewer
            && w.is_walking()
            && let Some(look) = self.glance(w)
        {
            intent.look = look;
        }
        intent
    }

    /// Whoever comes past a stop may decide to take the bus.
    fn consider_bus(&mut self, w: &mut Walker) {
        if w.mate.is_some() || w.garden {
            return;
        }
        for i in 0..self.stops.len() {
            let Stop { id, z } = self.stops[i];
            if id.side() != w.side || w.stop_seen == Some(id) || (w.z - z).abs() > 7. {
                continue;
            }
            w.stop_seen = Some(id);
            let slot = self.free_slot(|g| match g.doing {
                Doing::ToQueue { stop, slot, .. } | Doing::Queuing { stop, slot, .. } if stop == id => Some(slot),
                _ => None,
            });
            if slot < QUEUE && self.rng.chance(0.16) {
                w.doing = Doing::ToQueue { stop: id, slot, to: self.stops[i].place(slot) };
            }
        }
    }

    /// Whoever comes to a crossing may decide to go over.
    fn consider_crossing(&mut self, w: &mut Walker) {
        let n = nearest_crossing(w.z);
        if !w.is_walking() || w.crossing_seen == Some(n) {
            return;
        }
        let Some(z) = cross_at(n) else { return };
        let ahead = (z - w.z) * w.way;
        if ahead <= 0.5 || ahead >= 7. {
            return;
        }
        w.crossing_seen = Some(n);
        if !self.rng.chance(0.12) {
            return;
        }
        let slot = self.free_slot(|g| match g.doing {
            Doing::ToCurb { crossing, slot, .. } | Doing::AtCurb { crossing, slot, .. }
                if crossing == n && g.side == w.side =>
            {
                Some(slot)
            }
            _ => None,
        });
        let row = CURB + 0.75 * (slot / 4) as f64;
        let place = [-0.35, 0.85, -1.45, 1.75][slot % 4] * if w.mate.is_some() { 1.1 } else { 1. };
        let to = v2(w.side * row, z + place + self.rng.range(-0.12, 0.12));
        w.doing = Doing::ToCurb { crossing: n, slot, to };
    }

    /// Straight to the next point. Once they are there, the next thing begins.
    fn go_there(&mut self, w: &mut Walker, leg: Leg, intent: &mut Intent) {
        let to = leg.to - v2(w.off, w.z);
        let left = to.x.hypot(to.y);
        intent.to = Some(to);
        if let Doing::Crossing { .. } = w.doing {
            intent.speed *= 1.1;
        }
        if leg.stops {
            intent.speed = intent.speed.min(0.35 + left * 1.3);
        }
        if left >= leg.near {
            return;
        }
        match w.doing {
            Doing::ToQueue { stop, slot, .. } => {
                self.queue_up(w, stop, slot);
            }
            Doing::Boarding { stop, curb: Some(_), door } => w.doing = Doing::Boarding { stop, curb: None, door },
            Doing::Boarding { .. } => w.doing = Doing::Gone,
            Doing::Alighting { .. } => w.doing = Doing::Walking,
            Doing::ToCurb { crossing, slot, .. } => {
                let patience = self.rng.range(0.7, 2.);
                w.doing = Doing::AtCurb { crossing, slot, waited: 0., patience };
            }
            Doing::Crossing { .. } => {
                w.side = -w.side;
                w.way = if self.rng.chance(0.5) { 1. } else { -1. };
                w.doing = Doing::Walking;
            }
            Doing::Walking | Doing::Queuing { .. } | Doing::AtCurb { .. } | Doing::Gone => {}
        }
    }

    /// Looks to where the near cars come from, then the other way, and steps out if one can.
    fn wait_at_curb(&mut self, w: &mut Walker, intent: &mut Intent) {
        let Doing::AtCurb { crossing, waited, patience, .. } = w.doing else { return };
        let Some(z) = cross_at(crossing) else { return };
        intent.speed = 0.;
        intent.face = Some(-w.side * PI / 2.);
        intent.look = if waited < 0.9 {
            0.95
        } else if waited < 1.9 {
            -0.95
        } else {
            0.8 * (waited * 1.1).sin()
        };
        w.stance = Clip::Stand;
        if self.may_cross(crossing, z, waited > patience) {
            let aside = (w.z - z + self.rng.range(-0.4, 0.4)).clamp(-1.35, 1.35);
            w.doing = Doing::Crossing { crossing, to: v2(-w.side * CURB, z + aside) };
        }
    }

    /// How far somebody turns their head who comes towards the viewer and looks up for a moment, as some do.
    fn glance(&self, w: &Walker) -> Option<f64> {
        let viewer = &self.crowd[self.viewer?];
        let yaw = w.yaw?;
        if w.seed >= 0.55 || w.clip == Clip::Phone {
            return None;
        }
        let to = v2(viewer.off - w.off, viewer.z - w.z);
        let away = to.x.hypot(to.y);
        let turn = modulo(to.x.atan2(to.y) - yaw + PI, TAU) - PI;
        (away < 6. && turn.abs() < 1.2).then(|| turn.clamp(-0.9, 0.9) * sat((6. - away) * 0.8))
    }
}

//! How people get past each other. On the footway everybody chooses a line that leads through the others; on the way
//! to a stop or across the road they step round whoever is in front.

use super::Life;
use super::crowd::{Id, Walker};
use super::footway::Footway;
use super::walkers::Intent;
use crate::math::*;
use crate::path::{Place, chunk, place};

/// Somebody else on the same footway, as seen by whoever looks for a line.
#[derive(Clone, Copy, Debug)]
pub(super) struct Neighbor {
    /// Meters ahead.
    ahead: f64,
    /// How far they are from the middle of the way, outwards: now, and when the two meet.
    now: f64,
    then: f64,
    /// How much it matters to keep away from them.
    weight: f64,
    /// What it costs to pass them on the right.
    right: f64,
}

impl Life {
    /// Walks on along the street, on a line that leads past the others. `now`: how far out from the middle of the way
    /// they are.
    pub(super) fn walk_along(&mut self, w: &mut Walker, i: usize, now: f64, dt: f64, intent: &mut Intent) {
        if w.garden && place(chunk(w.z + w.way * 9.)) != Place::Garden {
            // the path ends here
            (w.way, w.side) = (-w.way, -w.side);
        }
        // the way they will be going in a couple of steps
        let z = w.z + w.way * 2.4;
        let footway = w.footway(z);
        intent.is_narrow = footway.is_narrow;
        intent.has_line = now > footway.inner - 0.5;
        if w.course.aim.is_none() {
            let aim = now.clamp(footway.inner, footway.outer);
            w.course.aim = Some(aim);
            w.course.smooth_aim = aim;
            w.course.think = 0.;
        }
        w.course.think -= dt;
        if w.course.think <= 0. {
            w.course.think = 0.12 + 0.06 * w.seed;
            self.find_line(w, i, now, &footway);
        }
        w.course.smooth_aim += (w.course.aim.unwrap_or(now) - w.course.smooth_aim) * (dt * 4.).min(1.);

        // however they dodge, they stay on the footway, both of them if they are two
        let [inner, outer] = footway.room(w.beside(w.file));
        let off = footway.middle + w.outward() * w.course.smooth_aim.clamp(inner, outer);
        let ahead = if w.course.held_up.is_some() { 0.9 } else { 2.2 };
        intent.to = Some(v2((off - w.off).clamp(-1.5, 1.5) * 0.9, w.way * ahead));
        if let Some(speed) = w.course.held_up {
            // wait behind, or make a quick step aside for whoever comes the other way
            intent.speed = intent.speed.min(if speed < -0.2 { 0.85 } else { speed.max(0.42) });
        }
    }

    /// Finds the line to take. A few across the footway are tried, each judged by how far it lies from where one is
    /// and would like to be, and by how close it comes to the others. Two who walk together try side by side first,
    /// and else one behind the other.
    fn find_line(&mut self, w: &mut Walker, i: usize, now: f64, footway: &Footway) {
        const LINES: i32 = 10;
        let mut near = std::mem::take(&mut self.near);
        self.look_around(w, i, now, &mut near);
        let has_mate = w.mate.is_some();
        let favorite = w.outward() * (footway.favorite - footway.middle);
        let last = w.course.aim.unwrap_or(now);
        let leftward = w.outward() * w.way;
        let mut best = f64::INFINITY;
        for in_file in [false, true].into_iter().take(if has_mate { 2 } else { 1 }) {
            let beside = w.beside(if in_file { 1. } else { 0. });
            let [inner, outer] = footway.room(beside);
            for k in 0..=LINES {
                let line = inner + (outer - inner) * f64::from(k) / f64::from(LINES);
                let mut cost = 0.30 * (line - favorite).abs() + 0.40 * (line - now).abs() + 0.34 * (line - last).abs();
                if in_file {
                    cost += 0.45;
                }
                for g in &near {
                    cost += g.cost(now, line, leftward);
                    if has_mate {
                        cost += g.discomfort(line + beside);
                    }
                }
                if cost < best {
                    best = cost;
                    w.course.aim = Some(line);
                    w.course.in_file = in_file;
                }
            }
        }
        self.near = near;
    }

    /// Lists everybody on the same footway who matters to somebody looking for a line. Also finds out whether somebody
    /// is right in front of them.
    fn look_around(&self, w: &mut Walker, i: usize, now: f64, near: &mut Vec<Neighbor>) {
        near.clear();
        w.course.held_up = None;
        let back = if w.mate.is_some() { -0.75 - 0.9 * w.file } else { -0.75 };
        for (id, g) in self.crowd.around(i, w.z, 6.5) {
            let Some(g_now) = g.course.now else { continue };
            let is_mate = w.mate.is_some_and(|m| m.id == id);
            let is_elsewhere = g.garden != w.garden || !g.garden && g.side != w.side;
            let ahead = (g.z - w.z) * w.way;
            if ahead < back || is_mate || is_elsewhere || g.is_gone() || g.shown < 0.2 {
                continue;
            }
            // those one does not catch up with are of no concern
            let speed = g.motion.y * w.way;
            let closing = w.pace - speed;
            if ahead > 0.75 && (closing < 0.1 || ahead > 4.4 && speed > -0.3) {
                continue;
            }
            // by the time the two meet they will be nearer to where they are heading
            let seconds = ahead.max(0.) / closing.max(0.3);
            let aside = g.course.aim.unwrap_or(g_now) - g_now;
            near.push(Neighbor {
                ahead,
                now: g_now,
                then: g_now + aside.clamp(-0.36 * seconds, 0.36 * seconds),
                weight: (1. - ahead.max(0.) / 8.) * if self.viewer == Some(id) { 2.5 } else { 1. },
                right: if speed < -0.3 && ahead > 0.6 { 0.30 } else { 0. },
            });
            if ahead > 0.05 && ahead < 1.1 && (g_now - now).abs() < 0.44 {
                let behind = if ahead < 0.7 { speed - 0.4 } else { speed };
                w.course.held_up = Some(w.course.held_up.unwrap_or(9.).min(behind));
            }
        }
    }
}

impl Neighbor {
    /// What stands against going over from `now` to `line`. `leftward`: 1 if outwards is to the left, else -1.
    fn cost(&self, now: f64, line: f64, leftward: f64) -> f64 {
        let mut cost = self.discomfort(line);
        let is_in_between = (self.now - now) * (self.now - line) < 0.;
        if self.ahead < 0.75 && (self.now - now).abs() > 0.3 && is_in_between {
            cost += 3.;
        }
        // whoever comes the other way is passed on the left if there is a choice
        if (line - self.then) * leftward < 0. {
            cost += self.right;
        }
        cost
    }

    /// How uncomfortably close one comes to them.
    fn discomfort(&self, line: f64) -> f64 {
        let space = if self.weight > 1. { 0.95 } else { 0.74 };
        let away = (self.then - line).abs();
        if away > space {
            return 0.;
        }
        ((space - away) * 1.6 + (space - 0.26 - away).max(0.) * 7.) * self.weight
    }
}

impl Life {
    /// Steps round whoever is in front on the way to a stop or across the road.
    pub(super) fn dodge(&self, w: &Walker, id: Id, i: usize, intent: &mut Intent) {
        let Some(to) = &mut intent.to else { return };
        let length = to.x.hypot(to.y);
        if length == 0. {
            return;
        }
        let onward = *to / length;
        // 1 along the street, -1 back, 0 straight across
        let along = if onward.y == 0. { 0. } else { onward.y.signum() };
        let (center, half) = self.width(w);
        let mut aside = 0.;
        for (_, g) in self.crowd.around(i, w.z, 6.) {
            // two who go side by side are looked at as one, by the one who leads
            let counts = g.lead.is_none_or(|lead| lead != id && self.crowd[lead].file > 0.35);
            if !counts || g.shown < 0.2 || g.is_gone() {
                continue;
            }
            let (g_center, g_half) = self.width(g);
            let need = half + g_half;
            let from = v2(g_center - center, g.z - w.z);
            let ahead = from.dot(onward);
            let across = from.x * onward.y - from.y * onward.x;
            let miss = across.abs() * along.abs();
            // round them on the side where there is more room
            let is_right = across > 0. || across == 0. && w.side > 0.;
            let way = if is_right { -along } else { along };
            if ahead.abs() < 0.6 && miss < need - 0.1 {
                aside += way * (need - 0.1 - miss) * 1.1;
            }
            if !(0.05..=6.).contains(&ahead) || miss > need {
                continue;
            }
            let speed = g.motion.dot(onward);
            let is_no_slower = w.speed - speed < 0.04 && w.pace - speed < 0.1;
            if is_no_slower || ahead > 4.2 && speed > -0.3 {
                continue;
            }
            aside += way * (need + 0.04 - miss) * (1. - ahead / 6.4) * 1.5;
            if ahead < 1. && miss < need - 0.32 {
                intent.speed = intent.speed.min(speed.max(0.32));
            }
        }
        // never so far that they turn back, or two pairs could face each other for ever where the one wants to step up
        // to the curb and the other stands
        to.x += (aside * 0.3).clamp(-0.9, 0.9) * length;
    }

    /// The middle of somebody and half the room they need. Two who walk together count as one wide person.
    fn width(&self, w: &Walker) -> (f64, f64) {
        match w.mate {
            Some(mate) => ((w.off + self.crowd[mate.id].off) / 2., 0.69 - 0.27 * w.file),
            None => (w.off, 0.39),
        }
    }
}

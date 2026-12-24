//! One step of somebody on foot: over the ground, with the feet, and beside whoever is with them.

use super::Life;
use super::crowd::{Doing, Mate, Walker};
use super::walkers::Intent;
use crate::math::*;

impl Walker {
    /// Moves over the ground. A viewer on foot sways less to the side.
    pub fn go(&mut self, intent: &Intent, is_viewer: bool, dt: f64) {
        self.speed += (intent.speed - self.speed).clamp(-2.6 * dt, 1.5 * dt);
        let mut motion = match intent.to {
            Some(to) if to != Vec2::ZERO => to / to.x.hypot(to.y) * self.speed,
            _ => Vec2::ZERO,
        };
        if is_viewer {
            motion.x = lerp(self.motion.x, motion.x, (dt * 4.).min(1.));
        }
        self.motion = motion;
        self.off += motion.x * dt;
        self.z += motion.y * dt;
        self.stride(dt);
        self.turn(intent.face.or(self.course_of(motion)), dt);
        if self.mate.is_none() {
            self.turn_head(intent.look, dt);
        }
    }

    /// Feet follow the ground covered: as somebody slows down, the stride shortens with them.
    fn stride(&mut self, dt: f64) {
        let (stride, pace) = self.clip.stride();
        let still = 1. - smooth(0.08, 0.62, self.speed / pace / self.size.sqrt());
        self.still += (still - self.still).clamp(-3.4 * dt, 3. * dt);
        if self.speed > 0.02 {
            self.phase += self.speed * dt / (stride * self.size * (1. - self.still).max(0.30));
        }
        self.phase = modulo(self.phase, 1.);
    }

    /// Which way they face when they go like this. Nobody turns with their last small step.
    fn course_of(&self, motion: Vec2) -> Option<f64> {
        (self.speed > 0.12).then(|| motion.x.atan2(motion.y))
    }

    /// Turns towards `yaw`, faster the farther it is.
    fn turn(&mut self, yaw: Option<f64>, dt: f64) {
        let Some(now) = self.yaw else {
            self.yaw = Some(yaw.unwrap_or(0.));
            return;
        };
        if let Some(yaw) = yaw {
            let most = dt * 3.4 * (0.25 + ((yaw - now) / 2.).sin().abs() * 2.2).min(1.);
            let left = modulo(yaw - now + PI, TAU) - PI;
            self.yaw = Some(now + left.clamp(-most, most));
        }
    }

    fn turn_head(&mut self, look: f64, dt: f64) {
        self.look += (look - self.look) * (dt * 3.5).min(1.);
    }

    /// Stays beside `w`, or behind them where it is narrow, and does what they do. `beside`: how many meters to the
    /// left of them.
    fn keep_level(&mut self, w: &Walker, beside: f64, dt: f64) {
        let crosses = matches!(w.doing, Doing::Crossing { .. } | Doing::ToCurb { .. });
        let beside = if crosses { 0.52 * beside.signum() } else { beside } * (1. - 0.8 * w.file);
        let behind = 0.05 + 0.85 * w.file;
        let (sin, cos) = w.yaw.unwrap_or_default().sin_cos();
        let place = v2(w.off + cos * beside - sin * behind, w.z - sin * beside - cos * behind);
        let before = v2(self.off, self.z);
        let left = place - before;
        let fastest = dt * (1.45 * w.speed + 0.5) / left.x.hypot(left.y).max(1e-3);
        let part = (dt * 5.).min(1.).min(fastest);
        self.off += left.x * part;
        self.z += left.y * part;
        self.motion = (v2(self.off, self.z) - before) / dt;
        self.speed = self.motion.x.hypot(self.motion.y);

        self.shown = w.shown;
        self.doing = w.doing;
        (self.side, self.way, self.garden) = (w.side, w.way, w.garden);
        self.course.now = Some(self.off_middle());
        self.course.aim = w.course.aim.map(|aim| aim + self.outward() * cos * beside);
    }
}

impl Life {
    /// Whoever walks along with `w` comes, too.
    pub(super) fn take_along(&mut self, w: &mut Walker, mate: Mate, intent: &Intent, dt: f64) {
        let goes_in_file = w.is_walking() && w.course.in_file || intent.is_narrow;
        w.file = (w.file + if goes_in_file { dt * 1.1 } else { -dt * 0.45 }).clamp(0., 1.);
        let mut m = self.crowd[mate.id];
        m.keep_level(w, mate.beside, dt);
        let (look, answer) = match intent.face {
            Some(_) => (intent.look, intent.look),
            None => self.chat(w.seed, mate.beside.signum()),
        };
        w.look = lerp(w.look, look, (dt * 3.).min(1.));
        m.stride(dt);
        m.turn(intent.face.or(m.course_of(w.motion)), dt);
        m.turn_head(answer, dt);
        self.crowd[mate.id] = m;
    }

    /// How far two turn their heads who chat: now one, now the other looks at whoever is beside them. `side`: 1 if the
    /// second one walks to the left of the first, else -1.
    fn chat(&self, seed: f64, side: f64) -> (f64, f64) {
        let turn = (self.now * 0.37 + seed * 60.).sin() * 2.;
        (sat(turn - 0.3) * 0.85 * side, -sat(0.5 - turn) * 0.95 * side)
    }
}

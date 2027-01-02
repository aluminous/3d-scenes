//! What hands do with the flight: look around, climb and sink, fly faster or slower, and turn.
use crate::scene::State;
use controls::Moves;
use std::f64::consts::TAU;

/// Radians that the view turns with each point of a drag, as on the web page.
const TURN: f64 = 0.0024;
/// The most that a drag of 1 may count for keys and sticks, which would turn the view too fast in a large window.
const KEYS: f64 = 0.9;
/// How far one can look down and up, and how low and high one can fly, in km.
const PITCH: [f64; 2] = [-1.45, 1.25];
const ALT: [f64; 2] = [1.9, 9.0];
/// How low and high the clouds can hang, in km. Lower ones would lie on the islands, higher ones come near the veils of ice.
const BASES: [f64; 2] = [0.5, 3.5];
/// How many times faster than by itself the flight can get, by the hand on W.
const FAST: f64 = 8.0;
/// How much quicker everything goes in a hurry.
const HURRY: f64 = 2.5;

/// A thumb that pushes to one side does not mean the little it strays to the other.
fn firm(v: f32) -> f64 { if v.abs() < 0.25 { 0.0 } else { v as f64 } }

impl State {
    /// How high the clouds hang by themselves, in km.
    pub const BASE: f64 = 1.25;
    /// Hangs the clouds `base` km above the sea. The viewer rises and sinks with them, to stay above.
    pub fn raise_clouds(&mut self, base: f64) {
        let base = base.clamp(BASES[0], BASES[1]);
        self.alt = (self.alt + (base - self.base)).clamp(ALT[0], ALT[1]);
        self.base = base;
    }
    /// Follows the hands for `dt` seconds. `unit`: the points that a drag of 1 is long. What they do lasts, but for flying on while time stands still.
    pub fn follow(&mut self, m: &Moves, unit: f64, dt: f64) {
        let dt = dt.clamp(0.0, 0.1) * if m.run > 0 { HURRY } else { 1.0 };
        let by_drag = m.held > 0 || m.flick != [0.0; 2];
        let turn = if by_drag { unit * TURN } else { (unit * TURN).min(KEYS) };
        self.yaw += m.look[0] as f64 * turn;
        self.pitch = (self.pitch + m.look[1] as f64 * turn).clamp(PITCH[0], PITCH[1]);
        self.alt = (self.alt / (m.zoom as f64).max(0.01) * (m.rise as f64 * dt * 0.5).exp()).clamp(ALT[0], ALT[1]);
        let [side, ahead] = m.walk.map(firm);
        self.course += side * dt * 0.6;
        self.push = 0.0;
        if m.pause > 0 {
            self.push = ahead * self.pace.max(1.0) * if m.run > 0 { HURRY } else { 1.0 };
        } else {
            self.pace = (self.pace + ahead * dt * (1.0 + 1.2 * self.pace)).clamp(0.0, FAST);
        }
    }
    /// Forgets what the hands have done: the flight goes on as it does by itself.
    pub fn let_go(&mut self) {
        let d = State::default();
        (self.pitch, self.alt, self.pace, self.push) = (d.pitch, d.alt + (self.base - d.base), d.pace, d.push);
        (self.yaw, self.course) = (whole(self.yaw), whole(self.course));
    }
}
/// The nearest number of whole turns, so that the way back is never a spin.
fn whole(angle: f64) -> f64 { (angle / TAU).round() * TAU }

#[cfg(test)]
mod tests {
    use super::*;
    fn after(s: State, m: Moves, seconds: f64) -> State {
        let mut s = s;
        for _ in 0..(seconds * 60.0) as usize { s.follow(&m, 800.0, 1.0 / 60.0); }
        s
    }
    fn walk(right: f32, ahead: f32) -> Moves { Moves { on: 1, walk: [right, ahead], ..Default::default() } }

    #[test]
    fn a_drag_turns_as_far_as_on_the_page_and_stops_before_the_sky_tips_over() {
        let mut s = State::default();
        s.follow(&Moves { held: 1, look: [0.125, 0.125], ..Default::default() }, 800.0, 0.0);
        assert!((s.yaw - 0.24).abs() < 1e-6 && (s.pitch - (-0.62 + 0.24)).abs() < 1e-6);
        s.follow(&Moves { look: [0.0, 9.0], ..Default::default() }, 800.0, 0.0);
        assert_eq!(s.pitch, 1.25);
        let mut keys = State::default();
        keys.follow(&Moves { look: [0.1, 0.0], ..Default::default() }, 800.0, 0.0);
        assert!((keys.yaw - 0.09).abs() < 1e-6, "keys turn at the same speed in every window");
    }
    #[test]
    fn closer_is_lower_and_there_is_a_lowest_and_a_highest() {
        let mut s = State::default();
        s.follow(&Moves { zoom: 1.5, ..Default::default() }, 800.0, 0.016);
        assert!((s.alt - 3.4).abs() < 1e-6);
        let rise = |by| Moves { rise: by, ..Default::default() };
        assert_eq!((after(s, rise(1.0), 9.0).alt, after(s, rise(-1.0), 9.0).alt), (9.0, 1.9));
    }
    #[test]
    fn the_flight_gets_faster_slower_and_stops_and_keeps_its_pace() {
        let fast = after(State::default(), walk(0.0, 1.0), 1.0);
        assert!(fast.pace > 2.0 && fast.push == 0.0);
        assert_eq!(after(fast, walk(0.0, 0.0), 5.0).pace, fast.pace);
        assert_eq!((after(fast, walk(0.0, 1.0), 9.0).pace, after(fast, walk(0.0, -1.0), 9.0).pace), (FAST, 0.0));
        assert!(after(State::default(), walk(1.0, 0.1), 1.0).course > 0.5);
        assert_eq!(after(State::default(), walk(1.0, 0.1), 1.0).pace, 1.0, "a thumb is never quite level");
    }
    #[test]
    fn while_time_stands_still_one_flies_only_by_hand() {
        let s = after(State::default(), Moves { pause: 1, ..walk(0.0, -1.0) }, 1.0);
        assert_eq!((s.push, s.pace), (-1.0, 1.0));
        assert_eq!(after(s, Moves { pause: 1, ..walk(0.0, 0.0) }, 1.0).push, 0.0);
    }
    #[test]
    fn the_viewer_rises_with_the_clouds_and_comes_back_with_them() {
        let mut s = State::default();
        s.raise_clouds(3.25);
        assert_eq!((s.base, s.alt), (3.25, 7.1));
        s.alt = 2.0;
        s.let_go();
        assert_eq!(s.alt, 7.1, "let go, one is above them again");
        s.raise_clouds(9.0);
        assert_eq!(s.base, 3.5);
        s.raise_clouds(1.25);
        assert!((s.alt - 5.1).abs() < 1e-9);
    }
    #[test]
    fn letting_go_leads_back_without_a_spin() {
        let mut s = State { course: 7.0 * TAU + 0.5, yaw: -TAU - 0.2, pace: 3.0, alt: 2.0, ..Default::default() };
        s.let_go();
        assert_eq!((s.course, s.yaw, s.pace, s.alt), (7.0 * TAU, -TAU, 1.0, 5.1));
    }
}

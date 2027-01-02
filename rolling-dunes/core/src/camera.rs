//! Lets somebody look round and move over the land: what `controls` makes of fingers, mouse, keys and game controllers.
//!
//! Drags are given in parts of the longer side of the picture, right and down, and points of it from 0 to 1 from the upper left.

use controls::Moves;

use crate::film::Shot;
use crate::land::Land;
use crate::lens::{fit, through, Lens, Stand, V3};
use crate::places::Place;

/// Not farther than this from the viewpoint of the place, in meters: the numbers of the shaders get coarse.
const ROAM: f32 = 1500.;
/// Nobody climbs higher than this above the ground. (But the ground may fall away below them.)
const HIGH: f32 = 160.;
/// Whoever is this low above the ground goes up and down with it. Whoever is that high flies on at one height, like an
/// airplane: in between it is a little of both.
const AIR: (f32, f32) = (5., 25.);
const PITCH: (f32, f32) = (-80., 70.);

/// How quickly to follow the fingers, and to go back to the viewpoint: this many times nearer (as a power of e) in a second.
const PACE: (f32, f32) = (18., 3.);
/// Beyond so many meters it goes more slowly, and not up and down with every dune on the way.
const FAR: f32 = 20.;
/// Who flies (`flights.rs`) looks ahead again after so many seconds, and turns there more slowly.
const LOOK: (f32, f32) = (5., 0.9);
/// The same on the way of a film (`film.rs`): at first, and later on.
const LED: (f32, f32) = (0.4, 1.6);
/// Whoever hurries is so many times as fast.
const HURRY: f32 = 3.;
/// Whoever goes to a spot comes so many times closer to it.
const THERE: f32 = 4.;

/// What two fingers hold.
#[derive(Clone, Copy)]
struct Hold {
    point: V3,
    /// Whether it is ground. Otherwise it is only a point in the air ahead.
    ground: bool,
}

pub struct Camera {
    /// Where the middle of everything lies on the land.
    middle: [f32; 2],
    view: f32,
    /// How often the focal length is doubled, see `Now`.
    closer: f32,
    size: [f32; 2],
    /// The place, whose viewpoint is for a tall picture.
    home: Place,
    /// Where the fingers want us to be, and where we are, which follows a little behind.
    want: Stand,
    is: Stand,
    /// The height of the ground under us, without the jolts.
    under: f64,
    hold: Option<Hold>,
    held: bool,
    /// How quickly we follow: slower on the way back to the viewpoint, or to a spot.
    pace: f32,
    /// On that way the land lies far below.
    soars: bool,
    /// A film moves us, and nobody has taken over yet.
    led: bool,
    /// It has us at this very height.
    level: Option<f64>,
    /// Something else carries us along, and one can only look round: seconds since that was done.
    carried: Option<f32>,
    /// How far it was moved since the last step, and how fast the view turns and moves on by itself: degrees and meters a second.
    moved: [f32; 2],
    spin: [f32; 2],
    drift: [f32; 2],
}

/// How low the eye may be. The coarser the land is known somewhere, the higher one has to stay to find it beautiful.
fn lowest(land: &Land, x: f32, y: f32) -> f32 {
    let (mut left, mut cell) = (1., 0.);
    for (k, level) in land.levels.iter().enumerate().skip(1).rev() {
        let w = land.weight(k, x, y) * left;
        cell += w * level.cell;
        left -= w;
    }
    // where it is known best one may lie down on it
    0.02 + (cell + left * land.levels[0].cell - 0.5).max(0.) * 0.2
}

/// A drag that is no number, as on a canvas without any width, counts as none. The picture would stay black for ever.
fn number(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(-10., 10.)
    } else {
        0.
    }
}

/// How much somebody who is so high above the ground stays at that height when it rises or falls.
fn flies(up: f32) -> f32 {
    let t = ((up - AIR.0) / (AIR.1 - AIR.0)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// How much of the way to go in this time.
fn share(dt: f32, rate: f32) -> f32 {
    1. - (-dt * rate).exp()
}

fn viewpoint(p: &Place, size: [f32; 2]) -> Stand {
    Stand { at: [0.; 2], up: p.high(size), to: p.to, pitch: fit(p.pitch, size) }
}

impl Camera {
    /// At the viewpoint of a place. `size`: of the picture.
    pub fn new(p: &Place, land: &Land, size: [f32; 2]) -> Self {
        let stand = viewpoint(p, size);
        Self {
            middle: p.at,
            view: p.view,
            closer: 0.,
            size,
            home: *p,
            want: stand,
            is: stand,
            under: p.foot(land),
            hold: None,
            held: false,
            pace: PACE.0,
            soars: false,
            led: false,
            level: None,
            carried: p.flies.then_some(0.),
            moved: [0.; 2],
            spin: [0.; 2],
            drift: [0.; 2],
        }
    }

    /// Looks through another lens from now on: `closer` of `Now`.
    pub fn zoom(&mut self, closer: f32) {
        self.closer = closer;
    }

    /// The angle that the longer side of the picture takes, in degrees.
    fn view(&self) -> f32 {
        through(self.view, self.closer)
    }

    pub fn resize(&mut self, size: [f32; 2]) {
        let still_there = self.want == self.viewpoint();
        self.size = size;
        if still_there {
            // whoever is still on the way there goes on from where they are
            let before = self.want;
            self.want = self.viewpoint();
            self.is.pitch += self.want.pitch - before.pitch;
            self.is.up *= self.want.up / before.up;
        }
    }

    fn viewpoint(&self) -> Stand {
        viewpoint(&self.home, self.size)
    }

    /// Goes back to the viewpoint, the short way round.
    pub fn go_back(&mut self) {
        let mut to = self.viewpoint();
        to.to += ((self.is.to - to.to) / 360.).round() * 360.;
        self.let_go(false);
        self.want = to;
        self.set_out();
    }

    /// Goes to where we want to be bit by bit.
    fn set_out(&mut self) {
        let far = (self.want.at[0] - self.is.at[0]).hypot(self.want.at[1] - self.is.at[1]);
        (self.led, self.level, self.soars) = (false, None, far > FAR);
        self.pace = PACE.1 * (FAR / far.max(FAR)).sqrt().max(0.4);
    }

    /// Follows a film: this is what it wants now. A finger that comes down stops it.
    pub fn lead(&mut self, land: &Land, shot: Shot, dt: f32) {
        if !self.led {
            self.let_go(false);
            (self.led, self.pace) = (true, LED.0);
        }
        self.level = None;
        match shot {
            // we come there softly, wherever we are
            Shot::To(mut to) => {
                self.pace += (LED.1 - self.pace) * share(number(dt).max(0.), 0.4);
                to.to += ((self.is.to - to.to) / 360.).round() * 360.;
                self.want = to;
                self.put(land, to.at, self.ground(land, to.at) + f64::from(to.up));
            }
            Shot::At { stand, height, cut } => {
                (self.want, self.level) = (stand, Some(height));
                if cut {
                    self.is = stand;
                }
                // it sets off softly
                self.pace = LED.1;
            }
            Shot::Stay | Shot::Over => self.want = self.is,
        }
    }

    /// Whether a film moves us.
    pub fn led(&self) -> bool {
        self.led
    }

    fn ground(&self, land: &Land, at: [f32; 2]) -> f64 {
        land.exact_floor([0, 1].map(|k| f64::from(self.middle[k]) + f64::from(at[k])))
    }

    /// What one would see from where the fingers want us to be.
    fn lens(&self, land: &Land) -> Lens {
        let w = &self.want;
        let eye = [w.at[0].into(), w.at[1].into(), self.ground(land, w.at) + f64::from(w.up)];
        Lens::new(eye, w.to, w.pitch, self.view(), self.size)
    }

    /// Moves there, but not into the ground, nor out of the land or the air. `height`: of the eye. Nobody has to come down only
    /// because the ground does.
    fn put(&mut self, land: &Land, at: [f32; 2], height: f64) {
        let far = at[0].hypot(at[1]);
        let at = if far > ROAM { at.map(|v| v * ROAM / far) } else { at };
        let low = lowest(land, self.middle[0] + at[0], self.middle[1] + at[1]);
        // the viewpoint itself may be lower
        let low = if self.home.grains { low.min(self.home.high(self.size)) } else { low };
        let ground = self.ground(land, at);
        let most = HIGH.max((self.ground(land, self.want.at) - ground) as f32 + self.want.up);
        self.want.at = at;
        self.want.up = ((height - ground) as f32).clamp(low, most.max(low));
    }

    /// Does what a hand has done since the last frame, `dt` seconds ago. `glide`: whether a view that is still turning or moving
    /// when it is let go goes on for a while.
    pub fn obey(&mut self, land: &Land, m: &Moves, dt: f32, glide: bool) {
        // `controls` counts in the shorter side, or a little more of an upright picture
        let [w, h] = self.size.map(|n| n.max(1.));
        let unit = h.min(w * 1.2) / w.max(h);
        let drags = m.pan != [0.; 2] || m.zoom != 1.;
        if m.held > 0 && !self.led && self.pace == PACE.0 {
            // nothing goes on under a finger
            self.touched();
        }
        if m.look != [0.; 2] {
            // the picture goes along with the hand, so the view turns the other way
            self.turn(-m.look[0] * unit, m.look[1] * unit);
            self.hold = None;
        }
        if drags {
            // the wheel turns now here, now there; fingers hold on to what they have
            if self.hold.is_none() || m.held == 0 {
                self.grab(land, m.at);
            }
            self.pull(land, m.pan[0] * unit, m.pan[1] * unit);
            self.close_in(land, m.zoom);
        }
        if m.held == 0 && self.held {
            self.let_go(glide);
        }
        if m.flick != [0.; 2] && glide {
            self.spin = self.degrees(-m.flick[0] * unit, m.flick[1] * unit);
        }
        if m.travels() {
            let dt = if m.run > 0 { dt * HURRY } else { dt };
            self.walk(land, m.walk[1], m.walk[0], m.rise, dt);
        }
        if m.tap[2] >= 2. {
            self.go_there(land, [m.tap[0], m.tap[1]]);
        }
    }

    /// How far the view turns for a drag.
    fn degrees(&self, x: f32, y: f32) -> [f32; 2] {
        [number(x) * self.view() / self.want.pitch.to_radians().cos().max(0.4), number(y) * self.view()]
    }

    /// The view turns so that what is under the finger goes along.
    fn turn(&mut self, x: f32, y: f32) {
        let by = self.degrees(x, y);
        self.touched();
        self.spin_by(by);
    }

    /// Goes most of the way to the ground that is seen there, or back to the viewpoint if that is the sky.
    fn go_there(&mut self, land: &Land, t: [f32; 2]) {
        self.touched();
        let ray = self.lens(land).ray(t.map(|v| number(v).clamp(0., 1.)));
        let Some((point, _)) = self.lens(land).strike(land, self.middle, ray, self.want.up, 2. * ROAM) else {
            return self.go_back();
        };
        self.hold = Some(Hold { point, ground: true });
        self.close_in(land, THERE);
        self.let_go(false);
        self.set_out();
    }

    /// Somebody takes over: from where we are, if we were on the way back.
    fn touched(&mut self) {
        (self.held, self.led, self.level, self.spin) = (true, false, None, [0.; 2]);
        if self.pace != PACE.0 {
            self.pace = PACE.0;
            self.want = self.is;
        }
    }

    fn spin_by(&mut self, by: [f32; 2]) {
        self.want.to += by[0];
        self.want.pitch = (self.want.pitch + by[1]).clamp(PITCH.0, PITCH.1);
    }

    /// Two fingers come down round this point, or the wheel turns there. They hold the ground that is seen there.
    fn grab(&mut self, land: &Land, t: [f32; 2]) {
        if self.carried.is_some() {
            return;
        }
        let t = t.map(|v| number(v).clamp(0., 1.));
        self.touched();
        let (lens, up) = (self.lens(land), self.want.up);
        let ray = lens.ray(t);
        // not too far, or a small move would take us beyond the horizon
        let reach = 40. * up + 10.;
        let point = match lens.strike(land, self.middle, ray, up, reach) {
            Some((point, _)) => Hold { point, ground: true },
            None => {
                let level = ray[0].hypot(ray[1]).max(0.05);
                let far = (10. * up).clamp(1., 300.);
                let point = [
                    lens.eye[0] + ray[0] / level * far,
                    lens.eye[1] + ray[1] / level * far,
                    lens.eye[2] - (up * 0.5).min(far * 0.1),
                ];
                Hold { point, ground: false }
            }
        };
        self.hold = Some(point);
    }

    /// They go this far together: what they hold goes along.
    fn pull(&mut self, land: &Land, x: f32, y: f32) {
        let Some(hold) = self.hold else { return };
        let lens = self.lens(land);
        let to = [0, 1, 2].map(|i| hold.point[i] - lens.eye[i]);
        let far = to[0].hypot(to[1]).hypot(to[2]).max(0.01);
        // the flatter we look at it, the farther the same drag goes, up to a point
        let steep = if hold.ground { (-to[2] / far).clamp(0.16, 1.) } else { 0.5 };
        let view = self.view().to_radians();
        let (x, y) = (number(x) * view * far, number(y) * view * far / steep);
        let (s, c) = self.want.to.to_radians().sin_cos();
        // drags to the right move us to the left, drags down move us ahead
        let by = [y * c - x * s, y * s + x * c];
        self.shift(land, by);
        self.moved = [self.moved[0] + by[0], self.moved[1] + by[1]];
    }

    /// Moves over the land: as high above it as before, or at the same height if that is high above it.
    fn shift(&mut self, land: &Land, by: [f32; 2]) {
        // bit by bit: how much it goes along with the ground changes on the way
        let parts = (by[0].hypot(by[1]) / (0.2 * self.want.up).max(1.)).ceil().clamp(1., 24.);
        for _ in 0..parts as u32 {
            let (from, up) = (self.ground(land, self.want.at), self.want.up);
            let at = [0, 1].map(|k| self.want.at[k] + by[k] / parts);
            let to = self.ground(land, at);
            self.put(land, at, to + f64::from(up) - (to - from) * f64::from(flies(up)));
        }
    }

    /// They go apart, or the wheel turns: we come this many times closer to what they hold.
    fn close_in(&mut self, land: &Land, by: f32) {
        let Some(hold) = self.hold else { return };
        let eye = self.lens(land).eye;
        let t = if by.is_finite() { 1. - 1. / by.clamp(0.2, 5.) } else { 0. };
        let [x, y, z] = [0, 1, 2].map(|i| eye[i] + (hold.point[i] - eye[i]) * t);
        if hold.ground {
            self.put(land, [x, y], z.into());
        } else {
            self.shift(land, [x - eye[0], y - eye[1]]);
        }
    }

    /// Goes on foot, or flies: ahead, to the right and up, each -1 to 1, for so many seconds. The higher, the faster.
    fn walk(&mut self, land: &Land, ahead: f32, right: f32, up: f32, dt: f32) {
        if self.carried.is_some() {
            return;
        }
        if self.pace != PACE.0 {
            self.touched();
            self.held = false;
        }
        let [ahead, right, up, dt] = [ahead, right, up, dt].map(number);
        let fast = (1.5 + 1.2 * self.want.up).min(80.) * dt;
        let (s, c) = self.want.to.to_radians().sin_cos();
        if ahead != 0. || right != 0. {
            self.shift(land, [(ahead * c + right * s) * fast, (ahead * s - right * c) * fast]);
        }
        if up != 0. {
            let height = self.ground(land, self.want.at) + f64::from(self.want.up * (up * dt * 1.4).exp());
            self.put(land, self.want.at, height);
        }
    }

    /// The fingers are lifted. `glide`: whether it goes on for a while.
    fn let_go(&mut self, glide: bool) {
        self.held = false;
        self.hold = None;
        if !glide {
            (self.spin, self.drift) = ([0.; 2], [0.; 2]);
        }
    }

    /// Lets time pass. Returns where we are, and the height of the eye.
    pub fn step(&mut self, land: &Land, dt: f32) -> (Stand, f64) {
        let dt = number(dt).max(0.);
        if self.held {
            if dt > 0. {
                let learn = share(dt, 18.);
                for i in 0..2 {
                    self.drift[i] += (self.moved[i] / dt - self.drift[i]) * learn;
                }
            }
        } else {
            if self.spin[0].hypot(self.spin[1]) > 0.5 {
                self.spin_by(self.spin.map(|v| v * dt));
            }
            if self.drift[0].hypot(self.drift[1]) > 0.02 * self.want.up {
                self.shift(land, self.drift.map(|v| v * dt));
            }
            let left = 1. - share(dt, 4.);
            self.spin = self.spin.map(|v| v * left);
            self.drift = self.drift.map(|v| v * left);
        }
        self.moved = [0.; 2];
        if let Some(rests) = &mut self.carried {
            *rests = if self.held || self.led { 0. } else { *rests + dt };
            if *rests > LOOK.0 && self.pace == PACE.0 && self.want != self.viewpoint() {
                self.go_back();
                self.pace = LOOK.1;
            }
        }

        self.soars &= self.pace != PACE.0 && !self.led;
        let high = [self.is, self.want].map(|s| self.ground(land, s.at) + f64::from(s.up));
        let (w, is) = (self.want, &mut self.is);
        let by = share(dt, self.pace);
        is.to += (w.to - is.to) * by;
        is.pitch += (w.pitch - is.pitch) * by;
        is.up *= (w.up / is.up).powf(by);
        for i in 0..2 {
            is.at[i] += (w.at[i] - is.at[i]) * by;
        }
        // comes to rest for good, so that what is worked out for somebody who stays holds
        let off = (w.at[0] - is.at[0]).hypot(w.at[1] - is.at[1]).max((w.up - is.up).abs()) / w.up;
        let rests = !self.led && off < 1e-3 && (w.to - is.to).abs().max((w.pitch - is.pitch).abs()) < 2e-3;
        if rests {
            *is = w;
            self.pace = PACE.0;
        }
        let ground = self.ground(land, self.is.at);
        // straight there, but over whatever is in the way
        let low = lowest(land, self.middle[0] + self.is.at[0], self.middle[1] + self.is.at[1]).clamp(1., HIGH);
        let straight = ((high[0] + (high[1] - high[0]) * f64::from(by) - ground) as f32).max(low.min(self.want.up));
        let much = if self.soars { 1. } else { flies(self.is.up.min(straight)) };
        if !rests {
            self.is.up += (straight - self.is.up) * much;
        }
        self.under += (ground - self.under) * f64::from(much);
        if let Some(height) = self.level {
            (self.is.up, self.under) = (((height - ground) as f32).max(low), ground);
        }
        let is = self.is;
        let up = f64::from(is.up);
        self.under += (ground - self.under) * f64::from(share(dt, 14.));
        // by less than anybody sees
        if (ground - self.under).abs() < up * 3e-5 {
            self.under = ground;
        }
        // jolts are smoothed, but not so much that we end up in the sand
        let under = self.under.clamp(ground - up * 0.4, ground + up);
        (is, under + up)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::film::{Film, Ride};
    use crate::places::PLACES;
    use crate::scene::load;

    fn camera(place: usize) -> (Camera, Land) {
        let p = &PLACES[place];
        let land = load(p.land);
        (Camera::new(p, &land, [400., 860.]), land)
    }

    fn step(c: &mut Camera, land: &Land, dt: f32) -> (Stand, f32) {
        let (stand, height) = c.step(land, dt);
        (stand, height as f32)
    }

    fn settle(c: &mut Camera, land: &Land) -> (Stand, f32) {
        for _ in 0..600 {
            step(c, land, 1. / 60.);
        }
        step(c, land, 1. / 60.)
    }

    /// The pictures get smaller or larger while people watch, and the sides of a small one are rounded.
    #[test]
    fn another_number_of_pixels_does_not_move_the_view() {
        let (mut c, land) = camera(4);
        c.turn(0.4, 0.1);
        settle(&mut c, &land);
        c.go_back();
        let (on_the_way, _) = step(&mut c, &land, 0.1);
        c.resize([160., 343.]);
        let (then, _) = step(&mut c, &land, 1e-4);
        let off = (then.to - on_the_way.to).abs().max((then.pitch - on_the_way.pitch).abs());
        assert!(off < 0.1, "{off} degrees");
        let (there, _) = settle(&mut c, &land);
        assert_eq!(there.pitch, fit(PLACES[4].pitch, [160., 343.]));
    }

    #[test]
    fn what_is_under_the_finger_goes_along() {
        let (mut c, land) = camera(4);
        let (from, to) = ([0.3, 0.4], [0.6, 0.45]);
        let ray = c.lens(&land).ray(from);
        // the longer side is the height
        c.turn((to[0] - from[0]) * 400. / 860., to[1] - from[1]);
        c.let_go(false);
        settle(&mut c, &land);
        let now = c.lens(&land).ray(to);
        let off = crate::lens::dot(ray, now).clamp(-1., 1.).acos().to_degrees();
        assert!(off < 2., "{off} degrees off");
    }

    #[test]
    fn two_fingers_hold_the_ground() {
        let (mut c, land) = camera(4);
        c.grab(&land, [0.5, 0.8]);
        let point = c.hold.unwrap().point;
        for _ in 0..50 {
            c.pull(&land, 0.001, 0.002);
        }
        let lens = c.lens(&land);
        let ray = lens.ray([0.5 + 0.05 * 860. / 400., 0.9]);
        let to = crate::lens::unit([0, 1, 2].map(|i| point[i] - lens.eye[i]));
        let off = crate::lens::dot(ray, to).clamp(-1., 1.).acos().to_degrees();
        assert!(off < 4., "{off} degrees off");
        // and spreading them brings us closer to it
        let far = |c: &Camera| {
            let e = c.lens(&land).eye;
            (e[0] - point[0]).hypot(e[1] - point[1]).hypot(e[2] - point[2])
        };
        let before = far(&c);
        for _ in 0..10 {
            c.close_in(&land, 1.1);
        }
        let by = before / far(&c);
        assert!((by - 1.1f32.powi(10)).abs() < 0.1, "{by} times closer");
    }

    /// Two taps lead most of the way to what is seen there, smoothly and never through a dune. Two on the sky lead back.
    #[test]
    fn two_taps_lead_there_and_back() {
        for place in [0, 1, 3, 4, 7] {
            let (mut c, land) = camera(place);
            let start = step(&mut c, &land, 0.);
            let tap = |x, y| Moves { on: 1, tap: [x, y, 2.], ..Moves::default() };
            for y in [0.95, 0.8, 0.7] {
                let ray = c.lens(&land).ray([0.6, y]);
                let Some((point, far)) = c.lens(&land).strike(&land, c.middle, ray, c.want.up, 2. * ROAM) else {
                    continue;
                };
                if far < 0.1 {
                    // as close as one may come
                    continue;
                }
                c.obey(&land, &tap(0.6, y), 0.016, true);
                let mut before = step(&mut c, &land, 0.);
                for _ in 0..60 * 20 {
                    c.obey(&land, &Moves { on: 1, ..Moves::default() }, 1. / 60., true);
                    let now = step(&mut c, &land, 1. / 60.);
                    let over = now.1 - c.ground(&land, now.0.at) as f32;
                    let speed = (now.1 - before.1).abs() * 60.;
                    assert!(over > 0.01 && speed < 30. + far, "place {place}, {far} m away: {over} m up, {speed} m/s");
                    before = now;
                }
                let (s, height) = before;
                let left = (s.at[0] - point[0]).hypot(s.at[1] - point[1]).hypot(height - point[2]);
                println!("place {place}, {y}: {far:.1} m away, then {left:.1} m, {:.2} m up", s.up);
                assert!(left < far * 0.45, "place {place}: {left} m left of {far}");
            }
            // up there is nothing but sky
            c.turn(0., 5.);
            c.obey(&land, &tap(0.5, 0.001), 0.016, true);
            let (s, height) = settle(&mut c, &land);
            assert!(s.at == [0.; 2] && (height - start.1).abs() < 0.01, "place {place}: {s:?}");
        }
    }

    /// What is no number does not stay.
    #[test]
    fn odd_drags_do_no_harm() {
        let (mut c, land) = camera(4);
        let odd = [f32::NAN, f32::INFINITY, -f32::INFINITY, 1e30];
        for v in odd {
            for kind in 0..5 {
                c.grab(&land, [0.5, 0.8]);
                match kind {
                    0 => c.turn(v, 0.),
                    1 => c.turn(0., v),
                    2 => c.pull(&land, v, v),
                    3 => c.close_in(&land, v),
                    _ => c.grab(&land, [v, v]),
                }
                c.pull(&land, 0.01, 0.01);
                step(&mut c, &land, 0.016);
                c.let_go(true);
                let (s, height) = step(&mut c, &land, 0.016);
                let all = [s.at[0], s.at[1], s.up, s.to, s.pitch, height];
                assert!(all.iter().all(|v| v.is_finite()), "{v} as {kind}: {all:?}");
            }
        }
    }

    /// A film takes us along from wherever we are, and lets go of us as soon as a finger comes down.
    #[test]
    fn films_can_be_stopped() {
        for place in [4, 6] {
            let (mut c, land) = camera(place);
            c.turn(0.3, 0.1);
            c.let_go(false);
            settle(&mut c, &land);
            let mut film = Film::default();
            film.start(Ride::Here, true);
            let (mut before, dt) = (step(&mut c, &land, 0.), 1. / 60.);
            for k in 0..60 * 40 {
                c.lead(&land, film.go_on(place, &PLACES[place], &land, PLACES[place].hour, [400., 860.], dt), dt);
                let now = step(&mut c, &land, dt);
                let (s, b) = (now.0, before.0);
                let speed = (s.at[0] - b.at[0]).hypot(s.at[1] - b.at[1]).hypot(now.1 - before.1) / dt;
                assert!(speed < 5. && (s.to - b.to).abs() / dt < 25., "{speed} m/s after {k} frames");
                before = now;
            }
            assert!(c.led());
            c.turn(0., 0.);
            c.let_go(true);
            assert!(!c.led());
            let (s, _) = settle(&mut c, &land);
            assert!((s.at[0] - before.0.at[0]).hypot(s.at[1] - before.0.at[1]) < 1.);
        }
    }

    /// Somebody who has just asked for a film sees the first wide shot after a moment in the dark. Then the eye stays at one
    /// height until the next one, and who takes over goes on from there.
    #[test]
    fn airplanes_carry_the_camera_level() {
        for place in 0..4 {
            let (mut c, land) = camera(place);
            let mut film = Film::default();
            film.start(Ride::Here, true);
            let dt = 1. / 60.;
            let (mut before, mut cuts) = (step(&mut c, &land, 0.), 0);
            for _ in 0..60 * 90 {
                let shot = film.go_on(place, &PLACES[place], &land, PLACES[place].hour, [400., 860.], dt);
                let light = film.light();
                c.lead(&land, shot, dt);
                let now = step(&mut c, &land, dt);
                if let Shot::At { cut: true, .. } = shot {
                    assert!(light < 0.05, "place {place}: a cut with {light} light");
                    cuts += 1;
                } else {
                    let (s, b) = (now.0, before.0);
                    let speed = (s.at[0] - b.at[0]).hypot(s.at[1] - b.at[1]) / dt;
                    assert!((now.1 - before.1).abs() < 1e-3 && speed < 50., "place {place}: {} m", now.1 - before.1);
                }
                before = now;
            }
            assert!(cuts > 1);
            c.turn(0.01, 0.);
            c.let_go(false);
            let now = settle(&mut c, &land);
            assert!((now.1 - before.1).abs() < 1., "place {place}: from {} to {} m", before.1, now.1);
        }
    }

    /// Who moves on by hand high above the ground stays at that height, over valleys, too, and comes back to it behind a crest.
    /// Who stands on the ground goes up and down with it.
    #[test]
    fn high_up_one_stays_at_that_height() {
        let (mut c, land) = camera(1);
        let start = step(&mut c, &land, 0.).1;
        let walk = |c: &mut Camera, ahead: f32, up: f32, times: usize| {
            for _ in 0..times {
                c.walk(&land, ahead, 0., up, 1. / 60.);
                step(c, &land, 1. / 60.);
            }
            settle(c, &land)
        };
        let up = walk(&mut c, 0., 1., 170).1;
        assert!(up - start > 40., "{} m higher", up - start);
        let (s, height) = walk(&mut c, 1., 0., 400);
        assert!(s.at[0].hypot(s.at[1]) > 200. && s.up > 80., "{s:?}");
        assert!((height - up).abs() < 1.5, "from {up} to {height} m");
        let (s, height) = walk(&mut c, -1., 0., 400);
        assert!((height - up).abs() < 3., "back at {height} m instead of {up}: {s:?}");

        let (mut c, land_) = camera(4);
        let first = step(&mut c, &land_, 0.);
        c.grab(&land_, [0.5, 0.8]);
        for _ in 0..40 {
            c.pull(&land_, 0., 0.02);
        }
        c.let_go(false);
        let (s, _) = settle(&mut c, &land_);
        assert!((s.up - first.0.up).abs() < 0.05 && s.at != [0.; 2], "{s:?}");
    }

    /// Whatever the fingers do, the eye stays above the sand, and comes to rest when they are gone.
    #[test]
    fn nobody_ends_up_in_the_sand() {
        for place in [0, 3, 4, 7] {
            let (mut c, land) = camera(place);
            let mut n = 7u32;
            let mut r = || {
                n = n.wrapping_mul(1664525).wrapping_add(1013904223);
                (n >> 8) as f32 / 16777216.
            };
            for i in 0..6000 {
                let kind = i / 50 % 4;
                match kind {
                    0 => c.turn(r() * 0.1 - 0.05, r() * 0.1 - 0.05),
                    1 | 2 => {
                        if i % 50 == 0 {
                            c.grab(&land, [r(), r()]);
                        }
                        c.pull(&land, r() * 0.06 - 0.03, r() * 0.06 - 0.03);
                        c.close_in(&land, 0.93 + r() * 0.16);
                    }
                    _ => c.walk(&land, r() * 2. - 1., r() * 2. - 1., r() * 2. - 1., 0.016),
                }
                if i % 50 == 49 {
                    c.let_go(r() > 0.3);
                }
                let (s, height) = step(&mut c, &land, 0.1 * r() * r());
                let over = height - c.ground(&land, s.at) as f32;
                assert!(over > 0.01 && over < 2.1 * HIGH + 250., "{over} m above the ground");
                assert!(s.at[0].hypot(s.at[1]) <= ROAM * 1.001 && (-81. ..71.).contains(&s.pitch));
            }
            c.let_go(true);
            let end = settle(&mut c, &land);
            assert_eq!(end, step(&mut c, &land, 0.016));
            // and finds back
            c.go_back();
            let (s, height) = settle(&mut c, &land);
            let p = &PLACES[place];
            let off = (s.to - p.to).rem_euclid(360.);
            assert!(s.at == [0.; 2] && s.up == p.high([400., 860.]) && off.min(360. - off) < 0.01, "{s:?}");
            assert!((height - land.floor(p.at[0], p.at[1]) - s.up).abs() < 1e-3);
        }
    }

    /// Who lies on the sand sees every hundredth of a millimeter: while a film goes on, each step is as long as the last one.
    #[test]
    fn nobody_trembles_over_the_grains() {
        let i = PLACES.iter().position(|p| p.name == "Grains").expect("grains");
        let (p, land, size) = (&PLACES[i], crate::scene::load(PLACES[i].land), [1080., 2340.]);
        let (mut c, mut film, dt) = (Camera::new(p, &land, size), Film::default(), 1. / 60.);
        film.start(Ride::Here, false);
        let mut all = vec![];
        for _ in 0..60 * 60 {
            let shot = film.go_on(i, p, &land, p.hour, size, dt);
            c.lead(&land, shot, dt);
            let (s, height) = c.step(&land, dt);
            all.push(([s.at[0].into(), s.at[1].into(), height], s.up));
        }
        let leap = |w: &[([f64; 3], f32)]| {
            let d = [0, 1, 2].map(|k| w[0].0[k] - 2. * w[1].0[k] + w[2].0[k]);
            d[0].hypot(d[1]).hypot(d[2]) / f64::from(w[1].1)
        };
        // it sets off within the first seconds
        let worst = all[120..].windows(3).map(leap).fold(0., f64::max);
        println!("{worst}");
        assert!((1e-9..2e-4).contains(&worst), "it leaps by {worst} of its height");
    }
}

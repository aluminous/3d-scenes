//! A ride down a slide. It begins in one level and ends in the next, and the way between them is made up while one is on it: as long
//! as it takes until there is light where it ends. Meanwhile nothing is to be seen but the inside of the tube (`ride.wgsl`).

use crate::chance::Chance;
use crate::finish::*;
use crate::math::*;
use crate::site::{Slide, BORE};
use crate::track::{sides, Step, Track};

/// `Ring` in `ride.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
struct Ring {
    at: [f32; 4],
    right: [f32; 4],
    up: [f32; 4],
}
/// So many rings the tube is drawn with, and so many of these are behind whoever slides.
pub const RINGS: usize = 104;
const BEHIND: i32 = 34;
/// Its sides, and the corners of all triangles between those rings.
pub const SIDES: u32 = 48;
pub const CORNERS: u32 = (RINGS as u32 - 1) * SIDES * 6;
/// `Tube` in `ride.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Tube {
    rings: [Ring; RINGS],
    parts: [[f32; 4]; 4],
    first: [f32; 4],
    last: [f32; 4],
    more: [f32; 4],
}

/// A piece of the tube that looks the same all along.
#[derive(Clone, Copy, Debug)]
struct Part {
    from: f64,
    colour: u8,
    /// What of it lets light in, see `through` in `ride.wgsl`.
    lets: u8,
    /// How much light is outside. Less than 0: now more and now less, in a way that depends on this number.
    day: f64,
}

/// Who looks out of it, and how far their head is tipped over to the left.
#[derive(Clone, Copy, Debug)]
pub struct Seat {
    pub at: V3,
    pub turn: f64,
    pub up: f64,
    pub roll: f64,
}

pub struct Ride {
    way: Track,
    /// Which tile of the whole way is the first one that is still known.
    first: f64,
    chance: Chance,
    parts: Vec<Part>,
    /// Where they are along the whole way, and how fast: in tiles, and tiles a second.
    s: f64,
    speed: f64,
    /// How far they have been swung up the side, to the right, and how fast that changes.
    swing: f64,
    swinging: f64,
    /// Where they climbed in from, and how far they have got with that, from 0 to 1.
    from: Seat,
    climbed: f64,
    /// How far the water has run.
    water: f64,
    /// The light where it begins, and where it ends, if that is known yet, and where that is.
    light: V3,
    end: Option<(f64, V3)>,
    /// How far a hand looks aside from where the slide goes, and for how long it has not.
    aside: [f64; 2],
    still: f64,
}

/// How fast one falls, for every second.
const FALL: f64 = 65.;
/// How much the water in it brakes. On its usual slope one gets as fast as 35 tiles a second.
const BRAKE: f64 = 0.0105;
/// How far the eyes are below the middle of the tube.
const SEAT: f64 = 1.2;
/// So much of the way is always known ahead.
const AHEAD: f64 = 100.;
/// From so far inside one does not see the mouth any more, and from so far before its end one sees that.
const HIDDEN: f64 = 64.;
const SEEN: f64 = 100.;
/// How fast one comes out, and how much one slows down for that, every second. So one lands in the water and not behind it.
const OUT: f64 = 24.;
const SLOWS: f64 = 11.;
/// The tube is made of parts this long.
const JOINT: f64 = 16.;
/// How far inside one is after climbing in, and how many seconds that takes.
const IN: f64 = 4.;
const CLIMB: f64 = 1.25;

impl Ride {
    /// Somebody who climbs into a slide that begins here. `light`: how much there is in that room.
    pub fn new(slide: &Slide, from: Seat, light: V3, luck: u64) -> Self {
        let mut chance = Chance::at(luck, &[61]);
        let lets = chance.whole(0, 4) as u8;
        let mut way = slide.way.clone();
        way.on(16, 0., -0.3);
        let day = bright(light);
        let mut ride = Self {
            parts: vec![Part { from: 0., colour: slide.colour, lets, day }],
            chance,
            way,
            first: 0.,
            s: 0.,
            speed: 0.,
            swing: 0.,
            swinging: 0.,
            from,
            climbed: 0.,
            water: 0.,
            light,
            end: None,
            aside: [0.; 2],
            still: 0.,
        };
        ride.grow();
        ride
    }

    /// Somebody who is on the way already, and does not know from where.
    pub fn midway(at: V3, turn: f64, luck: u64) -> Self {
        let mut way = Track::new(at, turn, -0.2);
        way.on(30, 0., -0.2);
        let slide = Slide { way, colour: YELLOW, leaves: true };
        let mut ride = Self::new(&slide, Seat { at, turn, up: 0., roll: 0. }, [0.; 3], luck);
        (ride.climbed, ride.speed) = (1., 30.);
        ride.s = HIDDEN + 6.;
        ride.parts[0] = Part { from: 0., day: -ride.chance.between(1., 90.), ..ride.parts[0] };
        ride.grow();
        ride
    }

    /// The end of what is known of the way.
    fn known(&self) -> f64 {
        self.first + self.way.long()
    }
    fn at(&self, s: f64) -> Step {
        self.way.at(s - self.first)
    }

    /// Lets time pass. Returns whether they have come out at its end.
    pub fn step(&mut self, dt: f64) -> bool {
        self.water += dt * 22.;
        self.still += dt;
        let back = if self.still > 1.2 { (-dt * 1.6).exp() } else { 1. };
        self.aside = self.aside.map(|v| v * back);
        if self.climbed < 1. {
            self.climbed = (self.climbed + dt / CLIMB).min(1.);
            self.s = IN * self.climbed;
            self.speed = 9.;
            return false;
        }
        let parts = (dt / 0.01).ceil().clamp(1., 40.);
        let dt = dt / parts;
        for _ in 0..parts as i32 {
            let here = self.at(self.s);
            let next = self.at(self.s + 1.);
            let bend = turn_between(turns(here.way)[0], turns(next.way)[0]);
            self.speed += (-here.way[1] * FALL - BRAKE * self.speed * self.speed) * dt;
            let most = self.end.map_or(1e3, |(end, _)| (OUT * OUT + 2. * SLOWS * (end - self.s).max(0.)).sqrt());
            self.speed = self.speed.clamp(8., most);
            self.s += self.speed * dt;
            // like a ball in a pipe: bends push it up on their outer side
            let (sin, cos) = self.swing.sin_cos();
            let push = -self.speed * self.speed * bend;
            self.swinging += ((push * cos - FALL * sin) / 3.4 - 2.6 * self.swinging) * dt;
            self.swing += self.swinging * dt;
        }
        self.grow();
        self.end.is_some_and(|(s, _)| self.s >= s)
    }

    /// Makes up more of the way, and forgets what is far behind.
    fn grow(&mut self) {
        while self.end.is_none() && self.known() < self.s + AHEAD {
            let c = &mut self.chance;
            let side = if c.yes(0.5) { 1. } else { -1. };
            let slope = -c.between(0.14, 0.26);
            let (long, by, up) = match c.whole(0, 5) {
                0 => (c.whole(18, 30), 0., -c.between(0.45, 0.75)),
                1 => (c.whole(12, 24), side * c.between(0., 0.3), slope),
                _ => {
                    let by = side * c.between(0.8, 3.2);
                    ((by.abs() * c.between(20., 30.)) as i32, by, slope)
                }
            };
            self.way.on(long, by, up);
        }
        while self.parts[self.parts.len() - 1].from < self.s + AHEAD && self.end.is_none() {
            let last = self.parts[self.parts.len() - 1];
            let c = &mut self.chance;
            let colour = c.pick(&[YELLOW, CORAL, SKY_BLUE, AQUA, WHITE, BOTTLE, COBALT, ROSE]);
            let lets = (last.lets + c.whole(1, 4) as u8) % 5;
            let from = last.from + JOINT * f64::from(c.whole(5, 9));
            self.parts.push(Part { from, colour, lets, day: -c.between(1., 90.) });
        }
        let old = (self.s - self.first - 60.).floor();
        if old > 40. {
            self.way.steps.drain(..old as usize);
            self.first += old;
        }
    }

    /// Whether there is nothing to be seen but the tube.
    pub fn hidden(&self) -> bool {
        self.s > HIDDEN && self.end.is_none_or(|(end, _)| self.s < end - SEEN)
    }
    /// Where it comes out, x and z, as far as that is known yet.
    pub fn out(&self) -> [f64; 2] {
        let at = self.way.end().at;
        [at[0], at[2]]
    }
    /// Whether its end is known yet.
    pub fn ends(&self) -> bool {
        self.end.is_some()
    }
    /// Leads the way to where another slide comes out. From now on all is counted from the corner of that level.
    pub fn join(&mut self, slide: &Slide, light: V3) {
        let begin = slide.way.steps[0];
        let [turn, up] = turns(begin.way);
        self.way.on(14, 0., up);
        let own = self.way.end();
        let by = turn - turns(own.way)[0];
        let (sin, cos) = by.sin_cos();
        let turned = |v: V3| [cos * v[0] - sin * v[2], v[1], sin * v[0] + cos * v[2]];
        self.way = self.way.moved(|p| add(turned(sub(p, own.at)), begin.at), turned);
        self.way.steps.pop();
        let from = self.known() + 1.;
        self.way.steps.extend(&slide.way.steps);
        self.end = Some((self.known(), light));
        // the last part looks from inside as it does from outside
        let joint = (from / JOINT).ceil() * JOINT;
        self.parts.retain(|p| p.from < joint - 2. * JOINT);
        self.parts.push(Part { from: joint, colour: slide.colour, lets: 0, day: bright(light) });
    }

    /// A hand looks around, so far to the right and up.
    pub fn look(&mut self, by: [f64; 2]) {
        if by != [0.; 2] {
            self.still = 0.;
        }
        self.aside = [clamp(self.aside[0] + by[0], -3.4, 3.4), clamp(self.aside[1] + by[1], -1.2, 1.2)];
    }

    /// Where they sit, and which way they look.
    pub fn seat(&self) -> Seat {
        let here = self.at(self.s);
        let [right, up] = sides(here.way);
        let (sin, cos) = self.swing.sin_cos();
        let at = add(here.at, add(mul(right, sin * SEAT), mul(up, -cos * SEAT)));
        // into the next bend
        let to = self.at(self.s + 7. + 0.16 * self.speed).at;
        let [turn, up] = turns(sub(to, here.at));
        let shake = [(self.s * 0.41).sin() * 0.012, (self.s * 0.29).sin() * 0.010];
        let seat = Seat {
            at,
            turn: turn + self.aside[0] + shake[0],
            up: clamp(up + 0.03 + self.aside[1] + shake[1], -1.45, 1.45),
            roll: self.swing * 0.7 * self.aside[0].cos(),
        };
        if self.climbed >= 1. {
            return seat;
        }
        // on the way in: first down in front of it, then on
        let (from, x) = (self.from, self.climbed);
        let t = mix(x, x * x, 0.55);
        let before = add(self.at(-3.5).at, [0., 1.6, 0.]);
        let at = lerp(lerp(from.at, before, t), lerp(before, self.at(IN).at, t), t);
        let at = add(at, mul([0., -SEAT, 0.], t * t));
        let look = sstep(0., 0.75, x);
        Seat {
            at,
            turn: from.turn + turn_between(from.turn, seat.turn) * look,
            up: mix(from.up, seat.up, look),
            roll: seat.roll * look,
        }
    }
    /// Whatever is nearer than this belongs to rooms that the tube only passes by: of the maze one sees no more than what lies beyond
    /// one of its ends. None if they look at neither of them. `ahead`: where the eyes look.
    pub fn nearest(&self, ahead: V3) -> Option<f64> {
        if self.climbed < 1. {
            return None;
        }
        let eye = self.seat().at;
        let ends = [(self.first == 0.).then_some(0.), self.end.map(|e| e.0)];
        let near = ends.into_iter().flatten().filter_map(|s| {
            let end = self.at(s);
            let along = dot(ahead, end.way);
            // the nearest point of its rim
            let near = dot(sub(end.at, eye), ahead) - BORE * (1. - along * along).max(0.).sqrt() - 0.5;
            (near > 0.5 && dot(sub(end.at, eye), end.way) * along > 0.).then_some(near)
        });
        near.reduce(f64::min)
    }
    /// How fast they are, along x, y and z.
    pub fn speed(&self) -> V3 {
        mul(self.at(self.s).way, self.speed)
    }

    /// What `ride.wgsl` has to know. `base`: where it begins to count tiles. None as long as they are still in front of it.
    pub fn tube(&self, base: [f64; 2]) -> Option<Tube> {
        let mouth = self.at(0.);
        let within = dot(sub(self.seat().at, mouth.at), mouth.way);
        if self.climbed < 1. && within < 0.2 {
            return None;
        }
        let four = |[x, y, z]: V3, w: f64| [x, y, z, w].map(|v| v as f32);
        let end = self.end.map_or(self.known(), |e| e.0);
        let mut rings = [Ring::default(); RINGS];
        for (i, ring) in (-BEHIND..).zip(&mut rings) {
            let off = f64::from(i);
            let s = clamp(self.s + 0.6 * off + 0.02 * off * off.abs(), self.first.max(0.), end);
            let here = self.at(s);
            let [right, up] = sides(here.way);
            let at = [here.at[0] - base[0], here.at[1], here.at[2] - base[1]];
            // what runs down there swings as they do, only sooner
            let bend = turn_between(turns(self.at(s - 1.).way)[0], turns(self.at(s + 1.).way)[0]) / 2.;
            let swung = (-self.speed * self.speed * bend / FALL).atan() * 0.8;
            *ring = Ring { at: four(at, s), right: four(right, swung), up: four(up, 0.) };
        }
        // the parts that may be in sight
        let begun = self.parts.iter().filter(|p| p.from < self.s - 45.).count().saturating_sub(1);
        let mut parts = [[1e9f32, 0., 0., 0.]; 4];
        for (to, p) in parts.iter_mut().zip(&self.parts[begun..]) {
            *to = [p.from, f64::from(p.colour), f64::from(p.lets), p.day].map(|v| v as f32);
        }
        let first = if self.first == 0. { four(self.light, 0.) } else { four([0.; 3], -1e6) };
        let last = self.end.map_or([0., 0., 0., 1e6], |(s, light)| four(light, s));
        let fade = if self.climbed < 1. { sstep(0.2, 3.2, within) } else { 1. };
        Some(Tube { rings, parts, first, last, more: [fade, self.water, BORE - 0.1, 0.].map(|v| v as f32) })
    }
}

fn bright(light: V3) -> f64 {
    dot(light, [0.27, 0.62, 0.11])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shaders::{self, tests::same};

    #[test]
    fn shaders_know_the_same_fields() {
        same!(Ring, "Ring" in shaders::ride(), at right up);
        same!(Tube, "Tube" in shaders::ride(), rings parts first last more);
    }

    fn slide(at: V3, leaves: bool) -> Slide {
        let mut way = Track::new(at, 0.5, 0.);
        way.on(4, 0., 0.).on(40, if leaves { 0. } else { 2. }, -0.5);
        Slide { way, colour: YELLOW, leaves }
    }

    #[test]
    fn it_leads_from_one_slide_to_the_other() {
        let from = Seat { at: [0., 12., 9.], turn: 0., up: 0., roll: 0. };
        let (a, b) = (slide([1., 6., 3.], true), slide([500., 40., -900.], false));
        let mut ride = Ride::new(&a, from, [1.; 3], 5);
        assert_eq!(ride.seat().at, from.at);
        let (mut was, dt) = (ride.seat(), 1. / 60.);
        let mut time = 0.;
        loop {
            if time > 6. && !ride.ends() {
                assert!(ride.hidden());
                ride.join(&b, [0.5; 3]);
                // all is somewhere else now, but looks the same
                let now = ride.seat();
                assert!((now.up - was.up).abs() < 1e-6 && (now.roll - was.roll).abs() < 1e-6);
                was = now;
            }
            if ride.step(dt) {
                break;
            }
            let now = ride.seat();
            let gone = len(sub(now.at, was.at));
            assert!(gone < 50. * dt, "{gone} after {time} s");
            assert!(
                turn_between(was.turn, now.turn).abs() < 4. * dt && (now.roll - was.roll).abs() < 8. * dt,
                "{time}"
            );
            // never outside of the tube
            let axis = ride.at(ride.s).at;
            assert!(ride.climbed < 1. || len(sub(now.at, axis)) < 1.3);
            was = now;
            time += dt;
            assert!(time < 20.);
        }
        // it ends where the other one does
        let end = b.way.end();
        assert!(len(sub(ride.at(ride.s).at, end.at)) < 1.);
        assert!(dot(norm(ride.speed()), end.way) > 0.999);
        assert!(!ride.hidden());
        assert!(time > 9., "{time}");
    }

    #[test]
    fn it_goes_on_until_its_end_is_known() {
        let from = Seat { at: [0., 12., 9.], turn: 0., up: 0., roll: 0. };
        let mut ride = Ride::new(&slide([1., 6., 3.], true), from, [1.; 3], 9);
        for i in 0..6000 {
            assert!(!ride.step(1. / 30.));
            let tube = ride.tube([0.; 2]);
            assert!(tube.is_some() || i < 60);
            if let Some(tube) = tube {
                assert!(tube.rings.windows(2).all(|r| r[0].at[3] <= r[1].at[3]));
                assert!(f64::from(tube.parts[0][0]) <= (ride.s - 40.).max(0.));
            }
        }
        assert!(ride.way.steps.len() < 400, "{}", ride.way.steps.len());
        // it neither stops nor gets faster and faster
        assert!((12. ..60.).contains(&ride.speed), "{}", ride.speed);
    }
}

//! How the camera moves by itself at each place. Close to the ground it goes on a round trip without a cut or a stop, along a
//! crest or round a rock, and follows the ground. Wide shots are taken from an airplane: straight on, at one height above
//! the sea, as fast as looks calm from there, and then comes a cut to the next one.

use crate::land::Land;
use crate::lens::{fit, Stand};
use crate::places::{Place, PLACES};
use crate::relief::Tops;
use crate::track::cruise;

/// A point on a round trip, as seen from the viewpoint: how far ahead and to the right it lies, in meters, how many times higher
/// the eye is there, and how far the view turns to the right and up, in degrees.
type Point = [f32; 5];

/// A way straight on. Places are given as seen from the viewpoint: so many meters ahead, and to the right.
#[derive(Debug)]
struct Line {
    /// Where it is in the middle of the shot.
    by: [f32; 2],
    /// Where it goes, in degrees to the right of the view from the viewpoint.
    goes: f32,
    look: Look,
    /// How far up one looks, in a tall picture.
    pitch: f32,
    /// How high it goes above the highest ground on the way.
    over: f32,
    /// In seconds.
    long: f32,
}

#[derive(Debug)]
enum Look {
    /// So many degrees to the right of the view from the viewpoint, all the time.
    Aside(f32),
    /// Toward this place, which stays in the middle.
    To([f32; 2]),
}

/// The way through a place.
#[derive(Debug)]
enum Way {
    Round {
        points: &'static [Point],
        /// What the camera keeps in view lies so far ahead of the viewpoint, in meters.
        toward: f32,
        /// Seconds from one point to the next.
        leg: f32,
    },
    /// One shot after the other.
    Lines(&'static [Line]),
}

/// In the order of `PLACES`.
static WAYS: [Way; PLACES.len()] = [
    Way::Lines(&[
        // past the great dune, which stays in the middle
        Line { by: [-170., 40.], goes: 90., look: Look::To([390., 0.]), pitch: -5., over: 34., long: 40. },
        // and toward it, over whatever lies before it
        Line { by: [-260., 70.], goes: 0., look: Look::Aside(0.), pitch: -7., over: 26., long: 36. },
        Line { by: [-230., 420.], goes: -4., look: Look::To([390., 40.]), pitch: -7., over: 60., long: 36. },
    ]),
    Way::Lines(&[
        // toward the sun, over the crest and the valley behind it
        Line { by: [510., -20.], goes: 0., look: Look::Aside(0.), pitch: -9., over: 24., long: 40. },
        Line { by: [60., 0.], goes: 90., look: Look::Aside(0.), pitch: -11., over: 36., long: 36. },
        // down on the crests and their shadows
        Line { by: [520., 60.], goes: 30., look: Look::Aside(12.), pitch: -30., over: 170., long: 34. },
    ]),
    Way::Lines(&[
        // close along the crest
        Line { by: [10., 3.], goes: 0., look: Look::Aside(0.), pitch: -8., over: 4., long: 32. },
        Line { by: [10., 34.], goes: 0., look: Look::Aside(-32.), pitch: -10., over: 9., long: 34. },
    ]),
    Way::Lines(&[
        Line { by: [130., -40.], goes: 0., look: Look::Aside(0.), pitch: -15., over: 46., long: 40. },
        Line { by: [60., 0.], goes: 90., look: Look::Aside(14.), pitch: -18., over: 38., long: 38. },
        // straight down on the crescents, or nearly
        Line { by: [260., 20.], goes: 38., look: Look::Aside(38.), pitch: -46., over: 210., long: 34. },
    ]),
    Way::Round {
        points: &[[0., 0., 1., 0., 0.], [9., 0.5, 1.3, 4., 0.], [18., 0., 2.6, 0., -2.], [8., -2., 1.7, -6., 0.]],
        toward: 300.,
        leg: 14.,
    },
    // low over the ripples
    Way::Round {
        points: &[[0., 0., 1., 0., 0.], [1.6, 0.5, 0.6, 0., 2.], [3.4, 0., 1.8, 0., -3.], [1.6, -0.9, 1.2, -4., 0.]],
        toward: 40.,
        leg: 13.,
    },
    Way::Round {
        points: &[[0., 0., 1., 0., 0.], [3., 5., 1.2, 0., 0.], [8., 1., 1.8, 0., 0.], [3., -5., 1.1, 0., 0.]],
        toward: 34.,
        leg: 14.,
    },
    // the width of a hand
    Way::Round {
        points: &[
            [0., 0., 1., 0., 0.],
            [0.012, 0.024, 1.2, 0., 0.],
            [0.04, 0.008, 1.9, 0., -2.],
            [0.016, -0.024, 1.3, 0., 0.],
        ],
        toward: 0.12,
        leg: 12.,
    },
    // to and fro before the wall
    Way::Round {
        points: &[[0., 0., 1., 0., 0.], [1.2, 2.2, 1.25, 0., 0.], [3.2, 0.4, 1.7, 0., 0.], [1.4, -2., 1.3, 0., 0.]],
        toward: 20.,
        leg: 13.,
    },
    // here it goes on by itself (`flights.rs`)
    Way::Round { points: &[[0., 0., 1., 0., 0.]], toward: 400., leg: 24. },
    // a few steps on the rock
    Way::Round {
        points: &[[0., 0., 1., 0., 0.], [1.2, -0.8, 1.05, 3., 0.], [2., 0.4, 1.15, 0., 0.], [0.6, 1., 1.05, -3., 0.]],
        toward: 60.,
        leg: 14.,
    },
];

/// A line over the ground that is there.
#[derive(Clone, Copy, Debug)]
struct Flown {
    /// Where it begins, and how it goes on: meters from the viewpoint, and meters a second.
    from: [f32; 2],
    by: [f32; 2],
    height: f32,
}

/// From meters ahead and to the right of somebody who looks there to meters east and north.
fn turned([ahead, right]: [f32; 2], to: f32) -> [f32; 2] {
    let (s, c) = to.to_radians().sin_cos();
    [ahead * c + right * s, ahead * s - right * c]
}

impl Line {
    fn over(&self, p: &Place, land: &Land) -> Flown {
        /// So many points of the ground are looked at along the way, and so many meters to both sides of it.
        const POINTS: usize = 160;
        const SIDE: f32 = 6.;
        let (by, way) = (turned(self.by, p.to), turned([1., 0.], p.to - self.goes));
        // rocks near the place are known exactly, and the others roughly
        let rocks = Tops::new(land);
        let mut fast = 20.;
        let mut height = 0.;
        // how fast it goes depends on how high it is, and that on how far it comes
        for _ in 0..4 {
            let (mut high, mut sum) = (f32::MIN, 0.);
            for i in 0..POINTS {
                let far = (i as f32 / (POINTS - 1) as f32 - 0.5) * self.long * fast;
                let at = |aside: f32| {
                    let q = [by[0] + way[0] * far - way[1] * aside, by[1] + way[1] * far + way[0] * aside];
                    let q = [p.at[0] + q[0], p.at[1] + q[1]];
                    land.floor(q[0], q[1]).max(land.height(q[0], q[1]) + rocks.at(q))
                };
                let here = at(0.);
                sum += here / POINTS as f32;
                high = high.max(here).max(at(SIDE)).max(at(-SIDE));
            }
            height = high + self.over;
            fast = cruise(height - sum, self.over);
        }
        let from = [0, 1].map(|k| by[k] - way[k] * fast * self.long / 2.);
        Flown { from, by: way.map(|v| v * fast), height }
    }

    /// Where we are after so many seconds.
    fn stand(&self, f: &Flown, p: &Place, land: &Land, time: f32, size: [f32; 2]) -> Stand {
        let at = [0, 1].map(|k| f.from[k] + f.by[k] * time);
        let to = match self.look {
            Look::Aside(right) => p.to - right,
            Look::To(there) => {
                let there = turned(there, p.to);
                let to = (there[1] - at[1]).atan2(there[0] - at[0]).to_degrees();
                p.to + (to - p.to + 180.).rem_euclid(360.) - 180.
            }
        };
        let up = f.height - land.floor(p.at[0] + at[0], p.at[1] + at[1]);
        Stand { at, up, to, pitch: fit(self.pitch, size) }
    }
}

/// Where somebody is on a round trip after so many seconds, on a smooth curve through all points.
fn round(points: &[Point], toward: f32, leg: f32, p: &Place, time: f32, size: [f32; 2]) -> Stand {
    let n = points.len();
    let t = (time / leg).rem_euclid(n as f32);
    let (i, t) = (t as usize, t.fract());
    let w = [
        ((-0.5 * t + 1.) * t - 0.5) * t,
        (1.5 * t - 2.5) * t * t + 1.,
        ((-1.5 * t + 2.) * t + 0.5) * t,
        (0.5 * t - 0.5) * t * t,
    ];
    let [ahead, right, high, turn, pitch]: Point =
        std::array::from_fn(|k| (0..4).map(|j| w[j] * points[(i + n - 1 + j) % n][k]).sum());
    let first = p.high(size);
    // over the grains it goes as far as it is high
    let much = if p.grains { first / p.up } else { 1. };
    let ([ahead, right], toward) = ([ahead * much, right * much], toward * much);
    let up = first * high.max(0.3);
    // whatever moves us, what we look at stays in the middle
    let round = right.atan2(toward - ahead).to_degrees();
    let down = ((up - first) / toward).atan().to_degrees();
    Stand { at: turned([ahead, right], p.to), up, to: p.to + round - turn, pitch: fit(p.pitch - down + pitch, size) }
}

/// How the camera moves by itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ride {
    #[default]
    Not,
    /// Through the place where we are, for ever.
    Here,
    /// Through one place after the other.
    Tour,
}

/// What the camera has to do now.
#[derive(Clone, Copy, Debug)]
pub enum Shot {
    /// Come here softly, as high above the ground as it says.
    To(Stand),
    /// Be here, with the eye at this height. `cut`: this is the first picture of a shot.
    At { stand: Stand, height: f64, cut: bool },
    /// Stay: it gets dark, and then the first shot comes.
    Stay,
    /// This place has been seen. `enter` has to follow at the next one.
    Over,
}

/// So long a tour stays at a place, in legs of its round trip.
const STAY: f32 = 2.;
/// So many seconds it takes to go dark and to get light again, and to go dark when somebody asks for a film.
const FADE: f32 = 1.1;
const LEAVE: f32 = 0.5;

/// The film that runs.
#[derive(Default)]
pub struct Film {
    pub ride: Ride,
    /// Since this shot began. Below 0: until it does.
    time: f32,
    /// It comes out of the dark.
    dark: bool,
    /// How many shots of each place there were: next time it is seen from somewhere else.
    seen: [usize; PLACES.len()],
    /// The one that runs.
    line: Option<(&'static Line, Flown)>,
    light: f32,
}

impl Film {
    /// Begins at the place where we are. `leave`: somebody sees it already, and should not be taken elsewhere all at once.
    pub fn start(&mut self, ride: Ride, leave: bool) {
        (self.ride, self.line) = (ride, None);
        (self.time, self.dark) = if leave { (-LEAVE, true) } else { (0., false) };
        self.light = 1.;
    }

    /// We are at another place, whose way begins now.
    pub fn enter(&mut self) {
        self.start(self.ride, false);
        self.dark = self.ride == Ride::Tour;
    }

    /// Lets time pass at this place, `p`. `size`: of the picture.
    pub fn go_on(&mut self, place: usize, p: &Place, land: &Land, size: [f32; 2], dt: f32) -> Shot {
        let place = place.min(WAYS.len() - 1);
        let tour = self.ride == Ride::Tour;
        self.time += dt;
        let (shot, long) = match &WAYS[place] {
            Way::Round { points, toward, leg } => {
                if self.time < 0. {
                    // we go there from where we are
                    (self.time, self.dark) = (0., false);
                }
                let long = if tour { leg * STAY } else { f32::MAX };
                (Shot::To(round(points, *toward, *leg, p, self.time, size)), long)
            }
            Way::Lines(lines) => {
                if self.time < 0. {
                    self.light = smooth(-self.time / LEAVE);
                    return Shot::Stay;
                }
                if self.line.is_some_and(|l| self.time >= l.0.long) {
                    if tour {
                        self.light = 0.;
                        return Shot::Over;
                    }
                    (self.time, self.dark, self.line) = (0., true, None);
                }
                let cut = self.line.is_none();
                let (line, flown) = self.line.get_or_insert_with(|| {
                    let line = &lines[self.seen[place] % lines.len()];
                    self.seen[place] += 1;
                    (line, line.over(p, land))
                });
                let stand = line.stand(flown, p, land, self.time, size);
                (Shot::At { stand, height: flown.height.into(), cut }, line.long)
            }
        };
        if self.time >= long {
            self.light = 0.;
            return Shot::Over;
        }
        let comes = if self.dark { self.time / FADE } else { 1. };
        self.light = smooth(comes.min((long - self.time) / FADE));
        shot
    }

    /// How much light to show.
    pub fn light(&self) -> f32 {
        if self.ride == Ride::Not {
            1.
        } else {
            self.light
        }
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::load;

    const SIZE: [f32; 2] = [400., 860.];

    /// Each round trip begins at the viewpoint, and goes on without a jolt for ever.
    #[test]
    fn round_trips_are_smooth() {
        for (way, p) in WAYS.iter().zip(&PLACES) {
            let Way::Round { points, toward, leg } = way else { continue };
            let stand = |time: f32| round(points, *toward, *leg, p, time, SIZE);
            let first = stand(0.);
            assert!(
                first.at == [0.; 2] && (first.up - p.high(SIZE)).abs() < 1e-4 && first.to == p.to,
                "{}: {first:?}",
                p.name
            );
            let step = 1. / 30.;
            let at = |k: i32| stand(k as f32 * step);
            for k in 0..(points.len() as f32 * leg * 2. / step) as i32 {
                let [a, b, c] = [at(k), at(k + 1), at(k + 2)];
                let jolt = |f: fn(&Stand) -> f32| (f(&a) - 2. * f(&b) + f(&c)).abs() / step / step;
                let speed = (b.at[0] - a.at[0]).hypot(b.at[1] - a.at[1]) / step;
                assert!(speed < 0.25 * toward.sqrt() * toward.sqrt().min(4.), "{}: {speed} m/s", p.name);
                assert!(jolt(|s| s.to) < 6. && jolt(|s| s.pitch) < 6., "{} jolts after {} s", p.name, k as f32 * step);
            }
        }
    }

    /// Wide shots go straight on at one height and one speed, with the ground well below, and there is a cut in the dark between
    /// them. That speed suits the height.
    #[test]
    fn wide_shots_are_flown() {
        for (i, (way, p)) in WAYS.iter().zip(&PLACES).enumerate() {
            let Way::Lines(lines) = way else { continue };
            let land = load(p.land);
            let mut film = Film::default();
            film.start(Ride::Here, false);
            let step = 0.05;
            let mut next = film.go_on(i, p, &land, SIZE, 0.);
            for (k, line) in lines.iter().chain(*lines).enumerate() {
                let mut all: Vec<(Stand, f32)> = vec![];
                assert!(k == 0 || film.light() < 0.05, "{} {k}: {} light", p.name, film.light());
                loop {
                    let Shot::At { stand, height, cut } = next else { panic!("no shot") };
                    if cut && !all.is_empty() {
                        break;
                    }
                    let ground = land.floor(p.at[0] + stand.at[0], p.at[1] + stand.at[1]);
                    let height = height as f32;
                    assert!(height - ground > line.over - 0.5, "{} {k}: {} m up", p.name, height - ground);
                    assert!((height - ground - stand.up).abs() < 0.01);
                    all.push((stand, height));
                    next = film.go_on(i, p, &land, SIZE, step);
                }
                assert!((all.len() as f32 * step - line.long).abs() < 0.2);
                let (first, last) = (all[0], all[all.len() - 1]);
                let far = [0, 1].map(|k| last.0.at[k] - first.0.at[k]);
                let speed = far[0].hypot(far[1]) / (all.len() - 1) as f32 / step;
                let mean = all.iter().map(|s| s.0.up).sum::<f32>() / all.len() as f32;
                println!("{} {k}: {:.0} m high, {mean:.0} m above the ground, {speed:.1} m/s", p.name, first.1);
                assert!((0.07..1.3).contains(&(speed / mean)) && speed < 50., "{speed} m/s, {mean} m up");
                for (j, (s, height)) in all.iter().enumerate() {
                    let t = j as f32 / (all.len() - 1) as f32;
                    let off = [0, 1].map(|k| first.0.at[k] + far[k] * t - s.at[k]);
                    assert!(*height == first.1 && off[0].hypot(off[1]) < 0.05, "{} {k}: {off:?}", p.name);
                    assert!(s.at[0].hypot(s.at[1]) < 1400.);
                }
                let turns = all.windows(2).map(|w| (w[1].0.to - w[0].0.to).abs() / step).fold(0., f32::max);
                assert!(turns < 9., "{} {k} turns by {turns} degrees a second", p.name);
            }
        }
    }

    /// A tour stays at each place for a while, and goes on from there in the dark.
    #[test]
    fn tours_go_on() {
        let land = load(PLACES[3].land);
        let mut film = Film::default();
        film.start(Ride::Tour, true);
        for place in [3, 6, 3, 9] {
            let (mut time, mut most, mut last) = (0., 0f32, 1f32);
            while !matches!(film.go_on(place, &PLACES[place], &land, SIZE, 0.1), Shot::Over) {
                (time, most, last) = (time + 0.1, most.max(film.light()), film.light());
                assert!(time < 60.);
            }
            assert!(time > 20. && most == 1. && last < 0.1, "{place}: {time} s, {most} to {last}");
            film.enter();
        }
    }
}

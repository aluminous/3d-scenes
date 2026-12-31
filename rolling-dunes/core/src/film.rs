//! How the camera moves by itself at each place. Close to the ground it goes on a round trip without a cut or a stop, along a
//! crest or round a rock, and follows the ground. Wide shots are taken from an airplane: straight on, at one height above
//! the sea, as fast as looks calm from there, and then comes a cut to the next one. That is the one with the best light at this
//! hour (`mood.rs`), turned as far as it has to be for that round what it shows.

use crate::land::Land;
use crate::lens::{fit, Lens, Stand};
use crate::mood::{Lamp, Sight};
use crate::places::{Place, PLACES};
use crate::relief::Tops;
use crate::track::cruise;

/// A point on a round trip, as seen from the viewpoint: how far ahead and to the right it lies, in meters, how many times higher
/// the eye is there, and how far the view turns to the right and up, in degrees.
type Point = [f32; 5];

/// A way straight on. Places are given as seen from the viewpoint: so many meters ahead, and to the right.
#[derive(Clone, Copy, Debug)]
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
    turns: Turns,
}

/// How a shot may be turned, if the light is better there.
#[derive(Clone, Copy, Debug)]
enum Turns {
    /// All the way round this point.
    Round([f32; 2]),
    /// It may go the other way.
    Back,
}

#[derive(Clone, Copy, Debug)]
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

/// What wide shots show: the great dune, the valley behind the first crest, and rows of crescents.
const DUNE: Turns = Turns::Round([390., 0.]);
const ERG: Turns = Turns::Round([400., 0.]);
const ROWS: Turns = Turns::Round([200., 0.]);

/// In the order of `PLACES`.
static WAYS: [Way; PLACES.len()] = [
    Way::Lines(&[
        // past the great dune, which stays in the middle
        Line { by: [-170., 40.], goes: 90., look: Look::To([390., 0.]), pitch: -5., over: 34., long: 40., turns: DUNE },
        // and toward it, over whatever lies before it
        Line { by: [-260., 70.], goes: 0., look: Look::Aside(0.), pitch: -7., over: 26., long: 36., turns: DUNE },
        Line {
            by: [-230., 420.],
            goes: -4.,
            look: Look::To([390., 40.]),
            pitch: -7.,
            over: 60.,
            long: 36.,
            turns: DUNE,
        },
    ]),
    Way::Lines(&[
        // toward the sun, over the crest and the valley behind it
        Line { by: [510., -20.], goes: 0., look: Look::Aside(0.), pitch: -9., over: 24., long: 40., turns: ERG },
        Line { by: [60., 0.], goes: 90., look: Look::Aside(0.), pitch: -11., over: 36., long: 36., turns: ERG },
        // down on the crests and their shadows
        Line { by: [520., 60.], goes: 30., look: Look::Aside(12.), pitch: -30., over: 170., long: 34., turns: ERG },
    ]),
    Way::Lines(&[
        // close along the crest
        Line { by: [10., 3.], goes: 0., look: Look::Aside(0.), pitch: -8., over: 4., long: 32., turns: Turns::Back },
        Line {
            by: [10., 34.],
            goes: 0.,
            look: Look::Aside(-32.),
            pitch: -10.,
            over: 9.,
            long: 34.,
            turns: Turns::Back,
        },
    ]),
    Way::Lines(&[
        Line { by: [130., -40.], goes: 0., look: Look::Aside(0.), pitch: -15., over: 46., long: 40., turns: ROWS },
        Line { by: [60., 0.], goes: 90., look: Look::Aside(14.), pitch: -18., over: 38., long: 38., turns: ROWS },
        // straight down on the crescents, or nearly
        Line { by: [260., 20.], goes: 38., look: Look::Aside(38.), pitch: -46., over: 210., long: 34., turns: ROWS },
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
pub(crate) fn turned([ahead, right]: [f32; 2], to: f32) -> [f32; 2] {
    let (s, c) = to.to_radians().sin_cos();
    [ahead * c + right * s, ahead * s - right * c]
}

impl Line {
    /// All ways it may go, the one from here first: so many degrees to the left.
    fn ways(&self) -> &'static [f32] {
        match self.turns {
            Turns::Round(_) => &[0., 30., -30., 60., -60., 95., -95., 135., -135., 180.],
            Turns::Back => &[0., 180.],
        }
    }

    fn turned(&self, left: f32) -> Self {
        let about = if let Turns::Round(about) = self.turns { about } else { self.by };
        // that is ahead and to the right
        let (s, c) = left.to_radians().sin_cos();
        let round = |p: [f32; 2]| {
            let [x, y] = [0, 1].map(|k| p[k] - about[k]);
            [about[0] + x * c + y * s, about[1] + y * c - x * s]
        };
        let look = match self.look {
            Look::Aside(right) => Look::Aside(right - left),
            Look::To(there) => Look::To(round(there)),
        };
        Self { by: round(self.by), goes: self.goes - left, look, ..*self }
    }

    /// How good the pictures are that it gives in this light, from 0 to 1. Less than 0: there is a slope before the eye, or one
    /// does not see what one should. `ground`: `Land::relief`; `wind`: which way it blows.
    fn worth(
        &self,
        p: &Place,
        ground: &impl Fn([f32; 2]) -> [f32; 2],
        wind: [f32; 2],
        lamp: &Lamp,
        size: [f32; 2],
    ) -> f32 {
        let floor = |q: [f32; 2]| ground(q).iter().sum::<f32>();
        // near enough for that
        let flown = self.over(p, 40, &floor);
        let mut sum = 0.;
        for t in [0.15, 0.6] {
            let stand = self.stand(&flown, p, &floor, t * self.long, size);
            let at = [0, 1].map(|k| p.at[k] + stand.at[k]);
            let rises = |to: f32, far: f32| {
                let (s, c) = to.to_radians().sin_cos();
                (floor([at[0] + c * far, at[1] + s * far]) - flown.height) / far
            };
            if self.pitch > -25. {
                let most = [-12., 0., 12.]
                    .iter()
                    .flat_map(|by| [25., 50., 100., 180., 300.].map(|far| rises(stand.to + by, far)))
                    .fold(f32::MIN, f32::max);
                sum -= (most + 0.05).max(0.) * 4.;
            }
            if let Look::To(there) = self.look {
                let there = turned(there, p.to);
                let far = (there[0] - stand.at[0]).hypot(there[1] - stand.at[1]);
                let up = rises(stand.to, far).atan().to_degrees() - fit(self.pitch, size);
                sum -= (up.abs() / 8. - 1.).max(0.);
            }
            let lens =
                Lens::new([at[0].into(), at[1].into(), flown.height.into()], stand.to, stand.pitch, p.view, size);
            sum += Sight::new(&lens, ground).mood(lamp, wind, ground).worth();
        }
        sum / 2.
    }

    /// `points`: so many of the ground are looked at along the way. `floor`: how high that is, with its rocks.
    fn over(&self, p: &Place, points: usize, floor: &impl Fn([f32; 2]) -> f32) -> Flown {
        /// So many meters to both sides of it as well.
        const SIDE: f32 = 6.;
        let (by, way) = (turned(self.by, p.to), turned([1., 0.], p.to - self.goes));
        let mut fast = 20.;
        let mut height = 0.;
        // how fast it goes depends on how high it is, and that on how far it comes
        for _ in 0..4 {
            let (mut high, mut sum) = (f32::MIN, 0.);
            for i in 0..points {
                let far = (i as f32 / (points - 1) as f32 - 0.5) * self.long * fast;
                let at = |aside: f32| {
                    let q = [by[0] + way[0] * far - way[1] * aside, by[1] + way[1] * far + way[0] * aside];
                    floor([p.at[0] + q[0], p.at[1] + q[1]])
                };
                let here = at(0.);
                sum += here / points as f32;
                high = high.max(here).max(at(SIDE)).max(at(-SIDE));
            }
            height = high + self.over;
            fast = cruise(height - sum, self.over);
        }
        let from = [0, 1].map(|k| by[k] - way[k] * fast * self.long / 2.);
        Flown { from, by: way.map(|v| v * fast), height }
    }

    /// Where we are after so many seconds.
    fn stand(&self, f: &Flown, p: &Place, floor: &impl Fn([f32; 2]) -> f32, time: f32, size: [f32; 2]) -> Stand {
        let at = [0, 1].map(|k| f.from[k] + f.by[k] * time);
        let to = match self.look {
            Look::Aside(right) => p.to - right,
            Look::To(there) => {
                let there = turned(there, p.to);
                let to = (there[1] - at[1]).atan2(there[0] - at[0]).to_degrees();
                p.to + (to - p.to + 180.).rem_euclid(360.) - 180.
            }
        };
        let up = f.height - floor([p.at[0] + at[0], p.at[1] + at[1]]);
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

/// No place has more shots than that.
const MOST: usize = 3;

/// Whether the film of a place consists of wide shots, which begin anywhere.
pub fn flown(place: usize) -> bool {
    matches!(WAYS.get(place), Some(Way::Lines(_)))
}

/// The film that runs.
#[derive(Default)]
pub struct Film {
    pub ride: Ride,
    /// Since this shot began. Below 0: until it does.
    time: f32,
    /// It comes out of the dark.
    dark: bool,
    /// How many shots there were, and when each one of a place was there for the last time.
    shots: u32,
    seen: [[u32; MOST]; PLACES.len()],
    /// The one that runs.
    line: Option<(Line, Flown)>,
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

    /// The next shot of a place: the one that looks best in this light, and not the one from before if there is another.
    fn next(
        &mut self,
        place: usize,
        lines: &'static [Line],
        p: &Place,
        land: &Land,
        lamp: &Lamp,
        size: [f32; 2],
    ) -> Line {
        /// What a shot is worth more for each that came after it, and what it has to be worth more if it is turned.
        const WAITED: f32 = 0.12;
        const TURN: f32 = 0.04;
        /// Ways lie far apart. A little to one side of the best one the sun may be in the picture that stands right beside it.
        /// So many degrees, and what the shot has to be worth more for each.
        const LITTLE: [f32; 4] = [-5., 5., -10., 10.];
        const DEGREE: f32 = 0.003;
        /// Rocks lower than that hardly show, in meters.
        const LOW: f32 = 3.;
        self.shots += 1;
        let seen = &mut self.seen[place];
        let ground = land.relief(LOW);
        let worth = |line: &Line| line.worth(p, &ground, land.wind, lamp, size);
        let mut best: Option<(f32, usize, Line)> = None;
        for (k, line) in lines.iter().enumerate() {
            let waited = (self.shots - seen[k]).min(lines.len() as u32 + 1);
            if waited == 1 && lines.len() > 1 && seen[k] > 0 {
                continue;
            }
            for left in line.ways() {
                let line = line.turned(*left);
                let good = worth(&line) + WAITED * waited as f32 - TURN * f32::from(*left != 0.);
                if best.is_none_or(|b| good > b.0) {
                    best = Some((good, k, line));
                }
            }
        }
        let (_, k, from) = best.expect("a shot");
        seen[k] = self.shots;
        let mut line = from;
        if matches!(from.turns, Turns::Round(_)) {
            let mut least = worth(&from);
            for left in LITTLE {
                let other = from.turned(left);
                let good = worth(&other) - DEGREE * left.abs();
                if good > least {
                    (line, least) = (other, good);
                }
            }
        }
        line
    }

    /// Lets time pass at this place, `p`. `hour`: of the day; `size`: of the picture.
    pub fn go_on(&mut self, place: usize, p: &Place, land: &Land, hour: f32, size: [f32; 2], dt: f32) -> Shot {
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
                // wherever somebody stood who looked at the place before
                let known = p.as_known();
                let cut = self.line.is_none();
                let (line, flown) = match self.line {
                    Some(line) => line,
                    None => {
                        let line = self.next(place, lines, &known, land, &Lamp::new(hour, p.noon), size);
                        // rocks near the place are known exactly, and the others roughly
                        let rocks = Tops::new(land);
                        let top = |q: [f32; 2]| land.floor(q[0], q[1]).max(land.height(q[0], q[1]) + rocks.at(q));
                        (line, line.over(&known, 160, &top))
                    }
                };
                self.line = Some((line, flown));
                let mut stand = line.stand(&flown, &known, &|q| land.floor(q[0], q[1]), self.time, size);
                stand.at = [0, 1].map(|k| stand.at[k] + known.at[k] - p.at[k]);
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
            let mut next = film.go_on(i, p, &land, p.hour, SIZE, 0.);
            for k in 0..2 * lines.len() {
                let line = film.line.expect("a shot").0;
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
                    next = film.go_on(i, p, &land, p.hour, SIZE, step);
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

    /// The next shot is the one with the best light, and never the one from before. In the evening they are as they were made,
    /// or nearly, and in the morning most of them turn round.
    #[test]
    fn shots_look_for_the_light() {
        let mut most = 0f32;
        for (i, (way, p)) in WAYS.iter().zip(&PLACES).enumerate() {
            let Way::Lines(lines) = way else { continue };
            let land = load(p.land);
            for hour in [6.6, p.hour] {
                let lamp = Lamp::new(hour, p.noon);
                let mean = |all: &[Line]| {
                    all.iter().map(|l| l.worth(p, &land.relief(0.), land.wind, &lamp, SIZE)).sum::<f32>()
                        / all.len() as f32
                };
                let mut film = Film::default();
                let all: Vec<Line> = (0..4).map(|_| film.next(i, lines, p, &land, &lamp, SIZE)).collect();
                // a way is known by how high it goes, and how steeply one looks down there
                assert!(all.windows(2).all(|w| (w[0].over, w[0].pitch) != (w[1].over, w[1].pitch)), "{} twice", p.name);
                let (made, taken) = (mean(lines), mean(&all));
                println!("{} at {hour} h: worth {made:.2} as they were made, and {taken:.2} as they are flown", p.name);
                assert!(taken > made - 0.03 && taken > 0.5, "{} at {hour} h", p.name);
                most = most.max(taken - made);
            }
        }
        assert!(most > 0.3);
    }

    /// A tour stays at each place for a while, and goes on from there in the dark.
    #[test]
    fn tours_go_on() {
        let land = load(PLACES[3].land);
        let mut film = Film::default();
        film.start(Ride::Tour, true);
        for place in [3, 6, 3, 9] {
            let (mut time, mut most, mut last) = (0., 0f32, 1f32);
            while !matches!(film.go_on(place, &PLACES[place], &land, 17., SIZE, 0.1), Shot::Over) {
                (time, most, last) = (time + 0.1, most.max(film.light()), film.light());
                assert!(time < 60.);
            }
            assert!(time > 20. && most == 1. && last < 0.1, "{place}: {time} s, {most} to {last}");
            film.enter();
        }
    }
}

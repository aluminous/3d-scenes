//! Ways through a land for somebody who flies: down to a single grain, along a crest, between rocks, high over the ridges, or
//! from the sand to the walls of the tableland (`ridge.rs`). For each kind of flight many are tried out, and the one that
//! suits the ground best is taken.

use crate::land::Land;
use crate::lens::{fit, over_grains, Lens};
use crate::mood::{Lamp, Sight};
use crate::plume::Chance;
use crate::relief::Relief;
use crate::ridge::{self, Spot};
use crate::rocks::Outcrop;
use crate::sites::{Site, What};
use crate::work::Work;

/// What one gets to see on a flight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// From an airplane, far over the dunes.
    Far,
    /// From above the dunes down to a single grain, and from there up again.
    Down,
    Up,
    /// Low over the ripples.
    Ripples,
    /// Along a crest, and over one from behind.
    Crest,
    Over,
    /// Between loose rocks, and round one, or round a tower that stands alone.
    Rocks,
    Round,
    /// From an airplane, over rows of crescents.
    High,
    /// Up the sand and through a gap between walls, and out over the land behind.
    Pass,
    /// Along a wall.
    Wall,
    /// Low over the sand toward a wall, up before it, and over its top.
    Rise,
    /// From bare ground into the dunes, or the other way.
    Border,
    /// From an airplane, over the tableland and what lies beside it.
    Across,
}

impl Kind {
    pub const ALL: [Self; KINDS] = {
        use Kind::*;
        [Far, Down, Up, Ripples, Crest, Over, Rocks, Round, High, Pass, Wall, Rise, Border, Across]
    };

    /// Whether there is what it needs at such a site.
    pub fn suits(self, what: What) -> bool {
        match self {
            Self::Far | Self::Down | Self::Up | Self::Ripples | Self::Crest | Self::Over => what == What::Crest,
            Self::Rocks | Self::High => what == What::Stones,
            Self::Round => what != What::Crest,
            Self::Pass | Self::Wall | Self::Rise | Self::Border | Self::Across => what == What::Ridge,
        }
    }

    /// Whether two of them show much the same: sand from close by, rocks, or the wide land.
    pub fn is_like(self, other: Self) -> bool {
        let sees = |k| match k {
            Self::Down | Self::Up | Self::Ripples => 0,
            Self::Rocks | Self::Round | Self::Pass | Self::Wall => 1,
            Self::Far | Self::Over | Self::High | Self::Border | Self::Across => 2,
            Self::Crest => 3,
            Self::Rise => 4,
        };
        sees(self) == sees(other)
    }
}

/// Where the eye is, and where it looks.
#[derive(Clone, Copy, Debug, Default)]
pub struct Point {
    /// In meters from the corner of the land, how high that is, and how high above the ground. An `f32` would know the first
    /// only to half a millimeter, and at the end of a flight that is a leap.
    pub at: [f64; 2],
    pub height: f64,
    pub up: f32,
    /// As in `Place`.
    pub to: f32,
    pub pitch: f32,
    pub view: f32,
}

impl Point {
    /// Where that is on a map.
    pub fn spot(&self) -> [f32; 2] {
        self.at.map(|v| v as f32)
    }
}

/// So many kinds there are.
pub const KINDS: usize = 14;

/// Seconds from one point to the next.
pub(crate) const EVERY: f32 = 0.25;

/// A way through a land.
#[derive(Clone, Debug, Default)]
pub struct Track {
    pub kind: Option<Kind>,
    points: Vec<Point>,
    /// When it matters most where the light comes from, in seconds.
    pub heart: f32,
}

impl Track {
    /// How high the eye is above the ground for a picture of this size, where the way is `up` high. The way itself is made for
    /// any picture; close to the grains the eye keeps away from them as far as that one needs it.
    pub fn clear(&self, up: f32, size: [f32; 2]) -> f32 {
        if !matches!(self.kind, Some(Kind::Down | Kind::Up)) {
            return up;
        }
        let [pitch, view] = closer(GRAINS);
        let near = soft((0.4 / up).ln() / (0.4f32 / GRAINS).ln());
        up * (over_grains(pitch, view, size) / GRAINS).powf(near)
    }

    /// The eye that takes the picture of this second. `from`: where its map begins; `size`: of the picture.
    pub fn lens(&self, time: f32, from: [f32; 2], size: [f32; 2]) -> Lens {
        let q = self.at(time);
        let up = q.height + f64::from(self.clear(q.up, size) - q.up);
        let eye = [q.at[0] - f64::from(from[0]), q.at[1] - f64::from(from[1]), up];
        Lens::new(eye, q.to, fit(q.pitch, size), q.view, size)
    }

    /// So many degrees the camera has to look up more, so that a sun ahead stands well inside the picture all the time. 0: it
    /// is there already, or it stands so high that the horizon would sink below the middle.
    fn tilt(&self, lamp: &Lamp, size: [f32; 2]) -> f32 {
        const TOP: f32 = 0.72;
        let mut most = 0f32;
        for p in self.points.iter().step_by(8).filter(|p| self.leans(p) == 1.) {
            let half = (p.view.to_radians() / 2.).tan();
            // against half the height of the picture
            let sun = lamp.to[2].asin().tan() / (half * size[1] / size[0].max(size[1]).max(1.));
            let horizon = ((TOP - sun) * half).atan().to_degrees();
            if horizon < 0. {
                return 0.;
            }
            most = most.max(-horizon - p.pitch);
        }
        most
    }

    /// How far a camera may look up more there, from 0 to 1: not where it lies on the sand and looks at the grains.
    fn leans(&self, p: &Point) -> f32 {
        match self.kind {
            Some(Kind::Down | Kind::Up) => soft((p.up / 1.2).ln() / (5f32 / 1.2).ln()),
            _ => 1.,
        }
    }

    /// The same way with a camera that looks up more.
    pub fn tilted(&self, by: f32) -> Self {
        let mut t = self.clone();
        for p in &mut t.points {
            p.pitch += by * self.leans(p);
        }
        t
    }

    /// How many seconds it takes.
    pub fn long(&self) -> f32 {
        self.points.len().saturating_sub(4) as f32 * EVERY
    }

    /// Where one is by then. The way is smooth, and so is the speed.
    pub fn at(&self, time: f32) -> Point {
        let n = self.points.len();
        if n < 4 {
            return self.points.first().copied().unwrap_or_default();
        }
        let t = (time / EVERY).clamp(0., (n - 4) as f32 + 0.999);
        let (i, t) = (t as usize, t.fract());
        let w = [
            (1. - t).powi(3) / 6.,
            ((3. * t - 6.) * t * t + 4.) / 6.,
            (((-3. * t + 3.) * t + 3.) * t + 1.) / 6.,
            t.powi(3) / 6.,
        ];
        let p = &self.points[i..i + 4];
        let sum = |f: fn(&Point) -> f32| (0..4).map(|k| w[k] * f(&p[k])).sum::<f32>();
        let exact =
            |f: fn(&Point) -> f64| (0..4).map(|k| f64::from(w[k]) * (f(&p[k]) - f(&p[1]))).sum::<f64>() + f(&p[1]);
        Point {
            at: [exact(|p| p.at[0]), exact(|p| p.at[1])],
            height: exact(|p| p.height),
            up: sum(|p| p.up.ln()).exp(),
            to: sum(|p| p.to),
            pitch: sum(|p| p.pitch),
            view: sum(|p| p.view),
        }
    }
}

pub(crate) fn soft(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub(crate) fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// From one number to another one.
pub(crate) fn between(c: &mut Chance, from: f32, to: f32) -> f32 {
    mix(from, to, c.next())
}

pub(crate) fn side(c: &mut Chance) -> f32 {
    if c.next() < 0.5 {
        -1.
    } else {
        1.
    }
}

pub(crate) fn ahead(p: [f32; 2], to: f32, far: f32) -> [f32; 2] {
    let (s, c) = to.to_radians().sin_cos();
    [p[0] + c * far, p[1] + s * far]
}

pub(crate) fn ahead_exactly(p: [f64; 2], to: f32, far: f32) -> [f64; 2] {
    let by = ahead([0.; 2], to, far);
    [0, 1].map(|k| p[k] + f64::from(by[k]))
}

pub(crate) fn way(from: [f32; 2], to: [f32; 2]) -> f32 {
    (to[1] - from[1]).atan2(to[0] - from[0]).to_degrees()
}

pub(crate) fn far(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The land as somebody who plans needs it.
pub struct Chart<'a> {
    pub land: &'a Land,
    pub relief: &'a Relief,
}

/// How much of the middle of a picture each thing takes up, from 0 to 1. That part of it one sees on any screen.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Glance {
    pub rock: f32,
    pub bare: f32,
    /// Sand close by, and what lies farther away.
    pub sand: f32,
    pub dunes: f32,
    /// How far away the next rock is that one sees there, in meters.
    pub close: f32,
}

impl Chart<'_> {
    /// How high the sand lies.
    pub(crate) fn high(&self, p: [f32; 2]) -> f32 {
        self.land.height(p[0], p[1])
    }

    /// The same with the rocks on it.
    pub(crate) fn floor(&self, p: [f32; 2]) -> f32 {
        self.high(p) + self.relief.rock(p)
    }

    /// How large the cells are of what is known about a spot.
    fn cell(&self, p: [f32; 2]) -> f32 {
        let known = (1..self.land.levels.len()).rev().find(|k| self.land.weight(*k, p[0], p[1]) > 0.95);
        self.land.levels[known.unwrap_or(0)].cell
    }

    /// Those that are no pieces of the tableland.
    fn stones(&self) -> impl Iterator<Item = &Outcrop> {
        self.land.outcrops.iter().filter(|o| o.mesa.is_none())
    }

    /// How large a rock looks that stands on the sand, in meters.
    fn size(&self, o: &Outcrop) -> f32 {
        (o.half[0] * o.half[1]).sqrt().min((o.top - self.high(o.at)) * 2.)
    }

    /// How much of the view a rock takes up, from 0 to 1: 0 as well if the ground hides it.
    fn seen(&self, p: &Point, o: &Outcrop) -> f32 {
        let (at, height) = (p.spot(), p.height as f32);
        let (off, far) = ((way(at, o.at) - p.to + 540.).rem_euclid(360.) - 180., far(at, o.at));
        let ahead = (1.6 - off.abs() / 20.).clamp(0., 1.);
        let sand = self.high(o.at);
        let share = ahead * (self.size(o) * 3.5 / far.max(4.)).clamp(0., 1.);
        let high = mix(sand, o.top, 0.6);
        let hidden = |t: f32| {
            let on = [0, 1].map(|k| mix(at[k], o.at[k], t));
            self.high(on) > mix(height, high, t)
        };
        if share < 0.05 || (1..8).any(|k| hidden(k as f32 / 8.)) {
            0.
        } else {
            share
        }
    }

    /// Whether rock is closer than that to an eye there, beside it or below.
    fn meets(&self, p: [f32; 2], height: f32, near: f32) -> bool {
        let there = |turn: f32, far: f32| {
            let q = ahead(p, turn, far);
            let rock = self.relief.rock(q);
            rock > 0.5 && self.high(q) + rock > height - 0.6 * near
        };
        (0..8).any(|k| there(k as f32 * 45., near)) || there(0., 0.)
    }

    /// What there is to see.
    pub(crate) fn glance(&self, p: &Point) -> Glance {
        const WAYS: [f32; 5] = [-13., -6.5, 0., 6.5, 13.];
        let (at, height) = (p.spot(), p.height as f32);
        let ends = [-19f32, 19.].map(|by| (p.pitch + by).to_radians().tan());
        let mut out = Glance { close: 1e3, ..Glance::default() };
        for turn in WAYS {
            let mut seen = ends[0];
            let mut far = (0.5 * p.up).clamp(1., 12.);
            while far < 1500. && seen < ends[1] {
                let q = ahead(at, p.to + turn, far);
                let rock = self.relief.rock(q);
                let up = (self.high(q) + rock - height) / far;
                if up > seen {
                    let much = (up.min(ends[1]) - seen) / (ends[1] - ends[0]) / WAYS.len() as f32;
                    if rock > 1.5 {
                        out.rock += much;
                        out.close = out.close.min(far);
                    } else if self.land.levels[0].bare(q) > 0.5 {
                        out.bare += much;
                    } else if far < 60. {
                        out.sand += much;
                    } else {
                        out.dunes += much;
                    }
                    seen = up;
                }
                far *= 1.28;
            }
        }
        out
    }
}

/// A plan before anybody knows how high the ground is: a point for every `EVERY` seconds, of which `height` does not count yet.
pub(crate) struct Draft {
    pub points: Vec<Point>,
    /// What stays in view, how high it is, and how much that counts.
    pub aim: Option<([f32; 2], f32, f32)>,
    pub keeps: Keeps,
    pub heart: f32,
}

/// What a camera does as the ground under it rises and falls.
pub(crate) enum Keeps {
    /// It goes along, as somebody who carries it: so many seconds it takes, and so many meters a second it sinks at most.
    Up { calm: f32, sink: f32 },
    /// The same until then, in seconds. After that it goes straight on, as a drone does that comes over a crest.
    UpUntil { calm: f32, then: f32 },
    /// Nothing: it is as high above the highest ground of the whole way, wherever it is. So go airplanes, and cranes.
    Level,
    /// It gets to the ground there, from above, or comes from it.
    Down([f64; 2]),
    /// It begins to climb long before what stands in the way, and sinks slowly behind it: so many meters a second at most.
    Climb { climb: f32, sink: f32 },
}

/// Smooths numbers over so many of them to both sides.
fn smoothed(v: &[f32], r: usize) -> Vec<f32> {
    let w = |d: f32| (-4.5 * (d / (r as f32 + 0.5)).powi(2)).exp();
    (0..v.len())
        .map(|i| {
            let (mut sum, mut all) = (0., 0.);
            for d in -(r as i32)..=r as i32 {
                let k = (i as i32 + d).clamp(0, v.len() as i32 - 1) as usize;
                sum += w(d as f32) * v[k];
                all += w(d as f32);
            }
            sum / all
        })
        .collect()
}

impl Draft {
    /// Works out how high the eye is, so that it goes smoothly over the ground.
    fn track(self, kind: Kind, chart: &Chart) -> Track {
        let Self { mut points, aim, keeps, heart } = self;
        // along an edge there is nothing to run into beside it
        let wide = if kind == Kind::Crest { 0.4 } else { 1.5 };
        // against one of them, or the last digits would be lost
        let base = points.first().map_or(0., |p| chart.land.exact(p.at));
        let high = |at: [f64; 2]| (chart.land.exact(at) - base) as f32 + chart.relief.rock(at.map(|v| v as f32));
        let ground: Vec<f32> = points
            .iter()
            .map(|p| {
                let r = (p.up * 0.6).min(if matches!(keeps, Keeps::Level) { 8. } else { wide });
                let near = [[0., 0.], [r, 0.], [-r, 0.], [0., r], [0., -r]];
                near.iter().map(|d| high([0, 1].map(|k| p.at[k] + f64::from(d[k])))).fold(f32::MIN, f32::max)
            })
            .collect();
        let n = ground.len();
        let top = |some: &[f32]| some.iter().copied().fold(f32::MIN, f32::max);
        let along = |calm: f32, sink: &dyn Fn(usize) -> f32| {
            let r = (calm / EVERY) as usize;
            let mut most: Vec<f32> = (0..n).map(|i| top(&ground[i.saturating_sub(r)..(i + r + 1).min(n)])).collect();
            // behind an edge it does not fall
            for i in 1..n {
                most[i] = most[i].max(most[i - 1] - sink(i) * EVERY);
            }
            smoothed(&most, r)
        };
        let under = match keeps {
            Keeps::Up { calm, sink } => along(calm, &|_| sink),
            Keeps::UpUntil { calm, then } => along(calm, &|i| if i as f32 * EVERY < then { 9. } else { 0. }),
            Keeps::Level => vec![top(&ground); n],
            Keeps::Climb { climb, sink } => {
                // it is up there before it gets close to a wall
                let [ahead, r] = [3.6, 1.6].map(|t| (t / EVERY) as usize);
                let mut most: Vec<f32> =
                    (0..n).map(|i| top(&ground[i.saturating_sub(r)..(i + ahead + 1).min(n)])).collect();
                for i in (0..n - 1).rev() {
                    most[i] = most[i].max(most[i + 1] - climb * EVERY);
                }
                for i in 1..n {
                    most[i] = most[i].max(most[i - 1] - sink * EVERY);
                }
                smoothed(&most, 2 * r)
            }
            Keeps::Down(to) => {
                let to = high(to);
                // straight there, but over what is in the way. The last bit goes over the sand as it is
                let near = along(1.5, &|_| 9.);
                let some = near.iter().zip(&points).map(|(near, p)| {
                    let high = soft((p.up / 0.12).ln() / (1.2f32 / 0.12).ln());
                    mix(*near, to.max(near - 0.4 * p.up), high)
                });
                smoothed(&some.collect::<Vec<_>>(), 6)
            }
        };
        for (p, under) in points.iter_mut().zip(&under) {
            let above = under + p.up;
            p.height = base + f64::from(above);
            p.up = (above - high(p.at)).max(p.up * 0.5);
        }
        if let Some((at, high, much)) = aim {
            for p in &mut points {
                let to = way(p.spot(), at);
                let pitch = ((high - p.height as f32) / far(p.spot(), at).max(0.1)).atan().to_degrees();
                p.to += ((to - p.to + 540.).rem_euclid(360.) - 180.) * much;
                p.pitch = mix(p.pitch, pitch, much);
            }
            // the same way round as before
            for i in 1..n {
                let by = ((points[i].to - points[i - 1].to) / 360.).round() * 360.;
                points[i].to -= by;
            }
        }
        let calm = match kind {
            Kind::Rocks => 18,
            Kind::Pass | Kind::Wall => 13,
            _ => 7,
        };
        let [to, pitch, view] = [|p: &Point| p.to, |p: &Point| p.pitch, |p: &Point| p.view]
            .map(|f| smoothed(&points.iter().map(f).collect::<Vec<_>>(), calm));
        for (i, p) in points.iter_mut().enumerate() {
            (p.to, p.pitch, p.view) = (to[i], pitch[i], view[i]);
        }
        Track { kind: Some(kind), points, heart }
    }
}

/// Light comes from ahead, across or from behind: so many degrees to one side of where one looks, or to the other.
pub const LIGHTS: [&[f32]; 3] = [
    &[0., 7., -7., 14., -14., 22., -22., 32., -32.],
    &[56., -56., 70., -70., 85., -85., 100., -100.],
    &[132., -132., 148., -148., 165., -165.],
];

/// The light that suits a flight.
#[derive(Clone, Copy, Debug)]
pub struct Lit {
    /// Which of the `LIGHTS`.
    pub light: usize,
    /// Where it comes from, in degrees from x toward y.
    pub from: f32,
    /// How far the camera looks up for it, so that the sun is in the picture, in degrees.
    pub tilt: f32,
    /// How good the pictures are that one sees on the way (`Mood::worth`), on the whole.
    pub worth: f32,
}

/// Finds the light in which a flight looks best. `lamp`: what shines at this hour; `size`: of the picture; `fresh`: what each
/// of the `LIGHTS` is worth because one has not seen it for long.
pub async fn light(
    t: &Track,
    chart: &Chart<'_>,
    lamp: &Lamp,
    size: [f32; 2],
    fresh: [f32; LIGHTS.len()],
    work: &mut Work,
) -> Lit {
    /// What it has to be worth for each degree that the camera looks away from the ground.
    const TILT: f32 = 0.004;
    let looks = t.at(t.heart).to;
    let tilt = t.tilt(lamp, size);
    // nothing is worth more than 1
    let most = fresh.iter().copied().fold(f32::MIN, f32::max);
    let some = |k: &usize| fresh[*k] > most - 1.;
    let mut best: Option<(f32, Lit)> = None;
    for (tilt, lights) in [(0., 0..LIGHTS.len()), (tilt, 0..usize::from(tilt > 0.))] {
        let lights = lights.filter(some);
        let all: Vec<(usize, f32)> = lights.flat_map(|k| LIGHTS[k].iter().map(move |by| (k, *by))).collect();
        if all.is_empty() {
            break;
        }
        let from: Vec<f32> = all.iter().map(|a| a.1).collect();
        let worths = judge(&t.tilted(tilt), chart, lamp, size, &from, work).await;
        for ((light, by), worth) in all.into_iter().zip(worths) {
            let good = worth + fresh[light] - TILT * tilt;
            if best.is_none_or(|b| good > b.0) {
                best = Some((good, Lit { light, from: (looks + by).rem_euclid(360.), tilt, worth }));
            }
        }
    }
    best.expect("some light").1
}

/// How good the pictures are that one sees on a flight, on the whole, if the light comes from so many degrees beside where one
/// looks when it matters most: for each of these numbers.
pub(crate) async fn judge(
    t: &Track,
    chart: &Chart<'_>,
    lamp: &Lamp,
    size: [f32; 2],
    from: &[f32],
    work: &mut Work,
) -> Vec<f32> {
    /// Seconds from one moment that is looked at to the next.
    const APART: f32 = 5.;
    let ground = |p: [f32; 2]| [chart.high(p), chart.relief.rock(p)];
    let turn = t.at(t.heart).to - lamp.to[1].atan2(lamp.to[0]).to_degrees();
    let lamps: Vec<Lamp> = from.iter().map(|by| lamp.turned(turn + by)).collect();
    let (mut sums, mut all) = (vec![0.; from.len()], 0.);
    let mut time = 1.;
    while time < t.long() {
        // it matters most how a flight begins, and what it is made for
        let counts = if time < APART || (time - t.heart).abs() < 0.5 * APART { 2. } else { 1. };
        let sight = Sight::new(&t.lens(time, [0.; 2], size), &ground);
        work.step(180).await;
        for (sum, lamp) in sums.iter_mut().zip(&lamps) {
            *sum += counts * sight.mood(lamp, chart.land.wind, &ground).worth();
            work.step(110).await;
        }
        all += counts;
        time += APART;
    }
    sums.into_iter().map(|s| s / all).collect()
}

/// A way that goes more badly than that (`best`) is only taken if there is nothing else at all.
pub const MOST_BAD: f32 = 0.45;

/// How badly a way goes over the ground: how much higher it has to be than it wanted, where ground stands before the eye, and
/// where too little is known of the land for somebody who is so low.
fn trouble(t: &Track, chart: &Chart) -> f32 {
    let (mut bad, mut close) = (0., 0.);
    let some: Vec<&Point> = t.points.iter().step_by(4).collect();
    // where one goes to see rocks they may stand before the eye
    let walls = matches!(t.kind, Some(Kind::Rocks | Kind::Round | Kind::Pass | Kind::Wall | Kind::Rise));
    let there = |p| if walls { chart.high(p) } else { chart.floor(p) };
    for p in &some {
        let known = match p.up {
            ..0.8 => 0.25,
            ..6. => 0.5,
            ..60. => 2.,
            _ => 8.,
        };
        if chart.cell(p.spot()) > known {
            bad += 0.5;
        }
        // what one looks at from high above, too
        if p.up > 24. && chart.cell(ahead(p.spot(), p.to, 2. * p.up)) > 2. {
            bad += 0.15;
        }
        // what stands in the way
        for far in [4f32, 12., 30.] {
            let far = far * p.up.clamp(0.4, 8.);
            let high = (there(ahead(p.spot(), p.to, far)) - p.height as f32) / far;
            bad += (high - 0.12).max(0.) * 2.;
        }
        let wide = match t.kind {
            Some(Kind::Far | Kind::High | Kind::Over | Kind::Border | Kind::Across) => p.pitch > -30.,
            Some(Kind::Down | Kind::Up) => p.up > 5.,
            _ => false,
        };
        if wide {
            // one wants to see far, not a slope that fills the picture: least of all from an airplane
            let deep = if t.kind == Some(Kind::Over) { 0.035 } else { 0.10 };
            let rises = |turn: f32, far: f32| (there(ahead(p.spot(), p.to + turn, far)) - p.height as f32) / far;
            for turn in [-12., 0., 12.] {
                let most = [25., 50., 100., 180., 300., 500.].map(|far| rises(turn, far));
                bad += (most.into_iter().fold(f32::MIN, f32::max) + deep).max(0.) * if p.up > 6. { 1.6 } else { 0.4 };
            }
        }
        if t.kind == Some(Kind::Rocks) {
            // there should always be some rock in view
            let seen = chart.stones().map(|o| chart.seen(p, o));
            bad += (0.8 - seen.fold(0f32, f32::max)).max(0.) * 1.4;
        }
        if matches!(t.kind, Some(Kind::Rocks | Kind::Wall | Kind::Ripples)) {
            // somebody on foot does not come over a wall
            bad += (p.up / 7. - 1.).max(0.);
        }
        close += (1. - chart.relief.gap(p.spot()) / 16.).max(0.);
        if p.up < 40. && chart.meets(p.spot(), p.height as f32, (p.up * 0.8).clamp(1.5, 5.)) {
            bad += 2.;
        }
    }
    // jolts up and down, against how high it is
    for w in t.points.windows(9).step_by(4) {
        let bend = (w[0].height - 2. * w[4].height + w[8].height).abs() as f32;
        bad += (bend / (w[4].up + 0.3) - 0.10).max(0.) * 1.5;
        // and turns that make one dizzy, in degrees a second
        bad += ((w[8].to - w[0].to).abs() / (8. * EVERY) - 6.).max(0.) * 0.3;
    }
    let all = some.len() as f32;
    if t.kind == Some(Kind::Rocks) {
        // and it should go close by some of them
        bad += (0.45 - close / all).max(0.) * all;
    }
    bad / all + ridge::misses(t, chart)
}

/// A way that goes on at some speed and turns: both hang on the time. `up`, `pitch` and `view` as well.
pub(crate) fn draft(
    from: [f32; 2],
    to: f32,
    long: f32,
    mut fast: impl FnMut(f32) -> f32,
    mut turn: impl FnMut(f32) -> f32,
    mut look: impl FnMut(f32) -> [f32; 4],
) -> Vec<Point> {
    let mut at = from.map(f64::from);
    let n = (long / EVERY) as usize + 4;
    (0..n)
        .map(|i| {
            let t = i as f32 * EVERY;
            let goes = to + turn(t);
            let [up, aside, pitch, view] = look(t);
            let p = Point { at, height: 0., up, to: goes + aside, pitch, view };
            at = ahead_exactly(at, goes, fast(t) * EVERY);
            p
        })
        .collect()
}

/// How sharply the ground breaks off there, seen across this direction, in meters.
fn edge(chart: &Chart, p: [f32; 2], to: f32) -> f32 {
    chart.high(p) - 0.5 * (chart.high(ahead(p, to + 90., 3.)) + chart.high(ahead(p, to - 90., 3.)))
}

/// The edge that runs near a point, from there on in about this direction, as far as it goes.
fn crest(chart: &Chart, from: [f32; 2], to: f32, long: f32) -> Vec<[f32; 2]> {
    const STEP: f32 = 1.5;
    let sharpest = |p: [f32; 2], to: f32, reach: f32| {
        let n = (reach / 0.25) as i32;
        let some = (-n..=n).map(|k| ahead(p, to + 90., k as f32 * 0.25)).map(|p| (edge(chart, p, to), p));
        some.max_by(|a, b| a.0.total_cmp(&b.0)).expect("some point")
    };
    let (mut to, mut at) = (to, sharpest(from, to, 14.).1);
    let mut all = vec![at];
    for _ in 0..(long / STEP) as usize {
        let (sharp, next) = sharpest(ahead(at, to, STEP), to, 1.);
        if sharp < 0.25 {
            break;
        }
        to += ((way(at, next) - to + 540.).rem_euclid(360.) - 180.) * 0.3;
        at = next;
        all.push(at);
    }
    all
}

/// The same line without its small bends.
pub(crate) fn eased(line: &[[f32; 2]], r: usize) -> Vec<[f32; 2]> {
    let [x, y] = [0, 1].map(|k| smoothed(&line.iter().map(|p| p[k]).collect::<Vec<_>>(), r));
    x.into_iter().zip(y).map(|(x, y)| [x, y]).collect()
}

/// A smooth line through some points, in steps of about a meter.
fn round(p: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let on = |i: i32| p[i.clamp(0, p.len() as i32 - 1) as usize];
    let mut all = vec![];
    for i in 0..p.len() as i32 - 1 {
        let [a, b, c, d] = [on(i - 1), on(i), on(i + 1), on(i + 2)];
        let n = (far(b, c) as usize).max(1);
        all.extend((0..n).map(|k| {
            let t = k as f32 / n as f32;
            [0, 1].map(|k| {
                let (into, out) = ((c[k] - a[k]) / 2., (d[k] - b[k]) / 2.);
                let h = [(2. * t - 3.) * t * t + 1., ((t - 2.) * t + 1.) * t, (3. - 2. * t) * t * t, (t - 1.) * t * t];
                h[0] * b[k] + h[1] * into + h[2] * c[k] + h[3] * out
            })
        }));
    }
    all
}

/// A line that somebody goes along.
pub(crate) struct Along {
    pub line: Vec<[f32; 2]>,
    pub until: Vec<f32>,
}

impl Along {
    pub fn new(line: Vec<[f32; 2]>) -> Self {
        let mut sum = 0.;
        let until = (0..line.len())
            .map(|i| {
                sum += if i > 0 { far(line[i - 1], line[i]) } else { 0. };
                sum
            })
            .collect();
        Self { line, until }
    }

    pub fn long(&self) -> f32 {
        self.until.last().copied().unwrap_or(0.)
    }

    pub fn at(&self, s: f32) -> [f32; 2] {
        let i = self.until.partition_point(|u| *u < s).clamp(1, self.line.len() - 1);
        let (a, b) = (self.until[i - 1], self.until[i]);
        let t = (s - a) / (b - a).max(1e-4);
        [0, 1].map(|k| mix(self.line[i - 1][k], self.line[i][k], t))
    }

    /// Which way it goes there.
    pub fn to(&self, s: f32) -> f32 {
        way(self.at(s - 2.), self.at(s + 2.))
    }
}

/// From how high one goes down to the grains, how high the eye is there, and how far away it is from where it gets to for each
/// meter that it is high.
const ABOVE: f32 = 13.;
const GRAINS: f32 = 0.016;
const FLAT: f32 = 4.8;

/// How the view tilts and narrows on the way to the grains.
fn closer(up: f32) -> [f32; 2] {
    let near = soft((1.2 / up).ln() / (1.2 / 0.03f32).ln());
    [mix(-8., -21., near), mix(56., 32., near)]
}

/// Out of which window one looks.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Window {
    Front,
    Side,
    /// In the floor, more or less.
    Floor,
}

/// From an airplane or a large drone: straight on, at one height and one speed, and the view hardly turns. `at`: what is in the
/// middle of the view at the best moment; `over`: how high above the highest ground on the way.
pub(crate) fn plane(chart: &Chart, at: [f32; 2], over: [f32; 2], window: Window, c: &mut Chance) -> Draft {
    let to = between(c, 0., 360.);
    let over = over[0] * (over[1] / over[0]).powf(c.next());
    // so low there would be nothing but sand below
    let over = if window == Window::Floor { over.max(60.) * 1.5 } else { over };
    let (aside, pitch) = match window {
        Window::Front => (side(c) * between(c, 0., 22.), -between(c, 8., 15.)),
        Window::Side => (side(c) * between(c, 55., 95.), -between(c, 9., 17.)),
        Window::Floor => (side(c) * between(c, 0., 30.), -between(c, 40., 56.)),
    };
    let long = between(c, 34., 46.);
    let heart = long * between(c, 0.4, 0.6);
    // how far ahead it is then, and how high the way lies over the ground: that hangs on where it goes, and the other way round
    let (mut fast, mut from, mut high) = (20., at, over);
    for _ in 0..3 {
        let there = ahead(at, to + aside, -(high / (-pitch).to_radians().tan()).min(700.));
        from = ahead(there, to, -fast * heart);
        let ground = (0..=24).map(|k| chart.floor(ahead(from, to, fast * long * k as f32 / 24.)));
        let (most, sum) = ground.fold((f32::MIN, 0.), |(most, sum), h| (most.max(h), sum + h));
        high = most + over - chart.high(at).min(most);
        fast = cruise(most + over - sum / 25., over);
    }
    let fast = fast * between(c, 0.85, 1.2);
    // whoever holds the camera lets it swing round a little
    let swing = side(c) * between(c, 0., 7.);
    let points = draft(from, to, long, |_| fast, |_| 0., |t| [over, aside + swing * (t / long - 0.5), pitch, 58.]);
    Draft { points, aim: None, keeps: Keeps::Level, heart }
}

/// How fast one goes that has the ground so far below, in meters a second: a small drone 20 m up at 9, a slow airplane 200 m up at
/// 36. That looks calm from everywhere, but never as if it stood still. `least`: how near the ground comes on the way.
pub fn cruise(high: f32, least: f32) -> f32 {
    (1.5 * high.max(1.).powf(0.6)).min(1.1 * least + 4.)
}

/// One way of this kind near a site, as chance will have it. `spots`: where it may begin, or what it may go through.
fn one(kind: Kind, chart: &Chart, site: &Site, spots: &[Spot], window: Window, c: &mut Chance) -> Option<(Draft, f32)> {
    let near = |c: &mut Chance, p: [f32; 2], r: f32| [0, 1].map(|k| p[k] + between(c, -r, r));
    Some(match kind {
        Kind::Far => (plane(chart, near(c, site.at, 60.), [14., 80.], window, c), 0.),
        Kind::Down | Kind::Up => {
            let grain = near(c, site.flat, 14.);
            let to = between(c, 0., 360.);
            // a wide bend on the way
            let bend = side(c) * between(c, 35., 80.);
            let whole = (ABOVE / GRAINS).ln();
            let (long, rest) = (45., 11.);
            // the last bit takes longer
            let up = move |t: f32| {
                let t = (t / long).clamp(0., 1.);
                ABOVE * (-whole * (t + 0.10 * (std::f32::consts::PI * t).sin().powi(2) * (1. - t) * 2.).min(1.)).exp()
            };
            let ease = move |t: f32| {
                // no sudden stop
                (0..5).map(|k| up(t + (k as f32 - 2.) * 1.2)).map(f32::ln).sum::<f32>() / 5.
            };
            let down = kind == Kind::Down;
            let n = ((long + rest) / EVERY) as usize + 4;
            let points: Vec<Point> = (0..n)
                .map(|i| {
                    let t = i as f32 * EVERY;
                    let up = ease(if down { t } else { long + rest - t }).exp();
                    let share = (up / GRAINS).ln() / whole;
                    let turn = to + bend * share;
                    // on the sand it creeps on
                    let creep = 0.010 * (t - if down { long } else { rest }).clamp(-30., 30.);
                    let far = (up - GRAINS) * FLAT;
                    let at = ahead_exactly(grain.map(f64::from), turn, if down { -far } else { far });
                    let at = ahead_exactly(at, to, if share < 0.4 { creep } else { creep.clamp(-0.1, 0.1) });
                    let [pitch, view] = closer(up);
                    let pitch = if down { pitch } else { pitch + 3. * soft(share * 1.6 - 0.6) };
                    // which way it goes there
                    let slant = (bend.to_radians() * far / whole / FLAT / (up + 0.01)).atan().to_degrees();
                    Point { at, height: 0., up, to: turn + if down { -slant } else { slant }, pitch, view }
                })
                .collect();
            let slope = {
                let d = 1.;
                let h = |x: f32, y: f32| chart.high([grain[0] + x, grain[1] + y]);
                ((h(d, 0.) - h(-d, 0.)) / 2.).hypot((h(0., d) - h(0., -d)) / 2.)
            };
            let bad = (slope - 0.16).max(0.) * 4. + (6. - chart.relief.gap(grain)).max(0.) * 0.2;
            let heart = if down { long + 2. } else { rest };
            (Draft { points, aim: None, keeps: Keeps::Down(grain.map(f64::from)), heart }, bad)
        }
        Kind::Ripples => {
            let from = near(c, site.flat, 25.);
            let to = between(c, 0., 360.);
            let bend = side(c) * between(c, 30., 80.);
            let (long, low) = (46., between(c, 0.32, 0.5));
            let rise = |t: f32| soft((t - long * 0.68) / (long * 0.32));
            let up = |t: f32| low * (1. + 0.25 * (t * 0.21).sin()) * (5.5f32).powf(rise(t));
            let points = draft(
                from,
                to,
                long,
                |t| 2.3 * up(t).powf(0.7) + 0.35,
                |t| bend * soft(t / long),
                |t| [up(t), bend * 0.12, mix(-12., -6., rise(t)), 56.],
            );
            (Draft { points, aim: None, keeps: Keeps::Up { calm: 1.2, sink: 9. }, heart: long * 0.45 }, 0.)
        }
        Kind::Crest => {
            let to = site.along + if c.next() < 0.5 { 180. } else { 0. };
            let (long, fast) = (46., between(c, 3.2, 4.4));
            // back from the site as far as it goes, and then all the way
            let back = crest(chart, site.at, to + 180., between(c, 20., 110.));
            let line = crest(chart, *back.last()?, to, long * fast + 14.);
            if (line.len() as f32) < 0.6 * long * fast / 1.5 {
                return None;
            }
            let line = Along::new(eased(&line, 9));
            let fast = ((line.long() - 9.) / long).min(fast);
            let low = between(c, 1.0, 1.7);
            // now on this side of it, now on the other
            let (aside, look) = (side(c) * between(c, 0.3, 1.0), side(c) * between(c, 4., 11.));
            let n = (long / EVERY) as usize + 4;
            let points = (0..n)
                .map(|i| {
                    let t = i as f32 * EVERY;
                    let s = 2. + fast * t;
                    let to = line.to(s + 5.);
                    let turn = (t / long * std::f32::consts::TAU).sin();
                    Point {
                        at: ahead_exactly(line.at(s).map(f64::from), line.to(s) + 90., aside * turn),
                        height: 0.,
                        up: low * (1.6f32).powf(1. - (t / long * 2. - 1.).powi(2)) * 0.8,
                        to: to + look * (t / long * 5.).cos(),
                        pitch: -4.,
                        view: 60.,
                    }
                })
                .collect();
            (Draft { points, aim: None, keeps: Keeps::Up { calm: 2., sink: 2. }, heart: long * 0.4 }, 0.)
        }
        Kind::Over => {
            let edge = crest(chart, site.at, site.along + if c.next() < 0.5 { 180. } else { 0. }, 50.);
            let edge = edge[(c.next() * (edge.len() - 1) as f32) as usize];
            let (long, fast) = (42., between(c, 4.2, 5.4));
            let to = site.along - 90. + between(c, -45., 45.);
            let bend = side(c) * between(c, 0., 12.);
            let before = between(c, 0.38, 0.5) * long;
            // a line that goes over the edge at that time
            let turn = |t: f32| bend * ((t - before) / long);
            // behind the edge it goes straight on and the land falls away. The deeper that lies, the faster one can go
            let speeds = move |t: f32| fast * (1. + 1.6 * soft((t - before) / 14.));
            let mut points = draft(edge, to, long, speeds, turn, |t| {
                let up = mix(4.5, 1.7, soft((t - before + 14.) / 14.));
                [up, bend * 0.2, mix(-9., -3., soft((before + 6. - t) / 14.)), 56.]
            });
            let i = (before / EVERY) as usize;
            let by = [0, 1].map(|k| f64::from(edge[k]) - points[i].at[k]);
            points.iter_mut().for_each(|p| p.at = [p.at[0] + by[0], p.at[1] + by[1]]);
            (Draft { points, aim: None, keeps: Keeps::UpUntil { calm: 1.8, then: before }, heart: before }, 0.)
        }
        Kind::Rocks => {
            // from one to the next, close by, and never far off the way
            let home = site.at;
            // only those that one sees from afar
            let near = |least: f32| -> Vec<&Outcrop> {
                chart.stones().filter(|o| far(o.at, home) < 260. && chart.size(o) > least).collect()
            };
            let some = Some(near(3.)).filter(|s| s.len() > 3).unwrap_or_else(|| near(0.));
            let pick = |c: &mut Chance| some.get((c.next() * some.len() as f32) as usize).copied();
            let (mut here, second) = (pick(c)?, pick(c)?);
            let mut to = way(here.at, second.at);
            let (fast, long) = (between(c, 2.8, 3.8), 50.);
            let mut points = vec![ahead(here.at, to, -110.)];
            let (mut left, mut gone, mut seen, mut hand) = (some.clone(), 0., 0., side(c));
            let mut all = vec![];
            while gone < fast * long + 60. {
                let gap = between(c, 2.5, 6.);
                let wide = {
                    // how far it reaches to this side
                    let turn = (here.along - to).to_radians();
                    (here.half[0] * turn.sin()).hypot(here.half[1] * turn.cos())
                };
                let next = ahead(here.at, to + 90. * hand, wide + gap);
                gone += far(*points.last()?, next);
                points.push(next);
                all.push((here, next));
                seen += chart.size(here).min(12.) / 12.;
                hand = if c.next() < 0.7 { -hand } else { hand };
                left.retain(|o| !std::ptr::eq(*o, here));
                let off = |o: &Outcrop| (way(next, o.at) - to + 540.).rem_euclid(360.) - 180.;
                let cost = |o: &Outcrop| {
                    let far = far(next, o.at);
                    let size = chart.size(o).min(12.);
                    // not through a wall
                    let on = |t: f32| [0, 1].map(|k| mix(next[k], o.at[k], t));
                    let walls = [0.3, 0.5, 0.7].iter().filter(|t| chart.relief.rock(on(**t)) > 5.).count();
                    (far - 34.).abs() / 34. + (off(o) / 45.).powi(2) - size / 8. + 2. * walls as f32
                };
                let Some(then) = left.iter().copied().min_by(|a, b| cost(a).total_cmp(&cost(b))) else { break };
                if far(next, then.at) > 110. || off(then).abs() > 75. {
                    break;
                }
                to += off(then) * 0.75;
                here = then;
            }
            points.push(ahead(*points.last()?, to, 40.));
            let line = Along::new(eased(&round(&points), 8));
            // where it goes past each of them
            let past = all.iter().map(|(o, p)| {
                let near = |i: &usize| far(line.line[*i], *p);
                let i = (0..line.line.len()).min_by(|a, b| near(a).total_cmp(&near(b)));
                (*o, i.map_or(0., |i| line.until[i]))
            });
            let past: Vec<_> = past.collect();
            // it ends where it gets to the last one
            let end = past.last()?.1 + 3.;
            let start = (end - fast * long).max(2.);
            let fast = (end - start) / long;
            let low = between(c, 1.2, 2.4);
            let n = (long / EVERY) as usize + 4;
            let points = (0..n)
                .map(|i| {
                    let s = start + fast * i as f32 * EVERY;
                    let (at, to) = (line.at(s), line.to(s + 3.));
                    // one looks at what comes next
                    let next = past.iter().find(|p| p.1 > s + 6.).or(past.last()).map_or(home, |p| p.0.at);
                    let off = (way(at, next) - to + 540.).rem_euclid(360.) - 180.;
                    let up = low * (1. + 0.25 * (i as f32 * 0.05).sin());
                    Point {
                        at: at.map(f64::from),
                        height: 0.,
                        up,
                        to: to + off.clamp(-28., 28.) * 0.85,
                        pitch: 1.,
                        view: 60.,
                    }
                })
                .collect();
            (Draft { points, aim: None, keeps: Keeps::Up { calm: 1.5, sink: 2. }, heart: long * 0.4 }, -0.12 * seen)
        }
        Kind::Round => {
            let hero = ridge::pick(spots, c)?;
            let (much, tall) = (hero.wide, hero.tall);
            let (long, turn) = (48., side(c) * between(c, 80., 130.));
            let from = between(c, 0., 360.);
            // so far that one sees all of it
            let size = tall.clamp(7., 50.);
            let r = [much + size * between(c, 1.2, 2.2), much + size * between(c, 0.7, 1.4)];
            let high = [between(c, 1.2, 2.2), between(c, 0.4, 1.) * size.powf(0.7)];
            let n = (long / EVERY) as usize + 4;
            let points = (0..n)
                .map(|i| {
                    let t = i as f32 * EVERY / long;
                    let round = from + turn * t;
                    let at = ahead(hero.at, round, mix(r[0], r[1], soft(t)));
                    let up = high[0] * (high[1] / high[0]).powf(soft(t));
                    Point { at: at.map(f64::from), height: 0., up, to: round + 180., pitch: 0., view: 56. }
                })
                .collect();
            let aim = Some((hero.at, hero.foot + 0.42 * tall, 0.85));
            (Draft { points, aim, keeps: Keeps::Level, heart: long * 0.3 }, -0.15 * hero.worth)
        }
        Kind::High => (plane(chart, near(c, site.at, 120.), [25., 110.], window, c), 0.),
        Kind::Across => (plane(chart, ridge::pick(spots, c)?.at, [14., 45.], window, c), 0.),
        Kind::Pass => (ridge::pass(chart, ridge::pick(spots, c)?, c)?, 0.),
        Kind::Wall => (ridge::wall(chart, ridge::pick(spots, c)?, c)?, 0.),
        Kind::Rise => (ridge::rise(ridge::pick(spots, c)?, c)?, 0.),
        Kind::Border => (ridge::border(chart, ridge::pick(spots, c)?, window, c), 0.),
    })
}

/// The best of so many ways of a kind, and how badly each goes, 0 if well.
pub async fn best(
    kind: Kind,
    chart: &Chart<'_>,
    site: &Site,
    chance: u32,
    tries: usize,
    work: &mut Work,
) -> Vec<(f32, Track)> {
    let mut c = Chance(chance.wrapping_mul(2_654_435_761) | 1);
    for _ in 0..4 {
        c.next();
    }
    // all of them through the same window, or it would always be the one that has the least in its way
    let window = match c.next() {
        ..0.42 => Window::Front,
        ..0.8 => Window::Side,
        _ => Window::Floor,
    };
    let spots = ridge::some(ridge::spots(kind, chart, site.at, work).await, &mut c);
    const SOME: usize = 10;
    let mut best: Vec<(f32, Track)> = vec![];
    for _ in 0..tries {
        // one takes as long as some pieces of other work, and longer with all rocks to look at
        for _ in 0..if matches!(kind, Kind::Rocks | Kind::Round) { 12 } else { 4 } {
            work.stop().await;
        }
        let Some((draft, bad)) = one(kind, chart, site, &spots, window, &mut c) else { continue };
        let track = draft.track(kind, chart);
        let bad = bad + trouble(&track, chart);
        if best.len() < SOME || bad < best[SOME - 1].0 {
            best.insert(best.partition_point(|b| b.0 < bad), (bad, track));
            best.truncate(SOME);
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crowd::tops;
    use crate::places::Which;
    use crate::sites;
    use crate::work::now;

    /// A site, the rocks round it as they are drawn, and some flights of each kind there.
    struct There {
        land: Land,
        relief: Relief,
        tracks: Vec<Track>,
    }

    impl There {
        fn new(land: &Land, site: &Site, many: u32) -> Self {
            let mut land = land.bare();
            land.rocks = tops(&land, site.at);
            let relief = now(Relief::new(&land, site.at, &mut Work::default()));
            let chart = Chart { land: &land, relief: &relief };
            let tracks = Kind::ALL.into_iter().filter(|k| k.suits(site.what)).flat_map(|kind| {
                let one = |c| now(best(kind, &chart, site, c, 100, &mut Work::default())).into_iter().next();
                // others are not flown either. Here nobody makes the land finer round a site, and that counts 0.5
                let most = MOST_BAD + if site.what == What::Crest { 0. } else { 0.5 };
                (0..many).filter_map(one).filter(|b| b.0 < most).map(|b| b.1).collect::<Vec<_>>()
            });
            let tracks = tracks.collect();
            Self { land, relief, tracks }
        }

        fn chart(&self) -> Chart<'_> {
            Chart { land: &self.land, relief: &self.relief }
        }
    }

    /// Some sites of each sort on the lands that the program holds.
    fn some() -> &'static [There] {
        static SOME: std::sync::OnceLock<Vec<There>> = std::sync::OnceLock::new();
        SOME.get_or_init(|| {
            let all = [
                (Which::Crest, What::Crest, 1, 4),
                (Which::Pan, What::Stones, 2, 2),
                (Which::Rocks, What::Ridge, 4, 1),
            ];
            let mut out = vec![];
            for (which, what, many, each) in all {
                let land = crate::scene::load(which);
                let mut sites = now(sites::find(what, &land, &mut Work::default()));
                assert!(sites.len() > 5, "only {} sites", sites.len());
                // crests have to be known well
                let known = |s: &Site| (1..3).all(|k| land.weight(k, s.at[0], s.at[1]) > 0.99);
                sites.retain(|s| what != What::Crest || known(s));
                assert!(sites.len() >= many, "no site on finer ground");
                out.extend(sites.iter().take(many).map(|s| There::new(&land, &sites::finer(*s, &land), each)));
            }
            for kind in Kind::ALL {
                let many = out.iter().flat_map(|h: &There| &h.tracks).filter(|t| t.kind == Some(kind)).count();
                assert!(many > 1, "{kind:?} works only {many} times of 4");
            }
            out
        })
    }

    #[test]
    fn nobody_flies_into_the_ground_or_a_rock() {
        for here in some() {
            for t in &here.tracks {
                let n = (t.long() / 0.05) as usize;
                for p in (0..n).map(|i| t.at(i as f32 * 0.05)) {
                    let height = p.height as f32;
                    let floor = |p: [f32; 2]| here.land.floor(p[0], p[1]);
                    let above = height - floor(p.spot());
                    assert!(above > (0.35 * p.up).max(0.004), "{:?}: {above} m above the ground, not {}", t.kind, p.up);
                    // and none beside the eye
                    let beside = (0..8).map(|k| ahead(p.spot(), k as f32 * 45., 1.));
                    let hits = beside.filter(|q| floor(*q) - here.land.height(q[0], q[1]) > 0.5 && floor(*q) > height);
                    assert!(p.up < 1. || hits.count() == 0, "{:?}: into a rock at {p:?}", t.kind);
                }
            }
        }
    }

    #[test]
    fn nobody_gets_dizzy() {
        for t in some().iter().flat_map(|s| &s.tracks) {
            assert!((25. ..90.).contains(&t.long()), "{:?} takes {} s", t.kind, t.long());
            assert!((0. ..t.long()).contains(&t.heart));
            let (dt, n) = (0.1, (t.long() / 0.1) as usize - 1);
            for i in 1..n {
                let [a, b, c] = [i - 1, i, i + 1].map(|i| t.at(i as f32 * dt));
                let turns = (c.to - b.to).abs().max((c.pitch - b.pitch).abs()) / dt;
                assert!(turns < 14., "{:?} turns by {turns} degrees a second after {} s", t.kind, i as f32 * dt);
                let jerk = ((c.to - 2. * b.to + a.to).abs() + (c.pitch - 2. * b.pitch + a.pitch).abs()) / dt / dt;
                assert!(jerk < 8., "{:?} jerks by {jerk} after {} s", t.kind, i as f32 * dt);
                // how fast what is under the eye goes by, against how high it is
                let fast = far(b.spot(), c.spot()).hypot(c.height as f32 - b.height as f32) / dt / (b.up + 0.05);
                assert!(
                    fast < 9.,
                    "{:?} goes by {fast} heights a second after {} s {b:?} {c:?}",
                    t.kind,
                    i as f32 * dt
                );
            }
        }
    }

    /// Close to the grains the way from one picture to the next must not change by more than a pixel shows.
    #[test]
    fn nobody_trembles_over_the_grains() {
        let mut worst = 0f64;
        for t in some().iter().flat_map(|s| &s.tracks).filter(|t| matches!(t.kind, Some(Kind::Down | Kind::Up))) {
            let all: Vec<Point> = (0..(t.long() * 60.) as usize).map(|i| t.at(i as f32 / 60.)).collect();
            for w in all.windows(3).filter(|w| w[1].up < 0.05) {
                let leap = |f: fn(&Point) -> f64| f(&w[0]) - 2. * f(&w[1]) + f(&w[2]);
                let leaps = leap(|p| p.at[0]).hypot(leap(|p| p.at[1])).hypot(leap(|p| p.height));
                worst = worst.max(leaps / f64::from(w[1].up));
            }
        }
        println!("{worst}");
        assert!((1e-9..4e-4).contains(&worst), "it leaps by {worst} of its height");
    }

    /// Airplanes go straight on, at one height and one speed, and the higher, the faster. Nothing on the way comes near them.
    #[test]
    fn airplanes_keep_their_height() {
        let mut fastest = vec![];
        for here in some() {
            let chart = here.chart();
            let planes = [Kind::Far, Kind::High, Kind::Border, Kind::Across].map(Some);
            for t in here.tracks.iter().filter(|t| planes.contains(&t.kind)) {
                let all: Vec<Point> = (0..t.long() as usize).map(|i| t.at(i as f32)).collect();
                let (from, to) = (all[0], all[all.len() - 1]);
                let (goes, long) = (way(from.spot(), to.spot()), far(from.spot(), to.spot()));
                let fast = long / (all.len() - 1) as f32;
                for (i, p) in all.iter().enumerate() {
                    assert!(
                        (p.height as f32 - from.height as f32).abs() < 0.05,
                        "{:?} goes up and down: {p:?}",
                        t.kind
                    );
                    let there = ahead(from.spot(), goes, fast * i as f32);
                    assert!(far(there, p.spot()) < 0.1, "{:?} does not go straight on: {p:?}, not {there:?}", t.kind);
                    assert!(p.height as f32 - chart.floor(p.spot()) > 6., "{:?} is too low: {p:?}", t.kind);
                }
                let mean = all.iter().map(|p| p.height as f32 - chart.floor(p.spot())).sum::<f32>() / all.len() as f32;
                assert!((7. ..50.).contains(&fast) && (0.08..0.75).contains(&(fast / mean)), "{fast} m/s, {mean} m up");
                fastest.push((mean, fast));
            }
        }
        fastest.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(fastest.len() > 5 && fastest[0].1 * 1.3 < fastest[fastest.len() - 1].1, "{fastest:?}");
    }

    /// Whoever comes over a crest does not go down behind it, but the land does.
    #[test]
    fn crests_are_followed_by_air() {
        let chart = some()[0].chart();
        for t in some()[0].tracks.iter().filter(|t| t.kind == Some(Kind::Over)) {
            let [edge, end] = [t.at(t.heart), t.at(t.long())];
            assert!((edge.height as f32 - chart.high(edge.spot())) < 6., "{edge:?} is not close to the crest");
            assert!((end.height as f32 - edge.height as f32).abs() < 6., "from {edge:?} to {end:?}");
        }
    }

    /// Whoever goes to the rocks sees some.
    #[test]
    fn rocks_are_in_view() {
        for here in some() {
            let chart = here.chart();
            for t in &here.tracks {
                let n = t.long() as usize;
                let many = match t.kind {
                    Some(Kind::Rocks) => {
                        let seen = |i: usize| chart.stones().any(|o| chart.seen(&t.at(i as f32), o) > 0.3);
                        (0..n).filter(|i| seen(*i)).count()
                    }
                    Some(Kind::Round) => (0..n).filter(|i| chart.glance(&t.at(*i as f32)).rock > 0.08).count(),
                    Some(Kind::Pass | Kind::Wall | Kind::Rise) => {
                        // some of these look out over the land at the end
                        2 * (0..n).filter(|i| chart.glance(&t.at(*i as f32)).rock > 0.12).count()
                    }
                    _ => continue,
                };
                assert!(many * 10 > n * 6, "{:?}: rocks for {many} of {n} s", t.kind);
            }
        }
    }

    /// Whoever flies toward a low sun has it in the picture, also in a wide one, which does not reach up far.
    #[test]
    fn the_sun_ahead_is_in_the_picture() {
        let chart = some()[0].chart();
        for size in [[1080., 2340.], [1920., 1080.]] {
            let (mut all, mut seen) = (0, 0);
            for t in some()[0].tracks.iter().filter(|t| !matches!(t.kind, Some(Kind::Down | Kind::Up))) {
                let lamp = Lamp::new(16.9, 0.);
                let lit = now(light(t, &chart, &lamp, size, [9., 0., 0.], &mut Work::default()));
                let lens = t.tilted(lit.tilt).lens(t.heart, [0.; 2], size);
                let to = lamp.to[1].atan2(lamp.to[0]).to_degrees();
                let sun = lamp.turned(lit.from - to).to;
                let deep = crate::lens::dot(sun, lens.ahead);
                let up = crate::lens::dot(sun, lens.above) / deep / lens.half[1];
                all += 1;
                seen += i32::from(deep > 0. && up.abs() < 0.95);
            }
            println!("{size:?}: in {seen} of {all}");
            assert!(seen * 10 > all * 8);
        }
    }

    /// The light comes from where one wants it, and is as good there as it says.
    #[test]
    fn light_comes_from_where_it_should() {
        let chart = some()[0].chart();
        let (lamp, size) = (Lamp::new(16.9, 0.), [1080., 2340.]);
        for t in &some()[0].tracks {
            for (k, ways) in LIGHTS.iter().enumerate() {
                let mut fresh = [0.; LIGHTS.len()];
                fresh[k] = 9.;
                let lit = now(light(t, &chart, &lamp, size, fresh, &mut Work::default()));
                let off = (lit.from - t.at(t.heart).to + 540.).rem_euclid(360.) - 180.;
                assert!(lit.light == k && ways.iter().any(|by| (off - by).abs() < 0.1), "{off} for {k}");
                let worth = now(judge(&t.tilted(lit.tilt), &chart, &lamp, size, &[off], &mut Work::default()))[0];
                assert!((worth - lit.worth).abs() < 0.01, "{:?}: {worth}, not {}", t.kind, lit.worth);
            }
        }
    }
}

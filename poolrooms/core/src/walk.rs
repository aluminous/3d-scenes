//! Whoever wanders through the maze: walks on its floors, up steps and down into the water, swims where that is deep, and climbs
//! out again at any edge.

use crate::math::*;
use crate::path::footing;
use crate::solid::stack;
use crate::tiles::*;

/// What one walks on.
pub trait Ground {
    /// The solid tiles of a column, a bit for each (see [`stack`]).
    fn column(&self, x: i32, z: i32) -> u128;
}

/// Follows a line through the maze, for `far` tiles at most. Tells `see` of every column on the way. Returns how far away something
/// solid is, if there is anything.
pub fn march(ground: &dyn Ground, from: V3, way: V3, far: f64, mut see: impl FnMut([i32; 2])) -> Option<f64> {
    let mut t = 0.;
    while t < far {
        let p = add(from, mul(way, t + 1e-5));
        let [x, z] = [p[0], p[2]].map(|v| v.floor() as i32);
        see([x, z]);
        let end = |i: usize, n: i32| match way[i] {
            v if v > 1e-9 => (f64::from(n + 1) - from[i]) / v,
            v if v < -1e-9 => (f64::from(n) - from[i]) / v,
            _ => f64::MAX,
        };
        let next = end(0, x).min(end(2, z)).min(far).max(t + 1e-4);
        let (a, b) = (from[1] + way[1] * t, from[1] + way[1] * next);
        let hit = ground.column(x, z) & stack(a.min(b).floor() as i32, a.max(b).floor() as i32 + 1);
        if hit != 0 {
            // the floor or the ceiling of this column, or its side
            let inside = hit & stack(a.floor() as i32, a.floor() as i32 + 1) != 0;
            let y = match way[1] > 0. {
                true => f64::from(hit.trailing_zeros() as i32 + LOW),
                false => f64::from(128 - hit.leading_zeros() as i32 + LOW),
            };
            return Some(if inside { t } else { (y - from[1]) / way[1] });
        }
        t = next;
    }
    None
}

/// How high the eyes are above the feet.
pub const EYE: f64 = 10.8;
/// Half as wide as one is, and how high.
const WIDE: f64 = 2.;
const TALL: f64 = 12.4;
/// The same for their feet.
const FEET: f64 = 0.9;
/// How high up one steps: usually, and out of the water, which carries one.
const STEP: f64 = 2.3;
const LIFT: f64 = 3.3;
/// From deep water one climbs onto whatever is no higher than this.
const LEDGE: f64 = 2.2;
/// How high the eyes of somebody are who slides on their back.
const LYING: f64 = 2.;
/// How far a step goes, and how much farther for every tile a second that one is faster: steps get longer rather than hurried.
const PACES: [f64; 2] = [5.6, 0.15];
/// Where the feet are while one swims.
const AFLOAT: f64 = -8.9;
/// How fast one falls, for every second.
const FALL: f64 = 65.;

/// Up to where something may be to step onto it.
fn reach(feet: f64) -> f64 {
    match feet {
        f if f < -2.5 => LEDGE,
        f if f < 0. => f + LIFT,
        f => f + STEP,
    }
}
/// Whatever stands in the way of somebody whose feet are at this height.
fn blocks(feet: f64) -> u128 {
    stack(reach(feet).floor() as i32, (feet.max(AFLOAT) + TALL).ceil() as i32)
}
/// The edges that they have to climb onto, as they are too high for a step.
fn ledges(feet: f64) -> u128 {
    stack((feet + STEP).floor() as i32, reach(feet).floor() as i32)
}

/// The columns that a disc touches.
fn under([x, z]: [f64; 2], r: f64) -> impl Iterator<Item = [i32; 2]> {
    let [a, b, c, d] = [x - r, x + r, z - r, z + r].map(|v| v.floor() as i32);
    (c..=d).flat_map(move |j| (a..=b).map(move |i| [i, j])).filter(move |&[i, j]| {
        let off = |p: f64, n: i32| p - clamp(p, f64::from(n), f64::from(n + 1));
        off(x, i).hypot(off(z, j)) < r
    })
}

/// The floor under somebody at a place whose feet are at this height, or what can be stepped onto from there.
pub fn floor(ground: &dyn Ground, at: [f64; 2], feet: f64) -> f64 {
    let below = stack(LOW, (reach(feet) + 1e-6).floor() as i32);
    let tops = under(at, FEET).map(|[x, z]| 128 - (ground.column(x, z) & below).leading_zeros() as i32);
    f64::from(tops.max().unwrap_or(0) + LOW)
}

/// Whether nothing is in the way of somebody whose feet are at this height.
fn fits(ground: &dyn Ground, at: [f64; 2], feet: f64) -> bool {
    under(at, WIDE - 0.05).all(|[x, z]| ground.column(x, z) & blocks(feet) == 0)
}
/// Whether somebody can be there: how high their feet are then.
pub fn stands(ground: &dyn Ground, at: [f64; 2], from: f64) -> Option<f64> {
    let feet = floor(ground, at, from).max(AFLOAT);
    // what is too high for a step only looks like a floor, as far up as one reaches
    let firm = feet <= from || floor(ground, at, feet) == feet;
    (firm && fits(ground, at, feet)).then_some(feet)
}
/// Whether somebody gets from one place to another one beside it: how high their feet are there.
pub fn walks(ground: &dyn Ground, from: [f64; 2], feet: f64, to: [f64; 2]) -> Option<f64> {
    stands(ground, to, feet).filter(|there| passes(ground, from, feet, to, *there))
}
/// Whether nothing is in the way between two places beside each other where somebody can be with their feet at these heights.
pub fn passes(ground: &dyn Ground, from: [f64; 2], feet: f64, to: [f64; 2], there: f64) -> bool {
    let on = |t: f64| [0, 1].map(|k| mix(from[k], to[k], t));
    if there == feet {
        // at most the corner of a pool
        return floor(ground, on(0.5), feet).max(AFLOAT) == feet;
    }
    // Until one is down a step, one is as high as before, and until one is up, one cannot step onto what is still higher. So something
    // may be in the way that is not at either end.
    let mut high = feet;
    (1..=4).all(|i| {
        let at = on(f64::from(i) / 4.);
        let up = floor(ground, at, high).max(high);
        let free = fits(ground, at, high) && (up == high || fits(ground, at, up));
        high = up;
        free
    })
}

pub struct Body {
    /// Where the feet are.
    pub at: V3,
    /// Along x and z, in tiles a second.
    pub speed: [f64; 2],
    fall: f64,
    /// How high the eyes are. They follow the feet softly.
    eyes: f64,
    /// Steps taken so far, and seconds spent in water.
    pub steps: f64,
    swum: f64,
    /// How hard one hit the water with this step, if so.
    pub splash: f64,
    /// How far one lies on one's back: 0 for somebody who stands or swims.
    lies: f64,
}

impl Body {
    /// Somebody who stands at a place, as high as the floor below `eye` is, or beside it if something is in their way.
    pub fn at(ground: &dyn Ground, eye: V3) -> Self {
        let (place, high) = ([eye[0], eye[2]], eye[1] - EYE);
        let free = clear(ground, place, blocks(high), WIDE);
        let free = Some(free).filter(|p| stands(ground, *p, high).is_some());
        let [x, z] = free.or_else(|| footing(ground, place, high)).unwrap_or(place);
        let feet = floor(ground, [x, z], high).max(AFLOAT);
        let at = [x, feet, z];
        Self {
            at,
            speed: [0.; 2],
            fall: 0.,
            eyes: eye[1].max(feet + EYE - 1.),
            steps: 0.,
            swum: 0.,
            splash: 0.,
            lies: 0.,
        }
    }
    /// Somebody who comes out of a slide with their eyes here.
    pub fn flung(eye: V3, speed: V3) -> Self {
        let at = [eye[0], eye[1] - LYING, eye[2]];
        let speeds = (speed[1], [speed[0], speed[2]]);
        Self { at, speed: speeds.1, fall: speeds.0, eyes: eye[1], steps: 0., swum: 0., splash: 0., lies: 1. }
    }
    pub fn eye(&self) -> V3 {
        // a little up and down with every step, and with the water
        let pace = (self.speed[0].hypot(self.speed[1]) / 9.).min(1.2);
        let wet = self.depth();
        let step = (self.steps * TAU).cos() * 0.11 * pace * (1. - wet) * (1. - self.lies);
        let wave = ((self.swum * 1.9).sin() * 0.22 + (self.swum * 1.23).sin() * 0.12) * wet;
        [self.at[0], self.eyes + step + wave, self.at[2]]
    }
    /// 0 on dry floors, 1 where one swims.
    pub fn depth(&self) -> f64 {
        sstep(0., AFLOAT, self.at[1])
    }
    /// Whether nothing holds the feet.
    pub fn falls(&self) -> bool {
        (self.fall < -8. || self.lies > 0.9) && self.at[1] > 0.
    }

    /// Goes on for `dt` seconds. `want`: how fast one would like to go along x and z, on dry ground.
    pub fn step(&mut self, ground: &dyn Ground, want: [f64; 2], dt: f64) {
        // water slows one down, and so does climbing
        let climbs = if self.lies > 0. { 0. } else { sstep(2., 8., self.at[1] + EYE - self.eyes) };
        let slow = mix(1., 0.55, self.depth()) * (1. - 0.75 * climbs);
        let grip = match self.lies {
            l if self.falls() => mix(0.8, 0.1, l),
            l => mix(mix(9., 3., self.depth()), 4.2, l),
        };
        for (is, to) in self.speed.iter_mut().zip(want) {
            *is += (to * slow - *is) * (1. - (-dt * grip).exp());
        }
        let far = self.speed[0].hypot(self.speed[1]) * dt;
        let parts = (far / 0.7).ceil().max(1.);
        for _ in 0..parts as i32 {
            let to = [0, 1].map(|i| self.at[i * 2] + self.speed[i] * dt / parts);
            let free = clear(ground, to, blocks(self.at[1]), WIDE);
            let free = beside_ledges(ground, free, self.at[1], want);
            let floor = floor(ground, free, self.at[1]);
            if self.lies > 0.2 && floor > self.at[1] + 1. {
                // whoever comes flying does not get hold of the edge of a pool
                self.speed = [0.; 2];
                break;
            }
            (self.at[0], self.at[2]) = (free[0], free[1]);
            // steps are climbed at once, only the eyes take their time
            if floor > self.at[1] {
                (self.at[1], self.fall) = (floor, 0.);
            }
        }
        self.sink(floor(ground, [self.at[0], self.at[2]], self.at[1]), dt);

        // whoever has landed gets up
        if !self.falls() {
            self.lies *= (-dt * 1.7).exp();
            self.lies = if self.lies < 0.01 { 0. } else { self.lies };
        }
        // what one sees goes up steps softly, and out of the water with some effort
        let to = (self.at[1] + mix(EYE, LYING, self.lies) - self.eyes) * (1. - (-dt * 10.).exp());
        self.eyes = (self.eyes + clamp(to, -60. * dt, 15. * dt)).max(1.4);
        let pace = self.speed[0].hypot(self.speed[1]);
        self.steps += pace * dt / (PACES[0] + PACES[1] * pace);
        self.swum += dt;
    }

    /// Down to the floor, or as deep as one goes under.
    fn sink(&mut self, floor: f64, dt: f64) {
        self.splash = 0.;
        let was = self.at[1];
        for _ in 0..4 {
            let dt = dt / 4.;
            // short steps down are taken as steps
            if self.at[1] - floor < 2.1 && self.at[1] >= 0. && self.fall > -6. {
                self.at[1] = floor.max(self.at[1] - 20. * dt);
                continue;
            }
            let y = self.at[1];
            // water carries whoever is deep enough in it
            let pull = if y < 0. { clamp((AFLOAT - y) / -AFLOAT, -1., 1.) } else { -1. };
            self.fall += pull * FALL * dt;
            if y < 0. {
                self.fall *= (-dt * 5.).exp();
            }
            self.at[1] = y + self.fall * dt;
            if self.at[1] <= floor {
                (self.at[1], self.fall) = (floor, 0.);
            }
        }
        if was >= 0. && self.at[1] < 0. {
            self.splash = (-self.fall / 20.).min(1.6);
        }
    }
}

/// Where somebody is who touches the edge of a pool from within: still there if they want to climb out, and otherwise beside it.
fn beside_ledges(ground: &dyn Ground, at: [f64; 2], feet: f64, want: [f64; 2]) -> [f64; 2] {
    let off = clear(ground, at, ledges(feet), FEET + 0.01);
    let way = [off[0] - at[0], off[1] - at[1]];
    let towards = -(want[0] * way[0] + want[1] * way[1]);
    let climbs = towards > 0.25 * want[0].hypot(want[1]) * way[0].hypot(way[1]);
    if off == at || climbs || !fits(ground, off, feet) {
        at
    } else {
        off
    }
}

/// The nearest place so far away from all walls. `walls`: the tiles of a column that make it one.
fn clear(ground: &dyn Ground, mut p: [f64; 2], walls: u128, wide: f64) -> [f64; 2] {
    for _ in 0..6 {
        // the nearest tile first: then the others along the same wall are far enough away
        let mut near = (wide - 1e-6, [0.; 2]);
        for [x, z] in under(p, wide) {
            if ground.column(x, z) & walls == 0 {
                continue;
            }
            let off = |p: f64, n: i32| p - clamp(p, f64::from(n), f64::from(n + 1));
            let mut way = [off(p[0], x), off(p[1], z)];
            let mut far = way[0].hypot(way[1]);
            if far < 1e-9 {
                // in the middle of one: out by the nearest side
                let [a, b] = [p[0] - f64::from(x) - 0.5, p[1] - f64::from(z) - 0.5];
                way = if a.abs() > b.abs() { [a.signum(), 0.] } else { [0., b.signum()] };
                far = -0.5;
            } else {
                way = way.map(|v| v / far);
            }
            if far < near.0 {
                near = (far, way);
            }
        }
        if near.1 == [0.; 2] {
            break;
        }
        for i in 0..2 {
            p[i] += near.1[i] * (wide - near.0);
        }
    }
    p
}

/// The maze without a graphics card: chunks are built when somebody asks for them.
#[cfg(test)]
pub mod testing {
    use super::*;
    use crate::near::Maze as _;
    use crate::{maze::Maze, solid::Solid};
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;

    pub struct Land<'a> {
        pub maze: &'a Maze,
        chunks: RefCell<HashMap<[i32; 2], Rc<Solid>>>,
    }
    impl<'a> Land<'a> {
        pub fn new(maze: &'a Maze) -> Self {
            Self { maze, chunks: RefCell::default() }
        }
    }
    impl Ground for Land<'_> {
        fn column(&self, x: i32, z: i32) -> u128 {
            let at = [x, z].map(|n| n.div_euclid(CHUNK));
            if let Some(c) = self.chunks.borrow().get(&at) {
                return c.column(x, z);
            }
            let solid = Rc::new(self.maze.build(at).solid);
            self.chunks.borrow_mut().insert(at, solid.clone());
            solid.column(x, z)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hall with a pool from x 20 to 40, steps into it at x 20 to 24, and a wall at x 60.
    struct Hall;
    impl Ground for Hall {
        fn column(&self, x: i32, _: i32) -> u128 {
            let top = match x {
                20..=21 => -1,
                22..=23 => -3,
                24..=39 => -14,
                60.. => 40,
                _ => 1,
            };
            stack(LOW, top)
        }
    }

    fn walk(body: &mut Body, want: [f64; 2], seconds: f64) -> f64 {
        let mut low = f64::MAX;
        for _ in 0..(seconds * 60.) as i32 {
            body.step(&Hall, want, 1. / 60.);
            low = low.min(body.eye()[1]);
        }
        low
    }

    /// The eyes go up and down calmly, and whoever runs does not do so with every short step.
    #[test]
    fn steps_are_unhurried() {
        for (pace, least, most) in [(5.4, 0.75, 0.95), (9.5, 1.2, 1.45), (20.9, 2.1, 2.5)] {
            let mut body = Body::at(&Hall, [0., 1. + EYE, 0.]);
            walk(&mut body, [-pace, 0.], 3.);
            let (mut was, mut up, mut tops) = (body.eye()[1], true, 0);
            for _ in 0..20 * 60 {
                body.step(&Hall, [-pace, 0.], 1. / 60.);
                let now = body.eye()[1];
                tops += i32::from(up && now < was);
                (up, was) = (now > was, now);
            }
            let often = f64::from(tops) / 20.;
            println!("{pace} tiles a second: {often} times a second");
            assert!((least..most).contains(&often), "{often} times a second at {pace}");
        }
    }

    #[test]
    fn one_walks_into_the_water_swims_and_climbs_out() {
        let mut body = Body::at(&Hall, [5., 12., 0.5]);
        assert_eq!(body.at[1], 1.);
        walk(&mut body, [8., 0.], 3.);
        assert!(body.at[0] > 22. && body.at[1] < -2., "{:?}", body.at);
        let low = walk(&mut body, [8., 0.], 2.);
        assert!((AFLOAT - body.at[1]).abs() < 1.5 && low > 1., "{:?} {low}", body.at);
        walk(&mut body, [8., 0.], 5.);
        assert!(body.at[0] > 40. && body.at[1] == 1., "{:?}", body.at);
        walk(&mut body, [8., 1.], 6.);
        // at the wall one stops, and slides along it
        assert!((body.at[0] - 58.).abs() < 1e-3 && body.at[2] > 3., "{:?}", body.at);
        assert!((body.eye()[1] - 11.8).abs() < 0.3);
    }

    /// Nobody gets onto the edge of a pool just because they swim along it.
    #[test]
    fn one_climbs_out_only_where_one_wants_to() {
        let mut body = Body::at(&Hall, [36., 1.9, 0.5]);
        assert_eq!(body.at[1], AFLOAT);
        walk(&mut body, [1., 8.], 8.);
        assert!((body.at[0] - 40. + FEET).abs() < 0.02 && body.at[2] > 25. && body.at[1] < -8., "{:?}", body.at);
        walk(&mut body, [4., 8.], 1.);
        assert!(body.at[0] > 40. && body.at[1] == 1., "{:?}", body.at);
    }

    #[test]
    fn whoever_falls_into_deep_water_comes_up_again() {
        // out of a slide that ends over it
        let mut body = Body::flung([24., 6., 0.5], [22., -5., 0.]);
        let (mut splash, mut low, mut was) = (0f64, f64::MAX, body.eye()[1]);
        for _ in 0..300 {
            body.step(&Hall, [0.; 2], 1. / 60.);
            splash = splash.max(body.splash);
            let y = body.eye()[1];
            assert!((y - was).abs() < 0.8, "from {was} to {y}");
            (low, was) = (low.min(y), y);
        }
        assert!(splash > 0.5 && (1. ..1.8).contains(&low), "{splash} {low}");
        assert!((body.at[1] - AFLOAT).abs() < 0.2, "{:?}", body.at);
        assert!((32. ..38.1).contains(&body.at[0]), "{:?}", body.at);
        // even much too fast one does not get over the edge
        let mut body = Body::flung([26., 6., 0.5], [45., -5., 0.]);
        walk(&mut body, [0.; 2], 5.);
        assert!((34. ..38.1).contains(&body.at[0]) && body.at[1] < -8., "{:?}", body.at);
    }
}

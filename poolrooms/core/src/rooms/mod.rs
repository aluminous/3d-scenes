//! The rooms of the maze. Each kind is designed by hand and takes whatever size and openings the plan gives it.
//!
//! Openings always lie in the middle of a cell, so in a room's own directions their middles are at 6, 22, 38 and so on: the lanes.
//! Between two lanes, at 14, 30, 46 and so on, there is never one: these are the piers, and columns stand there.
//! `v` points away from the opening one comes in by.

pub mod doors;
mod finds;
mod halls;
mod large;
mod slides;
mod small;
mod streets;

use crate::chance::Chance;
use crate::finish::*;
use crate::math::*;
use crate::maze::{Form, Kind, Mood, Room, Style, VAULT};
use crate::site::{Frame, Site, Works, BORE};
use crate::tiles::*;

/// Where steps lead down on all sides, lamps are in the front of the one that is so high: its middle is 5 tiles below the water.
const FRONT_LIT: i32 = -6;
/// How high the eyes are above the floor.
pub const EYE: f64 = 10.8;
/// From one lane to the next, and where the first lane and the first pier are.
pub const STEP: i32 = CELL;
pub const LANE: i32 = 6;
pub const PIER: i32 = 14;

/// How far a view may turn aside, so that no pillar stands in the middle of it.
const ASIDE: [f64; 7] = [0., 0.12, -0.12, 0.24, -0.24, 0.36, -0.36];

/// An opening in a wall of a room.
#[derive(Clone, Copy, Debug)]
pub struct Gap {
    /// 0: in front, at `v` 0, 1: to the right, 2: at the back, 3: to the left.
    pub side: usize,
    /// From where to where along the wall.
    pub at: [i32; 2],
    pub form: Form,
}

/// A room to be built.
pub struct Plot<'a> {
    pub s: Site<'a>,
    pub kind: Kind,
    pub style: Style,
    /// Inside, along `u` and `v`.
    pub w: i32,
    pub d: i32,
    pub tall: i32,
    /// Where one walks.
    pub floor: i32,
    pub mood: Mood,
    pub gaps: Vec<Gap>,
    pub chance: Chance,
    /// The same for all parts of a street.
    pub street: Chance,
    /// The colours of its lamps: those in the ceiling, and those under water.
    pub electric: u8,
    pub wet_lamp: u8,
    /// What stands in the way of a view: where, and half of how thick it is.
    posts: Vec<([f64; 2], f64)>,
    /// Where slides pass as high up as eyes are.
    tubes: Vec<[f64; 2]>,
    /// How far all walls stand out into the room.
    rim: f64,
    /// Where there is water, about, and whether somebody has left something there.
    waters: Vec<[i32; 4]>,
    finds: Chance,
}

/// Where the front of a room is: a quarter turn, and whether it is mirrored.
fn front(room: &Room, gaps: &[Gap], main: Option<usize>) -> i32 {
    let [w, d] = room.size();
    match room.kind {
        // these run along their longer side
        Kind::Street | Kind::Canal | Kind::Showers | Kind::Baths => i32::from(w > d) * 3,
        Kind::Basin | Kind::Arcades | Kind::Cistern | Kind::Columns => i32::from(w > d) * 3 + 2 * (room.seed & 1),
        // a slide begins or ends at a wall where there is room for it: if one shoots out of it, or walks up to it, at the far end of
        // a room, and if there are several, where most of them fit
        Kind::Landing | Kind::Slides | Kind::Chute => {
            let [x0, z0, x1, z1] = room.inside();
            let sides = [x1 - x0, z1 - z0];
            let fits = |side: usize, at: i32| match room.kind {
                Kind::Chute => slides::fits(gaps, sides, side, at),
                _ => clear(gaps, side, at - 8, at + 8),
            };
            let free = |side: usize| lanes(sides[side % 2]).filter(|&at| fits(side, at)).count();
            let best = |&side: &usize| match (room.kind, free(side)) {
                (Kind::Slides, free) => (free, 0, 0),
                (_, free) => (free.min(1), sides[1 - side % 2], free),
            };
            (0..4).max_by_key(best).unwrap_or(2) as i32 + 2
        }
        _ => main.map_or(0, |i| gaps[i].side as i32),
    }
}

/// The middles of the lanes along something this long.
fn lanes(long: i32) -> impl Iterator<Item = i32> {
    (0..(long + WALL) / STEP).map(|i| LANE + i * STEP)
}
/// Whether there is no opening in a wall from `a` to `b`.
fn clear(gaps: &[Gap], side: usize, a: i32, b: i32) -> bool {
    !gaps.iter().any(|g| g.side == side && g.at[0] < b + 1 && g.at[1] > a - 1)
}

impl<'a> Plot<'a> {
    /// `gaps`: in the directions of the maze, side 0 at the lower z, 1 at the higher x. `main`: which one leads to the street.
    pub fn new(works: &'a mut Works, room: &Room, gaps: &[Gap], main: Option<usize>, street: Chance) -> Self {
        let turn = front(room, gaps, main).rem_euclid(4);
        let (frame, [w, d]) = Frame::of(room.inside(), turn, false);
        let plain = room.inside();
        let sides = [plain[2] - plain[0], plain[3] - plain[1]];
        let gaps = gaps
            .iter()
            .map(|g| {
                // along the walls of the maze the higher end comes first on two of the sides, once the room is turned
                let side = (g.side as i32 - turn).rem_euclid(4) as usize;
                let long = sides[g.side % 2];
                let turned = |s: usize| s >= 2;
                let at = if turned(side) != turned(g.side) { [long - g.at[1], long - g.at[0]] } else { g.at };
                Gap { side, at, ..*g }
            })
            .collect();
        let floor = if room.wet { WADE } else { DECK };
        let mut street = street;
        let electric = if street.yes(0.5) { COLD } else { WARM };
        let wet_lamp = match room.mood {
            Mood::Glow | Mood::Dark => {
                street.weigh(&[(LAMP_GREEN, 5.), (LAMP, 3.), (LAMP_BLUE, 2.), (LAMP_WARM, 0.8), (LAMP_RED, 0.25)])
            }
            _ => LAMP,
        };
        Self {
            s: works.site(frame, room.paint),
            kind: room.kind,
            style: room.style,
            w,
            d,
            tall: room.tall,
            floor,
            mood: room.mood,
            gaps,
            chance: Chance::at(room.seed as u32 as u64, &[1]),
            street,
            electric,
            wet_lamp,
            posts: Vec::new(),
            tubes: Vec::new(),
            rim: 0.,
            waters: Vec::new(),
            finds: Chance::at(room.seed as u32 as u64, &[2]),
        }
    }

    pub fn build(mut self) {
        match self.kind {
            Kind::Street => self.street(),
            Kind::Canal => self.canal(),
            Kind::Nook => self.nook(),
            Kind::Well => self.well(),
            Kind::Showers => self.showers(),
            Kind::Stairs => self.stairs(),
            Kind::Alcoves => self.alcoves(),
            Kind::Shallow => self.shallow(),
            Kind::Benches => self.benches(),
            Kind::Plunge => self.plunge(),
            Kind::Ring => self.ring(),
            Kind::Steps => self.steps(),
            Kind::Baths => self.baths(),
            Kind::Bridge => self.bridge(),
            Kind::Islands => self.islands(),
            Kind::Pillars => self.pillars(),
            Kind::DarkPool => self.dark_pool(),
            Kind::Sunroom => self.sunroom(),
            Kind::Landing => self.landing(),
            Kind::Chute => self.chute(),
            Kind::Columns => self.hall_of_columns(),
            Kind::Basin => self.basin(),
            Kind::Rotunda => self.rotunda(),
            Kind::Terraces => self.terraces(),
            Kind::Slides => self.slides(),
            Kind::Cistern => self.cistern(),
            Kind::Squares => self.squares(),
            Kind::Court => self.court(),
            Kind::Arcades => self.arcades(),
        }
        if self.floor < 0 {
            self.waters.push([2, 2, self.w - 2, self.d - 2]);
        }
        self.finds();
    }

    // ---- what most rooms have ----

    /// The room itself.
    fn shell(&mut self) {
        self.s.carve([0, self.floor, 0], [self.w, self.tall, self.d]);
    }
    /// Something below the floor that is full of water.
    fn pool(&mut self, [u0, v0, u1, v1]: [i32; 4], deep: i32) {
        self.s.carve([u0, -deep, v0], [u1, self.floor, v1]);
        self.waters.push([u0, v0, u1, v1]);
    }
    /// The same if it is round.
    fn round_pool(&mut self, at: [f64; 2], r: f64, deep: i32) {
        self.s.pit(at, r, [-deep, self.floor]);
        let [a, b] = [-0.7, 0.7].map(|s| at.map(|c| (c + s * r).round() as i32));
        self.waters.push([a[0], a[1], b[0], b[1]]);
    }
    fn lanes(long: i32) -> impl Iterator<Item = i32> {
        lanes(long)
    }
    fn piers(long: i32) -> impl Iterator<Item = i32> {
        (1..(long + WALL) / STEP).map(|i| PIER + (i - 1) * STEP)
    }
    fn clear(&self, side: usize, a: i32, b: i32) -> bool {
        clear(&self.gaps, side, a, b)
    }
    /// The lane nearest to the middle of a wall where nothing opens within `half` of it.
    fn free_lane(&self, side: usize, half: i32) -> Option<i32> {
        let mid = self.long(side) / 2;
        lanes(self.long(side)).filter(|l| self.clear(side, l - half, l + half)).min_by_key(|l| (l - mid).abs())
    }
    /// Whether something that reaches from `a` to `b` leaves all openings free for whoever comes in.
    fn beside(&self, [a, b]: [[i32; 3]; 2]) -> bool {
        !self.gaps.iter().any(|g| {
            let [c, d] = self.at_wall(g.side, g.at, [0, 6], [0, 1]);
            [0, 2].iter().all(|&i| a[i] < d[i] && c[i] < b[i])
        })
    }
    /// How long a wall is.
    fn long(&self, side: usize) -> i32 {
        [self.w, self.d][side % 2]
    }
    /// A box at a wall: from `a` to `b` along it, `from` to `to` away from it.
    fn at_wall(&self, side: usize, [a, b]: [i32; 2], [from, to]: [i32; 2], [y0, y1]: [i32; 2]) -> [[i32; 3]; 2] {
        match side {
            0 => [[a, y0, from], [b, y1, to]],
            1 => [[self.w - to, y0, a], [self.w - from, y1, b]],
            2 => [[a, y0, self.d - to], [b, y1, self.d - from]],
            _ => [[from, y0, a], [to, y1, b]],
        }
    }

    /// Light from above for a part of the room, as its mood wants it.
    fn above(&mut self, [u0, v0, u1, v1]: [i32; 4]) {
        let (tall, mood) = (self.tall, self.mood);
        let (w, d) = (u1 - u0, v1 - v0);
        match mood {
            Mood::Sun => self.s.skylight([u0, v0], [u1, v1], tall, 6 + w.min(d) / 6, SKY),
            Mood::Day | Mood::Dull => {
                let glow = if mood == Mood::Day { DAY } else { DULL };
                self.s.skylight([u0, v0], [u1, v1], tall, 3, glow);
            }
            Mood::Bright => self.panels([u0, v0, u1, v1], self.electric),
            Mood::Dim => {
                let (u, v) = ((u0 + u1) / 2, (v0 + v1) / 2);
                let long = (w.max(d) / 4).clamp(3, 8);
                let [a, b] = if w > d { [long, 1] } else { [1, long] };
                let glow = self.chance.pick(&[TUBE, STRIP, STRIP]);
                self.s.light([u - a, tall, v - b], [u + a, tall + 1, v + b], glow);
            }
            Mood::Glow | Mood::Dark => {}
        }
    }
    /// Long lamps in the ceiling, side by side.
    fn panels(&mut self, [u0, v0, u1, v1]: [i32; 4], glow: u8) {
        let (w, d, tall) = (u1 - u0, v1 - v0, self.tall);
        // they lie across the shorter side
        let along = w > d;
        let (long, wide) = if along { (w, d) } else { (d, w) };
        let count = ((long + 4) / 8).max(1);
        for i in 0..count {
            let at = (2 * i + 1) * long / (2 * count);
            let (a, b) = (at - 1, at + 1);
            let [from, to] = [(wide / 6).min(4), wide - (wide / 6).min(4)];
            if along {
                self.s.light([u0 + a, tall, v0 + from], [u0 + b, tall + 1, v0 + to], glow);
            } else {
                self.s.light([u0 + from, tall, v0 + a], [u0 + to, tall + 1, v0 + b], glow);
            }
        }
    }
    /// Lamps in the walls of a pool, no deeper than 5 tiles below the water. They shine towards its middle. `steps`: at which side of
    /// it steps lead down, if there are any, and how far they go.
    fn lamps(&mut self, [u0, v0, u1, v1]: [i32; 4], deep: i32, steps: Option<(usize, i32)>) {
        let often = match self.mood {
            Mood::Glow => 1.,
            Mood::Dim | Mood::Dark => 0.6,
            _ => 0.3,
        };
        if !self.chance.yes(often) {
            return;
        }
        let glow = self.wet_lamp;
        let y = -f64::from((deep - 2).clamp(2, 5));
        let along_u = u1 - u0 >= v1 - v0;
        let (mut a, mut b) = if along_u { (u0, u1) } else { (v0, v1) };
        let walls = if along_u { [0, 2] } else { [3, 1] };
        let hidden = steps.and_then(|(side, _)| walls.iter().position(|w| *w == side));
        match steps {
            Some((0 | 3, far)) if hidden.is_none() => a += far,
            Some((_, far)) if hidden.is_none() => b -= far,
            _ => {}
        }
        let count = ((b - a) / 14).max(1);
        for i in 0..count {
            let at = f64::from(a) + (f64::from(i) + 0.5) * f64::from(b - a) / f64::from(count);
            // now on one side, now on the other, unless one of them is behind the steps
            let far = hidden.map_or(i % 2 == 1, |wall| wall == 0);
            let (place, way) = match (along_u, far) {
                (true, false) => ([at, y, f64::from(v0)], [0., 0., 1.]),
                (true, true) => ([at, y, f64::from(v1)], [0., 0., -1.]),
                (false, false) => ([f64::from(u0), y, at], [1., 0., 0.]),
                (false, true) => ([f64::from(u1), y, at], [-1., 0., 0.]),
            };
            self.s.lamp(place, way, 0.9, glow);
        }
    }
    /// A window in a wall that glows. It is set back by a tile. `ys`: from where to where it goes up.
    fn window(&mut self, side: usize, at: [i32; 2], ys: [i32; 2], glow: u8) {
        if !self.clear(side, at[0], at[1]) {
            return;
        }
        let [a, b] = self.at_wall(side, at, [-1, 0], ys);
        self.s.carve(a, b);
        let [a, b] = self.at_wall(side, at, [-2, -1], ys);
        self.s.light(a, b, glow);
    }
    /// What shines through windows here.
    fn pane(&self) -> u8 {
        match self.mood {
            Mood::Sun => SKY,
            Mood::Day => PANE,
            Mood::Dull | Mood::Bright => DULL,
            _ => EVENING,
        }
    }
    /// A bench along a wall, wherever no opening is.
    fn bench(&mut self, side: usize) {
        let long = self.long(side);
        let floor = self.floor;
        let mut from = 1;
        while from < long - 1 {
            let mut to = from;
            while to < long - 1 && self.clear(side, to, to + 1) {
                to += 1;
            }
            if to - from >= 6 {
                let [a, b] = self.at_wall(side, [from, to], [0, 3], [floor - 1, floor.max(0) + 3]);
                self.s.fill(a, b);
            }
            from = to + 1;
        }
    }
    /// A round column.
    fn post(&mut self, at: [f64; 2], r: f64, ys: [i32; 2]) {
        self.posts.push((at, r));
        self.s.column(at, r, ys, Role::Wall);
    }
    /// A square one, `half` tiles to either side.
    fn pillar(&mut self, [u, v]: [i32; 2], half: i32, [y0, y1]: [i32; 2]) {
        self.posts.push(([u, v].map(f64::from), f64::from(half) * 1.2));
        self.s.fill([u - half, y0, v - half], [u + half, y1, v + half]);
    }
    /// A good place for a picture: from somewhere on the floor towards something. If something stands right in front of the eye, it
    /// steps aside.
    fn look(&mut self, eye: [f64; 2], to: V3, fov: f64, worth: f64) {
        self.aim(eye, to, &[0.], fov, worth);
    }
    /// The same, but one may also turn aside, by one of these angles.
    fn aim(&mut self, eye: [f64; 2], to: V3, turns: &[f64], fov: f64, worth: f64) {
        let steps = (0..81).map(|i| [f64::from(i % 9 - 4), f64::from(i / 9 - 4)].map(|n| n * 1.5));
        let places = steps.map(|[a, b]| ([eye[0] + a, eye[1] + b], a.hypot(b)));
        let inside = |[u, v]: [f64; 2]| {
            let ([w, d], near) = ([self.w, self.d].map(f64::from), 1.8 + self.rim);
            (near..w - near).contains(&u) && (near..d - near).contains(&v)
        };
        let turned = |[u, v]: [f64; 2], by: f64| {
            let ([a, b], (sin, cos)) = ([to[0] - u, to[2] - v], by.sin_cos());
            [u + cos * a - sin * b, to[1], v + sin * a + cos * b]
        };
        let best = places
            .filter(|(p, _)| inside(*p))
            .flat_map(|(p, off)| turns.iter().map(move |&by| (p, by, off * 0.02 + by.abs() * 0.2)))
            .map(|(p, by, cost)| (p, turned(p, by), cost))
            .map(|(p, to, cost)| (p, to, self.hidden(p, [to[0], to[2]]) + cost))
            .min_by(|a, b| a.2.total_cmp(&b.2));
        let ([u, v], to) = best.map_or((eye, to), |b| (b.0, b.1));
        self.s.spot([u, f64::from(self.floor) + EYE, v], to, fov, worth);
    }
    /// A picture of the whole room, from one of its ends or, if it is wide, from a corner. `y`: how high one looks.
    fn view(&mut self, y: f64, fov: f64, worth: f64) {
        let [w, d] = [self.w, self.d].map(f64::from);
        let far = self.chance.yes(0.5);
        let end = |long: f64, near: f64| if far { [long - near, 0.] } else { [near, long] };
        let (eye, to) = match (w < 14., d < 14.) {
            (_, true) if w > d => {
                let [a, b] = end(w, 1.9);
                ([a, d / 2.], [b, d / 2. + 0.6])
            }
            (true, _) => {
                let [a, b] = end(d, 1.9);
                ([w / 2., a], [w / 2. + 0.6, b])
            }
            _ => {
                let near = 3.2 + self.rim;
                let u = if far { [w - near, w * 0.38] } else { [near, w * 0.62] };
                let v = if self.chance.yes(0.5) { [d - near, d * 0.36] } else { [near, d * 0.64] };
                ([u[0], v[0]], [u[1], v[1]])
            }
        };
        // a pillar may stand in the picture, but not in the middle of it
        self.aim(eye, [to[0], y, to[1]], &ASIDE, fov, worth);
    }
    /// How much the posts nearby hide of a view: 100 or more where nobody can stand.
    fn hidden(&self, eye: [f64; 2], to: [f64; 2]) -> f64 {
        // right beside a slide there is nothing else to see
        if self.tubes.iter().any(|at| (at[0] - eye[0]).hypot(at[1] - eye[1]) < BORE + 2.) {
            return 100.;
        }
        let way = [to[0] - eye[0], to[1] - eye[1]];
        let long = way[0].hypot(way[1]).max(1e-6);
        let sum = self.posts.iter().map(|(at, r)| {
            let p = [at[0] - eye[0], at[1] - eye[1]];
            let far = p[0].hypot(p[1]);
            if far < r + 1.5 {
                return 100.;
            }
            let aside = ((p[0] * way[0] + p[1] * way[1]) / (far * long)).clamp(-1., 1.).acos();
            // how wide it seems, and how near the middle of the picture it stands
            let wide = (r / far).asin();
            let middle = (1. - (aside - wide).max(0.) / 0.75).max(0.);
            wide * wide * 4. * (middle + 2. * middle.powi(6))
        });
        sum.sum()
    }
    /// The middle of the room.
    fn mid(&self) -> [f64; 2] {
        [f64::from(self.w) / 2., f64::from(self.d) / 2.]
    }
}

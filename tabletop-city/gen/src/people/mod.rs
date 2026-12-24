//! People: where they walk, how they cross, what they wear.
//!
//! They walk in groups of one to three along the lines of `Ways`, and each line knows who is on it. Only those near the
//! camera move, the nearer the more often. All of them keep their places in single precision.

mod clothes;
mod crossing;
mod groups;
mod lines;
mod obstacles;
mod shapes;
mod view;
mod walker;

pub use shapes::*;
pub use view::PeopleSets;

use crate::draw::*;
use crate::prelude::*;
use crate::roads::*;
use crate::street::Kit;
use crate::traffic::Traffic;
use crate::walks::*;
use clothes::{Look, LOOKS};
use groups::GROUPS;
use lines::Line;
use walker::{Tick, Town, Walker};

/// How far away people are still drawn, and half the height of the view at a distance of 1 for which this holds. With a
/// longer lens they are drawn from further away.
const REACH: f64 = 800.0;
const LENS: f64 = 0.2493;

/// Somebody who sits or stands about.
#[derive(Clone, Copy, Debug)]
pub struct Folk {
    pub p: P3,
    /// heading on the plan
    pub h: P2,
    /// see `Figure`: -1 and below for those who sit
    pub gait: f64,
    /// number of their clothes
    pub look: usize,
    pub size: f64,
}

pub struct People {
    /// number of groups that walk
    pub n: usize,
    /// number of all people
    pub figures: usize,
    pub sets: PeopleSets,
    lines: Vec<Line>,
    walkers: Vec<Walker>,
    folk: Vec<Folk>,
    looks: Vec<Look>,
    /// what people do next is up to chance
    rng: Rng,
    /// numbers of the lines near the camera, and where the camera was when they were looked up
    active: Vec<usize>,
    woke: P3,
    /// how far away people are drawn
    reach: f64,
    frame: usize,
}

fn wide<const N: usize>(v: [f32; N]) -> [f64; N] {
    v.map(f64::from)
}
fn narrow<const N: usize>(v: [f64; N]) -> [f32; N] {
    v.map(|v| v as f32)
}

impl People {
    /// `share` is the part of the usual number of people.
    pub fn new(city: &City, cx: &Ctx, ways: &Ways, kit: &Kit, share: f64, seed: f64) -> Self {
        step!("makePeople", Self::of(Vec::new(), Vec::new(), Vec::new(), Vec::new(), Rng::new(seed)));
        let mut rng = Rng::new(seed + 303.0);
        let mut lines: Vec<Line> = ways.w.iter().map(Line::new).collect();
        let starts = lines::populate(&mut lines, ways, cx, share);
        let looks = (0..LOOKS).map(|_| Look::new(&mut rng)).collect();
        let mut walkers = Vec::with_capacity(starts.len());
        for (a, line) in starts.into_iter().enumerate() {
            walkers.push(Walker::new(a, line, &lines, ways, &mut rng));
            lines[line].people.push(a);
        }
        obstacles::set_out(&mut lines, city, ways, kit);
        Self::of(lines, walkers, kit.folk.clone(), looks, rng)
    }
    fn of(lines: Vec<Line>, walkers: Vec<Walker>, folk: Vec<Folk>, looks: Vec<Look>, rng: Rng) -> Self {
        Self {
            n: walkers.len(),
            figures: folk.len() + walkers.iter().map(|w| GROUPS[w.group].members.len()).sum::<usize>(),
            sets: PeopleSets::new(),
            active: Vec::with_capacity(lines.len()),
            woke: [f64::INFINITY; 3],
            reach: 0.0,
            frame: 0,
            lines,
            walkers,
            folk,
            looks,
            rng,
        }
    }

    /// Lets `dt` seconds pass and lists all who are in view.
    pub fn update(&mut self, net: &RoadNet, ways: &Ways, traffic: &mut Traffic, eye: &Eye, dt: f64) {
        let moved: f64 = eye.p.iter().zip(&self.woke).map(|(a, b)| (a - b).abs()).sum();
        if self.frame.is_multiple_of(12) || moved > 50.0 {
            self.woke = eye.p;
            self.reach = REACH * LENS / tan(eye.fov * PI / 360.0);
            self.wake(net, ways, traffic);
        }
        self.frame = self.frame.wrapping_add(1);
        self.sets.restart();
        for i in 0..self.active.len() {
            let w = self.active[i];
            let line = &mut self.lines[w];
            let (middle, radius) = (wide(line.middle), line.radius as f64);
            let d = distance(middle, eye.p) - radius;
            let seen = d < self.reach && !eye.misses(middle, radius);
            line.due = (line.due as f64 + dt) as f32;
            if self.frame.wrapping_add(w).is_multiple_of(frames(seen, d)) && line.due > 0.0 {
                let tick = Tick::new((line.due as f64).min(0.25));
                line.due = 0.0;
                self.step(w, &tick, net, ways, traffic);
            }
            if seen {
                for &a in &self.lines[w].people {
                    self.sets.add_walker(&self.walkers[a], &self.looks, eye, self.reach);
                }
            }
        }
        for f in &self.folk {
            self.sets.add_folk(f, &self.looks, eye, self.reach);
        }
    }
    /// Lets time pass for the people of one line. From the last to the first, for some may leave the line.
    fn step(&mut self, line: usize, tick: &Tick, net: &RoadNet, ways: &Ways, traffic: &mut Traffic) {
        for i in (0..self.lines[line].people.len()).rev() {
            let a = self.lines[line].people[i];
            let mut town = Town { lines: &self.lines, ways, net, traffic: &mut *traffic, rng: &mut self.rng };
            if self.walkers[a].step(&mut town, tick) {
                self.leave(a, line);
                self.enter(a);
            }
        }
    }
    /// Wakes the lines near the camera and lets the others rest. Nobody stays on the road there.
    fn wake(&mut self, net: &RoadNet, ways: &Ways, traffic: &mut Traffic) {
        self.active.clear();
        for w in 0..self.lines.len() {
            let line = &mut self.lines[w];
            let near = self.reach + line.radius as f64 + if line.live { 40.0 } else { 0.0 };
            let was = line.live;
            line.live = distance(wide(line.middle), self.woke) < near;
            if line.live {
                self.active.push(w);
                if !was {
                    line.due = 0.0;
                }
            } else if was {
                for i in (0..line.people.len()).rev() {
                    let a = self.lines[w].people[i];
                    let mut town = Town { lines: &self.lines, ways, net, traffic: &mut *traffic, rng: &mut self.rng };
                    if self.walkers[a].finish(&mut town) {
                        self.leave(a, w);
                        self.enter(a);
                    }
                }
            }
        }
    }
    /// Takes somebody from the list of a line. The last one there takes the free place.
    fn leave(&mut self, a: usize, line: usize) {
        let (slot, people) = (self.walkers[a].slot, &mut self.lines[line].people);
        people.swap_remove(slot);
        if let Some(&b) = people.get(slot) {
            self.walkers[b].slot = slot;
        }
    }
    /// Puts somebody on the list of its line.
    fn enter(&mut self, a: usize) {
        let walker = &mut self.walkers[a];
        let people = &mut self.lines[walker.line].people;
        walker.slot = people.len();
        people.push(a);
    }
}

/// The people of a line move once in so many frames, the further away the less often.
fn frames(seen: bool, d: f64) -> usize {
    if !seen {
        6
    } else if d < 190.0 {
        1
    } else if d < 420.0 {
        2
    } else {
        4
    }
}
fn distance(a: P3, b: P3) -> f64 {
    hypot3(a[0] - b[0], a[1] - b[1], a[2] - b[2])
}

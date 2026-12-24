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
/// People on a crossing still count as people of the line that they come from. They get this far away from the ball
/// round it.
const CROSSING: f64 = 32.0;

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
    /// numbers of the lines in view
    seen: Vec<usize>,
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
            seen: Vec::with_capacity(lines.len()),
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
        self.seen.clear();
        for i in 0..self.active.len() {
            let w = self.active[i];
            let line = &mut self.lines[w];
            let (middle, radius) = (wide(line.middle), line.radius as f64);
            let d = dist3(middle, eye.p) - radius;
            let seen = d < self.reach && !eye.misses(middle, radius + CROSSING);
            line.due = (line.due as f64 + dt) as f32;
            if self.frame.wrapping_add(w).is_multiple_of(frames(seen, d)) && line.due > 0.0 {
                let tick = Tick::new((line.due as f64).min(0.25));
                line.due = 0.0;
                self.each(w, net, ways, traffic, |walker, town| walker.step(town, &tick));
            }
            if seen {
                self.seen.push(w);
            }
        }
        self.list(eye);
    }
    /// Lists all who are in view. This comes after all have moved: somebody who changes to another line would be
    /// missing for a moment if that one had been listed before.
    fn list(&mut self, eye: &Eye) {
        self.sets.restart();
        for a in self.seen.iter().flat_map(|&w| &self.lines[w].people) {
            self.sets.add_walker(&self.walkers[*a], &self.looks, eye, self.reach);
        }
        for f in &self.folk {
            self.sets.add_folk(f, &self.looks, eye, self.reach);
        }
    }
    /// Wakes the lines near the camera and lets the others rest. Nobody stays on the road there.
    fn wake(&mut self, net: &RoadNet, ways: &Ways, traffic: &mut Traffic) {
        self.active.clear();
        for w in 0..self.lines.len() {
            let line = &mut self.lines[w];
            let was = line.live;
            let near = self.reach + line.radius as f64 + if was { 40.0 } else { 0.0 };
            line.live = dist3(wide(line.middle), self.woke) < near;
            if line.live {
                self.active.push(w);
            }
            match (was, line.live) {
                (false, true) => line.due = 0.0,
                (true, false) => self.each(w, net, ways, traffic, Walker::finish),
                _ => {}
            }
        }
    }
    /// Lets everybody on a line do something that may bring them to another line. This goes from the last to the first,
    /// because the last one takes the place of those who leave.
    fn each(
        &mut self,
        line: usize,
        net: &RoadNet,
        ways: &Ways,
        traffic: &mut Traffic,
        act: impl Fn(&mut Walker, &mut Town) -> bool,
    ) {
        for i in (0..self.lines[line].people.len()).rev() {
            let a = self.lines[line].people[i];
            let mut town = Town { lines: &self.lines, ways, net, traffic: &mut *traffic, rng: &mut self.rng };
            if act(&mut self.walkers[a], &mut town) {
                self.leave(a, line);
                self.enter(a);
            }
        }
    }
    /// Takes somebody from the list of a line.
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

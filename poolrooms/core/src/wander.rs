//! Somebody who strolls through the maze without a plan: from room to room, rather on to new ones than back, with a stop here and
//! there to look around.

use crate::chance::Chance;
use crate::math::*;
use crate::maze::{Form, Kind, Maze, Mood, Place};
use crate::path::{find, footing, Route, Taste};
use crate::site::Slide;
use crate::stage::Light;
use crate::walk::{Body, Ground};

/// How fast they stroll, in tiles a second.
const PACE: f64 = 5.4;
/// How many rooms they remember.
const MEMORY: usize = 60;

/// Where the eyes turn to, softly.
#[derive(Clone, Copy, Debug, Default)]
pub struct Gaze {
    pub turn: f64,
    pub up: f64,
    spin: [f64; 2],
}
impl Gaze {
    pub fn new(turn: f64, up: f64) -> Self {
        Self { turn, up, spin: [0.; 2] }
    }
    /// Turns towards a direction. `haste`: how quickly, about 1 for somebody who has time.
    pub fn follow(&mut self, turn: f64, up: f64, haste: f64, dt: f64) {
        let pull = 3.2 * haste * haste;
        let off = [turn_between(self.turn, turn), up - self.up];
        for (spin, off) in self.spin.iter_mut().zip(off) {
            // like a weight on a spring that hardly swings
            *spin += (clamp(off, -0.8, 0.8) * pull - *spin * 2. * pull.sqrt()) * dt;
        }
        self.turn += self.spin[0] * dt;
        self.up += self.spin[1] * dt;
    }
}

/// What they do when they get to the end of their way.
#[derive(Clone, Copy, Debug)]
struct Stop {
    look: V3,
    seconds: f64,
}

pub struct Wander {
    chance: Chance,
    route: Route,
    /// The room that the route leads to, and those before it, the last one last.
    to: Option<Place>,
    seen: Vec<Place>,
    stop: Option<Stop>,
    /// The slide that the route leads to.
    slide: Option<Slide>,
    pub gaze: Gaze,
    /// Seconds since this began, seconds without getting on, and where that was.
    time: f64,
    still: f64,
    was: [f64; 2],
    /// Whether they go into the water where there is a way around.
    taste: Taste,
    /// Which rooms they would rather see.
    pub light: Light,
}

impl Wander {
    pub fn new(seed: u64, turn: f64, up: f64) -> Self {
        Self {
            chance: Chance::at(seed, &[31]),
            route: Route::default(),
            to: None,
            seen: Vec::new(),
            stop: None,
            slide: None,
            gaze: Gaze::new(turn, up),
            time: 0.,
            still: 0.,
            was: [0.; 2],
            taste: Taste { wade: 0.2, swim: 3. },
            light: Light::Any,
        }
    }
    /// Stays for some seconds to look at something.
    pub fn rest(&mut self, look: V3, seconds: f64) {
        self.stop = Some(Stop { look, seconds });
    }
    /// Begins anew from wherever they are.
    pub fn forget(&mut self) {
        (self.route, self.to, self.stop, self.slide) = (Route::default(), None, None, None);
    }
    /// The slide in front of which they stand now, if they mean to take it.
    pub fn slides(&mut self) -> Option<Slide> {
        self.slide.take_if(|_| self.stop.is_none() && self.route.left() < 1.5)
    }

    /// Where to go for the next `dt` seconds: along x and z, in tiles a second. Turns `gaze`, too.
    pub fn step(&mut self, maze: &Maze, ground: &dyn Ground, body: &Body, dt: f64) -> [f64; 2] {
        self.time += dt;
        let at = [body.at[0], body.at[2]];
        self.route.pass(at);
        let left = self.route.left();
        if left < 16. && self.stop.is_none() && self.slide.is_none() && !body.falls() {
            self.plan(maze, ground, body);
        }
        // whoever gets nowhere tries something else
        if (at[0] - self.was[0]).hypot(at[1] - self.was[1]) > 1.5 {
            (self.was, self.still) = (at, 0.);
        }
        self.still += dt;
        if self.still > 14. {
            self.still = 0.;
            self.forget();
        }

        let left = self.route.left();
        if left < 1.5 {
            if let Some(stop) = &mut self.stop {
                self.still = 0.;
                stop.seconds -= dt;
                let look = turns(sub(stop.look, body.eye()));
                // looks around a little
                let more = [(self.time * 0.31).sin() * 0.16, (self.time * 0.23).sin() * 0.05];
                self.gaze.follow(look[0] + more[0], look[1] + more[1], 0.75, dt);
                if stop.seconds < 0. {
                    self.stop = None;
                }
                return [0.; 2];
            }
        }
        let Some(next) = self.route.ahead(4.) else { return [0.; 2] };
        let far = self.route.ahead(24.).unwrap_or(next);
        // the eyes are ahead of the feet, and wander, too
        let eye = body.eye();
        let mut look = turns([far[0] - eye[0], 0., far[1] - eye[2]]);
        if (far[0] - eye[0]).hypot(far[1] - eye[2]) < 3. {
            look[0] = self.gaze.turn;
        }
        if let (Some(stop), true) = (&self.stop, left < 14.) {
            look = turns(sub(stop.look, eye));
        }
        let more =
            [(self.time * 0.37).sin() * 0.2 + (self.time * 0.13).sin() * 0.14, (self.time * 0.19).sin() * 0.09 - 0.05];
        self.gaze.follow(look[0] + more[0], look[1] + more[1], 1., dt);

        let way = [next[0] - at[0], next[1] - at[1]];
        let long = way[0].hypot(way[1]);
        if long < 0.3 {
            return [0.; 2];
        }
        // slower towards the end, and while the eyes are elsewhere
        let turned = turn_between(self.gaze.turn, turns([way[0], 0., way[1]])[0]).abs();
        let pace = PACE
            * mix(1., 0.45, sstep(0.7, 1.9, turned))
            * if self.stop.is_some() { clamp(left / 5., 0.25, 1.) } else { 1. };
        way.map(|v| v / long * pace)
    }

    /// Makes up their mind where to go next.
    fn plan(&mut self, maze: &Maze, ground: &dyn Ground, body: &Body) {
        let end = self.route.end().unwrap_or([body.at[0], body.at[2]]);
        let feet = crate::walk::floor(ground, end, body.at[1].max(1.)).max(-8.9);
        let from = [end[0], feet, end[1]];
        let Some(here) = maze.room_at(end).or(self.to) else { return };
        self.to = Some(here);
        let new = self.seen.last() != Some(&here);
        if new {
            let known = self.seen.contains(&here);
            self.seen.push(here);
            if self.seen.len() > MEMORY {
                self.seen.remove(0);
            }
            // some like it wet
            self.taste.swim = self.chance.weigh(&[(3., 5.), (0.5, 1.2)]);
            if self.slide(maze, ground, here, from) || !known && self.visit(maze, ground, here, from) {
                return;
            }
        }
        self.leave(maze, ground, here, from);
    }

    /// To a good place in this room, to look at it for a while. Returns whether there is one.
    fn visit(&mut self, maze: &Maze, ground: &dyn Ground, here: Place, from: V3) -> bool {
        let mut spots = maze.sights(here).spots;
        spots.retain(|s| s.eye[1] < 14.);
        self.chance.shuffle(&mut spots);
        let Some(spot) = spots.first() else { return false };
        if !self.chance.yes(spot.worth * 0.5) {
            return false;
        }
        let Some(to) = footing(ground, [spot.eye[0], spot.eye[2]], 1.) else { return false };
        let Some(way) = find(ground, from, to, self.taste, 5000) else { return false };
        self.route.join(ground, &way, from[1]);
        self.stop = Some(Stop { look: spot.to, seconds: self.chance.between(3.5, 8.) });
        true
    }

    /// To a slide that begins in this room, rather often. Returns whether there is one.
    fn slide(&mut self, maze: &Maze, ground: &dyn Ground, here: Place, from: V3) -> bool {
        let slides = maze.sights(here).slides;
        let Some(slide) = slides.into_iter().find(|s| s.leaves) else { return false };
        if !self.chance.yes(0.6) {
            return false;
        }
        let Some(to) = footing(ground, slide.front(), 1.) else { return false };
        let Some(way) = find(ground, from, to, self.taste, 5000) else { return false };
        self.route.join(ground, &way, from[1]);
        self.stop = Some(Stop { look: slide.way.at(6.).at, seconds: self.chance.between(0.8, 2.) });
        self.slide = Some(slide);
        true
    }

    /// Through one of the doors, best to where they have not been.
    fn leave(&mut self, maze: &Maze, ground: &dyn Ground, here: Place, from: V3) {
        let mut exits = maze.exits(here);
        let before = self.seen.len().checked_sub(2).map(|i| self.seen[i]);
        while !exits.is_empty() {
            let weights: Vec<_> = (0..exits.len())
                .map(|i| {
                    let exit = &exits[i];
                    let plan = maze.plan(exit.to.0);
                    let room = &plan.rooms[exit.to.1];
                    // the longer ago the better
                    let ago = self.seen.iter().rev().position(|p| *p == exit.to);
                    let new = ago.map_or(1., |n| 0.02 + 0.2 * (n as f64 / MEMORY as f64));
                    let back = if Some(exit.to) == before { 0.2 } else { 1. };
                    let much = match room.kind {
                        _ if room.kind == plan.landmark => 3.,
                        Kind::Street | Kind::Canal => 0.8,
                        // a dead end is not worth it every time
                        _ if room.doors < 2 => 0.5,
                        _ => 1.2,
                    };
                    // whoever likes the dark still has to get there
                    let light = 0.15 + self.light.likes(room.mood);
                    let light = if room.mood == Mood::Dark { 0.6 * light } else { light };
                    // one door of several lanes is still one door
                    let lanes = exits.iter().filter(|e| e.to == exit.to && e.out == exit.out).count();
                    let form = if exit.form == Form::Water { 0.8 } else { 1. };
                    (i, new * back * much * light * form / lanes as f64)
                })
                .collect();
            let exit = exits.swap_remove(self.chance.weigh(&weights));
            let to = [0, 1].map(|i| exit.mid[i] + exit.out[i] * 9.);
            let Some(to) = footing(ground, to, 1.) else { continue };
            if let Some(way) = find(ground, from, to, self.taste, 12000) {
                self.route.join(ground, &way, from[1]);
                self.to = Some(exit.to);
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::Level;
    use crate::solid::stack;
    use crate::walk::testing::Land;
    use std::collections::HashSet;

    /// Ten minutes in each of three mazes, without ever getting stuck.
    #[test]
    fn they_get_around() {
        std::thread::scope(|s| {
            for (seed, deep) in [(7, 0), (5, 1), (3, 2)] {
                s.spawn(move || stroll(seed, deep));
            }
        });
    }
    fn stroll(seed: u64, deep: i32) {
        let maze = Maze::new(Level { seed, deep });
        let land = Land::new(&maze);
        let spot = maze.spots([0, 0])[0];
        let mut body = Body::at(&land, spot.eye);
        let mut one = Wander::new(seed, 0., 0.);
        let dt = 1. / 20.;
        let mut rooms = HashSet::new();
        let (mut swum, mut worst, mut slides) = (0., 0f64, 0);
        for _ in 0..(600. / dt) as i32 {
            let want = one.step(&maze, &land, &body, dt);
            body.step(&land, want, dt);
            // they get to the front of slides, and here they turn around again
            slides += i32::from(one.slides().is_some());
            worst = worst.max(one.still);
            let eye = body.eye();
            let tile = eye.map(|v| v.floor() as i32);
            assert!(land.column(tile[0], tile[2]) & stack(tile[1], tile[1] + 1) == 0, "in a wall at {eye:?}");
            rooms.extend(maze.room_at([eye[0], eye[2]]));
            if body.depth() > 0.9 {
                swum += dt;
            }
        }
        println!(
            "maze {seed} {deep}: {} rooms, {slides} slides, {swum:.0} s in deep water, {worst:.1} s without getting on",
            rooms.len()
        );
        assert!(rooms.len() > 25 && worst < 6., "{} rooms, stuck for {worst} s", rooms.len());
    }
}

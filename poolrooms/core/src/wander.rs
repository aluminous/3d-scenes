//! Somebody who strolls through the maze without a plan: from room to room, rather on to new ones than back, with a stop here and
//! there to look around. Every few minutes they feel like going down a slide, and look for the nearest one.

use crate::chance::Chance;
use crate::math::*;
use crate::maze::{Form, Kind, Maze, Mood, Place};
use crate::path::{find, flat, footing, Route, Taste};
use crate::site::{Slide, Works};
use crate::stage::Light;
use crate::walk::{march, Body, Ground};
use std::collections::{HashMap, VecDeque};

/// How fast they stroll, in tiles a second.
const PACE: f64 = 5.4;
/// How many rooms they remember.
const MEMORY: usize = 60;
/// Seconds without a slide until they look for one, and through how many rooms.
const PATIENCE: f64 = 170.;
const SEARCH: usize = 400;
/// For how many seconds they look at something that they notice while they walk.
const GLANCE: f64 = 4.5;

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
    /// The rooms on the way to the next slide, the nearest last, and since when they have not been on one.
    quest: Vec<Place>,
    slid: f64,
    /// Openings to which they have not found any way, from that room, and when to try again if there was none at all.
    shut: Vec<(Place, [f64; 2])>,
    later: f64,
    /// Something nearby that is worth a look, and what they have noticed last, and when.
    pub sees: Option<V3>,
    noticed: Option<(V3, f64)>,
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
            quest: Vec::new(),
            slid: 0.,
            shut: Vec::new(),
            later: 0.,
            sees: None,
            noticed: None,
            gaze: Gaze::new(turn, up),
            time: 0.,
            still: 0.,
            was: [0.; 2],
            taste: Taste { wade: 0.2, swim: 3., dive: 60. },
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
        self.quest.clear();
        self.shut.clear();
        self.later = 0.;
    }
    /// The slide in front of which they stand now, if they mean to take it.
    pub fn slides(&mut self) -> Option<Slide> {
        let slide = self.slide.take_if(|_| self.stop.is_none() && self.route.left() < 1.5)?;
        self.slid = self.time;
        Some(slide)
    }

    /// Where to go for the next `dt` seconds: along x and z, in tiles a second. Turns `gaze`, too.
    pub fn step(&mut self, maze: &Maze, ground: &dyn Ground, body: &Body, dt: f64) -> [f64; 2] {
        self.time += dt;
        let at = flat(body.at);
        self.route.pass(body.at);
        let left = self.route.left();
        if left < 16. && self.stop.is_none() && self.slide.is_none() && !body.falls() && self.time > self.later {
            self.plan(maze, ground, body);
        }
        // whoever gets nowhere tries something else
        if (at[0] - self.was[0]).hypot(at[1] - self.was[1]) > 1.5 {
            (self.was, self.still) = (at, 0.);
        }
        self.still += dt;
        if self.still > 5. {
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
        let Some(next) = self.route.next(ground, body.at) else { return [0.; 2] };
        // the eyes are ahead of the feet, as far as they can see, and wander, too
        let eye = body.eye();
        let seen = |p: &[f64; 2]| {
            let way = [p[0] - eye[0], 0., p[1] - eye[2]];
            march(ground, eye, norm(way), len(way), |_| {}).is_none()
        };
        let ahead = [26., 19., 13., 8.].into_iter().filter_map(|far| self.route.ahead(far)).map(flat);
        let far = ahead.into_iter().find(seen).unwrap_or(next);
        let mut look = turns([far[0] - eye[0], 0., far[1] - eye[2]]);
        if (far[0] - eye[0]).hypot(far[1] - eye[2]) < 3. {
            look[0] = self.gaze.turn;
        }
        if let Some(thing) = self.glance(eye, look[0]) {
            look = turns(sub(thing, eye));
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

    /// What catches their eye for a moment while they walk on, unless it is behind them. `turn`: which way they walk.
    fn glance(&mut self, eye: V3, turn: f64) -> Option<V3> {
        if let Some(thing) = self.sees {
            // it may drift a little
            let new = self.noticed.is_none_or(|(was, _)| len(sub(was, thing)) > 12.);
            let when = if new { self.time } else { self.noticed?.1 };
            self.noticed = Some((thing, when));
        }
        let (thing, when) = self.noticed?;
        let beside = turn_between(turn, turns(sub(thing, eye))[0]).abs();
        (self.time - when < GLANCE && beside < 1.4 && len(sub(thing, eye)) > 7.).then_some(thing)
    }

    /// Makes up their mind where to go next.
    fn plan(&mut self, maze: &Maze, ground: &dyn Ground, body: &Body) {
        let from = self.route.end().unwrap_or(body.at);
        let Some(here) = maze.room_at(flat(from)).or(self.to) else { return };
        self.to = Some(here);
        let new = self.seen.last() != Some(&here);
        if new {
            let known = self.seen.contains(&here);
            self.seen.push(here);
            if self.seen.len() > MEMORY {
                self.seen.remove(0);
            }
            // now and then they like it wet
            self.taste.swim = self.chance.weigh(&[(3., 3.), (0., 1.)]);
            if self.slide(maze, ground, here, from) || !known && self.visit(maze, ground, here, from) {
                return;
            }
        }
        if self.time - self.slid > PATIENCE && self.quest.is_empty() {
            self.quest = seek(maze, here, &self.shut);
        }
        while self.quest.last() == Some(&here) {
            self.quest.pop();
        }
        self.leave(maze, ground, here, from);
    }

    /// To a good place in this room, to look at it for a while. Returns whether there is one.
    fn visit(&mut self, maze: &Maze, ground: &dyn Ground, here: Place, from: V3) -> bool {
        let Works { mut spots, things, .. } = maze.sights(here);
        spots.retain(|s| s.eye[1] < 14.);
        // whoever finds something on the water looks at that: it is what the last picture of a room shows
        let found = things.iter().any(|t| !t.kind.hull().is_empty());
        if !found {
            self.chance.shuffle(&mut spots);
        }
        let Some(spot) = spots.last() else { return false };
        if !self.chance.yes(if found { 0.9 } else { spot.worth * 0.5 }) {
            return false;
        }
        let Some(to) = footing(ground, [spot.eye[0], spot.eye[2]], 1.) else { return false };
        let Some(way) = find(ground, from, to, self.taste, 5000) else { return false };
        self.route.join(ground, &way);
        self.stop = Some(Stop { look: spot.to, seconds: self.chance.between(3.5, 8.) });
        true
    }

    /// To a slide that begins in this room, rather often. Returns whether there is one.
    fn slide(&mut self, maze: &Maze, ground: &dyn Ground, here: Place, from: V3) -> bool {
        let slides = maze.sights(here).slides;
        let Some(slide) = slides.into_iter().find(|s| s.leaves) else { return false };
        // not again at once, but always if they were looking for it
        let often = if self.time - self.slid > PATIENCE { 1. } else { 0.6 * sstep(20., 90., self.time - self.slid) };
        if !self.chance.yes(often) {
            return false;
        }
        let Some(to) = footing(ground, slide.front(), 1.) else { return false };
        let Some(way) = find(ground, from, to, self.taste, 5000) else { return false };
        self.route.join(ground, &way);
        self.stop = Some(Stop { look: slide.way.at(6.).at, seconds: self.chance.between(0.8, 2.) });
        self.slide = Some(slide);
        true
    }

    /// Through one of the doors, best to where they have not been.
    fn leave(&mut self, maze: &Maze, ground: &dyn Ground, here: Place, from: V3) {
        let mut exits = maze.exits(here);
        exits.retain(|e| !self.shut.contains(&(here, e.mid)));
        if let Some(next) = self.quest.last() {
            // to the next room on the way to a slide; whoever has gone astray looks for another way there
            let there: Vec<_> = exits.iter().filter(|e| e.to == *next).copied().collect();
            if there.is_empty() {
                self.quest.clear();
            } else {
                exits = there;
            }
        }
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
            let way = footing(ground, to, 1.).and_then(|to| find(ground, from, to, self.taste, 12000));
            let Some(way) = way else {
                self.shut.push((here, exit.mid));
                if self.shut.len() > MEMORY {
                    self.shut.remove(0);
                }
                continue;
            };
            self.route.join(ground, &way);
            self.to = Some(exit.to);
            return;
        }
        // on another way to the slide, if there is one, and otherwise everything anew in a moment
        if std::mem::take(&mut self.quest).is_empty() {
            self.shut.clear();
            self.later = self.time + 1.;
            // from a bench one may have to jump
            if let Some([x, z]) = footing(ground, flat(from), 1.) {
                self.route.join(ground, &[from, [x, 1., z]]);
            }
        }
    }
}

/// The rooms on the shortest way to one with a slide that leads on, the nearest last. Empty if there is none anywhere near.
/// `shut`: openings that nobody can get to, from which room.
fn seek(maze: &Maze, from: Place, shut: &[(Place, [f64; 2])]) -> Vec<Place> {
    let mut before = HashMap::from([(from, from)]);
    let mut open = VecDeque::from([from]);
    while let Some(here) = open.pop_front() {
        let kind = maze.plan(here.0).rooms[here.1].kind;
        let may = here != from && matches!(kind, Kind::Slides | Kind::Chute);
        if may && maze.sights(here).slides.iter().any(|s| s.leaves) {
            let mut way = vec![here];
            while let Some(room) = way.last().map(|last| before[last]).filter(|room| *room != from) {
                way.push(room);
            }
            return way;
        }
        if before.len() > SEARCH {
            continue;
        }
        for exit in maze.exits(here).into_iter().filter(|e| !shut.contains(&(here, e.mid))) {
            before.entry(exit.to).or_insert_with(|| {
                open.push_back(exit.to);
                here
            });
        }
    }
    vec![]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::Level;
    use crate::solid::stack;
    use crate::walk::testing::Land;
    use std::collections::HashSet;
    use std::time::Instant;

    /// Ten minutes in each of three mazes, without ever getting stuck.
    #[test]
    fn they_get_around() {
        std::thread::scope(|s| {
            for (seed, deep) in [(7, 0), (5, 1), (3, 2)] {
                s.spawn(move || stroll(seed, deep));
            }
        });
    }
    /// Nobody may notice that they look for something: the picture must not stop for it.
    #[test]
    fn slides_are_found_from_everywhere() {
        let maze = Maze::new(Level { seed: 9, deep: 1 });
        let (mut longest, mut slowest) = (0, 0.);
        for block in [[0, 0], [7, -3]] {
            for id in (0..maze.plan(block).rooms.len()).step_by(3) {
                let start = Instant::now();
                let way = seek(&maze, (block, id), &[]);
                slowest = start.elapsed().as_secs_f64().max(slowest);
                longest = longest.max(way.len());
                assert!(!way.is_empty(), "from {block:?} {id}");
            }
        }
        println!("at most {longest} rooms away, found in {:.1} ms at most", slowest * 1e3);
    }
    /// Whether a picture shows hardly anything but near walls: no water, and nothing farther away.
    fn dull(land: &Land, eye: V3, gaze: Gaze) -> bool {
        let ahead = ahead(gaze.turn, gaze.up);
        let right = norm(cross(ahead, [0., 1., 0.]));
        let high = cross(right, ahead);
        let (mut open, mut wet) = (0, 0);
        for i in 0..45 {
            let (x, y) = (f64::from(i % 9 - 4) / 4., f64::from(i / 9 - 2) / 2.);
            let way = norm(add(ahead, add(mul(right, x), mul(high, y * 0.56))));
            let far = march(land, eye, way, 80., |_| {}).unwrap_or(80.);
            open += i32::from(far > 18.);
            wet += i32::from(eye[1] + way[1] * far < -0.5);
        }
        open < 9 && wet < 5
    }
    /// Tells how they spend their time: `cargo test -p poolrooms what_they_see -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn what_they_see() {
        // for how long, since when, and what it was
        type Times = Vec<(f64, f64, String)>;
        let walk = |n: u64| {
            let level = Level { seed: 7 + n, deep: (n % 5) as i32 };
            let maze = Maze::new(level);
            let land = Land::new(&maze);
            let mut body = Body::at(&land, maze.spots([0, 0])[0].eye);
            let mut one = Wander::new(n, 0., 0.);
            let mut all = [Times::new(), Times::new()];
            let mut since: [Option<(f64, String)>; 2] = [None, None];
            for i in 0..20 * 600 {
                let want = one.step(&maze, &land, &body, 0.05);
                body.step(&land, want, 0.05);
                one.slides();
                if i % 5 != 0 {
                    continue;
                }
                let eye = body.eye();
                for (k, is) in [dull(&land, eye, one.gaze), body.at[1] < -3.].into_iter().enumerate() {
                    if !is {
                        all[k].extend(since[k].take().map(|(from, about)| (one.time - from, from, about)));
                    } else if since[k].is_none() {
                        let kind = maze.room_at([eye[0], eye[2]]).map(|(b, id)| maze.plan(b).rooms[id].kind);
                        let to = add(eye, mul(ahead(one.gaze.turn, one.gaze.up), 9.));
                        let [eye, to] = [eye, to].map(|p| p.map(|v| format!("{v:.1}")).join("/"));
                        let does = if one.stop.is_some() && one.route.left() < 1.5 { "stands" } else { "walks" };
                        let about =
                            format!("{does} {kind:?} seed={},level={},eye={eye},to={to}", level.seed, level.deep);
                        since[k] = Some((one.time, about));
                    }
                }
            }
            all
        };
        let all: Vec<[Times; 2]> = std::thread::scope(|s| {
            let runs: Vec<_> = (0..12).map(|n| s.spawn(move || walk(n))).collect();
            runs.into_iter().map(|r| r.join().unwrap()).collect()
        });
        for (k, what) in ["looks at near walls only", "is in deep water"].into_iter().enumerate() {
            let mut times: Vec<_> = all.iter().flat_map(|a| &a[k]).collect();
            times.sort_by(|a, b| b.0.total_cmp(&a.0));
            let share = |least: f64| times.iter().map(|t| t.0).filter(|t| *t >= least).sum::<f64>() / 72.;
            let count = |least: f64| times.iter().filter(|t| t.0 >= least).count();
            println!("{what}: {:.1} % of the time, {} times", share(0.), count(0.));
            println!("  for more than 4 s: {:.1} %, {} times", share(4.), count(4.));
            for (long, from, about) in times.iter().take(24) {
                println!("    {long:.1} s from {from:.0} s: {about}");
            }
        }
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
        assert!((1..6).contains(&slides), "{slides} slides");
    }
}

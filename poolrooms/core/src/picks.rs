//! Chooses places to look at: the good ones of the maze, and never one that is much like those just seen.

use crate::chance::Chance;
use crate::finish::{theme, Theme};
use crate::math::V3;
use crate::maze::{Kind, Level, Maze, Mood, Room, LANDMARKS};
use crate::scene::Eye;
use crate::site::Spot;
use crate::stage::Light;

/// How many blocks to look at before choosing, and how many places there must be to choose from.
const BLOCKS: usize = 3;
const ENOUGH: usize = 6;
/// The great halls are the best to look at, but there is only one of them in a block. So they come up this many times as often.
const HALLS: f64 = 3.5;
/// Pictures come from this many levels, and from blocks no farther away than this.
const LEVELS: i32 = 7;
const FAR: i32 = 60;

/// How many pictures it remembers.
const LAST: usize = 12;

struct Found {
    spot: Spot,
    kind: Kind,
    mood: Mood,
    /// Whether there is a toy in the room.
    toy: bool,
}

pub struct Picks {
    seed: u64,
    chance: Chance,
    /// What somebody would rather see.
    pub light: Light,
    /// The level that is looked at now, and what has been found there so far.
    maze: Option<Maze>,
    found: Vec<Found>,
    looked: usize,
    /// The last pictures, the newest at the end.
    last: Vec<Found>,
}

/// What kind of room a place is in, and how light it is there.
fn room(maze: &Maze, spot: &Spot) -> Option<(Kind, Mood)> {
    let (block, id) = maze.room_at([spot.eye[0], spot.eye[2]])?;
    let room = &maze.plan(block).rooms[id];
    Some((room.kind, room.mood))
}

impl Picks {
    pub fn new(seed: u64, luck: u64) -> Self {
        let chance = Chance::at(luck, &[17]);
        Self { seed, chance, light: Light::Any, maze: None, found: vec![], looked: 0, last: vec![] }
    }

    /// Looks at one more block. Returns the next picture once there is enough to choose from.
    pub fn seek(&mut self) -> Option<(Maze, Eye)> {
        let deep = self.chance.whole(0, LEVELS - 1);
        self.look(deep)
    }
    /// The same at once.
    pub fn any(&mut self) -> (Maze, Eye) {
        let deep = self.chance.whole(0, LEVELS - 1);
        self.on(deep)
    }
    /// Somewhere on this level.
    pub fn on(&mut self, deep: i32) -> (Maze, Eye) {
        (self.maze, self.looked) = (None, 0);
        self.found.clear();
        loop {
            if let Some(there) = self.look(deep) {
                return there;
            }
        }
    }
    /// In one of the great halls of this level.
    pub fn hall(&mut self, deep: i32, hall: Kind) -> Option<(Maze, Eye)> {
        let maze = Maze::new(Level { seed: self.seed, deep });
        for _ in 0..400 {
            let block = [0; 2].map(|_: i32| self.chance.whole(-FAR, FAR));
            if maze.level.landmark(block) != hall {
                continue;
            }
            if let Some(spot) = maze.spots(block).into_iter().find(|s| room(&maze, s).is_some_and(|r| r.0 == hall)) {
                return Some((maze, Eye::looking(spot.eye, spot.to, spot.fov)));
            }
        }
        None
    }
    /// A good place to begin, always the same: the sun shines through the roof onto white and blue columns in a pool.
    pub fn first(&mut self) -> (Maze, Eye) {
        let maze = Maze::new(Level { seed: self.seed, deep: 0 });
        let mut blocks: Vec<_> = (-9..=9).flat_map(|z| (-9..=9).map(move |x| [x, z])).collect();
        blocks.sort_by_key(|[x, z]| x * x + z * z);
        // what the landmark of a block is can be told without a plan, and there are good places in all of them
        let asked = |r: &Room| (r.kind, r.mood, theme(r.paint)) == (Kind::Columns, Mood::Sun, Theme::Cobalt);
        let columns = blocks.iter().filter(|b| maze.level.landmark(**b) == Kind::Columns);
        let block = columns.copied().find(|b| maze.plan(*b).rooms.iter().any(asked)).unwrap_or([0, 0]);
        // the second of them looks across the pool
        let spots = maze.spots(block);
        let mut halls = spots.iter().filter(|s| room(&maze, s).is_some_and(|r| LANDMARKS.contains(&r.0)));
        let Spot { eye, to, fov, .. } = halls.nth(1).unwrap_or(&spots[0]);
        let eye = Eye::looking(*eye, *to, *fov);
        (maze, eye)
    }

    fn look(&mut self, deep: i32) -> Option<(Maze, Eye)> {
        let level = Level { seed: self.seed, deep };
        let maze = self.maze.get_or_insert_with(|| Maze::new(level));
        let block = [0; 2].map(|_: i32| self.chance.whole(-FAR, FAR));
        let works = maze.survey(block);
        let place = |at: V3| maze.room_at([at[0], at[2]]);
        let toys = works.things.iter().filter(|t| !t.kind.hull().is_empty());
        let toys: Vec<_> = toys.map(|t| place(t.at)).collect();
        let spots = works.spots.into_iter().filter_map(|spot| {
            let (kind, mood) = room(maze, &spot)?;
            Some(Found { spot, kind, mood, toy: toys.contains(&place(spot.eye)) })
        });
        let light = self.light;
        self.found.extend(spots.filter(|f| light.likes(f.mood) == 1.));
        self.looked += 1;
        if self.looked < BLOCKS || self.found.len() < ENOUGH {
            return None;
        }
        // the longer ago one has seen the like, the better
        let new = |long: usize, like: &dyn Fn(&Found) -> bool| {
            let ago = self.last.iter().rev().take(long).position(like);
            ago.map_or(1., |n| 0.03 + 0.5 * n as f64 / long as f64)
        };
        let weigh = |(i, f): (usize, &Found)| {
            let hall = if LANDMARKS.contains(&f.kind) { HALLS } else { 1. };
            let toy = if f.toy { new(LAST, &|l| l.toy) } else { 1. };
            let room = new(LAST, &|l| l.kind == f.kind) * new(3, &|l| l.mood == f.mood);
            (i, f.spot.worth.powi(3) * hall * toy * room)
        };
        let weights: Vec<_> = self.found.iter().enumerate().map(weigh).collect();
        let best = self.found.swap_remove(self.chance.weigh(&weights));
        self.found.clear();
        self.looked = 0;
        let Spot { eye, to, fov, .. } = best.spot;
        self.last.push(best);
        self.last.drain(..self.last.len().saturating_sub(LAST));
        Some((self.maze.take()?, Eye::looking(eye, to, fov)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::*;
    use crate::walk::{march, testing::Land};
    use std::collections::HashSet;

    #[test]
    fn pictures_differ() {
        let mut picks = Picks::new(7, 3);
        let mut kinds = Vec::new();
        let mut toys = 0;
        for _ in 0..40 {
            let (maze, eye) = picks.any();
            let (block, id) = maze.room_at([eye.at[0], eye.at[2]]).expect("in a room");
            kinds.push(maze.plan(block).rooms[id].kind);
            toys += usize::from(maze.sights((block, id)).things.iter().any(|t| !t.kind.hull().is_empty()));
        }
        assert!((1..=6).contains(&toys), "toys in {toys} of them");
        assert!(kinds.iter().collect::<HashSet<_>>().len() > 12, "{kinds:?}");
        let twice = kinds.windows(2).filter(|w| w[0] == w[1]).count();
        assert!(twice < 4, "{kinds:?}");
    }

    /// Nobody looks out of a wall, or only at one right in front of them.
    #[test]
    fn there_is_something_to_see_everywhere() {
        let all: Vec<_> = std::thread::scope(|s| {
            let jobs =
                [(7, 0, [0, 0]), (7, 0, [3, 1]), (7, 1, [-5, 2]), (7, 2, [8, 8]), (7, 4, [1, -6]), (7, 5, [-9, 0])];
            let jobs = jobs.map(|(seed, deep, block)| s.spawn(move || views(seed, deep, block)));
            jobs.into_iter().flat_map(|j| j.join().expect("done")).collect()
        });
        let mut bad: Vec<_> = all.iter().filter(|v| v.0 || v.1 > 0.4 || v.2 < 5.).collect();
        bad.sort_by_key(|v| format!("{v:?}"));
        for (wall, near, mid, about) in &bad {
            println!("in a wall {wall}, {:.0} % right in front, half of it nearer than {mid:.0}: {about}", near * 100.);
        }
        assert!(bad.is_empty(), "{} of {}", bad.len(), all.len());
    }
    /// For all places of a block: whether the eye is in a wall, how much of the picture is right in front of it, and how far away the
    /// middle one of all things is that are to be seen.
    fn views(seed: u64, deep: i32, block: [i32; 2]) -> Vec<(bool, f64, f64, String)> {
        let maze = Maze::new(Level { seed, deep });
        let land = Land::new(&maze);
        let view = |spot: Spot| {
            let eye = Eye::looking(spot.eye, spot.to, spot.fov);
            let way = ahead(eye.turn, eye.up);
            let right = norm(cross(way, [0., 1., 0.]));
            let up = cross(right, way);
            let high = (eye.fov / 2.).tan();
            let mut far = Vec::new();
            for (i, j) in (-5..=5).flat_map(|i| (-3..=3).map(move |j| (f64::from(i) / 5.5, f64::from(j) / 3.5))) {
                let ray = add(way, add(mul(right, i * high * 1.6), mul(up, j * high)));
                far.push(march(&land, eye.at, norm(ray), 200., |_| {}).unwrap_or(200.));
            }
            far.sort_by(f64::total_cmp);
            let near = far.iter().filter(|f| **f < 4.5).count() as f64 / far.len() as f64;
            let about = format!("{:?} worth {:.2} at {:.0?} on {deep}", room(&maze, &spot), spot.worth, spot.eye);
            (far[0] < 0.6, near, far[far.len() / 2], about)
        };
        maze.spots(block).into_iter().map(view).collect()
    }

    #[test]
    fn whoever_likes_the_dark_gets_it() {
        for (light, wanted) in [(Light::Dark, true), (Light::Bright, false)] {
            let mut picks = Picks::new(7, 1);
            picks.light = light;
            let dark = |mood| matches!(mood, Mood::Dim | Mood::Glow | Mood::Dark);
            let fits = (0..30).filter(|_| {
                let (maze, eye) = picks.any();
                let (block, id) = maze.room_at([eye.at[0], eye.at[2]]).expect("in a room");
                dark(maze.plan(block).rooms[id].mood) == wanted
            });
            assert_eq!(fits.count(), 30, "{light:?}");
        }
    }

    #[test]
    fn every_hall_can_be_found() {
        let mut picks = Picks::new(7, 5);
        for hall in crate::maze::LANDMARKS {
            for deep in [0, 4] {
                let (maze, eye) = picks.hall(deep, hall).expect("there are many");
                let (block, id) = maze.room_at([eye.at[0], eye.at[2]]).expect("in a room");
                assert_eq!(maze.plan(block).rooms[id].kind, hall);
            }
        }
    }
}

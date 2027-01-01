//! Chooses places to look at: the good ones of the maze, and never one that is much like those just seen.

use crate::chance::Chance;
use crate::maze::{Kind, Level, Maze, Mood, LANDMARKS};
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

struct Found {
    spot: Spot,
    kind: Kind,
    mood: Mood,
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
    /// What the last pictures showed.
    kinds: Vec<Kind>,
    moods: Vec<Mood>,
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
        Self { seed, chance, light: Light::Any, maze: None, found: vec![], looked: 0, kinds: vec![], moods: vec![] }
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
    /// A good place to begin, always the same: columns in a pool that the sun shines into.
    pub fn first(&mut self) -> (Maze, Eye) {
        let maze = Maze::new(Level { seed: self.seed, deep: 0 });
        let mut blocks: Vec<_> = (0..49).map(|i| [i % 7 - 3, i / 7 - 3]).collect();
        blocks.sort_by_key(|[x, z]| x * x + z * z);
        let sunny = |spot: &Spot| room(&maze, spot) == Some((Kind::Columns, Mood::Sun));
        let found = blocks.iter().find_map(|b| maze.spots(*b).into_iter().rev().find(sunny));
        let Spot { eye, to, fov, .. } = found.unwrap_or_else(|| maze.spots([0, 0])[0]);
        (maze, Eye::looking(eye, to, fov))
    }

    fn look(&mut self, deep: i32) -> Option<(Maze, Eye)> {
        let level = Level { seed: self.seed, deep };
        let maze = self.maze.get_or_insert_with(|| Maze::new(level));
        let block = [0; 2].map(|_: i32| self.chance.whole(-FAR, FAR));
        let spots = maze.spots(block).into_iter().filter_map(|spot| {
            let (kind, mood) = room(maze, &spot)?;
            Some(Found { spot, kind, mood })
        });
        let light = self.light;
        self.found.extend(spots.filter(|f| light.likes(f.mood) == 1.));
        self.looked += 1;
        if self.looked < BLOCKS || self.found.len() < ENOUGH {
            return None;
        }
        // the longer ago one has seen the like, the better
        let new = |ago: Option<usize>, long: usize| ago.map_or(1., |n| 0.03 + 0.5 * n as f64 / long as f64);
        let weights: Vec<_> = (0..self.found.len())
            .map(|i| {
                let f = &self.found[i];
                let kind = new(self.kinds.iter().rev().position(|k| *k == f.kind), 12);
                let mood = new(self.moods.iter().rev().position(|m| *m == f.mood), 3);
                let hall = if LANDMARKS.contains(&f.kind) { HALLS } else { 1. };
                (i, f.spot.worth.powi(3) * hall * kind * mood)
            })
            .collect();
        let best = self.found.swap_remove(self.chance.weigh(&weights));
        self.found.clear();
        self.looked = 0;
        self.kinds.push(best.kind);
        self.moods.push(best.mood);
        self.kinds.drain(..self.kinds.len().saturating_sub(12));
        self.moods.drain(..self.moods.len().saturating_sub(3));
        let Spot { eye, to, fov, .. } = best.spot;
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
        for _ in 0..40 {
            let (maze, eye) = picks.any();
            let (block, id) = maze.room_at([eye.at[0], eye.at[2]]).expect("in a room");
            kinds.push(maze.plan(block).rooms[id].kind);
        }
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

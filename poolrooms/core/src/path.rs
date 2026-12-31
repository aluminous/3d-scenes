//! Finds ways through the maze: through the middle of doors, along decks, around the water or right through it.

use crate::math::*;
use crate::walk::{floor, stands, Ground};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// Ways are looked for on a grid as wide as this. The middles of all doors lie on it.
const GRID: i32 = 2;

/// What somebody likes: how much longer a way through water counts, where one can stand and where one has to swim, and how many tiles
/// they would rather go around than get into deep water and out of it again.
#[derive(Clone, Copy, Debug)]
pub struct Taste {
    pub wade: f64,
    pub swim: f64,
    pub dive: f64,
}

struct Node {
    cost: f64,
    from: [i32; 2],
    feet: f64,
    done: bool,
}

fn place([i, j]: [i32; 2]) -> [f64; 2] {
    [i, j].map(|n| f64::from(n * GRID))
}

/// Whether there is something to stand on that is not under deep water.
fn dry(ground: &dyn Ground, at: [f64; 2], feet: f64) -> bool {
    floor(ground, at, feet.max(1.)) > -2.6
}
/// The same, and one does not slip into the water either, walking by.
fn firm(ground: &dyn Ground, at: [f64; 2], feet: f64) -> bool {
    [[0.6, 0.], [-0.6, 0.], [0., 0.6], [0., -0.6]].iter().all(|by| dry(ground, [at[0] + by[0], at[1] + by[1]], feet))
}

/// How much one would rather not be at a place, for every tile.
fn dislike(ground: &dyn Ground, at: [f64; 2], feet: f64, taste: Taste) -> f64 {
    let mut sum = match feet {
        f if f < -2.5 => taste.swim,
        f if f < 0. => taste.wade,
        _ => 0.,
    };
    for [x, z] in [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]] {
        let near = |far: f64| [at[0] + x * far, at[1] + z * far];
        // one keeps away from walls, and from the edge of the water
        for (far, much) in [(2., 0.4), (4., 0.15)] {
            match stands(ground, near(far), feet) {
                None => sum += much,
                Some(f) if feet > 0. && f < -2.5 => sum += much * 0.7,
                _ => {}
            }
        }
    }
    sum
}

/// The nearest place where somebody can stand, dry if there is one, not far from another place.
pub fn footing(ground: &dyn Ground, near: [f64; 2], feet: f64) -> Option<[f64; 2]> {
    let mid = near.map(|v| (v / f64::from(GRID)).round() as i32);
    let around = (-4..=4).flat_map(|j| (-4..=4).map(move |i| [i, j]));
    let place = around.filter_map(|[i, j]| {
        let at = place([mid[0] + i, mid[1] + j]);
        let feet = stands(ground, at, feet)?;
        let far = (at[0] - near[0]).hypot(at[1] - near[1]);
        Some((far + if feet < -2.5 { 8. } else { 0. }, at))
    });
    place.min_by(|a, b| a.0.total_cmp(&b.0)).map(|p| p.1)
}

/// A way from somebody's feet to a place, or None if there is none that is not too long. `most`: how many steps to look at.
pub fn find(ground: &dyn Ground, from: V3, to: [f64; 2], taste: Taste, most: usize) -> Option<Vec<[f64; 2]>> {
    let start = [from[0], from[2]].map(|v| (v / f64::from(GRID)).round() as i32);
    let goal = to.map(|v| (v / f64::from(GRID)).round() as i32);
    let left = |[i, j]: [i32; 2]| {
        let (a, b) = (f64::from((i - goal[0]).abs()), f64::from((j - goal[1]).abs()));
        (a.max(b) + 0.4142 * a.min(b)) * f64::from(GRID)
    };
    let whole = |cost: f64| Reverse((cost * 64.) as i64);
    let mut nodes: HashMap<[i32; 2], Node> = HashMap::new();
    let mut open = BinaryHeap::new();
    nodes.insert(start, Node { cost: 0., from: start, feet: from[1], done: false });
    open.push((whole(left(start)), start));
    let mut looked = 0;
    let mut end = None;
    while let Some((_, at)) = open.pop() {
        let node = nodes.get_mut(&at)?;
        if std::mem::replace(&mut node.done, true) {
            continue;
        }
        if left(at) < 1. {
            end = Some(at);
            break;
        }
        looked += 1;
        if looked > most {
            return None;
        }
        let (cost, feet) = (node.cost, node.feet);
        for [a, b] in [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]] {
            let next = [at[0] + a, at[1] + b];
            if nodes.get(&next).is_some_and(|n| n.done) {
                continue;
            }
            let there = place(next);
            let Some(below) = stands(ground, there, feet) else { continue };
            // one does not jump from one storey to the next
            if feet - below > 14. {
                continue;
            }
            let long = f64::from(GRID) * if a * b == 0 { 1. } else { std::f64::consts::SQRT_2 };
            let climb = if (below - feet).abs() > 2.5 { taste.dive / 2. } else { 0. };
            let cost = cost + long * (1. + dislike(ground, there, below, taste)) + climb;
            if nodes.get(&next).is_none_or(|n| n.cost > cost) {
                nodes.insert(next, Node { cost, from: at, feet: below, done: false });
                open.push((whole(cost + left(next)), next));
            }
        }
    }
    let mut at = end?;
    let mut way = vec![place(at)];
    while at != start {
        at = nodes[&at].from;
        way.push(place(at));
    }
    way.reverse();
    way[0] = [from[0], from[2]];
    Some(way)
}

/// A way that somebody follows.
#[derive(Clone, Debug, Default)]
pub struct Route {
    points: Vec<[f64; 2]>,
    /// How far one has come, in points.
    done: f64,
}

/// How far the points of a route are apart.
const APART: f64 = 1.;

impl Route {
    /// How far it is to the end, in tiles.
    pub fn left(&self) -> f64 {
        ((self.points.len() as f64 - 1. - self.done) * APART).max(0.)
    }
    /// The place so many tiles ahead, or the end.
    pub fn ahead(&self, far: f64) -> Option<[f64; 2]> {
        let last = self.points.len().checked_sub(1)?;
        let at = clamp(self.done + far / APART, 0., last as f64);
        let (i, t) = (at as usize, at.fract());
        let (a, b) = (self.points[i], self.points[(i + 1).min(last)]);
        Some([mix(a[0], b[0], t), mix(a[1], b[1], t)])
    }
    /// Where to walk to from `at`: straight on to a place a little ahead, but not across a corner of the water that the way leads around.
    pub fn next(&self, ground: &dyn Ground, at: [f64; 2], feet: f64) -> Option<[f64; 2]> {
        let clear = |p: &[f64; 2]| {
            let on_the_way = |i: i32| [0, 1].map(|k| mix(at[k], p[k], f64::from(i) / 6.));
            !dry(ground, at, feet) || !dry(ground, *p, feet) || (1..6).all(|i| firm(ground, on_the_way(i), feet))
        };
        [4., 3., 2.].into_iter().filter_map(|far| self.ahead(far)).find(clear).or_else(|| self.ahead(1.))
    }
    pub fn end(&self) -> Option<[f64; 2]> {
        self.points.last().copied()
    }
    /// Somebody is there now. They may have left the route a little.
    pub fn pass(&mut self, at: [f64; 2]) {
        let far = |p: &[f64; 2]| (p[0] - at[0]).powi(2) + (p[1] - at[1]).powi(2);
        let from = self.done as usize;
        let near = self.points.iter().enumerate().skip(from).take(9);
        // points can lie close together after a sharp bend: then the last of them counts
        if let Some((i, _)) = near.min_by_key(|(i, p)| ((far(p).max(0.3) * 256.) as i64, Reverse(*i))) {
            self.done = self.done.max(i as f64);
        }
    }
    /// Goes on along `way`, which begins where the route ends.
    pub fn join(&mut self, ground: &dyn Ground, way: &[[f64; 2]], feet: f64) {
        let mut points: Vec<[f64; 2]> = self.points.drain(..).skip(self.done as usize).collect();
        self.done = 0.;
        // evenly spaced
        let mut rest = 0.;
        points.extend(way.first().filter(|_| points.is_empty()));
        for pair in way.windows(2) {
            let [a, b] = [pair[0], pair[1]];
            let long = (b[0] - a[0]).hypot(b[1] - a[1]);
            let mut at = APART - rest;
            while at <= long {
                points.push([mix(a[0], b[0], at / long), mix(a[1], b[1], at / long)]);
                at += APART;
            }
            rest = long - (at - APART);
        }
        // and round where it can be
        for _ in 0..60 {
            for i in 1..points.len().max(2) - 1 {
                let to = [0, 1].map(|k| points[i][k] * 0.4 + (points[i - 1][k] + points[i + 1][k]) * 0.3);
                let as_dry = dry(ground, to, feet) == dry(ground, points[i], feet);
                let as_firm = firm(ground, to, feet) || !firm(ground, points[i], feet);
                if as_dry && as_firm && stands(ground, to, feet.max(1.)).is_some() {
                    points[i] = to;
                }
            }
        }
        self.points = points;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::{Level, Maze};
    use crate::walk::testing::Land;

    /// Every door, gate and arch can be walked through, and not only by some way around.
    #[test]
    fn ways_lead_from_room_to_room() {
        std::thread::scope(|s| {
            for (seed, deep, block) in [(5, 0, [0, 0]), (7, 0, [0, 0]), (7, 1, [4, -9]), (3, 2, [-1, 0])] {
                s.spawn(move || pass_all(seed, deep, block));
            }
        });
    }
    fn pass_all(seed: u64, deep: i32, block: [i32; 2]) {
        let maze = Maze::new(Level { seed, deep });
        let land = Land::new(&maze);
        let taste = Taste { wade: 0.2, swim: 3., dive: 60. };
        let plan = maze.plan(block);
        let (mut found, mut all) = (0, 0);
        for id in 0..plan.rooms.len() {
            for exit in maze.exits((block, id)) {
                // from one side of the opening to the other
                let [from, to] = [-9., 9.].map(|far| [0, 1].map(|i| exit.mid[i] + exit.out[i] * far));
                let (Some(from), Some(to)) = (footing(&land, from, 1.), footing(&land, to, 1.)) else {
                    panic!("nowhere to stand at {exit:?}")
                };
                all += 1;
                let feet = floor(&land, from, 1.).max(-8.9);
                match find(&land, [from[0], feet, from[1]], to, taste, 900) {
                    Some(way) => {
                        found += 1;
                        // nobody has to swim through an opening, unless there is only water behind it
                        let wet = |p: &[f64; 2]| !dry(&land, *p, 1.);
                        assert!(wet(&from) || wet(&to) || !way.iter().any(wet), "deep water in {exit:?}");
                        let mut route = Route::default();
                        route.join(&land, &way, feet);
                        assert!(route.left() > 8. && route.left() < 160., "{exit:?} {}", route.left());
                    }
                    None => {
                        let room = |(block, id): crate::maze::Place| {
                            let room = &maze.plan(block).rooms[id];
                            format!("{:?} {:?} {:?} tall {}", room.kind, room.style, room.size(), room.tall)
                        };
                        println!("no way from {} to {}: {exit:?}", room((block, id)), room(exit.to));
                    }
                }
            }
        }
        println!("{seed} {deep} {block:?}: {found} of {all} ways");
        assert!(all > 60 && found == all, "{found} of {all}");
    }
}

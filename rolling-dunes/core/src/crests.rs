//! Where the wind blows sand off: pieces of all the crests that have still air behind them.

use crate::land::{Land, Sweep, N};
use crate::lens::V3;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Crest {
    /// Its middle, against the middle of everything, and how long a piece it is.
    at: [f32; 4],
    /// How far above the ground its height is on the way of the wind.
    over: [f32; 4],
    /// How thick, how far, a number of its own, because far away only pieces with a low one are drawn (`smoke.wgsl`),
    /// and how steeply the crest climbs to the left of the wind.
    own: [f32; 4],
}

/// Pieces that lie together, in the order in which they are left out.
struct Tile {
    middle: V3,
    half: V3,
    cell: f32,
    /// Where in the list they begin, and the number by which each is left out.
    first: u32,
    lots: Vec<f32>,
}

pub struct Crests {
    pub all: Vec<Crest>,
    tiles: Vec<Tile>,
    /// After so many meters the widest level begins anew.
    round: f32,
}

/// The air behind a crest stands still up to a line that falls by so much for each meter: 14 degrees.
pub const STILL: f32 = 0.249;
/// Farther than this no blown sand is drawn. `smoke.wgsl` knows this and the next one.
const REACH: f32 = 2000.;
/// A piece stands for so much of a crest, against how far away it is, but not for less than so many meters.
const WIDE: (f32, f32) = (0.004, 0.6);

impl Crests {
    /// `still`: for each level how far above the ground the still air reaches.
    pub fn new(land: &Land, still: &[Sweep], middle: [f32; 2]) -> Self {
        let (mut all, mut tiles) = (vec![], vec![]);
        let w = land.wind;
        for (k, level) in land.levels.iter().enumerate() {
            // tiles of some hundred meters, and smaller ones close by
            let across = [32, 16, 8, 4][k.min(3)];
            let mut lists: Vec<Vec<Crest>> = vec![vec![]; across * across];
            let over = &still[k].over;
            for i in 0..N * N {
                if over[i] > 0. {
                    continue;
                }
                let (x, y) = (i % N, i / N);
                // the next point downwind: does it lie in still air?
                let (a, b) = (x as f32 + w[0] * 1.5, y as f32 + w[1] * 1.5);
                if over[(b.round() as usize % N) * N + a.round() as usize % N] <= 0. {
                    continue;
                }
                let at = [level.corner[0] + x as f32 * level.cell, level.corner[1] + y as f32 * level.cell];
                // finer levels have their own
                if land.levels[k + 1..].iter().any(|l| l.weight(at[0], at[1]) > 0.5)
                    || k > 0 && level.weight(at[0], at[1]) <= 0.5
                {
                    continue;
                }
                // to where the wind leaves the ground: on the points of the grid they would stand in steps. `c`: so far to
                // the left of it
                let leaves = |c: f32, first: i32, last: i32, step: f32| {
                    let on = |s: f32| {
                        let s = s * level.cell;
                        let c = c * level.cell;
                        (s, land.height(at[0] + w[0] * s - w[1] * c, at[1] + w[1] * s + w[0] * c))
                    };
                    let mut best = (0., f32::MIN);
                    for k in first..=last {
                        let (s, h) = on(k as f32 * step);
                        if h + STILL * s > best.1 + STILL * best.0 {
                            best = (s, h);
                        }
                    }
                    best
                };
                let (s, high) = leaves(0., -2, 6, 0.25);
                // what it blows off lies along the crest. Level, one behind the other, they would look like stairs
                let [right, left] = [-1.5, 1.5].map(|c| leaves(c, -5, 7, 0.5).1);
                let climb = ((left - right) / (3. * level.cell)).clamp(-0.7, 0.7);
                let at = [at[0] + w[0] * s, at[1] + w[1] * s];
                // how long the slope is behind it: small steps do not smoke
                let below = |s: f32| high - land.height(at[0] + w[0] * s, at[1] + w[1] * s);
                let drop = below(12.).max(below(30.) * 0.8);
                let strong = ((drop - 1.) / 6.).clamp(0., 1.);
                if strong <= 0. {
                    continue;
                }
                let lot = ((i as u32).wrapping_mul(0x9e37_79b9) >> 12 & 0xffff) as f32 / 65536.;
                // not the same everywhere, but nearly so for neighbors, or they would look like the teeth of a comb
                let gust = 0.5 + 0.5 * (at[0] * 0.17 + 1.9 * (at[1] * 0.11).sin() + 1.3 * (at[0] * 0.07).sin()).sin();
                let long = 9. + 30. * strong * (0.6 + 0.8 * gust);
                lists[y * across / N * across + x * across / N].push(Crest {
                    at: [at[0] - middle[0], at[1] - middle[1], high, level.cell],
                    over: [0., 1., 2., 3.].map(|t| below(long * t / 3.)),
                    own: [strong, long, lot, climb],
                });
            }
            for mut list in lists.into_iter().filter(|l| !l.is_empty()) {
                list.sort_by(|a, b| a.own[2].total_cmp(&b.own[2]));
                let ends = [0, 1, 2].map(|i| {
                    list.iter().map(|c| c.at[i]).fold([f32::MAX, f32::MIN], |r, v| [r[0].min(v), r[1].max(v)])
                });
                tiles.push(Tile {
                    middle: ends.map(|e| (e[0] + e[1]) / 2.),
                    // and what blows off them
                    half: ends.map(|e| (e[1] - e[0]) / 2. + 45.),
                    cell: level.cell,
                    first: all.len() as u32,
                    lots: list.iter().map(|c| c.own[2]).collect(),
                });
                all.extend(list);
            }
        }
        Self { all, tiles, round: land.levels[0].side() }
    }

    /// Which pieces to draw, as parts of the list. `planes`: the sides of the picture.
    pub fn choose<'a>(&'a self, eye: V3, planes: &'a [V3; 4]) -> impl Iterator<Item = std::ops::Range<u32>> + 'a {
        self.tiles.iter().filter_map(move |t| {
            let mut to = [0, 1, 2].map(|i| t.middle[i] - eye[i]);
            for v in &mut to[..2] {
                // the land goes round, but the finer levels of it are there only once, and small
                *v -= (*v / self.round).round() * self.round;
            }
            let away = |i: usize| (to[i].abs() - t.half[i]).max(0.);
            let far = away(0).hypot(away(1));
            let seen = |n: &V3| (0..3).map(|k| n[k] * to[k] + n[k].abs() * t.half[k]).sum::<f32>() > 0.;
            if far > REACH || !planes.iter().all(seen) {
                return None;
            }
            let share = t.cell / (far * WIDE.0).max(WIDE.1);
            let count = t.lots.partition_point(|lot| *lot < share) as u32;
            (count > 0).then_some(t.first..t.first + count)
        })
    }
}

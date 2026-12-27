//! Where the wind blows sand off: the edges of all dunes with still air behind them, as lines cut into pieces.

use crate::charts::Chart;
use crate::land::{Land, N};
use crate::lens::V3;
use crate::work::Work;
use std::collections::HashMap;
use std::sync::Arc;

/// A piece of an edge. The next one begins where it ends.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Crest {
    /// Its end on the right hand of the wind, against the middle of everything, and how much it smokes there.
    from: [f32; 4],
    /// The same for the end on the left.
    to: [f32; 4],
    /// How far below its middle the ground lies `BEHIND` it.
    below: [f32; 4],
}

/// So many meters behind an edge: there the shadow of the land is looked up for its smoke (`smoke.wgsl`).
const BEHIND: [f32; 4] = [1.5, 6., 20., 55.];

/// Pieces that lie together.
struct Tile {
    middle: V3,
    half: V3,
    /// Where in the list they are.
    pieces: std::ops::Range<u32>,
}

pub struct Crests {
    pub all: Vec<Crest>,
    tiles: Vec<Tile>,
    /// After so many meters the widest level begins anew.
    round: f32,
}

/// The air behind an edge stands still up to a line that falls by so much for each meter: 14 degrees.
pub const STILL: f32 = 0.249;
/// Farther than this no blown sand is drawn (`smoke.wgsl` knows it).
const REACH: f32 = 2000.;
/// How long a piece is in each level of the land, in meters.
const LONG: [f32; 4] = [20., 12., 10., 10.];
/// And how far what blows off it reaches, at most.
const SMOKE: f32 = 80.;

impl Crests {
    /// `charts`: of each square of the land.
    pub async fn new(land: &Land, charts: &[Arc<Chart>], middle: [f32; 2], work: &mut Work) -> Self {
        let (mut all, mut tiles) = (vec![], vec![]);
        for (k, level) in land.levels.iter().enumerate() {
            // tiles of some hundred meters, and smaller ones close by
            let across = [32, 16, 8, 4][k.min(3)];
            let mut lists: Vec<Vec<Crest>> = vec![vec![]; across * across];
            for line in lines(land, k, &charts[k].air.over, work).await {
                work.step(line.len() as u32 * 2).await;
                for (at, piece) in pieces(land, &line, LONG[k.min(3)], middle) {
                    let tile = [0, 1].map(|i| {
                        let t = (at[i] - level.corner[i]) / level.side();
                        ((t.rem_euclid(1.) * across as f32) as usize).min(across - 1)
                    });
                    lists[tile[1] * across + tile[0]].push(piece);
                }
            }
            for list in lists.into_iter().filter(|l| !l.is_empty()) {
                let ends = [0, 1, 2].map(|i| {
                    let all = list.iter().flat_map(|c| [c.from[i], c.to[i]]);
                    all.fold([f32::MAX, f32::MIN], |r, v| [r[0].min(v), r[1].max(v)])
                });
                tiles.push(Tile {
                    middle: ends.map(|e| (e[0] + e[1]) / 2.),
                    // and what blows off them
                    half: ends.map(|e| (e[1] - e[0]) / 2. + SMOKE),
                    pieces: all.len() as u32..(all.len() + list.len()) as u32,
                });
                all.extend(list);
            }
        }
        Self { all, tiles, round: land.levels[0].side() }
    }

    /// Marks them all: while they take the place of others, `smoke.wgsl` tells both kinds apart by that.
    pub fn mark(&mut self) {
        for end in self.all.iter_mut().flat_map(|c| [&mut c.from, &mut c.to]) {
            end[3] = -end[3];
        }
    }

    /// Which pieces to draw, as parts of the list, those far away first. `planes`: the sides of the picture.
    pub fn choose(&self, eye: V3, planes: &[V3; 4]) -> Vec<std::ops::Range<u32>> {
        let mut chosen: Vec<_> = (self.tiles.iter())
            .filter_map(|t| {
                let mut to = [0, 1, 2].map(|i| t.middle[i] - eye[i]);
                for v in &mut to[..2] {
                    // the land goes round, but the finer levels of it are there only once, and small
                    *v -= (*v / self.round).round() * self.round;
                }
                let away = |i: usize| (to[i].abs() - t.half[i]).max(0.);
                let seen = |n: &V3| (0..3).map(|k| n[k] * to[k] + n[k].abs() * t.half[k]).sum::<f32>() > 0.;
                (away(0).hypot(away(1)) < REACH && planes.iter().all(seen))
                    .then(|| (to[0].hypot(to[1]), t.pieces.clone()))
            })
            .collect();
        chosen.sort_by(|a, b| b.0.total_cmp(&a.0));
        chosen.into_iter().map(|c| c.1).collect()
    }
}

/// The lines on a level where the wind leaves the ground, as points about a cell apart. `over`: how far above the ground
/// the still air reaches.
async fn lines(land: &Land, k: usize, over: &[f32], work: &mut Work) -> Vec<Vec<[f32; 2]>> {
    let (level, w) = (&land.levels[k], land.wind);
    let still = |x: usize, y: usize| over[y % N * N + x % N] > 0.;
    // it is the matter of a finer level where there is one
    let ours = |x: usize, y: usize| {
        let at = [0, 1].map(|i| level.corner[i] + ([x, y][i] as f32 + 0.5) * level.cell);
        land.weight(k, at[0], at[1]) > 0.5
            && !(k + 1..land.levels.len()).any(|finer| land.weight(finer, at[0], at[1]) > 0.5)
    };
    // From cell to cell: each has a piece of the line where it enters through one side and leaves through another, with
    // the still air on its left. A side is known by the point where it begins, and whether it goes up
    let mut next: HashMap<usize, usize> = HashMap::new();
    let last = if k == 0 { N } else { N - 1 };
    for y in 0..last {
        work.step(8).await;
        for x in 0..last {
            let c = [still(x, y), still(x + 1, y), still(x + 1, y + 1), still(x, y + 1)];
            if c.iter().all(|v| *v == c[0]) || !ours(x, y) {
                continue;
            }
            let side = |i: usize| {
                let (x, y, up) = [(x, y, 0), (x + 1, y, 1), (x, y + 1, 0), (x, y, 1)][i];
                2 * (y % N * N + x % N) + up
            };
            // where the wind comes from open air into still air: up the difference of the corners
            let v = c.map(|v| f32::from(u8::from(v)));
            let grows = [v[1] + v[2] - v[0] - v[3], v[2] + v[3] - v[0] - v[1]];
            if grows[0] * w[0] + grows[1] * w[1] <= 0.15 * grows[0].hypot(grows[1]) {
                continue;
            }
            // going round the cell to the left, the line enters where still air ends and leaves where it begins
            let enters = (0..4).find(|i| c[*i] && !c[(i + 1) % 4]);
            let leaves = (0..4).find(|i| !c[*i] && c[(i + 1) % 4]);
            if let (Some(a), Some(b)) = (enters, leaves) {
                next.insert(side(a), side(b));
            }
        }
    }
    let mut first: Vec<usize> = {
        let ends: std::collections::HashSet<_> = next.values().copied().collect();
        next.keys().copied().filter(|s| !ends.contains(s)).collect()
    };
    first.sort_unstable();
    let mut all: Vec<Vec<[f32; 2]>> = vec![];
    for start in first {
        let (mut line, mut side): (Vec<[f32; 2]>, _) = (vec![], start);
        loop {
            let (x, y) = (side / 2 % N, side / 2 / N);
            let (up, n) = (side % 2, N as f32);
            let mut at = [x as f32 + 0.5 * (1 - up) as f32, y as f32 + 0.5 * up as f32];
            if let Some(before) = line.last() {
                // the land goes round, the line goes on
                (0..2).for_each(|i| at[i] -= ((at[i] - before[i]) / n).round() * n);
            }
            line.push(at);
            match next.remove(&side) {
                Some(to) => side = to,
                None => break,
            }
        }
        if line.len() > 3 {
            all.push(line.iter().map(|p| [0, 1].map(|i| level.corner[i] + p[i] * level.cell)).collect());
        }
    }
    // to where the wind leaves the ground: on the sides of the cells they would stand in steps
    for line in &mut all {
        let leaves = |p: &[f32; 2], far: f32| {
            let on = |s: f32| land.height(p[0] + w[0] * s, p[1] + w[1] * s) + STILL * s;
            let best = (-6..=8).map(|i| i as f32 * far / 4.).max_by(|a, b| on(*a).total_cmp(&on(*b))).unwrap_or(0.);
            [p[0] + w[0] * best, p[1] + w[1] * best]
        };
        let line: &mut Vec<[f32; 2]> = line;
        for some in line.chunks_mut(32) {
            some.iter_mut().for_each(|p| *p = leaves(p, level.cell));
            work.step(200).await;
        }
        for _ in 0..3 {
            let old = line.clone();
            for i in 1..old.len() - 1 {
                line[i] = [0, 1].map(|j| 0.25 * old[i - 1][j] + 0.5 * old[i][j] + 0.25 * old[i + 1][j]);
            }
        }
        for some in line.chunks_mut(32) {
            some.iter_mut().for_each(|p| *p = leaves(p, level.cell * 0.25));
            work.step(200).await;
        }
    }
    all
}

/// Cuts a line into pieces about `long` meters long, and tells where each is. The cuts lie where they do for reasons of the
/// place alone, on even lines along the wind: so they stay there if the line gets longer (`flight.rs`).
fn pieces(land: &Land, line: &[[f32; 2]], long: f32, middle: [f32; 2]) -> Vec<([f32; 2], Crest)> {
    let w = land.wind;
    let mut gone = vec![0.];
    for p in line.windows(2) {
        gone.push(gone[gone.len() - 1] + (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]));
    }
    let whole = gone[gone.len() - 1];
    let lane = |p: &[f32; 2]| (p[1] * w[0] - p[0] * w[1]) / long;
    let mut cuts = vec![0.];
    for (k, p) in line.windows(2).enumerate() {
        let (a, b) = (lane(&p[0]), lane(&p[1]));
        if a.floor() != b.floor() {
            let at = a.max(b).floor();
            let far = gone[k] + (gone[k + 1] - gone[k]) * ((at - a) / (b - a));
            if far - cuts[cuts.len() - 1] > 0.35 * long {
                cuts.push(far);
            }
        }
    }
    if cuts.len() > 1 && whole - cuts[cuts.len() - 1] < 0.35 * long {
        cuts.pop();
    }
    cuts.push(whole);
    // where the line runs along the wind there are few
    let more = |c: &[f32]| {
        let many = ((c[1] - c[0]) / long).round().max(1.);
        let (from, by) = (c[0], (c[1] - c[0]) / many);
        (0..many as usize).map(move |i| from + by * i as f32)
    };
    let cuts: Vec<f32> = cuts.windows(2).flat_map(more).chain([whole]).collect();
    let below = |p: [f32; 2], s: f32| land.height(p[0], p[1]) - land.height(p[0] + w[0] * s, p[1] + w[1] * s);
    let points: Vec<([f32; 2], f32)> = (cuts.into_iter())
        .map(|far| {
            let k = gone.partition_point(|g| *g <= far).clamp(1, line.len() - 1);
            let t = ((far - gone[k - 1]) / (gone[k] - gone[k - 1]).max(1e-6)).clamp(0., 1.);
            let p = [0, 1].map(|j| line[k - 1][j] + (line[k][j] - line[k - 1][j]) * t);
            // how long the slope is behind it: small steps do not smoke. And it begins and ends little by little
            let drop = below(p, 12.).max(below(p, 30.) * 0.8);
            let end = (far.min(whole - far) / (whole / 3.).min(long * 1.5)).clamp(0., 1.);
            (p, ((drop - 1.) / 6.).clamp(0., 1.) * end * end * (3. - 2. * end))
        })
        .collect();
    (points.windows(2))
        .filter_map(|p| {
            let [mut a, mut b] = [p[0], p[1]];
            if a.1.max(b.1) < 0.02 {
                return None;
            }
            let way = [b.0[0] - a.0[0], b.0[1] - a.0[1]];
            let across = way[1] * w[0] - way[0] * w[1];
            // where an edge lies along the wind little sand comes to it
            let much = ((across.abs() / way[0].hypot(way[1]).max(1e-3) - 0.2) / 0.3).clamp(0., 1.);
            if much == 0. {
                return None;
            }
            if across < 0. {
                (a, b) = (b, a);
            }
            let at = [0, 1].map(|i| (a.0[i] + b.0[i]) / 2.);
            let end =
                |p: ([f32; 2], f32)| [p.0[0] - middle[0], p.0[1] - middle[1], land.height(p.0[0], p.0[1]), p.1 * much];
            Some((at, Crest { from: end(a), to: end(b), below: BEHIND.map(|s| below(at, s)) }))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::places::PLACES;
    use crate::scene::load;
    use crate::work::now;

    #[test]
    fn edges_are_whole_and_have_a_slope_behind_them() {
        let land = load(PLACES[4].land);
        let work = &mut Work::default();
        let charts = now(crate::charts::all(&land, &[], work));
        let crests = now(Crests::new(&land, &charts, PLACES[4].at, work));
        assert!((500..12000).contains(&crests.all.len()), "{} pieces", crests.all.len());
        let (mut joined, mut fall) = (0, 0);
        for c in &crests.all {
            assert!(c.from.iter().chain(&c.to).chain(&c.below).all(|v| v.is_finite()));
            let same = |a: &[f32; 4], b: &[f32; 4]| (a[0] - b[0]).abs() + (a[1] - b[1]).abs() < 1e-3;
            joined +=
                usize::from(crests.all.iter().any(|d| same(&d.from, &c.to) || same(&d.from, &c.from) && d.to != c.to));
            fall += usize::from(c.below[1] > 1.);
        }
        assert!(joined * 10 > crests.all.len() * 6, "{joined} of {} go on", crests.all.len());
        assert!(fall * 10 > crests.all.len() * 8, "{fall} of {} have a slope behind them", crests.all.len());
    }
}

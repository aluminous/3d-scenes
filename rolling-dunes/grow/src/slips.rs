//! Lays the slip faces anew. In `sim.rs` sand slides along eight ways only, so a slip face comes out in flat pieces, and its
//! upper edge like the teeth of a saw. Here that edge becomes a smooth line first. Below it the sand then lies as it does
//! when it is poured over such an edge: equally steep everywhere, each point as high as the nearest of it can hold up.

use crate::sim::Land;
use rayon::prelude::*;
use std::collections::HashMap;

/// The slope of a slip face: a little less than `REPOSE` in `sim.rs`, or there all of it would start to slide again...
const LIES: f32 = 0.635; // tan 32.4 degrees
/// ...and from where on it counts as one.
const STEEP: f32 = 0.55;
/// The line of the edge is evened out over so many cells to each side.
const EVEN: f32 = 6.;
/// The teeth reach so many cells into the land before the edge...
const TEETH: isize = 4;
/// ...and the edge is laid anew so far to both sides of it.
const GAP: usize = 6;
/// No slip face is longer than so many meters, seen from above.
const LONG: f32 = 400.;
/// One that is shorter than so many cells stays as it is: there is nothing to see of ways and teeth.
const SHORT: f32 = 6.;
/// So far before an edge the land gets even, in meters, and it is mixed with what lies so far all round.
const STRIP: f32 = 26.;
const MIXED: f32 = 6.;
/// To save time, squares of so many cells first find out which points are near enough for them.
const SQUARE: usize = 32;

/// A point of an edge, in cells, and its height.
#[derive(Clone, Copy)]
struct Point {
    at: [f32; 2],
    high: f32,
    /// 0 at the ends of an edge, 1 from a little farther in.
    sure: f32,
}

struct Grid {
    n: usize,
    round: bool,
}

impl Grid {
    fn on(&self, x: isize, y: isize) -> usize {
        let n = self.n as isize;
        let one = |v: isize| (if self.round { v.rem_euclid(n) } else { v.clamp(0, n - 1) }) as usize;
        one(y) * self.n + one(x)
    }
    /// Between the points.
    fn at(&self, v: &[f32], p: [f32; 2]) -> f32 {
        let (x, y) = (p[0].floor(), p[1].floor());
        let (u, w) = (p[0] - x, p[1] - y);
        let (x, y) = (x as isize, y as isize);
        let row = |y: isize| v[self.on(x, y)] * (1. - u) + v[self.on(x + 1, y)] * u;
        row(y) * (1. - w) + row(y + 1) * w
    }
    fn each<T: Send>(&self, f: impl Fn(isize, isize, usize) -> T + Sync) -> Vec<T> {
        (0..self.n * self.n).into_par_iter().map(|i| f((i % self.n) as isize, (i / self.n) as isize, i)).collect()
    }
    /// How far from `b` to `a`, the short way round.
    fn from(&self, a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
        let n = self.n as f32;
        [0, 1].map(|i| {
            let d = a[i] - b[i];
            if self.round {
                d - (d / n).round() * n
            } else {
                d
            }
        })
    }
}

fn soft(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// The land some way before the edges, and how it would go on from there, without teeth.
fn before(g: &Grid, cell: f32, ground: &[f32], steep: &[bool]) -> Vec<f32> {
    let near = |x: isize, y: isize| {
        (-TEETH..=TEETH).any(|j| (-TEETH..=TEETH).any(|i| i * i + j * j <= TEETH * TEETH && steep[g.on(x + i, y + j)]))
    };
    let mut known = g.each(|x, y, _| !near(x, y));
    let first = known.clone();
    let mut high = ground.to_vec();
    for _ in 0..TEETH as usize + GAP {
        let new = g.each(|x, y, i| {
            if known[i] {
                return None;
            }
            let (mut sum, mut all) = (0., 0.);
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
                let [a, b, c] = [1, 2, 3].map(|k| g.on(x + dx * k, y + dy * k));
                if known[a] && known[b] && known[c] {
                    // straight on from there. If it comes out lower than what is here, it was the foot of a slope
                    let on = high[a] + (high[a] - high[c]) / 2.;
                    if on > ground[i] - 0.3 * cell {
                        let w = if dx * dy == 0 { 1. } else { 0.5 };
                        sum += w * on;
                        all += w;
                    }
                }
            }
            (all > 0.).then_some(sum / all)
        });
        for (i, v) in new.into_iter().enumerate() {
            if let Some(v) = v {
                (high[i], known[i]) = (v, true);
            }
        }
    }
    // what came from different sides, evened out: each point lies between those on both sides of it, whichever way
    for _ in 0..12 {
        high = g.each(|x, y, i| {
            if first[i] || !known[i] {
                return high[i];
            }
            let (mut sum, mut all) = (2. * high[i], 2.);
            for (dx, dy) in [(1, 0), (0, 1), (1, 1), (1, -1)] {
                let (a, b) = (g.on(x + dx, y + dy), g.on(x - dx, y - dy));
                if known[a] && known[b] {
                    sum += high[a] + high[b];
                    all += 2.;
                }
            }
            sum / all
        });
    }
    high
}

/// The lines round everything that is steep, with that on their left. Each is a list of points; one that goes round ends
/// where it begins.
fn lines(g: &Grid, much: &[f32]) -> Vec<Vec<[f32; 2]>> {
    let n = g.n as isize;
    let last = if g.round { n } else { n - 1 };
    // a name for each side of a square, and where the line goes through it
    let mut next: HashMap<usize, usize> = HashMap::new();
    let mut place: HashMap<usize, [f32; 2]> = HashMap::new();
    for y in 0..last {
        for x in 0..last {
            let v = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(i, j)| much[g.on(x + i, y + j)] - 0.5);
            let kind = (0..4).filter(|i| v[*i] > 0.).fold(0, |k, i| k | 1 << i);
            if kind == 0 || kind == 15 {
                continue;
            }
            let name = [2 * g.on(x, y), 2 * g.on(x + 1, y) + 1, 2 * g.on(x, y + 1), 2 * g.on(x, y) + 1];
            let cut = |a: usize, b: usize| v[a] / (v[a] - v[b]);
            let (fx, fy) = (x as f32, y as f32);
            let mut go = |from: usize, to: usize| {
                for side in [from, to] {
                    place.entry(name[side]).or_insert_with(|| match side {
                        0 => [fx + cut(0, 1), fy],
                        1 => [fx + 1., fy + cut(1, 2)],
                        2 => [fx + cut(3, 2), fy + 1.],
                        _ => [fx, fy + cut(0, 3)],
                    });
                }
                next.insert(name[from], name[to]);
            };
            // from the side where one comes from outside to the next one
            let mut starts: Vec<usize> = (0..4).filter(|i| (v[*i] > 0.) && (v[(*i + 1) % 4] <= 0.)).collect();
            let ends: Vec<usize> = (0..4).filter(|i| (v[*i] <= 0.) && (v[(*i + 1) % 4] > 0.)).collect();
            if starts.len() == 1 {
                go(starts[0], ends[0]);
            } else {
                // two corners that lie across: together if the middle is steep
                let together = v.iter().sum::<f32>() > 0.;
                starts.sort_unstable();
                for s in starts {
                    go(s, if together { (s + 1) % 4 } else { (s + 3) % 4 });
                }
            }
        }
    }
    let ends: std::collections::HashSet<usize> = next.values().copied().collect();
    let mut firsts: Vec<usize> = next.keys().copied().filter(|k| !ends.contains(k)).collect();
    firsts.sort_unstable();
    let mut rest: Vec<usize> = next.keys().copied().collect();
    rest.sort_unstable();
    let mut all = vec![];
    for first in firsts.into_iter().chain(rest) {
        let mut line: Vec<[f32; 2]> = vec![];
        let mut k = first;
        while let Some(to) = next.remove(&k) {
            for k in if line.is_empty() { vec![k, to] } else { vec![to] } {
                let p = place[&k];
                line.push(match line.last() {
                    Some(b) => {
                        let d = g.from(p, *b);
                        [b[0] + d[0], b[1] + d[1]]
                    }
                    None => p,
                });
            }
            k = to;
        }
        if line.len() > 2 {
            all.push(line);
        }
    }
    all
}

/// Those parts of the lines behind which it goes down, evened out.
fn edges(g: &Grid, cell: f32, ground: &[f32], before: &[f32], much: &[f32], wide: f32) -> Vec<Vec<Point>> {
    let mut all = vec![];
    for mut line in lines(g, much) {
        let m = line.len();
        let whole = (0..2).all(|i| g.from(line[0], line[m - 1])[i].abs() < 1e-3);
        // what lies to the left of the way it goes
        let down = |k: usize| {
            let (a, b) = (line[k.saturating_sub(2)], line[(k + 2).min(m - 1)]);
            let far = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-6);
            let left = [-(b[1] - a[1]) / far, (b[0] - a[0]) / far];
            let there = |s: f32| g.at(ground, [line[k][0] + left[0] * s, line[k][1] + left[1] * s]);
            there(0.) - there(4.)
        };
        // steep is what lies to the left: at an edge it goes down there, and far enough, at a foot up
        let mut is: Vec<bool> = (0..m).map(|k| down(k) > 1.3 * cell).collect();
        for _ in 0..2 {
            is = (0..m).map(|k| (k.saturating_sub(4)..(k + 5).min(m)).filter(|i| is[*i]).count() > 4).collect();
        }
        if whole && is[0] {
            // it should not begin in the middle of an edge
            if let Some(k) = is.iter().position(|v| !v) {
                let turn = g.from(line[m - 1], line[0]);
                let by = [line[m - 1][0] - line[0][0] - turn[0], line[m - 1][1] - line[0][1] - turn[1]];
                let tail: Vec<[f32; 2]> = line[1..=k].iter().map(|p| [p[0] + by[0], p[1] + by[1]]).collect();
                line = line[k..].iter().copied().chain(tail).collect();
                is = is[k..].iter().copied().chain(is[1..=k].to_vec()).collect();
            }
        }
        let mut k = 0;
        while k < line.len() {
            let to = (k..line.len()).find(|i| !is[*i]).unwrap_or(line.len());
            if to - k > 12 {
                all.push(even(g, before, much, &line[k..to], wide));
            }
            k = to.max(k) + 1;
        }
    }
    all
}

/// The mean of the numbers round one of `m` in a row, so `wide` to each side.
fn smooth(m: isize, v: &dyn Fn(usize) -> f32, k: isize, wide: f32) -> f32 {
    // beyond the ends it goes on as if it was turned round there
    let there = |i: isize| match i {
        i if i < 0 => 2. * v(0) - v((-i).min(m - 1) as usize),
        i if i >= m => 2. * v(m as usize - 1) - v((2 * (m - 1) - i).max(0) as usize),
        i => v(i as usize),
    };
    let reach = (wide * 2.5) as isize;
    let (mut sum, mut all) = (0., 0.);
    for d in -reach..=reach {
        let w = (-0.5 * (d as f32 / wide).powi(2)).exp();
        sum += w * there(k + d);
        all += w;
    }
    sum / all
}

/// `wide`: over so many cells to each side.
fn even(g: &Grid, before: &[f32], much: &[f32], line: &[[f32; 2]], wide: f32) -> Vec<Point> {
    // points that lie equally far apart
    let mut points = vec![line[0]];
    let mut on = 0.5;
    for w in line.windows(2) {
        let long = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
        while on < long {
            points.push([0, 1].map(|i| w[0][i] + (w[1][i] - w[0][i]) * on / long));
            on += 0.5;
        }
        on -= long;
    }
    let m = points.len() as isize;
    let smooth = |v: &dyn Fn(usize) -> f32, k: isize| smooth(m, v, k, wide * 2.);
    let at: Vec<[f32; 2]> = (0..m).map(|k| [0, 1].map(|c| smooth(&|i| points[i][c], k))).collect();
    let high: Vec<f32> = at.iter().map(|p| g.at(before, *p)).collect();
    // how far it is down to the foot
    let long: Vec<f32> = left(&at)
        .iter()
        .zip(&at)
        .map(|(l, p)| (2..60).take_while(|s| g.at(much, [0, 1].map(|c| p[c] + l[c] * *s as f32)) > 0.5).count() as f32)
        .collect();
    (0..m)
        .map(|k| Point {
            at: at[k as usize],
            high: smooth(&|i| high[i], k),
            sure: soft(0., 2. * EVEN, k.min(m - 1 - k) as f32 * 0.5) * soft(SHORT, 2. * SHORT, smooth(&|i| long[i], k)),
        })
        .collect()
}

/// What lies to the left of the way along these points.
fn left(at: &[[f32; 2]]) -> Vec<[f32; 2]> {
    (0..at.len())
        .map(|k| {
            let (a, b) = (at[k.saturating_sub(1)], at[(k + 1).min(at.len() - 1)]);
            let far = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-6);
            [-(b[1] - a[1]) / far, (b[0] - a[0]) / far]
        })
        .collect()
}

/// Which points are within `reach` cells of each square of `SQUARE` cells.
fn close(g: &Grid, points: &[Point], reach: f32) -> Vec<Vec<u32>> {
    let squares = g.n.div_ceil(SQUARE);
    (0..squares * squares)
        .into_par_iter()
        .map(|i| {
            let middle = [i % squares, i / squares].map(|v| (v as f32 + 0.5) * SQUARE as f32);
            let near = |k: &u32| {
                let d = g.from(middle, points[*k as usize].at);
                d[0].hypot(d[1]) < reach + SQUARE as f32
            };
            (0..points.len() as u32).filter(near).collect()
        })
        .collect()
}

/// The height at a point of the smooth surface that fits the land round it best. `there`: how much a point counts, and
/// `step`: only one of so many cells is looked at.
fn fit(g: &Grid, v: &[f32], there: &[f32], p: [isize; 2], wide: f32, step: isize) -> Option<f32> {
    let reach = (wide * 3.4) as isize;
    let first = |c: isize| (c - reach).div_euclid(step) * step;
    // a height, two slopes, and three numbers for how it bends
    let mut m = [[0_f64; 7]; 6];
    let mut count = 0;
    for y in (first(p[1])..=p[1] + reach).step_by(step as usize) {
        for x in (first(p[0])..=p[0] + reach).step_by(step as usize) {
            let i = g.on(x, y);
            if there[i] <= 0. {
                continue;
            }
            let (a, b) = (f64::from((x - p[0]) as f32 / wide), f64::from((y - p[1]) as f32 / wide));
            let w = f64::from(there[i]) * (-0.5 * (a * a + b * b)).exp();
            let row = [1., a, b, a * a, a * b, b * b, f64::from(v[i])];
            for (r, m) in m.iter_mut().enumerate() {
                (0..7).for_each(|c| m[c] += w * row[r] * row[c]);
            }
            count += 1;
        }
    }
    if count < 12 {
        return None;
    }
    // it bends no more than it has to
    (3..6).for_each(|i| m[i][i] += 1e-3 * m[0][0]);
    for i in 0..6 {
        let first = (i..6).max_by(|a, b| m[*a][i].abs().total_cmp(&m[*b][i].abs()))?;
        m.swap(i, first);
        if m[i][i].abs() < 1e-9 {
            return None;
        }
        for r in 0..6 {
            if r != i {
                let k = m[r][i] / m[i][i];
                (i..7).for_each(|c| m[r][c] -= k * m[i][c]);
            }
        }
    }
    Some((m[0][6] / m[0][0]) as f32)
}

/// Land that was made from a coarser one has bumps before the edges, one for each cell of that. The wind would leave none.
fn iron(g: &Grid, cell: f32, edges: &[Vec<Point>], steep: &[bool], fields: [&mut Vec<f32>; 2]) {
    let points: Vec<Point> = edges.iter().flatten().copied().collect();
    let left: Vec<[f32; 2]> = edges.iter().flat_map(|e| left(&e.iter().map(|p| p.at).collect::<Vec<_>>())).collect();
    let (strip, wide) = (STRIP / cell, MIXED / cell);
    let reach = strip + wide * 3.4;
    let (close, squares) = (close(g, &points, reach), g.n.div_ceil(SQUARE));
    // how far before an edge each point is, and how sure that is
    let away = g.each(|x, y, _| {
        let p = [x as f32, y as f32];
        let to = |k: usize| g.from(p, points[k].at);
        let far = |k: usize| to(k)[0].hypot(to(k)[1]);
        let close = &close[y as usize / SQUARE * squares + x as usize / SQUARE];
        let k = close.iter().map(|k| *k as usize).min_by(|a, b| far(*a).total_cmp(&far(*b)))?;
        let behind = to(k)[0] * left[k][0] + to(k)[1] * left[k][1];
        (far(k) < reach).then_some((-behind.signum() * far(k), points[k].sure))
    });
    let gap = (TEETH as f32 + 1.).max(1.5 / cell);
    let step = ((wide / 4.) as isize).max(1);
    let there =
        g.each(|_, _, i| away[i].filter(|_| !steep[i]).map_or(0., |(far, _)| soft(gap, gap + 2.5 * step as f32, far)));
    let old = fields[1].clone();
    let flat = g.each(|x, y, i| {
        let (far, sure) = away[i]?;
        if far > strip || far < -(GAP as f32) - 1. || sure <= 0. {
            return None;
        }
        Some((fit(g, &old, &there, [x, y], wide, step)?, soft(strip, strip * 0.3, far.abs()) * sure))
    });
    for (field, behind) in fields.into_iter().zip([true, false]) {
        for (i, v) in field.iter_mut().enumerate() {
            if let Some((flat, much)) = flat[i].filter(|_| behind || away[i].is_some_and(|a| a.0 > 0.)) {
                *v += (flat - *v) * much;
            }
        }
    }
}

/// `finer`: whether the land was made from a coarser one.
pub fn lay(land: &mut Land, finer: bool) {
    let g = Grid { n: land.n, round: land.round };
    let cell = land.cell;
    let mut ground = land.ground();
    let slope = |v: &[f32], x: isize, y: isize| {
        let dx = v[g.on(x + 1, y)] - v[g.on(x - 1, y)];
        let dy = v[g.on(x, y + 1)] - v[g.on(x, y - 1)];
        dx.hypot(dy) / (2. * cell)
    };
    let steep = g.each(|x, y, i| slope(&ground, x, y) > STEEP && land.sand[i] > cell);
    // a little blurred, so that a line through it has no corners
    let much = g.each(|x, y, _| {
        let mut sum = 0.;
        for j in -1..=1isize {
            for i in -1..=1isize {
                sum += f32::from(u8::from(steep[g.on(x + i, y + j)]))
                    * [0.25, 0.5, 0.25][(i + 1) as usize]
                    * [0.25, 0.5, 0.25][(j + 1) as usize];
            }
        }
        sum
    });
    let mut before = before(&g, cell, &ground, &steep);
    let wide = if finer { EVEN.max(4. / cell) } else { EVEN };
    let mut edges = edges(&g, cell, &ground, &before, &much, wide);
    if finer {
        iron(&g, cell, &edges, &steep, [&mut before, &mut ground]);
        for edge in &mut edges {
            let high: Vec<f32> = edge.iter().map(|p| g.at(&before, p.at)).collect();
            let m = high.len() as isize;
            for (k, p) in edge.iter_mut().enumerate() {
                p.high = smooth(m, &|i| high[i], k as isize, wide * 2.);
            }
        }
    }
    let (before, edges, ground) = (before, edges, ground);
    let points: Vec<Point> = edges.iter().flatten().copied().collect();
    // which way is down behind each
    let left: Vec<[f32; 2]> = edges.iter().flat_map(|e| left(&e.iter().map(|p| p.at).collect::<Vec<_>>())).collect();
    let (close, squares) = (close(&g, &points, LONG / cell), land.n.div_ceil(SQUARE));
    let mut new = g.each(|x, y, i| {
        let close = &close[y as usize / SQUARE * squares + x as usize / SQUARE];
        if land.sand[i] <= 0. || close.is_empty() {
            return ground[i];
        }
        let p = [x as f32, y as f32];
        // how high the edges can hold sand up here: those that are laid anew, and all of them
        let (mut held, mut all, mut near) = (f32::MIN, f32::MIN, (f32::MAX, 0));
        for (k, b) in close.iter().map(|k| (*k as usize, &points[*k as usize])) {
            let d = g.from(p, b.at);
            let far = d[0].hypot(d[1]);
            let high = b.high - LIES * cell * far;
            all = all.max(high);
            held = held.max(high - (1. - b.sure) * 8. * cell);
            if far < near.0 {
                near = (far, k);
            }
        }
        let (far, k) = near;
        let old = ground[i];
        let b = points[k];
        let d = g.from(p, b.at);
        let behind = d[0] * left[k][0] + d[1] * left[k][1];
        let laid = if far > GAP as f32 {
            old.max(held)
        } else if behind > 0. {
            // right behind the edge nothing of the teeth stays
            all.max(old - 10. * cell * (1. - soft(2., 4., far)))
        } else {
            before[i]
        };
        let sure = if far > GAP as f32 { 1. } else { b.sure };
        old + (laid - old) * sure
    });
    // where two edges meet there can be a step left
    for _ in 0..12 {
        new = g.each(|x, y, i| {
            if land.sand[i] <= cell || slope(&new, x, y) < LIES * 1.12 {
                return new[i];
            }
            let row = |y: isize| 0.25 * new[g.on(x - 1, y)] + 0.5 * new[g.on(x, y)] + 0.25 * new[g.on(x + 1, y)];
            0.25 * row(y - 1) + 0.5 * row(y) + 0.25 * row(y + 1)
        });
    }
    // no edge is as sharp as a line: rounded over a cell or two its light and shade do not stand in steps
    let mut by = vec![false; new.len()];
    for p in &points {
        for j in -3..=3 {
            for i in -3..=3 {
                by[g.on(p.at[0].round() as isize + i, p.at[1].round() as isize + j)] = true;
            }
        }
    }
    for _ in 0..2 {
        new = g.each(|x, y, i| {
            if !by[i] {
                return new[i];
            }
            let row = |y: isize| 0.25 * new[g.on(x - 1, y)] + 0.5 * new[g.on(x, y)] + 0.25 * new[g.on(x + 1, y)];
            0.25 * row(y - 1) + 0.5 * row(y) + 0.25 * row(y + 1)
        });
    }
    let moved: f64 = new.iter().zip(&ground).map(|(a, b)| f64::from((a - b).abs())).sum::<f64>() / new.len() as f64;
    let more: f64 = new.iter().zip(&ground).map(|(a, b)| f64::from(a - b)).sum::<f64>() / new.len() as f64;
    let slopes = |v: &[f32]| {
        let over = g.each(|x, y, i| land.sand[i] > cell && slope(v, x, y) > 0.7);
        over.iter().filter(|v| **v).count() as f32 / over.len() as f32 * 100.
    };
    println!(
        "slip faces: {} edges, {:.1} km long; {moved:.3} m of sand moved, {more:.3} more than before; steeper than 35 degrees {:.2} % before, {:.2} % now",
        edges.len(),
        points.len() as f32 * 0.5 * cell / 1000.,
        slopes(&ground),
        slopes(&new),
    );
    for i in 0..new.len() {
        land.sand[i] = (new[i] - land.rock[i]).max(0.);
    }
}

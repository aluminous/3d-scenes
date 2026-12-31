//! Sand that piles up against rock. Wind that carries sand loses its strength where rock stands in its way, and drops what it
//! carries: most of all in corners, where rock keeps the wind off from two sides or three, and in a long tail behind each
//! boulder. Where the wind runs round a corner that stands out, it digs instead. No pile is steeper than sand can lie.
//!
//! Nothing here blows: this finds a surface as such winds leave it, from how much rock there is round each point.

use crate::gpu::half;
use crate::land::Land;
use crate::rocks::{noise, Raster, NONE};
use crate::work::Work;

/// Rock that stands so much higher than the sand, in meters, is a wall to it; what is lower it can cover.
const WALL: f32 = 0.7;
/// Rock farther away than this makes no corner, in meters.
const AROUND: f32 = 9.;
/// The longest tail behind a rock, in meters.
const TAIL: f32 = 13.;
/// Sand slides where it is steeper than this, as its rise for each meter: 31 degrees.
const STEEP: f32 = 0.60;
/// It lies no higher above the land without the rock than this, and no deeper under it, in meters.
pub const MOST: f32 = 2.8;
pub const DUG: f32 = 0.15;
/// Points along the side of the picture for the graphics card, at most.
pub const SIDE: usize = 512;
/// That picture goes so much farther than a rock, and than a wall, in meters. So far away they hide some of the sky, too.
pub const BY_ROCK: f32 = 14.;
pub const BY_WALL: f32 = 24.;
/// Single blocks may lie nearer to its edge than that: over so many meters they hide less and less.
const EDGE: f32 = 6.;

/// What a rock does to the sand round it.
#[derive(Clone)]
pub struct Drifts {
    /// How much higher that lies than it would without the rock, in meters.
    pub more: Raster,
    /// The same for the graphics card, with fewer points if there are too many: how much higher, how that rises along both
    /// ways, and how much of the sky one sees from there. As numbers of 16 bits.
    pub map: Vec<[u16; 4]>,
    pub cell: f32,
    /// Points along its side.
    pub n: usize,
}

fn sat(v: f32) -> f32 {
    v.clamp(0., 1.)
}
fn step(a: f32, b: f32, v: f32) -> f32 {
    let t = sat((v - a) / (b - a));
    t * t * (3. - 2. * t)
}

/// For each point how far away the next one is that `is`, in cells.
pub async fn away(like: &Raster, is: impl Fn(usize) -> bool, work: &mut Work) -> Vec<f32> {
    let [w, h] = like.n;
    let mut away: Vec<f32> = (0..w * h).map(|i| if is(i) { 0. } else { 1e6 }).collect();
    for back in [false, true] {
        for i in 0..w * h {
            if i % 64 == 0 {
                work.step(1).await;
            }
            let i = if back { w * h - 1 - i } else { i };
            let (x, y) = (i % w, i / w);
            for (dx, dy, far) in [(1i32, 0i32, 1.), (0, 1, 1.), (1, 1, 1.414), (-1, 1, 1.414)] {
                let s = if back { 1 } else { -1 };
                let (nx, ny) = (x as i32 + dx * s, y as i32 + dy * s);
                if nx >= 0 && ny >= 0 && nx < w as i32 && ny < h as i32 {
                    away[i] = away[i].min(away[ny as usize * w + nx as usize] + far);
                }
            }
        }
    }
    away
}

/// Points along a ray from the one we look at: how much farther on in the list, and how far away.
struct Ray(Vec<(isize, f32)>);

impl Ray {
    fn new(like: &Raster, way: [f32; 2], fars: impl Iterator<Item = f32>) -> Self {
        let to = |far: f32| [0, 1].map(|k| (way[k] * far / like.cell).round() as isize);
        Self(fars.map(|far| (to(far)[1] * like.n[0] as isize + to(far)[0], far)).collect())
    }
}

/// `tops`: how high the rock is; `sand`: the sand without it, for the same points.
pub async fn pile(tops: &Raster, sand: &Raster, wind: [f32; 2], seed: u32, work: &mut Work) -> Raster {
    let [w, h] = tops.n;
    let cell = tops.cell;
    let wall = |i: usize| tops.v[i] > sand.v[i] + WALL;
    let far = away(tops, |i| tops.v[i] > sand.v[i] + 0.3, work).await;
    // ───── how much sand comes to rest ─────
    let turned = |by: f32| {
        let (s, c) = by.sin_cos();
        [wind[0] * c - wind[1] * s, wind[0] * s + wind[1] * c]
    };
    const WAYS: usize = 16;
    let round: [Ray; WAYS] = std::array::from_fn(|k| {
        let way = turned(k as f32 / WAYS as f32 * std::f32::consts::TAU);
        Ray::new(tops, way, [0.7, 1.4, 2.4, 3.9, 6., AROUND].into_iter())
    });
    let before = [-0.36f32, -0.18, 0., 0.18, 0.36].map(|by| {
        let way = turned(std::f32::consts::PI + by);
        (0.25 * (1. - 1.1 * by.abs()), Ray::new(tops, way, (1..=12).map(|k| TAIL * (k as f32 / 12.).powf(1.4))))
    });
    let mut more = Raster { v: vec![0.; w * h], ..tops.clone() };
    let margin = (TAIL / cell).ceil() as usize + 1;
    for i in 0..w * h {
        if i % 64 == 0 {
            work.step(1).await;
        }
        let (x, y) = (i % w, i / w);
        let near = far[i] * cell;
        if near > TAIL || wall(i) || x < margin || y < margin || x + margin >= w || y + margin >= h {
            continue;
        }
        work.step(4).await;
        let here = sand.v[i];
        let above = |by: isize| tops.v[(i as isize + by) as usize] - here;
        // from how many sides rock keeps the wind off, and how high that is
        let (mut shut, mut high, mut down) = (0., 0., 0.);
        if near < AROUND {
            for (k, ray) in round.iter().enumerate() {
                let (mut most, mut its) = (0f32, 0.);
                for (by, far) in &ray.0 {
                    let up = above(*by);
                    let much = sat(up / (0.8 * far + 0.2)) * (1. - far / (AROUND + 2.));
                    if much > most {
                        (most, its) = (much, up.min(6.));
                    }
                }
                shut += most / WAYS as f32;
                high += most * its / WAYS as f32;
                if k == 0 {
                    down = most;
                }
            }
            high /= shut.max(1e-3);
        }
        let mut tail = 0.;
        for (much, ray) in &before {
            let mut most = 0f32;
            for (by, far) in &ray.0 {
                let up = above(*by).min(3.);
                if up > 0.15 {
                    most = most.max(0.42 * up * (1. - far / (4. * up + 1.)));
                }
            }
            tail += much * most;
        }
        let p = tops.point(i);
        let odd = |size: f32, k: u32| noise(p[0] / size, p[1] / size, seed + k);
        let corner = (1.9 * step(0.25, 0.84, shut) * (0.55 + 0.9 * odd(5.5, 0))).min(0.55 * high);
        tail *= 0.6 + 0.8 * odd(8., 1);
        // the wind that a rock turns away digs before its foot, unless it is a wide one
        let digs = DUG * sat(high / 1.5) * down * (1. - step(0.24, 0.46, shut)) * sat(2. - near);
        more.v[i] = corner.hypot(tail).min(MOST) - digs;
    }
    // ───── what cannot hold slides ─────
    let close: Vec<usize> =
        (0..w * h).filter(|i| more.v[*i] != 0. || (far[*i] * cell < TAIL && far[*i] > 0.)).collect();
    let close: Vec<usize> =
        close.into_iter().filter(|i| i % w > 0 && i % w + 1 < w && *i >= w && i + w < w * h).collect();
    even(&mut more, &close, &wall, work).await;
    let ways = [1, w - 1, w, w + 1];
    for back in [false, true, false, true] {
        for n in 0..close.len() {
            let i = close[if back { close.len() - 1 - n } else { n }];
            if n % 64 == 0 {
                work.step(2).await;
            }
            if wall(i) {
                continue;
            }
            let mut top = sand.v[i] + more.v[i];
            for by in ways {
                let j = if back { i + by } else { i - by };
                if !wall(j) {
                    let far = if by == 1 || by == w { cell } else { cell * 1.414 };
                    top = top.min(sand.v[j] + more.v[j] + STEEP * far);
                }
            }
            // the dune itself may be as steep as that
            more.v[i] = more.v[i].min((top - sand.v[i]).max(more.v[i].min(0.)));
        }
    }
    even(&mut more, &close, &wall, work).await;
    // ───── into the rock, so that no gap is left at its foot ─────
    let mut known: Vec<bool> = (0..w * h).map(|i| !wall(i)).collect();
    let mut edge: Vec<usize> = (0..w * h).filter(|i| !known[*i]).collect();
    for _ in 0..4 {
        work.step(edge.len() as u32 / 16).await;
        let mut found = vec![];
        edge.retain(|&i| {
            let (x, y) = (i % w, i / w);
            if x == 0 || y == 0 || x + 1 == w || y + 1 == h {
                return false;
            }
            let all = [i - 1, i + 1, i - w, i + w, i - w - 1, i - w + 1, i + w - 1, i + w + 1];
            let (sum, many) = all.iter().filter(|j| known[**j]).fold((0., 0.), |(s, n), j| (s + more.v[*j], n + 1.));
            if many > 0. {
                found.push((i, sum / many));
            }
            many == 0.
        });
        for (i, v) in found {
            more.v[i] = v;
            known[i] = true;
        }
    }
    more
}

/// How much of the sky rock hides from sand beside it.
struct Sky<'a> {
    tops: &'a Raster,
    /// Points along so many ways: how many columns and rows farther on, how far away in meters, and how much rock there counts.
    ways: [Vec<([i32; 2], f32, f32)>; 16],
}

impl<'a> Sky<'a> {
    /// What stands `far` away does not count any more, and what stands nearer less and less, so that nobody sees where that ends.
    fn new(tops: &'a Raster, far: f32) -> Self {
        let mut fars = vec![1f32];
        while let Some(last) = fars.last().filter(|v| **v * tops.cell < far) {
            fars.push(last + (0.15 * last).max(1.));
        }
        let ways = std::array::from_fn(|k| {
            let (s, c) = ((k as f32 + 0.5) / 16. * std::f32::consts::TAU).sin_cos();
            let to = |v: &f32| {
                let much = 1. - step(0.25 * far, far, v * tops.cell);
                ([c * v, s * v].map(|k| k.round() as i32), v * tops.cell, much)
            };
            fars.iter().map(to).filter(|p| p.2 > 0.).collect()
        });
        Self { tops, ways }
    }

    /// For the point with that number, `high` above everything: 0 none of it to 1 all.
    fn hidden(&self, i: usize, high: f32) -> f32 {
        let [w, h] = self.tops.n.map(|n| n as i32);
        let (x, y) = (i as i32 % w, i as i32 / w);
        let mut sum = 0.;
        for way in &self.ways {
            // whatever stands behind something else has to be higher to hide more
            let mut most = 0f32;
            for ([dx, dy], far, much) in way {
                let (x, y) = (x + dx, y + dy);
                if x < 0 || y < 0 || x >= w || y >= h {
                    break;
                }
                let up = self.tops.v[(y * w + x) as usize] - high;
                if up > 0. {
                    let steep = up / far;
                    most = most.max(much * steep * steep / (1. + steep * steep));
                }
            }
            sum += most;
        }
        sum / self.ways.len() as f32
    }
}

/// Takes the edges off, without looking at what is under the rock.
async fn even(more: &mut Raster, some: &[usize], wall: &impl Fn(usize) -> bool, work: &mut Work) {
    let w = more.n[0];
    let mut out = Vec::with_capacity(some.len());
    for (n, &i) in some.iter().enumerate() {
        if n % 64 == 0 {
            work.step(4).await;
        }
        let (mut sum, mut all) = (more.v[i] * 4., 4.);
        for (j, much) in [
            (i - 1, 2.),
            (i + 1, 2.),
            (i - w, 2.),
            (i + w, 2.),
            (i - w - 1, 1.),
            (i - w + 1, 1.),
            (i + w - 1, 1.),
            (i + w + 1, 1.),
        ] {
            if !wall(j) {
                sum += more.v[j] * much;
                all += much;
            }
        }
        out.push(sum / all);
    }
    for (&i, v) in some.iter().zip(out) {
        more.v[i] = v;
    }
}

impl Drifts {
    /// `tops`: how high the rock is, and only this one: for sand between two of them both pictures count.
    /// `sand`: how high it lies with what has come to the rock. `far`: so far the picture goes beyond it.
    pub(crate) async fn new(more: Raster, tops: &Raster, sand: &Raster, far: f32, work: &mut Work) -> Self {
        let near = away(tops, |i| tops.v[i] > NONE, work).await;
        let sky = Sky::new(tops, far);
        let [w, h] = more.n;
        let every = w.max(h).div_ceil(SIDE);
        let n = (w.min(h) / every).min(SIDE);
        // the middle of so many
        let mut few = Raster { cell: more.cell * every as f32, n: [n, n], v: vec![0.; n * n], ..more };
        let mut open = Raster { v: vec![1.; n * n], ..few };
        for (i, few) in few.v.iter_mut().enumerate() {
            if i % 16 == 0 {
                work.step(1).await;
            }
            let first = i / n * every * w + i % n * every;
            let all = (0..every * every).map(|k| more.v[first + k / every * w + k % every]);
            *few = all.sum::<f32>() / (every * every) as f32;
            let (x, y) = (i % n, i / n);
            let there = (y * every + every / 2) * w + x * every + every / 2;
            if near[there] * more.cell < far {
                // two of them take about as long as one step
                work.step(i as u32 % 2).await;
                let last = [x, y].map(|k| k.min(n - 1 - k)).into_iter().min().unwrap_or(0);
                let hides = sky.hidden(there, sand.v[there] - more.v[there] + *few);
                open.v[i] = 1. - hides * step(0., EDGE, last as f32 * open.cell);
            }
        }
        // where one of the ways goes just past a corner of the rock, there is a step
        let inner: Vec<usize> =
            (0..n * n).filter(|i| (1..n - 1).contains(&(i % n)) && (1..n - 1).contains(&(i / n))).collect();
        for _ in 0..2 {
            even(&mut open, &inner, &|_| false, work).await;
        }
        let mut map = Vec::with_capacity(n * n);
        for (i, v) in few.v.iter().enumerate() {
            if i % 64 == 0 {
                work.step(1).await;
            }
            let rise = |k: usize, step: usize| match k {
                0 => 0.,
                k if k + 1 == n => 0.,
                _ => (few.v[i + step] - few.v[i - step]) / (2. * few.cell),
            };
            map.push([*v, rise(i % n, 1), rise(i / n, n), open.v[i]].map(|v| half(v) as u16));
        }
        Self { cell: few.cell, more, map, n }
    }

    /// The same for a rock somewhere else.
    pub fn moved(&self, by: [f32; 2]) -> Self {
        Self { more: self.more.moved(by), ..self.clone() }
    }
}

/// The sand without the rock, for the same points as `like`. `middle`: where the middle of everything lies on the land.
pub async fn sand(like: &Raster, land: &Land, middle: [f32; 2], work: &mut Work) -> Raster {
    let mut sand = like.clone();
    for i in 0..sand.v.len() {
        if i % 64 == 0 {
            work.step(8).await;
        }
        let p = sand.point(i);
        sand.v[i] = land.height(p[0] + middle[0], p[1] + middle[1]);
    }
    sand
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::work::now;
    use std::future::Future;
    use std::task::{Context, Poll, Waker};

    /// Two walls that meet, 5 m high, on level ground; and a boulder that stands alone, with the wind from the left.
    #[test]
    fn corners_fill() {
        const N: usize = 160;
        let cell = 0.5;
        let level = Raster { from: [0.; 2], cell, n: [N, N], v: vec![0.; N * N] };
        let mut tops = Raster { v: vec![NONE; N * N], ..level.clone() };
        for i in 0..N * N {
            let [x, y] = tops.point(i);
            let walls = (40. ..42.).contains(&x) && y > 38. || (38. ..40.).contains(&y) && (40. ..65.).contains(&x);
            if walls && y < 62. {
                tops.v[i] = 5.;
            } else if (18. ..20.).contains(&x) && (18. ..20.).contains(&y) {
                tops.v[i] = 1.8;
            }
        }
        let mut work = Work::default();
        let mut pile = Box::pin(pile(&tops, &level, [1., 0.], 5, &mut work));
        let mut context = Context::from_waker(Waker::noop());
        let more = loop {
            if let Poll::Ready(more) = pile.as_mut().poll(&mut context) {
                break more;
            }
        };
        let at = |x: f32, y: f32| more.smooth([x, y]);
        assert!(at(42.8, 40.8) > 0.7, "{} m in the corner", at(42.8, 40.8));
        assert!(at(42.8, 40.8) > 1.3 * at(55., 37.), "{} m before the wall", at(55., 37.));
        assert!(at(22., 19.) > 0.2 && at(24., 19.) < at(22., 19.), "behind a boulder {} m", at(22., 19.));
        assert!(at(16.5, 19.) < 0.05, "before it {} m", at(16.5, 19.));
        assert_eq!(at(70., 10.), 0., "far away");
        // under the rock it may be as steep as it likes
        let open = |i: usize| tops.v[i] == NONE;
        for i in (0..N * N).filter(|i| i % N > 0 && i / N > 0 && open(*i)) {
            assert!((-DUG..=MOST).contains(&more.v[i]));
            for j in [i - 1, i - N] {
                let steep = (more.v[i] - more.v[j]).abs() / cell;
                assert!(!open(j) || steep < STEEP * 1.1, "{steep} at {:?}", more.point(i));
            }
        }
    }

    /// Beside a wall 40 m high, and a block that lies near the edge of the picture: how much of the sky one sees from the sand.
    #[test]
    fn rock_hides_the_sky_softly() {
        const N: usize = 140;
        let level = Raster { from: [0.; 2], cell: 1.1, n: [N, N], v: vec![0.; N * N] };
        let mut tops = Raster { v: vec![NONE; N * N], ..level.clone() };
        for i in 0..N * N {
            let [x, y] = tops.point(i);
            if (70. ..80.).contains(&x) && (30. ..124.).contains(&y) {
                tops.v[i] = 40.;
            } else if (20. ..24.).contains(&x) && y < 3. {
                tops.v[i] = 2.;
            }
        }
        let made = now(Drifts::new(level.clone(), &tops, &level, BY_WALL, &mut Work::default()));
        // numbers of 16 bits between 0 and 1
        let open = made.map.iter().map(|m| f32::from(m[3] & 1023 | 1024) * 2f32.powi(i32::from(m[3] >> 10) - 25));
        let open = Raster { v: open.collect(), ..level };
        let at = |x: f32, y: f32| open.v[open.on([x, y]).unwrap()];
        assert!((0.42..0.62).contains(&at(83., 77.)), "a wall takes half of the sky, and not {}", 1. - at(83., 77.));
        assert!(at(83., 77.) < at(88., 77.) && at(88., 77.) < at(96., 77.) && at(105., 77.) > 0.995);
        let rock = now(away(&tops, |i| tops.v[i] > NONE, &mut Work::default()));
        for i in 0..N * N {
            let (x, y) = (i % N, i / N);
            if x.min(y).min(N - 1 - x).min(N - 1 - y) == 0 && rock[i] > 0. {
                assert!(open.v[i] > 0.995, "one sees where the picture ends: {} at {:?}", open.v[i], open.point(i));
            }
            for j in [(x > 0).then(|| i - 1), (y > 0).then(|| i - N)].into_iter().flatten() {
                let by = (open.v[i] - open.v[j]).abs();
                assert!(rock[i].min(rock[j]) < 3. || by < 0.08, "a step of {by} at {:?}", open.point(i));
            }
        }
    }
}

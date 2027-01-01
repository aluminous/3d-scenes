//! How fast the wind blows over each point of a land. It is driven together where the ground rises, so it is fastest near the
//! crests, and slow in front of a dune and in the hollows between them.
//!
//! The rule is the one by which the dunes have grown (`wind.wgsl`): how hard the wind presses on the ground follows from
//! what the ground does to waves of every length. Here it is worked out once for each square of a land.

use crate::land::{Land, N};
use crate::work::Work;

/// For every second point of a square.
const M: usize = N / 2;
/// How much the height of the ground does to that, and its slope.
pub const LIFT: f32 = 1.68;
pub const LEAN: [f32; 2] = [0.72, 0.86];

pub struct Speeds {
    /// The ground, with the still air behind the dunes on it: that is what the wind goes over.
    roof: Vec<f32>,
    /// How much harder than on flat ground the wind presses.
    more: Vec<f32>,
}

/// A picture of the land with `n` points on each side, `cell` apart. Beyond its edges it begins anew.
struct Grid {
    n: usize,
    cell: f32,
    v: Vec<f32>,
}

impl Grid {
    fn row(&self, y: isize) -> &[f32] {
        &self.v[(y as usize & (self.n - 1)) * self.n..][..self.n]
    }

    /// Half the size. Each point lies in the middle of four of these.
    async fn small(&self, work: &mut Work) -> Self {
        let (n, m) = (self.n / 2, self.n - 1);
        let mut v = Vec::with_capacity(n * n);
        for y in 0..n as isize {
            let r = [-1, 0, 1, 2].map(|k| self.row(2 * y + k));
            let on = |x: usize| 0.125 * (r[0][x] + r[3][x]) + 0.375 * (r[1][x] + r[2][x]);
            v.extend((0..n).map(|x| {
                let x = 2 * x;
                0.125 * (on(x.wrapping_sub(1) & m) + on((x + 2) & m)) + 0.375 * (on(x) + on(x + 1))
            }));
            work.step(1 + n as u32 / 32).await;
        }
        Self { n, cell: self.cell * 2., v }
    }

    /// How hard the wind presses, as far as waves about so long do that. `finest`: there is nothing below it, so it stands for
    /// all that is shorter.
    async fn press(&self, wind: [f32; 2], finest: bool, wider: Option<&[f32]>, work: &mut Work) -> Vec<f32> {
        let (n, m) = (self.n, self.n - 1);
        let (lift, lean) = if finest { (LIFT * 1.75, LEAN[1]) } else { (LIFT, 0.) };
        // the points one and two steps against the wind and with it: each lies between four of these
        let ways = [-1., 1., -2., 2.].map(|s| {
            let [x, y] = wind.map(|w| w * s);
            let (u, v) = (x - x.floor(), y - y.floor());
            (x.floor() as isize as usize, y.floor() as isize, [(1. - u) * (1. - v), u * (1. - v), (1. - u) * v, u * v])
        });
        // what each counts
        let much = [-lift - LEAN[0] - lean * 0.5, -lift + LEAN[0] + lean * 0.5, 0.5 * LEAN[0], -0.5 * LEAN[0]]
            .map(|v| v / self.cell);
        let mut out = Vec::with_capacity(n * n);
        for y in 0..n {
            let here = &self.v[y * n..][..n];
            let mut row: Vec<f32> = here.iter().map(|h| 2. * lift / self.cell * h).collect();
            for ((x0, y0, part), much) in ways.iter().zip(much) {
                let (a, b) = (self.row(y as isize + y0), self.row(y as isize + y0 + 1));
                let part = part.map(|p| p * much);
                for (x, to) in row.iter_mut().enumerate() {
                    let i = x.wrapping_add(*x0) & m;
                    let j = (i + 1) & m;
                    *to += a[i] * part[0] + a[j] * part[1] + b[i] * part[2] + b[j] * part[3];
                }
            }
            if let Some(wider) = wider {
                // between the points of the next smaller picture
                let h = n / 2;
                let (c, o) = (y / 2, (y / 2).wrapping_add(y % 2 * 2).wrapping_sub(1) & (h - 1));
                let (c, o) = (&wider[c * h..][..h], &wider[o * h..][..h]);
                let on = |x: usize| 0.75 * c[x] + 0.25 * o[x];
                for (x, to) in row.iter_mut().enumerate() {
                    let i = x / 2;
                    *to += 0.75 * on(i) + 0.25 * on(i.wrapping_add(x % 2 * 2).wrapping_sub(1) & (h - 1));
                }
            }
            out.extend(row);
            work.step(1 + n as u32 / 12).await;
        }
        out
    }
}

/// What a wider square knows, for every second point of a finer one: smooth between its points.
struct Between {
    /// For each column, and each row: the first of three points, and what they count.
    lines: [Vec<(usize, [f32; 3])>; 2],
}

impl Between {
    fn new(land: &Land, level: usize) -> Self {
        let (l, o) = (&land.levels[level], &land.levels[level - 1]);
        let line = |k: usize| {
            let on = |i: usize| {
                let at = (l.corner[k] - o.corner[k] + 2. * i as f32 * l.cell) / (2. * o.cell);
                let t = at - (at + 0.5).floor();
                let w = [0.5 * (0.5 - t) * (0.5 - t), 0.75 - t * t, 0.5 * (0.5 + t) * (0.5 + t)];
                ((at + 0.5).floor() as isize as usize, w)
            };
            (0..M).map(on).collect()
        };
        Self { lines: [line(0), line(1)] }
    }

    fn row(&self, from: &[f32], y: usize) -> impl Iterator<Item = f32> + '_ {
        let (j, v) = self.lines[1][y];
        let rows = [0, 1, 2].map(|k| &from[((j + k).wrapping_sub(1) & (M - 1)) * M..][..M]);
        let on: Vec<f32> = (0..M).map(|x| rows[0][x] * v[0] + rows[1][x] * v[1] + rows[2][x] * v[2]).collect();
        self.lines[0].iter().map(move |(i, u)| {
            let on = |k: usize| on[(i + k).wrapping_sub(1) & (M - 1)] * u[k];
            on(0) + on(1) + on(2)
        })
    }
}

impl Speeds {
    /// `still`: how far the still air reaches above every second point; `wider`: of the square around this one.
    pub async fn new(land: &Land, level: usize, still: &[f32], wider: Option<&Self>, work: &mut Work) -> Self {
        let l = &land.levels[level];
        let mut roof = Vec::with_capacity(M * M);
        for (y, over) in still.chunks_exact(M).enumerate() {
            let heights = l.heights[2 * y * N..][..N].iter().step_by(2);
            roof.extend(heights.zip(over).map(|(h, o)| h + o.max(0.)));
            work.step(2).await;
        }
        // of a finer square only what the wider one does not know, and nothing at its edges
        let between = wider.map(|w| (w, Between::new(land, level)));
        let mut first = Grid { n: M, cell: 2. * l.cell, v: vec![] };
        if let Some((wider, between)) = &between {
            let fade = |i: usize| {
                let t = (i.min(M - 1 - i) as f32 / (0.06 * M as f32)).min(1.);
                t * t * (3. - 2. * t)
            };
            for (y, row) in roof.chunks_exact(M).enumerate() {
                let known = between.row(&wider.roof, y);
                first.v.extend(row.iter().zip(known).enumerate().map(|(x, (h, k))| (h - k) * fade(x) * fade(y)));
                work.step(8).await;
            }
        } else {
            first.v.clone_from(&roof);
        }
        let mut sizes = vec![first];
        while sizes[sizes.len() - 1].n > 4 {
            sizes.push(sizes[sizes.len() - 1].small(work).await);
        }
        let mut more: Option<Vec<f32>> = None;
        for (k, grid) in sizes.iter().enumerate().rev() {
            more = Some(grid.press(land.wind, k == 0, more.as_deref(), work).await);
        }
        let mut more = more.expect("some sizes");
        if let Some((wider, between)) = &between {
            for (y, row) in more.chunks_exact_mut(M).enumerate() {
                row.iter_mut().zip(between.row(&wider.more, y)).for_each(|(to, v)| *to += v);
                work.step(8).await;
            }
        }
        Self { roof, more }
    }

    /// How fast the wind is at one of the points close to the ground, against flat ground: the pressure goes with the square
    /// of that.
    pub fn at(&self, i: usize) -> f32 {
        (1. + self.more[i]).clamp(0.02, 6.).sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::{Level, Skin};
    use crate::work::now;

    fn speeds(heights: Vec<f32>, cell: f32, wind: [f32; 2]) -> Speeds {
        let level = Level { cell, corner: [0.; 2], heights, skin: Skin::default() };
        let land = Land::new(vec![level.into()], [].into(), wind);
        now(Speeds::new(&land, 0, &vec![0.; M * M], None, &mut Work::default()))
    }

    /// On a dune in Morocco 2.2 m high and 46 m long the wind 11 cm above the sand was 27 % faster than its mean at one place
    /// and 27 % slower at another, and fastest 3.2 m before the crest (Claudin, Wiggs and Andreotti 2013).
    #[test]
    fn a_dune_drives_the_wind_as_measured() {
        for turned in [false, true] {
            let k = 11. * std::f32::consts::TAU / N as f32;
            let on = |i: usize| 1.1 * (k * if turned { i / N } else { i % N } as f32).cos();
            let wind = if turned { [0., 1.] } else { [1., 0.] };
            let s = speeds((0..N * N).map(on).collect(), 0.5, wind);
            let line: Vec<f32> = (0..M).map(|x| s.at(if turned { x * M + 77 } else { 77 * M + x })).collect();
            let mean = line.iter().sum::<f32>() / M as f32;
            let (mut a, mut b) = (0., 0.);
            for (x, v) in line.iter().enumerate() {
                let (sin, cos) = (2. * k * x as f32).sin_cos();
                a += v / mean * cos * 2. / M as f32;
                b += v / mean * sin * 2. / M as f32;
            }
            let (much, before) = (a.hypot(b), -b.atan2(a) / (2. * k));
            println!("{much} faster, {before} m before the crest");
            assert!((0.2..0.36).contains(&much) && (2. ..5.).contains(&before));
        }
    }
}

#[cfg(test)]
mod grown {
    use super::*;
    use crate::charts::all;
    use crate::places::PLACES;
    use crate::scene::load;
    use crate::work::now;

    /// Most crests get more wind than flat ground, and some hollows less than two thirds of that. And a finer square goes on
    /// where the wider one ends.
    #[test]
    fn crests_get_more_wind_than_hollows() {
        for place in [&PLACES[1], &PLACES[3]] {
            let land = load(place.land);
            let charts = now(all(&land, &[], &mut Work::default()));
            let still = |k: usize, i: usize| charts[k].air.over[i / M * 2 * N + i % M * 2] > 0.;
            let sorted = |mut v: Vec<f32>| {
                v.sort_by(f32::total_cmp);
                move |share: f32| v[(v.len() as f32 * share) as usize]
            };
            let open: Vec<usize> = (0..M * M).filter(|i| !still(0, *i)).collect();
            let mean = open.iter().map(|i| charts[0].speeds.at(*i)).sum::<f32>() / open.len() as f32;
            let behind = |i: usize| {
                let on = |v: usize, k: usize| (v as f32 + 1.5 * land.wind[k]).round() as usize & (M - 1);
                on(i / M, 1) * M + on(i % M, 0)
            };
            let edges =
                sorted(open.iter().filter(|i| still(0, behind(**i))).map(|i| charts[0].speeds.at(*i)).collect());
            let open = sorted(open.iter().map(|i| charts[0].speeds.at(*i)).collect());
            println!("{}: mean {mean:.2}, 5 % below {:.2}", place.name, open(0.05));
            println!("  edges: 10 % below {:.2}, half {:.2}, 90 % {:.2}", edges(0.1), edges(0.5), edges(0.9));
            assert!((0.9..1.1).contains(&mean) && open(0.05) < 0.66 && edges(0.5) > 1.2 && edges(0.9) < 2.);

            for k in 1..land.levels.len() {
                let (l, o) = (&land.levels[k], &land.levels[k - 1]);
                let (mut sum, mut many) = (0., 0);
                for i in (0..M * M).filter(|i| [i % M, i / M].iter().any(|v| (8..12).contains(v.min(&(M - 1 - v))))) {
                    let on = |v: usize, c: usize| {
                        let at = l.corner[c] + 2. * v as f32 * l.cell - o.corner[c];
                        (at / (2. * o.cell)).round() as isize as usize & (M - 1)
                    };
                    let j = on(i / M, 1) * M + on(i % M, 0);
                    if !still(k, i) && !still(k - 1, j) {
                        sum += (charts[k].speeds.at(i) - charts[k - 1].speeds.at(j)).abs();
                        many += 1;
                    }
                }
                println!("  square {k} is off by {:.3} at its edge", sum / many as f32);
                assert!(sum / (many as f32) < 0.08);
            }
        }
    }
}

//! The ground: up to three squares of heights, each finer and smaller, one inside the other. They were grown one from the
//! other (`grow`), so they agree along their edges. Meters everywhere; z is up.

use crate::pack::unpack;

/// At most so many squares.
pub const LEVELS: usize = 3;
/// Points along the side of every square.
pub const N: usize = 1024;

pub struct Level {
    pub cell: f32,
    /// Where its first point lies.
    pub corner: [f32; 2],
    pub heights: Vec<f32>,
    /// How deep the sand is, 0 to 1. 0 is bare ground or rock.
    pub sand: Vec<f32>,
}

/// One landscape, or that part of it which one place sees.
pub struct Land {
    /// The widest first. It goes round: what leaves it on one side comes in on the other.
    pub levels: Vec<Level>,
    /// The way the wind blows.
    pub wind: [f32; 2],
}

/// What a sweep over the land finds for every point.
pub struct Sweep {
    /// How far above the ground the line from what stands in the way passes. 0 where nothing does.
    pub over: Vec<f32>,
    /// How far away that is.
    pub far: Vec<f32>,
}

impl Sweep {
    /// Both numbers of every point, one after the other.
    pub fn both(&self) -> Vec<f32> {
        self.over.iter().zip(&self.far).flat_map(|(o, f)| [*o, *f]).collect()
    }
}

/// Reads one level as `grow` wrote it: its cell and corner, the heights, and the depth of the sand on a grid of half the size.
pub fn read(mut bytes: &[u8]) -> Level {
    let mut word = || {
        let (a, rest) = bytes.split_at(4);
        bytes = rest;
        f32::from_le_bytes([a[0], a[1], a[2], a[3]])
    };
    let (cell, corner) = (word(), [word(), word()]);
    let heights = unpack(&mut bytes);
    let thin = unpack(&mut bytes);
    assert_eq!((heights.n, thin.n), (N, N / 2), "land of another size");
    let half = thin.numbers();
    let m = N / 2;
    let sand: Vec<f32> = (0..N * N)
        .map(|i| {
            let (x, y) = (i % N, i / N);
            let (x0, y0) = (x / 2, y / 2);
            let (x1, y1) = ((x0 + x % 2).min(m - 1), (y0 + y % 2).min(m - 1));
            (half[y0 * m + x0] + half[y0 * m + x1] + half[y1 * m + x0] + half[y1 * m + x1]) / 4.
        })
        .collect();
    let mut heights = heights.numbers();
    // A sharp crest that runs askew over a wide grid becomes a row of steps, which show against the sky.
    // It has to be a little wider than the grid.
    if cell >= 2. {
        let sharp = heights.clone();
        for step in [1, N, 1, N] {
            let next = |i: usize, by: usize| {
                if step == 1 {
                    i & !(N - 1) | (i + by) & (N - 1)
                } else {
                    (i + by * N) % (N * N)
                }
            };
            heights =
                (0..N * N).map(|i| 0.25 * (heights[next(i, 1)] + heights[next(i, N - 1)]) + 0.5 * heights[i]).collect();
        }
        // rocks stay rough
        for ((h, sharp), sand) in heights.iter_mut().zip(sharp).zip(&sand) {
            *h = sharp + (*h - sharp) * (sand * 2.).min(1.);
        }
    }
    Level { cell, corner, heights, sand }
}

impl Level {
    pub fn side(&self) -> f32 {
        self.cell * N as f32
    }

    /// 1 inside, 0 along the edge and beyond.
    pub fn weight(&self, x: f32, y: f32) -> f32 {
        let u = (x - self.corner[0]) / self.side();
        let v = (y - self.corner[1]) / self.side();
        let edge = u.min(v).min(1. - u).min(1. - v);
        let t = ((edge - 0.01) / 0.05).clamp(0., 1.);
        t * t * (3. - 2. * t)
    }

    /// The height at a point, on a smooth surface with smooth slopes that passes near all points of the grid.
    fn smooth(&self, x: f32, y: f32) -> f32 {
        let (u, v) = ((x - self.corner[0]) / self.cell, (y - self.corner[1]) / self.cell);
        let (i, j) = ((u + 0.5).floor(), (v + 0.5).floor());
        let w = |t: f32| [0.5 * (0.5 - t) * (0.5 - t), 0.75 - t * t, 0.5 * (0.5 + t) * (0.5 + t)];
        let (wx, wy) = (w(u - i), w(v - j));
        let (i, j) = (i as i32 - 1, j as i32 - 1);
        let mut sum = 0.;
        for (b, wy) in (0..).zip(wy) {
            let row = ((j + b) as usize & (N - 1)) * N;
            for (a, wx) in (0..).zip(wx) {
                sum += wx * wy * self.heights[row + ((i + a) as usize & (N - 1))];
            }
        }
        sum
    }

    /// The slopes toward x and y at every point.
    pub fn slopes(&self) -> Vec<[f32; 2]> {
        let h = &self.heights;
        let by = 0.5 / self.cell;
        (0..N * N)
            .map(|i| {
                let (x, y) = (i % N, i & !(N - 1));
                let near = |a: usize| y + (a & (N - 1));
                let row = |a: usize| (a & (N * N - 1)) + x;
                [(h[near(x + 1)] - h[near(x + N - 1)]) * by, (h[row(y + N)] - h[row(y + N * N - N)]) * by]
            })
            .collect()
    }

    /// Which share of the sky each point sees, on a grid of a quarter of the size.
    pub fn open(&self) -> Vec<f32> {
        const M: usize = N / 4;
        let h = |x: isize, y: isize| {
            let m = N as isize;
            self.heights[(y.rem_euclid(m) * m + x.rem_euclid(m)) as usize]
        };
        (0..M * M)
            .map(|i| {
                let (x, y) = ((i % M * 4) as isize, (i / M * 4) as isize);
                let here = h(x, y);
                let mut shut = 0.;
                for (dx, dy) in [(1, 0), (2, 1), (1, 1), (1, 2), (0, 1), (-1, 2), (-1, 1), (-2, 1)] {
                    let long = ((dx * dx + dy * dy) as f32).sqrt() * self.cell;
                    for side in [1, -1] {
                        let mut steep = 0.0f32;
                        for k in [2, 5, 12, 28, 60] {
                            let far = long * k as f32;
                            steep = steep.max((h(x + side * dx * k, y + side * dy * k) - here) / far);
                        }
                        shut += steep * steep / (1. + steep * steep);
                    }
                }
                1. - shut / 16.
            })
            .collect()
    }
}

impl Land {
    pub fn height(&self, x: f32, y: f32) -> f32 {
        // from the finest: what it leaves open the next one fills
        let (mut left, mut sum) = (1., 0.);
        for level in self.levels.iter().skip(1).rev() {
            let w = level.weight(x, y) * left;
            if w > 0. {
                sum += w * level.smooth(x, y);
                left -= w;
            }
        }
        if left > 0. {
            sum += left * self.levels[0].smooth(x, y);
        }
        sum
    }

    /// Goes over the land away from the sun, or with the wind, and finds what stands in the way of a line that sinks by
    /// `drop` for each meter. `to`: the way it goes. The first squares must have been swept before the ones inside them.
    pub fn sweep(&self, level: usize, to: [f32; 2], drop: f32, wider: Option<&Sweep>) -> Sweep {
        let l = &self.levels[level];
        let long = to[0].hypot(to[1]).max(1e-6);
        let to = [to[0] / long, to[1] / long];
        // rows that the line crosses one after the other
        let across = to[0].abs() > to[1].abs();
        let (main, side) = if across { (to[0], to[1]) } else { (to[1], to[0]) };
        let (stride, next) = if across { (1, N) } else { (N, 1) };
        let shift = -side / main.abs();
        let way = l.cell / main.abs();
        let (whole, part) = (shift.floor() as isize, shift - shift.floor());
        let mut found = Sweep { over: vec![0.; N * N], far: vec![0.; N * N] };
        // the line in the row before: its height, and how far it has come
        let (mut high, mut far) = (vec![-1e9f32; N], vec![0f32; N]);
        let from_wider = |x: f32, y: f32| match wider {
            Some(s) => {
                let w = &self.levels[level - 1];
                let i = |a: f32, k: usize| ((a - w.corner[k]) / w.cell).round() as isize as usize & (N - 1);
                let i = i(y, 1) * N + i(x, 0);
                (w.heights[i] + s.over[i], s.far[i])
            }
            None => (-1e9, 0.),
        };
        let rounds = if wider.is_none() { 2 } else { 1 };
        for round in 0..rounds {
            for r in 0..N {
                let line = if main > 0. { r } else { N - 1 - r };
                let before = (high.clone(), far.clone());
                for s in 0..N {
                    let i = line * stride + s * next;
                    let ground = l.heights[i];
                    let k = s as isize + whole;
                    let inside = wider.is_none() || (r > 0 && k >= 0 && k + 1 < N as isize);
                    let (h, d) = if inside {
                        let (a, b) = (k as usize & (N - 1), (k + 1) as usize & (N - 1));
                        (
                            before.0[a] * (1. - part) + before.0[b] * part - way * drop,
                            before.1[a] * (1. - part) + before.1[b] * part + way,
                        )
                    } else {
                        let (x, y) = if across { (line, s) } else { (s, line) };
                        from_wider(l.corner[0] + x as f32 * l.cell, l.corner[1] + y as f32 * l.cell)
                    };
                    if h > ground {
                        (high[s], far[s]) = (h, d);
                        if round + 1 == rounds {
                            found.over[i] = h - ground;
                            found.far[i] = d;
                        }
                    } else {
                        (high[s], far[s]) = (ground, 0.);
                        if round + 1 == rounds {
                            // how far the line passes below the ground: soft edges need it
                            found.over[i] = (h - ground).max(-40.);
                            found.far[i] = d.min(4000.);
                        }
                    }
                }
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wall() -> Land {
        // a wall 10 m high across x = 200, 10 m thick
        let heights = (0..N * N).map(|i| if (200..210).contains(&(i % N)) { 10. } else { 0. }).collect();
        Land { levels: vec![Level { cell: 1., corner: [0.; 2], heights, sand: vec![1.; N * N] }], wind: [1., 0.] }
    }

    #[test]
    fn shade_is_as_long_as_it_should_be() {
        let land = wall();
        for to in [[1., 0.], [1., 0.6], [1., -0.9]] {
            let long = f32::hypot(to[0], to[1]);
            let s = land.sweep(0, to, 0.2, None);
            // the line has sunk to the ground after 50 m along its way
            let row = 500 * N;
            let end = (210..N).find(|x| s.over[row + x] <= 0.).unwrap();
            let expected = 209. + 50. * to[0] / long;
            assert!((end as f32 - expected).abs() < 3., "{to:?}: {end}, not {expected}");
        }
        let s = land.sweep(0, [-1., 0.], 0.2, None);
        assert!(s.over[180] > 0. && s.over[230] <= 0.);
    }

    #[test]
    fn heights_are_smooth() {
        let land = wall();
        assert_eq!(land.height(100.3, 20.7), 0.);
        assert!((land.height(204.5, 20.7) - 10.).abs() < 1e-4);
        assert!((land.height(204.5 + 1024., 20.7 - 2048.) - 10.).abs() < 1e-4);
    }
}

#[cfg(test)]
mod grown {
    use super::N;
    use crate::places::{Place, PLACES};
    use crate::scene::load;

    /// Dry sand holds up to 34 degrees or so, and the wind does not make it steeper.
    #[test]
    fn sand_is_never_too_steep() {
        for (i, Place { name, land, .. }) in PLACES.iter().enumerate() {
            if PLACES[..i].iter().any(|p| p.land == *land) {
                continue;
            }
            for level in &load(*land).levels {
                // away from rocks, whose own slopes show through thin sand
                let deep = |i: usize| {
                    (0..25)
                        .all(|k| level.sand[(i + (k % 5 * 2) + (k / 5 * 2) * N + N * N - 4 * N - 4) % (N * N)] > 0.95)
                };
                let slopes = level.slopes();
                let mut steep: Vec<f32> = (0..N * N)
                    .filter(|i| [i % N, i / N].iter().all(|k| (3..N - 3).contains(k)) && deep(*i))
                    .map(|i| slopes[i][0].hypot(slopes[i][1]).atan().to_degrees())
                    .collect();
                let over = steep.iter().filter(|s| **s > 35.5).count() as f32 / steep.len() as f32;
                let k = steep.len() / 1000;
                let most = *steep.select_nth_unstable_by(k, |a, b| b.total_cmp(a)).1;
                println!(
                    "{name}, {} m: 1 in 1000 is steeper than {most:.1} degrees, {:.3} % than 35.5",
                    level.cell,
                    over * 100.
                );
                assert!(over < 0.01, "{name}: too steep");
            }
        }
    }
}

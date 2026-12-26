//! Wind and sand on a grid. One step: how hard the wind presses on the ground, how much sand it carries, where that comes to
//! rest, and what slides down slopes that got too steep. Lengths are in meters.

use rayon::prelude::*;
use rustfft::num_complex::Complex32;
use rustfft::{Fft, FftPlanner};
use std::sync::Arc;

/// How the pressure of the wind answers to the ground: with its height, and with its slope toward the wind.
const LIFT: f32 = 3.6;
const LEAN: f32 = 1.9;
/// The pressure at which sand starts to move, as a share of that on flat ground.
const THRESHOLD: f32 = 0.55;
/// Behind a crest the air stands still up to a line that falls by this much.
const POCKET: f32 = 0.249; // tan 14 degrees
/// The slope at which sand comes to rest.
const REPOSE: f32 = 0.637; // tan 32.5 degrees

/// Land: `rock` below, `sand` on top of it.
#[derive(Clone)]
pub struct Land {
    pub n: usize,
    pub cell: f32,
    pub sand: Vec<f32>,
    pub rock: Vec<f32>,
    /// The far edge joins the near one, as on a globe. Otherwise nothing changes along the edges.
    pub round: bool,
}

/// What blows, and for how long.
#[derive(Clone, Copy)]
pub struct Wind {
    /// Where it blows to, in degrees from x toward y.
    pub to: f32,
    pub strength: f32,
    pub dt: f32,
    /// Meters until the wind carries all it can, and meters of sideways creep. Both grow with the dunes that are wanted.
    pub reach: f32,
    pub creep: f32,
}

/// What the wind does to the ground at one moment.
pub struct Blow {
    pub flux: Vec<f32>,
}

pub struct Sim {
    n: usize,
    there: Arc<dyn Fft<f32>>,
    back: Arc<dyn Fft<f32>>,
}

/// Turns the grid by quarters, `(x, y)` to `(-y, x)` each.
fn turn(from: &[f32], n: usize, quarters: usize) -> Vec<f32> {
    let mut to = vec![0.; n * n];
    to.par_chunks_mut(n).enumerate().for_each(|(y, row)| {
        for (x, v) in row.iter_mut().enumerate() {
            // where this point was before
            let (i, j) = match quarters % 4 {
                0 => (x, y),
                1 => (y, n - 1 - x),
                2 => (n - 1 - x, n - 1 - y),
                _ => (n - 1 - y, x),
            };
            *v = from[j * n + i];
        }
    });
    to
}

/// Between two points of a row that goes round.
struct Between {
    whole: isize,
    part: f32,
}

impl Between {
    fn new(shift: f32) -> Self {
        Self { whole: shift.floor() as isize, part: shift - shift.floor() }
    }
    fn fill(&self, row: &[f32], out: &mut [f32]) {
        let n = row.len() as isize;
        for (x, v) in out.iter_mut().enumerate() {
            let i = (x as isize + self.whole).rem_euclid(n);
            let k = if i + 1 == n { 0 } else { i + 1 };
            *v = row[i as usize] * (1. - self.part) + row[k as usize] * self.part;
        }
    }
}

impl Sim {
    pub fn new(n: usize) -> Self {
        let mut p = FftPlanner::new();
        Self { n, there: p.plan_fft_forward(n), back: p.plan_fft_inverse(n) }
    }

    fn transpose(&self, a: &[Complex32]) -> Vec<Complex32> {
        let n = self.n;
        let mut b = vec![Complex32::default(); n * n];
        b.par_chunks_mut(n * 16).enumerate().for_each(|(band, rows)| {
            for x0 in (0..n).step_by(16) {
                for (r, row) in rows.chunks_mut(n).enumerate() {
                    for x in x0..(x0 + 16).min(n) {
                        row[x] = a[x * n + band * 16 + r];
                    }
                }
            }
        });
        b
    }

    /// The pressure of the wind over a surface, for a wind whose direction is `(wx, wy)`.
    fn pressure(&self, h: &[f32], cell: f32, wx: f32, wy: f32, strength: f32) -> Vec<f32> {
        let n = self.n;
        let mut a: Vec<Complex32> = h.par_iter().map(|v| Complex32::new(*v, 0.)).collect();
        let run = |f: &Arc<dyn Fft<f32>>, a: &mut Vec<Complex32>| a.par_chunks_mut(n).for_each(|r| f.process(r));
        run(&self.there, &mut a);
        a = self.transpose(&a);
        run(&self.there, &mut a);
        let k = |i: usize| {
            let i = if i * 2 > n { i as f32 - n as f32 } else { i as f32 };
            i * std::f32::consts::TAU / (n as f32 * cell)
        };
        let scale = 1. / (n * n) as f32;
        // rows and columns have changed places
        a.par_chunks_mut(n).enumerate().for_each(|(i, row)| {
            let kx = k(i);
            for (j, v) in row.iter_mut().enumerate() {
                let ky = k(j);
                let along = kx * wx + ky * wy;
                let all = (kx * kx + ky * ky).sqrt().max(1e-9);
                let soft = (-(all * cell * 0.8).powi(2)).exp();
                *v *= Complex32::new(LIFT * along.abs(), LEAN * along) * (along.abs() / all * soft * scale);
            }
        });
        run(&self.back, &mut a);
        a = self.transpose(&a);
        run(&self.back, &mut a);
        a.par_iter().map(|v| (strength * (1. + v.re)).clamp(0., 4.)).collect()
    }

    /// One step. Returns what moved.
    pub fn step(&self, land: &mut Land, wind: Wind) -> Blow {
        let n = self.n;
        let cell = land.cell;
        // turned so that the wind goes from row to row
        let quarters = ((90. - wind.to) / 90.).round();
        let rest = (wind.to + quarters * 90. - 90.).to_radians();
        let quarters = quarters.rem_euclid(4.) as usize;
        let mut sand = turn(&land.sand, n, quarters);
        let rock = turn(&land.rock, n, quarters);
        let ground: Vec<f32> = sand.iter().zip(&rock).map(|(s, r)| s + r).collect();
        let (wx, wy) = (-rest.sin(), rest.cos());
        // from one row to the next it goes this far to the side
        let shift = wx / wy;
        let way = cell / wy;
        let turns = if land.round { 2 } else { 1 };

        // the ground with the pockets of still air filled up
        let mut roof = ground.clone();
        let from = Between::new(-shift);
        let mut above = if land.round { ground[(n - 1) * n..].to_vec() } else { ground[..n].to_vec() };
        let mut moved = vec![0.; n];
        for _ in 0..turns {
            for y in 0..n {
                from.fill(&above, &mut moved);
                let row = &mut roof[y * n..(y + 1) * n];
                for x in 0..n {
                    row[x] = ground[y * n + x].max(moved[x] - way * POCKET);
                }
                above.copy_from_slice(row);
            }
        }

        let press = if land.round {
            self.pressure(&roof, cell, wx, wy, wind.strength)
        } else {
            let mean = roof.iter().sum::<f32>() / (n * n) as f32;
            let calm: Vec<f32> =
                roof.par_iter().enumerate().map(|(i, h)| (h - mean) * inside(i % n, i / n, n, 0.12)).collect();
            self.pressure(&calm, cell, wx, wy, wind.strength)
        };
        let full: Vec<f32> = (0..n * n)
            .into_par_iter()
            .map(|i| {
                let still = 1. - ((roof[i] - ground[i]) / (0.15 * cell.min(2.))).min(1.);
                let p = press[i] * still;
                (p - THRESHOLD).max(0.) * p.sqrt()
            })
            .collect();

        // the wind picks up and drops
        let hurry = way / wind.reach;
        let mut flux = vec![0.; n * n];
        let mut change = vec![0.; n * n];
        let mut q = if land.round { full[(n - 1) * n..].to_vec() } else { full[..n].to_vec() };
        for _ in 0..turns {
            for y in 0..n {
                from.fill(&q, &mut moved);
                for x in 0..n {
                    let i = y * n + x;
                    let v = ((moved[x] + hurry * full[i]) / (1. + hurry)).min(moved[x] + sand[i] * way / wind.dt);
                    q[x] = v;
                    flux[i] = v;
                    change[i] = (moved[x] - v) * wind.dt / way;
                }
            }
        }

        // grains also creep down the slope, sideways most
        let c = wind.dt * wind.creep / (cell * cell);
        // the wind has taken its share before
        let left: Vec<f32> = sand.iter().zip(&change).map(|(s, c)| (s + c).max(0.)).collect();
        let wrap = |i: usize, d: isize| (i as isize + d).rem_euclid(n as isize) as usize;
        let creep = |a: usize, b: usize, share: f32| {
            let drop = ground[a] - ground[b];
            let from = if drop > 0. { a } else { b };
            let much = (share * 0.5 * (flux[a] + flux[b]) + 0.04).min(0.2 / c) * c * drop;
            much.clamp(-0.24 * left[from], 0.24 * left[from])
        };
        let new: Vec<f32> = (0..n * n)
            .into_par_iter()
            .map(|i| {
                let (x, y) = (i % n, i / n);
                let (l, r) = (y * n + wrap(x, -1), y * n + wrap(x, 1));
                let (u, d) = (wrap(y, -1) * n + x, wrap(y, 1) * n + x);
                let slid = creep(l, i, 1.) - creep(i, r, 1.) + creep(u, i, 0.3) - creep(i, d, 0.3);
                left[i] + slid
            })
            .collect();
        sand = new;
        let back = (4 - quarters) % 4;
        let new = turn(&sand, n, back);
        if land.round {
            land.sand = new;
        } else {
            land.sand
                .par_iter_mut()
                .enumerate()
                .for_each(|(i, s)| *s += (new[i] - *s) * inside(i % n, i / n, n, 0.12));
        }
        land.sand.par_iter_mut().for_each(|s| *s = s.max(0.));
        Blow { flux: turn(&flux, n, back) }
    }
}

/// 1 inside, 0 along the edges.
pub fn inside(x: usize, y: usize, n: usize, edge: f32) -> f32 {
    let far = x.min(y).min(n - 1 - x).min(n - 1 - y) as f32 / (n as f32 * edge);
    let t = far.min(1.);
    t * t * (3. - 2. * t)
}

/// Sand slides down wherever the ground is steeper than it can lie.
pub fn slide(land: &mut Land, rounds: usize) {
    let n = land.n;
    let cell = land.cell;
    const NEXT: [(isize, isize, f32); 8] = [
        (-1, 0, 1.),
        (1, 0, 1.),
        (0, -1, 1.),
        (0, 1, 1.),
        (-1, -1, std::f32::consts::SQRT_2),
        (1, -1, std::f32::consts::SQRT_2),
        (-1, 1, std::f32::consts::SQRT_2),
        (1, 1, std::f32::consts::SQRT_2),
    ];
    let round = land.round;
    let at = |x: usize, y: usize, dx: isize, dy: isize| -> Option<usize> {
        let (i, j) = (x as isize + dx, y as isize + dy);
        let m = n as isize;
        if round {
            Some((j.rem_euclid(m) * m + i.rem_euclid(m)) as usize)
        } else {
            (i >= 0 && j >= 0 && i < m && j < m).then_some((j * m + i) as usize)
        }
    };
    for _ in 0..rounds {
        let ground: Vec<f32> = land.sand.par_iter().zip(&land.rock).map(|(s, r)| s + r).collect();
        let over = |a: f32, b: f32, far: f32| ((a - b) - REPOSE * cell * far).max(0.) * 0.1;
        // how much of what wants to go can go
        let sand = &land.sand;
        let share: Vec<f32> = (0..n * n)
            .into_par_iter()
            .map(|i| {
                let (x, y) = (i % n, i / n);
                let out: f32 = NEXT
                    .iter()
                    .filter_map(|&(dx, dy, far)| at(x, y, dx, dy).map(|k| over(ground[i], ground[k], far)))
                    .sum();
                if out > sand[i] {
                    sand[i] / out
                } else {
                    1.
                }
            })
            .collect();
        let new: Vec<f32> = (0..n * n)
            .into_par_iter()
            .map(|i| {
                let (x, y) = (i % n, i / n);
                let mut s = sand[i];
                for &(dx, dy, far) in &NEXT {
                    if let Some(k) = at(x, y, dx, dy) {
                        s += over(ground[k], ground[i], far) * share[k] - over(ground[i], ground[k], far) * share[i];
                    }
                }
                s.max(0.)
            })
            .collect();
        land.sand = new;
    }
}

impl Land {
    pub fn ground(&self) -> Vec<f32> {
        self.sand.iter().zip(&self.rock).map(|(s, r)| s + r).collect()
    }

    /// The height between the points of the grid, on a smooth curve.
    pub fn curve(&self, a: &[f32], x: f32, y: f32) -> f32 {
        let n = self.n as isize;
        let (fx, fy) = (x.floor(), y.floor());
        let w = |t: f32| {
            // Catmull and Rom
            [
                ((-0.5 * t + 1.) * t - 0.5) * t,
                (1.5 * t - 2.5) * t * t + 1.,
                ((-1.5 * t + 2.) * t + 0.5) * t,
                (0.5 * t - 0.5) * t * t,
            ]
        };
        let (wx, wy) = (w(x - fx), w(y - fy));
        let mut sum = 0.;
        for (j, b) in (-1..).zip(wy) {
            for (i, a_) in (-1..).zip(wx) {
                let (mut i, mut j) = (fx as isize + i, fy as isize + j);
                if self.round {
                    (i, j) = (i.rem_euclid(n), j.rem_euclid(n));
                } else {
                    (i, j) = (i.clamp(0, n - 1), j.clamp(0, n - 1));
                }
                sum += a_ * b * a[(j * n + i) as usize];
            }
        }
        sum
    }
}

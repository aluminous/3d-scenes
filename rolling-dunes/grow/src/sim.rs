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

/// The wider land that a window is cut from. The wind comes in from there.
#[derive(Clone, Copy)]
pub struct Around<'a> {
    pub land: &'a Land,
    /// Where the window begins on it, in meters.
    pub corner: [f32; 2],
    pub around: Option<&'a Around<'a>>,
}

/// The air over a land, on its grid turned as the wind goes.
struct Air {
    ground: Vec<f32>,
    /// The ground with the pockets of still air filled up.
    roof: Vec<f32>,
    /// The same without the finest bumps, which are too small to change the pressure.
    soft: Vec<f32>,
    /// How much harder the wind presses than on flat ground, as a share of that.
    more: Vec<f32>,
}

/// How a grid is turned so that the wind goes from row to row.
#[derive(Clone, Copy)]
struct Turned {
    quarters: usize,
    /// The way of the wind there.
    to: [f32; 2],
    /// From one row to the next: how many cells it goes, and how many of them to the side.
    way: f32,
    shift: f32,
}

impl Turned {
    /// `to`: in degrees from x toward y.
    fn new(to: f32) -> Self {
        let quarters = ((90. - to) / 90.).round();
        let rest = (to + quarters * 90. - 90.).to_radians();
        let to = [-rest.sin(), rest.cos()];
        Self { quarters: quarters.rem_euclid(4.) as usize, to, way: 1. / to[1], shift: to[0] / to[1] }
    }
    fn there(self, v: &[f32], n: usize) -> Vec<f32> {
        turn(v, n, self.quarters)
    }
    fn back(self, v: &[f32], n: usize) -> Vec<f32> {
        turn(v, n, (4 - self.quarters) % 4)
    }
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

/// Between two points of a row, which goes round or goes on as it ends.
struct Between {
    whole: isize,
    part: f32,
    round: bool,
}

impl Between {
    fn new(shift: f32, round: bool) -> Self {
        Self { whole: shift.floor() as isize, part: shift - shift.floor(), round }
    }
    fn fill(&self, row: &[f32], out: &mut [f32]) {
        let n = row.len() as isize;
        for (x, v) in out.iter_mut().enumerate() {
            let i = x as isize + self.whole;
            let (i, k) = if self.round {
                let i = i.rem_euclid(n);
                (i, if i + 1 == n { 0 } else { i + 1 })
            } else {
                (i.clamp(0, n - 1), (i + 1).clamp(0, n - 1))
            };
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

    /// How much harder than on flat ground the wind presses on a surface, and the surface without its finest bumps.
    fn pressure(&self, h: &[f32], cell: f32, [wx, wy]: [f32; 2]) -> (Vec<f32>, Vec<f32>) {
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
                // two answers at once: one in the real part, the other in the imaginary part
                let press = Complex32::new(LIFT * along.abs(), LEAN * along) * (along.abs() / all);
                *v *= (press + Complex32::i()) * (soft * scale);
            }
        });
        run(&self.back, &mut a);
        a = self.transpose(&a);
        run(&self.back, &mut a);
        a.par_iter().map(|v| (v.re, v.im)).unzip()
    }

    /// The air over a land. A window adds only what is finer there than in the land around it.
    fn air(&self, land: &Land, wind: Turned, around: Option<&Around>) -> Air {
        let n = self.n;
        assert_eq!(land.n, n);
        let ground = wind.there(&land.ground(), n);
        let wide = around.map(|a| {
            let air = self.air(a.land, wind, a.around);
            let part = |v: &[f32]| wind.there(&a.land.part(&wind.back(v, n), n, land.cell, a.corner), n);
            Air { ground: vec![], roof: part(&air.roof), soft: part(&air.soft), more: part(&air.more) }
        });

        let mut roof = ground.clone();
        if let Some(wide) = &wide {
            // pockets that begin outside
            for k in 0..n {
                for i in [k, (n - 1) * n + k, k * n, k * n + n - 1] {
                    roof[i] = roof[i].max(wide.roof[i]);
                }
            }
        }
        let from = Between::new(-wind.shift, land.round);
        let drop = land.cell * wind.way * POCKET;
        let mut above = if land.round { roof[(n - 1) * n..].to_vec() } else { roof[..n].to_vec() };
        let mut moved = vec![0.; n];
        for _ in 0..if land.round { 2 } else { 1 } {
            for row in roof.chunks_exact_mut(n) {
                from.fill(&above, &mut moved);
                for (h, m) in row.iter_mut().zip(&moved) {
                    *h = h.max(m - drop);
                }
                above.copy_from_slice(row);
            }
        }

        let Some(wide) = wide else {
            let (more, soft) = self.pressure(&roof, land.cell, wind.to);
            return Air { ground, roof, soft, more };
        };
        let fine: Vec<f32> =
            (0..n * n).into_par_iter().map(|i| (roof[i] - wide.soft[i]) * inside(i % n, i / n, n, 0.06)).collect();
        let (mut more, mut soft) = self.pressure(&fine, land.cell, wind.to);
        more.iter_mut().zip(&wide.more).for_each(|(a, b)| *a += b);
        soft.iter_mut().zip(&wide.soft).for_each(|(a, b)| *a += b);
        Air { ground, roof, soft, more }
    }

    /// One step. Returns what moved.
    pub fn step(&self, land: &mut Land, wind: Wind, around: Option<&Around>) -> Blow {
        let n = self.n;
        let cell = land.cell;
        let turned = Turned::new(wind.to);
        let Air { ground, roof, more, .. } = self.air(land, turned, around);
        let mut sand = turned.there(&land.sand, n);
        let full: Vec<f32> = (0..n * n)
            .into_par_iter()
            .map(|i| {
                let press = (wind.strength * (1. + more[i])).clamp(0., 4.);
                let still = 1. - ((roof[i] - ground[i]) / (0.15 * cell.min(2.))).min(1.);
                let p = press * still;
                (p - THRESHOLD).max(0.) * p.sqrt()
            })
            .collect();

        // the wind picks up and drops
        let way = cell * turned.way;
        let hurry = way / wind.reach;
        let from = Between::new(-turned.shift, land.round);
        let mut moved = vec![0.; n];
        let mut flux = vec![0.; n * n];
        let mut change = vec![0.; n * n];
        let mut q = if land.round { full[(n - 1) * n..].to_vec() } else { full[..n].to_vec() };
        for _ in 0..if land.round { 2 } else { 1 } {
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
        let new = turned.back(&sand, n);
        if land.round {
            land.sand = new;
        } else {
            land.sand.par_iter_mut().enumerate().for_each(|(i, s)| *s += (new[i] - *s) * inside(i % n, i / n, n, 0.12));
        }
        land.sand.par_iter_mut().for_each(|s| *s = s.max(0.));
        Blow { flux: turned.back(&flux, n) }
    }
}

/// 1 inside, 0 along the edges.
fn inside(x: usize, y: usize, n: usize, edge: f32) -> f32 {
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

/// Lets sand slide down from the highest point to the lowest, so that in one go it gets all the way to the foot.
pub fn cascade(land: &mut Land) {
    let (n, round) = (land.n, land.round);
    let mut ground = land.ground();
    let mut order: Vec<u32> = (0..(n * n) as u32).filter(|i| land.sand[*i as usize] > 0.).collect();
    order.par_sort_unstable_by(|a, b| ground[*b as usize].total_cmp(&ground[*a as usize]).then(a.cmp(b)));
    let straight = REPOSE * land.cell;
    for i in order {
        let i = i as usize;
        let (x, y) = (i % n, i / n);
        if !round && (x == 0 || y == 0 || x == n - 1 || y == n - 1) {
            continue;
        }
        let (l, r) = ((x + n - 1) % n, (x + 1) % n);
        let (u, d) = ((y + n - 1) % n * n, (y + 1) % n * n);
        let next = [y * n + l, y * n + r, u + x, d + x, u + l, u + r, d + l, d + r];
        let mut over = [0f32; 8];
        let (mut all, mut most) = (0., 0f32);
        for (k, o) in over.iter_mut().enumerate() {
            let far = if k < 4 { straight } else { straight * std::f32::consts::SQRT_2 };
            *o = (ground[i] - ground[next[k]] - far).max(0.);
            all += *o;
            most = most.max(*o);
        }
        if all <= 0. {
            continue;
        }
        // after this the steepest way is just as steep as sand can lie
        let goes = (most / (1. + most / all)).min(land.sand[i]);
        land.sand[i] -= goes;
        ground[i] -= goes;
        for (o, k) in over.iter().zip(next) {
            land.sand[k] += goes * o / all;
            ground[k] += goes * o / all;
        }
    }
}

/// Moves sand down slopes that are too steep over many cells: found on a grid four times as wide, where they are short.
fn settle_wide(land: &mut Land) {
    let (n, m) = (land.n, land.n / 4);
    let wide = |v: &[f32]| -> Vec<f32> {
        (0..m * m)
            .map(|i| {
                let (x, y) = (i % m * 4, i / m * 4);
                (0..16).map(|k| v[(y + k / 4) * n + x + k % 4]).sum::<f32>() / 16.
            })
            .collect()
    };
    let before = wide(&land.sand);
    let mut small =
        Land { n: m, cell: land.cell * 4., sand: before.clone(), rock: wide(&land.rock), round: land.round };
    settle(&mut small);
    let change: Vec<f32> = small.sand.iter().zip(&before).map(|(a, b)| a - b).collect();
    let total: f64 = land.sand.iter().map(|v| f64::from(*v)).sum();
    let round = land.round;
    land.sand.par_iter_mut().enumerate().for_each(|(i, s)| {
        let at = |k: usize| {
            let v = (k as f32 - 1.5) / 4.;
            let (a, t) = (v.floor(), v - v.floor());
            let to = |a: f32| {
                let a = a as isize;
                (if round { a.rem_euclid(m as isize) } else { a.clamp(0, m as isize - 1) }) as usize
            };
            (to(a), to(a + 1.), t)
        };
        let ((x0, x1, u), (y0, y1, v)) = (at(i % n), at(i / n));
        let row = |y: usize| change[y * m + x0] * (1. - u) + change[y * m + x1] * u;
        *s = (*s + row(y0) * (1. - v) + row(y1) * v).max(0.);
    });
    // where there was less sand than should have gone, some came from nowhere
    let now: f64 = land.sand.iter().map(|v| f64::from(*v)).sum();
    let by = (total / now.max(1e-9)) as f32;
    land.sand.par_iter_mut().for_each(|s| *s *= by);
}

/// Lets sand slide until hardly any of it lies steeper than 35.5 degrees: between the eight ways it can go it lies a little
/// steeper than along them. Returns how often it slid, and which share still is too steep.
pub fn settle(land: &mut Land) -> (usize, f32) {
    let (n, cell) = (land.n, land.cell);
    let mut rounds = 0;
    loop {
        let ground = land.ground();
        let steep = (n + 1..n * (n - 1) - 1)
            .into_par_iter()
            .filter(|i| {
                let (dx, dy) = (ground[i + 1] - ground[i - 1], ground[i + n] - ground[i - n]);
                land.sand[*i] > cell && dx.hypot(dy) > REPOSE * 1.12 * 2. * cell
            })
            .count();
        let share = steep as f32 / (n * n) as f32;
        if share < 0.001 || rounds >= 200 {
            return (rounds, share);
        }
        if n > 128 && rounds % 40 == 0 {
            settle_wide(land);
        }
        for _ in 0..10 {
            cascade(land);
        }
        rounds += 10;
    }
}

impl Land {
    pub fn ground(&self) -> Vec<f32> {
        self.sand.iter().zip(&self.rock).map(|(s, r)| s + r).collect()
    }

    /// What lies on this grid, on a finer one: `n` points of `cell` meters each way, from `corner` on.
    pub fn part(&self, a: &[f32], n: usize, cell: f32, corner: [f32; 2]) -> Vec<f32> {
        (0..n * n)
            .into_par_iter()
            .map(|i| {
                let x = ((i % n) as f32 * cell + corner[0]) / self.cell;
                let y = ((i / n) as f32 * cell + corner[1]) / self.cell;
                self.curve(a, x, y)
            })
            .collect()
    }

    /// The height between the points of the grid, on a smooth curve.
    fn curve(&self, a: &[f32], x: f32, y: f32) -> f32 {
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

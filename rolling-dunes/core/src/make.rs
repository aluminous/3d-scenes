//! Makes new lands, on the device that shows them. First come the giants, piled up over thousands of years by winds from all
//! sides, where the bedrock lets them. Then the wind of today lets younger dunes run over them. And where somebody looks from
//! close by, the same goes on more finely. All of that hangs on one number, and the wind does it on the graphics card
//! (`wind.rs`).

use crate::bedrock::Bedrock;
use crate::gpu::*;
use crate::rocks::{noise, Outcrop};
use crate::wind::{Bench, Wind, Works, AT_ONCE};
use crate::work::{now, Bits, Work};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use wgpu::*;

/// What kind of land.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A great sand sea: 8 km, with giants.
    Erg,
    /// Ridges of one wind: 2 km.
    Pan,
}

/// The way the wind of today blows, in degrees from x toward y. Light, ripples and dust of all places go with it.
pub const TODAY: [f32; 2] = [35., 80.];
/// How far below the hollows between the dunes the hard ground lies: the wind never gets down to it.
pub const DEEP: f32 = 30.;
/// So much sand at least covers the plate of rock wherever nothing stands out of it.
pub(crate) const COVER: f32 = 1.2;

/// Sand and what is below it.
#[derive(Clone)]
pub struct Ground {
    /// Points from left to right, and rows.
    pub size: [usize; 2],
    pub cell: f32,
    /// Where its first point lies.
    pub corner: [f32; 2],
    pub sand: Vec<f32>,
    pub rock: Vec<f32>,
    /// It goes round.
    pub round: bool,
    /// Where an outcrop stands. It is drawn by itself (`rocks.rs`).
    pub stone: Vec<bool>,
}

/// Fills in what is not `known`, as if a cloth were stretched from side to side.
async fn fill(v: &mut [f32], known: &[bool], size: [usize; 2], round: bool, work: &mut Work) {
    let missing: Vec<usize> = (0..v.len()).filter(|i| !known[*i]).collect();
    if missing.is_empty() {
        return;
    }
    // ever smaller pictures of what is known, until nothing is missing
    let mut all = vec![(v.to_vec(), known.iter().map(|k| f32::from(u8::from(*k))).collect::<Vec<f32>>())];
    let mut m = size;
    while m[0].min(m[1]) > 1 && all[all.len() - 1].1.contains(&0.) {
        let (from, much) = &all[all.len() - 1];
        let half = m.map(|m| m / 2);
        let next = (0..half[0] * half[1]).map(|i| {
            let i = i / half[0] * 2 * m[0] + i % half[0] * 2;
            let four = [i, i + 1, i + m[0], i + m[0] + 1];
            let sum: f32 = four.iter().map(|k| much[*k]).sum();
            let v = four.iter().map(|k| much[*k] * from[*k]).sum::<f32>() / sum.max(1e-6);
            (v, (sum / 4.).min(1.))
        });
        let next = next.unzip();
        work.stop().await;
        all.push(next);
        m = half;
    }
    while let Some((small, _)) = all.pop() {
        let Some((to, much)) = all.last_mut() else { break };
        let half = m;
        m = m.map(|m| m * 2);
        for i in (0..m[0] * m[1]).filter(|i| much[*i] < 1.) {
            let line = |k: usize, half: usize| {
                let near = k as i32 / 2 + if k % 2 == 0 { -1 } else { 1 };
                let h = half as i32;
                [k / 2, if round { near.rem_euclid(h) } else { near.clamp(0, h - 1) } as usize]
            };
            let ([x, a], [y, b]) = (line(i % m[0], half[0]), line(i / m[0], half[1]));
            let far = 0.75 * small[b * half[0] + x] + 0.25 * small[b * half[0] + a];
            let wide = 0.75 * (0.75 * small[y * half[0] + x] + 0.25 * small[y * half[0] + a]) + 0.25 * far;
            to[i] = to[i] * much[i] + wide * (1. - much[i]);
        }
        if m == size {
            v.copy_from_slice(to);
        }
        work.stop().await;
    }
    let [w, h] = size;
    for _ in 0..60 {
        for i in &missing {
            let (x, y) = (i % w, i / w);
            let near = if round {
                [y * w + (x + 1) % w, y * w + (x + w - 1) % w, (y + 1) % h * w + x, (y + h - 1) % h * w + x]
            } else {
                let (l, r) = (x.saturating_sub(1), (x + 1).min(w - 1));
                [y * w + r, y * w + l, (y + 1).min(h - 1) * w + x, y.saturating_sub(1) * w + x]
            };
            v[*i] += (near.iter().map(|k| v[*k]).sum::<f32>() / 4. - v[*i]) * 1.7;
        }
        work.step(1 + missing.len() as u32 / 100).await;
    }
}

impl Ground {
    /// Its surface as if there were only sand, which goes on under the rocks that stand out of it.
    pub fn sands(&self) -> Vec<f32> {
        now(self.all_sands(&mut Work::default()))
    }

    pub(crate) async fn all_sands(&self, work: &mut Work) -> Vec<f32> {
        let mut heights = self.heights();
        work.stop().await;
        let w = self.size[0];
        let bare = |i: usize| self.stone[i] && self.sand[i] < 0.25 * self.cell;
        let mut known = Vec::with_capacity(heights.len());
        for y in 0..self.size[1] {
            known.extend((0..w).map(|x| {
                (0..9).all(|k| {
                    let on = |k: usize, n: usize| if self.round { (k + n - 1) % n } else { k.clamp(1, n) - 1 };
                    !bare(on(y + k / 3, self.size[1]) * w + on(x + k % 3, w))
                })
            }));
            work.step(w as u32 / 64).await;
        }
        fill(&mut heights, &known, self.size, self.round, work).await;
        heights
    }

    pub fn heights(&self) -> Vec<f32> {
        self.sand.iter().zip(&self.rock).map(|(s, r)| s + r).collect()
    }

    /// Where a point lies against its first one.
    pub(crate) fn from_corner(&self, at: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|k| {
            let (by, side) = (at[k] - self.corner[k], self.size[k] as f32 * self.cell);
            if self.round {
                by.rem_euclid(side)
            } else {
                by
            }
        })
    }

    /// Its surface on another grid.
    pub fn on(&self, size: [usize; 2], cell: f32, corner: [f32; 2]) -> Vec<f32> {
        now(self.finely(size, cell, corner, &mut Work::default()))
    }

    async fn finely(&self, size: [usize; 2], cell: f32, corner: [f32; 2], work: &mut Work) -> Vec<f32> {
        let heights = self.heights();
        work.stop().await;
        // for every column and every row: which three points, and how much each counts
        let line = |k: usize| -> Vec<([usize; 3], [f32; 3])> {
            let m = self.size[k] as i32;
            let i = |k: i32| if self.round { k.rem_euclid(m) } else { k.clamp(0, m - 1) } as usize;
            (0..size[k])
                .map(|a| {
                    let u = (corner[k] + a as f32 * cell - self.corner[k]) / self.cell;
                    let near = (u + 0.5).floor();
                    let t = u - near;
                    let near = near as i32;
                    let w = [0.5 * (0.5 - t) * (0.5 - t), 0.75 - t * t, 0.5 * (0.5 + t) * (0.5 + t)];
                    ([i(near - 1), i(near), i(near + 1)], w)
                })
                .collect()
        };
        let (columns, rows) = (line(0), line(1));
        let mut out = Vec::with_capacity(size[0] * size[1]);
        let wide = self.size[0];
        let mut row = vec![0f32; wide];
        for (j, w) in rows {
            let [a, b, c] = j.map(|j| &heights[j * wide..][..wide]);
            for (k, v) in row.iter_mut().enumerate() {
                *v = a[k] * w[0] + b[k] * w[1] + c[k] * w[2];
            }
            out.extend(columns.iter().map(|(i, w)| row[i[0]] * w[0] + row[i[1]] * w[1] + row[i[2]] * w[2]));
            work.step(size[0] as u32 / 64).await;
        }
        out
    }
}

/// Uneven numbers around `deep` that go round: a few waves of random direction. `uneven`: about how long they are.
pub(crate) async fn numbers(
    n: usize,
    cell: f32,
    deep: f32,
    uneven: f32,
    rough: f32,
    seed: u32,
    work: &mut Work,
) -> Vec<f32> {
    // the land that is there from the beginning was grown with this rounded turn
    #[allow(clippy::approx_constant)]
    const TURN: f32 = 6.283;
    let mut out = vec![0f32; n * n];
    for i in 0..90 {
        let r = |k| noise(i as f32 * 1.7 + 0.5, k as f32 * 3.1 + 0.5, seed);
        let turns = 1. + r(1) * n as f32 * cell / (9. * uneven);
        let a = r(2) * std::f32::consts::TAU;
        let (kx, ky, from, much) = ((turns * a.cos()).round(), (turns * a.sin()).round(), r(3) * TURN, r(4));
        let on = |k: f32, from: f32| -> Vec<[f32; 2]> {
            (0..n).map(|i| (i as f32 / n as f32 * std::f32::consts::TAU * k + from).sin_cos().into()).collect()
        };
        let (x, y) = (on(kx, 0.), on(ky, from));
        for (row, [s, c]) in out.chunks_exact_mut(n).zip(y) {
            for (v, [sx, cx]) in row.iter_mut().zip(&x) {
                *v += much * (sx * c + cx * s);
            }
            work.step(1 + n as u32 / 512).await;
        }
    }
    out.iter_mut().for_each(|v| *v = (deep * (1. + *v * rough)).max(0.));
    out
}

/// Sharp ridges between soft valleys, 0 to about 1. `finest`: nothing smaller than this many meters.
fn crags(x: f32, y: f32, size: f32, finest: f32, k: u32) -> f32 {
    let (mut size, mut much, mut sum, mut all, mut k) = (size, 1., 0., 0., k);
    while size > finest {
        let v = 1. - (noise(x / size, y / size, k) * 2. - 1.).abs();
        sum += v * v * much;
        all += much;
        much *= 0.55;
        size *= 0.47;
        k += 7;
    }
    if all > 0. {
        sum / all
    } else {
        0.5
    }
}

/// Raises the ground to what the wind meets of these rocks, roughly. What is seen of them later is far more ragged
/// (`rocks.rs`). Returns which points lie on one or close by.
pub(crate) async fn stand(
    all: impl Iterator<Item = (usize, Outcrop)>,
    side: Option<f32>,
    to: &mut Ground,
    work: &mut Work,
) -> Vec<bool> {
    let (wide, cell) = (to.size[0], to.cell);
    let mut on = vec![false; to.rock.len()];
    for (number, o) in all {
        let k = 100 + number as u32 * 31;
        let far = o.half[0].max(o.half[1]) * 2.2;
        // as the land goes round, each may come in from the other side, too
        let by = side.map_or(vec![0.], |s| vec![-s, 0., s]);
        for (bx, by) in by.iter().flat_map(|a| by.iter().map(move |b| (*a, *b))) {
            let at = [o.at[0] + bx, o.at[1] + by];
            let ends = [0, 1].map(|k| {
                let on = |v: f32| ((v - to.corner[k]) / cell).clamp(0., to.size[k] as f32) as usize;
                on(at[k] - far)..on(at[k] + far + cell)
            });
            for j in ends[1].clone() {
                work.step(1 + ends[0].len() as u32 / 8).await;
                for i in ends[0].clone() {
                    let (x, y) = (to.corner[0] + i as f32 * cell - bx, to.corner[1] + j as f32 * cell - by);
                    let [u, v] = o.place(number, x, y);
                    let r = u.hypot(v);
                    if r > 2.2 {
                        continue;
                    }
                    // a steep scarp on one side, a long slope on the other: the layers lie tilted
                    let body = 1.25 - r.powf(1.6) * 1.15 + 0.30 * v * (1. - (r - 1.).clamp(0., 1.));
                    let rough = crags(x, y, o.half[1] * 0.8, cell * 1.5, k + 2);
                    let mut h = o.top * (body.min(1.05) * (0.62 + 0.5 * rough) - 0.10);
                    // hard and soft layers in turn: steps
                    let layer = (o.top * 0.16).max(1.6);
                    let bed = h / layer + 0.6 * noise(x / 40., y / 40., k + 3);
                    let step = bed.floor() + ((bed - bed.floor()) * 1.9 - 0.45).clamp(0., 1.);
                    h += (step - bed) * layer * 0.75;
                    let i = j * wide + i;
                    if h > to.rock[i] {
                        to.rock[i] = h;
                        on[i] = true;
                    }
                }
            }
        }
    }
    on
}

/// Points along the side of a square of waves (`stir`), after which they come again.
pub(crate) const WAVES: usize = 1024;

/// Lays waves so many meters high over the sand. They are the same at the same place, wherever the ground begins.
pub(crate) async fn stir(ground: &mut Ground, waves: &[f32], high: f32, work: &mut Work) {
    let first = ground.corner.map(|v| (v / ground.cell).round() as i64 as usize);
    for (j, row) in ground.sand.chunks_exact_mut(ground.size[0]).enumerate() {
        for (i, s) in row.iter_mut().enumerate() {
            let on = |k: usize, i: usize| first[k].wrapping_add(i) & (WAVES - 1);
            let w = waves[on(1, j) * WAVES + on(0, i)];
            *s = (*s + (w - 1.) * high * (*s / 5.).min(1.)).max(0.);
        }
        work.step(4).await;
    }
}

/// What a number makes of a land.
pub struct Recipe {
    pub kind: Kind,
    pub seed: u32,
    pub bed: Bedrock,
    pub rocks: Arc<[Outcrop]>,
    /// How deep the sand would lie if it lay flat, how unevenly, and from where the winds came that piled up the giants.
    deep: f32,
    uneven: f32,
    winds: Vec<f32>,
}

impl Recipe {
    pub fn new(kind: Kind, seed: u32) -> Self {
        let dice = |k: i32| crate::rocks::hash(seed as i32, k, 4711);
        let (side, size) = match kind {
            Kind::Erg => (8192., 1.),
            Kind::Pan => (2048., 0.4),
        };
        let turns = [[1, 1], [1, 0], [0, 1], [1, -1], [1, 2], [2, 1]][(dice(1) * 5.99) as usize];
        let bed = Bedrock { side, size, turns, at: dice(2), much: 0.3 + 0.45 * dice(3), seed };
        let rocks = bed.outcrops().into();
        // Where winds come from all sides, stars grow; where two take turns, long ridges between them; where one is by far
        // the strongest, ridges across it
        let first = dice(4) * 360.;
        let winds = match (dice(5) * 10.) as usize {
            0..5 => vec![first, first + 110. + 20. * dice(6), first + 230. + 20. * dice(7)],
            5..8 => vec![first, first + 90. + 40. * dice(6)],
            _ => vec![first, first + 25., first - 25., first + 180.],
        };
        Self { kind, seed, bed, rocks, deep: 42. + 18. * dice(8), uneven: 0.10 + 0.06 * dice(9), winds }
    }

    /// The land of the scene as it was from the beginning, but for the bedrock.
    pub fn first(kind: Kind) -> Self {
        let bed = match kind {
            Kind::Erg => Bedrock { side: 8192., size: 1., turns: [1, 1], at: 0.86, much: 0.5, seed: 1 },
            Kind::Pan => Bedrock { side: 2048., size: 0.4, turns: [1, 1], at: 0.05, much: 0.5, seed: 1 },
        };
        let rocks = bed.outcrops().into();
        Self { kind, seed: 0, bed, rocks, deep: 50., uneven: 0.14, winds: vec![10., 130., 250.] }
    }

    pub fn today(&self) -> f32 {
        TODAY[self.kind as usize]
    }

    /// Gives a ground its bedrock, and lets the surface be as high as `heights` tells.
    pub fn lay(
        &self,
        size: [usize; 2],
        cell: f32,
        corner: [f32; 2],
        round: bool,
        heights: &[f32],
        deep: f32,
    ) -> Ground {
        now(self.lays(size, cell, corner, round, heights, deep, &mut Work::default()))
    }

    /// The plate of rock below the sand.
    pub(crate) async fn plate(&self, size: [usize; 2], cell: f32, corner: [f32; 2], work: &mut Work) -> Vec<f32> {
        let mut plate = Vec::with_capacity(size[0] * size[1]);
        for j in 0..size[1] {
            let y = j as f32 * cell + corner[1];
            for some in 0..size[0].div_ceil(64) {
                let row = some * 64..size[0].min(some * 64 + 64);
                plate.extend(row.map(|i| self.bed.high(i as f32 * cell + corner[0], y) - COVER));
                work.step(12).await;
            }
        }
        plate
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn lays(
        &self,
        size: [usize; 2],
        cell: f32,
        corner: [f32; 2],
        round: bool,
        heights: &[f32],
        deep: f32,
        work: &mut Work,
    ) -> Ground {
        let mut rock = self.plate(size, cell, corner, work).await;
        rock.iter_mut().for_each(|r| *r = r.max(-deep));
        let mut ground = Ground { size, cell, corner, sand: vec![], rock, round, stone: vec![] };
        ground.sand = heights.iter().zip(&ground.rock).map(|(h, r)| (h - r).max(COVER)).collect();
        let all = self.rocks.iter().copied().enumerate();
        let rocks = stand(all, Some(self.bed.side), &mut ground, work).await;
        for i in (0..rocks.len()).filter(|i| rocks[*i]) {
            ground.sand[i] = (heights[i] - ground.rock[i]).max(0.);
        }
        ground.stone = rocks;
        ground
    }

    /// Lays this bedrock under a land that was grown without it. `sands`: its surface. Returns where the wind has to blow
    /// again because of that, 0 to 1.
    pub fn under(&self, sands: &[f32], also: &[bool]) -> (Ground, Vec<f32>) {
        let (n, cell) = (1024, self.bed.side / 1024.);
        let at = |i: usize| [(i % n) as f32 * cell, (i / n) as f32 * cell];
        // wide and soft pictures of where rock is near
        let soft = |mut v: Vec<f32>, wide: usize| {
            for _ in 0..3 {
                for (step, m) in [(1, n), (n, 1)] {
                    let mut to = vec![0.; n * n];
                    for line in 0..n {
                        let i = |k: usize| line * m + k % n * step;
                        let mut sum: f64 = (0..2 * wide + 1).map(|k| f64::from(v[i(k)])).sum();
                        for k in 0..n {
                            to[i(k + wide)] = (sum / (2 * wide + 1) as f64) as f32;
                            sum += f64::from(v[i(k + 2 * wide + 1)]) - f64::from(v[i(k)]);
                        }
                    }
                    v = to;
                }
            }
            v
        };
        let rocky = |i: usize| self.bed.rocky(at(i)[0], at(i)[1]);
        let low = soft((0..n * n).map(rocky).collect(), 6);
        let heights: Vec<f32> = (0..n * n)
            .map(|i| {
                let plate = self.bed.high(at(i)[0], at(i)[1]) + COVER;
                sands[i] + low[i] * (plate + 0.3 * (sands[i] - plate).max(0.) - sands[i])
            })
            .collect();
        let ground = self.lay([n; 2], cell, [0.; 2], true, &heights, DEEP);
        let near = (0..n * n).map(|i| if rocky(i) > 0.02 || ground.stone[i] || also[i] { 1. } else { 0. }).collect();
        let near = soft(near, 14).iter().map(|v| (v * 12.).min(1.)).map(|v| v * v * (3. - 2. * v)).collect();
        (ground, near)
    }

    /// Low waves in the sand, or the wind has nothing to begin with where it lies flat. `long`: from one to the next;
    /// `high`: in meters, more or less.
    async fn stir(&self, ground: &mut Ground, long: f32, high: f32, work: &mut Work) {
        let waves = numbers(WAVES, ground.cell, 1., long, 0.10, self.seed + 33, work).await;
        stir(ground, &waves, high, work).await;
    }

    /// How the land lies before the first wind, what the wind does then, and how often it does.
    async fn begin(self: Rc<Self>) -> (Ground, usize) {
        let work = &mut Work::default();
        match self.kind {
            Kind::Erg => {
                let (n, cell) = (512, 16.);
                let sand = numbers(n, cell, self.deep, 90., 0.10, self.seed + 5, work).await;
                let more = numbers(n, cell, 1., 300., self.uneven, self.seed + 8, work).await;
                let mut flat: Vec<f32> = Vec::with_capacity(n * n);
                for i in 0..n * n {
                    let rocky = self.bed.rocky((i % n) as f32 * cell, (i / n) as f32 * cell);
                    flat.push(sand[i] * more[i].clamp(0.15, 2.2) * (1. - 0.75 * rocky));
                    if i % 64 == 0 {
                        work.step(12).await;
                    }
                }
                let mut ground = self.lays([n; 2], cell, [0.; 2], true, &flat, 0., work).await;
                // over the plate it lies on top of that
                for i in 0..n * n {
                    ground.sand[i] = ground.sand[i].max(flat[i] * f32::from(ground.sand[i] > 0.));
                }
                (ground, 900)
            }
            Kind::Pan => {
                let (n, cell) = (512, 4.);
                let sand = numbers(n, cell, DEEP, 14., 0.032, self.seed + 21, work).await;
                let flat: Vec<f32> = sand.iter().map(|s| s - DEEP).collect();
                (self.lays([n; 2], cell, [0.; 2], true, &flat, DEEP, work).await, 300)
            }
        }
    }

    fn first_winds(&self, i: usize) -> Wind {
        match self.kind {
            Kind::Erg => {
                let season = i / 60;
                let r = noise(season as f32 + 0.5, 0.5, self.seed + 77);
                let to = self.winds[season % self.winds.len()] + 70. * (r - 0.5);
                Wind { to, strength: 1.25, dt: 100., reach: 14., creep: 1.2 }
            }
            Kind::Pan => Wind { to: sway(i, self.today(), 22.), strength: 1.25, dt: 6.4, reach: 4., creep: 0.7 },
        }
    }

    /// The younger dunes.
    async fn go_on(self: Rc<Self>, first: Ground) -> (Ground, usize) {
        let work = &mut Work::default();
        let (n, cell, long, high, steps) = match self.kind {
            Kind::Erg => (1024, 8., 14., 4., 900),
            Kind::Pan => (1024, 2., 20., 0.8, 160),
        };
        let heights = first.on([n; 2], cell, [0.; 2]);
        work.stop().await;
        let mut ground = self.lays([n; 2], cell, [0.; 2], true, &heights, DEEP, work).await;
        self.stir(&mut ground, long, high, work).await;
        (ground, steps)
    }

    fn young_winds(&self, i: usize) -> Wind {
        let today = self.today();
        match self.kind {
            Kind::Erg => Wind { to: sway(i, today, 30.), strength: 1.25, dt: 6., reach: 5., creep: 0.6 },
            Kind::Pan => Wind { to: sway(i, today, 18.), strength: 1.25, dt: 1.6, reach: 2., creep: 0.6 },
        }
    }

    /// The same land more finely in a square round a point, before the wind goes over it.
    pub async fn window(&self, from: &Ground, cell: f32, middle: [f32; 2], work: &mut Work) -> Ground {
        let n = 1024;
        // on a point of the wider grid
        let corner = [0, 1]
            .map(|k| from.corner[k] + ((middle[k] - 512. * cell - from.corner[k]) / from.cell).round() * from.cell);
        let heights = from.finely([n; 2], cell, corner, work).await;
        let mut ground = self.lays([n; 2], cell, corner, false, &heights, DEEP, work).await;
        if self.kind == Kind::Erg && cell > 1. {
            self.stir(&mut ground, 18., 0.9, work).await;
        }
        ground
    }

    pub(crate) fn window_winds(&self, i: usize, cell: f32) -> Wind {
        Wind { to: sway(i * 2, self.today(), 20.), strength: 1.25, dt: 0.5 * cell * cell, reach: 5., creep: 0.6 }
    }
}

/// A wind that sways round a direction.
fn sway(i: usize, to: f32, by: f32) -> f32 {
    to + by * (0.7 * (i as f32 / 57.).sin() + 0.3 * (i as f32 / 19.).sin())
}

/// A texture on its way from the graphics card.
pub struct Fetch {
    buffer: Buffer,
    here: Arc<AtomicBool>,
    /// So many points have been taken.
    taken: usize,
}

impl Fetch {
    /// Each point takes 8 bytes.
    pub fn new(gpu: &Gpu, texture: &Texture) -> Self {
        let size = [texture.width(), texture.height()];
        let row = size[0] * 8;
        assert!(row.is_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT));
        let usage = BufferUsages::COPY_DST | BufferUsages::MAP_READ;
        let buffer = gpu.buffer("land", usage, (row * size[1]) as usize);
        let mut encoder = gpu.encoder("land");
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &buffer,
                layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None },
            },
            texture.size(),
        );
        gpu.submit(encoder);
        let here = Arc::new(AtomicBool::new(false));
        let done = here.clone();
        buffer.slice(..).map_async(MapMode::Read, move |r| done.store(r.is_ok(), Ordering::Release));
        Self { buffer, here, taken: 0 }
    }

    /// Takes over the first number of some more points, once they are there. Returns whether that was all.
    pub fn take(&mut self, gpu: &Gpu, to: &mut [f32]) -> bool {
        const SOME: usize = 1 << 17;
        let _ = gpu.device.poll(PollType::Poll);
        if !self.here.load(Ordering::Acquire) {
            return false;
        }
        let some = self.taken..(self.taken + SOME).min(to.len());
        let Ok(view) = self.buffer.slice(some.start as u64 * 8..some.end as u64 * 8).get_mapped_range() else {
            return false;
        };
        for (to, from) in to[some.clone()].iter_mut().zip(bytemuck::cast_slice::<u8, [f32; 2]>(&view)) {
            *to = from[0];
        }
        self.taken = some.end;
        self.taken == to.len()
    }
}

/// A square of land with the wind at work on it.
pub(crate) struct Job {
    pub ground: Ground,
    pub bench: Bench,
    pub steps: usize,
    pub done: usize,
    /// How often sand has slid since.
    rested: usize,
    /// So many rows of the land are on the bench, and how much the ground changes where, if that is not as usual.
    laid: usize,
    alive: Option<Vec<f32>>,
    fetch: Option<Fetch>,
}

/// How often the wind goes over a finer square.
const STEPS: usize = 140;
/// How often sand slides once the wind has gone.
const REST: usize = 30;
/// Over so many points from the sides the wind comes to its full strength, if the land does not go round.
const EDGE: f32 = 0.12 * 1024.;

impl Job {
    pub fn new(gpu: &Gpu, works: &Works, (ground, steps): (Ground, usize)) -> Self {
        let bench = Bench::new(gpu, works, ground.size.map(|n| n as u32), ground.cell, ground.round);
        Self { ground, bench, steps, done: 0, rested: 0, laid: 0, alive: None, fetch: None }
    }

    /// Hands the next rows of the land to the graphics card, as many as fit to so many steps of wind. Returns whether all
    /// are there.
    fn lay(&mut self, gpu: &Gpu, steps: usize) -> bool {
        const ROWS: usize = 32;
        let [w, h] = self.ground.size;
        if self.laid < h {
            let until = (self.laid + ROWS * steps).min(h);
            let some = self.laid * w..until * w;
            // toward its edges the land stays as it is around it
            let soft = |far: usize| {
                let t = (far as f32 / EDGE).min(1.);
                t * t * (3. - 2. * t)
            };
            let alive: Vec<f32> = match &self.alive {
                Some(alive) => alive[some.clone()].to_vec(),
                None if self.ground.round => vec![1.; some.len()],
                None => some
                    .clone()
                    .map(|i| soft((i % w).min(w - 1 - i % w)).min(soft((i / w).min(h - 1 - i / w))))
                    .collect(),
            };
            let (sand, rock) = (&self.ground.sand[some.clone()], &self.ground.rock[some]);
            self.bench.lay(gpu, self.laid as u32, sand, rock, &alive);
            self.laid = until;
        }
        self.laid == h
    }

    /// Lets the wind blow for some steps.
    fn go_on(&mut self, gpu: &Gpu, works: &Works, steps: usize, wind: impl Fn(usize) -> Wind) {
        if self.done == 0 {
            self.bench.calm(gpu, works, &wind(0), 12);
        }
        let until = (self.done + steps).min(self.steps);
        let winds: Vec<Wind> = (self.done..until).map(wind).collect();
        self.bench.blow(gpu, works, &winds);
        self.done = until;
    }

    /// The land as the wind has left it, once that is there. Before that sand slides until it lies still, for as long as about
    /// so many steps of wind take.
    fn end(&mut self, gpu: &Gpu, works: &Works, wind: Wind, steps: usize) -> bool {
        let rounds = (steps * 4).min(REST - self.rested);
        if rounds > 0 {
            self.bench.slide(gpu, works, &wind, rounds);
            self.rested += rounds;
            return false;
        }
        let fetch = self.fetch.get_or_insert_with(|| Fetch::new(gpu, self.bench.land()));
        let done = fetch.take(gpu, &mut self.ground.sand);
        if done {
            self.fetch = None;
        }
        done
    }
}

/// Lets the wind of today blow over a part of a land (`Recipe::under`).
pub struct Again {
    recipe: Rc<Recipe>,
    works: Rc<Works>,
    job: Job,
}

impl Again {
    pub fn new(
        gpu: &Gpu,
        works: Rc<Works>,
        recipe: Rc<Recipe>,
        (ground, near): (Ground, Vec<f32>),
        steps: usize,
    ) -> Self {
        let job = Job { alive: Some(near), ..Job::new(gpu, &works, (ground, steps)) };
        Self { recipe, works, job }
    }

    pub fn go_on(&mut self, gpu: &Gpu, steps: usize) -> Option<&Ground> {
        let recipe = self.recipe.clone();
        let wind = |i: usize| recipe.young_winds(i);
        if !self.job.lay(gpu, steps) {
            return None;
        }
        if self.job.done < self.job.steps {
            self.job.go_on(gpu, &self.works, steps, wind);
            return None;
        }
        self.job.end(gpu, &self.works, wind(0), steps).then_some(&self.job.ground)
    }
}

/// A land in the making.
pub struct Making {
    pub recipe: Rc<Recipe>,
    works: Rc<Works>,
    first: bool,
    /// What the wind has to do now, or what it has done last, and what comes after that.
    job: Option<Job>,
    next: Option<Bits<(Ground, usize)>>,
}

impl Making {
    pub fn new(works: Rc<Works>, recipe: Rc<Recipe>) -> Self {
        let next = Some(Bits::new(recipe.clone().begin()));
        Self { recipe, works, first: true, job: None, next }
    }

    /// Goes on for about so many steps of wind, or that many pieces of other work (`work.rs`). Returns the land once it is
    /// done.
    pub fn go_on(&mut self, gpu: &Gpu, steps: usize, pieces: usize) -> Option<Ground> {
        if let Some(next) = &mut self.next {
            if let Some(begun) = next.go_on(pieces) {
                self.job = Some(Job::new(gpu, &self.works, begun));
                self.next = None;
            }
            return None;
        }
        let (recipe, job) = (self.recipe.clone(), self.job.as_mut()?);
        let wind = |i: usize| if self.first { recipe.first_winds(i) } else { recipe.young_winds(i) };
        if !job.lay(gpu, steps) {
            return None;
        }
        if job.done < job.steps {
            job.go_on(gpu, &self.works, steps, wind);
            return None;
        }
        if !job.end(gpu, &self.works, wind(job.steps), steps) {
            return None;
        }
        if !self.first {
            return Some(job.ground.clone());
        }
        self.next = Some(Bits::new(recipe.clone().go_on(job.ground.clone())));
        self.first = false;
        None
    }

    /// How much of the work is done, from 0 to 1.
    pub fn share(&self) -> f32 {
        let share = self.job.as_ref().map_or(0., |j| j.done as f32 / j.steps.max(1) as f32);
        match (self.first, self.next.is_some()) {
            (true, _) => 0.3 * share,
            (false, true) => 0.3,
            (false, false) => 0.3 + 0.7 * share,
        }
    }

    /// The land as it is now, sand and rock, and how large its cells are. Nothing: not all of it is there.
    pub fn land(&self) -> Option<(&Texture, f32)> {
        self.job.as_ref().filter(|j| j.laid == j.ground.size[1]).map(|j| (j.bench.land(), j.ground.cell))
    }
}

/// A new land, which can be looked at more closely.
pub struct Grown {
    pub recipe: Rc<Recipe>,
    works: Rc<Works>,
    /// All of it, and squares in it, one inside the other.
    wide: Vec<Job>,
}

impl Grown {
    pub fn new(gpu: &Gpu, works: Rc<Works>, recipe: Rc<Recipe>, land: Ground) -> Self {
        let wide = vec![Job::new(gpu, &works, (land, 0))];
        Self { recipe, works, wide }
    }

    pub fn grounds(&self) -> impl Iterator<Item = &Ground> {
        self.wide.iter().map(|j| &j.ground)
    }

    /// All of the land: sand and rock. Nothing: not all of it is there.
    pub fn land(&self) -> Option<&Texture> {
        self.wide.first().filter(|j| j.laid == j.ground.size[1]).map(|j| j.bench.land())
    }

    /// How much of the finest square is done, from 0 to 1.
    pub fn share(&self) -> f32 {
        self.wide.last().map_or(1., |j| j.done as f32 / j.steps.max(1) as f32)
    }

    /// Begins with a finer square around a point.
    pub fn look(&mut self, gpu: &Gpu, cell: f32, middle: [f32; 2]) {
        let from = &self.wide.last().expect("the land itself").ground;
        let begun = now(self.recipe.window(from, cell, middle, &mut Work::default()));
        self.begin(gpu, begun);
    }

    /// The same with one that is there already (`Recipe::window`).
    pub fn begin(&mut self, gpu: &Gpu, square: Ground) {
        self.wide.push(Job::new(gpu, &self.works, (square, STEPS)));
    }

    /// Goes on with the finest square. Returns whether it is done.
    pub fn go_on(&mut self, gpu: &Gpu, steps: usize) -> bool {
        let Some((job, wide)) = self.wide.split_last_mut() else { return true };
        job.go_on_within(gpu, &self.works, &self.recipe, wide, steps, 40)
    }
}

impl Job {
    /// Lets the wind of today blow, as it comes over the wider lands around: `wide`, one inside the other. `calm`: how far
    /// they have to look for still air at first. Returns whether all is done.
    pub fn go_on_within(
        &mut self,
        gpu: &Gpu,
        works: &Works,
        recipe: &Recipe,
        wide: &mut [Job],
        steps: usize,
        calm: usize,
    ) -> bool {
        /// So often the wider lands find out about the air again.
        const AGAIN: usize = 10;
        let cell = self.ground.cell;
        let wind = |i: usize| recipe.window_winds(i, cell);
        if wide.iter_mut().any(|j| !j.lay(gpu, steps)) || !self.lay(gpu, steps) {
            return false;
        }
        let until = (self.done + steps).min(self.steps);
        while self.done < until {
            if self.done.is_multiple_of(AGAIN) {
                for k in 0..wide.len() {
                    let (before, here) = wide.split_at_mut(k);
                    let here = &mut here[0];
                    if let Some(b) = before.last() {
                        here.bench.listen(gpu, works, &b.bench, b.ground.from_corner(here.ground.corner));
                    }
                    if self.done == 0 {
                        here.bench.calm(gpu, works, &wind(0), calm);
                    }
                    here.bench.air(gpu, works, &wind(self.done));
                }
                if let Some(b) = wide.last() {
                    self.bench.listen(gpu, works, &b.bench, b.ground.from_corner(self.ground.corner));
                }
            }
            self.go_on(gpu, works, (AGAIN - self.done % AGAIN).min(until - self.done), wind);
        }
        self.done >= self.steps && self.end(gpu, works, wind(self.steps), steps)
    }
}

/// So many steps at once are a good piece of work.
pub const PIECE: usize = AT_ONCE;

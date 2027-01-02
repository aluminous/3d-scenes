//! Makes new lands, on the device that shows them. First come the giants, piled up over thousands of years by winds from all
//! sides, where the bedrock lets them. Then the wind of today lets younger dunes run over them. And where somebody looks from
//! close by, the same goes on more finely. All of that hangs on one number, and the wind does it on the graphics card
//! (`wind.rs`).

use crate::bedrock::Bedrock;
use crate::gpu::*;
use crate::land::{self, Level, Skin, COVERED};
use crate::riders;
use crate::rocks::{noise, Outcrop};
use crate::wind::{Bench, Wind, Works, AIR, AT_ONCE, ROUND, SLIDE};
use crate::work::{now, Bits, Work, STOP};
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
/// So much sand at least covers the plate of rock in the beginning, wherever nothing stands out of it.
pub(crate) const COVER: f32 = 0.4;

/// How deep the sand lies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sand {
    /// So deep that the ground below it is nowhere to be seen.
    #[default]
    Deep,
    /// Flats lie open between the dunes, as in the Liwa.
    Thin,
    /// Dunes that go over bare ground.
    Little,
}

impl Sand {
    pub const ALL: [Self; 3] = [Self::Deep, Self::Thin, Self::Little];

    /// The share of a land whose hollows are cut off where the ground is, before the wind goes over that.
    fn cut(self) -> f32 {
        match self {
            Self::Deep => 0.,
            Self::Thin => 0.22,
            Self::Little => 0.45,
        }
    }
}

/// What makes a land what it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Origin {
    /// 0: the land from the beginning.
    pub seed: u32,
    pub sand: Sand,
}

impl Origin {
    /// Whether it is just as the program holds it.
    pub fn is_first(self) -> bool {
        self == Self::default()
    }

    pub(crate) fn recipe(self, kind: Kind) -> Recipe {
        if self.seed == 0 {
            Recipe { sand: self.sand, ..Recipe::first(kind) }
        } else {
            Recipe { sand: self.sand, ..Recipe::new(kind, self.seed) }
        }
    }
}

/// The hard ground below the sand: how high it lies, and whether that shows. The ground water makes it as flat as it is: the
/// wind takes dry sand away until it comes to damp sand, and that stays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Floor {
    pub high: f32,
    pub shows: bool,
}

impl Floor {
    /// So far below the hollows between the dunes that the wind never gets down to it.
    pub const DEEP: Self = Self { high: -30., shows: false };

    /// How high it lies, if it shows.
    pub(crate) fn seen(self) -> Option<f32> {
        self.shows.then_some(self.high)
    }
}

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
    pub floor: Floor,
    /// How red the sand is, from 0, what has been on its way for ages, to 1, what has lain still since long before: at the
    /// surface, and what lies below the loose sand if a younger wind blows. Nothing: not known.
    pub red: Vec<[f32; 2]>,
}

/// After so many meters on its way sand has lost 63 % of its redness. In nature that takes tens of kilometers and thousands of
/// years. Here the wind blows for a much shorter time, so it goes faster: for the giants, and what the wind of today does.
const FADE: [f32; 2] = [2000., 400.];
const FADE_PAN: f32 = 300.;
const FADE_NEAR: f32 = 100.;

/// Fills in what is not `known`, as if a cloth were stretched from side to side.
async fn fill(v: &mut [f32], known: &[bool], size: [usize; 2], round: bool, work: &mut Work) {
    let missing: Vec<usize> = (0..v.len()).filter(|i| !known[*i]).collect();
    if missing.is_empty() {
        return;
    }
    // ever smaller pictures of what is known, until nothing is missing
    let mut all = vec![(v.to_vec(), known.iter().map(|k| f32::from(u8::from(*k))).collect::<Vec<f32>>())];
    work.step(12 * STOP).await;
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
        work.step((half[0] * half[1]) as u32 / 38).await;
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
        work.step((m[0] * m[1]) as u32 / 400).await;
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

    /// Where sand lies on rock that belongs to the dunes: it leads up there from the foot of the rock. What lies on top of a
    /// wall by itself does not, and the rock shows that (`rock.wgsl`).
    async fn climbs(&self, heights: &[f32], work: &mut Work) -> Vec<bool> {
        /// Sand lies no steeper than that, with some room to spare.
        const STEEP: f32 = 0.85;
        let [w, h] = self.size.map(|n| n as i32);
        let next = |i: usize, dx: i32, dy: i32| {
            let (x, y) = (i as i32 % w + dx, i as i32 / w + dy);
            if self.round {
                Some((y.rem_euclid(h) * w + x.rem_euclid(w)) as usize)
            } else {
                ((0..w).contains(&x) && (0..h).contains(&y)).then_some((y * w + x) as usize)
            }
        };
        const SIDES: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        let mut on: Vec<bool> = self.stone.iter().map(|s| !s).collect();
        work.stop().await;
        let thick = |i: usize| self.sand[i] >= 0.25 * self.cell;
        let near = |i: usize, j: usize| (heights[i] - heights[j]).abs() < STEEP * self.cell;
        let mut open: Vec<usize> = vec![];
        let some: Vec<usize> = (0..on.len()).filter(|i| self.stone[*i] && thick(*i)).collect();
        work.stop().await;
        for i in &some {
            let from = SIDES.iter().filter_map(|(x, y)| next(*i, *x, *y)).any(|j| !self.stone[j] && near(*i, j));
            if from {
                open.push(*i);
            }
        }
        work.step(1 + some.len() as u32 / 200).await;
        let mut many = 0;
        while let Some(i) = open.pop() {
            if !std::mem::replace(&mut on[i], true) {
                open.extend(
                    (SIDES.iter().filter_map(|(x, y)| next(i, *x, *y))).filter(|j| !on[*j] && thick(*j) && near(i, *j)),
                );
                many += 1;
                if many % 32 == 0 {
                    work.step(3).await;
                }
            }
        }
        // It ends before the edge of a cliff, or it would hang down there like a curtain
        let round: [(i32, i32, f32); 25] = std::array::from_fn(|k| {
            let (x, y) = (k as i32 % 5 - 2, k as i32 / 5 - 2);
            (x, y, 1.3 * (x as f32).hypot(y as f32) * self.cell + 0.5)
        });
        let cliff = |i: usize| {
            round.iter().any(|(x, y, most)| next(i, *x, *y).is_some_and(|j| heights[i] - heights[j] > *most))
        };
        let mut edge: Vec<usize> = vec![];
        for some in some.chunks(64) {
            edge.extend(some.iter().filter(|i| on[**i] && cliff(**i)));
            work.step(8).await;
        }
        for i in edge {
            on[i] = false;
        }
        on
    }

    pub(crate) async fn all_sands(&self, work: &mut Work) -> Vec<f32> {
        let mut heights = self.heights();
        work.step(6 * STOP).await;
        let [w, h] = self.size;
        let climbs = self.climbs(&heights, work).await;
        // beside bare rock nothing is known either
        let beside = |k: usize, n: usize| {
            [0, 1, 2].map(|d| if self.round { (k + d + n - 1) % n } else { (k + d).clamp(1, n) - 1 })
        };
        let columns: Vec<[usize; 3]> = (0..w).map(|x| beside(x, w)).collect();
        let mut known = Vec::with_capacity(heights.len());
        for y in 0..h {
            let rows = beside(y, h).map(|y| &climbs[y * w..][..w]);
            known.extend(columns.iter().map(|c| rows.iter().all(|r| c.iter().all(|x| r[*x]))));
            work.step(w as u32 / 128).await;
        }
        fill(&mut heights, &known, self.size, self.round, work).await;
        heights
    }

    pub fn heights(&self) -> Vec<f32> {
        self.sand.iter().zip(&self.rock).map(|(s, r)| s + r).collect()
    }

    pub fn whole_skin(&self, wider: Option<&Level>) -> Skin {
        now(self.skin(wider, &mut Work::default()))
    }

    /// What lies at its surface. `wider`: the level around it, if it does not go round.
    pub(crate) async fn skin(&self, wider: Option<&Level>, work: &mut Work) -> Skin {
        let [w, h] = self.size;
        let mut skin = Skin::default();
        // the mean of four points each
        let four = |i: usize, v: &dyn Fn(usize) -> f32| {
            let i = i / (w / 2) * 2 * w + i % (w / 2) * 2;
            [i, i + 1, i + w, i + w + 1].iter().map(|k| v(*k)).sum::<f32>() / 4.
        };
        // what stands out of the ground is no part of it
        let sand = |i: usize| if self.stone[i] { COVERED } else { self.sand[i].min(COVERED) };
        let thin = (0..w * h).any(|i| sand(i) < COVERED);
        work.step(8 * STOP).await;
        if thin {
            let byte = |v: f32| (v * 255.).round() as u8;
            for y in 0..h / 2 {
                skin.cover.extend((0..w / 2).map(|x| byte(four(y * (w / 2) + x, &sand) / COVERED)));
                if self.floor.shows {
                    let clay = |i: usize| f32::from(u8::from(self.rock[i] <= self.floor.high + 0.01));
                    skin.clay.extend((0..w / 2).map(|x| byte(four(y * (w / 2) + x, &clay))));
                }
                work.step(w as u32 / 64).await;
            }
        }
        if !self.red.is_empty() {
            let mut own = Vec::with_capacity(w * h / 4);
            for y in 0..h / 2 {
                own.extend((0..w / 2).map(|x| four(y * (w / 2) + x, &|i| self.red[i][0]).max(0.).sqrt()));
                work.step(w as u32 / 64).await;
            }
            skin.red = land::redness(own, wider, self.cell, self.corner, work).await;
        }
        skin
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
        let heights = self.all_sands(work).await;
        self.between(&heights, size, cell, corner, work).await
    }

    /// How red the sand is on another grid. `k`: which of the two.
    async fn reds(&self, k: usize, size: [usize; 2], cell: f32, corner: [f32; 2], work: &mut Work) -> Vec<[f32; 2]> {
        if self.red.is_empty() {
            return vec![];
        }
        let red: Vec<f32> = self.red.iter().map(|r| r[k]).collect();
        work.step(3 * STOP).await;
        self.between(&red, size, cell, corner, work).await.iter().map(|r| [*r; 2]).collect()
    }

    /// Any numbers of this grid on another one.
    async fn between(
        &self,
        numbers: &[f32],
        size: [usize; 2],
        cell: f32,
        corner: [f32; 2],
        work: &mut Work,
    ) -> Vec<f32> {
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
            let [a, b, c] = j.map(|j| &numbers[j * wide..][..wide]);
            for (k, v) in row.iter_mut().enumerate() {
                *v = a[k] * w[0] + b[k] * w[1] + c[k] * w[2];
            }
            out.extend(columns.iter().map(|(i, w)| row[i[0]] * w[0] + row[i[1]] * w[1] + row[i[2]] * w[2]));
            work.step(size[0] as u32 / 256).await;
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
            work.step(1 + n as u32 / 4096).await;
        }
    }
    out.iter_mut().for_each(|v| *v = (deep * (1. + *v * rough)).max(0.));
    out
}

/// Sharp ridges between soft valleys, 0 to about 1. `finest`: nothing smaller than this many meters.
pub fn crags(x: f32, y: f32, size: f32, finest: f32, k: u32) -> f32 {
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
        let far = match &o.mesa {
            None => [o.half[0].max(o.half[1]) * 2.2; 2],
            Some(m) => m.aside(),
        };
        // As the land goes round, each may come in from the other side, too. Where the tableland goes round more than once, some
        // of its pieces are counted from as far as two lands away
        let [across, along] = [0, 1].map(|k| match side {
            None => vec![0.],
            Some(side) => {
                let least = (to.corner[k] - far[k] - o.at[k]) / side;
                let most = (to.corner[k] + to.size[k] as f32 * cell + far[k] - o.at[k]) / side;
                (least.ceil() as i32..=most.floor() as i32).map(|n| n as f32 * side).collect()
            }
        });
        for (bx, by) in across.iter().flat_map(|a| along.iter().map(move |b| (*a, *b))) {
            let at = [o.at[0] + bx, o.at[1] + by];
            let ends = [0, 1].map(|k| {
                let on = |v: f32| ((v - to.corner[k]) / cell).clamp(0., to.size[k] as f32) as usize;
                on(at[k] - far[k])..on(at[k] + far[k] + cell)
            });
            work.step(1).await;
            if ends[0].is_empty() {
                continue;
            }
            for j in ends[1].clone() {
                work.step(1 + ends[0].len() as u32 * 2 / 7).await;
                for i in ends[0].clone() {
                    let (x, y) = (to.corner[0] + i as f32 * cell - bx, to.corner[1] + j as f32 * cell - by);
                    if let Some(m) = &o.mesa {
                        let (h, i) = (m.bulk(o.at, [x - o.at[0], y - o.at[1]], cell), j * wide + i);
                        if h > to.rock[i] {
                            to.rock[i] = h;
                            on[i] = true;
                        }
                        continue;
                    }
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

/// A part of a sand sea, after the Rub' al Khali: a quarter of the sand of this Earth.
struct Region {
    /// Its share of all of it (Almutlaq and Mulligan 2023), added up.
    until: f32,
    /// How deep the sand would lie if it lay flat, at least and at most.
    deep: [f32; 2],
    /// How much redder the sand is than in the middle of the scale, as `Land::red` has it. Pale sand comes in at the coast,
    /// and turns darker and redder on its way inland (measured on a picture from above).
    red: f32,
    /// From where the winds come that pile it up, against the first of them, and by how much chance may turn them.
    winds: &'static [[f32; 2]],
}

/// Winds that take two turns leave long ridges between them, those from all sides stars, and one that is by far the strongest
/// ridges and crescents across it.
const REGIONS: [Region; 5] = [
    // the west: long ridges, 45 to 150 m high
    Region { until: 0.42, deep: [38., 56.], red: -0.05, winds: &[[0., 0.], [90., 40.]] },
    // the middle: the same, but low and close together
    Region { until: 0.73, deep: [18., 26.], red: -0.02, winds: &[[0., 0.], [90., 40.]] },
    // the east: stars, more than 200 m high
    Region { until: 0.83, deep: [42., 60.], red: 0.24, winds: &[[0., 0.], [110., 20.], [230., 20.]] },
    // and giant crescents
    Region { until: 0.93, deep: [42., 60.], red: 0.20, winds: &[[0., 0.], [25., 0.], [-25., 0.], [180., 0.]] },
    // the north-east, toward the coast: ridges across the wind
    Region { until: 1., deep: [24., 36.], red: -0.18, winds: &[[0., 0.], [20., 0.], [-20., 0.]] },
];

/// In which of them the land of a number lies.
fn region(seed: u32) -> usize {
    let chance = crate::rocks::hash(seed as i32, 5, 4711);
    REGIONS.iter().position(|r| chance < r.until).unwrap_or(0)
}

/// What a number makes of a land.
pub struct Recipe {
    pub kind: Kind,
    pub seed: u32,
    pub bed: Bedrock,
    pub rocks: Arc<[Outcrop]>,
    /// How deep the sand would lie if it lay flat, how unevenly, from where the winds came that piled up the giants, and how red
    /// all of it is.
    deep: f32,
    uneven: f32,
    winds: Vec<f32>,
    pub red: f32,
    pub sand: Sand,
}

impl Recipe {
    pub fn new(kind: Kind, seed: u32) -> Self {
        let dice = |k: i32| crate::rocks::hash(seed as i32, k, 4711);
        let (side, size, tall) = match kind {
            Kind::Erg => (8192., 1., 90. + 30. * dice(11)),
            Kind::Pan => (2048., 0.4, 42. + 14. * dice(11)),
        };
        let turns = [[1, 1], [1, 0], [0, 1], [1, -1], [1, 2], [2, 1]][(dice(1) * 5.99) as usize];
        let bed = Bedrock { side, size, turns, at: dice(2), much: 0.3 + 0.45 * dice(3), seed, tall };
        let rocks = bed.outcrops().into();
        let r = &REGIONS[region(seed)];
        let first = dice(4) * 360.;
        let winds = r.winds.iter().zip(6..).map(|([to, by], k)| first + to + by * dice(k)).collect();
        let deep = r.deep[0] + (r.deep[1] - r.deep[0]) * dice(8);
        Self { kind, seed, bed, rocks, deep, red: r.red, uneven: 0.10 + 0.06 * dice(9), winds, sand: Sand::Deep }
    }

    /// The land of the scene as it was from the beginning, but for the bedrock.
    pub fn first(kind: Kind) -> Self {
        let bed = match kind {
            Kind::Erg => Bedrock { side: 8192., size: 1., turns: [1, 1], at: 0.86, much: 0.5, seed: 1, tall: 105. },
            Kind::Pan => Bedrock { side: 2048., size: 0.4, turns: [1, 1], at: 0.05, much: 0.8, seed: 1, tall: 48. },
        };
        let rocks = bed.outcrops().into();
        Self {
            kind,
            seed: 0,
            bed,
            rocks,
            deep: 50.,
            red: 0.,
            uneven: 0.14,
            winds: vec![10., 130., 250.],
            sand: Sand::Deep,
        }
    }

    pub fn today(&self) -> f32 {
        TODAY[self.kind as usize]
    }

    /// Gives a ground its bedrock, and lets the surface be as high as `heights` tells. `least`: so thick at least the sand lies
    /// on the plate, in meters.
    #[allow(clippy::too_many_arguments)]
    pub fn lay(
        &self,
        size: [usize; 2],
        cell: f32,
        corner: [f32; 2],
        round: bool,
        heights: &[f32],
        floor: Floor,
        least: f32,
    ) -> Ground {
        now(self.lays(size, cell, corner, round, heights, floor, least, &mut Work::default()))
    }

    /// The plate of rock below the sand. There is nothing small about it, so not every point is worked out. Those between are
    /// off by some millimeters, and by a hand's breadth at most.
    pub(crate) async fn plate(&self, size: [usize; 2], cell: f32, corner: [f32; 2], work: &mut Work) -> Vec<f32> {
        let by = ((16. * self.bed.size / cell) as usize).max(1).next_power_of_two();
        let [w, h] = size.map(|n| n.div_ceil(by) + 1);
        let mut some = Vec::with_capacity(w * h);
        for j in 0..h {
            let y = (j * by) as f32 * cell + corner[1];
            some.extend((0..w).map(|i| self.bed.high((i * by) as f32 * cell + corner[0], y) - COVER));
            work.step(w as u32 / 3).await;
        }
        let between = |k: usize| (k / by, (k % by) as f32 / by as f32);
        let mut plate = Vec::with_capacity(size[0] * size[1]);
        for j in 0..size[1] {
            let (k, v) = between(j);
            let rows = some[k * w..][..w].iter().zip(&some[(k + 1) * w..][..w]);
            let row: Vec<f32> = rows.map(|(a, b)| a + (b - a) * v).collect();
            plate.extend((0..size[0]).map(between).map(|(i, u)| row[i] + (row[i + 1] - row[i]) * u));
            work.step(size[0] as u32 / 256).await;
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
        floor: Floor,
        least: f32,
        work: &mut Work,
    ) -> Ground {
        let mut rock = self.plate(size, cell, corner, work).await;
        rock.iter_mut().for_each(|r| *r = r.max(floor.high));
        let mut ground = Ground { size, cell, corner, sand: vec![], rock, round, stone: vec![], floor, red: vec![] };
        // the floor may lie bare, the rock beside it does not
        let least = |r: f32| if floor.shows { (r - floor.high).min(least) } else { least };
        ground.sand = heights.iter().zip(&ground.rock).map(|(h, r)| (h - r).max(least(*r))).collect();
        work.step(12 * STOP).await;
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
        let ground = self.lay([n; 2], cell, [0.; 2], true, &heights, Floor::DEEP, COVER);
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
                let floor = Floor { high: 0., shows: false };
                let mut ground = self.lays([n; 2], cell, [0.; 2], true, &flat, floor, COVER, work).await;
                // over the plate it lies on top of that
                for i in 0..n * n {
                    ground.sand[i] = ground.sand[i].max(flat[i] * f32::from(ground.sand[i] > 0.));
                }
                ground.red = vec![[1.; 2]; n * n];
                (ground, 900)
            }
            Kind::Pan => {
                const DEEP: Floor = Floor::DEEP;
                let (n, cell) = (512, 4.);
                let sand = numbers(n, cell, -DEEP.high, 14., 0.032, self.seed + 21, work).await;
                let flat: Vec<f32> = sand.iter().map(|s| s + DEEP.high).collect();
                let mut ground = self.lays([n; 2], cell, [0.; 2], true, &flat, DEEP, COVER, work).await;
                ground.red = vec![[1.; 2]; n * n];
                (ground, 300)
            }
        }
    }

    fn first_winds(&self, i: usize) -> Wind {
        match self.kind {
            Kind::Erg => {
                let season = i / 60;
                let r = noise(season as f32 + 0.5, 0.5, self.seed + 77);
                let to = self.winds[season % self.winds.len()] + 70. * (r - 0.5);
                Wind { to, strength: 1.25, dt: 100., reach: 14., creep: 1.2, fade: FADE[0] }
            }
            Kind::Pan => {
                Wind { to: sway(i, self.today(), 22.), strength: 1.25, dt: 6.4, reach: 4., creep: 0.7, fade: FADE_PAN }
            }
        }
    }

    /// The younger dunes.
    async fn go_on(self: Rc<Self>, first: Ground) -> (Ground, usize) {
        let work = &mut Work::default();
        let (n, cell, long, high, steps) = match self.kind {
            Kind::Erg => (1024, 8., 14., 4., 900 - RIDE),
            Kind::Pan => (1024, 2., 20., 0.8, 160),
        };
        let heights = first.finely([n; 2], cell, [0.; 2], work).await;
        work.stop().await;
        let floor = self.floor(&heights);
        let mut ground = self.lays([n; 2], cell, [0.; 2], true, &heights, floor, 0., work).await;
        self.stir(&mut ground, long, high, work).await;
        ground.red = first.reds(1, [n; 2], cell, [0.; 2], work).await;
        (ground, steps)
    }

    /// Where the hard ground lies under a land with this surface.
    fn floor(&self, heights: &[f32]) -> Floor {
        if self.sand == Sand::Deep {
            return Floor::DEEP;
        }
        let mut some: Vec<f32> = heights.iter().step_by(7).copied().collect();
        let k = (some.len() as f32 * self.sand.cut()) as usize;
        Floor { high: *some.select_nth_unstable_by(k, f32::total_cmp).1, shows: true }
    }

    /// The land from the beginning, with less sand. `file`: its widest square.
    async fn uncover(self: Rc<Self>, file: &'static [u8]) -> (Ground, usize) {
        let work = &mut Work::default();
        let Level { cell, corner, heights, skin } = land::raw(file, work).await;
        let floor = self.floor(&heights);
        let mut ground = self.lays([land::N; 2], cell, corner, true, &heights, floor, 0., work).await;
        ground.red = skin.reds(work).await;
        (ground, 150)
    }

    fn young_winds(&self, i: usize) -> Wind {
        let today = self.today();
        match self.kind {
            Kind::Erg => Wind { to: sway(i, today, 30.), strength: 1.25, dt: 6., reach: 5., creep: 0.6, fade: FADE[1] },
            Kind::Pan => {
                Wind { to: sway(i, today, 18.), strength: 1.25, dt: 1.6, reach: 2., creep: 0.6, fade: FADE_PAN }
            }
        }
    }

    /// The land as the wind has left it, with the dunes that ride on it.
    async fn ride(self: Rc<Self>, mut ground: Ground) -> (Ground, usize) {
        let work = &mut Work::default();
        riders::LARGE.lay(&mut ground, self.bed.side, self.today(), self.seed + 40, work).await;
        (ground, RIDE)
    }

    /// What blows over them: so little wind that they get smooth and steep where they should, and not so much that it wears them
    /// down. With longer steps the land gets stripes that are as wide as a few of its cells.
    fn rider_winds(&self, i: usize, dt: f32) -> Wind {
        Wind { to: sway(i, self.today(), 20.), strength: 1.25, dt, reach: 2., creep: 0.3, fade: FADE_NEAR }
    }

    /// Whether small dunes are laid over a finer square with cells this large. Those in a finer one still are there already.
    fn rides(&self, cell: f32) -> bool {
        self.kind == Kind::Erg && cell > 1.
    }

    /// The same land more finely in a square round a point, before the wind goes over it.
    pub async fn window(&self, from: &Ground, cell: f32, middle: [f32; 2], work: &mut Work) -> Ground {
        let n = 1024;
        // on a point of the wider grid
        let corner = [0, 1]
            .map(|k| from.corner[k] + ((middle[k] - 512. * cell - from.corner[k]) / from.cell).round() * from.cell);
        let heights = from.finely([n; 2], cell, corner, work).await;
        let mut ground = self.lays([n; 2], cell, corner, false, &heights, from.floor, 0., work).await;
        if self.rides(cell) {
            riders::SMALL.lay(&mut ground, self.bed.side, self.today(), self.seed + 41, work).await;
            ground.red = from.reds(0, [n; 2], cell, corner, work).await;
        }
        ground
    }

    pub(crate) fn window_winds(&self, i: usize, cell: f32) -> Wind {
        if self.rides(cell) {
            return self.rider_winds(i * 2, 0.25 * cell * cell);
        }
        Wind {
            to: sway(i * 2, self.today(), 20.),
            strength: 1.25,
            dt: 0.5 * cell * cell,
            reach: 5.,
            creep: 0.6,
            fade: FADE_NEAR,
        }
    }
}

/// A wind that sways round a direction.
pub fn sway(i: usize, to: f32, by: f32) -> f32 {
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

    /// Takes over some more points, once they are there, for about so many pieces of work (`work.rs`). Returns whether that was
    /// all.
    pub fn take<T>(&mut self, gpu: &Gpu, to: &mut [T], what: impl Fn([f32; 2]) -> T, pieces: usize) -> bool {
        /// So many points for each piece of work.
        const SOME: usize = 1 << 15;
        let _ = gpu.device.poll(PollType::Poll);
        if !self.here.load(Ordering::Acquire) {
            return false;
        }
        let some = self.taken..(self.taken + pieces.saturating_mul(SOME)).min(to.len());
        let Ok(view) = self.buffer.slice(some.start as u64 * 8..some.end as u64 * 8).get_mapped_range() else {
            return false;
        };
        for (to, from) in to[some.clone()].iter_mut().zip(bytemuck::cast_slice::<u8, [f32; 2]>(&view)) {
            *to = what(*from);
        }
        self.taken = some.end;
        self.is_done()
    }

    fn is_done(&self) -> bool {
        self.taken as u64 * 8 == self.buffer.size()
    }
}

/// A square of land with the wind at work on it.
pub(crate) struct Job {
    pub ground: Ground,
    pub bench: Bench,
    pub steps: usize,
    pub done: usize,
    /// How many of the wider lands know about the air again, and how far the next one is with looking for still air.
    heard: usize,
    rounds: usize,
    /// How often sand has slid since.
    rested: usize,
    /// So many rows of the land are on the bench, and how much the ground changes where, if that is not as usual.
    laid: usize,
    alive: Option<Vec<f32>>,
    /// The land, and then how red it is, on their way back.
    fetch: Option<Fetch>,
    fetch_red: Option<Fetch>,
}

/// How often the wind goes over a finer square.
const STEPS: usize = 140;
/// How often it goes over a land, or over a finer square, once small dunes ride on it.
const RIDE: usize = 40;
/// How far a land itself looks for still air before the wind begins.
const CALM: usize = 12;
/// How often sand slides once the wind has gone.
const REST: usize = 30;
/// Over so many points from the sides the wind comes to its full strength, if the land does not go round.
const EDGE: f32 = 0.12 * 1024.;

impl Job {
    pub fn new(gpu: &Gpu, works: &Works, (ground, steps): (Ground, usize)) -> Self {
        let bench =
            Bench::new(gpu, works, ground.size.map(|n| n as u32), ground.cell, ground.round, !ground.red.is_empty());
        Self {
            ground,
            bench,
            steps,
            done: 0,
            heard: 0,
            rounds: 0,
            rested: 0,
            laid: 0,
            alive: None,
            fetch: None,
            fetch_red: None,
        }
    }

    /// Hands the next rows of the land to the graphics card, which takes about so many pieces of work (`work.rs`). Returns
    /// whether all are there.
    fn lay(&mut self, gpu: &Gpu, pieces: usize) -> bool {
        /// So many points for each piece.
        const SOME: usize = 6144;
        let [w, h] = self.ground.size;
        if self.laid < h {
            let until = (self.laid + (pieces.saturating_mul(SOME) / w).max(1)).min(h);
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
            let red: Vec<f32> = self.ground.red.iter().skip(some.start).take(some.len()).map(|r| r[1]).collect();
            let (sand, rock) = (&self.ground.sand[some.clone()], &self.ground.rock[some]);
            self.bench.lay(gpu, self.laid as u32, sand, rock, &alive, &red);
            self.laid = until;
        }
        self.laid == h
    }

    /// How much more there is to do than for a land of 1024 x 1024 points.
    fn big(&self) -> f32 {
        (self.ground.size[0] * self.ground.size[1]) as f32 / (1024. * 1024.)
    }

    /// Lets the wind blow for some steps. `much`: see `Pace::next`.
    fn go_on(&mut self, gpu: &Gpu, works: &Works, much: f32, wind: impl Fn(usize) -> Wind) {
        if self.done == 0 {
            self.bench.calm(gpu, works, &wind(0), CALM);
        }
        self.blow(gpu, works, ((much / self.big()) as usize).max(1), wind);
    }

    fn blow(&mut self, gpu: &Gpu, works: &Works, steps: usize, wind: impl Fn(usize) -> Wind) {
        let until = (self.done + steps).min(self.steps);
        let winds: Vec<Wind> = (self.done..until).map(wind).collect();
        self.bench.blow(gpu, works, &winds);
        self.done = until;
    }

    /// The land as the wind has left it, once that is there. Before that sand slides until it lies still.
    fn end(&mut self, gpu: &Gpu, works: &Works, wind: Wind, much: f32, pieces: usize) -> bool {
        let rounds = ((much / self.big() / SLIDE) as usize).clamp(1, REST).min(REST - self.rested);
        if rounds > 0 {
            self.bench.slide(gpu, works, &wind, rounds);
            self.rested += rounds;
            return false;
        }
        if self.fetch.is_none() {
            self.fetch_red = self.bench.left(gpu, works, &wind).map(|t| Fetch::new(gpu, t));
        }
        let fetch = self.fetch.get_or_insert_with(|| Fetch::new(gpu, self.bench.land()));
        if !fetch.is_done() && !fetch.take(gpu, &mut self.ground.sand, |v| v[0], pieces) {
            return false;
        }
        if self.fetch_red.as_mut().is_some_and(|f| !f.take(gpu, &mut self.ground.red, |v| v, pieces)) {
            return false;
        }
        (self.fetch, self.fetch_red) = (None, None);
        true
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

    pub fn go_on(&mut self, gpu: &Gpu, much: f32) -> Option<&Ground> {
        let recipe = self.recipe.clone();
        let wind = |i: usize| recipe.young_winds(i);
        if !self.job.lay(gpu, usize::MAX) {
            return None;
        }
        if self.job.done < self.job.steps {
            self.job.go_on(gpu, &self.works, much, wind);
            return None;
        }
        self.job.end(gpu, &self.works, wind(0), much, usize::MAX).then_some(&self.job.ground)
    }
}

/// What is made of a land.
#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Giants,
    Young,
    /// Small dunes on the back of all others. Only the great sand sea has these.
    Riders,
}

/// A land in the making.
pub struct Making {
    pub recipe: Rc<Recipe>,
    works: Rc<Works>,
    stage: Stage,
    /// What the wind has to do now, or what it has done last, and what comes after that.
    job: Option<Job>,
    next: Option<Bits<(Ground, usize)>>,
}

impl Making {
    pub fn new(works: Rc<Works>, recipe: Rc<Recipe>) -> Self {
        let next = Some(Bits::new(recipe.clone().begin()));
        Self { recipe, works, stage: Stage::Giants, job: None, next }
    }

    /// Makes what this number and so much sand give. `file`: the widest square of the land from the beginning, which is not
    /// made anew.
    pub fn of(works: Rc<Works>, kind: Kind, origin: Origin, file: &'static [u8]) -> Self {
        let recipe = Rc::new(origin.recipe(kind));
        if origin.seed != 0 {
            return Self::new(works, recipe);
        }
        let next = Some(Bits::new(recipe.clone().uncover(file)));
        Self { recipe, works, stage: Stage::Young, job: None, next }
    }

    /// Lets small dunes ride on a land that was grown without them.
    pub fn ride(works: Rc<Works>, recipe: Rc<Recipe>, ground: Ground) -> Self {
        let next = Some(Bits::new(recipe.clone().ride(ground)));
        Self { recipe, works, stage: Stage::Riders, job: None, next }
    }

    /// Goes on for about so many steps of wind over 1024 x 1024 points, or that many pieces of other work (`work.rs`). Returns
    /// the land once it is done.
    pub fn go_on(&mut self, gpu: &Gpu, much: f32, pieces: usize) -> Option<Ground> {
        if let Some(next) = &mut self.next {
            if let Some(begun) = next.go_on(pieces) {
                self.job = Some(Job::new(gpu, &self.works, begun));
                self.next = None;
            }
            return None;
        }
        let (recipe, job) = (self.recipe.clone(), self.job.as_mut()?);
        let wind = |i: usize| match self.stage {
            Stage::Giants => recipe.first_winds(i),
            Stage::Young => recipe.young_winds(i),
            Stage::Riders => recipe.rider_winds(i, 2.),
        };
        if !job.lay(gpu, pieces) {
            return None;
        }
        if job.done < job.steps {
            job.go_on(gpu, &self.works, much, wind);
            return None;
        }
        if !job.end(gpu, &self.works, wind(job.steps), much, pieces) {
            return None;
        }
        let ground = job.ground.clone();
        (self.stage, self.next) = match (self.stage, recipe.kind) {
            (Stage::Giants, _) => (Stage::Young, Some(Bits::new(recipe.go_on(ground)))),
            (Stage::Young, Kind::Erg) => (Stage::Riders, Some(Bits::new(recipe.ride(ground)))),
            _ => return Some(ground),
        };
        None
    }

    /// How much of the work is done, from 0 to 1.
    pub fn share(&self) -> f32 {
        let share = self.job.as_ref().map_or(0., |j| j.done as f32 / j.steps.max(1) as f32);
        let share = if self.next.is_some() { 0. } else { share };
        match self.stage {
            Stage::Giants => 0.3 * share,
            Stage::Young if self.recipe.kind == Kind::Erg => 0.3 + 0.65 * share,
            Stage::Young => 0.3 + 0.7 * share,
            Stage::Riders => 0.95 + 0.05 * share,
        }
    }

    /// The land as it is now, sand and rock, how large its cells are, and the hard ground. Nothing: not all of it is there.
    pub fn land(&self) -> Option<(&Texture, f32, Floor)> {
        self.job
            .as_ref()
            .filter(|j| j.laid == j.ground.size[1])
            .map(|j| (j.bench.land(), j.ground.cell, j.ground.floor))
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

    /// Hands the next rows of all of the land to the graphics card. Returns whether it has them all.
    pub fn lay(&mut self, gpu: &Gpu, pieces: usize) -> bool {
        self.wide.first_mut().is_none_or(|j| j.lay(gpu, pieces))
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
        let steps = if self.recipe.rides(square.cell) { RIDE } else { STEPS };
        self.wide.push(Job::new(gpu, &self.works, (square, steps)));
    }

    /// Goes on with the finest square, for about so many steps of wind over 1024 x 1024 points or that many pieces of other
    /// work. Returns whether it is done.
    pub fn go_on(&mut self, gpu: &Gpu, much: f32, pieces: usize) -> bool {
        if self.wide.iter_mut().any(|j| !j.lay(gpu, pieces)) {
            return false;
        }
        let Some((job, wide)) = self.wide.split_last_mut() else { return true };
        job.go_on_within(gpu, &self.works, &self.recipe, wide, much, 40, pieces)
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
        much: f32,
        calm: usize,
        pieces: usize,
    ) -> bool {
        /// So often the wider lands find out about the air again.
        const AGAIN: usize = 10;
        let cell = self.ground.cell;
        let wind = |i: usize| recipe.window_winds(i, cell);
        // no picture should wait longer for one part of it than for another, so each only gets so much
        let big = self.big();
        let mut left = much;
        while self.done < self.steps && left > 0. {
            if self.done.is_multiple_of(AGAIN) && self.heard < wide.len() {
                let (before, here) = wide.split_at_mut(self.heard);
                let here = &mut here[0];
                let big = here.big();
                if let (Some(b), 0) = (before.last(), self.rounds) {
                    here.bench.listen(gpu, works, &b.bench, b.ground.from_corner(here.ground.corner));
                }
                if self.done == 0 && self.rounds < calm {
                    let some = ((left / big / ROUND) as usize).clamp(1, calm - self.rounds);
                    here.bench.calm(gpu, works, &wind(0), some);
                    self.rounds += some;
                    left -= some as f32 * ROUND * big;
                } else {
                    here.bench.air(gpu, works, &wind(self.done));
                    left -= AIR * big;
                    (self.heard, self.rounds) = (self.heard + 1, 0);
                }
                continue;
            }
            if self.done.is_multiple_of(AGAIN) && self.rounds == 0 {
                if let Some(b) = wide.last() {
                    self.bench.listen(gpu, works, &b.bench, b.ground.from_corner(self.ground.corner));
                }
            }
            if self.done == 0 && self.rounds < CALM {
                let some = ((left / big / ROUND) as usize).clamp(1, CALM - self.rounds);
                self.bench.calm(gpu, works, &wind(0), some);
                self.rounds += some;
                left -= some as f32 * ROUND * big;
                continue;
            }
            // what is left over is too little for a step, if there was something else before
            let some = ((left / big).round() as usize)
                .max((left == much) as usize)
                .min(AGAIN - self.done % AGAIN)
                .min(self.steps - self.done);
            if some == 0 {
                break;
            }
            self.blow(gpu, works, some, wind);
            left -= some as f32 * big;
            if self.done.is_multiple_of(AGAIN) {
                (self.heard, self.rounds) = (0, 0);
            }
        }
        self.done >= self.steps && self.end(gpu, works, wind(self.steps), much, pieces)
    }
}

/// So many steps at once are a good piece of work.
pub const PIECE: f32 = AT_ONCE as f32;

#[cfg(test)]
mod tests {
    use super::*;

    /// Most points of the plate are only filled in, and that is hardly less exact.
    #[test]
    fn the_plate_is_as_it_should_be() {
        for (kind, cells) in [(Kind::Erg, [16., 8., 2., 0.5]), (Kind::Pan, [4., 2., 1., 0.25])] {
            for seed in [3, 8] {
                let r = Recipe::new(kind, seed);
                for cell in cells {
                    let (n, corner) = (256, [517. * cell, 1033. * cell]);
                    let plate = now(r.plate([n, n - 40], cell, corner, &mut Work::default()));
                    assert_eq!(plate.len(), n * (n - 40));
                    let at =
                        |i: usize| r.bed.high((i % n) as f32 * cell + corner[0], (i / n) as f32 * cell + corner[1]);
                    let off: Vec<f32> = plate.iter().enumerate().map(|(i, p)| (at(i) - COVER - p).abs()).collect();
                    let (most, mean) =
                        (off.iter().fold(0f32, |a, b| a.max(*b)), off.iter().sum::<f32>() / off.len() as f32);
                    println!(
                        "{kind:?} {seed}, points {cell} m apart: at most {most:.3} m off, {mean:.4} m in the mean"
                    );
                    assert!(most < 0.15 && mean < 0.01, "{most} m off, {mean} m in the mean");
                }
            }
        }
    }

    /// The wind meets each wall there is, also those that stand across the edge where the land goes round.
    #[test]
    fn no_wall_is_missing() {
        for seed in 1..=12 {
            let r = Recipe::new(Kind::Pan, seed);
            let (n, side) = (256, r.bed.side);
            let cell = side / n as f32;
            for corner in [[0.; 2], [0.8 * side, 0.7 * side]] {
                let ground = r.lay([n; 2], cell, corner, true, &vec![0.; n * n], Floor::DEEP, 0.);
                let there = |i: usize| {
                    let p = [corner[0] + (i % n) as f32 * cell, corner[1] + (i / n) as f32 * cell];
                    let high = r.rocks.iter().filter_map(|o| {
                        let near = [0, 1].map(|k| (p[k] - o.at[k]) - ((p[k] - o.at[k]) / side).round() * side);
                        o.mesa.as_ref().filter(|m| m.nearest(near) == 0.).map(|m| m.bulk(o.at, near, cell))
                    });
                    high.fold(f32::MIN, f32::max)
                };
                // right at an edge a point may be in or out
                let low = (0..n * n).filter(|i| ground.rock[*i] < there(*i) - 1.).count();
                println!("land {seed}, turns {:?}, from {corner:.0?}: {low} points without their wall", r.bed.turns);
                assert!(low < 4, "land {seed}: {low} points without their wall");
            }
        }
    }

    /// Lands come from all parts of the sand sea, as often as that part is large.
    #[test]
    fn regions_have_their_shares() {
        let mut many = [0f32; REGIONS.len()];
        (1..5001).for_each(|seed| many[region(seed)] += 1. / 5000.);
        let mut before = 0.;
        for (k, many) in REGIONS.iter().zip(many) {
            assert!((many - (k.until - before)).abs() < 0.02, "{many} instead of {}", k.until - before);
            before = k.until;
        }
    }
}

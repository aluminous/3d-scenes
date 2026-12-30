//! What has to be known about each square of a land before it can be drawn, and the pictures of that which the graphics card
//! gets.

use crate::crests::{Crests, STILL};
use crate::gpu::*;
use crate::ground::Blocks;
use crate::land::{Land, Level, Sweep, LEVELS, N};
use crate::shadows;
use crate::speeds::Speeds;
use crate::work::{Work, STOP};
use std::sync::Arc;
use wgpu::*;

/// Half the size again and again, down to one pixel. `size` and `parts` numbers for each pixel.
pub async fn shrink(first: Vec<f32>, size: usize, parts: usize, work: &mut Work) -> Vec<Vec<f32>> {
    let mut all = vec![first];
    let mut n = size;
    while n > 1 {
        let from = &all[all.len() - 1];
        let m = n / 2;
        let mut to = vec![0.; m * m * parts];
        for y in 0..m {
            for x in 0..m {
                for p in 0..parts {
                    let at = |a: usize, b: usize| from[((y * 2 + b) * n + x * 2 + a) * parts + p];
                    to[(y * m + x) * parts + p] = (at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1)) / 4.;
                }
            }
            work.step(1 + m as u32 / 64).await;
        }
        all.push(to);
        n = m;
    }
    all
}

/// The same numbers in 16 bits each.
async fn small(v: &[f32], work: &mut Work) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len() * 2);
    for some in v.chunks(1024) {
        out.extend(halves(some));
        work.step(3).await;
    }
    out
}

/// One square of a land.
pub struct Chart {
    /// The slopes in all sizes; how much of the sky each point sees, how red the sand is, how thick it lies and on what; and how
    /// the air behind the dunes stands still.
    slopes: Vec<Vec<u8>>,
    skin: Vec<[u8; 4]>,
    still: Vec<u8>,
    /// How far above the ground the still air reaches, and how fast the wind is that goes over it.
    pub air: Sweep,
    pub(crate) speeds: Speeds,
    pub blocks: Arc<Blocks>,
}

/// How red sand is of which nothing is known.
const MIDDLING: u8 = 140;
/// Slopes are needed in so many sizes.
const SIZES: usize = 9;

impl Chart {
    /// `wider`: of the square around this one.
    pub async fn new(land: &Land, k: usize, wider: Option<&Self>, work: &mut Work) -> Self {
        let level = &*land.levels[k];
        let mut slopes = vec![];
        for l in shrink(level.slopes(k == 0, work).await, N, 2, work).await.iter().take(SIZES) {
            slopes.push(small(l, work).await);
        }
        let m = N / 2;
        let open = {
            let open = level.open(k.checked_sub(1).map(|k| &*land.levels[k]), work).await;
            let of = |i: usize| {
                let (x, y) = (i % m, i / m);
                let q = N / 4;
                let o = |a: usize, b: usize| open[((y + b) / 2).min(q - 1) * q + ((x + a) / 2).min(q - 1)];
                let open = (o(0, 0) + o(1, 0) + o(0, 1) + o(1, 1)) / 4.;
                (open.clamp(0., 1.) * 255.).round() as u8
            };
            work.step(3 * STOP).await;
            (0..m * m).map(of).collect::<Vec<u8>>()
        };
        // the nearest square that knows how red the sand is
        let knows = land.levels[..k].iter().rev().find(|l| !l.skin.red.is_empty());
        let red = match knows {
            Some(wider) if level.skin.red.is_empty() => wider.red_in(level.cell, level.corner),
            _ => vec![],
        };
        work.step(12 * STOP).await;
        let red = |i: usize| match level.skin.red.get(i) {
            Some(red) => *red,
            None => red.get(i).map_or(MIDDLING, |v| (v * 255.).round() as u8),
        };
        let cover = |i: usize| level.skin.cover.get(i).copied().unwrap_or(255);
        let clay = |i: usize| level.skin.clay.get(i).copied().unwrap_or(0);
        let skin = (0..m * m).map(|i| [open[i], red(i), cover(i), clay(i)]).collect();
        work.step(3 * STOP).await;
        let air = land.swept(k, land.wind, STILL, wider.map(|w| &w.air), work).await.straightened(work).await;
        let over: Vec<f32> = (0..m * m).map(|i| air.over[i / m * 2 * N + i % m * 2]).collect();
        work.step(4 * STOP).await;
        let speeds = Speeds::new(land, k, &over, wider.map(|w| &w.speeds), work).await;
        // where the wind comes to the ground, less than 0
        let both = |i: usize| [if over[i] > 0. { over[i] } else { over[i].max(-0.5) }, speeds.at(i)];
        let both: Vec<f32> = (0..m * m).flat_map(both).collect();
        work.step(5 * STOP).await;
        let still = small(&both, work).await;
        let blocks = Arc::new(Blocks::new(level, k == 0, work).await);
        Self { slopes, skin, still, air, speeds, blocks }
    }
}

/// All squares of a land. `known`: those that are known from before, the widest first.
pub async fn all(land: &Land, known: &[Arc<Chart>], work: &mut Work) -> Vec<Arc<Chart>> {
    let mut charts = known.to_vec();
    for k in known.len()..land.levels.len() {
        let chart = Chart::new(land, k, charts.last().map(|c| &**c), work).await;
        charts.push(chart.into());
    }
    charts
}

/// All that is known about a land.
pub struct Atlas {
    pub charts: Vec<Arc<Chart>>,
    pub crests: Crests,
    /// The shade for this lamp, if it was asked for: for each square, and whether its rows are the columns of the land.
    pub shade: Vec<(Vec<u8>, bool)>,
    pub lamp: Option<[f32; 3]>,
}

impl Atlas {
    pub async fn new(land: Land, known: Vec<Arc<Chart>>, middle: [f32; 2], lamp: Option<[f32; 3]>) -> Self {
        let work = &mut Work::default();
        let charts = all(&land, &known, work).await;
        let crests = Crests::new(&land, &charts, middle, work).await;
        let mut shade = vec![];
        if let Some(lamp) = lamp {
            let mut last: Option<Sweep> = None;
            for k in 0..land.levels.len() {
                let s = shadows::shade(&land, k, lamp, last.as_ref(), work).await;
                let mut bytes = Vec::with_capacity(4 * N * N);
                for (over, far) in s.over.chunks_exact(N).zip(s.far.chunks_exact(N)) {
                    bytes.extend_from_slice(bytemuck::cast_slice(&pairs(over, far)));
                    work.step(6).await;
                }
                shade.push((bytes, s.turned));
                last = Some(s);
            }
        }
        Self { charts, crests, shade, lamp }
    }
}

/// The pictures of a land.
pub struct Pictures {
    pub heights: Texture,
    pub slopes: Texture,
    pub skin: Texture,
    pub shade: Texture,
    pub still: Texture,
}

impl Pictures {
    pub fn new(gpu: &Gpu) -> Self {
        let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
        let (n, all) = (N as u32, LEVELS as u32);
        let make = |label, n, format, mips| gpu.texture(label, [n, n, all], format, usage, mips, 1);
        Self {
            heights: make("heights", n, TextureFormat::R32Float, 1),
            slopes: make("slopes", n, TextureFormat::Rg16Float, SIZES as u32),
            skin: make("skin", n / 2, TextureFormat::Rgba8Unorm, 1),
            shade: make("shade", n, TextureFormat::Rg16Float, 1),
            still: make("still air", n / 2, TextureFormat::Rg16Float, 1),
        }
    }

    /// One of the pictures of a square after the other: where it goes, in which size, and what it shows.
    fn one<'a>(&'a self, i: usize, level: &'a Level, chart: &'a Chart) -> Option<(&'a Texture, u32, &'a [u8])> {
        Some(match i {
            0 => (&self.heights, 0, bytemuck::cast_slice(&level.heights)),
            1 => (&self.skin, 0, chart.skin.as_flattened()),
            2 => (&self.still, 0, &chart.still),
            _ => (&self.slopes, i as u32 - 3, chart.slopes.get(i - 3)?),
        })
    }
}

/// How far the pictures of a land are filled.
#[derive(Default)]
pub struct Filling {
    level: usize,
    picture: usize,
    row: u32,
}

impl Filling {
    /// Goes on with so many bytes, more or less. Returns whether all of them are there.
    pub fn go_on(&mut self, gpu: &Gpu, to: &Pictures, land: &Land, atlas: &Atlas, bytes: usize) -> bool {
        let mut left = bytes;
        while let (Some(level), Some(chart)) = (land.levels.get(self.level), atlas.charts.get(self.level)) {
            let next = to.one(self.picture, level, chart).or_else(|| {
                let shade = atlas.shade.get(self.level).filter(|_| self.picture == 3 + SIZES)?;
                Some((&to.shade, 0, &shade.0[..]))
            });
            let Some((texture, mip, data)) = next else {
                *self = Self { level: self.level + 1, ..Default::default() };
                continue;
            };
            if left == 0 {
                return false;
            }
            let rows = texture.height() >> mip;
            let row = data.len() / rows as usize;
            let many = ((left / row).max(1) as u32).min(rows - self.row);
            let from = self.row as usize * row;
            let some = from..from + many as usize * row;
            left = left.saturating_sub(some.len());
            gpu.rows(texture, self.level as u32, mip, self.row, &data[some]);
            self.row += many;
            if self.row == rows {
                (self.picture, self.row) = (self.picture + 1, 0);
            }
        }
        true
    }
}

//! The clouds. Three panoramas take turns: two are shown, with their fields mixed, so that contours slide instead of fading, while
//! the third is painted a few tiles at a time.

use crate::clouds::{clouds, LOBES};
use crate::gpu::*;
use crate::math::*;
use crate::shaders;
use wgpu::*;

/// Tiles across and up.
const TILES: [u32; 2] = [32, 6];
const TOTAL: u32 = TILES[0] * TILES[1];
/// Tiles that can be painted at once.
const MOST: u32 = 16;
/// The first two are painted as if the clouds had risen by so many metres in between, so that they move from the first frame.
pub const RISE: f64 = 26.;

/// The same as in `cloud.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Tile {
    light: [f32; 3],
    time: f32,
    from: [u32; 2],
    to: [u32; 2],
    angle: f32,
    pad: [f32; 3 + 52],
}

pub struct Panorama {
    size: [u32; 2],
    pub views: [TextureView; 3],
    canvas: [BindGroup; 3],
    pipeline: ComputePipeline,
    tiles: Buffer,
    /// The two that are shown, then the one that is painted.
    order: [usize; 3],
    /// How far that one is, in tiles, and how many more are due.
    done: u32,
    due: f64,
    /// Tiles without which nothing can be shown yet.
    missing: u32,
    /// How far the clouds had risen when it was begun, and the light it is painted in.
    risen: f64,
    light: V3,
    /// How many are to be painted faster, because the light has changed.
    hurry: u32,
}

impl Panorama {
    /// `width` in pixels.
    pub fn new(gpu: &Gpu, billows: &TextureView, repeat: &Sampler, width: u32) -> Self {
        let width = width.min(gpu.device.limits().max_texture_dimension_2d);
        let size = [width, round(f64::from(width) * (1.05 + 0.035) / TAU) as u32];
        let usage = TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING;
        let paint =
            |_| gpu.texture("clouds", [size[0], size[1], 1], COLOR, usage, 1, 1).create_view(&Default::default());
        let views = [0, 1, 2].map(paint);
        let mut lobes: Vec<[f32; 4]> = Vec::new();
        for c in clouds() {
            lobes.push(c.bound.map(|v| v as f32));
            lobes.push([c.base, c.size, c.seed, 0.].map(|v| v as f32));
            lobes.extend((0..LOBES).map(|i| c.lobes.get(i).map_or([0.; 4], |l| l.map(|v| v as f32))));
        }
        let lobes = gpu.filled("lobes", BufferUsages::STORAGE, &lobes);
        let tiles = gpu.buffer("tiles of clouds", BufferUsages::UNIFORM, u64::from(MOST) * SLOT);
        let kinds =
            [(0, Kind::Slot(SLOT)), (1, Kind::Storage), (2, Kind::Texture3), (3, Kind::Sampler), (4, Kind::Canvas)];
        let layout = gpu.layout("clouds", ShaderStages::COMPUTE, &kinds);
        let canvas = views.each_ref().map(|to| {
            gpu.bind(
                "clouds",
                &layout,
                &[
                    (0, slot(&tiles, SLOT)),
                    (1, lobes.as_entire_binding()),
                    (2, BindingResource::TextureView(billows)),
                    (3, BindingResource::Sampler(repeat)),
                    (4, BindingResource::TextureView(to)),
                ],
            )
        });
        let pipeline = gpu.compute("clouds", shaders::CLOUD, &[&layout], &[]);
        Self {
            size,
            views,
            canvas,
            pipeline,
            tiles,
            order: [1, 2, 0],
            done: 0,
            due: 0.,
            missing: 2 * TOTAL,
            risen: 0.,
            light: [0., 1., 0.],
            hurry: 0,
        }
    }

    /// Forgets what has been painted.
    pub fn restart(&mut self) {
        (self.order, self.done, self.due, self.missing, self.hurry) = ([1, 2, 0], 0, 0., 2 * TOTAL, 0);
    }

    /// How much of the first two is there, from 0 to 1.
    pub fn begun(&self) -> f64 {
        1. - f64::from(self.missing) / f64::from(2 * TOTAL)
    }

    /// The light begins to change: the next few are painted faster, until it has arrived.
    pub fn follow(&mut self) {
        self.hurry = 3;
    }

    /// The light has changed at once, if it was about to. What has just been begun in the old one is dropped.
    pub fn catch_up(&mut self) {
        if self.hurry > 0 {
            (self.done, self.hurry) = (0, 2);
        }
    }

    /// Lets time pass in which `tiles` are to be painted. When the clouds stand still, only a new light calls for that.
    pub fn step(&mut self, tiles: f64, still: bool) {
        let share = match (self.hurry, still) {
            (0, true) => 0.,
            (0, false) => 1.,
            _ => 3.,
        };
        self.due = (self.due + tiles * share).min(MOST.into());
    }

    /// Which two are shown (the second is always the one after the first), and how far the second has come in.
    pub fn shown(&self) -> (usize, f64) {
        (self.order[0], f64::from(self.done) / f64::from(TOTAL))
    }

    /// Paints the tiles that are due, or as many as it can as long as nothing can be shown. `light`: where it comes from; `risen`:
    /// how many metres the clouds have risen; `turned`: how far the sky has turned.
    pub fn paint(&mut self, gpu: &Gpu, encoder: &mut CommandEncoder, light: V3, risen: f64, turned: f64) {
        let count = if self.missing > 0 { MOST } else { self.due as u32 };
        if count == 0 {
            return;
        }
        if self.done == 0 {
            (self.risen, self.light) = (risen - f64::from(self.missing.div_ceil(TOTAL)) * RISE, light);
        }
        // the panorama turns, so the light is turned back
        let ((s, c), l) = ((-turned).sin_cos(), self.light);
        let light = [l[0] * c - l[2] * s, l[1], l[0] * s + l[2] * c].map(|v| v as f32);
        let count = count.min(TOTAL - self.done);
        let edge = |k: u32, axis: usize| (k * self.size[axis] + TILES[axis] / 2) / TILES[axis];
        let tiles: Vec<_> = (self.done..self.done + count)
            .map(|k| {
                let [i, j] = [k % TILES[0], k / TILES[0]];
                let angle = (TAU / f64::from(self.size[0])) as f32;
                let (from, to) = ([edge(i, 0), edge(j, 1)], [edge(i + 1, 0), edge(j + 1, 1)]);
                Tile { light, time: self.risen as f32, from, to, angle, pad: [0.; 55] }
            })
            .collect();
        gpu.queue.write_buffer(&self.tiles, 0, bytemuck::cast_slice(&tiles));
        {
            let mut pass = gpu.work(encoder, "clouds");
            pass.set_pipeline(&self.pipeline);
            for (i, t) in (0..).zip(&tiles) {
                pass.set_bind_group(0, &self.canvas[self.order[2]], &[i * SLOT as u32]);
                pass.dispatch_workgroups((t.to[0] - t.from[0]).div_ceil(8), (t.to[1] - t.from[1]).div_ceil(8), 1);
            }
        }
        self.done += count;
        self.missing = self.missing.saturating_sub(count);
        self.due = (self.due - f64::from(count)).max(0.);
        if self.done == TOTAL {
            self.order.rotate_left(1);
            self.done = 0;
            self.hurry = self.hurry.saturating_sub(1);
        }
    }
}

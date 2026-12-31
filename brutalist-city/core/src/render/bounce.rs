//! Light that the sunny parts of the street throw back into the shade. A grid of points in the air over the avenue knows how much
//! of it there is. The grid comes along with the camera, and in every frame a few of its points take another look, each time in
//! other directions.
//!
//! Shaders: bounce.wgsl and bounce_grid.wgsl, with bounce_guess.wgsl or bounce_traced.wgsl.

use super::gpu::{Gpu, Holds, slot, wgsl};
use super::rays::Rays;
use crate::math::Vec3;
use wgpu::*;

/// Points along the avenue, up, and across, and how far they are apart in meters.
pub const POINTS: [u32; 3] = [64, 12, 24];
pub const APART: f64 = 6.;
/// How many share a job in the shader, up and across.
pub const JOB: [u32; 2] = [4, 8];
/// How many slices take another look in a frame, and how much of what they knew stays at most.
const AGAIN: usize = 4;
const KEEP: f32 = 0.8;
/// How many looks every point takes at once after a cut.
const AT_ONCE: usize = 4;

/// All points at the same place along the avenue, `Slice` in the shader.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Slice {
    at: f32,
    layer: u32,
    keep: f32,
    turn: f32,
}

const SLICES: usize = POINTS[0] as usize;
const LIST: u64 = (SLICES * size_of::<Slice>()) as u64;

/// The program that fills the grid.
pub struct Bouncer {
    pipeline: ComputePipeline,
    layout: BindGroupLayout,
    /// Whether it traces rays through the city itself.
    traces: bool,
}

impl Bouncer {
    pub fn new(gpu: &Gpu, base: &BindGroupLayout, traces: bool) -> Self {
        let own = [(30, Holds::Fill), (31, Holds::Slot(LIST)), (32, Holds::FillSpace), (33, Holds::List)];
        let maps = [(10, Holds::DepthLayers), (11, Holds::Compare), (12, Holds::Depth)];
        let scene = [(24, Holds::Scene), (25, Holds::List), (26, Holds::List), (27, Holds::Layers)];
        let scene = if traces { &scene[..] } else { &[] };
        let layout = gpu.layout("bounce", ShaderStages::COMPUTE, &[&maps[..], &own[..], scene].concat());
        let source = if traces {
            wgsl!(
                "ray_query" "common" "frame" "screen" "shadow" "height" "bounce_grid" "bounce" "side" "rays" "bounce_traced"
            )
        } else {
            wgsl!("common" "frame" "screen" "shadow" "height" "bounce_grid" "bounce" "bounce_guess")
        };
        let module = gpu.module("bounce", source);
        Self { pipeline: gpu.worker("bounce", &module, "throw_back", &[base, &layout]), layout, traces }
    }
}

/// The grid.
pub struct Bounce {
    pub view: TextureView,
    /// What the points know, and a copy of it for those that look at others.
    points: Buffer,
    before: Buffer,
    group: BindGroup,
    /// Lists of the slices that take a look, one after the other.
    lists: Buffer,
    /// How long each list of this frame is.
    counts: Vec<u32>,
    turns: Turns,
    /// Where the light came from in the frame before.
    light: Vec3,
    /// Whether the camera is somewhere else all of a sudden.
    elsewhere: bool,
}

/// Whose turn it is.
#[derive(Debug)]
struct Turns {
    /// Which slice along the avenue each layer of the grid holds, and how many looks it has taken.
    layers: [Option<(i64, u32)>; SLICES],
    next: usize,
}

impl Bounce {
    /// `maps`: the shadow maps and the map of heights. `in_light`: compares with the former.
    pub fn new(
        gpu: &Gpu,
        program: &Bouncer,
        rays: Option<&Rays>,
        [shadows, heights]: [&TextureView; 2],
        in_light: &Sampler,
    ) -> Self {
        let view = gpu.space("bounce", POINTS).create_view(&Default::default());
        let all: u64 = POINTS.iter().map(|n| u64::from(*n)).product();
        let points = gpu.buffer("points", BufferUsages::STORAGE | BufferUsages::COPY_SRC, all * 16);
        let before = gpu.buffer("points before", BufferUsages::STORAGE, all * 16);
        let lists = gpu.buffer("slices", BufferUsages::UNIFORM, LIST * AT_ONCE as u64);
        let mut resources = vec![
            (10, BindingResource::TextureView(shadows)),
            (11, BindingResource::Sampler(in_light)),
            (12, BindingResource::TextureView(heights)),
            (30, points.as_entire_binding()),
            (31, slot(&lists, LIST)),
            (32, BindingResource::TextureView(&view)),
            (33, before.as_entire_binding()),
        ];
        if let Some(rays) = rays.filter(|_| program.traces) {
            resources.extend([
                (24, rays.scene.as_binding()),
                (25, rays.sides.as_entire_binding()),
                (26, rays.members.as_entire_binding()),
                (27, BindingResource::TextureView(&rays.sheets)),
            ]);
        }
        let group = gpu.bind("bounce", &program.layout, &resources);
        Self {
            view,
            points,
            before,
            group,
            lists,
            counts: Vec::new(),
            turns: Turns::NONE,
            light: Vec3::ZERO,
            elsewhere: true,
        }
    }

    /// Gets ready for a frame, and tells from where to where the grid reaches along the avenue, relative to the camera. `light`:
    /// where it comes from, if there is any.
    pub fn prepare(&mut self, gpu: &Gpu, eye: Vec3, ahead: Vec3, light: Option<Vec3>, restart: bool) -> [f32; 2] {
        let long = f64::from(POINTS[0]) * APART;
        let first = ((eye.z + ahead.z * long * 0.25 - long * 0.5) / APART).floor() as i64;
        self.counts.clear();
        self.elsewhere = restart;
        if let Some(light) = light {
            // the sun does not leap, but somebody may set the clock
            if restart || light.dot(self.light) < 0.999 {
                self.turns = Turns::NONE;
            }
            self.light = light;
            for round in 0..if restart { AT_ONCE } else { 1 } {
                let slices = self.turns.take(first, eye.z, restart);
                let bytes = bytemuck::cast_slice(&slices);
                gpu.queue.write_buffer(&self.lists, round as u64 * LIST, bytes);
                self.counts.push(slices.len() as u32);
            }
        }
        let start = first as f64 * APART - eye.z;
        [start, start + long].map(|z| z as f32)
    }

    /// Fills the points that are due.
    pub fn run(&self, gpu: &Gpu, program: &Bouncer, base: &BindGroup, encoder: &mut CommandEncoder) {
        if self.elsewhere {
            encoder.clear_buffer(&self.points, 0, None);
        }
        for (round, &count) in self.counts.iter().enumerate() {
            encoder.copy_buffer_to_buffer(&self.points, 0, &self.before, 0, None);
            let mut pass = gpu.work(encoder, "bounce");
            pass.set_pipeline(&program.pipeline);
            pass.set_bind_group(0, base, &[]);
            pass.set_bind_group(1, &self.group, &[round as u32 * LIST as u32]);
            pass.dispatch_workgroups(POINTS[1] / JOB[0], POINTS[2] / JOB[1], count);
        }
    }
}

impl Turns {
    const NONE: Self = Self { layers: [None; SLICES], next: 0 };

    /// The slices that take a look now: those whose turn it is and those that have just come into the grid, or all of them.
    /// `first`: the first one that the grid holds.
    fn take(&mut self, first: i64, eye: f64, all: bool) -> Vec<Slice> {
        let mut slices = Vec::new();
        for number in first..first + SLICES as i64 {
            let layer = number.rem_euclid(SLICES as i64) as usize;
            let looks = self.layers[layer].filter(|(n, _)| *n == number).map_or(0, |(_, looks)| looks);
            let has_turn = (layer + SLICES - self.next) % SLICES < AGAIN;
            if all || has_turn || looks == 0 {
                slices.push(Slice {
                    at: ((number as f64 + 0.5) * APART - eye) as f32,
                    layer: layer as u32,
                    keep: (looks as f32 / (looks + 1) as f32).min(KEEP),
                    turn: (looks % 64) as f32,
                });
                self.layers[layer] = Some((number, looks + 1));
            }
        }
        self.next = (self.next + AGAIN) % SLICES;
        slices
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_slice_gets_its_turn() {
        let mut turns = Turns::NONE;
        assert_eq!(turns.take(-10, 0., false).len(), SLICES, "at first nothing is known");
        let mut looks = [0; SLICES];
        for _ in 0..SLICES / AGAIN {
            for slice in turns.take(-10, 0., false) {
                looks[slice.layer as usize] += 1;
                assert_eq!((slice.keep, slice.turn), (0.5, 1.));
            }
        }
        assert_eq!(looks, [1; SLICES]);

        // the grid moves on by two slices, which are looked at whether it is their turn or not
        let new: Vec<_> = turns.take(-8, 12., false).into_iter().filter(|s| s.keep == 0.).collect();
        assert_eq!(new.iter().map(|s| s.layer).collect::<Vec<_>>(), [54, 55]);
        assert_eq!(new[0].at, 54.5 * APART as f32 - 12.);
    }
}

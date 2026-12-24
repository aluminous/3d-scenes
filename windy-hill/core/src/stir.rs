//! What moves through grass and water, a finger or the visitor, and what that leaves behind: blades swing back, rings run out.
//! `stir.wgsl` works it out for a square round the visitor. As long as nothing is stirred, nothing is worked out.

use crate::gpu::*;
use crate::math::hypot;
use crate::shaders;
use std::f64::consts::TAU;
use wgpu::*;

/// Cells along a side of the square, and metres to a cell. `stir.wgsl` has the same.
const N: u32 = 512;
const CELL: f64 = 0.1;
/// Seconds until everything has come to rest.
const REST: f64 = 8.;
/// The longest step of time that the shader can take, and the most that is worked out at once, in seconds.
const STEP: f64 = 1. / 60.;
const LONGEST: f64 = 0.3;
/// The number of a cell that is far away from all others.
const NOWHERE: [i32; 2] = [1 << 24; 2];

/// The way of something that moves through the grass, since the last frame, and how firmly it does.
#[derive(Clone, Copy, Default)]
struct Way {
    from: [f64; 2],
    to: [f64; 2],
    firm: f64,
}

/// The same as `Stir` in `stir.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Step {
    middle: [i32; 2],
    before: [i32; 2],
    ways: [[f32; 4]; 2],
    firm: [f32; 2],
    dt: f32,
    press: f32,
}

pub struct Stir {
    /// What the other shaders read (`stirred.wgsl`).
    pub field: TextureView,
    program: ComputePipeline,
    steps: Buffer,
    /// From this texture to the other one, and back.
    bound: [BindGroup; 2],
    ways: [Way; 2],
    /// Seconds that are still to be worked out, all seconds so far, and those until everything is at rest.
    due: f64,
    time: f64,
    awake: f64,
    /// The cell in the middle when the textures were written.
    middle: [i32; 2],
}

impl Stir {
    pub fn new(gpu: &Gpu) -> Self {
        let usage = TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING;
        let [field, other] = ["stirred", "stirred before"]
            .map(|label| gpu.texture(label, [N, N, 1], FIELD, usage, 1, 1).create_view(&Default::default()));
        let kinds = [(0, Kind::Slot(size_of::<Step>() as u64)), (1, Kind::Pixels), (2, Kind::Field)];
        let layout = gpu.layout("stir", ShaderStages::COMPUTE, &kinds);
        let steps = gpu.buffer("steps", BufferUsages::UNIFORM, 2 * SLOT);
        let bound = [[&field, &other], [&other, &field]].map(|views| {
            let [was, is] = views.map(BindingResource::TextureView);
            gpu.bind("stir", &layout, &[(0, slot(&steps, size_of::<Step>() as u64)), (1, was), (2, is)])
        });
        Self {
            program: gpu.compute("stir", shaders::STIR, &[&layout], &[]),
            field,
            steps,
            bound,
            ways: Default::default(),
            due: 0.,
            time: 0.,
            awake: 0.,
            middle: NOWHERE,
        }
    }

    /// Everything is at rest at once.
    pub fn rest(&mut self) {
        (self.ways, self.due, self.awake, self.middle) = (Default::default(), 0., 0., NOWHERE);
    }

    /// Lets time pass, for a visitor at x and z. `at`: where a finger and the visitor are, if they are in the grass or in the water.
    /// Returns whether there is work for the graphics card.
    pub fn step(
        &mut self,
        gpu: &Gpu,
        encoder: &mut CommandEncoder,
        dt: f64,
        [x, z]: [f64; 2],
        at: [Option<[f64; 2]>; 2],
    ) -> bool {
        for (way, at) in self.ways.iter_mut().zip(at) {
            if let Some(at) = at {
                if way.firm < 0.05 {
                    way.from = at;
                }
                way.to = at;
                self.awake = REST;
            }
            let firm = if at.is_some() { 1. } else { 0. };
            way.firm += (firm - way.firm) * (1. - (-dt * 18.).exp());
        }
        if self.awake > 0. {
            self.awake -= dt;
            self.time += dt;
            self.due += dt;
            // on a fast display not in every frame
            if self.due > 0.9 * STEP {
                self.work(gpu, encoder, [x, z].map(|v| (v / CELL).floor() as i32));
                return true;
            }
        } else if self.middle != NOWHERE {
            self.rest();
        }
        false
    }

    /// Works out what has become of it since the last time.
    fn work(&mut self, gpu: &Gpu, encoder: &mut CommandEncoder, middle: [i32; 2]) {
        let time = self.due.min(LONGEST);
        // an even number, so that the last step always writes the first texture
        let count = (time / (2. * STEP) - 0.01).ceil() as u32 * 2;
        // a finger trembles a little, so that rings keep coming, and a quick stroke pushes the water before it
        let Way { from, to, firm } = self.ways[0];
        let pace = hypot(to[0] - from[0], to[1] - from[1]) / self.due;
        let press = 0.06 * firm * (0.5 + (self.time * 10. % TAU).sin() + (pace * 0.5).min(3.));
        let first = Step {
            middle,
            before: self.middle,
            ways: self.ways.map(|w| [w.from[0], w.from[1], w.to[0], w.to[1]].map(|v| v as f32)),
            firm: self.ways.map(|w| w.firm as f32),
            dt: (time / f64::from(count)) as f32,
            press: press as f32,
        };
        for (i, step) in [first, Step { before: middle, ..first }].iter().enumerate() {
            gpu.queue.write_buffer(&self.steps, i as u64 * SLOT, bytemuck::bytes_of(step));
        }
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&self.program);
        for i in 0..count {
            pass.set_bind_group(0, &self.bound[i as usize % 2], &[i.min(1) * SLOT as u32]);
            pass.dispatch_workgroups(N / 8, N / 8, 1);
        }
        (self.middle, self.due) = (middle, 0.);
        for way in &mut self.ways {
            way.from = way.to;
        }
    }

    /// What `Frame::stir` holds: is anything stirred, and where the middle of the square is.
    pub fn place(&self) -> [f32; 4] {
        if self.middle == NOWHERE {
            return [0.; 4];
        }
        let [x, z] = self.middle.map(|n| (f64::from(n) * CELL) as f32);
        [1., x, z, 0.]
    }
}

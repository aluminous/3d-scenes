//! A shoal of fish that lives on the graphics chip. A compute shader moves them, right where they are drawn from.

use std::cell::Cell;

use bytemuck::{Pod, Zeroable, bytes_of};
use wgpu::*;

use super::gpu::*;
use crate::things;

/// See its namesake in shoal.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Moment {
    phases: [f32; 4],
    rates: [f32; 4],
    threats: [[f32; 4]; 16],
    span: f32,
    size: f32,
    floor: f32,
    _gap: u32,
}

pub struct Shoal {
    /// What places each fish.
    pub fish: Buffer,
    moment: Buffer,
    swim: ComputePipeline,
    group: BindGroup,
    /// Up to when they have swum.
    time: Cell<f64>,
}

impl Shoal {
    /// room: that one fish takes up in the buffer.
    pub fn new(gpu: &Gpu, shoal: &things::Shoal, room: usize) -> Self {
        let code = gpu.device.create_shader_module(ShaderModuleDescriptor { label: Some("shoal"), source: ShaderSource::Wgsl(include_str!("shoal.wgsl").into()) });
        let layout = gpu.compute_layout(&[UNIFORM, OPEN_LIST]);
        let fish = gpu.buffer(u64::from(shoal.count) * room as u64, BufferUsages::VERTEX | BufferUsages::STORAGE);
        let moment = gpu.buffer(size_of::<Moment>() as u64, BufferUsages::UNIFORM);
        Shoal {
            swim: gpu.compute(&[&layout], &code, "swim", &[]),
            group: gpu.bind(&layout, &[&moment, &fish].map(Buffer::as_entire_binding)),
            fish,
            moment,
            time: Cell::new(0.0),
        }
    }

    /// Lets them swim on until this time.
    pub fn swim(&self, gpu: &Gpu, to: &mut CommandEncoder, shoal: &things::Shoal, time: f64) {
        let mut moment = Moment { size: shoal.size as f32, floor: shoal.floor as f32, ..Zeroable::zeroed() };
        for (i, rate) in shoal.rates.iter().enumerate() {
            moment.rates[i] = *rate as f32;
            moment.phases[i] = (time * rate % std::f64::consts::TAU) as f32;
        }
        for (to, threat) in moment.threats.iter_mut().zip(&shoal.threats) {
            *to = *threat;
        }
        moment.span = (time - self.time.replace(time)).clamp(0.0, 0.1) as f32;
        gpu.queue.write_buffer(&self.moment, 0, bytes_of(&moment));
        let mut pass = to.begin_compute_pass(&Default::default());
        pass.set_pipeline(&self.swim);
        pass.set_bind_group(0, &self.group, &[]);
        pass.dispatch_workgroups(shoal.count.div_ceil(64), 1, 1);
    }
}

//! Shows a land from above while it is being made (`terrain.rs`).

use crate::gpu::*;
use wgpu::*;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    size: [f32; 2],
    middle: [f32; 2],
    scale: f32,
    cell: f32,
    share: f32,
    light: f32,
    floor: [f32; 4],
}

pub struct Map {
    layout: BindGroupLayout,
    pipeline: RenderPipeline,
    params: Buffer,
    /// What lies in the middle and how wide the picture is, in meters, as was shown last.
    seen: Option<([f32; 2], f32)>,
    last: Option<Sight>,
}

/// What there is to see: a land that goes round, how large its cells are, and where one will stand, if that is known.
#[derive(Clone)]
pub struct Sight {
    pub land: Texture,
    pub cell: f32,
    pub to: Option<[f32; 2]>,
    pub share: f32,
    /// How high the flat ground between the dunes lies, if it shows.
    pub floor: Option<f32>,
}

impl Map {
    pub fn new(gpu: &Gpu, format: TextureFormat) -> Self {
        let entry = |binding, ty| BindGroupLayoutEntry { binding, visibility: ShaderStages::FRAGMENT, ty, count: None };
        let layout = gpu.device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("map"),
            entries: &[
                entry(
                    0,
                    BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
                entry(
                    1,
                    BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: false },
                        view_dimension: TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
            ],
        });
        let module = gpu.module("map", include_str!("shaders/map.wgsl"));
        let pipeline = gpu.pipeline(&Look {
            label: "map",
            module: &module,
            vertex: "vs",
            fragment: "fs",
            layouts: &[&layout],
            buffers: &[],
            strip: false,
            inside: false,
            target: format,
            blend: None,
            depth: None,
            samples: 1,
        });
        let params = gpu.buffer("map", BufferUsages::UNIFORM, std::mem::size_of::<Params>());
        Self { layout, pipeline, params, seen: None, last: None }
    }

    /// What comes next is another land.
    pub fn forget(&mut self) {
        (self.seen, self.last) = (None, None);
    }

    /// `size`: of the picture, in pixels; `light`: 1, or less while it fades. If there is nothing new, what was there last is
    /// shown again.
    pub fn draw(&mut self, gpu: &Gpu, target: &TextureView, size: [u32; 2], dt: f32, light: f32, now: Option<Sight>) {
        let side = |s: &Sight| s.land.width() as f32 * s.cell;
        if now.is_some() && now.as_ref().map(side) != self.last.as_ref().map(side) {
            self.seen = None;
        }
        self.last = now.or(self.last.take());
        let Some(s) = &self.last else { return };
        let side = side(s);
        let size = size.map(|n| n as f32);
        // all of it, or as much as fits, and then down to where one will stand
        let all = side * size[0] / size[0].max(size[1]);
        let (middle, wide) = match s.to {
            Some(to) => (to, 0.16 * all),
            None => ([side / 2.; 2], all),
        };
        let (at, was) = self.seen.unwrap_or((middle, wide));
        let follow = 1. - (-dt * 0.8).exp();
        let near = |a: f32, b: f32| {
            let d = b - a;
            a + (d - (d / side).round() * side) * follow
        };
        let now = ([near(at[0], middle[0]), near(at[1], middle[1])], was * (wide / was).powf(follow));
        self.seen = Some(now);
        let params = Params {
            size,
            middle: now.0.map(|v| v / s.cell),
            scale: now.1 / s.cell / size[0],
            cell: s.cell,
            share: s.share,
            light,
            floor: [s.floor.unwrap_or(f32::MIN); 4],
        };
        gpu.queue.write_buffer(&self.params, 0, bytemuck::bytes_of(&params));
        let view = s.land.create_view(&Default::default());
        let group = gpu.bind("map", &self.layout, &[self.params.as_entire_binding(), seen(&view)]);
        let mut encoder = gpu.encoder("map");
        {
            let mut pass = gpu.draw(&mut encoder, "map", target, None, None);
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.submit(encoder);
    }
}

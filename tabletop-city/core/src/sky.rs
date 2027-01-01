//! The clouds: traced once for each light, a strip at a time, and kept as a picture of the whole sky.

use bytemuck::{Pod, Zeroable};
use wgpu::*;

use crate::bindings::Bindings;
use crate::code::*;
use crate::gpu::*;
use crate::light::Light;
use crate::shrink::Shrink;

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Pod, Zeroable)]
struct Weather {
    sun: [f32; 3],
    cover: f32,
    offset: [f32; 2],
    _pad: [f32; 2],
}

pub struct Sky {
    size: [u32; 2],
    strips: u32,
    /// the clouds that were finished last
    clouds: TextureView,
    /// those before them until the light has changed, or those that are being traced
    other: Option<TextureView>,
    /// number of the strip that comes next, while clouds are being traced
    next: Option<u32>,
    /// what the last clouds were traced for
    traced: Option<Weather>,
    weather: Buffer,
    group: BindGroup,
    pipeline: RenderPipeline,
    /// a small picture of the sky for surfaces to mirror
    pub mirrored: TextureView,
    surface: TextureView,
    shrink: Shrink,
    steps: Vec<(BindGroup, [u32; 3])>,
}

const PICTURE: TextureUsages = TextureUsages::RENDER_ATTACHMENT.union(TextureUsages::TEXTURE_BINDING);
fn picture(gpu: &Gpu, size: [u32; 2]) -> TextureView {
    gpu.texture("clouds", [size[0], size[1], 1], COLOUR, PICTURE).create_view(&Default::default())
}

impl Sky {
    /// `size` is the size of the picture in pixels; it is traced in as many strips, one at a time.
    pub fn new(gpu: &Gpu, noise: &TextureView, size: [u32; 2], strips: u32) -> Self {
        let weather = gpu.buffer("weather", BufferUsages::UNIFORM, size_of::<Weather>() as u64);
        let kinds = [Kind::Uniform, Kind::Volume, Kind::Sampler];
        let layout = gpu.layout("clouds", ShaderStages::FRAGMENT, &kinds);
        let tiled = gpu.sampler("tiled", [true; 2], false, 1);
        let resources =
            [weather.as_entire_binding(), BindingResource::TextureView(noise), BindingResource::Sampler(&tiled)];
        let group = gpu.bind("clouds", &layout, &resources);
        let module = gpu.module("clouds", &[RISE, FLAT, include_str!("shaders/clouds.wgsl")]);
        let pipeline = gpu.pipeline(&Look {
            label: "clouds",
            module: &module,
            vertex: "vs",
            fragment: Some("fs"),
            layouts: &[&layout],
            buffers: &[],
            targets: &[COLOUR],
            depth: None,
            closed: false,
            mixes: false,
            samples: 1,
        });

        let usage = PICTURE | TextureUsages::STORAGE_BINDING;
        let descriptor = plain("mirrored sky", [512, 256, 1], COLOUR, usage);
        let mirrored = gpu.device.create_texture(&TextureDescriptor { mip_level_count: levels(512), ..descriptor });
        let shrink = Shrink::new(gpu, COLOUR, "rgba16float");
        Self {
            size,
            strips: strips.max(1),
            // a clear sky until the first clouds are there
            clouds: picture(gpu, [1; 2]),
            other: None,
            next: None,
            traced: None,
            weather,
            group,
            pipeline,
            surface: mirrored.create_view(&TextureViewDescriptor { mip_level_count: Some(1), ..Default::default() }),
            steps: shrink.prepare(gpu, &mirrored),
            mirrored: mirrored.create_view(&Default::default()),
            shrink,
        }
    }
    /// The old clouds and the new ones.
    pub fn clouds(&self) -> [&TextureView; 2] {
        [self.other.as_ref().unwrap_or(&self.clouds), &self.clouds]
    }
    /// To be called when the old clouds are not needed any more. They were large, and must be bound no longer.
    pub fn forget(&mut self) {
        if let Some(old) = self.other.take() {
            old.texture().destroy();
        }
    }
    /// Begins to trace the clouds for a light.
    pub fn begin(&mut self, gpu: &Gpu, light: &Light) {
        let weather = Weather {
            sun: light.sun.map(|v| v as f32),
            cover: light.cover as f32,
            offset: light.offset.map(|v| v as f32),
            _pad: [0.0; 2],
        };
        // in the evening only the colours change for a while: then the clouds are there already
        if self.next.is_none() && self.traced == Some(weather) {
            return;
        }
        gpu.write(&self.weather, &[weather]);
        self.traced = Some(weather);
        self.next = Some(0);
    }
    /// Traces the next strip. Returns how much of the sky is there, from 0 to 1. At 1 the new clouds take their place.
    pub fn advance(&mut self, gpu: &Gpu, encoder: &mut CommandEncoder) -> f64 {
        let Some(i) = self.next else { return 1.0 };
        let [w, h] = self.size;
        let edge = |i: u32| (u64::from(i) * u64::from(w) / u64::from(self.strips)) as u32;
        let (from, to) = (edge(i), edge(i + 1));
        let unfinished = self.other.get_or_insert_with(|| picture(gpu, self.size));
        let mut colour = paint(unfinished, None);
        colour.ops.load = if i > 0 { LoadOp::Load } else { colour.ops.load };
        let mut pass = gpu.draw(encoder, "clouds", &[Some(colour)], None);
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.group, &[]);
        pass.set_scissor_rect(from, 0, to - from, h);
        pass.draw(0..3, 0..1);
        drop(pass);
        self.next = (i + 1 < self.strips).then_some(i + 1);
        if self.next.is_none() {
            std::mem::swap(&mut self.clouds, unfinished);
        }
        f64::from(i + 1) / f64::from(self.strips)
    }
    /// Paints the small picture for surfaces to mirror. `groups` are what the shader of the sky needs.
    pub fn mirror(&self, gpu: &Gpu, encoder: &mut CommandEncoder, pipeline: &RenderPipeline, groups: [&BindGroup; 2]) {
        let mut pass = gpu.draw(encoder, "mirrored sky", &[Some(paint(&self.surface, None))], None);
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, groups[0], &[]);
        pass.set_bind_group(1, groups[1], &[]);
        pass.draw(0..3, 0..1);
        drop(pass);
        self.shrink.run(gpu, encoder, &self.steps);
    }
}

/// The sky behind everything, and the small picture of it that surfaces mirror.
pub struct Dome {
    pub wide: RenderPipeline,
    pub mirrored: RenderPipeline,
}
impl Dome {
    pub fn new(gpu: &Gpu, bindings: &Bindings, samples: u32) -> Self {
        let parts = [FRAME, FLAT, include_str!("shaders/sky.wgsl"), include_str!("shaders/dome.wgsl")];
        let module = gpu.module("sky", &parts);
        let wide = Look {
            label: "sky",
            module: &module,
            vertex: "vs_ray",
            fragment: Some("fs"),
            layouts: &[&bindings.frame_layout, &bindings.around_layout],
            buffers: &[],
            targets: &[COLOUR],
            depth: Some(Hides::Never),
            closed: false,
            mixes: false,
            samples,
        };
        let mirrored = Look {
            label: "mirrored sky",
            vertex: "vs",
            fragment: Some("fs_mirrored"),
            layouts: &[&bindings.frame_layout, &bindings.clouds_layout],
            depth: None,
            samples: 1,
            ..wide
        };
        Self { wide: gpu.pipeline(&wide), mirrored: gpu.pipeline(&mirrored) }
    }
}

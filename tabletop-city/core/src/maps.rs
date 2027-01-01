//! The material maps and the block of noise, painted by the graphics card when the scene starts.

use tabletop_gen::mat::layer;
use wgpu::*;

use crate::gpu::*;
use crate::shrink::Shrink;

/// Side of the block of noise.
const NOISE: u32 = 64;

pub struct Maps {
    /// colour, and how much of a building's own tint shows
    pub colour: TextureView,
    /// roughness, reflectivity, glass, height
    pub finish: TextureView,
    /// slope, height, openness
    pub relief: TextureView,
    pub noise: TextureView,
}
impl Maps {
    /// `side` is the number of pixels along each tile.
    pub fn paint(gpu: &Gpu, side: u32) -> Self {
        let mut encoder = gpu.encoder("maps");
        let layers = layer::ALL.len() as u32;
        let format = TextureFormat::Rgba8Unorm;
        let stack = |label| {
            let usage =
                TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING | TextureUsages::STORAGE_BINDING;
            let descriptor = plain(label, [side, side, layers], format, usage);
            gpu.device.create_texture(&TextureDescriptor { mip_level_count: levels(side), ..descriptor })
        };
        let one = |texture: &Texture, layer| {
            texture.create_view(&TextureViewDescriptor {
                dimension: Some(TextureViewDimension::D2),
                base_array_layer: layer,
                array_layer_count: Some(1),
                mip_level_count: Some(1),
                ..Default::default()
            })
        };
        let (colour, finish, relief) = (stack("colour"), stack("finish"), stack("relief"));

        let module = gpu.module("facade", &[include_str!("shaders/facade.wgsl")]);
        let look = Look {
            label: "facade",
            module: &module,
            vertex: "vs",
            fragment: Some("fs"),
            layouts: &[],
            buffers: &[],
            targets: &[format, format],
            depth: None,
            closed: false,
            mixes: false,
            samples: 1,
        };
        let facade = gpu.pipeline(&look);
        for i in 0..layers {
            let (a, b) = (one(&colour, i), one(&finish, i));
            let mut pass = gpu.draw(&mut encoder, "maps", &[Some(paint(&a, None)), Some(paint(&b, None))], None);
            pass.set_pipeline(&facade);
            pass.draw(0..3, i..i + 1);
        }

        // the relief follows from the heights
        let kinds = [Kind::Layers, Kind::Sampler];
        let layout = gpu.layout("relief", ShaderStages::FRAGMENT, &kinds);
        let tiled = gpu.sampler("tiled", [true; 2], false, 1);
        let whole = finish.create_view(&TextureViewDescriptor { mip_level_count: Some(1), ..Default::default() });
        let resources = [BindingResource::TextureView(&whole), BindingResource::Sampler(&tiled)];
        let group = gpu.bind("relief", &layout, &resources);
        let module = gpu.module("relief", &[include_str!("shaders/relief.wgsl")]);
        let pipeline =
            gpu.pipeline(&Look { label: "relief", module: &module, layouts: &[&layout], targets: &[format], ..look });
        for i in 0..layers {
            let a = one(&relief, i);
            let mut pass = gpu.draw(&mut encoder, "maps", &[Some(paint(&a, None))], None);
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, i..i + 1);
        }

        let shrink = Shrink::new(gpu, format, "rgba8unorm");
        for texture in [&colour, &finish, &relief] {
            shrink.run(gpu, &mut encoder, &shrink.prepare(gpu, texture));
        }
        let noise = noise(gpu, &mut encoder);
        gpu.submit(encoder);
        let view = |t: Texture| t.create_view(&Default::default());
        Self { colour: view(colour), finish: view(finish), relief: view(relief), noise }
    }
}

fn noise(gpu: &Gpu, encoder: &mut CommandEncoder) -> TextureView {
    let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::STORAGE_BINDING;
    let descriptor = plain("noise", [NOISE; 3], COLOUR, usage);
    let texture = gpu.device.create_texture(&TextureDescriptor { dimension: TextureDimension::D3, ..descriptor });
    let view = texture.create_view(&Default::default());
    let layout = gpu.layout("noise", ShaderStages::COMPUTE, &[Kind::CanvasVolume(COLOUR)]);
    let group = gpu.bind("noise", &layout, &[BindingResource::TextureView(&view)]);
    let module = gpu.module("noise", &[include_str!("shaders/noise.wgsl")]);
    let pipeline = gpu.compute("noise", &module, &[&layout]);
    let mut pass = gpu.work(encoder, "noise");
    pass.set_pipeline(&pipeline);
    pass.set_bind_group(0, &group, &[]);
    pass.dispatch_workgroups(NOISE / 4, NOISE / 4, NOISE / 4);
    view
}

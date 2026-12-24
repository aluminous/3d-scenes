//! The textures that everything is painted with. All of them are made here, while loading.

use crate::camera::Frame;
use crate::geometry::{sprites, Mesh, Sprite};
use crate::gpu::*;
use crate::land::HN;
use crate::leaves;
use crate::programs::{portraits, Layouts};
use crate::shaders;
use crate::textures::*;
use crate::world::World;
use wgpu::*;

pub struct Atlas {
    /// All that every pass reads. Each has its own `Frame`: the offset picks it.
    pub frame: BindGroup,
    /// The pictures of the far trees, how wide they are and where they lie.
    pub trees: BindGroup,
    pub billows: TextureView,
    pub repeat: Sampler,
    /// Flowers grow by these.
    pub noise: Lookup,
    pub mask: Lookup,
    /// And here spray flies up.
    pub shore: Shore,
}

/// Bytes from one frame to the next in the buffer of all frames.
pub const FRAME_SLOT: u64 = (size_of::<Frame>() as u64).next_multiple_of(SLOT);

/// The pictures of the far trees: pixels along a side, how many side by side, the empty edge round each.
const SIDE: u32 = 256;
const ACROSS: u32 = 6;
const EDGE: u32 = 3;
/// Smaller versions of them.
const SMALLER: u32 = 6;

struct Samplers([Sampler; 5]);

impl Samplers {
    /// `slant`: how many samples a texture gets at most where it is seen at a slant.
    fn new(gpu: &Gpu, slant: u16) -> Self {
        let smooth = SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: MipmapFilterMode::Linear,
            ..Default::default()
        };
        let repeat = SamplerDescriptor {
            address_mode_u: AddressMode::Repeat,
            address_mode_v: AddressMode::Repeat,
            address_mode_w: AddressMode::Repeat,
            ..smooth
        };
        let make = |d: SamplerDescriptor| gpu.device.create_sampler(&d);
        Self([
            // noise, leaves, whatever else repeats, far trees, whatever ends at its edge
            make(SamplerDescriptor { anisotropy_clamp: slant, ..repeat.clone() }),
            make(SamplerDescriptor { lod_max_clamp: 6., ..repeat.clone() }),
            make(repeat),
            make(SamplerDescriptor { lod_max_clamp: SMALLER as f32 - 1., ..smooth.clone() }),
            make(smooth),
        ])
    }
}

impl Atlas {
    /// `stirred`: see [`Stir`](crate::stir::Stir). `fine`: see [`Effort`](crate::Effort).
    pub fn new(
        gpu: &Gpu,
        layouts: &Layouts,
        frames: &Buffer,
        world: &World,
        stirred: &TextureView,
        fine: bool,
    ) -> Self {
        let samplers = Samplers::new(gpu, if fine { 4 } else { 2 });
        let square = |n: usize| [n as u32, n as u32, 1];
        let with_mips = |label, data: &[u8], size: usize, format: TextureFormat| {
            let levels = mips(data, size, data.len() / (size * size));
            gpu.image(label, square(size), format, &levels.iter().map(|l| &l[..]).collect::<Vec<_>>())
        };
        let noise = noise_tile();
        let mask = mask(&world.land, &world.paths, &world.places);
        let shore = shore(&world.places);
        let (billows, n) = billows();
        let heights = bytemuck::cast_slice(&world.land.heights);
        let views = [
            with_mips("noise", &noise.data, noise.size, COLOR),
            gpu.image("heights", square(HN + 1), TextureFormat::R32Float, &[heights]),
            gpu.image("mask", square(mask.size), COLOR, &[&mask.data]),
            gpu.image("shore", [shore.width, shore.height, 1], TextureFormat::R8Unorm, &[&shore.data]),
            with_mips("leaves", &leaves::leaves(), leaves::SIZE, TextureFormat::Rg8Unorm),
            marble(gpu),
        ];
        let slopes = normals(&world.land);
        let slopes: Vec<&[u8]> = slopes.iter().map(|l| bytemuck::cast_slice(l)).collect();
        let normals = gpu.image("normals", square(HN + 1), TextureFormat::Rg16Float, &slopes);
        let mut all = vec![(0, slot(frames, size_of::<Frame>() as u64))];
        all.extend((1..).zip(samplers.0.iter().map(BindingResource::Sampler)));
        all.extend((6..).zip(views.iter().chain([&normals, stirred]).map(BindingResource::TextureView)));
        let frame = gpu.bind("frame", &layouts.frame, &all);
        let models = sprites();
        let [trees, tones] = photograph(gpu, layouts, &frame, &models);
        let place = |(i, m): (usize, &Sprite)| {
            let (x, y) = (i as u32 % ACROSS, i as u32 / ACROSS);
            [m.width as f32, x as f32 / ACROSS as f32, y as f32 / 2., 0.]
        };
        let boxes: Vec<_> = models.iter().enumerate().map(place).collect();
        let boxes = gpu.filled("boxes", BufferUsages::UNIFORM, &boxes);
        let [trees, tones] = [&trees, &tones].map(BindingResource::TextureView);
        let [_, _, repeat, ..] = &samplers.0;
        Self {
            frame,
            trees: gpu.bind("trees", &layouts.trees, &[(0, boxes.as_entire_binding()), (1, trees), (2, tones)]),
            billows: gpu.image("billows", [n; 3], TextureFormat::Rg16Float, &[bytemuck::cast_slice(&billows)]),
            repeat: repeat.clone(),
            noise,
            shore,
            mask,
        }
    }
}

/// Four noises in a cube, for the inside of the stone.
fn marble(gpu: &Gpu) -> TextureView {
    const N: u32 = 96;
    let usage = TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING;
    let texture = gpu.texture("marble", [N; 3], COLOR, usage, N.ilog2() + 1, 1);
    let full = texture.create_view(&TextureViewDescriptor { mip_level_count: Some(1), ..Default::default() });
    let layout = gpu.layout("marble", ShaderStages::COMPUTE, &[(0, Kind::Canvas3)]);
    let bound = gpu.bind("marble", &layout, &[(0, BindingResource::TextureView(&full))]);
    let mut encoder = gpu.encoder("marble");
    {
        let mut pass = gpu.work(&mut encoder, "marble");
        pass.set_pipeline(&gpu.compute("marble", shaders::MARBLE, &[&layout], &[]));
        pass.set_bind_group(0, &bound, &[]);
        pass.dispatch_workgroups(N / 4, N / 4, N / 4);
    }
    gpu.submit(encoder);
    gpu.shrink(&texture);
    texture.create_view(&Default::default())
}

/// Takes pictures of the models of far trees: their normals in one texture, tone and height in the other.
fn photograph(gpu: &Gpu, layouts: &Layouts, frame: &BindGroup, models: &[Sprite]) -> [TextureView; 2] {
    let size = [SIDE * ACROSS, SIDE * (models.len() as u32).div_ceil(ACROSS), 1];
    let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING | TextureUsages::STORAGE_BINDING;
    let plates = ["trees", "tones"].map(|l| gpu.texture(l, size, COLOR, usage, SMALLER, 1));
    let depth = gpu.texture("depth of trees", size, DEPTH, TextureUsages::RENDER_ATTACHMENT, 1, 1);
    // left and bottom of what is photographed, half its width, its height
    let bounds: Vec<[f32; 64]> = models
        .iter()
        .map(|m| {
            let mut slot = [0.; 64];
            slot[..4].copy_from_slice(&[0., -0.05, (m.width / 2.) as f32, (m.height + 0.05) as f32]);
            slot
        })
        .collect();
    let bounds = gpu.filled("bounds", BufferUsages::UNIFORM, &bounds);
    let layout = gpu.layout("bounds", ShaderStages::VERTEX_FRAGMENT, &[(0, Kind::Slot(16))]);
    let bound = gpu.bind("bounds", &layout, &[(0, slot(&bounds, 16))]);
    let [wood, leaf] = portraits(gpu, &[&layouts.frame, &layout]);
    let upload = |m: &Mesh| {
        let corners = gpu.filled("model", BufferUsages::VERTEX, &m.data);
        (corners, gpu.filled("model", BufferUsages::INDEX, &m.index), m.index.len() as u32)
    };
    let shapes: Vec<_> = models
        .iter()
        .flat_map(|m| [m.wood.as_ref().map(|w| (&wood, upload(w))), Some((&leaf, upload(&m.leaf)))])
        .collect();
    let full = plates
        .each_ref()
        .map(|p| p.create_view(&TextureViewDescriptor { mip_level_count: Some(1), ..Default::default() }));
    let depth = depth.create_view(&Default::default());
    let mut encoder = gpu.encoder("photograph");
    {
        let colors = full.each_ref().map(|v| Some(paint(v, None)));
        let mut pass = gpu.draw(&mut encoder, "photograph", &colors, Some(depths(&depth, StoreOp::Discard)));
        for (i, (pipeline, (corners, index, count))) in
            shapes.iter().enumerate().filter_map(|(i, s)| Some((i, s.as_ref()?)))
        {
            let k = i as u32 / 2;
            let side = (SIDE - 2 * EDGE) as f32;
            let at = |n: u32| (n * SIDE + EDGE) as f32;
            pass.set_viewport(at(k % ACROSS), at(k / ACROSS), side, side, 0., 1.);
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, frame, &[0]);
            pass.set_bind_group(1, &bound, &[k * SLOT as u32]);
            pass.set_vertex_buffer(0, corners.slice(..));
            pass.set_index_buffer(index.slice(..), IndexFormat::Uint32);
            pass.draw_indexed(0..*count, 0, 0..1);
        }
    }
    gpu.submit(encoder);
    plates.map(|p| {
        gpu.shrink(&p);
        p.create_view(&Default::default())
    })
}

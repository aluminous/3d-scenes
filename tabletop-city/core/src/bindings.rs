//! What the shaders look things up in. The first group tells of the frame and the camera, the second one has the
//! pictures around: clouds, shadows, plan and materials.

use bytemuck::bytes_of;
use wgpu::*;

use crate::frame::Frame;
use crate::gpu::*;
use crate::maps::Maps;
use crate::math::Mat;
use crate::plan::Plan;
use crate::shade::Shades;
use crate::sky::Sky;
use crate::stage::Stage;

/// One camera's matrix lies in each slot: for the picture, both shadow maps, and the sky.
pub const EYES: usize = 4;

/// Where the pictures of the second group come from.
#[derive(Clone, Copy)]
pub struct Around<'a> {
    pub maps: &'a Maps,
    pub sky: &'a Sky,
    pub shades: &'a Shades,
    pub plan: &'a Plan,
}

pub struct Bindings {
    frame: Buffer,
    cameras: Buffer,
    pub frame_layout: BindGroupLayout,
    /// one for each camera
    pub eyes: Vec<BindGroup>,
    pub around_layout: BindGroupLayout,
    pub around: BindGroup,
    /// of the pictures around, what the sky alone needs
    pub clouds_layout: BindGroupLayout,
    pub clouds: BindGroup,
    samplers: [Sampler; 5],
}

impl Bindings {
    pub fn new(gpu: &Gpu, stage: &Stage, around: Around, slant: u16) -> Self {
        let kinds = [Kind::Uniform, Kind::Uniform, Kind::List];
        let frame_layout = gpu.layout("frame", ShaderStages::VERTEX_FRAGMENT, &kinds);
        let frame = gpu.buffer("frame", BufferUsages::UNIFORM, size_of::<Frame>() as u64);
        let cameras = gpu.buffer("cameras", BufferUsages::UNIFORM, SLOT * EYES as u64);
        // in the order of the shaders: sky, around, surface
        let kinds = [
            Kind::Sampler,
            Kind::Texture,
            Kind::Texture,
            Kind::Sampler,
            Kind::Sampler,
            Kind::Compare,
            Kind::Volume,
            Kind::Depth,
            Kind::Depth,
            Kind::Texture,
            Kind::Texture,
            Kind::Texture,
            Kind::Sampler,
            Kind::Layers,
            Kind::Layers,
            Kind::Layers,
            Kind::Texture,
        ];
        let around_layout = gpu.layout("around", ShaderStages::FRAGMENT, &kinds);
        let clouds_layout = gpu.layout("clouds", ShaderStages::FRAGMENT, &kinds[..3]);
        let samplers = [
            gpu.sampler("sky", [true, false], true, 1),
            gpu.sampler("tiled", [true; 2], false, 1),
            gpu.sampler("smooth", [false; 2], false, 1),
            gpu.device.create_sampler(&SamplerDescriptor {
                label: Some("shade"),
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                compare: Some(CompareFunction::LessEqual),
                ..Default::default()
            }),
            gpu.sampler("maps", [true; 2], true, slant),
        ];
        Self {
            eyes: eyes(gpu, &frame_layout, &frame, &cameras, stage),
            around: pictures(gpu, &around_layout, &samplers, around),
            clouds: clouds(gpu, &clouds_layout, &samplers[0], around.sky),
            frame,
            cameras,
            frame_layout,
            around_layout,
            clouds_layout,
            samplers,
        }
    }
    /// To be called when there is another stage: the trees stand elsewhere.
    pub fn settle(&mut self, gpu: &Gpu, stage: &Stage) {
        self.eyes = eyes(gpu, &self.frame_layout, &self.frame, &self.cameras, stage);
    }
    /// To be called when any of the pictures is another one.
    pub fn look_round(&mut self, gpu: &Gpu, around: Around) {
        self.around = pictures(gpu, &self.around_layout, &self.samplers, around);
        self.clouds = clouds(gpu, &self.clouds_layout, &self.samplers[0], around.sky);
    }
    /// Tells the shaders about this frame and its cameras.
    pub fn tell(&self, gpu: &Gpu, frame: &Frame, cameras: &[Mat; EYES]) {
        gpu.write(&self.frame, std::slice::from_ref(frame));
        let mut slots = [0u8; SLOT as usize * EYES];
        for (slot, m) in slots.chunks_exact_mut(SLOT as usize).zip(cameras) {
            slot[..64].copy_from_slice(bytes_of(&m.single()));
        }
        gpu.write(&self.cameras, &slots);
    }
}

fn eyes(gpu: &Gpu, layout: &BindGroupLayout, frame: &Buffer, cameras: &Buffer, stage: &Stage) -> Vec<BindGroup> {
    let group = |i: usize| {
        let camera = part(cameras, i as u64 * SLOT, 64);
        gpu.bind("frame", layout, &[frame.as_entire_binding(), camera, stage.forest.places.as_entire_binding()])
    };
    (0..EYES).map(group).collect()
}
fn clouds(gpu: &Gpu, layout: &BindGroupLayout, sampler: &Sampler, sky: &Sky) -> BindGroup {
    let [old, new] = sky.clouds().map(BindingResource::TextureView);
    gpu.bind("clouds", layout, &[BindingResource::Sampler(sampler), old, new])
}
fn pictures(gpu: &Gpu, layout: &BindGroupLayout, samplers: &[Sampler; 5], around: Around) -> BindGroup {
    let Around { maps, sky, shades, plan } = around;
    let [s_sky, s_tiled, s_smooth, s_shade, s_maps] = samplers.each_ref().map(BindingResource::Sampler);
    let view = BindingResource::TextureView;
    let [old, new] = sky.clouds().map(view);
    let resources = [
        s_sky,
        old,
        new,
        s_tiled,
        s_smooth,
        s_shade,
        view(&maps.noise),
        view(&shades.views[0]),
        view(&shades.views[1]),
        view(&sky.mirrored),
        view(&plan.heights),
        view(&plan.shore),
        s_maps,
        view(&maps.colour),
        view(&maps.finish),
        view(&maps.relief),
        view(&plan.lamps),
    ];
    gpu.bind("around", layout, &resources)
}

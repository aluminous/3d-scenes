//! What happens to the picture after it has been drawn: occlusion, mirroring water, blur, bloom, colour.

use bytemuck::{Pod, Zeroable};
use wgpu::*;

use crate::gpu::*;

/// Things for `shaders/lens/head.wgsl`; the order is that of the shader.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct Focus {
    pub to_world: [[f32; 4]; 4],
    pub spread: [f32; 2],
    pub near: f32,
    pub far: f32,
    pub sky: f32,
    pub reach: f32,
    pub focus: f32,
    pub band: f32,
    pub blur: f32,
    pub max_blur: f32,
    pub step: f32,
    pub threshold: f32,
    pub bloom: f32,
    pub exposure: f32,
    pub saturation: f32,
    pub time: f32,
    pub map: u32,
    pub _pad: [u32; 3],
}

/// The passes in the order in which they run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Distance,
    Occlusion,
    Soften,
    Resolve,
    Half,
    Blur,
    Smooth,
    Bloom,
    Sideways,
    Up,
    Smaller,
    SidewaysFar,
    UpFar,
    Finish,
}
use Step::*;
const STEPS: [Step; 14] = [
    Distance, Occlusion, Soften, Resolve, Half, Blur, Smooth, Bloom, Sideways, Up, Smaller, SidewaysFar, UpFar, Finish,
];

impl Step {
    fn label(self) -> &'static str {
        match self {
            Distance => "distance",
            Occlusion => "occlusion",
            Soften => "soften",
            Resolve => "resolve",
            Half => "half",
            Blur => "blur",
            Smooth => "smooth",
            Bloom | Sideways | Up | Smaller | SidewaysFar | UpFar => "bloom",
            Finish => "finish",
        }
    }
    fn entry(self) -> &'static str {
        match self {
            Sideways | SidewaysFar => "fs_sideways",
            Up | UpFar => "fs_up",
            _ => "fs",
        }
    }
    fn source(self) -> &'static str {
        match self {
            Distance => include_str!("shaders/lens/distance.wgsl"),
            Occlusion => include_str!("shaders/lens/occlusion.wgsl"),
            Soften => include_str!("shaders/lens/soften.wgsl"),
            Resolve => {
                concat!(include_str!("shaders/lens/resolve.wgsl"), include_str!("shaders/waves.wgsl"))
            }
            Half | Smaller => include_str!("shaders/lens/half.wgsl"),
            Blur => include_str!("shaders/lens/blur.wgsl"),
            Smooth => include_str!("shaders/lens/smooth.wgsl"),
            Bloom | Sideways | Up | SidewaysFar | UpFar => include_str!("shaders/lens/bloom.wgsl"),
            Finish => include_str!("shaders/lens/finish.wgsl"),
        }
    }
    /// What it reads after the settings and the sampler.
    fn reads(self, samples: u32) -> &'static [Kind] {
        match self {
            Distance if samples > 1 => &[Kind::DepthSamples],
            Distance => &[Kind::Depth],
            Occlusion => &[Kind::Pixels],
            Resolve => &[Kind::Texture, Kind::Pixels, Kind::Texture, Kind::Volume, Kind::Sampler],
            Finish => &[Kind::Texture; 4],
            _ => &[Kind::Texture],
        }
    }
}

/// The pictures in between. Their sizes are parts of that of the whole.
struct Pictures {
    distances: TextureView,
    occlusion: [TextureView; 2],
    resolved: TextureView,
    half: TextureView,
    blurred: [TextureView; 2],
    bloom: [TextureView; 2],
    far: [TextureView; 2],
}

/// What the city is drawn on.
pub struct Canvas {
    pub size: [u32; 2],
    /// with several samples to the pixel, and what they come to
    pub samples: Option<TextureView>,
    pub colour: TextureView,
    pub depth: TextureView,
    pictures: Pictures,
    groups: Vec<BindGroup>,
}

impl Drop for Canvas {
    /// A browser would keep the pictures until it cleans up, and make new ones for every step of a changing window.
    fn drop(&mut self) {
        let p = &self.pictures;
        let single = [&self.colour, &self.depth, &p.distances, &p.resolved, &p.half];
        let pairs = [&p.occlusion, &p.blurred, &p.bloom, &p.far];
        for view in self.samples.iter().chain(single).chain(pairs.into_iter().flatten()) {
            view.texture().destroy();
        }
    }
}

pub struct Lens {
    samples: u32,
    settings: Buffer,
    pipelines: Vec<(BindGroupLayout, RenderPipeline)>,
    smooth: Sampler,
    tiled: Sampler,
}

impl Lens {
    /// `format` is that of the finished picture.
    pub fn new(gpu: &Gpu, format: TextureFormat, samples: u32) -> Self {
        let head = include_str!("shaders/lens/head.wgsl");
        let pipeline = |step: Step| {
            let kinds = [&[Kind::Uniform, Kind::Sampler][..], step.reads(samples)].concat();
            let layout = gpu.layout(step.label(), ShaderStages::FRAGMENT, &kinds);
            let depth = if samples > 1 { "texture_depth_multisampled_2d" } else { "texture_depth_2d" };
            let source = step.source().replace("DEPTH", depth);
            let target = match step {
                Distance => TextureFormat::R32Float,
                Occlusion | Soften => TextureFormat::Rg16Float,
                Finish => format,
                _ => COLOUR,
            };
            let pipeline = gpu.pipeline(&Look {
                label: step.label(),
                module: &gpu.module(step.label(), &[head, &source]),
                vertex: if step == Finish { "vs_upright" } else { "vs" },
                fragment: Some(step.entry()),
                layouts: &[&layout],
                buffers: &[],
                targets: &[target],
                depth: None,
                closed: false,
                samples: 1,
            });
            (layout, pipeline)
        };
        Self {
            samples,
            settings: gpu.buffer("lens", BufferUsages::UNIFORM, size_of::<Focus>() as u64),
            pipelines: STEPS.into_iter().map(pipeline).collect(),
            smooth: gpu.sampler("smooth", [false; 2], false, 1),
            tiled: gpu.sampler("tiled", [true; 2], false, 1),
        }
    }

    /// Prepares pictures of this size.
    pub fn canvas(&self, gpu: &Gpu, size: [u32; 2], noise: &TextureView) -> Canvas {
        let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
        let picture = |label, part: u32, format, samples, usage| {
            let [w, h] = size.map(|s| s.div_ceil(part).max(1));
            let descriptor = plain(label, [w, h, 1], format, usage);
            let texture = gpu.device.create_texture(&TextureDescriptor { sample_count: samples, ..descriptor });
            texture.create_view(&Default::default())
        };
        let one = |label, part, format| picture(label, part, format, 1, usage);
        let two = |label, part, format| [one(label, part, format), one(label, part, format)];
        let several = self.samples > 1;
        // the samples never leave the tiles of a phone's graphics chip: there they need no memory
        let mut passing = TextureUsages::RENDER_ATTACHMENT;
        passing.set(TextureUsages::TRANSIENT_ATTACHMENT, !cfg!(target_arch = "wasm32"));
        let samples = several.then(|| picture("samples", 1, COLOUR, self.samples, passing));
        let colour = one("colour", 1, COLOUR);
        let depth = picture("depth", 1, DEPTH, self.samples, usage);
        let pictures = Pictures {
            distances: one("distances", 1, TextureFormat::R32Float),
            occlusion: two("occlusion", 2, TextureFormat::Rg16Float),
            resolved: one("resolved", 1, COLOUR),
            half: one("half", 2, COLOUR),
            blurred: two("blurred", 2, COLOUR),
            bloom: two("bloom", 4, COLOUR),
            far: two("far bloom", 12, COLOUR),
        };
        let p = &pictures;
        let group = |(step, (layout, _)): (Step, &(BindGroupLayout, RenderPipeline))| {
            let reads: &[&TextureView] = match step {
                Distance => &[&depth],
                Occlusion => &[&p.distances],
                Soften => &[&p.occlusion[0]],
                Resolve => &[&colour, &p.distances, &p.occlusion[1], noise],
                Half => &[&p.resolved],
                Blur => &[&p.half],
                Smooth => &[&p.blurred[0]],
                Bloom => &[&p.blurred[1]],
                Sideways | Smaller => &[&p.bloom[0]],
                Up => &[&p.bloom[1]],
                SidewaysFar => &[&p.far[0]],
                UpFar => &[&p.far[1]],
                Finish => &[&p.resolved, &p.blurred[1], &p.bloom[0], &p.far[0]],
            };
            let mut resources = vec![self.settings.as_entire_binding(), BindingResource::Sampler(&self.smooth)];
            resources.extend(reads.iter().map(|v| BindingResource::TextureView(v)));
            if step == Resolve {
                resources.push(BindingResource::Sampler(&self.tiled));
            }
            gpu.bind(step.label(), layout, &resources)
        };
        let groups = STEPS.into_iter().zip(&self.pipelines).map(group).collect();
        Canvas { size, samples, colour, depth, pictures, groups }
    }

    /// Runs all passes; the last one paints on `target`.
    pub fn run(&self, gpu: &Gpu, encoder: &mut CommandEncoder, canvas: &Canvas, focus: &Focus, target: &TextureView) {
        gpu.write(&self.settings, std::slice::from_ref(focus));
        let p = &canvas.pictures;
        for ((step, (_, pipeline)), group) in STEPS.into_iter().zip(&self.pipelines).zip(&canvas.groups) {
            // single maps are shown as they are
            if focus.map > 0 && step != Resolve && step != Finish {
                continue;
            }
            let view = match step {
                Distance => &p.distances,
                Occlusion => &p.occlusion[0],
                Soften => &p.occlusion[1],
                Resolve => &p.resolved,
                Half => &p.half,
                Blur => &p.blurred[0],
                Smooth => &p.blurred[1],
                Bloom | Up => &p.bloom[0],
                Sideways => &p.bloom[1],
                Smaller | UpFar => &p.far[0],
                SidewaysFar => &p.far[1],
                Finish => target,
            };
            let mut pass = gpu.draw(encoder, step.label(), &[Some(paint(view, None))], None);
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, group, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

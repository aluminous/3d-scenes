//! What happens to the picture after it has been drawn: occlusion, mirroring water, blur, bloom, colour.

use bytemuck::{Pod, Zeroable};
use wgpu::*;

use crate::code::{FLAT, RISE};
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
    pub sparkle: f32,
    pub shaded: u32,
    pub _pad: u32,
}

/// The pictures that the passes read and paint on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pic {
    /// what the city is drawn on
    Colour,
    Depth,
    Distances,
    Occlusion,
    Soft,
    Resolved,
    Half,
    Coarse,
    Blurred,
    Smooth,
    Bloom,
    Aside,
    FarBloom,
    FarAside,
    /// the noise that makes waves
    Noise,
    /// the finished picture
    Finished,
}
use Pic::*;

impl Pic {
    /// Those that a canvas brings along.
    const OWN: [Pic; 14] = [
        Colour, Depth, Distances, Occlusion, Soft, Resolved, Half, Coarse, Blurred, Smooth, Bloom, Aside, FarBloom,
        FarAside,
    ];
    /// So many pixels of the whole picture go into the width of one of these.
    fn part(self) -> u32 {
        match self {
            Occlusion | Soft | Half | Blurred | Smooth => 2,
            Coarse | Bloom | Aside => 4,
            FarBloom | FarAside => 12,
            _ => 1,
        }
    }
    fn format(self) -> TextureFormat {
        match self {
            Depth => DEPTH,
            Distances => TextureFormat::R32Float,
            Occlusion | Soft => TextureFormat::Rg16Float,
            _ => COLOUR,
        }
    }
    /// How shaders read it.
    fn kind(self, samples: u32) -> Kind {
        match self {
            Depth if samples > 1 => Kind::DepthSamples,
            Depth => Kind::Depth,
            Distances => Kind::Pixels,
            Noise => Kind::Volume,
            _ => Kind::Texture,
        }
    }
}

/// A pass over the whole picture.
struct Step {
    label: &'static str,
    source: &'static str,
    entry: &'static str,
    /// after the settings and the sampler; the noise brings a sampler of its own
    reads: &'static [Pic],
    paints: Pic,
}

const HALF: &str = include_str!("shaders/lens/half.wgsl");
const BLOOM: &str = include_str!("shaders/lens/bloom.wgsl");
const RESOLVE: &str = concat!(include_str!("shaders/lens/resolve.wgsl"), include_str!("shaders/waves.wgsl"));

/// In the order in which they run.
#[rustfmt::skip]
const STEPS: [Step; 15] = [
    Step { label: "distance", source: include_str!("shaders/lens/distance.wgsl"), entry: "fs", reads: &[Depth], paints: Distances },
    Step { label: "occlusion", source: include_str!("shaders/lens/occlusion.wgsl"), entry: "fs", reads: &[Distances], paints: Occlusion },
    Step { label: "soften", source: include_str!("shaders/lens/soften.wgsl"), entry: "fs", reads: &[Occlusion], paints: Soft },
    Step { label: "resolve", source: RESOLVE, entry: "fs", reads: &[Colour, Distances, Soft, Noise], paints: Resolved },
    Step { label: "half", source: HALF, entry: "fs", reads: &[Resolved], paints: Half },
    Step { label: "coarse", source: include_str!("shaders/lens/coarse.wgsl"), entry: "fs", reads: &[Half], paints: Coarse },
    Step { label: "blur", source: include_str!("shaders/lens/blur.wgsl"), entry: "fs", reads: &[Half, Coarse], paints: Blurred },
    Step { label: "smooth", source: include_str!("shaders/lens/smooth.wgsl"), entry: "fs", reads: &[Blurred], paints: Smooth },
    Step { label: "bloom", source: BLOOM, entry: "fs", reads: &[Smooth], paints: Bloom },
    Step { label: "bloom", source: BLOOM, entry: "fs_sideways", reads: &[Bloom], paints: Aside },
    Step { label: "bloom", source: BLOOM, entry: "fs_up", reads: &[Aside], paints: Bloom },
    Step { label: "bloom", source: HALF, entry: "fs", reads: &[Bloom], paints: FarBloom },
    Step { label: "bloom", source: BLOOM, entry: "fs_sideways", reads: &[FarBloom], paints: FarAside },
    Step { label: "bloom", source: BLOOM, entry: "fs_up", reads: &[FarAside], paints: FarBloom },
    Step { label: "finish", source: include_str!("shaders/lens/finish.wgsl"), entry: "fs", reads: &[Resolved, Smooth, Bloom, FarBloom], paints: Finished },
];

/// What the city is drawn on, and the pictures that the passes need for it.
pub struct Canvas {
    pub size: [u32; 2],
    /// with several samples to the pixel, and what they come to
    pub samples: Option<TextureView>,
    own: [TextureView; Pic::OWN.len()],
    groups: Vec<BindGroup>,
}

impl Canvas {
    pub fn colour(&self) -> &TextureView {
        &self.own[Colour as usize]
    }
    pub fn depth(&self) -> &TextureView {
        &self.own[Depth as usize]
    }
}

impl Drop for Canvas {
    /// A browser would keep the pictures until it cleans up, and make new ones for every step of a changing window.
    fn drop(&mut self) {
        for view in self.samples.iter().chain(&self.own) {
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
        let pipeline = |step: &Step| {
            let mut kinds = vec![Kind::Uniform, Kind::Sampler];
            kinds.extend(step.reads.iter().map(|p| p.kind(samples)));
            kinds.extend(step.reads.contains(&Noise).then_some(Kind::Sampler));
            let layout = gpu.layout(step.label, ShaderStages::FRAGMENT, &kinds);
            let depth = if samples > 1 { "texture_depth_multisampled_2d" } else { "texture_depth_2d" };
            let last = step.paints == Finished;
            let pipeline = gpu.pipeline(&Look {
                label: step.label,
                module: &gpu.module(step.label, &[RISE, FLAT, head, &step.source.replace("DEPTH", depth)]),
                vertex: if last { "vs_upright" } else { "vs" },
                fragment: Some(step.entry),
                layouts: &[&layout],
                buffers: &[],
                targets: &[if last { format } else { step.paints.format() }],
                depth: None,
                closed: false,
                samples: 1,
            });
            (layout, pipeline)
        };
        let mut pipelines: Vec<(BindGroupLayout, RenderPipeline)> = Vec::new();
        for step in &STEPS {
            // the wide bloom goes the same way as the narrow one
            let same = STEPS[..pipelines.len()].iter().position(|s| (s.source, s.entry) == (step.source, step.entry));
            pipelines.push(same.map_or_else(|| pipeline(step), |i| pipelines[i].clone()));
        }
        Self {
            samples,
            settings: gpu.buffer("lens", BufferUsages::UNIFORM, size_of::<Focus>() as u64),
            pipelines,
            smooth: gpu.sampler("smooth", [false; 2], false, 1),
            tiled: gpu.sampler("tiled", [true; 2], false, 1),
        }
    }

    /// Prepares pictures of this size.
    pub fn canvas(&self, gpu: &Gpu, size: [u32; 2], noise: &TextureView) -> Canvas {
        let picture = |label, pic: Pic, sample_count, usage| {
            let [w, h] = size.map(|s| s.div_ceil(pic.part()).max(1));
            let descriptor = plain(label, [w, h, 1], pic.format(), usage);
            let texture = gpu.device.create_texture(&TextureDescriptor { sample_count, ..descriptor });
            texture.create_view(&Default::default())
        };
        // the samples never leave the tiles of a phone's graphics chip: there they need no memory
        let mut passing = TextureUsages::RENDER_ATTACHMENT;
        passing.set(TextureUsages::TRANSIENT_ATTACHMENT, !cfg!(target_arch = "wasm32"));
        let samples = (self.samples > 1).then(|| picture("samples", Colour, self.samples, passing));
        let kept = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
        let own = Pic::OWN.map(|p| picture("lens", p, if p == Depth { self.samples } else { 1 }, kept));
        let group = |(step, (layout, _)): (&Step, &(BindGroupLayout, RenderPipeline))| {
            let mut resources = vec![self.settings.as_entire_binding(), BindingResource::Sampler(&self.smooth)];
            for &pic in step.reads {
                resources.push(BindingResource::TextureView(own.get(pic as usize).unwrap_or(noise)));
                if pic == Noise {
                    resources.push(BindingResource::Sampler(&self.tiled));
                }
            }
            gpu.bind(step.label, layout, &resources)
        };
        let groups = STEPS.iter().zip(&self.pipelines).map(group).collect();
        Canvas { size, samples, own, groups }
    }

    /// Runs all passes; the last one paints on `target`.
    pub fn run(&self, gpu: &Gpu, encoder: &mut CommandEncoder, canvas: &Canvas, focus: &Focus, target: &TextureView) {
        gpu.write(&self.settings, std::slice::from_ref(focus));
        for ((step, (_, pipeline)), group) in STEPS.iter().zip(&self.pipelines).zip(&canvas.groups) {
            // single maps are shown as they are, and rays have found out better how much light corners get
            let idle = focus.map > 0 && !matches!(step.paints, Resolved | Finished);
            if idle || focus.shaded > 0 && matches!(step.paints, Occlusion | Soft) {
                continue;
            }
            let view = canvas.own.get(step.paints as usize).unwrap_or(target);
            let mut pass = gpu.draw(encoder, step.label, &[Some(paint(view, None))], None);
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, group, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

//! What happens to the picture after it has been drawn: occlusion, mirroring water, more pixels, blur, bloom, colour.

use bytemuck::{Pod, Zeroable};
use metalfx::{Seen, Shot, Temporal};
use wgpu::*;

use crate::code::{FLAT, RISE};
use crate::gpu::*;

/// Things for `shaders/lens/head.wgsl`; the order is that of the shader.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct Focus {
    pub to_world: [[f32; 4]; 4],
    pub before: [[f32; 4]; 4],
    pub spread: [f32; 2],
    pub shift: [f32; 2],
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
    pub calm: u32,
    pub fresh: u32,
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
    /// All pixels that are shown: what GSR 2 makes of those that are drawn. Without it, it is the same as `Resolved`.
    Steady,
    Half,
    Coarse,
    Blurred,
    Smooth,
    Bloom,
    Aside,
    FarBloom,
    FarAside,
    /// how far all that moves by itself has come since the picture before, in metres, only for GSR 2
    Moves,
    /// and how far everything has come across the picture
    Ways,
    /// what `Steady` was then
    Before,
    /// what MetalFX makes of `Resolved`, if it takes the place of GSR 2: it knows nothing of alpha
    Whole,
    /// the noise that makes waves
    Noise,
    /// the finished picture
    Finished,
}
use Pic::*;

impl Pic {
    /// Those that a canvas brings along, in the order from above.
    const OWN: [Pic; 19] = [
        Colour, Depth, Distances, Occlusion, Soft, Resolved, Steady, Half, Coarse, Blurred, Smooth, Bloom, Aside,
        FarBloom, FarAside, Moves, Ways, Before, Whole,
    ];
    /// Whether a canvas needs it. What not every canvas needs comes last, or the others would lie elsewhere.
    fn is_needed(self, gsr2: bool, metalfx: bool) -> bool {
        match self {
            Moves | Ways | Before => gsr2,
            Whole => metalfx,
            _ => true,
        }
    }
    /// Whether it has as many pixels as are drawn, not as many as are shown.
    fn is_drawn(self) -> bool {
        matches!(self, Colour | Depth | Distances | Occlusion | Soft | Resolved | Moves | Ways)
    }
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
            Distances | Moves => Kind::Pixels,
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
    /// after the settings and a sampler, and before a sampler of its own
    reads: &'static [Pic],
    paints: Pic,
}
impl Step {
    fn sampler(&self) -> Option<Kind> {
        match self.paints {
            // the noise that makes waves goes on for ever
            Resolved => Some(Kind::Sampler),
            Ways => Some(Kind::Nearest),
            _ => None,
        }
    }
}

const HALF: &str = include_str!("shaders/lens/half.wgsl");
const BLOOM: &str = include_str!("shaders/lens/bloom.wgsl");
const RESOLVE: &str = concat!(include_str!("shaders/lens/resolve.wgsl"), include_str!("shaders/waves.wgsl"));

/// Two ways to put the pictures together. Only one of them runs.
const GSR2: &str = "GSR 2";
const JOIN: &str = "join";

/// In the order in which they run. Those that paint `Ways` and `Steady` are for GSR 2, or for MetalFX.
#[rustfmt::skip]
const STEPS: [Step; 18] = [
    Step { label: "distance", source: include_str!("shaders/lens/distance.wgsl"), entry: "fs", reads: &[Depth], paints: Distances },
    Step { label: "occlusion", source: include_str!("shaders/lens/occlusion.wgsl"), entry: "fs", reads: &[Distances], paints: Occlusion },
    Step { label: "soften", source: include_str!("shaders/lens/soften.wgsl"), entry: "fs", reads: &[Occlusion], paints: Soft },
    Step { label: "resolve", source: RESOLVE, entry: "fs", reads: &[Colour, Distances, Soft, Noise], paints: Resolved },
    Step { label: "ways", source: include_str!("shaders/lens/ways.wgsl"), entry: "fs", reads: &[Distances, Moves], paints: Ways },
    Step { label: GSR2, source: include_str!("shaders/lens/gsr2.wgsl"), entry: "fs", reads: &[Resolved, Ways, Before], paints: Steady },
    Step { label: JOIN, source: include_str!("shaders/lens/join.wgsl"), entry: "fs", reads: &[Whole, Resolved, Ways, Before], paints: Steady },
    Step { label: "half", source: HALF, entry: "fs", reads: &[Steady], paints: Half },
    Step { label: "coarse", source: include_str!("shaders/lens/coarse.wgsl"), entry: "fs", reads: &[Half], paints: Coarse },
    Step { label: "blur", source: include_str!("shaders/lens/blur.wgsl"), entry: "fs", reads: &[Half, Coarse], paints: Blurred },
    Step { label: "smooth", source: include_str!("shaders/lens/smooth.wgsl"), entry: "fs", reads: &[Blurred], paints: Smooth },
    Step { label: "bloom", source: BLOOM, entry: "fs", reads: &[Smooth], paints: Bloom },
    Step { label: "bloom", source: BLOOM, entry: "fs_sideways", reads: &[Bloom], paints: Aside },
    Step { label: "bloom", source: BLOOM, entry: "fs_up", reads: &[Aside], paints: Bloom },
    Step { label: "bloom", source: HALF, entry: "fs", reads: &[Bloom], paints: FarBloom },
    Step { label: "bloom", source: BLOOM, entry: "fs_sideways", reads: &[FarBloom], paints: FarAside },
    Step { label: "bloom", source: BLOOM, entry: "fs_up", reads: &[FarAside], paints: FarBloom },
    Step { label: "finish", source: include_str!("shaders/lens/finish.wgsl"), entry: "fs", reads: &[Steady, Smooth, Bloom, FarBloom], paints: Finished },
];

/// What the city is drawn on, and the pictures that the passes need for it.
pub struct Canvas {
    /// how large the city is drawn, and how large it is shown
    pub drawn: [u32; 2],
    pub shown: [u32; 2],
    /// with several samples to the pixel, and what they come to
    pub samples: Option<TextureView>,
    own: Vec<TextureView>,
    scaler: Option<Temporal>,
    /// for each step what it reads; with GSR 2 twice, see `pick`
    groups: Vec<Vec<BindGroup>>,
}

/// One of a canvas' own pictures. `Steady` and `Before` change places every time, which is what `odd` stands for.
fn pick(own: &[TextureView], pic: Pic, odd: bool) -> Option<&TextureView> {
    let pic = match pic {
        Steady if odd => Before,
        Before if odd => Steady,
        _ => pic,
    };
    own.get(pic as usize)
}

impl Canvas {
    pub fn colour(&self) -> &TextureView {
        &self.own[Colour as usize]
    }
    pub fn depth(&self) -> &TextureView {
        &self.own[Depth as usize]
    }
    /// For GSR 2: what `Stage::draw_steps` paints on.
    pub fn moves(&self) -> Option<&TextureView> {
        self.own.get(Moves as usize)
    }
    /// What it has as large as it is shown, in the order of `Pic::OWN`. The rest goes.
    fn shown_ones(mut self) -> Vec<TextureView> {
        let (drawn, shown): (Vec<_>, Vec<_>) =
            Pic::OWN.into_iter().zip(std::mem::take(&mut self.own)).partition(|(pic, _)| pic.is_drawn());
        self.own = drawn.into_iter().map(|(_, view)| view).collect();
        shown.into_iter().map(|(_, view)| view).collect()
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
    gsr2: bool,
    metalfx: bool,
    settings: Buffer,
    steps: Vec<&'static Step>,
    pipelines: Vec<(BindGroupLayout, RenderPipeline)>,
    smooth: Sampler,
    tiled: Sampler,
    nearest: Sampler,
}

impl Lens {
    /// `format` is that of the finished picture. `gsr2`: whether more pixels are shown than are drawn. `metalfx`: whether
    /// Apple's MetalFX fills them in then, where it can.
    pub fn new(gpu: &Gpu, format: TextureFormat, samples: u32, gsr2: bool, metalfx: bool) -> Self {
        let metalfx = gsr2 && metalfx && metalfx::can(&gpu.device);
        let head = include_str!("shaders/lens/head.wgsl");
        let pipeline = |step: &Step| {
            let mut kinds = vec![Kind::Uniform, Kind::Sampler];
            kinds.extend(step.reads.iter().map(|p| p.kind(samples)));
            kinds.extend(step.sampler());
            let layout = gpu.layout(step.label, ShaderStages::FRAGMENT, &kinds);
            let depth = if samples > 1 { "texture_depth_multisampled_2d" } else { "texture_depth_2d" };
            let last = step.paints == Finished;
            let bright = if last { metalfx::brighter(format) } else { String::new() };
            let pipeline = gpu.pipeline(&Look {
                label: step.label,
                module: &gpu.module(step.label, &[RISE, FLAT, head, &bright, &step.source.replace("DEPTH", depth)]),
                vertex: if last { "vs_upright" } else { "vs" },
                fragment: Some(step.entry),
                layouts: &[&layout],
                buffers: &[],
                targets: &[if last { format } else { step.paints.format() }],
                depth: None,
                closed: false,
                mixes: false,
                samples: 1,
            });
            (layout, pipeline)
        };
        let steps: Vec<_> = STEPS
            .iter()
            .filter(|s| gsr2 || !matches!(s.paints, Ways | Steady))
            .filter(|s| metalfx || s.label != JOIN)
            .collect();
        let mut pipelines: Vec<(BindGroupLayout, RenderPipeline)> = Vec::new();
        for step in &steps {
            // the wide bloom goes the same way as the narrow one
            let same = steps[..pipelines.len()].iter().position(|s| (s.source, s.entry) == (step.source, step.entry));
            pipelines.push(same.map_or_else(|| pipeline(step), |i| pipelines[i].clone()));
        }
        Self {
            samples,
            gsr2,
            metalfx,
            settings: gpu.buffer("lens", BufferUsages::UNIFORM, size_of::<Focus>() as u64),
            steps,
            pipelines,
            smooth: gpu.sampler("smooth", [false; 2], false, 1),
            tiled: gpu.sampler("tiled", [true; 2], false, 1),
            nearest: gpu.device.create_sampler(&SamplerDescriptor { label: Some("nearest"), ..Default::default() }),
        }
    }

    /// Prepares pictures for a city that is drawn and shown in these sizes. Without GSR 2 both must be the same.
    /// `old`: one that showed as much, whose pictures of that size are taken over.
    pub fn canvas(
        &self,
        gpu: &Gpu,
        drawn: [u32; 2],
        shown: [u32; 2],
        noise: &TextureView,
        old: Option<Canvas>,
    ) -> Canvas {
        let mut kept = old.map_or(Vec::new(), Canvas::shown_ones).into_iter();
        let picture = |label, pic: Pic, sample_count, usage| {
            let size = if pic.is_drawn() { drawn } else { shown };
            let [w, h] = size.map(|s| s.div_ceil(pic.part()).max(1));
            let descriptor = plain(label, [w, h, 1], pic.format(), usage);
            let texture = gpu.device.create_texture(&TextureDescriptor { sample_count, ..descriptor });
            texture.create_view(&Default::default())
        };
        // the samples never leave the tiles of a phone's graphics chip: there they need no memory
        let mut passing = TextureUsages::RENDER_ATTACHMENT;
        passing.set(TextureUsages::TRANSIENT_ATTACHMENT, gpu.brief);
        let samples = (self.samples > 1).then(|| picture("samples", Colour, self.samples, passing));
        let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
        let mut own: Vec<TextureView> = Vec::new();
        for pic in Pic::OWN.iter().filter(|pic| pic.is_needed(self.gsr2, self.metalfx)) {
            let taken = if pic.is_drawn() { None } else { kept.next() };
            own.push(taken.unwrap_or_else(|| match pic {
                Steady if !self.gsr2 => own[Resolved as usize].clone(),
                Depth => picture("lens", *pic, self.samples, usage),
                Whole => picture("MetalFX", *pic, 1, metalfx::OUTPUT),
                _ => picture("lens", *pic, 1, usage),
            }));
        }
        let scaler = own.get(Whole as usize).and_then(|to| {
            let [color, depth, ways] = [Resolved, Depth, Ways].map(|pic| own[pic as usize].texture());
            let seen = Seen { color, depth, near_is_large: false, ways };
            Temporal::new(&gpu.device, &gpu.queue, seen, to.texture())
        });
        let group = |odd: bool, step: &Step, layout| {
            let mut resources = vec![self.settings.as_entire_binding(), BindingResource::Sampler(&self.smooth)];
            let pictures = step.reads.iter().map(|&pic| pick(&own, pic, odd).unwrap_or(noise));
            resources.extend(pictures.map(BindingResource::TextureView));
            resources.extend(step.sampler().map(|kind| match kind {
                Kind::Nearest => BindingResource::Sampler(&self.nearest),
                _ => BindingResource::Sampler(&self.tiled),
            }));
            gpu.bind(step.label, layout, &resources)
        };
        let turns = if self.gsr2 { &[false, true][..] } else { &[false] };
        let each = || self.steps.iter().zip(&self.pipelines);
        let groups =
            turns.iter().map(|&odd| each().map(|(step, (layout, _))| group(odd, step, layout)).collect()).collect();
        Canvas { drawn, shown, samples, own, scaler, groups }
    }

    /// Runs all passes; the last one paints on `target`. With GSR 2, `odd` must change from picture to picture.
    pub fn run(
        &self,
        gpu: &Gpu,
        encoder: &mut CommandEncoder,
        canvas: &Canvas,
        focus: &Focus,
        odd: bool,
        target: &TextureView,
    ) {
        gpu.write(&self.settings, std::slice::from_ref(focus));
        let odd = odd && self.gsr2;
        for ((step, (_, pipeline)), group) in
            self.steps.iter().zip(&self.pipelines).zip(&canvas.groups[usize::from(odd)])
        {
            // single maps are shown as they are, and rays have found out better how much light corners get
            let idle = focus.map > 0 && !matches!(step.paints, Distances | Resolved | Ways | Steady | Finished);
            if idle || focus.shaded > 0 && matches!(step.paints, Occlusion | Soft) {
                continue;
            }
            if step.label == if canvas.scaler.is_some() { GSR2 } else { JOIN } {
                continue;
            }
            if let Some(scaler) = canvas.scaler.as_ref().filter(|_| step.label == JOIN) {
                let size = canvas.drawn.map(|n| n as f32);
                let shift = [0, 1].map(|i| focus.shift[i] * 0.5 * size[i]);
                let shot = Shot { shift, way: size.map(|n| -n), fresh: focus.fresh > 0 };
                scaler.run(&gpu.device, &gpu.queue, encoder, shot);
            }
            let view = pick(&canvas.own, step.paints, odd).unwrap_or(target);
            let mut pass = gpu.draw(encoder, step.label, &[Some(paint(view, None))], None);
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, group, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::mem::offset_of;

    use wgpu::naga;

    use super::{Focus, FLAT, RISE};

    /// Name and offset of each field, in order.
    macro_rules! layout {
        ($($field:ident)*) => { [$((stringify!($field), offset_of!(Focus, $field))),*] };
    }

    /// Two fields that change places in only one of the two would give a wrong picture and no error.
    #[test]
    fn layout_matches_the_shaders() {
        let module = naga::front::wgsl::parse_str(&[RISE, FLAT, include_str!("shaders/lens/head.wgsl")].concat())
            .expect("head.wgsl");
        let (_, theirs) = module.types.iter().find(|(_, t)| t.name.as_deref() == Some("Lens")).expect("the struct");
        let naga::TypeInner::Struct { members, span } = &theirs.inner else { panic!("Lens is not a struct") };
        let theirs: Vec<_> = members.iter().map(|m| (m.name.as_deref().unwrap(), m.offset as usize)).collect();
        #[rustfmt::skip]
        let ours = layout! {
            to_world before spread shift near far sky reach focus band blur max_blur step threshold bloom
            exposure saturation time map sparkle shaded calm fresh
        };
        assert_eq!(theirs, ours);
        assert_eq!(*span as usize, size_of::<Focus>());
    }
}

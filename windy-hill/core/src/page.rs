//! The page: the pictures that the world is drawn on, and the last passes, which let it glow, ink it, open the lens and smooth it.

use crate::gpu::*;
use crate::mist::{Mist, Veil};
use crate::programs::Layouts;
use crate::shaders;
use wgpu::*;

/// One of the last passes: a program and what it reads.
struct Stamp {
    label: &'static str,
    pipeline: RenderPipeline,
    layout: BindGroupLayout,
}

/// The last passes.
pub struct Press {
    samples: u32,
    bright: Stamp,
    /// Across and down, twice; the second time farther.
    blur: [Stamp; 4],
    rays: [Stamp; 2],
    ink: Stamp,
    lens: Stamp,
    finish: Stamp,
}

/// The numbers of the textures in `page.wgsl`.
const COLORS: u32 = 0;
const NORMALS: u32 = 1;
const DEPTHS: u32 = 2;
const BEFORE: u32 = 3;
const GLOW: u32 = 4;
const RAYS: u32 = 5;
const SOFT: u32 = 6;
const VEIL: u32 = 7;

impl Press {
    /// `format`: of the page itself. `samples`: how many each pixel of the world has.
    pub fn new(gpu: &Gpu, frame: &BindGroupLayout, format: TextureFormat, samples: u32) -> Self {
        let depth = if samples > 1 { Kind::DepthSamples } else { Kind::Depth };
        let stamp = |label: &'static str, source: &str, reads: &[u32], constants: &[(&str, f64)], out: bool| {
            let kind = |b| match b {
                DEPTHS => depth,
                VEIL => Kind::Texture3,
                _ => Kind::Texture,
            };
            let kinds: Vec<_> = reads.iter().map(|&b| (b, kind(b))).collect();
            let layout = gpu.layout(label, ShaderStages::FRAGMENT, &kinds);
            let source = match samples {
                1 => source.replace("texture_depth_multisampled_2d", "texture_depth_2d"),
                _ => source.to_owned(),
            };
            let pipeline = gpu.pipeline(&Look {
                label,
                module: &gpu.module(label, &source),
                vertex: if out { "vs_out" } else { "vs" },
                fragment: Some("fs"),
                layouts: &[frame, &layout],
                buffers: &[],
                constants,
                strip: false,
                closed: false,
                targets: &[target(if out { format } else { COLOR }, None)],
                depth: None,
                samples: 1,
                soft: false,
            });
            Stamp { label, pipeline, layout }
        };
        let blur = |down, reach| stamp("blur", shaders::BLUR, &[BEFORE], &[("DOWN", down), ("REACH", reach)], false);
        let rays = |smear| stamp("rays", shaders::RAYS, &[COLORS, DEPTHS, BEFORE], &[("SMEAR", smear)], false);
        let everywhere = if samples > 1 { 0. } else { 1. };
        Self {
            samples,
            bright: stamp("bright", shaders::BRIGHT, &[COLORS], &[], false),
            blur: [blur(0., 1.), blur(1., 1.), blur(0., 2.6), blur(1., 2.6)],
            rays: [rays(0.), rays(1.)],
            ink: stamp(
                "ink",
                shaders::INK,
                &[COLORS, NORMALS, DEPTHS, GLOW, RAYS, VEIL],
                &[("SAMPLES", samples.into())],
                false,
            ),
            lens: stamp("lens", shaders::LENS, &[DEPTHS, BEFORE], &[], false),
            finish: stamp("finish", shaders::FINISH, &[DEPTHS, BEFORE, SOFT], &[("EVERYWHERE", everywhere)], true),
        }
    }
}

/// All pictures of one size.
pub struct Page {
    pub size: [u32; 2],
    colors: TextureView,
    normals: TextureView,
    depths: TextureView,
    /// Before the samples of a pixel are put together.
    raw: Option<[TextureView; 2]>,
    /// What the first pass over the rocks notes, and how far away that is.
    laid: [TextureView; 2],
    pub rocks: Rocks,
    /// The world as the tarn shows it, half as large.
    mirror: TextureView,
    pub mirrored: BindGroup,
    mirror_depths: TextureView,
    glow: [TextureView; 2],
    rays: [TextureView; 2],
    inked: TextureView,
    soft: TextureView,
    pub veil: Veil,
    read: Read,
}

/// The rocks: what was noted of them, and their colours once they are painted.
pub struct Rocks {
    pub laid: BindGroup,
    pub painted: BindGroup,
}

/// What each of the last passes reads.
struct Read {
    bright: BindGroup,
    blur: [BindGroup; 2],
    rays: [BindGroup; 2],
    ink: BindGroup,
    lens: BindGroup,
    finish: BindGroup,
}

fn halved(size: [u32; 2]) -> [u32; 2] {
    size.map(|n| (n / 2).max(1))
}

impl Page {
    /// Sizes that cannot be are brought in range.
    pub fn new(gpu: &Gpu, layouts: &Layouts, press: &Press, mist: &Mist, size: [u32; 2]) -> Self {
        let size = size.map(|n| n.clamp(1, gpu.device.limits().max_texture_dimension_2d));
        const DRAWN: TextureUsages = TextureUsages::RENDER_ATTACHMENT;
        // needed only while it is drawn on: a phone may keep it on the graphics chip. Browsers may not know this yet
        const PASSING: TextureUsages =
            if cfg!(target_arch = "wasm32") { DRAWN } else { DRAWN.union(TextureUsages::TRANSIENT_ATTACHMENT) };
        const READ: TextureUsages = DRAWN.union(TextureUsages::TEXTURE_BINDING);
        let half = halved(size);
        let quarter = size.map(|n| (n / 4).max(8));
        let make = |label, [w, h]: [u32; 2], format, usage, samples| {
            gpu.texture(label, [w, h, 1], format, usage, 1, samples).create_view(&Default::default())
        };
        let picture = |label, size| make(label, size, COLOR, READ, 1);
        let (colors, normals) = (picture("colors", size), picture("normals", size));
        let depths = make("depths", size, DEPTH, READ, press.samples);
        let raw = || ["raw colors", "raw normals"].map(|l| make(l, size, COLOR, PASSING, press.samples));
        let glow = [picture("glow", quarter), picture("glow", quarter)];
        let rays = [picture("rays", quarter), picture("rays", quarter)];
        let (inked, soft) = (picture("inked", size), picture("soft", half));
        let laid = [("laid rocks", NOTES), ("depths of rocks", DEPTH)].map(|(l, f)| make(l, size, f, READ, 1));
        let mirror = picture("mirror", half);
        let veil = mist.veil(gpu, size);
        fn view(v: &TextureView) -> BindingResource<'_> {
            BindingResource::TextureView(v)
        }
        let show = |picture| gpu.bind("picture", &layouts.picture, &[(0, view(picture))]);
        let rocks = Rocks {
            laid: gpu.bind("laid", &layouts.laid, &[(0, view(&laid[0])), (1, view(&laid[1]))]),
            // nobody needs the inked page yet when they are painted
            painted: show(&inked),
        };
        let bind = |stamp: &Stamp, views: &[(u32, &TextureView)]| {
            let resources: Vec<_> = views.iter().map(|&(b, v)| (b, view(v))).collect();
            gpu.bind("page", &stamp.layout, &resources)
        };
        let ray = |i: usize, before| bind(&press.rays[i], &[(COLORS, &colors), (DEPTHS, &depths), (BEFORE, before)]);
        let read = Read {
            bright: bind(&press.bright, &[(COLORS, &colors)]),
            blur: glow.each_ref().map(|from| bind(&press.blur[0], &[(BEFORE, from)])),
            // the first of them does not look at what was before
            rays: [ray(0, &rays[0]), ray(1, &rays[1])],
            ink: bind(
                &press.ink,
                &[
                    (COLORS, &colors),
                    (NORMALS, &normals),
                    (DEPTHS, &depths),
                    (GLOW, &glow[0]),
                    (RAYS, &rays[0]),
                    (VEIL, &veil.view),
                ],
            ),
            lens: bind(&press.lens, &[(DEPTHS, &depths), (BEFORE, &inked)]),
            finish: bind(&press.finish, &[(DEPTHS, &depths), (BEFORE, &inked), (SOFT, &soft)]),
        };
        Self {
            size,
            raw: (press.samples > 1).then(raw),
            laid,
            rocks,
            mirrored: show(&mirror),
            mirror,
            mirror_depths: make("depths in the mirror", half, DEPTH, PASSING, 1),
            colors,
            normals,
            depths,
            glow,
            rays,
            inked,
            soft,
            veil,
            read,
        }
    }

    pub fn mirror_size(&self) -> [u32; 2] {
        halved(self.size)
    }

    /// Begins to note which rocks are in front.
    pub fn lay<'e>(&self, gpu: &Gpu, encoder: &'e mut CommandEncoder) -> RenderPass<'e> {
        let [notes, far] = &self.laid;
        gpu.draw(encoder, "lay rocks", &[Some(paint(notes, None))], Some(depths(far, StoreOp::Store)))
    }

    /// Begins to paint the rocks.
    pub fn paint_rocks<'e>(&self, gpu: &Gpu, encoder: &'e mut CommandEncoder) -> RenderPass<'e> {
        gpu.draw(encoder, "paint rocks", &[Some(paint(&self.inked, None))], None)
    }

    /// Begins to draw the world.
    pub fn draw<'e>(&self, gpu: &Gpu, encoder: &'e mut CommandEncoder) -> RenderPass<'e> {
        let [colors, normals] = match &self.raw {
            Some([c, n]) => [paint(c, Some(&self.colors)), paint(n, Some(&self.normals))],
            None => [paint(&self.colors, None), paint(&self.normals, None)],
        };
        gpu.draw(encoder, "world", &[Some(colors), Some(normals)], Some(depths(&self.depths, StoreOp::Store)))
    }

    /// Begins to draw the world as the tarn shows it.
    pub fn draw_mirror<'e>(&self, gpu: &Gpu, encoder: &'e mut CommandEncoder) -> RenderPass<'e> {
        let depth = depths(&self.mirror_depths, StoreOp::Discard);
        gpu.draw(encoder, "mirror", &[Some(paint(&self.mirror, None))], Some(depth))
    }

    /// The last passes. `rays`: light streams from the sun; `lens`: some of it is out of focus.
    #[allow(clippy::too_many_arguments)]
    pub fn print(
        &self,
        gpu: &Gpu,
        press: &Press,
        encoder: &mut CommandEncoder,
        frame: &BindGroup,
        rays: bool,
        lens: bool,
        out: &TextureView,
    ) {
        let mut run = |stamp: &Stamp, reads: &BindGroup, to: &TextureView| {
            let mut pass = gpu.draw(encoder, stamp.label, &[Some(paint(to, None))], None);
            pass.set_pipeline(&stamp.pipeline);
            pass.set_bind_group(0, frame, &[0]);
            pass.set_bind_group(1, reads, &[]);
            pass.draw(0..3, 0..1);
        };
        let r = &self.read;
        run(&press.bright, &r.bright, &self.glow[0]);
        for (i, blur) in press.blur.iter().enumerate() {
            run(blur, &r.blur[i % 2], &self.glow[1 - i % 2]);
        }
        if rays {
            run(&press.rays[0], &r.rays[0], &self.rays[1]);
            run(&press.rays[1], &r.rays[1], &self.rays[0]);
        }
        run(&press.ink, &r.ink, &self.inked);
        if lens {
            run(&press.lens, &r.lens, &self.soft);
        }
        run(&press.finish, &r.finish, out);
    }
}

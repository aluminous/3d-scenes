//! The passes over the whole picture, in the order in which they run, and the pictures they hand on to one another.

use super::bake::{Shrink, ShrinkStep};
use super::gpu::{
    ADD, BYTES, DEPTH, Gpu, Holds, LIGHT, Look, PAIR, all_mips, depths, depths_as_they_are, paint, part, target, wgsl,
};
use super::shadows::HeightMap;
use super::solid::{CORNER, INSTANCE};
use wgpu::*;

/// Whatever a pass may read. Each has the same number in all shaders, see shaders/screen.wgsl.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
enum Slot {
    Depth,
    Color,
    Shape,
    Glow,
    Motion,
    Occlusion,
    Clouds,
    SkyTable,
    Panorama,
    Irradiance,
    Shadows,
    InLight,
    Heights,
    Picture,
    History,
    Fog,
    Bloom,
    Exposure,
    Rain,
    Measured,
}
use Slot::*;

impl Slot {
    fn kind(self) -> Holds {
        match self {
            Depth | Heights => Holds::Depth,
            Shadows => Holds::DepthLayers,
            InLight => Holds::Compare,
            _ => Holds::Texture,
        }
    }
}

/// How a pass works, whatever the size of the picture.
struct Pass {
    label: &'static str,
    pipeline: RenderPipeline,
    layout: BindGroupLayout,
    slots: &'static [Slot],
}

/// A pass that is ready to run: what it reads and where it writes, in even and in odd frames.
struct Step {
    label: &'static str,
    pipeline: RenderPipeline,
    groups: [BindGroup; 2],
    to: [TextureView; 2],
    /// Adds to what is there.
    adds: bool,
}

impl Step {
    fn run(&self, f: &Context, encoder: &mut CommandEncoder) {
        let mut pass = f.gpu.draw(encoder, self.label, &[paint(&self.to[f.odd], self.adds)], None);
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, f.base, &[]);
        pass.set_bind_group(1, &self.groups[f.odd], &[]);
        pass.draw(0..3, 0..1);
    }
}

/// Pictures whose size never changes.
struct Fixed {
    shadow_layers: [TextureView; 4],
    shadows: TextureView,
    in_light: Sampler,
    heights: TextureView,
    sky_table: TextureView,
    panorama: TextureView,
    panorama_largest: TextureView,
    panorama_sizes: Vec<ShrinkStep>,
    irradiance: TextureView,
    exposure: [TextureView; 2],
}

/// Pictures as large as the one on the screen, or half as large.
struct Sized {
    size: [u32; 2],
    color: TextureView,
    shape: TextureView,
    glow: TextureView,
    motion: TextureView,
    depth: TextureView,
    /// Dark corners, as they are found and smoothed.
    raw_occlusion: TextureView,
    occlusion: TextureView,
    clouds: TextureView,
    fog: TextureView,
    /// The city with its light, before and after the fog.
    lit: TextureView,
    composed: TextureView,
    /// Finished pictures of this frame and the one before.
    history: [TextureView; 2],
    rain: TextureView,
    bloom: Vec<TextureView>,
}

/// All that is needed for the passes over the whole picture.
pub struct Screen {
    passes: Passes,
    fixed: Fixed,
    chain: Chain,
}

/// The passes, tied to pictures of a certain size.
struct Chain {
    sized: Sized,
    sky: Step,
    panorama: Step,
    irradiance: Step,
    /// Up to the light on everything and the fog.
    light: Vec<Step>,
    /// Fog, clear glass and lamps, which share a pass.
    fog: [BindGroup; 2],
    panes: [BindGroup; 2],
    lamps: [BindGroup; 2],
    steady: Step,
    rain: [BindGroup; 2],
    /// Glow and exposure.
    glow: Vec<Step>,
    print: [BindGroup; 2],
}

struct Passes {
    sky: Pass,
    panorama: Pass,
    irradiance: Pass,
    occlusion: Pass,
    smooth: Pass,
    clouds: Pass,
    light: Pass,
    fog: Pass,
    lay_fog: Pass,
    pane: Pass,
    lamp: Pass,
    steady: Pass,
    rain: Pass,
    shrink_first: Pass,
    shrink_more: Pass,
    grow: Pass,
    measure: Pass,
    print: Pass,
    shrink: Shrink,
}

/// The layouts of the first group, which holds the frame, and of the one with a view.
pub struct Layouts<'a> {
    pub base: &'a BindGroupLayout,
    pub view: &'a BindGroupLayout,
}

impl Passes {
    fn new(gpu: &Gpu, layouts: &Layouts, format: TextureFormat) -> Self {
        let layout = |label, slots: &[Slot]| {
            let kinds: Vec<_> = slots.iter().map(|s| (*s as u32, s.kind())).collect();
            gpu.layout(label, ShaderStages::FRAGMENT, &kinds)
        };
        let full = |label, module: &ShaderModule, entry, to: ColorTargetState, slots: &'static [Slot]| {
            let layout = layout(label, slots);
            let look = Look::new(label, module, "full", Some(entry));
            let pipeline =
                gpu.pipeline(&Look { layouts: &[layouts.base, &layout], targets: std::slice::from_ref(&to), ..look });
            Pass { label, pipeline, layout, slots }
        };
        let light = target(LIGHT, None);
        let one = |label, source, entry, slots| full(label, &gpu.module(label, source), entry, light.clone(), slots);

        let around = gpu.module("around", wgsl!("common" "frame" "full" "screen" "around" "sky" "panorama"));
        let occlusion = gpu.module("occlusion", wgsl!("common" "frame" "full" "screen" "occlusion"));
        let fog =
            gpu.module("fog", wgsl!("common" "frame" "full" "screen" "sky" "shadow" "height" "fog_density" "fog"));
        let bloom = gpu.module("bloom", wgsl!("common" "frame" "full" "screen" "bloom"));

        // fog, clear glass and lamps go into the same picture in one pass, so all three have to know about its depth
        let on_top = |look: Look| gpu.pipeline(&Look { depth: Some(false), ..look });
        let lay_fog = {
            let slots: &[Slot] = &[Depth, Picture, Fog];
            let layout = layout("lay fog", slots);
            let look = Look::new("lay fog", &fog, "full", Some("lay_fog"));
            let look = Look { layouts: &[layouts.base, &layout], targets: std::slice::from_ref(&light), ..look };
            let pipeline = on_top(Look { depth_compare: CompareFunction::Always, ..look });
            Pass { label: "lay fog", pipeline, layout, slots }
        };
        let lamp = {
            let slots: &[Slot] = &[Depth, Color, Shape];
            let layout = layout("lamps", slots);
            let module = gpu.module("lamps", wgsl!("common" "frame" "full" "screen" "fog_density" "lamp"));
            let attributes = &vertex_attr_array![0 => Float32x4, 1 => Float32x4];
            let boxes = VertexBufferLayout { array_stride: 32, step_mode: VertexStepMode::Instance, attributes };
            let pipeline = on_top(Look {
                layouts: &[layouts.base, &layout],
                buffers: &[boxes],
                targets: &[target(LIGHT, Some(ADD))],
                depth_compare: CompareFunction::Always,
                cull: Some(Face::Front), // the far side of a box is there also when the camera is inside
                ..Look::new("lamps", &module, "lamp_box", Some("paint_lamp"))
            });
            Pass { label: "lamps", pipeline, layout, slots }
        };
        let pane = {
            let slots: &[Slot] = &[SkyTable, Panorama, Irradiance, Shadows, InLight, Heights];
            let layout = layout("clear glass", slots);
            let source = wgsl!(
                "common" "frame" "noise" "surface" "instance" "thing_place" "pane_vertex" "full" "screen" "around" "shadow"
                "height" "fog_density" "pane"
            );
            let module = gpu.module("clear glass", source);
            let pipeline = on_top(Look {
                layouts: &[layouts.base, &layout, layouts.view],
                buffers: &[CORNER, INSTANCE],
                targets: &[target(LIGHT, Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING))],
                ..Look::new("clear glass", &module, "pane_vertex", Some("paint_pane"))
            });
            Pass { label: "clear glass", pipeline, layout, slots }
        };
        let rain = {
            let slots: &[Slot] = &[Depth, Heights];
            let layout = layout("rain", slots);
            let module = gpu.module("rain", wgsl!("common" "frame" "full" "screen" "height" "rain"));
            let pipeline = gpu.pipeline(&Look {
                layouts: &[layouts.base, &layout],
                targets: &[target(LIGHT, Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING))],
                ..Look::new("rain", &module, "rain_drop", Some("paint_drop"))
            });
            Pass { label: "rain", pipeline, layout, slots }
        };

        Self {
            sky: one("sky", wgsl!("common" "frame" "full" "sky_table"), "paint_sky_table", &[]),
            panorama: full("panorama", &around, "paint_panorama", light.clone(), &[SkyTable]),
            irradiance: full("irradiance", &around, "paint_irradiance", light.clone(), &[Panorama]),
            occlusion: full("occlusion", &occlusion, "paint_occlusion", target(PAIR, None), &[Depth, Shape]),
            smooth: full("smooth occlusion", &occlusion, "smooth_occlusion", target(PAIR, None), &[Picture]),
            clouds: one(
                "clouds",
                wgsl!("common" "frame" "full" "screen" "sky" "cloud_layer"),
                "paint_clouds",
                &[Depth],
            ),
            light: one(
                "light",
                wgsl!("common" "frame" "full" "noise" "screen" "around" "sky" "shadow" "height" "fog_density" "light"),
                "paint_light",
                &[
                    Depth, Color, Shape, Glow, Occlusion, Clouds, SkyTable, Panorama, Irradiance, Shadows, InLight,
                    Heights, History,
                ],
            ),
            fog: full("fog", &fog, "paint_fog", light.clone(), &[Depth, SkyTable, Shadows, InLight, Heights]),
            lay_fog,
            pane,
            lamp,
            steady: one(
                "steady",
                wgsl!("common" "frame" "full" "screen" "steady"),
                "paint_steady",
                &[Depth, Motion, Picture, History],
            ),
            rain,
            shrink_first: full("bloom", &bloom, "shrink_first", light.clone(), &[Picture]),
            shrink_more: full("bloom", &bloom, "shrink_more", light.clone(), &[Picture]),
            grow: full("bloom up", &bloom, "grow", target(LIGHT, Some(ADD)), &[Picture]),
            measure: full("exposure", &bloom, "measure", light.clone(), &[Picture, Exposure]),
            print: full(
                "print",
                &gpu.module("print", wgsl!("common" "frame" "full" "screen" "print")),
                "print",
                target(format, None),
                &[Picture, Bloom, Measured, Rain],
            ),
            shrink: Shrink::new(gpu, LIGHT),
        }
    }
}

impl Fixed {
    fn new(gpu: &Gpu, shrink: &Shrink, shadow_texels: u32) -> Self {
        let view = |t: Texture| t.create_view(&Default::default());
        let light = |label, w, h| view(gpu.canvas(label, [w, h, 1], LIGHT, 1));
        let shadows = gpu.canvas("shadows", [shadow_texels, shadow_texels, 4], DEPTH, 1);
        let panorama = gpu.canvas("panorama", [256, 128, 1], LIGHT, all_mips([256, 128]));
        let texels = HeightMap::TEXELS;
        Self {
            shadow_layers: std::array::from_fn(|i| part(&shadows, i as u32, 0)),
            shadows: view(shadows),
            in_light: gpu.device.create_sampler(&SamplerDescriptor {
                label: Some("in light"),
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                compare: Some(CompareFunction::LessEqual),
                ..Default::default()
            }),
            heights: view(gpu.canvas("heights", [texels, texels, 1], DEPTH, 1)),
            sky_table: light("sky table", 256, 96),
            panorama_largest: part(&panorama, 0, 0),
            panorama_sizes: shrink.steps(gpu, &panorama, 0),
            panorama: view(panorama),
            irradiance: light("irradiance", 32, 16),
            exposure: std::array::from_fn(|_| light("exposure", 1, 1)),
        }
    }
}

impl Sized {
    fn new(gpu: &Gpu, [w, h]: [u32; 2]) -> Self {
        let canvas = |label, [w, h]: [u32; 2], format| {
            gpu.canvas(label, [w.max(1), h.max(1), 1], format, 1).create_view(&Default::default())
        };
        let whole = |label| canvas(label, [w, h], LIGHT);
        let half = |label| canvas(label, [w / 2, h / 2], LIGHT);
        let mut bloom = Vec::new();
        let mut size = [w / 2, h / 2];
        while bloom.is_empty() || (bloom.len() < 6 && size[1] > 6) {
            bloom.push(canvas("bloom", size, LIGHT));
            size = size.map(|v| v / 2);
        }
        Self {
            size: [w, h],
            color: canvas("color", [w, h], BYTES),
            shape: whole("shape"),
            glow: whole("glow"),
            motion: canvas("motion", [w, h], PAIR),
            depth: canvas("depth", [w, h], DEPTH),
            raw_occlusion: canvas("raw occlusion", [w / 2, h / 2], PAIR),
            occlusion: canvas("occlusion", [w / 2, h / 2], PAIR),
            clouds: half("clouds"),
            fog: half("fog"),
            lit: whole("lit"),
            composed: whole("composed"),
            history: [whole("history"), whole("history")],
            rain: whole("rain"),
            bloom,
        }
    }
}

impl Sized {
    /// Gives the memory back at once. A browser does not take back what is only let go of.
    fn destroy(&self) {
        let once =
            [&self.color, &self.shape, &self.glow, &self.motion, &self.depth, &self.raw_occlusion, &self.occlusion];
        let more = [&self.clouds, &self.fog, &self.lit, &self.composed, &self.rain];
        for view in once.into_iter().chain(more).chain(&self.history).chain(&self.bloom) {
            view.texture().destroy();
        }
    }
}

impl Chain {
    fn new(gpu: &Gpu, p: &Passes, f: &Fixed, size: [u32; 2]) -> Self {
        let sized = Sized::new(gpu, size);
        let s = &sized;
        // `odd` frames read what even ones have written, and the other way round
        let bind = |pass: &Pass, picture: [&TextureView; 2]| -> [BindGroup; 2] {
            [0, 1].map(|odd| {
                let view = |slot| match slot {
                    Depth => &s.depth,
                    Color => &s.color,
                    Shape => &s.shape,
                    Glow => &s.glow,
                    Motion => &s.motion,
                    Occlusion => &s.occlusion,
                    Clouds => &s.clouds,
                    SkyTable => &f.sky_table,
                    Panorama => &f.panorama,
                    Irradiance => &f.irradiance,
                    Shadows | InLight => &f.shadows,
                    Heights => &f.heights,
                    Picture => picture[odd],
                    History => &s.history[odd],
                    Fog => &s.fog,
                    Bloom => &s.bloom[0],
                    Exposure => &f.exposure[odd],
                    Rain => &s.rain,
                    Measured => &f.exposure[1 - odd],
                };
                let resource = |slot| match slot {
                    InLight => BindingResource::Sampler(&f.in_light),
                    _ => BindingResource::TextureView(view(slot)),
                };
                let resources: Vec<_> = pass.slots.iter().map(|&slot| (slot as u32, resource(slot))).collect();
                gpu.bind(pass.label, &pass.layout, &resources)
            })
        };
        let step = |pass: &Pass, picture: [&TextureView; 2], to: [&TextureView; 2]| Step {
            label: pass.label,
            pipeline: pass.pipeline.clone(),
            groups: bind(pass, picture),
            to: to.map(Clone::clone),
            adds: false,
        };
        let none = [&s.lit; 2]; // for passes that read no picture of another pass but those in slots of their own
        let simple = |pass: &Pass, to: &TextureView| step(pass, none, [to; 2]);
        let done = [&s.history[1], &s.history[0]];

        let mut glow = vec![step(&p.shrink_first, done, [&s.bloom[0]; 2])];
        glow.extend(s.bloom.windows(2).map(|b| step(&p.shrink_more, [&b[0]; 2], [&b[1]; 2])));
        let small = &s.bloom[2.min(s.bloom.len() - 1)];
        glow.push(step(&p.measure, [small; 2], [&f.exposure[1], &f.exposure[0]]));
        let grow = |b: &[TextureView]| Step { adds: true, ..step(&p.grow, [&b[1]; 2], [&b[0]; 2]) };
        glow.extend(s.bloom.windows(2).rev().map(grow));

        Self {
            sky: simple(&p.sky, &f.sky_table),
            panorama: simple(&p.panorama, &f.panorama_largest),
            irradiance: simple(&p.irradiance, &f.irradiance),
            light: vec![
                simple(&p.occlusion, &s.raw_occlusion),
                step(&p.smooth, [&s.raw_occlusion; 2], [&s.occlusion; 2]),
                simple(&p.clouds, &s.clouds),
                simple(&p.light, &s.lit),
                simple(&p.fog, &s.fog),
            ],
            fog: bind(&p.lay_fog, [&s.lit; 2]),
            panes: bind(&p.pane, none),
            lamps: bind(&p.lamp, none),
            steady: step(&p.steady, [&s.composed; 2], done),
            rain: bind(&p.rain, none),
            glow,
            print: bind(&p.print, done),
            sized,
        }
    }
}

/// What all passes of one frame need.
pub struct Context<'a> {
    pub gpu: &'a Gpu,
    /// The first group, which holds the frame.
    pub base: &'a BindGroup,
    /// 0 in even frames, 1 in odd ones.
    pub odd: usize,
}

impl Screen {
    pub fn new(gpu: &Gpu, layouts: &Layouts, format: TextureFormat, shadow_texels: u32, size: [u32; 2]) -> Self {
        let passes = Passes::new(gpu, layouts, format);
        let fixed = Fixed::new(gpu, &passes.shrink, shadow_texels);
        let chain = Chain::new(gpu, &passes, &fixed, size);
        Self { passes, fixed, chain }
    }

    /// Pictures of another size from now on.
    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        self.chain.sized.destroy();
        self.chain = Chain::new(gpu, &self.passes, &self.fixed, size);
    }

    /// Shadow maps of another size from now on.
    pub fn resize_shadows(&mut self, gpu: &Gpu, texels: u32) {
        self.fixed = Fixed::new(gpu, &self.passes.shrink, texels);
        self.resize(gpu, self.size());
    }

    pub fn size(&self) -> [u32; 2] {
        self.chain.sized.size
    }

    /// All pictures, for tests. `odd`: whether the next frame is an odd one.
    pub fn pictures(&self, odd: usize) -> Vec<(&'static str, &TextureView)> {
        let (f, s) = (&self.fixed, &self.chain.sized);
        vec![
            ("color", &s.color),
            ("shape", &s.shape),
            ("glow", &s.glow),
            ("motion", &s.motion),
            ("depth", &s.depth),
            ("heights", &f.heights),
            ("shadows", &f.shadows),
            ("sky table", &f.sky_table),
            ("panorama", &f.panorama),
            ("irradiance", &f.irradiance),
            ("raw occlusion", &s.raw_occlusion),
            ("occlusion", &s.occlusion),
            ("clouds", &s.clouds),
            ("lit", &s.lit),
            ("fog", &s.fog),
            ("composed", &s.composed),
            ("steady", &s.history[odd]),
            ("rain", &s.rain),
            ("bloom", &s.bloom[0]),
            ("exposure", &f.exposure[odd]),
        ]
    }

    pub fn shadow_map(&self, i: usize) -> &TextureView {
        &self.fixed.shadow_layers[i]
    }

    pub fn height_map(&self) -> &TextureView {
        &self.fixed.heights
    }

    /// The pass that solid things are drawn in: color, shape, glow, motion, depth.
    pub fn solids<'e>(&self, gpu: &Gpu, encoder: &'e mut CommandEncoder) -> RenderPass<'e> {
        let s = &self.chain.sized;
        let colors = [&s.color, &s.shape, &s.glow, &s.motion].map(|view| paint(view, false));
        gpu.draw(encoder, "solids", &colors, depths(&s.depth))
    }

    /// The colors of the sky, the panorama, and the light it gives.
    pub fn sky(&self, f: &Context, encoder: &mut CommandEncoder) {
        self.chain.sky.run(f, encoder);
        self.chain.panorama.run(f, encoder);
        for step in &self.fixed.panorama_sizes {
            step.run(&self.passes.shrink, encoder);
        }
        self.chain.irradiance.run(f, encoder);
    }

    /// Light on everything that has been drawn, and the fog between.
    pub fn light(&self, f: &Context, encoder: &mut CommandEncoder) {
        for step in &self.chain.light {
            step.run(f, encoder);
        }
    }

    /// Lays the fog over the city, then clear glass and lamps, which `panes` and `lamps` draw.
    pub fn compose(
        &self,
        f: &Context,
        encoder: &mut CommandEncoder,
        panes: impl FnOnce(&mut RenderPass),
        lamps: impl FnOnce(&mut RenderPass),
    ) {
        let s = &self.chain.sized;
        let pass = &mut f.gpu.draw(encoder, "compose", &[paint(&s.composed, false)], depths_as_they_are(&s.depth));
        pass.set_bind_group(0, f.base, &[]);
        pass.set_pipeline(&self.passes.lay_fog.pipeline);
        pass.set_bind_group(1, &self.chain.fog[f.odd], &[]);
        pass.draw(0..3, 0..1);
        pass.set_pipeline(&self.passes.pane.pipeline);
        pass.set_bind_group(1, &self.chain.panes[f.odd], &[]);
        panes(pass);
        pass.set_pipeline(&self.passes.lamp.pipeline);
        pass.set_bind_group(1, &self.chain.lamps[f.odd], &[]);
        lamps(pass);
    }

    /// From there to the finished picture: earlier frames, rain, glow, exposure, print. `rain`: how many drops or flakes, or none
    /// if the picture of them is still empty.
    pub fn finish(&self, f: &Context, encoder: &mut CommandEncoder, rain: Option<u32>, to: &TextureView) {
        let c = &self.chain;
        c.steady.run(f, encoder);
        if let Some(drops) = rain {
            let mut pass = f.gpu.draw(encoder, "rain", &[paint(&c.sized.rain, false)], None);
            if drops > 0 {
                pass.set_pipeline(&self.passes.rain.pipeline);
                pass.set_bind_group(0, f.base, &[]);
                pass.set_bind_group(1, &c.rain[f.odd], &[]);
                pass.draw(0..drops * 6, 0..1);
            }
        }
        for step in &c.glow {
            step.run(f, encoder);
        }
        let mut pass = f.gpu.draw(encoder, "print", &[paint(to, false)], None);
        pass.set_pipeline(&self.passes.print.pipeline);
        pass.set_bind_group(0, f.base, &[]);
        pass.set_bind_group(1, &c.print[f.odd], &[]);
        pass.draw(0..3, 0..1);
    }
}

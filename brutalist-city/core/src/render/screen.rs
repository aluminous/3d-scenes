//! The passes over the whole picture, in the order in which they run, and the pictures they hand on to one another.

use super::bake::{Shrink, ShrinkStep};
use super::bounce::{Bounce, Bouncer};
use super::gpu::{
    ADD, BYTES, DEPTH, Gpu, Holds, LIGHT, Look, OVER, PAIR, all_mips, depths, depths_as_they_are, depths_so_far, paint,
    part, target, wgsl,
};
use super::petals::{FOUNTAIN_CORNERS, FROM_A_TREE};
use super::rays::{Rays, Traced};
use super::shadows::HeightMap;
use super::solid::{CORNER, INSTANCE};
use metalfx::{Seen, Shot, Temporal};
use std::ops::Range;
use wgpu::*;

/// Lamps that can be lit at a time, those of cars among them.
pub const MOST_LAMPS: usize = 400;
/// Pixels across a tile of the picture, which has a bit for each lamp, and the numbers of 32 bits that takes.
pub const TILE: u32 = 32;
pub const TILE_WORDS: usize = MOST_LAMPS.div_ceil(32);
const TILE_BYTES: u64 = TILE_WORDS as u64 * 4;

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
    Lamps,
    LampsOfTiles,
    FoundLamps,
    Bounced,
    // from here on only for passes that trace rays
    Scene,
    Sides,
    Members,
    Sheets,
    LampsAlong,
    AroundBefore,
    KnownBefore,
    // and this one only for GSR 2
    Ways,
}
use Slot::*;

impl Slot {
    fn kind(self) -> Holds {
        match self {
            Depth | Heights => Holds::Depth,
            Shadows => Holds::DepthLayers,
            InLight => Holds::Compare,
            Lamps | LampsOfTiles | Sides | Members | LampsAlong => Holds::List,
            FoundLamps => Holds::Fill,
            Bounced => Holds::Space,
            Scene => Holds::Scene,
            Sheets => Holds::Layers,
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

/// Finds the lamps that matter to each tile of the picture.
struct Finder {
    pipeline: ComputePipeline,
    layout: BindGroupLayout,
}

impl Finder {
    const SLOTS: &[Slot] = &[Depth, Lamps, FoundLamps];
}

/// A pass that is ready to run: what it reads and where it writes, in even and in odd frames.
struct Step {
    label: &'static str,
    pipeline: RenderPipeline,
    groups: [BindGroup; 2],
    to: [Vec<TextureView>; 2],
    /// Adds to what is there.
    adds: bool,
}

impl Step {
    fn run(&self, f: &Context, encoder: &mut CommandEncoder) {
        let to: Vec<_> = self.to[f.odd].iter().map(|view| paint(view, self.adds)).collect();
        let mut pass = f.gpu.draw(encoder, self.label, &to, None);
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
    lamps: Buffer,
    bounce: Bounce,
}

/// How large the pictures of a frame are, in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sizes {
    /// Everything up to the light and the fog.
    pub drawn: [u32; 2],
    /// What is put together out of several frames, and all that comes after it. Never smaller.
    pub kept: [u32; 2],
}

/// Pictures whose size depends on that of the screen: as many pixels as are drawn or half as many, except for the last ones.
struct Sized {
    sizes: Sizes,
    color: TextureView,
    shape: TextureView,
    glow: TextureView,
    motion: TextureView,
    depth: TextureView,
    /// Dark corners, as they are found and smoothed.
    raw_occlusion: TextureView,
    occlusion: TextureView,
    /// If rays find these: the light from all sides as well, and how much that is worth. Of this frame and the one before.
    around: Option<[[TextureView; 2]; 2]>,
    clouds: TextureView,
    fog: TextureView,
    /// The city with its light and the fog.
    composed: TextureView,
    /// For GSR 2: how far everything has come since the frame before.
    ways: Option<TextureView>,
    /// If MetalFX makes the finished picture: that keeps the earlier frames by itself, and both of these are one.
    scaler: Option<Temporal>,
    /// Finished pictures of this frame and the one before.
    history: [TextureView; 2],
    rain: TextureView,
    bloom: Vec<TextureView>,
    /// Which lamps matter to which tile of the picture, and how many tiles there are.
    lamps_of_tiles: Buffer,
    tiles: [u32; 2],
}

/// All that is needed for the passes over the whole picture.
pub struct Screen {
    passes: Passes,
    fixed: Fixed,
    chain: Chain,
    /// What rays meet, if the card can trace any and shall.
    pub rays: Option<Rays>,
}

/// The passes, tied to pictures of a certain size.
struct Chain {
    sized: Sized,
    sky: Step,
    panorama: Step,
    irradiance: Step,
    /// What has to be known before the light falls on everything.
    prepare: Vec<Step>,
    /// Which lamps matter where.
    lamps: BindGroup,
    /// Light, fog and clear glass, which share a pass.
    light: [BindGroup; 2],
    fog: [BindGroup; 2],
    panes: [BindGroup; 2],
    /// What puts the frames together.
    steady: Vec<Step>,
    rain: [BindGroup; 2],
    petals: [BindGroup; 2],
    fountains: [BindGroup; 2],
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
    lamps: Finder,
    bounce: Bouncer,
    lay_fog: Pass,
    /// The same without any lamp: a shader that might trace a ray is slower even where it does not.
    lay_fog_alone: RenderPipeline,
    pane: Pass,
    /// If GSR 2 puts the frames together, this comes before it.
    ways: Option<Pass>,
    steady: Pass,
    rain: Pass,
    petals: Pass,
    fountains: Pass,
    shrink_first: Pass,
    shrink_more: Pass,
    grow: Pass,
    measure: Pass,
    print: Pass,
    shrink: Shrink,
    traced: Traced,
    /// Whether MetalFX takes the place of GSR 2, where it can.
    metalfx: bool,
}

/// Puts a shader together. `traces`: whether it asks what rays meet.
fn joined(traces: bool, parts: &[&str]) -> String {
    let first = if traces { wgsl!("ray_query") } else { "" };
    first.to_owned() + &parts.concat()
}

/// What a shader has to know about anything that a ray has met, and what it reads for that.
const MET: &str = wgsl!("panes" "side" "rays" "lamp" "shine" "met");
const MET_SLOTS: [Slot; 6] = [Scene, Sides, Members, Sheets, Lamps, LampsAlong];

/// The layouts of the first group, which holds the frame, and of the one with a view.
pub struct Layouts<'a> {
    pub base: &'a BindGroupLayout,
    pub view: &'a BindGroupLayout,
}

impl Passes {
    #[allow(clippy::too_many_arguments)] // everything comes together here
    fn new(
        gpu: &Gpu,
        layouts: &Layouts,
        format: TextureFormat,
        traced: Traced,
        baked: bool,
        gsr2: bool,
        metalfx: bool,
    ) -> Self {
        let layout_for = |stage, label, slots: &[Slot]| {
            let kinds: Vec<_> = slots.iter().map(|s| (*s as u32, s.kind())).collect();
            gpu.layout(label, stage, &kinds)
        };
        let layout = |label, slots: &[Slot]| layout_for(ShaderStages::FRAGMENT, label, slots);
        let to_all = |label, module: &ShaderModule, entry, targets: &[ColorTargetState], slots: &'static [Slot]| {
            let layout = layout(label, slots);
            let look = Look::new(label, module, "full", Some(entry));
            let pipeline = gpu.pipeline(&Look { layouts: &[layouts.base, &layout], targets, ..look });
            Pass { label, pipeline, layout, slots }
        };
        let full = |label, module: &ShaderModule, entry, to: ColorTargetState, slots| {
            to_all(label, module, entry, &[to], slots)
        };
        let light = target(LIGHT, None);
        let one = |label, source, entry, slots| full(label, &gpu.module(label, source), entry, light.clone(), slots);

        let around = gpu.module("around", wgsl!("common" "frame" "full" "screen" "around" "sky" "panorama"));
        let [occlusion, smooth] = if traced.sky {
            const SLOTS: &[Slot] = &[
                Depth,
                Shape,
                Motion,
                Panorama,
                Irradiance,
                Shadows,
                InLight,
                Heights,
                Bounced,
                Scene,
                Sides,
                Members,
                Sheets,
                Lamps,
                LampsAlong,
                AroundBefore,
                KnownBefore,
            ];
            let parts = wgsl!("common" "frame" "full" "noise" "screen" "around" "shadow" "height" "bounce_grid");
            let source = joined(true, &[parts, MET, wgsl!("all_round_rays")]);
            let module = gpu.module("light from all sides", &source);
            let both = [light.clone(), target(PAIR, None)];
            [
                to_all("light from all sides", &module, "paint_around", &both, SLOTS),
                full("smooth light", &module, "smooth_around", light.clone(), &[Depth, Shape, Picture]),
            ]
        } else {
            let module = gpu.module("occlusion", wgsl!("common" "frame" "full" "screen" "occlusion"));
            [
                full("occlusion", &module, "paint_occlusion", target(PAIR, None), &[Depth, Shape]),
                full("smooth occlusion", &module, "smooth_occlusion", target(PAIR, None), &[Picture]),
            ]
        };
        let fog_parts =
            wgsl!("common" "frame" "full" "screen" "sky" "shadow" "height" "fog_density" "lamp" "lamp_light" "fog");
        let fog = gpu.module("fog", &joined(false, &[fog_parts, wgsl!("lamp_guess")]));
        let bloom = gpu.module("bloom", wgsl!("common" "frame" "full" "screen" "bloom"));

        // light, fog and clear glass go into the same picture in one pass, so all have to know about its depth
        let on_top = |look: Look| gpu.pipeline(&Look { depth: Some(false), ..look });
        let layer = |label, module: &ShaderModule, entry, blend, slots: &'static [Slot]| {
            let layout = layout(label, slots);
            let look = Look::new(label, module, "full", Some(entry));
            let look = Look { layouts: &[layouts.base, &layout], targets: &[target(LIGHT, blend)], ..look };
            let pipeline = on_top(Look { depth_compare: CompareFunction::Always, ..look });
            Pass { label, pipeline, layout, slots }
        };
        let lit = {
            const SLOTS: &[Slot] = &[
                Depth, Color, Shape, Glow, Occlusion, Clouds, SkyTable, Panorama, Irradiance, Shadows, InLight,
                Heights, History, Bounced, Scene, Sides, Members, Sheets, Lamps, LampsAlong,
            ];
            let parts = wgsl!(
                "common" "frame" "full" "noise" "screen" "around" "sky" "shadow" "height" "fog_density" "bounce_grid" "light"
            );
            let [met, mirror] =
                if traced.mirrors { [MET, wgsl!("mirror_traced")] } else { ["", wgsl!("mirror_guess")] };
            let all_round = if traced.sky {
                wgsl!("all_round_traced")
            } else if baked {
                wgsl!("baked_share" "all_round_baked")
            } else {
                wgsl!("all_round_guess")
            };
            let module = gpu.module("light", &joined(traced.mirrors, &[parts, met, mirror, all_round]));
            let slots = if traced.mirrors { SLOTS } else { &SLOTS[..SLOTS.len() - MET_SLOTS.len()] };
            layer("light", &module, "paint_light", None, slots)
        };
        let (lay_fog, lay_fog_alone) = {
            const SLOTS: &[Slot] = &[Depth, Color, Shape, Fog, Lamps, LampsOfTiles, Scene, Sides, Members, Sheets];
            let slots = if traced.lamps { SLOTS } else { &SLOTS[..6] };
            let alone = layer("lay fog", &fog, "lay_fog", Some(OVER), slots);
            let pipeline = alone.pipeline.clone();
            let with_shadows = traced.lamps.then(|| {
                let source = joined(true, &[fog_parts, wgsl!("side" "rays" "lamp_traced")]);
                layer("lay fog and shadows", &gpu.module("fog and shadows", &source), "lay_fog", Some(OVER), slots)
            });
            (with_shadows.unwrap_or(alone), pipeline)
        };
        let lamps = {
            let layout = layout_for(ShaderStages::COMPUTE, "lamps", Finder::SLOTS);
            let module = gpu.module("lamps", wgsl!("common" "frame" "screen" "lamp" "lamp_tiles"));
            Finder { pipeline: gpu.worker("lamps", &module, "find_lamps", &[layouts.base, &layout]), layout }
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
        // these know in the vertex shader how much light falls on them
        let in_the_air = |label, source, vertex, fragment| {
            let slots: &[Slot] = &[Depth, Irradiance, Shadows, InLight];
            let layout = layout_for(ShaderStages::VERTEX_FRAGMENT, label, slots);
            let module = gpu.module(label, source);
            let pipeline = gpu.pipeline(&Look {
                layouts: &[layouts.base, &layout],
                buffers: &[INSTANCE],
                targets: &[target(LIGHT, Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING))],
                ..Look::new(label, &module, vertex, Some(fragment))
            });
            Pass { label, pipeline, layout, slots }
        };
        let petals = wgsl!("common" "frame" "screen" "around" "shadow" "petals" "petals_air");
        let petals = in_the_air("petals", petals, "falling_petal", "paint_petal");
        let fountains = wgsl!("common" "frame" "noise" "screen" "around" "shadow" "fountain");
        let fountains = in_the_air("fountains", fountains, "fountain_water", "paint_water");
        let (ways, steady) = if gsr2 {
            let module = gpu.module("GSR 2", wgsl!("common" "frame" "full" "screen" "past" "gsr2"));
            let slots = &[Picture, History, Exposure, Ways];
            (
                Some(full("ways", &module, "find_ways", light.clone(), &[Depth, Motion])),
                full("GSR 2", &module, "paint_gsr2", light.clone(), slots),
            )
        } else {
            let source = wgsl!("common" "frame" "full" "screen" "past" "steady");
            (None, one("steady", source, "paint_steady", &[Depth, Motion, Picture, History]))
        };

        Self {
            sky: one("sky", wgsl!("common" "frame" "full" "sky_table"), "paint_sky_table", &[]),
            panorama: full("panorama", &around, "paint_panorama", light.clone(), &[SkyTable]),
            irradiance: full("irradiance", &around, "paint_irradiance", light.clone(), &[Panorama]),
            occlusion,
            smooth,
            clouds: one(
                "clouds",
                wgsl!("common" "frame" "full" "screen" "sky" "cloud_layer"),
                "paint_clouds",
                &[Depth],
            ),
            light: lit,
            fog: full("fog", &fog, "paint_fog", light.clone(), &[Depth, SkyTable, Shadows, InLight, Heights]),
            lamps,
            bounce: Bouncer::new(gpu, layouts.base, traced.bounce),
            lay_fog,
            lay_fog_alone,
            pane,
            ways,
            steady,
            rain,
            petals,
            fountains,
            shrink_first: full("bloom", &bloom, "shrink_first", light.clone(), &[Picture]),
            shrink_more: full("bloom", &bloom, "shrink_more", light.clone(), &[Picture]),
            grow: full("bloom up", &bloom, "grow", target(LIGHT, Some(ADD)), &[Picture]),
            measure: full("exposure", &bloom, "measure", light.clone(), &[Picture, Exposure]),
            print: full(
                "print",
                &gpu.module("print", &(metalfx::brighter(format) + wgsl!("common" "frame" "full" "screen" "print"))),
                "print",
                target(format, None),
                &[Picture, Bloom, Measured, Rain],
            ),
            shrink: Shrink::new(gpu, LIGHT),
            traced,
            metalfx: gsr2 && metalfx && metalfx::can(&gpu.device),
        }
    }
}

impl Fixed {
    fn new(gpu: &Gpu, passes: &Passes, rays: Option<&Rays>, shadow_texels: u32) -> Self {
        let view = |t: Texture| t.create_view(&Default::default());
        let light = |label, w, h| view(gpu.canvas(label, [w, h, 1], LIGHT, 1));
        let shadows = gpu.canvas("shadows", [shadow_texels, shadow_texels, 4], DEPTH, 1);
        let panorama = gpu.canvas("panorama", [256, 128, 1], LIGHT, all_mips([256, 128]));
        let texels = HeightMap::TEXELS;
        let heights = view(gpu.canvas("heights", [texels, texels, 1], DEPTH, 1));
        let shadow_layers = std::array::from_fn(|i| part(&shadows, i as u32, 0));
        let shadows = view(shadows);
        let in_light = gpu.device.create_sampler(&SamplerDescriptor {
            label: Some("in light"),
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            compare: Some(CompareFunction::LessEqual),
            ..Default::default()
        });
        Self {
            bounce: Bounce::new(gpu, &passes.bounce, rays, [&shadows, &heights], &in_light),
            shadow_layers,
            shadows,
            in_light,
            heights,
            sky_table: light("sky table", 256, 96),
            panorama_largest: part(&panorama, 0, 0),
            panorama_sizes: passes.shrink.steps(gpu, &panorama, 0),
            panorama: view(panorama),
            irradiance: light("irradiance", 32, 16),
            exposure: std::array::from_fn(|_| light("exposure", 1, 1)),
            lamps: gpu.buffer("lamps", BufferUsages::STORAGE, MOST_LAMPS as u64 * 32),
        }
    }
}

impl Sized {
    fn new(gpu: &Gpu, sizes: Sizes, passes: &Passes) -> Self {
        let ([w, h], kept) = (sizes.drawn, sizes.kept);
        let canvas = |label, [w, h]: [u32; 2], format| {
            gpu.canvas(label, [w.max(1), h.max(1), 1], format, 1).create_view(&Default::default())
        };
        let whole = |label| canvas(label, [w, h], LIGHT);
        let half = |label| canvas(label, [w / 2, h / 2], LIGHT);
        let mut bloom = Vec::new();
        let mut size = kept.map(|v| v / 2);
        while bloom.is_empty() || (bloom.len() < 6 && size[1] > 6) {
            bloom.push(canvas("bloom", size, LIGHT));
            size = size.map(|v| v / 2);
        }
        let tiles = [w, h].map(|v| v.div_ceil(TILE));
        let composed = whole("composed");
        let depth = canvas("depth", [w, h], DEPTH);
        let ways = passes.ways.is_some().then(|| whole("ways"));
        let scaled = ways.as_ref().filter(|_| passes.metalfx).and_then(|ways| {
            let seen =
                Seen { color: composed.texture(), depth: depth.texture(), near_is_large: false, ways: ways.texture() };
            let to = gpu.texture("history", [kept[0].max(1), kept[1].max(1), 1], LIGHT, 1, metalfx::OUTPUT);
            let scaler = Temporal::new(&gpu.device, &gpu.queue, seen, &to)?;
            Some((scaler, to.create_view(&Default::default())))
        });
        let (scaler, finished) = scaled.unzip();
        Self {
            sizes,
            tiles,
            lamps_of_tiles: gpu.buffer(
                "lamps of tiles",
                BufferUsages::STORAGE,
                u64::from(tiles[0] * tiles[1]) * TILE_BYTES,
            ),
            color: canvas("color", [w, h], BYTES),
            shape: whole("shape"),
            glow: whole("glow"),
            motion: canvas("motion", [w, h], PAIR),
            depth,
            raw_occlusion: canvas("raw occlusion", [w / 2, h / 2], PAIR),
            occlusion: canvas("occlusion", [w / 2, h / 2], if passes.traced.sky { LIGHT } else { PAIR }),
            around: passes.traced.sky.then(|| {
                std::array::from_fn(|_| [half("light from all sides"), canvas("known", [w / 2, h / 2], PAIR)])
            }),
            clouds: half("clouds"),
            fog: half("fog"),
            composed,
            ways,
            scaler,
            history: std::array::from_fn(|_| finished.clone().unwrap_or_else(|| canvas("history", kept, LIGHT))),
            rain: whole("rain"),
            bloom,
        }
    }
}

impl Sized {
    /// Gives the memory of all but the finished pictures back at once. A browser does not take back what is only let go of.
    fn destroy(&self) {
        let once =
            [&self.color, &self.shape, &self.glow, &self.motion, &self.depth, &self.raw_occlusion, &self.occlusion];
        let more = [&self.clouds, &self.fog, &self.composed, &self.rain];
        let some = self.ways.iter().chain(self.around.iter().flatten().flatten());
        for view in once.into_iter().chain(more).chain(&self.bloom).chain(some) {
            view.texture().destroy();
        }
        self.lamps_of_tiles.destroy();
    }
}

impl Chain {
    fn new(gpu: &Gpu, p: &Passes, f: &Fixed, rays: Option<&Rays>, sizes: Sizes) -> Self {
        let sized = Sized::new(gpu, sizes, p);
        let s = &sized;
        // `odd` frames read what even ones have written, and the other way round
        let bind_slots =
            |label, layout: &BindGroupLayout, slots: &[Slot], picture: [&TextureView; 2]| -> [BindGroup; 2] {
                [0, 1].map(|odd| {
                    let view = BindingResource::TextureView;
                    let rays = || rays.expect("a card that traces rays for a pass that needs some");
                    let before = |i| &s.around.as_ref().expect("a pass that finds light from all sides")[1 - odd][i];
                    let resource = |slot| match slot {
                        Depth => view(&s.depth),
                        Color => view(&s.color),
                        Shape => view(&s.shape),
                        Glow => view(&s.glow),
                        Motion => view(&s.motion),
                        Occlusion => view(&s.occlusion),
                        Clouds => view(&s.clouds),
                        SkyTable => view(&f.sky_table),
                        Panorama => view(&f.panorama),
                        Irradiance => view(&f.irradiance),
                        Shadows => view(&f.shadows),
                        InLight => BindingResource::Sampler(&f.in_light),
                        Heights => view(&f.heights),
                        Picture => view(picture[odd]),
                        History => view(&s.history[odd]),
                        Fog => view(&s.fog),
                        Bloom => view(&s.bloom[0]),
                        Exposure => view(&f.exposure[odd]),
                        Rain => view(&s.rain),
                        Measured => view(&f.exposure[1 - odd]),
                        Lamps => f.lamps.as_entire_binding(),
                        LampsOfTiles | FoundLamps => s.lamps_of_tiles.as_entire_binding(),
                        Bounced => view(&f.bounce.view),
                        Scene => rays().scene.as_binding(),
                        Sides => rays().sides.as_entire_binding(),
                        Members => rays().members.as_entire_binding(),
                        Sheets => view(&rays().sheets),
                        LampsAlong => rays().lamps.as_entire_binding(),
                        AroundBefore => view(before(0)),
                        KnownBefore => view(before(1)),
                        Ways => view(s.ways.as_ref().expect("a picture for GSR 2")),
                    };
                    let resources: Vec<_> = slots.iter().map(|&slot| (slot as u32, resource(slot))).collect();
                    gpu.bind(label, layout, &resources)
                })
            };
        let bind = |pass: &Pass, picture: [&TextureView; 2]| bind_slots(pass.label, &pass.layout, pass.slots, picture);
        let step = |pass: &Pass, picture: [&TextureView; 2], to: [&TextureView; 2]| Step {
            label: pass.label,
            pipeline: pass.pipeline.clone(),
            groups: bind(pass, picture),
            to: to.map(|view| vec![view.clone()]),
            adds: false,
        };
        let none = [&s.composed; 2]; // for passes that read no picture of another pass but those in slots of their own
        let simple = |pass: &Pass, to: &TextureView| step(pass, none, [to; 2]);
        let done = [&s.history[1], &s.history[0]];

        let mut glow = vec![step(&p.shrink_first, done, [&s.bloom[0]; 2])];
        glow.extend(s.bloom.windows(2).map(|b| step(&p.shrink_more, [&b[0]; 2], [&b[1]; 2])));
        let small = &s.bloom[2.min(s.bloom.len() - 1)];
        glow.push(step(&p.measure, [small; 2], [&f.exposure[1], &f.exposure[0]]));
        let grow = |b: &[TextureView]| Step { adds: true, ..step(&p.grow, [&b[1]; 2], [&b[0]; 2]) };
        glow.extend(s.bloom.windows(2).rev().map(grow));

        let [occlusion, smooth] = match &s.around {
            Some(around) => {
                let find = Step { to: around.clone().map(Vec::from), ..simple(&p.occlusion, &s.occlusion) };
                [find, step(&p.smooth, [&around[0][0], &around[1][0]], [&s.occlusion; 2])]
            }
            None => [simple(&p.occlusion, &s.raw_occlusion), step(&p.smooth, [&s.raw_occlusion; 2], [&s.occlusion; 2])],
        };

        Self {
            sky: simple(&p.sky, &f.sky_table),
            panorama: simple(&p.panorama, &f.panorama_largest),
            irradiance: simple(&p.irradiance, &f.irradiance),
            prepare: vec![occlusion, smooth, simple(&p.clouds, &s.clouds), simple(&p.fog, &s.fog)],
            lamps: bind_slots("lamps", &p.lamps.layout, Finder::SLOTS, none)[0].clone(),
            light: bind(&p.light, none),
            fog: bind(&p.lay_fog, none),
            panes: bind(&p.pane, none),
            steady: {
                let ways = p.ways.iter().zip(&s.ways).map(|(pass, to)| simple(pass, to));
                ways.chain([step(&p.steady, [&s.composed; 2], done)]).collect()
            },
            rain: bind(&p.rain, none),
            petals: bind(&p.petals, none),
            fountains: bind(&p.fountains, none),
            glow,
            print: bind(&p.print, done),
            sized,
        }
    }
}

/// What is in the air close to the camera.
pub struct Air<'a> {
    /// Drops or flakes.
    pub drops: u32,
    /// Trees that petals or leaves fall from, among all instances. `share`: how many of these to draw, of 1.
    pub trees: Range<u32>,
    pub fountains: Range<u32>,
    pub instances: &'a Buffer,
    pub share: f64,
}

impl Air<'_> {
    pub fn is_clear(&self) -> bool {
        self.drops == 0 && self.trees.is_empty() && self.fountains.is_empty()
    }
}

/// What all passes of one frame need.
pub struct Context<'a> {
    pub gpu: &'a Gpu,
    /// The first group, which holds the frame.
    pub base: &'a BindGroup,
    /// 0 in even frames, 1 in odd ones.
    pub odd: usize,
    /// Whether the camera sees the light of any lamp.
    pub lamps: bool,
    /// How far beside the middle of its pixels this frame is taken, in pixels, and whether earlier ones are of no use to it.
    pub jitter: [f32; 2],
    pub restart: bool,
}

impl Screen {
    /// `rays`: what these meet and what for, on a card that can trace them. `baked`: whether the city knows its light, see baked.rs. `gsr2`: whether that puts the frames together, and
    /// `metalfx`: whether MetalFX does in its place.
    #[allow(clippy::too_many_arguments)] // everything comes together here
    pub fn new(
        gpu: &Gpu,
        layouts: &Layouts,
        format: TextureFormat,
        shadow_texels: u32,
        sizes: Sizes,
        rays: Option<(Rays, Traced)>,
        baked: bool,
        gsr2: bool,
        metalfx: bool,
    ) -> Self {
        let (rays, traced) = rays.unzip();
        let passes = Passes::new(gpu, layouts, format, traced.unwrap_or(Traced::NONE), baked, gsr2, metalfx);
        let fixed = Fixed::new(gpu, &passes, rays.as_ref(), shadow_texels);
        let chain = Chain::new(gpu, &passes, &fixed, rays.as_ref(), sizes);
        Self { passes, fixed, chain, rays }
    }

    /// Pictures of another size from now on. `go_on`: with what is on the finished ones.
    pub fn resize(&mut self, gpu: &Gpu, sizes: Sizes, go_on: bool) {
        self.chain.sized.destroy();
        let old = self.chain.sized.history.clone();
        self.chain = Chain::new(gpu, &self.passes, &self.fixed, self.rays.as_ref(), sizes);
        if go_on {
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            for (from, to) in old.iter().zip(&self.chain.sized.history) {
                self.passes.shrink.step(gpu, from, to.clone()).run(&self.passes.shrink, &mut encoder);
            }
            gpu.queue.submit([encoder.finish()]);
        }
        for view in old {
            view.texture().destroy();
        }
    }

    /// Shadow maps of another size from now on.
    pub fn resize_shadows(&mut self, gpu: &Gpu, texels: u32) {
        self.fixed = Fixed::new(gpu, &self.passes, self.rays.as_ref(), texels);
        self.resize(gpu, self.sizes(), false);
    }

    pub fn sizes(&self) -> Sizes {
        self.chain.sized.sizes
    }

    /// All pictures, for tests. `odd`: whether the next frame is an odd one.
    pub fn pictures(&self, odd: usize) -> Vec<(&'static str, &TextureView)> {
        let (f, s) = (&self.fixed, &self.chain.sized);
        let found = s.around.iter().flat_map(|around| &around[1 - odd]);
        let mut all = vec![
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
            ("fog", &s.fog),
            ("composed", &s.composed),
            ("steady", &s.history[odd]),
            ("rain", &s.rain),
            ("bloom", &s.bloom[0]),
            ("exposure", &f.exposure[odd]),
        ];
        all.extend(["light from all sides", "known"].into_iter().zip(found));
        all.extend(s.ways.iter().map(|ways| ("ways", ways)));
        all
    }

    pub fn shadow_map(&self, i: usize) -> &TextureView {
        &self.fixed.shadow_layers[i]
    }

    pub fn height_map(&self) -> &TextureView {
        &self.fixed.heights
    }

    /// How far away everything solid is.
    pub fn depth(&self) -> &TextureView {
        &self.chain.sized.depth
    }

    /// The pass before the one for solid things, for the depth of some of them.
    pub fn first<'e>(&self, gpu: &Gpu, encoder: &'e mut CommandEncoder, count: Option<&QuerySet>) -> RenderPass<'e> {
        gpu.draw_and_count(encoder, "depth first", &[], depths(self.depth()), count)
    }

    /// The pass that solid things are drawn in: color, shape, glow, motion, and depth where it is not there yet.
    pub fn solids<'e>(&self, gpu: &Gpu, encoder: &'e mut CommandEncoder, count: Option<&QuerySet>) -> RenderPass<'e> {
        let s = &self.chain.sized;
        let colors = [&s.color, &s.shape, &s.glow, &s.motion].map(|view| paint(view, false));
        gpu.draw_and_count(encoder, "solids", &colors, depths_so_far(&s.depth), count)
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

    /// The light that the street throws back: see [`Bounce`].
    pub fn bounce(&mut self) -> &mut Bounce {
        &mut self.fixed.bounce
    }

    pub fn throw_back(&self, f: &Context, encoder: &mut CommandEncoder) {
        self.fixed.bounce.run(f.gpu, &self.passes.bounce, f.base, encoder);
    }

    /// Dark corners, clouds and fog, all at half size.
    pub fn prepare(&self, f: &Context, encoder: &mut CommandEncoder) {
        for step in &self.chain.prepare {
            step.run(f, encoder);
        }
    }

    /// Where the lamps have to be written, `lamps` in shaders/lamp.wgsl.
    pub fn lamps(&self) -> &Buffer {
        &self.fixed.lamps
    }

    /// Finds out which lamps matter where. Not needed if there are none.
    pub fn find_lamps(&self, f: &Context, encoder: &mut CommandEncoder) {
        let mut pass = f.gpu.work(encoder, "lamps");
        pass.set_pipeline(&self.passes.lamps.pipeline);
        pass.set_bind_group(0, f.base, &[]);
        pass.set_bind_group(1, &self.chain.lamps, &[]);
        let [across, up] = self.chain.sized.tiles;
        pass.dispatch_workgroups(across, up, 1);
    }

    /// Light on everything that has been drawn, over it the fog and the lamps, then clear glass, which `panes` draws. As one
    /// pass, a phone can do this without moving the picture out of its fastest memory.
    pub fn compose(&self, f: &Context, encoder: &mut CommandEncoder, panes: impl FnOnce(&mut RenderPass)) {
        let (p, c) = (&self.passes, &self.chain);
        let to = &[paint(&c.sized.composed, false)];
        let pass = &mut f.gpu.draw(encoder, "compose", to, depths_as_they_are(&c.sized.depth));
        pass.set_bind_group(0, f.base, &[]);
        let lay_fog = if f.lamps { &p.lay_fog.pipeline } else { &p.lay_fog_alone };
        for (pipeline, group) in [(&p.light.pipeline, &c.light), (lay_fog, &c.fog)] {
            pass.set_pipeline(pipeline);
            pass.set_bind_group(1, &group[f.odd], &[]);
            pass.draw(0..3, 0..1);
        }
        pass.set_pipeline(&p.pane.pipeline);
        pass.set_bind_group(1, &c.panes[f.odd], &[]);
        panes(pass);
    }

    /// From there to the finished picture: earlier frames, rain, glow, exposure, print. `air`: none if there is nothing in it,
    /// and was nothing in the frame before.
    pub fn finish(&self, f: &Context, encoder: &mut CommandEncoder, air: Option<Air>, to: &TextureView) {
        let c = &self.chain;
        // the last of these puts the frames together, unless MetalFX does
        let ours = c.steady.len() - usize::from(c.sized.scaler.is_some());
        for step in &c.steady[..ours] {
            step.run(f, encoder);
        }
        if let Some(scaler) = &c.sized.scaler {
            let way = c.sized.sizes.drawn.map(|n| -(n as f32));
            scaler.run(&f.gpu.device, &f.gpu.queue, encoder, Shot { shift: f.jitter, way, fresh: f.restart });
        }
        if let Some(air) = air {
            let mut pass = f.gpu.draw(encoder, "rain", &[paint(&c.sized.rain, false)], None);
            pass.set_bind_group(0, f.base, &[]);
            pass.set_vertex_buffer(0, air.instances.slice(..));
            if !air.fountains.is_empty() {
                pass.set_pipeline(&self.passes.fountains.pipeline);
                pass.set_bind_group(1, &c.fountains[f.odd], &[]);
                pass.draw(0..FOUNTAIN_CORNERS, air.fountains);
            }
            if !air.trees.is_empty() {
                pass.set_pipeline(&self.passes.petals.pipeline);
                pass.set_bind_group(1, &c.petals[f.odd], &[]);
                pass.draw(0..(f64::from(FROM_A_TREE) * air.share) as u32 * 6, air.trees);
            }
            if air.drops > 0 {
                pass.set_pipeline(&self.passes.rain.pipeline);
                pass.set_bind_group(1, &c.rain[f.odd], &[]);
                pass.draw(0..air.drops * 6, 0..1);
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

//! Draws the scene. Runs the passes in order: waves, foam, shadows, light under water, things as seen through the water,
//! the scene itself, its glow, and the finished picture.

mod frame;
mod gpu;
mod shoal;
mod things;
mod waves;

use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use half::f16;
use wgpu::*;

use self::frame::{Frame, Lie, Part, STEP, Sizes};
pub use self::gpu::Chip;
use self::gpu::*;
use self::things::{Things, Way};
use self::waves::Waves;
use crate::Quality;
use crate::camera::View;
use crate::cubes::Cube;
use crate::math::V3;
use crate::ocean::{COARSE, HALF};
use crate::quality::Fineness;
use crate::spray::MOST;
use crate::terrain::Baked;
use crate::things::Kind;
use crate::world::World;
use crate::yacht::{Field, Yacht};

const COLOUR: TextureFormat = TextureFormat::Rgba16Float;
const FAR: TextureFormat = TextureFormat::Rg16Float;
const LIGHT: TextureFormat = TextureFormat::R16Float;
const PAINT: TextureFormat = TextureFormat::Rgba8Unorm;
const NUMBER: TextureFormat = TextureFormat::R8Uint;

/// The water and the ground, wherever there is something for each of them.
const SHELLS: [&str; 2] = ["water_mesh", "block_mesh"];

const SUM: BlendComponent = BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::One, operation: BlendOperation::Add };
const ADDED: Option<BlendState> = Some(BlendState { color: SUM, alpha: SUM });

// Pictures of the things: through the cut faces, through a flat surface from above, and mirrored by it
const SIDES: usize = 0;
const TOP: usize = 1;
const MIRROR: usize = 2;
// Ways of looking at them: from the sun for shadows in the air and in the water, straight, mirrored, and through a side of
// the water
const CAST: u32 = 0;
const SUNK: u32 = 1;
const STRAIGHT: u32 = 2;
const MIRRORED: u32 = 3;
const FROM_TOP: u32 = 4;
const FROM_X: u32 = 5;
const FROM_Z: u32 = 6;

/// One corner of the yacht.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Corner {
    place: [f32; 3],
    normal: [f32; 3],
    paint: u32,
}

/// See its namesake in finish.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Finish {
    fade: f32,
    number: u32,
    _gap: [u32; 2],
}

#[derive(Clone)]
struct Mesh {
    index: Buffer,
    format: IndexFormat,
    count: u32,
}

struct Pipelines {
    foam: RenderPipeline,
    yacht_shadow: RenderPipeline,
    caustic: RenderPipeline,
    yacht: RenderPipeline,
    /// For things there are two of each: for closed shapes, whose back sides are left out, and for thin ones.
    thing_shadow: [RenderPipeline; 2],
    thing_in_water: [RenderPipeline; 2],
    thing_in_mirror: [RenderPipeline; 2],
    thing_in_air: [RenderPipeline; 2],
    /// For the water and for the ground: to find out what is where, to work out what it looks like, and to show that.
    side: [RenderPipeline; 2],
    work: [RenderPipeline; 2],
    show: [RenderPipeline; 2],
    backdrop: RenderPipeline,
    spray: RenderPipeline,
    glow_first: RenderPipeline,
    glow_down: RenderPipeline,
    glow_up: RenderPipeline,
    finish: RenderPipeline,
    keep: RenderPipeline,
}

/// What the shaders can look at.
struct Layouts {
    place: BindGroupLayout,
    maps: BindGroupLayout,
    block: BindGroupLayout,
    way: BindGroupLayout,
    kind: BindGroupLayout,
    finish: BindGroupLayout,
}

/// A cube, as the graphics chip keeps it.
pub struct Place {
    pub cube: &'static Cube,
    group: BindGroup,
    things: Option<Things>,
}

/// What the passes leave behind for each other.
struct Maps {
    waves: Waves,
    foam: [Map; 2],
    flow: TextureView,
    look_at_flow: BindGroup,
    caustics: Map,
    shadow: TextureView,
    /// Shadows of what stands out of the water, and of what is in it. They are made with the first cube that has any.
    others: Option<[TextureView; 2]>,
    /// Stand-ins for what is not there.
    no_picture: Map,
    no_shadow: TextureView,
}

/// The maps as the passes may see them, which cannot look at what they draw into: before there is light under water, before
/// there are shadows either, and with everything. There is one for each of the foam maps.
struct Groups {
    early: [BindGroup; 2],
    unlit: BindGroup,
    all: [BindGroup; 2],
}

/// All that depends on the size of the picture.
struct Canvas {
    size: [u32; 2],
    /// How many pixels the water and the ground are worked out for.
    worked: [u32; 2],
    /// Nothing was drawn yet.
    blank: bool,
    /// Several samples to a pixel, unless one will do.
    colour: Option<TextureView>,
    depth: TextureView,
    block: Block,
    scene: Map,
    glow: Vec<Map>,
    /// To look at the scene and at each of the glows.
    looks: Vec<BindGroup>,
    seen: Option<Seen>,
}
/// Which side of the block is in the middle of each pixel and how far away, and then what it looks like.
struct Block {
    sides: Map,
    depths: TextureView,
    look: Map,
    /// To look at the first two and at the things in the water, and at the last one.
    work: BindGroup,
    show: BindGroup,
}
/// Pictures of the things for the water to look up: their colour, and how far behind the surface they are. They only show the
/// part of the picture around the block.
struct Seen {
    size: [u32; 2],
    colour: Map,
    far: Map,
    /// Several samples to a pixel for both, and depths.
    parts: [Option<TextureView>; 2],
    depth: TextureView,
}

pub struct Renderer {
    gpu: Gpu,
    q: Fineness,
    pub field: Field,
    layouts: Layouts,
    pipelines: Pipelines,

    frame: Buffer,
    samplers: [Sampler; 3],
    noise: Map,
    sand: Map,
    boat_field: TextureView,
    maps: Maps,
    /// Which of the two foam maps is the latest.
    latest: usize,
    canvas: Canvas,
    groups: Groups,

    yacht: Buffer,
    hull: Mesh,
    block: Mesh,
    /// The same without its underside.
    water: Mesh,
    grid: Mesh,
    ways: Buffer,
    way: BindGroup,
    drops: Buffer,
    packed: Vec<[f32; 8]>,

    how: Buffer,
    old: Map,
    finish: BindGroup,
    drawn: u32,
}

/// The rows of a grid of n x n cells as triangles, with n + 1 corners to a row.
fn cells(n: u32) -> Vec<u32> {
    let cell = |a: u32| [a, a + n + 1, a + 1, a + 1, a + n + 1, a + n + 2];
    // In strips so narrow that a graphics chip still remembers the corners of the row before
    let strip = |k: u32| (0..n).flat_map(move |j| (k..n.min(k + 6)).flat_map(move |i| cell(j * (n + 1) + i)));
    (0..n).step_by(6).flat_map(strip).collect()
}
/// The top of the block and its four cut faces, see corner() in shell.wgsl. Its underside comes last.
fn block(n: u32) -> Vec<u32> {
    let strip = |face: u32| (n + 1) * (n + 1 + 2 * face);
    let step = |a: u32| [a, a + 1, a + 2, a + 2, a + 1, a + 3];
    let mut index = cells(n);
    index.extend((0..4).flat_map(|face| (0..n).flat_map(move |i| step(strip(face) + 2 * i))));
    index.extend(step(strip(4)));
    index
}

impl Mesh {
    fn new(gpu: &Gpu, index: &[u32]) -> Self {
        let count = index.len() as u32;
        let (index, format) = gpu.indices(index);
        Mesh { index, format, count }
    }
    fn draw(&self, pass: &mut RenderPass, pipeline: &RenderPipeline) {
        pass.set_pipeline(pipeline);
        pass.set_index_buffer(self.index.slice(..), self.format);
        pass.draw_indexed(0..self.count, 0, 0..1);
    }
}

impl Pipelines {
    fn new(gpu: &Gpu, layouts: &Layouts, code: &ShaderModule, finish: &ShaderModule, format: TextureFormat, samples: u32) -> Self {
        let Layouts { place, maps, block, way, kind, .. } = layouts;
        let own = gpu.pipeline_layout(&[place, maps]);
        let work = gpu.pipeline_layout(&[place, maps, block]);
        let look = gpu.pipeline_layout(&[place, maps, &gpu.picture]);
        let things = gpu.pipeline_layout(&[place, maps, way, kind]);
        let single = gpu.pipeline_layout(&[&gpu.picture]);
        let last = gpu.pipeline_layout(&[&gpu.picture, &layouts.finish]);
        let hull = [Some(VertexBufferLayout { array_stride: size_of::<Corner>() as u64, step_mode: VertexStepMode::Vertex, attributes: &vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Uint32] })];
        let drops = [Some(VertexBufferLayout { array_stride: 32, step_mode: VertexStepMode::Instance, attributes: &vertex_attr_array![0 => Float32x4, 1 => Float32x4] })];

        let flat = screen(&own, code);
        let scene = Recipe { into: &[COLOUR], depth: Some(true), samples, ..flat };
        let shadow = Recipe { depth: Some(true), ..flat };
        let thing = Recipe { layout: &things, mesh: "thing_mesh", buffers: &things::BUFFERS, ..scene };
        let both = |recipe, hidden| [Some(hidden), None].map(|hidden| gpu.pipeline(Recipe { hidden, ..recipe }));
        let glow = Recipe { into: &[COLOUR], ..screen(&single, finish) };
        let done = Recipe { paint: Some("finish"), ..screen(&last, finish) };
        Pipelines {
            foam: gpu.pipeline(Recipe { layout: &look, paint: Some("foam"), into: &[COLOUR], ..flat }),
            yacht_shadow: gpu.pipeline(Recipe { mesh: "yacht_shadow", buffers: &hull, ..shadow }),
            caustic: gpu.pipeline(Recipe { mesh: "caustic_mesh", paint: Some("caustic_light"), into: &[LIGHT], blend: ADDED, ..flat }),
            yacht: gpu.pipeline(Recipe { mesh: "yacht_mesh", paint: Some("yacht"), buffers: &hull, ..scene }),
            thing_shadow: both(Recipe { layout: &things, mesh: "thing_mesh", paint: Some("thing_shadow"), buffers: &things::BUFFERS, ..shadow }, Face::Back),
            thing_in_water: both(Recipe { paint: Some("thing_in_water"), into: &[COLOUR, FAR], ..thing }, Face::Back),
            thing_in_mirror: both(Recipe { paint: Some("thing_in_mirror"), into: &[COLOUR, FAR], ..thing }, Face::Front), // it turns them inside out
            thing_in_air: both(Recipe { paint: Some("thing_in_air"), ..thing }, Face::Back),
            side: SHELLS.map(|mesh| gpu.pipeline(Recipe { mesh, paint: Some("side"), into: &[NUMBER], ..shadow })),
            work: ["water", "block"].map(|name| gpu.pipeline(Recipe { layout: &work, paint: Some(name), into: &[COLOUR], ..flat })),
            show: SHELLS.map(|mesh| gpu.pipeline(Recipe { layout: &look, mesh, paint: Some("shown"), ..scene })),
            backdrop: gpu.pipeline(Recipe { paint: Some("backdrop"), ..scene }),
            spray: gpu.pipeline(Recipe { mesh: "spray_mesh", paint: Some("spray"), blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING), depth: Some(false), strip: true, buffers: &drops, ..scene }),
            glow_first: gpu.pipeline(Recipe { paint: Some("glow_first"), ..glow }),
            glow_down: gpu.pipeline(Recipe { paint: Some("glow_down"), ..glow }),
            glow_up: gpu.pipeline(Recipe { paint: Some("glow_up"), blend: ADDED, ..glow }),
            finish: gpu.pipeline(Recipe { into: &[format], ..done }),
            keep: gpu.pipeline(Recipe { into: &[PAINT], ..done }),
        }
    }
}

impl Canvas {
    /// nothing: stands in for pictures of the things until there are any.
    fn new(gpu: &Gpu, layouts: &Layouts, nothing: &TextureView, [size @ [w, h], worked]: [[u32; 2]; 2], samples: u32) -> Self {
        let map = |size| gpu.map(COLOUR, size, 1, 1);
        let scene = map(size);
        let glow: Vec<_> = (1..=5).map(|i| map([w, h].map(|v| (v >> i).max(2)))).collect();
        let looks = [&scene].into_iter().chain(&glow).map(|m| gpu.look_at(&m.view)).collect();
        let (sides, depths, look) = (gpu.map(NUMBER, worked, 1, 1), gpu.depths(worked), map(worked));
        let block = Block { work: Block::work(gpu, layouts, &sides, &depths, [nothing; 2]), show: gpu.look_at(&look.view), sides, depths, look };
        let colour = (samples > 1).then(|| gpu.part(COLOUR, size, samples));
        Canvas { size, worked, blank: true, colour, depth: gpu.part(DEPTH, size, samples), block, scene, glow, seen: None, looks }
    }
    /// Makes sure that pictures of the things can be so large. Returns the size that they have.
    fn make_room(&mut self, gpu: &Gpu, layouts: &Layouts, wanted: [u32; 2], samples: u32) -> [u32; 2] {
        let area = |[w, h]: [u32; 2]| w * h;
        let mut size = wanted;
        if let Some(seen) = &self.seen {
            if seen.size[0] >= wanted[0] && seen.size[1] >= wanted[1] && area(seen.size) <= 2 * area(wanted.map(|v| v + STEP)) {
                return seen.size;
            }
            // The view turns or comes closer: larger than that, or it would take new ones again and again
            size = [0, 1].map(|k| (wanted[k] + wanted[k] / 4).min(self.worked[k]).next_multiple_of(STEP));
        }
        let part = |format| (samples > 1).then(|| gpu.part(format, size, samples));
        let map = |format| gpu.map(format, size, 3, STEP.ilog2() + 1);
        let seen = Seen { size, colour: map(COLOUR), far: map(FAR), parts: [part(COLOUR), part(FAR)], depth: gpu.part(DEPTH, size, samples) };
        self.block.work = Block::work(gpu, layouts, &self.block.sides, &self.block.depths, [&seen.colour.view, &seen.far.view]);
        self.seen = Some(seen);
        size
    }
}
impl Block {
    fn work(gpu: &Gpu, layouts: &Layouts, sides: &Map, depths: &TextureView, [colour, far]: [&TextureView; 2]) -> BindGroup {
        gpu.bind(&layouts.block, &[&sides.view, depths, colour, far].map(BindingResource::TextureView))
    }
}

// A browser would keep all of this until it next collects its garbage
impl Drop for Canvas {
    fn drop(&mut self) {
        let maps = self.glow.iter().chain([&self.scene, &self.block.sides, &self.block.look]).map(|m| &m.view);
        maps.chain(&self.colour).chain([&self.depth, &self.block.depths]).for_each(|v| v.texture().destroy());
    }
}
impl Drop for Seen {
    fn drop(&mut self) {
        self.parts.iter().flatten().chain([&self.colour.view, &self.far.view, &self.depth]).for_each(|v| v.texture().destroy());
    }
}

/// Draws into a map: directly, or by way of a part with several samples to a pixel.
fn smooth<'a>(part: &'a Option<TextureView>, map: &'a TextureView) -> Option<RenderPassColorAttachment<'a>> {
    match part {
        Some(part) => resolved(part, map),
        None => onto(map, BLANK),
    }
}

impl Maps {
    fn new(gpu: &Gpu, waves: Waves, q: &Fineness) -> Self {
        let flow = gpu.sheet(FAR, COARSE as u32);
        Maps {
            waves,
            foam: [(); 2].map(|_| gpu.map(COLOUR, [q.foam; 2], 1, 1)),
            look_at_flow: gpu.look_at(&flow),
            flow,
            caustics: gpu.map(LIGHT, [q.caustic; 2], 1, 7),
            shadow: gpu.depths([q.shadow; 2]),
            others: None,
            no_picture: gpu.map(COLOUR, [1; 2], 1, 1),
            no_shadow: gpu.depths([1; 2]),
        }
    }

    fn groups(&self, gpu: &Gpu, layouts: &Layouts) -> Groups {
        let [cast, sunk] = self.others.as_ref().map_or([&self.no_shadow; 2], |o| o.each_ref());
        let group = |foam: usize, caustics: &Map, [a, b, c]: [&TextureView; 3]| {
            gpu.bind(&layouts.maps, &[&self.waves.surf.view, &self.waves.shift.view, &self.foam[foam].view, &caustics.view, a, b, c].map(BindingResource::TextureView))
        };
        Groups {
            early: [0, 1].map(|i| group(i, &self.no_picture, [&self.no_shadow; 3])),
            unlit: group(0, &self.no_picture, [&self.shadow, cast, sunk]),
            all: [0, 1].map(|i| group(i, &self.caustics, [&self.shadow, cast, sunk])),
        }
    }
    fn no_pictures(&self) -> TextureView {
        self.no_picture.view.texture().create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..Default::default() })
    }
}

fn finishing(gpu: &Gpu, layouts: &Layouts, canvas: &Canvas, old: &Map, how: &Buffer) -> BindGroup {
    gpu.bind(&layouts.finish, &[BindingResource::TextureView(&canvas.glow[0].view), BindingResource::TextureView(&old.view), how.as_entire_binding()])
}

impl Renderer {
    pub fn new(chip: Chip, quality: Quality, yacht: &Yacht, field: Field) -> Self {
        let q = quality.fineness();
        let code = |label, text: &str| chip.device.create_shader_module(ShaderModuleDescriptor { label: Some(label), source: ShaderSource::Wgsl(text.into()) });
        let patterns = code("patterns", concat!(include_str!("basics.wgsl"), include_str!("patterns.wgsl")));
        let waves = code("waves", include_str!("waves.wgsl"));
        let surface = code("surface", concat!(include_str!("common.wgsl"), include_str!("basics.wgsl"), include_str!("surface.wgsl")));
        let scene = code("scene", concat!(
            include_str!("common.wgsl"), include_str!("basics.wgsl"), include_str!("maps.wgsl"), include_str!("foam.wgsl"), include_str!("caustic.wgsl"), include_str!("things.wgsl"),
            include_str!("shell.wgsl"), include_str!("water.wgsl"), include_str!("block.wgsl"), include_str!("yacht.wgsl"), include_str!("backdrop.wgsl"), include_str!("spray.wgsl"),
        ));
        let format = chip.format;
        let finish = code("finish", &(metalfx::brighter(format) + concat!(include_str!("basics.wgsl"), include_str!("finish.wgsl"))));
        let gpu = Gpu::new(chip, &finish);
        let layouts = Layouts {
            place: gpu.layout(&[UNIFORM, SMOOTHLY, SMOOTHLY, SMOOTHLY, COMPARING, PICTURE, PICTURE, SOLID, PICTURE, PICTURE]),
            maps: gpu.layout(&[PICTURE, PICTURE, PICTURE, PICTURE, DEPTHS, DEPTHS, DEPTHS]),
            block: gpu.layout(&[COUNTS, DEPTHS, LAYERS, LAYERS]),
            way: gpu.layout(&[UNIFORMS]),
            kind: gpu.layout(&[UNIFORMS]),
            finish: gpu.layout(&[PICTURE, PICTURE, UNIFORM]),
        };
        let pipelines = Pipelines::new(&gpu, &layouts, &scene, &finish, format, q.samples);

        let mut to = gpu.device.create_command_encoder(&Default::default());
        let alone = gpu.pipeline_layout(&[]);
        let [noise, sand] = ["noise", "sand"].map(|name| {
            let map = gpu.map(PAINT, [1024; 2], 1, 11);
            paint(&mut to, &[&map.into[0]], &gpu.pipeline(Recipe { paint: Some(name), into: &[PAINT], ..screen(&alone, &patterns) }), &[]);
            gpu.halve(&mut to, &map, 0);
            map
        });
        gpu.queue.submit([to.finish()]);

        let linear = SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, mipmap_filter: MipmapFilterMode::Linear, ..Default::default() };
        let tiled = SamplerDescriptor { address_mode_u: AddressMode::Repeat, address_mode_v: AddressMode::Repeat, ..linear.clone() };
        let slanted = SamplerDescriptor { anisotropy_clamp: 4, ..tiled.clone() };
        let shade = SamplerDescriptor { compare: Some(CompareFunction::LessEqual), ..linear };
        let samplers = [tiled, slanted, shade].map(|s| gpu.device.create_sampler(&s));

        let corners: Vec<_> = (0..yacht.position.len()).map(|i| Corner { place: yacht.position[i], normal: yacht.normal[i], paint: yacht.paint[i] }).collect();
        let distances: Vec<_> = field.data.iter().map(|d| f16::from_f32(*d)).collect();
        let maps = Maps::new(&gpu, Waves::new(&gpu, &layouts.place, &waves, &surface, &q), &q);
        let canvas = Canvas::new(&gpu, &layouts, &maps.no_pictures(), [[2; 2]; 2], q.samples);
        let block = Mesh::new(&gpu, &block(q.shell));
        let ways = gpu.buffer(7 * STRIDE, BufferUsages::UNIFORM);
        let how = gpu.buffer(size_of::<Finish>() as u64, BufferUsages::UNIFORM);
        let old = gpu.map(PAINT, [1; 2], 1, 1);
        Renderer {
            frame: gpu.buffer(size_of::<Frame>() as u64, BufferUsages::UNIFORM),
            boat_field: gpu.solid(LIGHT, field.dim.map(|n| n as u32), cast_slice(&distances)),
            latest: 0,
            groups: maps.groups(&gpu, &layouts),
            yacht: gpu.filled(&corners, BufferUsages::VERTEX),
            hull: Mesh::new(&gpu, &yacht.index),
            water: Mesh { count: block.count - 6, ..block.clone() },
            block,
            grid: Mesh::new(&gpu, &cells(q.caustic_grid)),
            way: gpu.bind(&layouts.way, &[one_of(&ways)]),
            drops: gpu.buffer((MOST * size_of::<[f32; 8]>()) as u64, BufferUsages::VERTEX),
            packed: vec![],
            finish: finishing(&gpu, &layouts, &canvas, &old, &how),
            drawn: 0,
            gpu, q, field, layouts, pipelines, samplers, noise, sand, maps, canvas, ways, how, old,
        }
    }

    /// Takes over a ground and the shapes of whatever lives there.
    pub fn place(&self, cube: &'static Cube, ground: &Baked, kinds: &[Kind]) -> Place {
        let gpu = &self.gpu;
        let half: Vec<_> = ground.data.iter().map(|p| p.map(f16::from_f32)).collect();
        let relief = gpu.picture_of(COLOUR, ground.n as u32, &half);
        let tint = match &ground.tint {
            Some(tint) => gpu.picture_of(PAINT, ground.n as u32, tint),
            None => gpu.picture_of(PAINT, 1, &[[0u8; 4]]),
        };
        let mut to = gpu.device.create_command_encoder(&Default::default());
        for map in [&relief, &tint] {
            gpu.halve(&mut to, map, 0);
        }
        gpu.queue.submit([to.finish()]);

        let mut all = vec![self.frame.as_entire_binding()];
        all.extend([&gpu.smoothly].into_iter().chain(&self.samplers).map(BindingResource::Sampler));
        all.extend([&self.noise.view, &self.sand.view, &self.boat_field, &relief.view, &tint.view].map(BindingResource::TextureView));
        Place { cube, group: gpu.bind(&self.layouts.place, &all), things: (!kinds.is_empty()).then(|| Things::new(gpu, &self.layouts.kind, kinds)) }
    }

    /// Shows another cube from now on.
    pub fn enter(&mut self, place: &Place) {
        let mut to = self.gpu.device.create_command_encoder(&Default::default());
        for foam in &self.maps.foam {
            pass(&mut to, &[onto(&foam.into[0], BLANK)], None);
        }
        self.gpu.queue.submit([to.finish()]);
        if place.things.is_some() && self.maps.others.is_none() {
            self.maps.others = Some([(); 2].map(|_| self.gpu.depths([self.q.shadow; 2])));
            self.groups = self.maps.groups(&self.gpu, &self.layouts);
        }
    }

    /// Changes the size of the pictures. share: how fine the water and the ground are worked out in them, 1 for every pixel.
    /// Their outlines and everything else stay sharp.
    pub fn resize(&mut self, width: u32, height: u32, share: f64) {
        let size = [width, height].map(|v| v.clamp(1, self.gpu.device.limits().max_texture_dimension_2d));
        let worked = size.map(|v| ((f64::from(v) * share).round() as u32).clamp(1, v));
        if [size, worked] != [self.canvas.size, self.canvas.worked] {
            self.canvas = Canvas::new(&self.gpu, &self.layouts, &self.maps.no_pictures(), [size, worked], self.q.samples);
            self.finish = finishing(&self.gpu, &self.layouts, &self.canvas, &self.old, &self.how);
        }
    }

    /// Keeps the picture that was just drawn, to dissolve from it. Returns false if there is none at this size.
    pub fn keep(&mut self) -> bool {
        if self.canvas.blank {
            return false;
        }
        let old = self.gpu.map(PAINT, self.canvas.size, 1, 1);
        let mut to = self.gpu.device.create_command_encoder(&Default::default());
        paint(&mut to, &[&old.into[0]], &self.pipelines.keep, &[&self.canvas.looks[0], &self.finish]);
        self.gpu.queue.submit([to.finish()]);
        std::mem::replace(&mut self.old, old).view.texture().destroy();
        self.finish = finishing(&self.gpu, &self.layouts, &self.canvas, &self.old, &self.how);
        true
    }

    /// Draws a frame. span: how long the simulation ran since the last one, if it did. fade: how much of the picture that
    /// was kept still shows.
    pub fn draw(&mut self, place: &Place, world: &mut World, view: &View, span: Option<f64>, fade: f32, into: &TextureView) {
        let mut to = self.gpu.device.create_command_encoder(&Default::default());
        let ahead = world.left;
        world.with_life(|life, world| life.show(world, ahead));
        let there = |is: fn(&Kind) -> bool| world.kinds().iter().any(|k| is(k) && !k.copies.is_empty());
        let (wet, dry) = (there(|k| k.under), there(|k| k.over));
        let lie = self.describe(place, world, view, span.unwrap_or(0.0), [wet, dry]);
        if let Some(span) = span {
            self.stir(&mut to, place, world, span);
        }
        if let Some(things) = &place.things {
            things.place(&self.gpu, world.kinds());
        }
        self.shadows(&mut to, place, world.kinds(), [wet, dry]);
        self.light(&mut to, place);
        self.look_through(&mut to, place, world.kinds(), [wet, dry], &lie);
        self.work_out(&mut to, place);
        self.scene(&mut to, place, world, dry);
        self.glow(&mut to);
        self.canvas.blank = false;
        self.drawn += 1;
        self.gpu.queue.write_buffer(&self.how, 0, bytes_of(&Finish { fade, number: self.drawn % 32, _gap: [0; 2] }));
        paint(&mut to, &[into], &self.pipelines.finish, &[&self.canvas.looks[0], &self.finish]);
        self.gpu.queue.submit([to.finish()]);
    }

    /// Moves the water on without drawing.
    pub fn skip(&mut self, place: &Place, world: &mut World, span: f64) {
        let mut to = self.gpu.device.create_command_encoder(&Default::default());
        self.describe(place, world, &View::default(), span, [false; 2]);
        self.stir(&mut to, place, world, span);
        self.gpu.queue.submit([to.finish()]);
    }

    /// Tells the shaders about this moment.
    fn describe(&mut self, place: &Place, world: &World, view: &View, span: f64, things: [bool; 2]) -> Lie {
        let (picture, water) = (self.canvas.size, self.canvas.worked);
        let mut part = Part::around(place.cube, view.clip * world.matrix(world.left), water);
        if things != [false; 2] {
            part.size = self.canvas.make_room(&self.gpu, &self.layouts, part.size, self.q.samples);
        }
        let (frame, lie) = Frame::new(place.cube, world, view, Sizes { picture, water, part }, span, &self.field, things, &self.q);
        self.gpu.queue.write_buffer(&self.frame, 0, bytes_of(&frame));
        let way = |n: V3| Way::through(lie.near, n, HALF, HALF as f32 + 0.001);
        // In the order of the numbers above
        let ways = [
            Way::straight(lie.cast),
            Way::sunk(lie.sunk),
            Way::straight(lie.view),
            Way::mirrored(lie.near),
            Way::through(lie.near, V3::Y, 0.0, 99.0),
            way(V3::X * lie.eye.x.signum()),
            way(V3::Z * lie.eye.z.signum()),
        ];
        self.gpu.queue.write_buffer(&self.ways, 0, cast_slice(&ways));
        lie
    }

    /// Works out the surface as it is now, and moves the foam and the shoal on.
    fn stir(&mut self, to: &mut CommandEncoder, place: &Place, world: &mut World, span: f64) {
        let ahead = world.left;
        self.maps.waves.draw(&self.gpu, to, &place.group, &mut world.ocean, ahead);
        if let Some(things) = &place.things {
            things.swim(&self.gpu, to, world.kinds(), world.time + ahead);
        }
        if span > 0.0 {
            let flow: Vec<_> = world.flow.0.iter().map(|f| [f[0], f[1]].map(f16::from_f32)).collect();
            self.gpu.upload(&self.maps.flow, &flow);
            let next = 1 - self.latest;
            paint(to, &[&self.maps.foam[next].into[0]], &self.pipelines.foam, &[&place.group, &self.groups.early[self.latest], &self.maps.look_at_flow]);
            self.latest = next;
            world.splashes.clear();
        }
    }

    fn shadows(&self, to: &mut CommandEncoder, place: &Place, kinds: &[Kind], [wet, dry]: [bool; 2]) {
        let maps = &self.groups.early[self.latest];
        let mut p = pass(to, &[], Some((&self.maps.shadow, StoreOp::Store)));
        p.set_bind_group(0, &place.group, &[]);
        p.set_bind_group(1, maps, &[]);
        p.set_vertex_buffer(0, self.yacht.slice(..));
        self.hull.draw(&mut p, &self.pipelines.yacht_shadow);
        drop(p);
        let (Some(things), Some([cast, sunk])) = (&place.things, &self.maps.others) else { return };
        let mut shadow = |map, pipelines, way, wanted| {
            let mut p = pass(to, &[], Some((map, StoreOp::Store)));
            p.set_bind_group(0, &place.group, &[]);
            p.set_bind_group(1, maps, &[]);
            self.draw_things(&mut p, pipelines, things, kinds, &[way], wanted);
        };
        let [closed, thin] = self.pipelines.thing_shadow.each_ref();
        if dry {
            shadow(cast, [closed, thin], CAST, |k| k.over);
        }
        if wet { // what the surface cuts off has no lid
            shadow(sunk, [thin, thin], SUNK, |k| k.under);
        }
    }

    fn light(&self, to: &mut CommandEncoder, place: &Place) {
        let mut p = pass(to, &[onto(&self.maps.caustics.into[0], BLANK)], None);
        p.set_bind_group(0, &place.group, &[]);
        p.set_bind_group(1, &self.groups.unlit, &[]);
        self.grid.draw(&mut p, &self.pipelines.caustic);
        drop(p);
        self.gpu.halve(to, &self.maps.caustics, 0);
    }

    fn draw_things(&self, p: &mut RenderPass, pipelines: [&RenderPipeline; 2], things: &Things, kinds: &[Kind], ways: &[u32], wanted: fn(&Kind) -> bool) {
        for way in ways {
            p.set_bind_group(2, &self.way, &[way * STRIDE as u32]);
            things.draw(p, pipelines, kinds, wanted);
        }
    }

    /// Pictures of the things for the water to look up.
    fn look_through(&self, to: &mut CommandEncoder, place: &Place, kinds: &[Kind], [wet, dry]: [bool; 2], lie: &Lie) {
        let (Some(things), Some(seen)) = (&place.things, &self.canvas.seen) else { return };
        let mut see = |layer: usize, pipelines: &[_; 2], ways: &[u32], wanted| {
            let into = [smooth(&seen.parts[0], &seen.colour.into[layer]), smooth(&seen.parts[1], &seen.far.into[layer])];
            let mut p = pass(to, &into, Some((&seen.depth, StoreOp::Discard)));
            p.set_bind_group(0, &place.group, &[]);
            p.set_bind_group(1, &self.groups.all[self.latest], &[]);
            self.draw_things(&mut p, pipelines.each_ref(), things, kinds, ways, wanted);
            drop(p);
            if layer != SIDES { // the cut faces are flat: there it is looked up as it is
                self.gpu.halve_two(to, [&seen.colour, &seen.far], layer);
            }
        };
        let above = lie.eye.y > 0.05;
        if wet {
            let sides: Vec<_> = [(FROM_X, lie.eye.x), (FROM_Z, lie.eye.z)].into_iter().filter(|(_, far)| far.abs() > HALF).map(|(way, _)| way).collect();
            see(SIDES, &self.pipelines.thing_in_water, &sides, |k| k.under);
            see(TOP, &self.pipelines.thing_in_water, if above { &[FROM_TOP] } else { &[] }, |k| k.under);
        }
        if dry {
            see(MIRROR, &self.pipelines.thing_in_mirror, if above { &[MIRRORED] } else { &[] }, |k| k.over);
        }
    }

    /// What the water and the ground look like, once for every pixel.
    fn work_out(&self, to: &mut CommandEncoder, place: &Place) {
        let (block, maps) = (&self.canvas.block, &self.groups.all[self.latest]);
        let mut p = pass(to, &[onto(&block.sides.into[0], BLANK)], Some((&block.depths, StoreOp::Store)));
        p.set_bind_group(0, &place.group, &[]);
        p.set_bind_group(1, maps, &[]);
        for (mesh, pipeline) in [&self.water, &self.block].into_iter().zip(&self.pipelines.side) {
            mesh.draw(&mut p, pipeline);
        }
        drop(p);
        let mut p = pass(to, &[onto(&block.look.into[0], BLANK)], None);
        for pipeline in &self.pipelines.work {
            cover(&mut p, pipeline, &[&place.group, maps, &block.work]);
        }
    }

    fn scene(&mut self, to: &mut CommandEncoder, place: &Place, world: &World, dry: bool) {
        world.spray.pack(&mut self.packed);
        self.gpu.queue.write_buffer(&self.drops, 0, cast_slice(&self.packed));
        let draw = &self.pipelines;
        let mut p = pass(to, &[smooth(&self.canvas.colour, &self.canvas.scene.into[0])], Some((&self.canvas.depth, StoreOp::Discard)));
        p.set_bind_group(0, &place.group, &[]);
        p.set_bind_group(1, &self.groups.all[self.latest], &[]);
        p.set_vertex_buffer(0, self.yacht.slice(..));
        self.hull.draw(&mut p, &draw.yacht);
        if let (Some(things), true) = (&place.things, dry) {
            self.draw_things(&mut p, draw.thing_in_air.each_ref(), things, world.kinds(), &[STRAIGHT], |k| k.over);
        }
        p.set_bind_group(2, &self.canvas.block.show, &[]);
        for (mesh, pipeline) in [&self.water, &self.block].into_iter().zip(&draw.show) {
            mesh.draw(&mut p, pipeline);
        }
        p.set_pipeline(&draw.backdrop);
        p.draw(0..3, 0..1);
        if !self.packed.is_empty() {
            p.set_pipeline(&draw.spray);
            p.set_vertex_buffer(0, self.drops.slice(..));
            p.draw(0..4, 0..self.packed.len() as u32);
        }
    }

    /// Spreads light around whatever is too bright: ever smaller copies, added up again.
    fn glow(&self, to: &mut CommandEncoder) {
        let Canvas { glow, looks, .. } = &self.canvas;
        for (i, map) in glow.iter().enumerate() {
            paint(to, &[&map.into[0]], if i == 0 { &self.pipelines.glow_first } else { &self.pipelines.glow_down }, &[&looks[i]]);
        }
        for i in (1..glow.len()).rev() {
            cover(&mut pass(to, &[onto(&glow[i - 1].into[0], ADD)], None), &self.pipelines.glow_up, &[&looks[i + 1]]);
        }
    }
}

//! Grass, flowers, ferns, bilberries, fallen leaves, twigs and stones. There are far too many to keep: in every frame
//! compute shaders find out which of them are in view and what they look like (see scatter.wgsl), and the GPU draws what
//! they found.
use super::{
    common::{Common, View},
    kit::{COUNTED, Gpu, Raster, Slot, solid_in_scene},
    shapes::{Part, Shapes},
    textures::Materials,
};
use grow::small::{self, Debris, Small};
use std::ops::Range;
use wgpu::{
    BufferUsages, VertexAttribute, VertexBufferLayout, VertexStepMode, util::DrawIndexedIndirectArgs, vertex_attr_array,
};

/// One kind of thing that is strewn around the camera.
struct Kind {
    name: &'static str,
    material: Material,
    /// How many places are tried at full quality.
    seeds: u32,
    /// How near and how far from the camera they lie, in metres. Any nearer, a finer kind takes over. (Ferns and
    /// bilberries change to the finer kind at `CLOSE`, see fern.wgsl.)
    reach: Range<f64>,
}

#[derive(Clone, Copy)]
enum Material {
    /// `width` is half that of the widest blade, in metres.
    Grass {
        segments: usize,
        width: f64,
    },
    Flower {
        width: f64,
    },
    /// Leaves that can bend between so many `cuts` each way.
    Litter {
        cuts: usize,
    },
    Debris(Debris),
    /// Fronds of a fern, or twigs of a bilberry, that bend in so many `segments`. There is a finer kind of the same
    /// plants for `near` by.
    Fern {
        berry: bool,
        segments: usize,
        near: bool,
    },
}
use Material as M;

#[rustfmt::skip]
const KINDS: [Kind; 16] = [
    Kind { name: "near grass", material: M::Grass { segments: 4, width: 0.0052 }, seeds: 105_000, reach: 0.0..12.0 },
    Kind { name: "grass", material: M::Grass { segments: 3, width: 0.0085 }, seeds: 120_000, reach: 12.0..26.0 },
    Kind { name: "farther grass", material: M::Grass { segments: 2, width: 0.018 }, seeds: 110_000, reach: 26.0..58.0 },
    Kind { name: "far grass", material: M::Grass { segments: 1, width: 0.05 }, seeds: 60_000, reach: 58.0..115.0 },
    Kind { name: "near leaves", material: M::Litter { cuts: 2 }, seeds: 46_000, reach: 0.0..12.0 },
    Kind { name: "leaves", material: M::Litter { cuts: 1 }, seeds: 80_000, reach: 12.0..34.0 },
    Kind { name: "twigs", material: M::Debris(Debris::Twig), seeds: 2_000, reach: 0.0..13.0 },
    Kind { name: "stones", material: M::Debris(Debris::Stone), seeds: 2_600, reach: 0.0..14.0 },
    Kind { name: "mushrooms", material: M::Debris(Debris::Mushroom), seeds: 1_500, reach: 0.0..15.0 },
    Kind { name: "cones", material: M::Debris(Debris::Cone), seeds: 800, reach: 0.0..13.0 },
    Kind { name: "clover", material: M::Debris(Debris::Clover), seeds: 20_000, reach: 0.0..14.0 },
    Kind { name: "flowers", material: M::Flower { width: 0.006 }, seeds: 9_000, reach: 0.0..26.0 },
    Kind { name: "near ferns", material: M::Fern { berry: false, segments: 5, near: true }, seeds: 16_000, reach: 0.0..60.0 },
    Kind { name: "ferns", material: M::Fern { berry: false, segments: 2, near: false }, seeds: 16_000, reach: 0.0..60.0 },
    Kind { name: "near bilberries", material: M::Fern { berry: true, segments: 2, near: true }, seeds: 24_000, reach: 0.0..42.0 },
    Kind { name: "bilberries", material: M::Fern { berry: true, segments: 1, near: false }, seeds: 24_000, reach: 0.0..42.0 },
];

/// Bytes of a `Thing` in scatter.wgsl, and how each material packs its look into it.
const THING: u64 = 48;
const BLADE: [VertexAttribute; 6] = vertex_attr_array![
    3 => Float32x4, 4 => Snorm16x4, 5 => Unorm16x4, 6 => Float16x4, 7 => Snorm16x2, 8 => Unorm8x4];
const LEAF: [VertexAttribute; 6] = vertex_attr_array![
    3 => Float32x4, 4 => Snorm16x4, 5 => Snorm16x4, 6 => Float16x4, 7 => Unorm16x2, 8 => Uint8x4];
const PIECE: [VertexAttribute; 5] = vertex_attr_array![
    3 => Float32x4, 4 => Snorm16x4, 5 => Float16x4, 6 => Float16x4, 7 => Unorm16x4];
const TUFT: [VertexAttribute; 5] = vertex_attr_array![
    3 => Float32x4, 4 => Snorm16x4, 5 => Float16x4, 6 => Unorm16x4, 7 => Unorm16x2];

impl Material {
    fn shader(self) -> &'static str {
        match self {
            M::Grass { .. } | M::Flower { .. } => "grass",
            M::Litter { .. } => "litter",
            M::Debris(_) => "debris",
            M::Fern { .. } => "fern",
        }
    }

    fn constants(self) -> Vec<(&'static str, f64)> {
        match self {
            M::Grass { width, .. } => vec![("WIDTH", width)],
            M::Flower { width } => vec![("WIDTH", width), ("FLOWER", 1.0)],
            M::Litter { .. } => vec![],
            M::Debris(kind) => vec![("KIND", kind as u32 as f64)],
            M::Fern { berry, near, .. } => vec![("BERRY", berry.into()), ("NEAR", near.into())],
        }
    }

    fn look(self) -> &'static [VertexAttribute] {
        match self {
            M::Grass { .. } | M::Flower { .. } => &BLADE,
            M::Litter { .. } => &LEAF,
            M::Debris(_) => &PIECE,
            M::Fern { .. } => &TUFT,
        }
    }

    fn shape(self) -> Small {
        match self {
            M::Grass { segments, .. } => small::blade(segments),
            M::Flower { .. } => small::flower(),
            M::Litter { cuts } => small::sheet(cuts, cuts),
            M::Debris(kind) => small::debris(kind),
            M::Fern { segments, .. } => small::tuft(12, segments),
        }
    }
}

pub struct Scatter {
    lists: Vec<List>,
    /// One for each of the lists, once it is known how many seeds to try.
    stretches: Vec<Stretch>,
    layout: wgpu::BindGroupLayout,
    shapes: Shapes,
    /// Random numbers that fix where each thing lies and what it looks like.
    seeds: wgpu::Buffer,
    /// What the compute shaders found.
    things: wgpu::Buffer,
    /// How many they found, as arguments of indirect draws; and the same with nothing found yet.
    draws: wgpu::Buffer,
    no_draws: wgpu::Buffer,
    /// Share of the seeds that is tried.
    share: f32,
}

/// The things of one kind.
struct List {
    place: wgpu::ComputePipeline,
    /// Leaves are cut out of pictures: their shape is drawn first, and then only what shows of them is lit.
    shape: Option<wgpu::RenderPipeline>,
    draw: wgpu::RenderPipeline,
}

/// The part of `Scatter::things` for one kind. It has room for every seed that is tried.
struct Stretch {
    /// Where it begins, in bytes.
    start: u64,
    /// For the compute shader, which has work for so many groups of 64.
    buffers: wgpu::BindGroup,
    groups: u32,
}

impl Scatter {
    pub fn new(gpu: &Gpu, materials: &Materials) -> Self {
        let layout = gpu.layout("scatter", &[Slot::Read, Slot::Write, Slot::Write]);
        let shapes = Shapes::new(gpu, "scatter", &KINDS.map(|kind| kind.material.shape()), 7);
        let no_draws: Vec<_> = shapes.parts.iter().map(Part::no_draw).collect();
        let no_draws = gpu.buffer("no scatter", bytemuck::cast_slice(&no_draws), BufferUsages::COPY_SRC);
        let most = KINDS.iter().map(|kind| kind.seeds).max().unwrap_or(0);
        let painted = |(i, kind)| {
            let place = placer(gpu, &layout, i, kind);
            let (shape, draw) = painters(gpu, materials, kind);
            List { place, shape, draw }
        };
        Scatter {
            lists: KINDS.iter().enumerate().map(painted).collect(),
            stretches: Vec::new(),
            seeds: gpu.buffer("seeds", bytemuck::cast_slice(&small::seeds(most as usize)), BufferUsages::STORAGE),
            things: room_for(gpu, room(1)),
            draws: gpu.space("scatter draws", no_draws.size(), COUNTED),
            layout,
            shapes,
            no_draws,
            share: 0.0,
        }
    }

    /// Try only this share of the seeds from now on.
    pub fn set_share(&mut self, gpu: &Gpu, share: f32) {
        if share == self.share {
            return;
        }
        self.share = share;
        let tried = KINDS.map(|kind| ((kind.seeds as f32 * share) as u32).max(1));
        self.things.destroy(); // a browser would keep it until it tidies up
        self.things = room_for(gpu, tried.iter().map(|seeds| room(*seeds)).sum());
        let mut start = 0;
        self.stretches.clear();
        for seeds in tried {
            // The shader tries as many seeds as there is room for things in the buffer it gets
            let size = wgpu::BufferSize::new(u64::from(seeds) * THING);
            let things = wgpu::BufferBinding { buffer: &self.things, offset: start, size };
            let buffers =
                [self.seeds.as_entire_binding(), wgpu::BindingResource::Buffer(things), self.draws.as_entire_binding()];
            let buffers = gpu.bind("scatter", &self.layout, &buffers);
            self.stretches.push(Stretch { start, buffers, groups: seeds.div_ceil(64) });
            start += room(seeds);
        }
    }

    /// Find out what is in view.
    pub fn cull(&self, enc: &mut wgpu::CommandEncoder, common: &Common) {
        enc.copy_buffer_to_buffer(&self.no_draws, 0, &self.draws, 0, None);
        let mut pass =
            enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("scatter"), timestamp_writes: None });
        pass.set_bind_group(0, &common.blank, &[Common::offset(View::Camera)]);
        for (list, stretch) in self.lists.iter().zip(&self.stretches) {
            pass.set_pipeline(&list.place);
            pass.set_bind_group(1, &stretch.buffers, &[]);
            pass.dispatch_workgroups(stretch.groups, 1, 1);
        }
    }

    /// Draw the shapes of all leaves. Comes before anything is lit.
    pub fn draw_shapes(&self, pass: &mut wgpu::RenderPass) {
        self.paint(pass, |list| list.shape.as_ref());
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass) {
        self.paint(pass, |list| Some(&list.draw));
    }

    /// Draw every kind for which there is a pipeline.
    fn paint<'a>(
        &'a self,
        pass: &mut wgpu::RenderPass,
        pipeline: impl Fn(&'a List) -> Option<&'a wgpu::RenderPipeline>,
    ) {
        self.shapes.bind(pass);
        for (i, (list, stretch)) in self.lists.iter().zip(&self.stretches).enumerate() {
            let Some(pipeline) = pipeline(list) else { continue };
            pass.set_pipeline(pipeline);
            pass.set_vertex_buffer(1, self.things.slice(stretch.start..));
            pass.draw_indexed_indirect(&self.draws, i as u64 * size_of::<DrawIndexedIndirectArgs>() as u64);
        }
    }
}

/// Bytes set aside for so many things. Every stretch starts at a multiple of 256, as bindings must.
fn room(things: u32) -> u64 {
    (u64::from(things) * THING).next_multiple_of(256)
}

fn room_for(gpu: &Gpu, size: u64) -> wgpu::Buffer {
    gpu.space("scatter", size, BufferUsages::STORAGE | BufferUsages::VERTEX)
}

/// Finds the things of a kind.
fn placer(gpu: &Gpu, layout: &wgpu::BindGroupLayout, list: usize, kind: &Kind) -> wgpu::ComputePipeline {
    let mut constants = kind.material.constants();
    constants.extend([("LIST", list as f64), ("RADIUS", kind.reach.end), ("INNER", kind.reach.start)]);
    gpu.compute(kind.name, &gpu.shader(kind.material.shader(), &["PLACE"]), "cs_place", &[layout], &constants)
}

/// Draw the things of a kind.
fn painters(gpu: &Gpu, materials: &Materials, kind: &Kind) -> (Option<wgpu::RenderPipeline>, wgpu::RenderPipeline) {
    let material = kind.material;
    let name = material.shader();
    let (shader, vs, fs) = (gpu.shader(name, &[]), format!("vs_{name}"), format!("fs_{name}"));
    let things =
        VertexBufferLayout { array_stride: THING, step_mode: VertexStepMode::Instance, attributes: material.look() };
    let raster = Raster {
        groups: &[&materials.plants_layout],
        buffers: &[Shapes::FULL, things],
        constants: &material.constants(),
        ..solid_in_scene(kind.name, &shader, [&vs, &fs])
    };
    if let M::Litter { .. } | M::Fern { .. } = material {
        let cut = format!("fs_{name}_shape");
        let shape = Raster { fs: Some(&cut), ..raster.clone() }.cut_out();
        (Some(gpu.raster(&shape)), gpu.raster(&raster.on_shape()))
    } else {
        (None, gpu.raster(&raster))
    }
}

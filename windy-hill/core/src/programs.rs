//! What things are drawn with: a program for every kind of thing, and what these programs read.

use crate::camera::Frame;
use crate::crops::{self, CROPS, FIELD_SIZE};
use crate::gpu::*;
use crate::shaders as source;
use wgpu::*;

/// What is bound together: `frame` in every pass, `world` where the shadows and the clouds are known, the others with one kind
/// of thing.
pub struct Layouts {
    pub frame: BindGroupLayout,
    pub world: BindGroupLayout,
    /// Rocks: what they are drawn from, and what is picked of them.
    pub stone: BindGroupLayout,
    pub pick: BindGroupLayout,
    /// Takes the place of `world` where a program does not read it.
    pub nothing: BindGroupLayout,
    /// What grows: worked out, counted, drawn.
    pub sow: BindGroupLayout,
    pub reckon: BindGroupLayout,
    pub harvest: BindGroupLayout,
    pub trees: BindGroupLayout,
    /// The world as the tarn shows it.
    pub mirrored: BindGroupLayout,
    /// What the first pass over the rocks has noted.
    pub laid: BindGroupLayout,
    pub starlings: BindGroupLayout,
    pub petals: BindGroupLayout,
}

impl Layouts {
    pub fn new(gpu: &Gpu) -> Self {
        use Kind::*;
        let (vertex, fragment) = (ShaderStages::VERTEX, ShaderStages::FRAGMENT);
        let compute = ShaderStages::COMPUTE;
        let every = vertex | fragment | compute;
        #[rustfmt::skip]
        let frame = [
            (0, Slot(size_of::<Frame>() as u64)), (1, Sampler), (2, Sampler), (3, Sampler), (4, Sampler), (5, Sampler), (6, Texture),
            (7, Pixels), (8, Texture), (9, Texture), (10, Texture), (11, Texture3), (12, Texture), (13, Texture),
        ];
        let world = [(0, Compare), (1, Depth), (2, Depth), (3, Sampler), (4, Texture), (5, Texture)];
        let sow = [(0, Uniform), (1, Storage), (2, Storage), (3, Output), (4, Output), (5, Pixels)];
        let reckon = [(0, Uniform), (1, Storage), (2, Output), (3, Output)];
        Self {
            frame: gpu.layout("frame", every, &frame),
            world: gpu.layout("world", every, &world),
            stone: gpu.layout("stone", vertex | fragment, &[(0, Storage), (1, Storage), (2, Storage), (3, Storage)]),
            pick: gpu.layout("pick", compute, &[(0, Output), (1, Storage), (2, Storage), (3, Output)]),
            nothing: gpu.layout("nothing", ShaderStages::NONE, &[]),
            sow: gpu.layout("sow", compute, &sow),
            reckon: gpu.layout("reckon", compute, &reckon),
            harvest: gpu.layout("harvest", vertex, &[(0, Slot(FIELD_SIZE)), (1, Storage)]),
            trees: gpu.layout("trees", vertex | fragment, &[(0, Uniform), (1, Texture), (2, Texture)]),
            mirrored: gpu.layout("mirrored", fragment, &[(0, Texture)]),
            laid: gpu.layout("laid", fragment, &[(0, Notes), (1, Depth)]),
            starlings: gpu.layout("starlings", vertex, &[(0, Uniform), (1, Storage)]),
            petals: gpu.layout("petals", vertex, &[(0, Storage)]),
        }
    }
}

const fn buffer(stride: u64, step_mode: VertexStepMode, attributes: &[VertexAttribute]) -> VertexBufferLayout<'_> {
    VertexBufferLayout { array_stride: stride, step_mode, attributes }
}

use VertexStepMode::{Instance, Vertex};
/// Corners of foliage and things made by hand: place, normal, and four numbers more.
const FULL: VertexBufferLayout =
    buffer(40, Vertex, &vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x4]);
/// Corners of trunks and islands.
const WOOD: VertexBufferLayout =
    buffer(32, Vertex, &vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2]);
const PLAIN: VertexBufferLayout = buffer(28, Vertex, &vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32]);
const BIRD: VertexBufferLayout = buffer(12, Vertex, &vertex_attr_array![0 => Float32x3]);
const TWIG: VertexBufferLayout = buffer(24, Vertex, &vertex_attr_array![0 => Float32x3, 1 => Float32x3]);
/// One copy of a model: its matrix and four numbers of its own.
#[rustfmt::skip]
const COPY: VertexBufferLayout = buffer(80, Instance,
    &vertex_attr_array![3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Float32x4]);
/// One flower near us, or a water lily.
const BLOOM: VertexBufferLayout =
    buffer(32, Instance, &vertex_attr_array![3 => Float32x4, 4 => Float32x3, 5 => Uint32]);
/// One far tree or bird.
const PAIR: VertexBufferLayout = buffer(32, Instance, &vertex_attr_array![3 => Float32x4, 4 => Float32x4]);
const GULL: VertexBufferLayout =
    buffer(48, Instance, &vertex_attr_array![3 => Float32x4, 4 => Float32x4, 5 => Float32x4]);

/// For everything that shows in the tarn as well.
pub struct Set {
    pub rock: RenderPipeline,
    pub bark: RenderPipeline,
    pub craft: RenderPipeline,
    pub leaf: RenderPipeline,
    pub lily: RenderPipeline,
    pub reed: RenderPipeline,
    pub hill: RenderPipeline,
    pub far: RenderPipeline,
    pub plain: RenderPipeline,
    pub bird: RenderPipeline,
    pub gull: RenderPipeline,
    pub starling: RenderPipeline,
    pub petal: RenderPipeline,
    pub sky: RenderPipeline,
    pub mote: RenderPipeline,
}

/// For what is only on the page: what matters underfoot, the first pass over the rocks, the islands, spray at the cliff, and the
/// tarn itself, without and with a picture of the world upside down.
pub struct Near {
    pub rock_lay: RenderPipeline,
    /// Poppies, daisies, buds.
    pub bloom: [RenderPipeline; 3],
    /// Everything that grows in tiles.
    pub grown: [RenderPipeline; CROPS],
    pub far_shade: RenderPipeline,
    pub isle: RenderPipeline,
    /// The light of the lighthouse.
    pub lamp: RenderPipeline,
    pub spray: RenderPipeline,
    pub tarn: [RenderPipeline; 2],
}

/// For the shadow maps.
pub struct Shadows {
    /// Rocks, things made by hand, trunks: their corners lie in memory differently.
    pub rock: RenderPipeline,
    pub full: RenderPipeline,
    pub wood: RenderPipeline,
    pub leaf: RenderPipeline,
}

pub struct Programs {
    pub page: Set,
    pub near: Near,
    pub mirror: Set,
    pub shadows: Shadows,
    /// These work out what grows, and what is to be drawn of it.
    pub sow: [ComputePipeline; CROPS],
    pub reckon: ComputePipeline,
    /// This one works out which patches of rocks can be seen.
    /// See `pick.wgsl`.
    pub pick: [ComputePipeline; 3],
}

/// Adds light over what is there, by its alpha.
const OVER: BlendState = BlendState {
    color: BlendComponent {
        src_factor: BlendFactor::SrcAlpha,
        dst_factor: BlendFactor::OneMinusSrcAlpha,
        operation: BlendOperation::Add,
    },
    alpha: KEEP,
};
/// Darkens what is there.
const TIMES: BlendState = BlendState {
    color: BlendComponent {
        src_factor: BlendFactor::Zero,
        dst_factor: BlendFactor::Src,
        operation: BlendOperation::Add,
    },
    alpha: KEEP,
};
const KEEP: BlendComponent =
    BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::One, operation: BlendOperation::Add };

const PLAIN_COLOR: ColorTargetState = target(COLOR, None);
const UNTOUCHED: ColorTargetState = ColorTargetState { format: COLOR, blend: None, write_mask: ColorWrites::empty() };

impl Programs {
    /// `samples`: how many for each pixel of the page.
    pub fn new(gpu: &Gpu, l: &Layouts, samples: u32) -> Self {
        let world = [&l.frame, &l.world];
        let stone = [&l.frame, &l.world, &l.stone];
        let harvest = [&l.frame, &l.world, &l.harvest];
        let trees = [&l.frame, &l.world, &l.trees];
        let starlings = [&l.frame, &l.world, &l.starlings];
        let petals = [&l.frame, &l.world, &l.petals];
        let water = [&l.frame, &l.world, &l.mirrored];
        let bloom = gpu.module("bloom", source::BLOOM);
        let bird = gpu.module("bird", source::BIRD);
        // a blank program that every other one is a change of
        let blank = Look {
            label: "",
            module: &bird,
            vertex: "vs",
            fragment: Some("fs"),
            layouts: &world,
            buffers: &[],
            constants: &[],
            strip: false,
            closed: false,
            targets: &[PLAIN_COLOR, PLAIN_COLOR],
            depth: Some((DEPTH, true)),
            samples,
            soft: false,
        };
        let modules = Modules::new(gpu);
        let make = |on: Look, rock: Look, motes: &[ColorTargetState]| {
            let soft = on.samples > 1;
            let full = Look { buffers: &[FULL, COPY], ..on };
            let m = &modules;
            Set {
                rock: gpu.pipeline(&rock),
                bark: gpu.pipeline(&Look { label: "bark", module: &m.bark, buffers: &[WOOD, COPY], ..on }),
                craft: gpu.pipeline(&Look { label: "craft", module: &m.craft, ..full }),
                leaf: gpu.pipeline(&Look { label: "leaf", module: &m.leaf, soft, ..full }),
                lily: gpu.pipeline(&Look {
                    label: "lily",
                    module: &bloom,
                    constants: &[("KIND", 3.)],
                    buffers: &[BLOOM],
                    soft,
                    ..on
                }),
                reed: gpu.pipeline(&Look { label: "reed", module: &m.reed, strip: true, ..on }),
                hill: gpu.pipeline(&Look { label: "hill", module: &m.hill, ..on }),
                far: gpu.pipeline(&Look {
                    label: "far",
                    module: &m.far,
                    layouts: &trees,
                    buffers: &[PAIR],
                    soft,
                    ..on
                }),
                plain: gpu.pipeline(&Look { label: "plain", module: &m.plain, buffers: &[PLAIN], ..on }),
                bird: gpu.pipeline(&Look { label: "bird", module: &bird, buffers: &[BIRD, PAIR], ..on }),
                gull: gpu.pipeline(&Look { label: "gull", module: &m.gull, buffers: &[GULL], soft, ..on }),
                starling: gpu.pipeline(&Look { label: "starling", module: &m.starling, layouts: &starlings, ..on }),
                petal: gpu.pipeline(&Look { label: "petal", module: &m.petal, layouts: &petals, soft, ..on }),
                sky: gpu.pipeline(&Look { label: "sky", module: &m.sky, ..on }),
                mote: gpu.pipeline(&Look {
                    label: "mote",
                    module: &m.mote,
                    targets: motes,
                    depth: Some((DEPTH, false)),
                    ..on
                }),
            }
        };
        let over = target(COLOR, Some(OVER));
        let rock = Look { label: "rock", module: &modules.rock, ..blank };
        let laid = [&l.frame, &l.world, &l.stone, &l.laid];
        let rocks = Look { vertex: "vs_page", fragment: Some("fs_page"), layouts: &laid, ..rock };
        let page = make(blank, rocks, &[over.clone(), UNTOUCHED]);
        let small = Look { targets: &[PLAIN_COLOR], samples: 1, ..blank };
        let rock = Look { layouts: &stone, closed: true, targets: small.targets, samples: 1, ..rock };
        let mirror = make(small, rock, std::slice::from_ref(&over));
        let shape = [&l.frame, &l.nothing, &l.stone];
        let lay = gpu.module("lay rocks", source::ROCK_LAY);
        let near = {
            let soft = samples > 1;
            let grass = gpu.module("grass", source::GRASS);
            let grown = |label, module: &ShaderModule, constants: &[(&str, f64)]| {
                gpu.pipeline(&Look { label, module, layouts: &harvest, constants, ..blank })
            };
            let tarn = gpu.module("tarn", source::TARN);
            let shade = gpu.module("far shade", source::FAR_SHADE);
            let spray = gpu.module("spray", source::SPRAY);
            let isle = gpu.module("isle", source::ISLE);
            let lamp = gpu.module("lamp", source::LAMP);
            Near {
                rock_lay: gpu.pipeline(&Look {
                    label: "lay rocks",
                    module: &lay,
                    layouts: &shape,
                    closed: true,
                    targets: &[target(NOTES, None)],
                    samples: 1,
                    ..blank
                }),
                bloom: [0., 1., 2.].map(|kind| {
                    gpu.pipeline(&Look {
                        label: "bloom",
                        module: &bloom,
                        constants: &[("KIND", kind)],
                        buffers: &[BLOOM],
                        soft,
                        ..blank
                    })
                }),
                grown: [
                    grown("grass", &grass, &[]),
                    grown("slab", &gpu.module("slab", source::SLAB), &[]),
                    grown("turf", &grass, &[("TURF", 1.)]),
                    grown("flower", &gpu.module("flower", source::FLOWER), &[]),
                    grown("weed", &gpu.module("weed", source::WEED), &[]),
                ],
                far_shade: gpu.pipeline(&Look {
                    label: "far shade",
                    module: &shade,
                    layouts: &trees,
                    buffers: &[PAIR],
                    targets: &[target(COLOR, Some(TIMES)), UNTOUCHED],
                    depth: Some((DEPTH, false)),
                    ..blank
                }),
                isle: gpu.pipeline(&Look { label: "isle", module: &isle, buffers: &[WOOD], closed: true, ..blank }),
                lamp: gpu.pipeline(&Look {
                    label: "lamp",
                    module: &lamp,
                    targets: &[over, UNTOUCHED],
                    depth: Some((DEPTH, false)),
                    ..blank
                }),
                spray: gpu.pipeline(&Look { label: "spray", module: &spray, buffers: &[PAIR], soft, ..blank }),
                tarn: [0., 1.].map(|m| {
                    gpu.pipeline(&Look {
                        label: "tarn",
                        module: &tarn,
                        layouts: &water,
                        constants: &[("MIRROR", m)],
                        ..blank
                    })
                }),
            }
        };
        let shadows = {
            let solid = gpu.module("shadow", source::SOLID_SHADOW);
            let frame = [&l.frame];
            let dark = Look {
                label: "shadow",
                module: &solid,
                fragment: None,
                layouts: &frame,
                targets: &[],
                depth: Some((SHADE, true)),
                samples: 1,
                ..blank
            };
            let leaf = Look { module: &modules.leaf, vertex: "vs_shadow", fragment: Some("fs_shadow"), ..dark };
            Shadows {
                rock: gpu.pipeline(&Look { module: &lay, vertex: "vs_shadow", layouts: &shape, closed: true, ..dark }),
                full: gpu.pipeline(&Look { buffers: &[FULL, COPY], ..dark }),
                wood: gpu.pipeline(&Look { buffers: &[WOOD, COPY], ..dark }),
                leaf: gpu.pipeline(&Look { buffers: &[FULL, COPY], ..leaf }),
            }
        };
        let crops = [
            ("sow_grass", source::SOW_GRASS),
            ("sow_slab", source::SOW_SLAB),
            ("sow_turf", source::SOW_TURF),
            ("sow_flower", source::SOW_FLOWER),
            ("sow_weed", source::SOW_WEED),
        ];
        let first = crops::fields();
        let sow = std::array::from_fn(|i| {
            let (name, text) = crops[i];
            let [only] = gpu.steps(name, text, &[&l.frame, &l.world, &l.sow], &[("FIELD", first[i])], [name]);
            only
        });
        let reckon = gpu.compute("reckon", source::RECKON, &[&l.reckon], &[]);
        let pick = gpu.steps("pick", source::PICK, &[&l.frame, &l.pick], &[], ["look", "add", "put"]);
        Self { page, near, mirror, shadows, sow, reckon, pick }
    }
}

/// The programs that are used on the page and in the mirror.
struct Modules {
    rock: ShaderModule,
    bark: ShaderModule,
    craft: ShaderModule,
    leaf: ShaderModule,
    reed: ShaderModule,
    hill: ShaderModule,
    far: ShaderModule,
    plain: ShaderModule,
    gull: ShaderModule,
    starling: ShaderModule,
    petal: ShaderModule,
    sky: ShaderModule,
    mote: ShaderModule,
}

impl Modules {
    fn new(gpu: &Gpu) -> Self {
        Self {
            rock: gpu.module("rock", source::ROCK),
            bark: gpu.module("bark", source::BARK),
            craft: gpu.module("craft", source::CRAFT),
            leaf: gpu.module("leaf", source::LEAF),
            reed: gpu.module("reed", source::REED),
            hill: gpu.module("hill", source::HILL),
            far: gpu.module("far", source::FAR),
            plain: gpu.module("plain", source::PLAIN),
            gull: gpu.module("gull", source::GULL),
            starling: gpu.module("starling", source::STARLING),
            petal: gpu.module("petal", source::PETAL),
            sky: gpu.module("sky", source::SKY),
            mote: gpu.module("mote", source::MOTE),
        }
    }
}

/// For the pictures of the trees that stand far away: their wood, then their leaves.
pub fn portraits(gpu: &Gpu, layouts: &[&BindGroupLayout]) -> [RenderPipeline; 2] {
    let make = |label, text, buffers: &[VertexBufferLayout]| {
        gpu.pipeline(&Look {
            label,
            module: &gpu.module(label, text),
            vertex: "vs",
            fragment: Some("fs"),
            layouts,
            buffers,
            constants: &[],
            strip: false,
            closed: false,
            targets: &[PLAIN_COLOR, PLAIN_COLOR],
            depth: Some((DEPTH, true)),
            samples: 1,
            soft: false,
        })
    };
    [
        make("portrait of wood", source::PORTRAIT_WOOD, &[TWIG]),
        make("portrait of leaves", source::PORTRAIT_LEAF, &[FULL]),
    ]
}

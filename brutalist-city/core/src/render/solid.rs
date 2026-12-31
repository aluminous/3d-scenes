//! How solid things are drawn: the city itself, things and people, each into the four pictures that are lit later, and into maps
//! of depth.

use super::gpu::{BYTES, Gpu, LIGHT, Look, target, wgsl};
use super::grass;
use crate::builder::{M, Vertex};
use crate::clips::Clip;
use crate::gait;
use crate::math::Vec3;
use wgpu::*;

/// What a mesh is made of, see `builder::Vertex`.
pub const CORNER: VertexBufferLayout = VertexBufferLayout {
    array_stride: size_of::<Vertex>() as u64,
    step_mode: VertexStepMode::Vertex,
    attributes: &vertex_attr_array![0 => Float32x3, 1 => Snorm8x4, 2 => Float32x4, 3 => Uint8x4, 4 => Uint8x4],
};

/// Which stretch of the city it belongs to: its offset from the camera, how far it has appeared, where along the avenue it
/// begins, and where its baked light is, see `baked::Tiles::about`.
pub const STRETCH: VertexBufferLayout = VertexBufferLayout {
    array_stride: 24,
    step_mode: VertexStepMode::Instance,
    attributes: &vertex_attr_array![5 => Float32x4, 6 => Float32, 7 => Float32],
};

/// Where in the picture of baked light a corner is, see baked.rs.
const BAKED: VertexBufferLayout = VertexBufferLayout {
    array_stride: 4,
    step_mode: VertexStepMode::Vertex,
    attributes: &vertex_attr_array![8 => Unorm16x2],
};

/// Which of many it is, see `things::Instance`.
pub const INSTANCE: VertexBufferLayout = VertexBufferLayout {
    array_stride: 80,
    step_mode: VertexStepMode::Instance,
    attributes: &vertex_attr_array![5 => Float32x4, 6 => Float32x4, 7 => Float32x4, 8 => Float32x4, 9 => Float32x4],
};

/// How many shaders share the city among them, each for some of its materials.
pub const PAINTERS: usize = 4;

/// Which of them paints a material. The faces of a stretch are in this order, see `Key::build`.
pub fn painter(material: u8) -> usize {
    const CONCRETE: [M; 5] = [M::Cast, M::Board, M::BoardH, M::Rib, M::Soffit];
    const GROUND: [M; 6] = [M::Asphalt, M::Water, M::Soil, M::Pebble, M::Pave, M::Lawn];
    let is_one_of = |some: &[M]| some.iter().any(|&m| m as u8 == material);
    if is_one_of(&CONCRETE) {
        0
    } else if material == M::Glass as u8 {
        1
    } else if is_one_of(&GROUND) {
        2
    } else {
        3
    }
}

pub struct Solids {
    /// One for each painter, for stretches that are all there.
    pub city: [RenderPipeline; PAINTERS],
    /// The same for stretches that are still appearing.
    pub appearing: [RenderPipeline; PAINTERS],
    /// Its depth only, so that the heavy shader of the city runs about once per pixel later.
    pub city_first: RenderPipeline,
    /// Everything but their leaves.
    pub things: RenderPipeline,
    pub leaves: RenderPipeline,
    /// The same for things that move: they also write down how far.
    pub movers: RenderPipeline,
    pub folk: RenderPipeline,
    pub birds: RenderPipeline,
    pub shadows: DepthOnly,
    /// The city from above.
    pub heights: RenderPipeline,
    /// The lawns from above, see grass.rs.
    pub lawns: RenderPipeline,
}

pub struct DepthOnly {
    pub city: RenderPipeline,
    pub things: RenderPipeline,
    pub leaves: RenderPipeline,
    pub folk: RenderPipeline,
}

impl Solids {
    /// `layouts`: the groups for the frame, for the surfaces and for the view. `baked`: whether the city looks up its light.
    pub fn new(gpu: &Gpu, layouts: &[&BindGroupLayout; 3], baked: bool) -> Self {
        let city = wgsl!(
            "common" "frame" "noise" "surface" "graphic" "place" "concrete" "stains" "paving" "road" "ground" "hall"
            "fallen" "fittings" "panes" "skyline" "window" "rooms" "city" "lawn_map"
        );
        let light = if baked { wgsl!("baked_share" "baked_find") } else { wgsl!("baked_none") };
        let city = gpu.module("city", &[city, light].concat());
        let city_depth = gpu.module("city depth", wgsl!("common" "frame" "noise" "surface" "city_depth"));
        let thing = gpu.module(
            "things",
            wgsl!(
                "common" "frame" "noise" "surface" "graphic" "instance" "instance_paint" "thing_place" "leaves" "coachwork"
                "vehicle" "cabin" "furniture" "thing" "thing_depth"
            ),
        );
        let folk = wgsl!(
            "common" "frame" "noise" "surface" "instance" "instance_paint" "folk_pose" "cloth" "tops" "legwear" "skin"
            "belongings" "folk" "folk_depth"
        );
        let folk = gpu.module("folk", &[&skeleton(), folk].concat());
        let bird = gpu.module("birds", wgsl!("common" "frame" "noise" "surface" "bird"));

        let (still, pictures) = (still(), pictures());
        let draw = |look: Look| gpu.pipeline(&Look { layouts, depth: Some(true), ..look });
        // the light's way is longer for the back of what casts a shadow, but nothing here is solid all through: draw both sides,
        // and move them away a little
        let bias = DepthBiasState { constant: 4, slope_scale: 1.6, clamp: 0. };
        let (stretch, instance) = (&[CORNER, STRETCH], &[CORNER, INSTANCE]);
        let depth = |label, module, vertex, fragment, buffers| {
            draw(Look { buffers, bias, ..Look::new(label, module, vertex, fragment) })
        };
        let paint_city = |entry| {
            let vertex = if baked { "city_vertex_baked" } else { "city_vertex" };
            let buffers: &[_] = if baked { &[CORNER, STRETCH, BAKED] } else { stretch };
            let look = Look::new(entry, &city, vertex, Some(entry));
            draw(Look { buffers, targets: &still, cull: Some(Face::Back), ..look })
        };
        Self {
            city: ["paint_concrete", "paint_window", "paint_ground", "paint_fitting"].map(paint_city),
            appearing: ["appearing_concrete", "appearing_window", "appearing_ground", "appearing_fitting"]
                .map(paint_city),
            city_first: draw(Look {
                buffers: stretch,
                cull: Some(Face::Back),
                ..Look::new("city first", &city_depth, "city_depth", None)
            }),
            things: draw(Look {
                buffers: instance,
                targets: &still,
                ..Look::new("things", &thing, "thing_vertex", Some("thing_paint"))
            }),
            leaves: draw(Look {
                buffers: instance,
                targets: &still,
                ..Look::new("leaves", &thing, "thing_vertex", Some("leaf_paint"))
            }),
            movers: draw(Look {
                buffers: instance,
                targets: &pictures,
                ..Look::new("movers", &thing, "thing_vertex", Some("thing_paint"))
            }),
            folk: draw(Look {
                buffers: instance,
                targets: &pictures,
                ..Look::new("folk", &folk, "folk_vertex", Some("folk_paint"))
            }),
            birds: draw(Look { targets: &still, ..Look::new("birds", &bird, "bird_wing", Some("paint_bird")) }),
            shadows: DepthOnly {
                city: depth("shadow of the city", &city_depth, "city_depth", None, stretch),
                things: depth("shadow of things", &thing, "thing_depth_vertex", None, instance),
                leaves: depth("shadow of leaves", &thing, "thing_depth_vertex", Some("thing_depth_paint"), instance),
                folk: depth("shadow of folk", &folk, "folk_depth_vertex", None, instance),
            },
            heights: draw(Look { buffers: stretch, ..Look::new("heights", &city_depth, "city_depth", None) }),
            lawns: draw(Look {
                buffers: stretch,
                targets: &grass::map_targets(),
                ..Look::new("lawns", &city, "city_vertex", Some("map_lawn"))
            }),
        }
    }
}

/// The pictures that everything solid is drawn into.
fn pictures() -> [ColorTargetState; 4] {
    [target(BYTES, None), target(LIGHT, None), target(LIGHT, None), target(TextureFormat::Rg16Float, None)]
}

/// The same for what does not move: nothing goes into the last one.
pub fn still() -> [ColorTargetState; 4] {
    let mut all = pictures();
    all[3].write_mask = ColorWrites::empty();
    all
}

/// What shaders/folk_pose.wgsl has to know about the skeleton: its joints at rest and which way the arms point then.
pub fn skeleton() -> String {
    let point = |p: &Vec3| {
        let [x, y, z] = p.as_vec3().to_array();
        format!("vec3f({x:?}, {y:?}, {z:?})")
    };
    let (bones, phases, clips, ride) = (gait::BONES, gait::PHASES, Clip::ALL.len(), Clip::Ride as u32);
    let [arm_x, arm_y, _] = gait::ARM.as_vec3().to_array();
    let rest: Vec<_> = gait::REST.iter().map(point).collect();
    format!(
        "const BONES = {bones}u;\nconst PHASES = {phases}.0;\nconst CLIPS = {clips}.0;\nconst RIDE = {ride}.0;\n\
         const ARM_X = {arm_x:?};\nconst ARM_Y = {arm_y:?};\nconst REST = array<vec3f, {bones}>({});\n",
        rest.join(", ")
    )
}

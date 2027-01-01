//! The city as rays meet it, for graphics cards whose shaders can trace them: `Features::EXPERIMENTAL_RAY_QUERY`.
//!
//! Every square of the city and every kind of tree and of moving thing gets a net round its triangles, once. What stands
//! still goes into one scene, which stays as long as the city; what moves goes into another, made anew for every picture.
//! A shader that has met a triangle looks up what that belongs to, a [`Member`], and what its corners look like.
//!
//! People bend, which a net cannot follow. So there are nets for a few moments of a step, and everybody gets the one that
//! fits best.
//!
//! Shaders: `shaders/rays/`, and all whose name ends in `_traced`.

use std::f32::consts::TAU;

use bytemuck::{Pod, Zeroable};
use tabletop_gen::draw::{Figure, Placed, Thing};
use wgpu::*;

use crate::gpu::*;
use crate::shapes::*;

/// What is found out with rays, on a graphics card that can trace them. The rest is guessed, as on all others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Traced {
    /// How much light comes from all sides: from the sky, sunny walls, lit windows.
    pub sky: bool,
    /// What stands in the light of the sun or the moon.
    pub sun: bool,
    /// What water and glass mirror.
    pub mirrors: bool,
    /// Without any of these: how much light comes from all sides is found once and then only looked up, see `baked.rs`.
    pub baked: bool,
}
impl Traced {
    pub const ALL: Self = Self { sky: true, sun: true, mirrors: true, baked: false };
    pub const NONE: Self = Self { sky: false, sun: false, mirrors: false, baked: false };
    pub const BAKED: Self = Self { baked: true, ..Self::NONE };

    pub fn any(self) -> bool {
        self != Self::NONE
    }
    /// Whether rays go out from the pixels of every picture.
    pub fn seeks(self) -> bool {
        self.sky || self.sun || self.mirrors
    }
    /// Whether light is baked. Rays from every pixel know better.
    pub fn bakes(self) -> bool {
        self.baked && !self.seeks()
    }
}

/// What a device needs on top of `limits` so that rays can be traced on it. It also has to have the feature for that.
pub fn limits_for_rays(limits: Limits) -> Limits {
    Limits {
        max_storage_buffers_per_shader_stage: limits.max_storage_buffers_per_shader_stage.max(8),
        // what stands still, and what moves
        max_acceleration_structures_per_shader_stage: 2,
        ..limits.using_minimum_supported_acceleration_structure_values()
    }
}

/// What a ray may look for among all that stands still.
pub mod stands {
    /// houses, streets and trees
    pub const CITY: u8 = 1;
    /// the ground of the paper look
    pub const SHEETS: u8 = 2;
    /// that of the realistic one
    pub const SLOPES: u8 = 4;
    pub const WATER: u8 = 8;
}
/// And among all that moves.
pub mod moves {
    /// vehicles and things in the street
    pub const THINGS: u8 = 1;
    /// people and dogs
    pub const FOLK: u8 = 2;
    /// those of trees nearby
    pub const LEAVES: u8 = 4;
}
/// What a member is.
pub mod sort {
    pub const SQUARE: u32 = 0;
    pub const POND: u32 = 1;
    pub const THING: u32 = 2;
    pub const SOMEBODY: u32 = 3;
    pub const LEAF: u32 = 4;
    /// Only shaders say so, of what has no member.
    pub const TREE: u32 = 5;
}

/// Something in a scene, as in `shaders/rays/scene.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct Member {
    first: u32,
    base: u32,
    paint: [u8; 4],
    sort: u32,
}

/// A shape that rays can meet.
#[derive(Clone)]
pub struct Net {
    blas: Blas,
    first: u32,
    base: u32,
}

/// A net that is still to be made.
struct Waiting {
    blas: Blas,
    places: Buffer,
    size: BlasTriangleGeometrySizeDescriptor,
    first_vertex: u32,
    first_index: u32,
}

pub struct Rays {
    pub layout: BindGroupLayout,
    pub group: BindGroup,
    still: Tlas,
    moving: Tlas,
    movers: Buffer,
    /// what moves in this picture, in the same order as in the scene
    list: Vec<Member>,
    /// how many there were in the picture before
    before: usize,
    indices: Buffer,
    waiting: Vec<Waiting>,
    /// the scene that stands still has been made
    stands: bool,
}

impl Rays {
    /// `squares`: what stays where it is, what a ray may look for there, and its sort. `trees`: their kinds in the same order
    /// as `places`, and how many there are of each. `most`: how many things may move at once.
    pub fn new(
        gpu: &Gpu,
        buffers: &Buffers,
        squares: &[(&Block, u8, u32)],
        trees: &[(Shape, u32)],
        places: &[Placed],
        most: usize,
    ) -> Self {
        let scene = |label, most: usize| {
            gpu.device.create_tlas(&CreateTlasDescriptor {
                label: Some(label),
                max_instances: most.max(1) as u32,
                flags: AccelerationStructureFlags::PREFER_FAST_TRACE,
                update_mode: AccelerationStructureUpdateMode::Build,
            })
        };
        let mut waiting = vec![];
        let mut still = scene("still scene", squares.len() + places.len());
        let mut members = vec![];
        for (block, mask, sort) in squares {
            let net = net(gpu, &mut waiting, &buffers.solid[0], &block.shape(), None);
            still[members.len()] = Some(instance(&net.blas, UPRIGHT, *mask));
            members.push(Member { first: net.first, base: net.base, paint: [0; 4], sort: *sort });
        }
        let kinds: Vec<Net> =
            trees.iter().map(|(shape, _)| net(gpu, &mut waiting, &buffers.trees[0], shape, None)).collect();
        let kinds = kinds.iter().zip(trees).flat_map(|(net, (_, count))| std::iter::repeat_n(net, *count as usize));
        for (i, (net, at)) in kinds.zip(places).enumerate() {
            still[members.len() + i] = Some(instance(&net.blas, rows(&at.m), stands::CITY));
        }

        let moving = scene("moving scene", most);
        let movers = gpu.buffer("movers", BufferUsages::STORAGE, (most.max(1) * size_of::<Member>()) as u64);
        let members = gpu.filled("squares", BufferUsages::STORAGE, &members);
        let kinds = [Kind::Scene, Kind::Scene, Kind::List, Kind::List, Kind::List, Kind::List];
        let layout = gpu.layout("rays", ShaderStages::FRAGMENT, &kinds);
        let lists = [&buffers.indices, &buffers.solid[1], &members, &movers].map(Buffer::as_entire_binding);
        let resources: Vec<_> = [still.as_binding(), moving.as_binding()].into_iter().chain(lists).collect();
        Self {
            group: gpu.bind("rays", &layout, &resources),
            layout,
            still,
            moving,
            movers,
            list: Vec::with_capacity(most),
            before: 0,
            indices: buffers.indices.clone(),
            waiting,
            stands: false,
        }
    }

    /// A net for something that moves. `places`: where its corners are, if not where they were modelled.
    pub fn net(&mut self, gpu: &Gpu, buffers: &Buffers, shape: &Shape, places: Option<&[[f32; 3]]>) -> Net {
        net(gpu, &mut self.waiting, &buffers.solid[0], shape, places)
    }

    /// Begins the scene of another picture.
    pub fn begin(&mut self) {
        self.list.clear();
    }
    /// Puts something into it, if there is anything to see of it. `paint`: the square root of the colour of those parts that
    /// come in many.
    pub fn put(&mut self, net: &Net, to_world: [f32; 12], mask: u8, sort: u32, paint: [u8; 4]) {
        let i = self.list.len();
        if i < self.moving.get().len() && has_size(&to_world) {
            self.moving[i] = Some(instance(&net.blas, to_world, mask));
            self.list.push(Member { first: net.first, base: net.base, paint, sort });
        }
    }

    /// Whether what stands still is there for rays to meet.
    pub fn stands(&self) -> bool {
        self.stands
    }
    /// Makes the scene, and all nets that are missing.
    pub fn build(&mut self, gpu: &Gpu, encoder: &mut CommandEncoder) {
        for i in self.list.len()..self.before {
            self.moving[i] = None;
        }
        self.before = self.list.len();
        gpu.write(&self.movers, &self.list);
        let nets: Vec<_> = self.waiting.iter().map(|w| w.entry(&self.indices)).collect();
        let still = (!self.stands).then_some(&self.still);
        encoder.build_acceleration_structures(&nets, still.into_iter().chain([&self.moving]));
        drop(nets);
        self.waiting.clear();
        self.stands = true;
    }
}

fn net(gpu: &Gpu, waiting: &mut Vec<Waiting>, solid: &Buffer, shape: &Shape, places: Option<&[[f32; 3]]>) -> Net {
    let size = BlasTriangleGeometrySizeDescriptor {
        vertex_format: VertexFormat::Float32x3,
        vertex_count: shape.corners,
        index_format: Some(IndexFormat::Uint32),
        index_count: Some(shape.indices.len() as u32),
        flags: AccelerationStructureGeometryFlags::OPAQUE,
    };
    let descriptor = CreateBlasDescriptor {
        label: Some("net"),
        flags: AccelerationStructureFlags::PREFER_FAST_TRACE,
        update_mode: AccelerationStructureUpdateMode::Build,
    };
    let sizes = BlasGeometrySizeDescriptors::Triangles { descriptors: vec![size.clone()] };
    let blas = gpu.device.create_blas(&descriptor, sizes);
    let (first, base) = (shape.indices.start, shape.base as u32);
    let (places, first_vertex) = match places {
        Some(places) => (gpu.filled("places", BufferUsages::BLAS_INPUT, places), 0),
        None => (solid.clone(), base),
    };
    waiting.push(Waiting { blas: blas.clone(), places, size, first_vertex, first_index: first });
    Net { blas, first, base }
}
impl Waiting {
    fn entry<'a>(&'a self, indices: &'a Buffer) -> BlasBuildEntry<'a> {
        let geometry = BlasTriangleGeometry {
            size: &self.size,
            vertex_buffer: &self.places,
            first_vertex: self.first_vertex,
            vertex_stride: size_of::<[f32; 3]>() as u64,
            index_buffer: Some(indices),
            first_index: Some(self.first_index),
            transform_buffer: None,
            transform_buffer_offset: None,
        };
        BlasBuildEntry { blas: &self.blas, geometry: BlasGeometries::TriangleGeometries(vec![geometry]) }
    }
}

fn instance(blas: &Blas, to_world: [f32; 12], mask: u8) -> TlasInstance {
    TlasInstance::new(blas, to_world, 0, mask, 0, AccelerationStructureInstanceFlags::empty())
}

/// Something that stands where it was modelled.
const UPRIGHT: [f32; 12] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];

/// Whether something in this place is any larger than a thousandth of itself. What comes or goes shrinks to nothing, and from
/// there no way leads back to how it was modelled. A graphics card needs that way for every ray, so Vulkan forbids such places.
fn has_size(m: &[f32; 12]) -> bool {
    let [a, b, c, _, d, e, f, _, g, h, i, _] = *m;
    let volume = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);
    volume.abs() > 1e-9
}

/// Where things are, as three rows of a matrix: the same as in `shaders/shapes.wgsl`.
pub fn rows(m: &[[f32; 4]; 3]) -> [f32; 12] {
    std::array::from_fn(|i| m[i / 4][i % 4])
}
pub fn thing(t: &Thing) -> [f32; 12] {
    let ([x, y, z, size], [a, b, c, _]) = (t.a, t.b);
    let long = (a * a + b * b + c * c).sqrt().max(1e-9);
    let ahead = [a / long, b / long, c / long];
    let flat = ahead[0].hypot(ahead[2]).max(1e-9);
    let right = [-ahead[2] / flat, 0.0, ahead[0] / flat];
    let up = [
        right[1] * ahead[2] - right[2] * ahead[1],
        right[2] * ahead[0] - right[0] * ahead[2],
        right[0] * ahead[1] - right[1] * ahead[0],
    ];
    let row = |k: usize, at: f32| [ahead[k] * size, up[k] * size, right[k] * size, at];
    rows(&[row(0, x), row(1, y), row(2, z)])
}
pub fn figure(f: &Figure) -> [f32; 12] {
    let ([x, y, z, size], [a, c, ..]) = (f.a, f.b);
    rows(&[[a * size, 0.0, -c * size, x], [0.0, size, 0.0, y], [c * size, 0.0, a * size, z]])
}

/// Moments of a step for which there are nets.
const STEPS: usize = 8;
/// How somebody holds themselves: standing, sitting, then at so many moments of a step.
pub const POSES: usize = 2 + STEPS;
/// Which of these fits best.
pub fn pose_of(f: &Figure) -> usize {
    let [_, _, phase, stride] = f.b;
    if stride < -0.5 {
        1
    } else if stride < 0.25 {
        0
    } else {
        2 + ((phase / TAU * STEPS as f32).round() as i64).rem_euclid(STEPS as i64) as usize
    }
}
/// Where the corners of somebody are in one of these poses: the same as `figure` in `shaders/shapes.wgsl`, but without what
/// not everybody has.
pub fn posed(places: &[[f32; 3]], finishes: &[Finish], pose: usize) -> Vec<[f32; 3]> {
    let sits = pose == 1;
    let (stride, phase) = if pose < 2 { (0.0, 0.0) } else { (0.9, (pose - 2) as f32 / STEPS as f32 * TAU) };
    let half = TAU / 2.0;
    let turn = |[x, y]: [f32; 2], a: f32, [u, v]: [f32; 2]| {
        let ((s, c), x, y) = (a.sin_cos(), x - u, y - v);
        [c * x - s * y + u, s * x + c * y + v]
    };
    let corner = |([x, y, z], f): (&[f32; 3], &Finish)| {
        let (part, limb, hip) = (f.mat[1], f.mat[3], f.uv[0]);
        if (7..=10).contains(&part) {
            return [0.0, 1.2, 0.0];
        }
        let mut q = [*x, *y];
        match limb {
            0 => q[0] += (q[1] - 0.9) * 0.05 * stride,
            1..=4 => {
                let a = phase + if limb & 1 == 0 { half } else { 0.0 };
                if limb > 2 {
                    let shin = if sits { 1.44 } else { stride * (0.12 + 0.95 * (a + 0.25).cos().max(0.0)) };
                    q = turn(q, -shin, [hip, 0.5]);
                }
                let thigh = if sits { 1.48 } else { stride * (0.46 * a.sin() + 0.04) };
                q = turn(q, thigh, [hip, 0.92]);
            }
            _ => {
                let a = phase + if limb == 5 { half } else { 0.0 };
                let swing = if sits { 0.55 } else { stride * 0.42 * a.sin() + 0.04 };
                q = turn(q, swing, [0.0, 1.4]);
            }
        }
        q[1] -= 0.075 * stride * stride * phase.sin().powi(2) + if sits { 0.36 } else { 0.0 };
        [q[0], q[1], *z]
    };
    places.iter().zip(finishes).map(corner).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tabletop_gen::people;

    #[test]
    fn everybody_keeps_their_feet_on_the_ground() {
        let mesh = people::person(true);
        let places: Vec<_> = mesh.v.iter().map(|v| v.pos).collect();
        let finish = |v: &tabletop_gen::builder::Vertex| Finish { nor: v.nor, uv: v.uv, mat: v.mat, col: v.col };
        let finishes: Vec<_> = mesh.v.iter().map(finish).collect();
        for pose in (0..POSES).filter(|p| *p != 1) {
            let ys = posed(&places, &finishes, pose).into_iter().map(|p| p[1]);
            let (low, high) = ys.fold((f32::MAX, f32::MIN), |(a, b), y| (a.min(y), b.max(y)));
            assert!((-0.09..0.09).contains(&low) && (1.7..1.85).contains(&high), "pose {pose}: from {low} to {high}");
        }
    }

    #[test]
    fn everybody_gets_the_pose_that_fits() {
        let pose = |phase, stride| pose_of(&Figure { b: [1.0, 0.0, phase, stride], ..Default::default() });
        assert_eq!([pose(0.0, -1.0), pose(3.0, 0.0), pose(0.1, 0.9), pose(TAU * 3.0 - 0.1, 0.9)], [1, 0, 2, 2]);
        assert_eq!([pose(TAU / 8.0, 0.9), pose(TAU / 2.0, 0.9)], [3, 6]);
    }

    #[test]
    fn what_has_shrunk_to_nothing_is_left_out() {
        let is_met = |size| {
            let thing = thing(&Thing { a: [5.0, 1.0, -3.0, size], b: [3.0, 1.0, -4.0, 0.0], col: [0; 4] });
            let figure = figure(&Figure { a: [5.0, 1.0, -3.0, size], b: [0.6, -0.8, 0.0, 0.0], ..Default::default() });
            [has_size(&thing), has_size(&figure)]
        };
        assert_eq!(
            [is_met(0.0), is_met(1e-4), is_met(0.01), is_met(1.0)],
            [[false; 2], [false; 2], [true; 2], [true; 2]]
        );
        assert!(has_size(&UPRIGHT));
    }

    #[test]
    fn a_thing_faces_where_it_is_headed() {
        let t = Thing { a: [5.0, 1.0, -3.0, 2.0], b: [0.0, 0.0, -4.0, 0.0], col: [0; 4] };
        let m = thing(&t);
        let at = |p: [f32; 3]| -> [f32; 3] {
            std::array::from_fn(|r| m[r * 4] * p[0] + m[r * 4 + 1] * p[1] + m[r * 4 + 2] * p[2] + m[r * 4 + 3])
        };
        // one metre ahead of it, above it, and to its right
        assert_eq!(
            [at([1.0, 0.0, 0.0]), at([0.0, 1.0, 0.0]), at([0.0, 0.0, 1.0])],
            [[5.0, 1.0, -5.0], [5.0, 3.0, -3.0], [7.0, 1.0, -3.0]]
        );
    }
}

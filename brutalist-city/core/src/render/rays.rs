//! The city as rays meet it, for graphics cards whose shaders can trace them: `Features::EXPERIMENTAL_RAY_QUERY`.
//!
//! Every stretch of the city and every kind of thing has a tree of boxes around its triangles, made once. All that stands
//! around the camera goes into one more tree above these, made anew in every frame. A shader that has met a triangle looks up
//! in a list what that belongs to: a [`Member`] of the scene, and one of its [`Side`]s, each of which has a single color.
//!
//! People bend, which such a tree cannot follow. So everybody nearby is posed on the graphics card first, and all of them get
//! a tree together.
//!
//! Shaders: rays.wgsl, met.wgsl, folk_rays.wgsl, all_round_rays.wgsl, and all whose name ends in `_traced`.

use super::bake::half;
use super::gpu::{Gpu, Holds, wgsl};
use super::solid::skeleton;
use super::things::{Instance, Place, Stock, thing};
use crate::builder::{M, Prop, Vertex};
use crate::kinds::Kind;
use crate::people;
use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Vec3};
use std::ops::Range;
use wgpu::*;

/// What is found out with rays, on a card that can trace them. The rest is guessed, as it is on all other cards. And what they may
/// meet, apart from the city itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Traced {
    /// What water, glass and wet ground reflect.
    pub mirrors: bool,
    /// What stands in the light of a lamp.
    pub lamps: bool,
    /// How much of the sky one sees from a point.
    pub sky: bool,
    /// What the sunny parts of the street throw back.
    pub bounce: bool,
    /// Cars, trees and whatever else stands around.
    pub things: bool,
    pub people: bool,
    /// Rays pass between leaves. Without this, a twig is as solid as the sheet that its leaves are cut out of.
    pub leaves: bool,
    /// Things that stay where they are share one tree with all others in their stretch.
    pub gathered: bool,
    /// The tree around people is built with care, which takes longer and makes rays faster.
    pub careful: bool,
}

impl Traced {
    pub const ALL: Self = Self::without(0);
    pub const NONE: Self = Self::without(!0);

    /// All but some: a bit for each field that is left out, in their order. For measuring what each costs.
    pub const fn without(parts: u32) -> Self {
        const fn has(parts: u32, i: u32) -> bool {
            parts >> i & 1 == 0
        }
        Self {
            mirrors: has(parts, 0),
            lamps: has(parts, 1),
            sky: has(parts, 2),
            bounce: has(parts, 3),
            things: has(parts, 4),
            people: has(parts, 5),
            leaves: has(parts, 6),
            gathered: has(parts, 7),
            careful: has(parts, 8),
        }
    }
}

/// What a device needs so that the city can trace rays on it, on top of `limits`. It also has to have the feature for that.
pub fn limits_for_rays(limits: Limits) -> Limits {
    Limits {
        max_storage_buffers_per_shader_stage: limits.max_storage_buffers_per_shader_stage.max(8),
        max_sampled_textures_per_shader_stage: limits.max_sampled_textures_per_shader_stage.max(24),
        ..limits
    }
    .using_minimum_supported_acceleration_structure_values()
}

/// Faces that the list of quads has triangles for: more than any stretch has.
pub const QUADS: usize = 120_000;

/// Members that the scene has room for.
const MOST_MEMBERS: usize = 3072;
/// Faces that the list has room for, those of people first, then those of things.
const MOST_SIDES: u32 = 1 << 20;
/// Triangles of people, and how many of them one job of the shader poses.
const MOST_POSED: u32 = 100_000;
const JOB: u32 = 64;
const MOST_JOBS: usize = 4096;

/// How far away things and people are still met, in meters.
pub const THINGS_MET: f64 = 170.;
pub const FOLK_MET: f64 = 70.;
/// People closer than that have twice as many triangles.
const FOLK_NEAR: f64 = 14.;

/// Which sorts of things a ray looks for: `CITY` and what follows in rays.wgsl.
mod sort {
    pub const CITY: u8 = 1;
    pub const THING: u8 = 2;
    pub const FOLK: u8 = 4;
    /// Towers on the skyline.
    pub const FAR: u8 = 8;
}

/// One face, as `Side` in shaders/rays.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
struct Side {
    normal: [i8; 3],
    open: u8,
    /// The square root of its color.
    color: [u8; 3],
    mat: u8,
    /// Of leaves: the sheet they are cut out of.
    seed: u8,
    /// The kind of window it is or stands beside, with the flags for indoors and for the light of that window.
    pane: u8,
    light: [u8; 2],
    /// Meters across and up, times 64.
    size: [u16; 2],
    /// Where on the face its first and its third corner are.
    uv: [f32; 4],
}

/// Something in the scene, as `Member` in shaders/rays.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
struct Member {
    /// The number of its first face, and of the first one of its leaves.
    first: u32,
    leaves: u32,
    /// The square root of the color of those parts that come in many, then which of its lights are on.
    paint: [u8; 4],
    /// Light indoors from the sky, -1 outdoors, and from lamps.
    light: [u16; 2],
}

impl Member {
    /// Something out in the open that has its colors from its faces alone.
    fn plain(first: u32, leaves: u32) -> Self {
        Self { first, leaves, paint: [0; 4], light: [half(-1.), 0] }
    }
}

/// Up to [`JOB`] triangles of somebody, as `Part` in shaders/folk_rays.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct Part {
    somebody: u32,
    triangles: u32,
    first_index: u32,
    first_corner: u32,
    to: u32,
}

/// Which lamps shine on each part of the avenue, for whatever a ray has met there. `lamps_along` in shaders/met.wgsl.
pub struct LampsAlong {
    parts: Vec<[u32; Self::ROOM]>,
}

impl LampsAlong {
    const PARTS: usize = 64;
    const LONG: f32 = 8.;
    const FROM: f32 = -96.;
    /// How many there are, and then which.
    const ROOM: usize = 16;
    pub const BYTES: u64 = (Self::PARTS * Self::ROOM * 4) as u64;

    /// `lamps`: as in shaders/lamp.wgsl.
    pub fn new(lamps: &[[f32; 8]]) -> Self {
        let along = |part: usize| {
            let from = Self::FROM + part as f32 * Self::LONG;
            let mut near: Vec<(f32, u32)> = (0..)
                .zip(lamps)
                .filter_map(|(i, &[_, _, z, reach, r, g, b, _])| {
                    let away = (from - z).max(z - from - Self::LONG).max(0.);
                    (away < reach).then(|| ((r + g + b) / (away * away + 9.), i))
                })
                .collect();
            near.sort_by(|a, b| b.0.total_cmp(&a.0));
            near.truncate(Self::ROOM - 1);
            let mut list = [0; Self::ROOM];
            list[0] = near.len() as u32;
            list[1..=near.len()].iter_mut().zip(&near).for_each(|(to, (_, i))| *to = *i);
            list
        };
        Self { parts: (0..Self::PARTS).map(along).collect() }
    }

    pub fn bytes(&self) -> &[u8] {
        bytemuck::cast_slice(&self.parts)
    }
}

/// Triangles made of quads, and the tree that is still to be built for them.
struct Waiting {
    tree: Blas,
    vertices: Buffer,
    /// Bytes from one of them to the next.
    stride: u64,
    parts: Vec<Quads>,
}

struct Quads {
    size: BlasTriangleGeometrySizeDescriptor,
    first_index: u32,
}

impl Quads {
    /// `faces`: which of the quads in their buffer.
    fn new(faces: Range<u32>, solid: bool) -> Self {
        let flags = if solid {
            AccelerationStructureGeometryFlags::OPAQUE
        } else {
            AccelerationStructureGeometryFlags::empty()
        };
        let size = BlasTriangleGeometrySizeDescriptor {
            vertex_format: VertexFormat::Float32x3,
            vertex_count: faces.end * 4,
            index_format: Some(IndexFormat::Uint32),
            index_count: Some(faces.len() as u32 * 6),
            flags,
        };
        Self { size, first_index: faces.start * 6 }
    }
}

/// A stretch of the city in the scene.
pub struct Stretch {
    tree: Blas,
    sides: Range<u32>,
    /// The things in it.
    things: Option<Shape>,
}

/// A kind of thing in the scene.
struct Shape {
    tree: Blas,
    sides: Range<u32>,
    /// The number of the first one of its leaves.
    leaves: u32,
}

/// The same once more, to make copies of. Leaves come after all other faces.
struct Model {
    corners: Vec<Vec3>,
    sides: Vec<Side>,
    leaves: usize,
}

/// Everything that rays need.
pub struct Rays {
    traced: Traced,
    pub scene: Tlas,
    pub sides: Buffer,
    pub members: Buffer,
    /// The sheets that leaves are cut out of.
    pub sheets: TextureView,
    /// See [`LampsAlong`].
    pub lamps: Buffer,
    /// Of this frame, in the same order as in `scene`.
    list: Vec<Member>,
    /// Which places in `sides` are taken, in order.
    taken: Vec<Range<u32>>,
    quads: Buffer,
    waiting: Vec<Waiting>,
    /// By the number of a [`Kind`]. None for small plants, which rays pass by.
    shapes: Vec<Option<Shape>>,
    models: Vec<Option<Model>>,
    folk: Option<Folk>,
}

/// Everybody nearby.
struct Folk {
    pipeline: ComputePipeline,
    layout: BindGroupLayout,
    tree: Blas,
    poses: TextureView,
    corners: Buffer,
    triangles: Buffer,
    /// Where the corners of all their triangles are in this frame.
    places: Buffer,
    jobs: Buffer,
    list: Vec<Part>,
    /// Triangles in this frame.
    count: u32,
}

impl Rays {
    /// `quads`: the triangles of everything that is made of these. `things`: by the number of a [`Kind`].
    pub fn new(gpu: &Gpu, traced: Traced, quads: &Buffer, things: &mut Stock, sheets: &TextureView) -> Self {
        let list = |label, bytes| gpu.buffer(label, BufferUsages::STORAGE, bytes);
        let mut rays = Self {
            traced,
            scene: gpu.device.create_tlas(&CreateTlasDescriptor {
                label: Some("scene"),
                max_instances: MOST_MEMBERS as u32,
                flags: AccelerationStructureFlags::PREFER_FAST_TRACE,
                update_mode: AccelerationStructureUpdateMode::Build,
            }),
            sides: list("sides", u64::from(MOST_SIDES) * size_of::<Side>() as u64),
            members: list("members", (MOST_MEMBERS * size_of::<Member>()) as u64),
            sheets: sheets.clone(),
            lamps: list("lamps along", LampsAlong::BYTES),
            list: Vec::new(),
            taken: std::iter::once(0..MOST_POSED).collect(),
            quads: quads.clone(),
            waiting: Vec::new(),
            shapes: Vec::new(),
            models: Vec::new(),
            folk: None,
        };
        let corners = std::mem::take(&mut things.corners);
        for (i, &kind) in Kind::ALL.iter().enumerate() {
            let model = model(kind, &things.place(i, 1), &corners);
            let shape = model.as_ref().and_then(|m| rays.shape(gpu, "thing", &m.corners, &m.sides, m.leaves));
            rays.shapes.push(shape);
            rays.models.push(model);
        }
        rays
    }

    /// How rays meet something. `leaves`: the first face that is one.
    fn shape(&mut self, gpu: &Gpu, label: &str, corners: &[Vec3], sides: &[Side], leaves: usize) -> Option<Shape> {
        let (leaves, all) = (leaves as u32, sides.len() as u32);
        let place = self.take(gpu, sides)?;
        let parts = [(0..leaves, true), (leaves..all, false)];
        let parts = parts.into_iter().filter(|(faces, _)| !faces.is_empty());
        let parts = parts.map(|(faces, solid)| Quads::new(faces, solid)).collect();
        let corners: Vec<[f32; 3]> = corners.iter().map(Vec3::to_array).collect();
        let vertices = gpu.filled(label, BufferUsages::BLAS_INPUT, &corners);
        let tree = self.plant(gpu, label, vertices, 12, parts);
        Some(Shape { tree, leaves: place.start + leaves, sides: place })
    }

    /// All that stands in a stretch, as one. Else a ray has to be turned into the space of every single thing whose box it comes
    /// through, and there are a thousand.
    fn gather(&mut self, gpu: &Gpu, props: &[Prop]) -> Option<Shape> {
        let models: Vec<_> = props.iter().filter_map(|p| Some((p, self.models[p.kind as usize].as_ref()?))).collect();
        let faces: usize = models.iter().map(|(_, m)| m.sides.len()).sum();
        if faces == 0 || faces > QUADS {
            return None;
        }
        let (mut corners, mut sides) = (Vec::with_capacity(faces * 4), Vec::with_capacity(faces));
        let mut add = |(p, m): &(&Prop, &Model), faces: Range<usize>| {
            let (turn, at) = turned_and_sized(&thing(p, Vec3::from(p.at).as_dvec3()));
            corners.extend(m.corners[faces.start * 4..faces.end * 4].iter().map(|c| turn * *c + at));
            sides.extend(m.sides[faces].iter().map(|side| side.of(p, turn)));
        };
        models.iter().for_each(|it| add(it, 0..it.1.leaves));
        models.iter().for_each(|it| add(it, it.1.leaves..it.1.sides.len()));
        let leaves = models.iter().map(|(_, m)| m.leaves).sum();
        self.shape(gpu, "things", &corners, &sides, leaves)
    }

    /// Makes a tree, which is built with the next frame.
    fn plant(&mut self, gpu: &Gpu, label: &str, vertices: Buffer, stride: u64, parts: Vec<Quads>) -> Blas {
        let descriptor = CreateBlasDescriptor {
            label: Some(label),
            flags: AccelerationStructureFlags::PREFER_FAST_TRACE,
            update_mode: AccelerationStructureUpdateMode::Build,
        };
        let sizes =
            BlasGeometrySizeDescriptors::Triangles { descriptors: parts.iter().map(|p| p.size.clone()).collect() };
        let tree = gpu.device.create_blas(&descriptor, sizes);
        self.waiting.push(Waiting { tree: tree.clone(), vertices, stride, parts });
        tree
    }

    /// Finds room in the list for these sides. None if it is full.
    fn take(&mut self, gpu: &Gpu, sides: &[Side]) -> Option<Range<u32>> {
        let count = sides.len() as u32;
        let (i, start) = gap(&self.taken, count, MOST_SIDES)?;
        let place = start..start + count;
        self.taken.insert(i, place.clone());
        gpu.queue.write_buffer(&self.sides, u64::from(start) * size_of::<Side>() as u64, bytemuck::cast_slice(sides));
        Some(place)
    }

    /// A stretch has arrived. `corners`: those of its solid faces, which `vertices` begins with. `props`: what stands in it.
    pub fn learn(&mut self, gpu: &Gpu, corners: &[Vertex], vertices: &Buffer, props: &[Prop]) -> Option<Stretch> {
        let sides = sides(corners);
        if sides.is_empty() {
            return None;
        }
        let place = self.take(gpu, &sides)?;
        let parts = vec![Quads::new(0..sides.len() as u32, true)];
        let tree = self.plant(gpu, "stretch", vertices.clone(), size_of::<Vertex>() as u64, parts);
        let gathered = self.traced.things && self.traced.gathered;
        let things = if gathered { self.gather(gpu, props) } else { None };
        Some(Stretch { tree, sides: place, things })
    }

    /// A stretch is gone.
    pub fn forget(&mut self, stretch: &Stretch) {
        let things = stretch.things.as_ref();
        self.taken.retain(|r| *r != stretch.sides && things.is_none_or(|t| *r != t.sides));
        self.waiting.retain(|w| w.tree != stretch.tree && things.is_none_or(|t| w.tree != t.tree));
    }

    /// The meshes of people have arrived. `poses`: see folk_pose.wgsl.
    pub fn add_folk(&mut self, gpu: &Gpu, base: &BindGroupLayout, stock: &Stock, poses: &TextureView) {
        self.folk = Some(Folk::new(gpu, base, stock, poses, self.traced.careful));
    }

    /// Begins the scene of another frame.
    pub fn begin(&mut self) {
        self.list.clear();
        if let Some(folk) = &mut self.folk {
            folk.list.clear();
            folk.count = 0;
        }
    }

    /// Puts a stretch into the scene. `offset`: from the camera to where it begins. `things`: whether what stands in it is met, too.
    /// Tells whether that is done.
    pub fn put_stretch(&mut self, stretch: &Stretch, offset: [f32; 3], is_far: bool, things: bool) -> bool {
        let [x, y, z] = offset;
        let to_scene = [1., 0., 0., x, 0., 1., 0., y, 0., 0., 1., z];
        let sort = if is_far { sort::FAR } else { sort::CITY };
        self.put(&stretch.tree, to_scene, sort, Member::plain(stretch.sides.start, 0));
        if let Some(all) = stretch.things.as_ref().filter(|_| things) {
            self.put(&all.tree, to_scene, sort::THING, Member::plain(all.sides.start, all.leaves));
        }
        stretch.things.is_some()
    }

    /// Puts a thing into the scene.
    pub fn put_thing(&mut self, kind: usize, it: &Instance) {
        if !self.traced.things {
            return;
        }
        let Some(Shape { tree, sides, leaves }) = &self.shapes[kind] else { return };
        let [r, g, b] = root(paint_of(Kind::ALL[kind], it[5]));
        let light = [it[8], it[9]].map(half);
        let member = Member { first: sides.start, leaves: *leaves, paint: [r, g, b, it[19] as u8], light };
        let tree = tree.clone();
        let (turn, at) = turned_and_sized(it);
        let ([x, y, z], [ax, ay, az]) = (turn.transpose().to_cols_array_2d(), at.to_array());
        let to_scene = [x[0], x[1], x[2], ax, y[0], y[1], y[2], ay, z[0], z[1], z[2], az];
        self.put(&tree, to_scene, sort::THING, member);
    }

    /// Has somebody posed, or something they carry. `somebody`: their number in the list of instances. `away`: how far they are.
    pub fn put_somebody(&mut self, stock: &Stock, model: usize, somebody: u32, away: f64) {
        let Some(folk) = self.folk.as_mut().filter(|_| self.traced.people) else { return };
        let level = if model < people::FIGURES && away < FOLK_NEAR { 2 } else { 3 };
        let Place { first, hard, .. } = stock.place(model, level);
        let triangles = hard.len() as u32 / 3;
        if folk.count + triangles > MOST_POSED || folk.list.len() + triangles.div_ceil(JOB) as usize > MOST_JOBS {
            return;
        }
        for from in (0..triangles).step_by(JOB as usize) {
            folk.list.push(Part {
                somebody,
                triangles: JOB.min(triangles - from),
                first_index: hard.start + from * 3,
                first_corner: first,
                to: folk.count + from,
            });
        }
        folk.count += triangles;
    }

    fn put(&mut self, tree: &Blas, to_scene: [f32; 12], sort: u8, member: Member) {
        let i = self.list.len();
        if i < MOST_MEMBERS {
            let solid = AccelerationStructureInstanceFlags::FORCE_OPAQUE;
            let flags = if self.traced.leaves { AccelerationStructureInstanceFlags::empty() } else { solid };
            self.scene[i] = Some(TlasInstance::new(tree, to_scene, 0, sort, 0, flags));
            self.list.push(member);
        }
    }

    /// Everything is in the scene: builds all trees that are missing, and the one above them. `instances`: everybody who has to be
    /// posed for that is in there.
    pub fn build(&mut self, gpu: &Gpu, base: &BindGroup, instances: &Buffer, encoder: &mut CommandEncoder) {
        if let Some(tree) = self.folk.as_ref().filter(|f| f.count > 0).map(|f| f.tree.clone()) {
            let here = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0.];
            self.put(&tree, here, sort::FOLK, Member::plain(0, u32::MAX));
        }
        let last = self.scene.get().iter().rposition(Option::is_some).map_or(0, |i| i + 1);
        for i in self.list.len()..last {
            self.scene[i] = None;
        }
        gpu.queue.write_buffer(&self.members, 0, bytemuck::cast_slice(&self.list));

        let folk = self.folk.as_ref().filter(|f| f.count > 0);
        if let Some(folk) = folk {
            folk.pose(gpu, base, instances, &self.sides, encoder);
        }
        let mut trees: Vec<_> = self.waiting.iter().map(|w| w.entry(&self.quads)).collect();
        let size = folk.map(|f| Folk::size(f.count));
        trees.extend(folk.zip(size.as_ref()).map(|(folk, size)| BlasBuildEntry {
            blas: &folk.tree,
            geometry: BlasGeometries::TriangleGeometries(vec![BlasTriangleGeometry {
                size,
                vertex_buffer: &folk.places,
                first_vertex: 0,
                vertex_stride: 12,
                index_buffer: None,
                first_index: None,
                transform_buffer: None,
                transform_buffer_offset: None,
            }]),
        }));
        encoder.build_acceleration_structures(&trees, [&self.scene]);
        drop(trees);
        self.waiting.clear();
    }
}

impl Waiting {
    fn entry<'a>(&'a self, quads: &'a Buffer) -> BlasBuildEntry<'a> {
        let geometry = |part: &'a Quads| BlasTriangleGeometry {
            size: &part.size,
            vertex_buffer: &self.vertices,
            first_vertex: 0,
            vertex_stride: self.stride,
            index_buffer: Some(quads),
            first_index: Some(part.first_index),
            transform_buffer: None,
            transform_buffer_offset: None,
        };
        let geometry = BlasGeometries::TriangleGeometries(self.parts.iter().map(geometry).collect());
        BlasBuildEntry { blas: &self.tree, geometry }
    }
}

impl Folk {
    fn new(gpu: &Gpu, base: &BindGroupLayout, stock: &Stock, poses: &TextureView, careful: bool) -> Self {
        let mut kinds = vec![(13, Holds::Texture)];
        kinds.extend((40..44).map(|i| (i, Holds::List)));
        kinds.extend([44, 45].map(|i| (i, Holds::Fill)));
        let layout = gpu.layout("folk for rays", ShaderStages::COMPUTE, &kinds);
        let source = wgsl!(
            "common" "frame" "noise" "surface" "instance" "instance_paint" "folk_pose" "cloth" "tops" "legwear" "skin"
            "belongings" "folk" "side" "folk_rays"
        );
        let module = gpu.module("folk for rays", &[&skeleton(), source].concat());
        let descriptor = CreateBlasDescriptor {
            label: Some("folk"),
            flags: if careful {
                AccelerationStructureFlags::PREFER_FAST_TRACE
            } else {
                AccelerationStructureFlags::PREFER_FAST_BUILD
            },
            update_mode: AccelerationStructureUpdateMode::Build,
        };
        let size = BlasGeometrySizeDescriptors::Triangles { descriptors: vec![Self::size(MOST_POSED)] };
        let places = BufferUsages::STORAGE | BufferUsages::BLAS_INPUT;
        Self {
            pipeline: gpu.worker("folk for rays", &module, "pose_for_rays", &[base, &layout]),
            layout,
            tree: gpu.device.create_blas(&descriptor, size),
            poses: poses.clone(),
            corners: stock.vertices().clone(),
            triangles: stock.indices().clone(),
            places: gpu.buffer("posed folk", places, u64::from(MOST_POSED) * 36),
            jobs: gpu.buffer("folk to pose", BufferUsages::STORAGE, (MOST_JOBS * size_of::<Part>()) as u64),
            list: Vec::new(),
            count: 0,
        }
    }

    fn size(triangles: u32) -> BlasTriangleGeometrySizeDescriptor {
        BlasTriangleGeometrySizeDescriptor {
            vertex_format: VertexFormat::Float32x3,
            vertex_count: triangles * 3,
            index_format: None,
            index_count: None,
            flags: AccelerationStructureGeometryFlags::OPAQUE,
        }
    }

    /// Writes down where their triangles are now, and what each looks like.
    fn pose(&self, gpu: &Gpu, base: &BindGroup, instances: &Buffer, sides: &Buffer, encoder: &mut CommandEncoder) {
        gpu.queue.write_buffer(&self.jobs, 0, bytemuck::cast_slice(&self.list));
        let buffers = [&self.jobs, &self.corners, &self.triangles, instances, &self.places, sides];
        let mut all = vec![(13, BindingResource::TextureView(&self.poses))];
        all.extend((40..).zip(buffers.map(Buffer::as_entire_binding)));
        let group = gpu.bind("folk for rays", &self.layout, &all);
        let mut pass = gpu.work(encoder, "folk for rays");
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, base, &[]);
        pass.set_bind_group(1, &group, &[]);
        pass.dispatch_workgroups(self.list.len() as u32, 1, 1);
    }
}

/// Takes a thing from where it was modeled to its place, as `sized_and_turned` in instance.wgsl does.
fn turned_and_sized(it: &Instance) -> (Mat3, Vec3) {
    let (at, yaw, size, tall, pitch) = (Vec3::new(it[0], it[1], it[2]), it[3], it[4], it[6], it[11]);
    let turn = Mat3::from_rotation_y(yaw) * Mat3::from_rotation_x(-pitch);
    (turn * Mat3::from_diagonal(Vec3::new(size, size * tall, size)), at)
}

/// What rays know about a kind of thing. None for small plants, which they pass by.
fn model(kind: Kind, place: &Place, corners: &[Vertex]) -> Option<Model> {
    if matches!(kind, Kind::Fern | Kind::Grass | Kind::Flowers | Kind::Trail) {
        return None;
    }
    let Place { first, hard, leaves } = place;
    debug_assert!(hard.start == 0 && hard.end == leaves.start, "leaves come last");
    let corners = &corners[*first as usize..][..leaves.end as usize / 6 * 4];
    let mut sides = sides(corners);
    if kind == Kind::Lorry {
        // most boxes are cream, whatever the color of the cab
        for box_side in sides.iter_mut().filter(|s| s.mat == M::Paint as u8 && s.seed == 11) {
            box_side.color = root([0.62, 0.60, 0.54]);
        }
    }
    let corners = corners.iter().map(|v| v.pos.into()).collect();
    Some(Model { corners, sides, leaves: leaves.start as usize / 6 })
}

impl Side {
    /// The same side of a certain thing that stands somewhere, so that nothing else has to be known about that.
    fn of(&self, p: &Prop, turn: Mat3) -> Self {
        let mut side = *self;
        let normal = turn * Vec3::from_array(self.normal.map(f32::from));
        side.normal = (normal.normalize_or_zero() * 127.).to_array().map(|x| x as i8);
        if side.color == [255; 3] {
            side.color = root(paint_of(Kind::ALL[p.kind as usize], p.seed));
        }
        let [sky, lamps] = p.light;
        if sky >= 0. {
            const LAMPS: f32 = 1.55; // SIDE_LAMPS in side.wgsl
            side.pane |= 64;
            side.light = [sky, lamps / LAMPS].map(|x| (x.sqrt() * 255.).round() as u8);
        }
        side
    }
}

/// Finds room for so many in a list of this size, parts of which are taken: between which of these, and where it begins.
fn gap(taken: &[Range<u32>], count: u32, size: u32) -> Option<(usize, u32)> {
    let ends = std::iter::once(0).chain(taken.iter().map(|r| r.end));
    let begins = taken.iter().map(|r| r.start).chain([size]);
    let mut gaps = ends.zip(begins).enumerate();
    gaps.find(|(_, (from, to))| to - from >= count).map(|(i, (from, _))| (i, from))
}

/// What rays know about faces. Every four corners are one.
fn sides(corners: &[Vertex]) -> Vec<Side> {
    corners.as_chunks().0.iter().map(side).collect()
}

fn side(f: &[Vertex; 4]) -> Side {
    const INSIDE_OR_SPILL: u8 = 64 | 128;
    let v = &f[0];
    let is = |m: M| v.mat == m as u8;
    let sum = f.iter().fold(Vec3::ZERO, |sum, v| sum + Vec3::from_array(v.normal.map(f32::from)));
    let mut uv = [f[0].uv[0], f[0].uv[1], f[2].uv[0], f[2].uv[1]];
    let mut seed = v.seed;
    if is(M::Leaf) {
        // the sheet that it is cut out of, see foliage() in leaves.wgsl. The inside of a bush has none
        let sheet = v.size[0].rem_euclid(16.).round() as u8;
        seed = if v.size[0] < 0. { u8::MAX } else { sheet };
        if (sheet <= 2 || sheet == 4) && v.seed & 1 == 1 {
            (uv[0], uv[2]) = (1. - uv[0], 1. - uv[2]);
        }
    }
    let pane = if is(M::Glass) { (v.run / 42).min(5) } else { v.light[0] / 42 };
    let average = |byte: fn(&Vertex) -> u8| (f.iter().map(|v| u32::from(byte(v))).sum::<u32>() / 4) as u8;
    Side {
        normal: (sum.normalize_or_zero() * 127.).to_array().map(|x| x as i8),
        open: average(|v| v.open),
        color: root(color_of(v)),
        mat: v.mat,
        seed,
        pane: pane | v.flags & INSIDE_OR_SPILL,
        light: [average(|v| v.light[0]), average(|v| v.light[1])],
        size: v.size.map(|m| (m.abs() * 64.) as u16),
        uv,
    }
}

/// Square roots, which give dark colors more digits.
fn root(color: [f32; 3]) -> [u8; 3] {
    color.map(|v| (v.sqrt() * 255.).round() as u8)
}

/// What a face looks like from so far away that all of it runs together. The shaders of the materials have the same colors, and
/// everything else about them: concrete.wgsl, paving.wgsl, fittings.wgsl and so on.
fn color_of(v: &Vertex) -> [f32; 3] {
    let mat = |m: M| m as u8;
    let is_inside = v.flags & 64 != 0;
    let tone = f32::from(v.tone) / 255.;
    let part = v.seed;
    match v.mat {
        m if m == mat(M::Soffit) && !is_inside => [0.371, 0.267, 0.191],
        m if m <= mat(M::Soffit) || m == mat(M::Sign) => concrete_mix(tone).map(|c| c * 0.93),
        m if m == mat(M::Far) => concrete_mix(tone).map(|c| c * 0.68),
        m if m == mat(M::Glass) => [0.022; 3],
        m if m == mat(M::Metal) => [0.058, 0.053, 0.038],
        m if m == mat(M::Asphalt) => [0.140, 0.120, 0.110],
        m if m == mat(M::Water) => [0.030, 0.062, 0.054],
        m if m == mat(M::Lamp) => [0.5; 3],
        m if m == mat(M::Soil) => [0.075, 0.095, 0.036],
        m if m == mat(M::Pebble) => [0.27, 0.26, 0.24],
        m if m == mat(M::Glow) => [0.25, 0.10, 0.03],
        m if m == mat(M::Pave) => [0.309, 0.290, 0.267],
        m if m == mat(M::Lawn) => [0.130, 0.175, 0.052],
        m if m == mat(M::Wood) => [0.255, 0.135, 0.060],
        m if m == mat(M::Color) && v.seed >= 200 => [0.440, 0.225, 0.105],
        m if m == mat(M::Color) => ink(f32::from(v.seed) * 0.0731),
        m if m == mat(M::Carpet) => [0.409, 0.064, 0.037],
        m if m == mat(M::Floor) => [0.410, 0.357, 0.330],
        m if m == mat(M::Poster) => [0.404, 0.359, 0.271],
        m if m == mat(M::Words) => [0.30, 0.27, 0.22],
        m if m == mat(M::Downlight) => [0.6; 3],
        m if m == mat(M::Beacon) => [0.2, 0.01, 0.01],
        // from here on things
        m if m == mat(M::Leaf) => leaves(v),
        m if m == mat(M::Bark) => [0.20, 0.175, 0.135],
        m if m == mat(M::Chrome) => [0.42; 3],
        m if m == mat(M::Tyre) => [0.028; 3],
        m if m == mat(M::CarGlass) => [0.020; 3],
        m if m == mat(M::Head) => [0.55; 3],
        m if m == mat(M::Tail) => [0.40, 0.03, 0.02],
        m if m == mat(M::Cabin) => [0.075, 0.065, 0.055],
        m if m == mat(M::BusWin) => [0.10, 0.09, 0.07],
        m if m == mat(M::Cloth) => match part {
            10 => [0.030, 0.031, 0.034],
            11 => [0.56, 0.545, 0.50],
            14 => [0.39, 0.385, 0.36],
            15 => [0.34, 0.335, 0.31],
            16 => [0.54, 0.13, 0.12],
            17 => [0.42, 0.41, 0.39],
            _ => [1.; 3],
        },
        // parts that come in many colors, see `paint_of`
        _ => [1.; 3],
    }
}

/// As in concrete.wgsl.
fn concrete_mix(tone: f32) -> [f32; 3] {
    let (sand, dark) = ((tone * 7.31).fract(), (tone * 3.7).fract());
    if dark > 0.88 {
        return [0.375, 0.372, 0.370];
    }
    if (0.42..=0.60).contains(&sand) {
        return [0.560, 0.475, 0.400];
    }
    let (a, b) = ([0.555, 0.560, 0.545], [0.600, 0.545, 0.465]);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * sand)
}

/// As in graphic.wgsl.
fn ink(pick: f32) -> [f32; 3] {
    const INKS: [[f32; 3]; 7] = [
        [0.72, 0.16, 0.05],
        [0.80, 0.47, 0.07],
        [0.05, 0.22, 0.24],
        [0.70, 0.66, 0.56],
        [0.06, 0.07, 0.09],
        [0.16, 0.30, 0.13],
        [0.17, 0.30, 0.48],
    ];
    INKS[(pick.fract() * 7.) as usize]
}

/// The average of a sheet of foliage, as in leaves.wgsl.
fn leaves(v: &Vertex) -> [f32; 3] {
    let sheet = v.size[0];
    if sheet < 0. {
        return [0.034, 0.062, 0.016];
    }
    match if sheet > 15.5 { sheet / 16. + 0.01 - 1. } else { sheet + 0.01 } as u32 {
        1 => [0.130, 0.190, 0.043],
        2 => [0.047, 0.088, 0.045],
        3 => [0.082, 0.172, 0.038],
        4 => [0.780, 0.500, 0.560],
        5 => [0.070, 0.129, 0.035],
        6 => [0.300, 0.270, 0.140],
        7 => [0.062, 0.121, 0.037],
        8 => [0.180, 0.150, 0.045],
        _ => [0.102, 0.165, 0.034],
    }
}

/// The color of those parts that every copy of a thing has another one of. `seed`: from 0 to 1.
fn paint_of(kind: Kind, seed: f32) -> [f32; 3] {
    match kind {
        Kind::Bus if seed < 0.82 => [0.50, 0.030, 0.020],
        Kind::Bus => [0.030, 0.150, 0.140],
        Kind::Taxi => [0.020, 0.021, 0.024],
        Kind::Boat => car_color(seed + 0.47),
        Kind::Parasol => {
            [[0.66, 0.15, 0.045], [0.70, 0.42, 0.06], [0.035, 0.20, 0.20], [0.62, 0.59, 0.51]][(seed * 4.) as usize & 3]
        }
        Kind::Shell => match (seed * 5.1).fract() {
            p if p < 0.40 => [0.66, 0.64, 0.58],
            p if p < 0.62 => [0.62, 0.20, 0.035],
            p if p < 0.80 => [0.035, 0.20, 0.205],
            _ => [0.60, 0.42, 0.055],
        },
        Kind::Sofa | Kind::Chair => {
            [[0.31, 0.055, 0.03], [0.24, 0.12, 0.06], [0.05, 0.10, 0.12]][(seed * 5.) as usize % 3]
        }
        _ => car_color(seed),
    }
}

/// As in coachwork.wgsl.
fn car_color(pick: f32) -> [f32; 3] {
    const COLORS: [[f32; 3]; 13] = [
        [0.60, 0.575, 0.50],
        [0.58, 0.27, 0.030],
        [0.50, 0.060, 0.022],
        [0.022, 0.165, 0.175],
        [0.115, 0.150, 0.040],
        [0.150, 0.290, 0.420],
        [0.40, 0.41, 0.42],
        [0.018, 0.048, 0.150],
        [0.170, 0.016, 0.022],
        [0.58, 0.48, 0.29],
        [0.022, 0.023, 0.026],
        [0.66, 0.66, 0.63],
        [0.60, 0.42, 0.055],
    ];
    COLORS[((pick * 7.31).rem_euclid(1.) * 13.) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn things_stand_where_they_are_drawn() {
        // the matrices of instance.wgsl, whose columns are the images of the three axes
        let (yaw, pitch, size, tall) = (0.7_f32, 0.2_f32, 1.5_f32, 1.1_f32);
        let mut it = [0.; 20];
        (it[0], it[1], it[2], it[3], it[4], it[6], it[11]) = (3., 4., 5., yaw, size, tall, pitch);
        let turn = |v: Vec3| {
            let ((s, c), (sp, cp)) = (yaw.sin_cos(), pitch.sin_cos());
            let p = Vec3::new(v.x, cp * v.y + sp * v.z, -sp * v.y + cp * v.z);
            Vec3::new(c * p.x + s * p.z, p.y, -s * p.x + c * p.z)
        };
        let model = Vec3::new(0.3, 1.2, -0.8);
        let right = turn(model * Vec3::new(1., tall, 1.) * size) + Vec3::new(3., 4., 5.);
        let (m, at) = turned_and_sized(&it);
        let found = m * model + at;
        assert!((found - right).length() < 1e-5, "{found} should be {right}");
    }

    #[test]
    fn sides_take_along_what_their_thing_is_like() {
        let side = Side { normal: [0, 0, 127], color: [255; 3], pane: 128, ..Side::default() };
        let quarter = Mat3::from_rotation_y(std::f32::consts::FRAC_PI_2);
        let taxi = Prop { kind: Kind::Taxi as u32 as f32, light: [0.25, 1.55], ..Prop::default() };
        let of_taxi = side.of(&taxi, quarter * 2.);
        assert_eq!(of_taxi.normal, [127, 0, 0], "turned, and as long as before");
        assert_eq!(of_taxi.color, root([0.020, 0.021, 0.024]));
        assert_eq!((of_taxi.pane, of_taxi.light), (128 | 64, [128, 255]), "indoors");
        let outside = Side { color: [9; 3], ..side }.of(&Prop { light: [-1., 0.], ..taxi }, quarter);
        assert_eq!((outside.color, outside.pane), ([9; 3], 128), "a color of its own stays, and so does the open air");
    }

    #[test]
    fn every_part_of_the_avenue_knows_its_lamps() {
        let lamp = |z: f32, bright: f32| [0., 5., z, 30., bright, 0., 0., 0.];
        let part = |z: f32| ((z - LampsAlong::FROM) / LampsAlong::LONG) as usize;
        let few = LampsAlong::new(&[lamp(0., 1.), lamp(100., 1.), lamp(12., 9.)]);
        assert_eq!(few.parts[part(4.)][..3], [2, 2, 0], "the brightest one first");
        assert_eq!(few.parts[part(100.)][..2], [1, 1]);
        assert_eq!(few.parts[part(60.)][0], 0);
        let many = LampsAlong::new(&[lamp(0., 1.); 40]);
        assert_eq!(many.parts[part(4.)][0], 15, "no more than there is room for");
    }

    #[test]
    fn gaps_in_the_list_are_filled() {
        assert_eq!(gap(&[], 100, 100), Some((0, 0)));
        assert_eq!(gap(&[0..10, 20..90], 10, 100), Some((1, 10)));
        assert_eq!(gap(&[0..10, 20..90], 11, 120), Some((2, 90)));
        assert_eq!(gap(&[0..10, 20..90], 11, 100), None);
    }
}

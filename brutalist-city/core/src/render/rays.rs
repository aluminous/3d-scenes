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
use super::things::{Instance, Place, Stock};
use crate::builder::{M, Vertex};
use crate::kinds::Kind;
use crate::people;
use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Vec3};
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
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
    /// Corners of people that the graphics card puts far away are put back. On trial, like the rest.
    pub mended: bool,
    /// How people are posed.
    pub posing: Posing,
}

/// An Adreno 830 puts corners that hang on two bones in wrong places. These are ways to write the same thing down for its compiler.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Posing {
    /// Each corner on its own, and then the triangles get their colors.
    Steps,
    /// Both bones in a loop.
    Loop,
    /// Both bones for every corner, even if it hangs on one.
    Whole,
    /// The way it goes wrong.
    Plain,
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
            mended: has(parts, 7),
            posing: match () {
                _ if has(parts, 8) => Posing::Steps,
                _ if has(parts, 9) => Posing::Loop,
                _ if has(parts, 10) => Posing::Whole,
                _ => Posing::Plain,
            },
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

/// Members that the scene has room for.
const MOST_MEMBERS: usize = 3072;
/// Faces that the list has room for, those of people first, then those of things.
const MOST_SIDES: u32 = 1 << 19;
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
    parts: Vec<Quads>,
}

struct Quads {
    size: BlasTriangleGeometrySizeDescriptor,
    first_vertex: u32,
    first_index: u32,
}

impl Quads {
    /// `corners`: where they begin in their buffer. `faces`: which of the quads there.
    fn new(corners: u32, faces: Range<u32>, solid: bool) -> Self {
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
        Self { size, first_vertex: corners, first_index: faces.start * 6 }
    }
}

/// A stretch of the city in the scene.
pub struct Stretch {
    tree: Blas,
    sides: Range<u32>,
}

/// A kind of thing in the scene.
struct Shape {
    tree: Blas,
    first: u32,
    leaves: u32,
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
    folk: Option<Folk>,
}

/// Everybody nearby.
struct Folk {
    /// Each with how many jobs there are for every part.
    pipelines: Vec<(ComputePipeline, u32)>,
    look: Look,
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
            folk: None,
        };
        let corners = std::mem::take(&mut things.corners);
        rays.shapes =
            Kind::ALL.iter().enumerate().map(|(i, &kind)| rays.shape(gpu, kind, things, i, &corners)).collect();
        rays
    }

    /// How rays meet a kind of thing.
    fn shape(&mut self, gpu: &Gpu, kind: Kind, things: &Stock, model: usize, corners: &[Vertex]) -> Option<Shape> {
        if matches!(kind, Kind::Fern | Kind::Grass | Kind::Flowers | Kind::Trail) {
            return None;
        }
        let Place { first, hard, leaves } = things.place(model, 1);
        let [hard, leaves] = [hard, leaves].map(|indices| indices.start / 6..indices.end / 6);
        let mut sides = sides(&corners[first as usize..][..leaves.end as usize * 4]);
        if kind == Kind::Lorry {
            // most boxes are cream, whatever the color of the cab
            for box_side in sides.iter_mut().filter(|s| s.mat == M::Paint as u8 && s.seed == 11) {
                box_side.color = root([0.62, 0.60, 0.54]);
            }
        }
        let place = self.take(gpu, &sides)?;
        let parts = [(hard.clone(), true), (leaves, false)];
        let parts = parts.into_iter().filter(|(faces, _)| !faces.is_empty());
        let parts = parts.map(|(faces, solid)| Quads::new(first, faces, solid)).collect();
        let tree = self.plant(gpu, "thing", things.vertices().clone(), parts);
        Some(Shape { tree, first: place.start, leaves: place.start + hard.end })
    }

    /// Makes a tree, which is built with the next frame.
    fn plant(&mut self, gpu: &Gpu, label: &str, vertices: Buffer, parts: Vec<Quads>) -> Blas {
        let descriptor = CreateBlasDescriptor {
            label: Some(label),
            flags: AccelerationStructureFlags::PREFER_FAST_TRACE,
            update_mode: AccelerationStructureUpdateMode::Build,
        };
        let sizes =
            BlasGeometrySizeDescriptors::Triangles { descriptors: parts.iter().map(|p| p.size.clone()).collect() };
        let tree = gpu.device.create_blas(&descriptor, sizes);
        self.waiting.push(Waiting { tree: tree.clone(), vertices, parts });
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

    /// A stretch has arrived. `corners`: those of its solid faces, which `vertices` begins with.
    pub fn learn(&mut self, gpu: &Gpu, corners: &[Vertex], vertices: &Buffer) -> Option<Stretch> {
        let sides = sides(corners);
        if sides.is_empty() {
            return None;
        }
        let place = self.take(gpu, &sides)?;
        let tree = self.plant(gpu, "stretch", vertices.clone(), vec![Quads::new(0, 0..sides.len() as u32, true)]);
        Some(Stretch { tree, sides: place })
    }

    /// A stretch is gone.
    pub fn forget(&mut self, stretch: &Stretch) {
        self.taken.retain(|r| *r != stretch.sides);
        self.waiting.retain(|w| w.tree != stretch.tree);
    }

    /// The meshes of people have arrived. `poses`: see folk_pose.wgsl.
    pub fn add_folk(&mut self, gpu: &Gpu, base: &BindGroupLayout, stock: &Stock, poses: &TextureView) {
        self.folk = Some(Folk::new(gpu, base, stock, poses, self.traced));
    }

    /// Begins the scene of another frame.
    pub fn begin(&mut self) {
        self.list.clear();
        if let Some(folk) = &mut self.folk {
            folk.list.clear();
            folk.count = 0;
        }
    }

    /// Puts a stretch into the scene. `offset`: from the camera to where it begins.
    pub fn put_stretch(&mut self, stretch: &Stretch, offset: [f32; 3], is_far: bool) {
        let [x, y, z] = offset;
        let to_scene = [1., 0., 0., x, 0., 1., 0., y, 0., 0., 1., z];
        let sort = if is_far { sort::FAR } else { sort::CITY };
        self.put(&stretch.tree, to_scene, sort, Member::plain(stretch.sides.start, 0));
    }

    /// Puts a thing into the scene.
    pub fn put_thing(&mut self, kind: usize, it: &Instance) {
        if !self.traced.things {
            return;
        }
        let Some(Shape { tree, first, leaves }) = &self.shapes[kind] else { return };
        let [r, g, b] = root(paint_of(Kind::ALL[kind], it[5]));
        let light = [it[8], it[9]].map(half);
        let member = Member { first: *first, leaves: *leaves, paint: [r, g, b, it[19] as u8], light };
        let tree = tree.clone();
        self.put(&tree, turned_and_sized(it), sort::THING, member);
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
        if let Some(folk) = self.folk.as_mut().filter(|f| f.count > 0) {
            folk.look.on(gpu, &folk.places, folk.count, encoder);
        }
    }

    /// Where the people are that rays meet, in words. None until somebody has been there for a while.
    pub fn people(&self) -> Option<&str> {
        self.folk.as_ref()?.look.found.as_deref()
    }
}

impl Waiting {
    fn entry<'a>(&'a self, quads: &'a Buffer) -> BlasBuildEntry<'a> {
        let geometry = |part: &'a Quads| BlasTriangleGeometry {
            size: &part.size,
            vertex_buffer: &self.vertices,
            first_vertex: part.first_vertex,
            vertex_stride: size_of::<Vertex>() as u64,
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
    fn new(gpu: &Gpu, base: &BindGroupLayout, stock: &Stock, poses: &TextureView, traced: Traced) -> Self {
        let mut kinds = vec![(13, Holds::Texture)];
        kinds.extend((40..44).map(|i| (i, Holds::List)));
        kinds.extend([44, 45].map(|i| (i, Holds::Fill)));
        let layout = gpu.layout("folk for rays", ShaderStages::COMPUTE, &kinds);
        let module = gpu.module("folk for rays", &Self::shader(traced));
        let worker = |entry| gpu.worker("folk for rays", &module, entry, &[base, &layout]);
        let pipelines = match traced.posing {
            Posing::Steps => vec![(worker("place_corners"), 3), (worker("paint_placed"), 1)],
            _ => vec![(worker("pose_for_rays"), 1)],
        };
        let descriptor = CreateBlasDescriptor {
            label: Some("folk"),
            flags: AccelerationStructureFlags::PREFER_FAST_BUILD,
            update_mode: AccelerationStructureUpdateMode::Build,
        };
        let size = BlasGeometrySizeDescriptors::Triangles { descriptors: vec![Self::size(MOST_POSED)] };
        let places = BufferUsages::STORAGE | BufferUsages::BLAS_INPUT | BufferUsages::COPY_SRC;
        Self {
            pipelines,
            look: Look::default(),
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

    fn shader(traced: Traced) -> String {
        let source = wgsl!(
            "common" "frame" "noise" "surface" "instance" "instance_paint" "folk_pose" "cloth" "tops" "legwear" "skin"
            "belongings" "folk" "side" "folk_rays"
        );
        const POSED: &str = "var figure = posed(";
        assert!(source.contains(POSED), "place_folk in folk_pose.wgsl has changed");
        let source = match traced.posing {
            Posing::Loop => source.replace(POSED, "var figure = posed_in_a_loop("),
            Posing::Whole => source.replace(POSED, "var figure = posed_by_both("),
            Posing::Steps | Posing::Plain => source.to_string(),
        };
        format!("{}const MENDED = {};\n{source}", skeleton(), traced.mended)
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
        pass.set_bind_group(0, base, &[]);
        pass.set_bind_group(1, &group, &[]);
        for (pipeline, jobs) in &self.pipelines {
            pass.set_pipeline(pipeline);
            pass.dispatch_workgroups(self.list.len() as u32, *jobs, 1);
        }
    }
}

/// Looks once at where the graphics card has put people. A wrong place far away would make a tree that rays never get out of.
#[derive(Default)]
struct Look {
    frame: u32,
    copy: Option<(Buffer, u32)>,
    /// 1 when the copy is there.
    state: Arc<AtomicU32>,
    found: Option<String>,
}

impl Look {
    fn on(&mut self, gpu: &Gpu, places: &Buffer, triangles: u32, encoder: &mut CommandEncoder) {
        const WHEN: u32 = 4;
        self.frame = self.frame.saturating_add(1);
        if self.frame == WHEN {
            let size = u64::from(triangles) * 36;
            let copy = gpu.buffer("look at folk", BufferUsages::MAP_READ, size);
            encoder.copy_buffer_to_buffer(places, 0, &copy, 0, size);
            self.copy = Some((copy, triangles));
        } else if let Some((copy, triangles)) = &self.copy {
            if self.frame == WHEN + 1 {
                let state = self.state.clone();
                copy.slice(..).map_async(MapMode::Read, move |r| state.store(u32::from(r.is_ok()), SeqCst));
            } else if self.state.load(SeqCst) == 1 {
                let bytes = copy.slice(..).get_mapped_range();
                self.found = bytes.ok().map(|b| people_at(bytemuck::cast_slice(&b), *triangles));
                self.copy = None;
            }
        }
    }
}

/// `places`: three corners for each triangle. Tells which are broken, and the first of these in bits.
fn people_at(places: &[[[f32; 3]; 3]], triangles: u32) -> String {
    const FARTHEST: f32 = 1000.;
    let (mut broken, mut far, mut large) = (Vec::<Range<usize>>::new(), 0_f32, 0_f32);
    let mut sum = 0.;
    let mut samples = Vec::new();
    for (i, corners) in places.iter().enumerate() {
        if corners.as_flattened().iter().all(|x| x.abs() < FARTHEST) {
            let [a, b, c] = corners.map(Vec3::from_array);
            far = far.max(a.length());
            let sides = [(b - a).length(), (c - a).length()];
            large = large.max(sides[0]).max(sides[1]);
            sum += f64::from(sides[0] + sides[1]);
            continue;
        }
        match broken.last_mut().filter(|r| r.end == i) {
            Some(run) => run.end += 1,
            None => {
                broken.push(i..i + 1);
                let bits = corners.as_flattened().iter().map(|x| format!("{:08x}", x.to_bits()));
                samples.push(bits.collect::<Vec<_>>().join(" "));
            }
        }
    }
    let count: usize = broken.iter().map(Range::len).sum();
    let usual = sum / (2 * (places.len() - count).max(1)) as f64;
    let mut told = format!(
        "People for rays: {triangles} triangles, {count} broken, others up to {far:.1} m away, {large:.2} m large, on average {usual:.5} m"
    );
    if count > 0 {
        let runs: Vec<_> = broken.iter().take(24).map(|r| format!("{}-{}", r.start, r.end - 1)).collect();
        told += &format!(
            ". Broken in {} runs: {}. Bits: {}",
            broken.len(),
            runs.join(" "),
            samples[..samples.len().min(3)].join(", ")
        );
    }
    told
}

/// Takes a thing from where it was modeled to its place, as `sized_and_turned` in instance.wgsl does. Row by row.
fn turned_and_sized(it: &Instance) -> [f32; 12] {
    let (at, yaw, size, tall, pitch) = (Vec3::new(it[0], it[1], it[2]), it[3], it[4], it[6], it[11]);
    let turn = Mat3::from_rotation_y(yaw) * Mat3::from_rotation_x(-pitch);
    let [x, y, z] = [turn.x_axis * size, turn.y_axis * size * tall, turn.z_axis * size];
    [x.x, y.x, z.x, at.x, x.y, y.y, z.y, at.y, x.z, y.z, z.z, at.z]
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
        let m = turned_and_sized(&it);
        let row = |i: usize| m[i] * model.x + m[i + 1] * model.y + m[i + 2] * model.z + m[i + 3];
        let found = Vec3::new(row(0), row(4), row(8));
        assert!((found - right).length() < 1e-5, "{found} should be {right}");
    }

    #[test]
    fn people_in_wrong_places_are_noticed() {
        let near = [[3., 4., 0.], [3., 4.1, 0.], [3.2, 4., 0.]];
        let lost = [[f32::NAN, 0., 0.], [0.; 3], [0.; 3]];
        let far = [[0., 0., 9000.], [0.; 3], [0.; 3]];
        let told = people_at(&[near], 1);
        assert!(
            told.ends_with("1 triangles, 0 broken, others up to 5.0 m away, 0.20 m large, on average 0.15000 m"),
            "{told}"
        );
        let told = people_at(&[near, lost, far, near, far], 5);
        assert!(told.contains(" 3 broken, others up to 5.0 m"), "{told}");
        assert!(told.contains("in 2 runs: 1-2 4-4. Bits: 7fc00000 00000000"), "{told}");
    }

    #[test]
    fn people_can_be_posed_in_every_way() {
        for posing in [Posing::Steps, Posing::Loop, Posing::Whole, Posing::Plain] {
            let source = Folk::shader(Traced { posing, ..Traced::without(0) });
            if let Err(e) = naga::front::wgsl::parse_str(&source) {
                panic!("{posing:?}: {}", e.emit_to_string(&source));
            }
        }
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

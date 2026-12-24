//! Everything the world generator puts down one by one: trees, bushes, ferns, stones, boards. Those close by are meshes,
//! trees at two levels of detail, chosen on the CPU piece by piece. For the trees beyond see pictures.rs.
//!
//! Leaves lie many deep in front of each other, and lighting each of them would be most of the work in a frame. So the
//! shape of everything is drawn first, and then only what shows of it is lit.
use super::{
    common::Common,
    kit::{Gpu, Raster, Slot, depth_state, solid_in_scene},
    pictures::Pictures,
    pieces::{Piece, Region, cut},
    renderer::Growth,
    textures::{Materials, Packer},
    twigs::Twigs,
};
use crate::{
    engine::{SHADOW_REACH, Step},
    state::Quality,
};
use glam::{Mat4, Vec3, Vec3Swizzles, Vec4, Vec4Swizzles, vec3};
use grow::{
    mesh::{Mesh, Twig, Vertex},
    species::{NT, kind},
    world::{Cells, HALF, World},
};
use std::ops::Range;
use wgpu::{BufferUsages, IndexFormat, VertexBufferLayout, VertexStepMode, vertex_attr_array};

/// Place, scale, turn, a random number, lying snow plus lean, and kind: the numbers of the world itself, which the
/// shaders take as they are.
pub type Plant = [f32; 8];

/// Levels of detail of a tree. The last one only casts far shadows.
const LEVELS: usize = 3;
/// Trees cast shadows into the far map, and small things into the near one, up to this distance from the camera.
const FAR_SHADOWS: f32 = 175.0;
const SMALL_SHADOWS: f32 = 34.0;
/// Boulders of at least this scale also show across the lake.
const LARGE_BOULDER: f32 = 0.55;

pub struct Plants {
    meshes: Meshes,
    fades: Fades,
    /// Draw where everything is, and then its light.
    shapes: Brush,
    light: Brush,
    shadow: Brush,
    pictures: Pictures,
    twigs: Twigs,
    large_boulders: Vec<Plant>,
    /// What the camera sees, and what casts a shadow into the near and into the far map.
    scene: Batches,
    shadows: [Batches; 2],
}

impl Plants {
    pub fn new(gpu: &Gpu, common: &Common, packer: &Packer, materials: &Materials, growth: &Growth) -> Self {
        let meshes = Meshes::new(gpu, growth);
        let fades = Fades::new(gpu);
        let shader = gpu.shader("flora", &[]);
        let batches = || Batches::new(meshes.parts.len());
        Plants {
            shapes: Brush::shapes(gpu, materials, &fades, &shader),
            light: Brush::light(gpu, materials, &fades, &shader),
            shadow: Brush::shadow(gpu, materials, &shader),
            pictures: Pictures::new(gpu, common, packer, materials, &fades, &shader, &meshes),
            twigs: Twigs::new(gpu, materials, &all_twigs(growth)),
            large_boulders: Vec::new(),
            scene: batches(),
            shadows: [batches(), batches()],
            fades,
            meshes,
        }
    }

    pub fn set_world(&mut self, gpu: &Gpu, world: &World) {
        let plants = world.cells.data.iter().copied();
        let large_boulder = |plant: &Plant| kind_of(plant) == kind::BOULDER && plant[3] > LARGE_BOULDER;
        self.large_boulders = plants.clone().filter(large_boulder).collect();
        let trees: Vec<Plant> = plants.filter(|plant| kind_of(plant) < NT).collect();
        self.pictures.set_trees(gpu, &self.fades, &trees);
    }

    /// Choose what to draw in this frame, and hand it to the GPU.
    pub fn gather(&mut self, gpu: &Gpu, step: &Step, world: &World) {
        self.fades.set(gpu, &step.quality);
        self.twigs.clear(step.quality.twigs);
        let eye = Eye::new(step);
        let mut trees = Vec::new();
        for plant in around(&world.cells, eye.at, eye.reach) {
            if kind_of(plant) < NT {
                self.gather_tree(&eye, plant, &mut trees);
            } else {
                self.gather_prop(&eye, plant);
            }
        }
        // Nearest first, so that they hide much of what is drawn after them
        trees.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        for (_, tree, plant) in trees {
            self.scene.add(self.meshes.reaching_into(&eye.view, tree, plant), plant);
        }
        self.gather_large_boulders(&eye);
        self.twigs.flush(gpu);
        self.scene.flush(gpu, &self.meshes);
        for (casters, _) in self.shadows.iter_mut().zip(&eye.suns).filter(|(_, sun)| sun.is_some()) {
            casters.flush(gpu, &self.meshes);
        }
    }

    /// `seen` collects distance, mesh and plant.
    fn gather_tree<'w>(&mut self, eye: &Eye, plant: &'w Plant, seen: &mut Vec<(f32, usize, &'w Plant)>) {
        let [x, y, z, scale, ..] = *plant;
        let first = kind_of(plant) * LEVELS;
        let Whole { r, h, .. } = self.meshes.wholes[first];
        let (r, h) = (r * scale, h * scale);
        let middle = vec3(x, y + h * 0.5, z);
        let away = vec3(x, y, z) - eye.at;
        let casters = [first + 1, first + 2];
        let near_enough = [true, away.xz().length_squared() < FAR_SHADOWS * FAR_SHADOWS];
        for (map, sun) in eye.suns.iter().enumerate() {
            if let Some(sun) = sun.as_ref().filter(|sun| near_enough[map] && sun.catches(middle, r, h)) {
                self.shadows[map].add(self.meshes.reaching_into(&sun.region, casters[map], plant), plant);
            }
        }
        let distance = away.length();
        let shown = [first, first + 1].map(|mesh| (mesh, self.fades.shows(self.meshes.wholes[mesh].fade, distance)));
        if shown.iter().any(|(_, shows)| *shows) && eye.view.reaches(middle, r.max(h * 0.55) + 1.0) {
            seen.extend(shown.iter().filter(|(_, shows)| *shows).map(|(mesh, _)| (distance, *mesh, plant)));
            self.gather_twigs(eye, first, plant);
        }
    }

    /// Its twigs, if any of them can be close enough to look at.
    fn gather_twigs(&mut self, eye: &Eye, whole: usize, plant: &Plant) {
        let whole = &self.meshes.wholes[whole];
        let [x, y, z, scale, ..] = *plant;
        // A tree may be a tenth lower or higher than its mesh, see `stretch` in tree.wgsl
        let (lowest, highest) = (y + whole.leaves_from * scale * 0.89, y + whole.h * scale * 1.11);
        let aside = (vec3(x, y, z) - eye.at).xz().length() - whole.r * scale;
        let distance = aside.max(0.0).hypot((lowest - eye.at.y).max(eye.at.y - highest).max(0.0));
        if !whole.twigs.is_empty() && distance < self.twigs.reach() {
            self.twigs.add(distance, plant, whole.twigs.clone());
        }
    }

    fn gather_prop(&mut self, eye: &Eye, plant: &Plant) {
        let [x, y, z, scale, ..] = *plant;
        let kind = kind_of(plant);
        let whole = &self.meshes.wholes[NT * LEVELS + kind - NT];
        let away = vec3(x, y, z) - eye.at;
        if !self.fades.shows(whole.fade, away.length()) {
            return;
        }
        let (middle, r) = (vec3(x, y + 0.5, z), whole.r * scale + 1.0);
        let casts = kind != kind::LILY
            && kind != kind::HEATH
            && away.xz().length_squared() < SMALL_SHADOWS * SMALL_SHADOWS
            && eye.suns[0].as_ref().is_some_and(|sun| sun.region.reaches(middle, r));
        if casts {
            self.shadows[0].add(whole.parts.clone(), plant);
        }
        if eye.view.reaches(middle, r) {
            self.scene.add(whole.parts.clone(), plant);
            self.gather_twigs(eye, NT * LEVELS + kind - NT, plant);
        }
    }

    /// Boulders across the lake, in very few triangles.
    fn gather_large_boulders(&mut self, eye: &Eye) {
        let whole = self.meshes.wholes.last().expect("the far boulder is the last mesh");
        for plant in &self.large_boulders {
            let [x, y, z, scale, ..] = *plant;
            let at = vec3(x, y, z);
            if self.fades.shows(whole.fade, at.distance(eye.at))
                && eye.view.reaches(at, whole.r.hypot(whole.h) * scale + 1.0)
            {
                self.scene.add(whole.parts.clone(), plant);
            }
        }
    }

    /// Let the GPU choose the distant trees in view, and grow leaves on the twigs close by.
    pub fn cull(&self, enc: &mut wgpu::CommandEncoder, common: &Common, materials: &Materials) {
        self.pictures.choose(enc, common);
        self.twigs.grow(enc, common, materials);
    }

    /// Draw only how far away everything is. Comes before anything else in the scene.
    pub fn draw_shapes(&self, pass: &mut wgpu::RenderPass) {
        self.paint(pass, &self.shapes, &self.scene, 0.0..1.0, true);
        self.twigs.draw_shapes(pass);
        self.pictures.draw_shapes(pass);
    }

    /// Light what has turned out to be in front. Comes last.
    pub fn draw(&self, pass: &mut wgpu::RenderPass) {
        self.twigs.draw(pass);
        self.paint(pass, &self.light, &self.scene, 0.0..1.0, true);
    }

    pub fn draw_impostors(&self, pass: &mut wgpu::RenderPass) {
        self.pictures.draw(pass);
    }

    /// Draw a share of all that casts a shadow into the near (0) or the far map (1).
    pub fn draw_shadow(&self, pass: &mut wgpu::RenderPass, map: usize, share: Range<f32>) {
        self.paint(pass, &self.shadow, &self.shadows[map], share, false);
    }

    /// All bark first, which has no holes and hides the most. Shadows know nothing of coming and going (`fades`).
    fn paint(&self, pass: &mut wgpu::RenderPass, brush: &Brush, batches: &Batches, share: Range<f32>, fades: bool) {
        let Some(plants) = batches.plants.as_ref().filter(|_| !batches.draws.is_empty()) else { return };
        pass.set_vertex_buffer(1, plants.slice(..));
        for (pipeline, bark) in [(&brush.bark, true), (&brush.leaves, false)] {
            pass.set_pipeline(pipeline);
            let mut last = None;
            self.meshes.draw(pass, batches.share(&share), bark, |pass, part| {
                if fades && last.replace(part.fade) != Some(part.fade) {
                    pass.set_bind_group(2, &self.fades.group, &[part.fade as u32 * Fades::STRIDE as u32]);
                }
            });
        }
    }
}

/// Two pipelines for one job: bark is solid, leaves are cut out of their pictures.
struct Brush {
    bark: wgpu::RenderPipeline,
    leaves: wgpu::RenderPipeline,
}

impl Brush {
    fn shapes(gpu: &Gpu, materials: &Materials, fades: &Fades, shader: &wgpu::ShaderModule) -> Self {
        let bark = Raster {
            groups: &[&materials.plants_layout, &fades.layout],
            buffers: &[CORNER, PLANT],
            constants: &[TREES],
            color: false,
            cull: Some(wgpu::Face::Back),
            ..solid_in_scene("shapes of plants", shader, ["vs_shape", "fs_bark_shape"])
        };
        let leaves = Raster { fs: Some("fs_leaf_shape"), cull: None, ..bark.clone() }.cut_out();
        Brush { bark: gpu.raster(&bark), leaves: gpu.raster(&leaves) }
    }

    /// Only where the shape is what one sees.
    fn light(gpu: &Gpu, materials: &Materials, fades: &Fades, shader: &wgpu::ShaderModule) -> Self {
        let bark = Raster {
            groups: &[&materials.plants_layout, &fades.layout],
            buffers: &[CORNER, PLANT],
            constants: &[TREES],
            cull: Some(wgpu::Face::Back),
            ..solid_in_scene("plants", shader, ["vs_flora", "fs_bark"]).on_shape()
        };
        let leaves = Raster { fs: Some("fs_leaf"), cull: None, ..bark.clone() };
        Brush { bark: gpu.raster(&bark), leaves: gpu.raster(&leaves) }
    }

    /// Only depth, pushed back a little so that nothing casts a shadow on itself.
    fn shadow(gpu: &Gpu, materials: &Materials, shader: &wgpu::ShaderModule) -> Self {
        let bias = wgpu::DepthBiasState { constant: 3, slope_scale: 1.5, clamp: 0.0 };
        let leaves = Raster {
            groups: &[&materials.plants_layout],
            buffers: &[CORNER, PLANT],
            constants: &[TREES],
            targets: &[],
            depth: Some(depth_state(true, bias)),
            samples: 1,
            ..solid_in_scene("shadows", shader, ["vs_shadow", "fs_shadow"])
        };
        let bark = Raster { fs: None, ..leaves.clone() };
        Brush { bark: gpu.raster(&bark), leaves: gpu.raster(&leaves) }
    }
}

fn kind_of(plant: &Plant) -> usize {
    plant[7] as usize
}

/// The plants in all cells of the map that come within `reach` metres of a place.
fn around(cells: &Cells, at: Vec3, reach: f32) -> impl Iterator<Item = &Plant> {
    let cell = move |along: f32| ((f64::from(along) + HALF) / cells.size).max(0.0) as usize;
    let span = move |middle: f32| cell(middle - reach).min(cells.n)..(cell(middle + reach) + 1).min(cells.n);
    let columns = span(at.x);
    span(at.z).flat_map(move |row| {
        // Neighbours in a row also follow each other in the list
        let start = |column: usize| cells.start[row * cells.n + column] as usize;
        &cells.data[start(columns.start)..start(columns.end)]
    })
}

/// What decides whether a plant is worth drawing.
struct Eye {
    at: Vec3,
    /// How far from the camera a plant can still matter.
    reach: f32,
    view: Region,
    /// For each shadow map that is redrawn in this frame.
    suns: [Option<Sun>; 2],
}

/// Where something has to be to cast a shadow into one of the maps.
struct Sun {
    region: Region,
    /// From the world to the axes of the map, and half its side.
    light: Mat4,
    reach: f32,
}

impl Eye {
    fn new(step: &Step) -> Self {
        let [view @ .., _far] = step.planes.map(|edge| edge.as_vec4());
        // Shadows fall away from the sun: whatever lies beyond an edge that they fall away from casts none into view.
        // A map that is to last for some frames leaves room for the camera to turn
        let room = Vec4::W * if step.quality.near > 1 { 2.0 } else { 0.0 };
        let beyond = view.into_iter().filter(|edge| edge.xyz().dot(step.frame.l) >= 0.0).map(|edge| edge + room);
        let region = |edges| Region { edges, wind: step.frame.wind.z, rain: step.frame.rain };
        let sun = |map: usize, also: Vec<Vec4>| {
            let (light, reach) = (step.shadow_view[map].as_mat4(), SHADOW_REACH[map] as f32);
            let sides = [light.row(0), light.row(1)].into_iter().flat_map(|axis| [axis, -axis]);
            let edges = sides.map(|side| side + Vec4::W * reach).chain(also).collect();
            Sun { region: region(edges), light, reach }
        };
        let due = [step.shadows.near, step.shadows.starts_far()];
        let farthest_shadow = if due[1] { FAR_SHADOWS } else { 0.0 };
        Eye {
            at: step.cam.as_vec3(),
            reach: step.quality.d1.max(PROPS_GONE).max(farthest_shadow),
            view: region(view.to_vec()),
            suns: [due[0].then(|| sun(0, beyond.collect())), due[1].then(|| sun(1, Vec::new()))],
        }
    }
}

impl Sun {
    /// Whether something upright casts a shadow into the map. It is tested in the map's own square, in which a tall tree
    /// reaches a long way towards a low sun.
    fn catches(&self, middle: Vec3, r: f32, h: f32) -> bool {
        let at = self.light.transform_point3(middle).abs();
        let room = self.reach + r + self.light.y_axis.abs() * h * 0.5;
        at.x < room.x && at.y < room.y
    }
}

/// The plants drawn in one view, sorted by the part of a mesh that is drawn of them.
struct Batches {
    /// Those of each part.
    lists: Vec<Vec<Plant>>,
    /// The parts that have any, in the order of their first plant.
    used: Vec<usize>,
    draws: Vec<Draw>,
    /// All plants, for the GPU. Replaced by a larger buffer when it is too small.
    plants: Option<wgpu::Buffer>,
}

/// One part of a mesh, and where its plants are in the buffer.
#[derive(Clone, Debug, PartialEq)]
struct Draw {
    part: usize,
    plants: Range<u32>,
    /// The share of all triangles that come before it.
    at: f32,
}

impl Batches {
    /// For meshes with so many `parts` altogether.
    fn new(parts: usize) -> Self {
        Batches { lists: vec![Vec::new(); parts], used: Vec::new(), draws: Vec::new(), plants: None }
    }

    fn add(&mut self, parts: impl Iterator<Item = usize>, plant: &Plant) {
        for part in parts {
            if self.lists[part].is_empty() {
                self.used.push(part);
            }
            self.lists[part].push(*plant);
        }
    }

    /// Hand all plants that were added since the last time to the GPU, in place of those before.
    fn flush(&mut self, gpu: &Gpu, meshes: &Meshes) {
        let plants = self.sort(|part| meshes.parts[part].piece.indices.len());
        let bytes: &[u8] = bytemuck::cast_slice(&plants);
        let size = bytes.len() as u64;
        if let Some(small) = self.plants.take_if(|buffer| buffer.size() < size) {
            small.destroy();
        }
        let usage = BufferUsages::VERTEX | BufferUsages::COPY_DST;
        let room = || gpu.space("plants in view", size.next_power_of_two(), usage);
        gpu.queue.write_buffer(self.plants.get_or_insert_with(room), 0, bytes);
    }

    /// Put the plants of each part one behind the other. `size` tells how much there is to draw of a part.
    fn sort(&mut self, size: impl Fn(usize) -> usize) -> Vec<Plant> {
        self.draws.clear();
        let mut all: Vec<Plant> = Vec::new();
        let mut before = 0;
        for part in self.used.drain(..) {
            let first = all.len() as u32;
            all.append(&mut self.lists[part]);
            let plants = first..all.len() as u32;
            self.draws.push(Draw { part, at: before as f32, plants: plants.clone() });
            before += size(part) * plants.len();
        }
        self.draws.iter_mut().for_each(|draw| draw.at /= before as f32);
        all
    }

    /// About such a share of all there is to draw, from 0 to 1.
    fn share<'a>(&'a self, share: &'a Range<f32>) -> impl Iterator<Item = &'a Draw> {
        self.draws.iter().filter(|draw| share.contains(&draw.at))
    }
}

// ---------------------------------------------------------------- coming and going

/// How things come and go with distance: a dither hides the change.
#[derive(Clone, Copy, PartialEq)]
pub enum Fade {
    NearTree,
    FarTree,
    Small,
    Prop,
    FarBoulder,
    Picture,
}

/// Props that are too small to matter far away.
const SMALL: [usize; 9] = [
    kind::FERN,
    kind::FERN2,
    kind::SHRUB,
    kind::SHRUB2,
    kind::REED,
    kind::LILY,
    kind::BRANCH,
    kind::BRANCH2,
    kind::HEATH,
];
/// All others go at this distance.
const PROPS_GONE: f32 = 130.0;

/// For each `Fade` the distances at which something starts to appear, is all there, starts to go, and is gone. Zeros
/// mean that it is there from the start, or never goes.
type Distances = [[f32; 4]; 6];

fn distances(quality: &Quality) -> Distances {
    let Quality { d0, d1, .. } = *quality;
    [
        [0.0, 0.0, d0 - 4.0, d0],
        [d0 - 4.0, d0, d1 - 10.0, d1],
        [0.0, 0.0, d1 * 0.42, d1 * 0.52],
        [0.0, 0.0, PROPS_GONE - 20.0, PROPS_GONE],
        [108.0, 128.0, 0.0, 0.0],
        [d1 - 10.0, d1, 0.0, 0.0],
    ]
}

/// The distances, here and as uniforms.
pub struct Fades {
    distances: Distances,
    buffer: wgpu::Buffer,
    layout: wgpu::BindGroupLayout,
    group: wgpu::BindGroup,
}

impl Fades {
    const STRIDE: u64 = 256;

    fn new(gpu: &Gpu) -> Self {
        let distances = Distances::default();
        let room = distances.len() as u64 * Self::STRIDE;
        let buffer = gpu.space("fades", room, BufferUsages::UNIFORM | BufferUsages::COPY_DST);
        let layout = gpu.layout("fades", &[Slot::UniformAt]);
        let group = gpu.bind("fades", &layout, &[one_fade(&buffer, 0)]);
        Fades { distances, buffer, layout, group }
    }

    fn set(&mut self, gpu: &Gpu, quality: &Quality) {
        let distances = distances(quality);
        if distances != self.distances {
            self.distances = distances;
            for (i, fade) in distances.iter().enumerate() {
                gpu.queue.write_buffer(&self.buffer, i as u64 * Self::STRIDE, bytemuck::bytes_of(fade));
            }
        }
    }

    /// The uniform for flat pictures.
    pub fn picture(&self) -> wgpu::BindingResource<'_> {
        one_fade(&self.buffer, Fade::Picture as u64 * Self::STRIDE)
    }

    /// Whether any of it can be seen at such a distance.
    fn shows(&self, fade: Fade, distance: f32) -> bool {
        let [appears, there, _, gone] = self.distances[fade as usize];
        (there == 0.0 || distance > appears) && (gone == 0.0 || distance < gone)
    }
}

fn one_fade(buffer: &wgpu::Buffer, offset: u64) -> wgpu::BindingResource<'_> {
    wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer, offset, size: wgpu::BufferSize::new(16) })
}

// ---------------------------------------------------------------- meshes

pub const CORNER: VertexBufferLayout = VertexBufferLayout {
    array_stride: size_of::<Vertex>() as u64,
    step_mode: VertexStepMode::Vertex,
    attributes: &vertex_attr_array![0 => Float32x3, 1 => Snorm8x4, 2 => Float16x2, 3 => Float16x4],
};
pub const PLANT: VertexBufferLayout = VertexBufferLayout {
    array_stride: size_of::<Plant>() as u64,
    step_mode: VertexStepMode::Instance,
    attributes: &vertex_attr_array![4 => Float32x4, 5 => Float32x4],
};
/// Tells plant.wgsl which kinds are trees.
pub const TREES: (&str, f64) = ("TREES", NT as f64);

/// All meshes in one vertex and one index buffer: each tree at its three levels of detail, the props, and last a
/// boulder to be seen from far away.
pub struct Meshes {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    wholes: Vec<Whole>,
    parts: Vec<Part>,
}

/// One mesh.
pub struct Whole {
    /// Where its parts are in the list.
    pub parts: Range<usize>,
    pub fade: Fade,
    /// Greatest distance from its axis, and height.
    pub r: f32,
    pub h: f32,
    /// Where its twigs are in the list of all of them, and how high the lowest one starts.
    pub twigs: Range<u32>,
    pub leaves_from: f32,
}

/// A piece of a mesh, drawn or left out as one.
struct Part {
    /// With its place in the index buffer, counted in indices of the format given here.
    piece: Piece,
    format: IndexFormat,
    first_vertex: i32,
    fade: Fade,
}

impl Meshes {
    fn new(gpu: &Gpu, growth: &Growth) -> Self {
        let all = all_meshes(growth);
        let room = all.iter().map(|(mesh, _)| size_of_val(&mesh.v[..]) as u64).sum();
        let vertices = gpu.space("plant vertices", room, BufferUsages::VERTEX | BufferUsages::COPY_DST);
        let room = all.iter().map(|(mesh, _)| index_bytes(mesh)).sum();
        let indices = gpu.space("plant indices", room, BufferUsages::INDEX | BufferUsages::COPY_DST);
        let (mut wholes, mut parts) = (Vec::new(), Vec::new());
        let (mut first_vertex, mut index_offset, mut first_twig) = (0, 0, 0);
        for (mesh, fade) in all {
            let format = index_format(mesh);
            let first = (index_offset / format.byte_size() as u64) as u32;
            let (corners, pieces) = cut(mesh);
            let twigs = first_twig..first_twig + mesh.twigs.len() as u32;
            wholes.push(Whole {
                parts: parts.len()..parts.len() + pieces.len(),
                fade,
                r: mesh.r,
                h: mesh.h,
                twigs: twigs.clone(),
                leaves_from: mesh
                    .twigs
                    .iter()
                    .map(|twig| twig.foot[1] + twig.along[1].min(0.0))
                    .fold(f32::INFINITY, f32::min),
            });
            parts.extend(pieces.into_iter().map(|mut piece| {
                piece.indices = first + piece.indices.start..first + piece.indices.end;
                Part { piece, format, first_vertex: first_vertex as i32, fade }
            }));
            gpu.queue.write_buffer(&vertices, first_vertex * CORNER.array_stride, bytemuck::cast_slice(&mesh.v));
            write_indices(gpu, &indices, index_offset, format, &corners);
            first_vertex += mesh.v.len() as u64;
            index_offset += index_bytes(mesh);
            first_twig = twigs.end;
        }
        Meshes { vertices, indices, wholes, parts }
    }

    /// The meshes of all kinds of trees with every leaf.
    pub fn trees(&self) -> impl Iterator<Item = &Whole> {
        self.wholes.iter().step_by(LEVELS).take(NT)
    }

    /// The parts of a tree that may reach into a region.
    fn reaching_into(&self, region: &Region, tree: usize, plant: &Plant) -> impl Iterator<Item = usize> {
        let region = region.seen_from(plant);
        self.wholes[tree].parts.clone().filter(move |&part| region.touches(&self.parts[part].piece))
    }

    /// Draw a mesh by itself, with whatever pipeline is set.
    pub fn draw_one(&self, pass: &mut wgpu::RenderPass, whole: &Whole) {
        let draws: Vec<Draw> = whole.parts.clone().map(|part| Draw { part, plants: 0..1, at: 0.0 }).collect();
        for bark in [true, false] {
            self.draw(pass, draws.iter(), bark, |_, _| {});
        }
    }

    /// Draw what there is of bark or of leaves. `prepare` gets to see each part before it is drawn.
    fn draw<'a>(
        &self,
        pass: &mut wgpu::RenderPass,
        draws: impl Iterator<Item = &'a Draw>,
        bark: bool,
        mut prepare: impl FnMut(&mut wgpu::RenderPass, &Part),
    ) {
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        let mut format = None;
        for Draw { part, plants, .. } in draws {
            let part = &self.parts[*part];
            if part.piece.bark != bark {
                continue;
            }
            if format.replace(part.format) != Some(part.format) {
                pass.set_index_buffer(self.indices.slice(..), part.format);
            }
            prepare(pass, part);
            pass.draw_indexed(part.piece.indices.clone(), part.first_vertex, plants.clone());
        }
    }
}

/// Every mesh with its way of coming and going, in the order described at `Meshes`.
fn all_meshes(growth: &Growth) -> Vec<(&Mesh, Fade)> {
    let trees = growth
        .trees
        .iter()
        .flat_map(|[near, far, shadow]| [(near, Fade::NearTree), (far, Fade::FarTree), (shadow, Fade::FarTree)]);
    let props = growth.props.iter().enumerate().map(|(i, mesh)| {
        let fade = if SMALL.contains(&(NT + i)) { Fade::Small } else { Fade::Prop };
        (mesh, fade)
    });
    trees.chain(props).chain([(&growth.far_boulder, Fade::FarBoulder)]).collect()
}

/// The twigs of all of them.
fn all_twigs(growth: &Growth) -> Vec<Twig> {
    all_meshes(growth).iter().flat_map(|(mesh, _)| &mesh.twigs).copied().collect()
}

/// Two bytes are enough for most meshes. The largest number that fits is left unused: some systems give it a meaning.
fn index_format(mesh: &Mesh) -> IndexFormat {
    if mesh.v.len() <= usize::from(u16::MAX) { IndexFormat::Uint16 } else { IndexFormat::Uint32 }
}

/// Room for the indices of a mesh. Whatever follows them starts at a multiple of four.
fn index_bytes(mesh: &Mesh) -> u64 {
    (mesh.i.len() as u64 * index_format(mesh).byte_size() as u64).next_multiple_of(4)
}

fn write_indices(gpu: &Gpu, buffer: &wgpu::Buffer, offset: u64, format: IndexFormat, indices: &[u32]) {
    if format == IndexFormat::Uint32 {
        gpu.queue.write_buffer(buffer, offset, bytemuck::cast_slice(indices));
        return;
    }
    let mut short: Vec<u16> = indices.iter().map(|&i| i as u16).collect();
    short.resize(short.len().next_multiple_of(2), 0);
    gpu.queue.write_buffer(buffer, offset, bytemuck::cast_slice(&short));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_plants_nearby_are_found() {
        // Sixteen cells with a plant in the middle of each
        let size = HALF / 2.0;
        let middle = |cell: usize| ((cell as f64 + 0.5) * size - HALF) as f32;
        let data = (0..16).map(|i| [middle(i % 4), 0.0, middle(i / 4), 1.0, 0.0, 0.0, 0.0, 0.0]).collect();
        let cells = Cells { size, n: 4, start: (0..=16).collect(), data };
        let count = |x: f64, z: f64, reach: f64| {
            around(&cells, vec3((x * size) as f32, 0.0, (z * size) as f32), (reach * size) as f32).count()
        };
        assert_eq!(count(0.5, 0.5, 0.1), 1);
        assert_eq!(count(0.5, 0.5, 0.6), 9);
        assert_eq!(count(-1.5, -1.5, 0.6), 4); // in a corner of the map
        assert_eq!(count(9.0, 0.5, 0.6), 0);
    }

    #[test]
    fn parts_are_drawn_in_the_order_of_their_first_plant() {
        let plant = |x: f32| [x, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let mut batches = Batches::new(4);
        for (part, x) in [(3, 1.0), (1, 2.0), (3, 3.0)] {
            batches.add(std::iter::once(part), &plant(x));
        }
        assert_eq!(batches.sort(|part| if part == 3 { 3 } else { 2 }), [1.0, 3.0, 2.0].map(plant));
        assert_eq!(batches.draws, [Draw { part: 3, plants: 0..2, at: 0.0 }, Draw { part: 1, plants: 2..3, at: 0.75 }]);
        let parts = |share: Range<f32>| batches.share(&share).map(|draw| draw.part).collect::<Vec<_>>();
        assert_eq!((parts(0.0..0.5), parts(0.5..1.0)), (vec![3], vec![1]));

        assert!(batches.sort(|_| 1).is_empty() && batches.draws.is_empty());
    }
}

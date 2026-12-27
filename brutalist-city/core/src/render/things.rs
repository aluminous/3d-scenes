//! Things and people that stand about or move in numbers: how detailed each is drawn, and lists of them for the graphics card.

use super::gpu::Gpu;
use crate::body::Net;
use crate::builder::{M, Prop, Vertex};
use crate::kinds::Kind;
use crate::math::Vec3;
use crate::{people, props};
use std::ops::Range;
use wgpu::*;

/// Twenty numbers, four to a line in the shaders: place and yaw; size, seed, height, turn of the wheels or part of a stride;
/// light from sky and lamps, share shown, pitch; what has moved since the last frame; four more by kind.
pub type Instance = [f32; 20];

/// The numbers for something that stands somewhere.
pub fn thing(p: &Prop, at: Vec3) -> Instance {
    let [x, y, z] = at.as_vec3().to_array();
    let mut i = [0.; 20];
    i[..10].copy_from_slice(&[x, y, z, p.yaw, p.size, p.seed, p.tall, 0., p.light[0], p.light[1]]);
    i[19] = 32.;
    i
}
/// Where in it the share shown is.
const SHOWN: usize = 10;

/// A mesh as it comes from the modelers. Without `triangles` it is made of quads.
pub struct Mesh<'a> {
    pub vertices: &'a [Vertex],
    pub triangles: Option<&'a [u32]>,
    /// The first vertex of its clear glass, which comes last.
    pub clear: usize,
}

/// A kind of thing, as it goes into a [`Stock`].
pub struct Entry<'a> {
    /// The most detailed first.
    pub meshes: Vec<Mesh<'a>>,
    /// How far away each of them is good enough.
    pub reach: &'a [f64],
    pub radius: f64,
    /// How many of the shadow maps it is drawn into, from the finest on.
    pub shade: usize,
}

impl<'a> Entry<'a> {
    pub fn thing(kind: Kind, levels: &'a [props::Model]) -> Self {
        let mesh = |m: &'a props::Model| Mesh { vertices: &m.mesh.verts, triangles: None, clear: m.clear as usize };
        let props::Info { reach, shade } = props::info(kind);
        Self { meshes: levels.iter().map(mesh).collect(), reach, radius: levels[0].radius, shade: shade.into() }
    }

    /// Somebody, or what they have with them. `who`: the figures come first, then the things.
    pub fn person(who: usize, levels: &'a [Net]) -> Self {
        let mesh = |n: &'a Net| {
            // people and things share a layout, in which the last numbers mean different things
            Mesh { vertices: bytemuck::cast_slice(&n.verts), triangles: Some(&n.index), clear: n.verts.len() }
        };
        let thing = who.checked_sub(people::FIGURES);
        let reach: &[f64] = thing.map_or(&people::REACH, |i| &people::ITEM_REACH[i]);
        Self { meshes: levels.iter().map(mesh).collect(), reach, radius: 1.35, shade: 2 }
    }
}

/// One of the meshes for a thing.
struct Level {
    first: i32,
    /// Everything but its clear glass. Leaves come last, and `leaves` are only these.
    solid: Range<u32>,
    leaves: Range<u32>,
    clear: Range<u32>,
    /// Those that are waiting to be drawn.
    list: Vec<Instance>,
}

/// See [`Entry`].
pub struct Model {
    levels: Range<usize>,
    reach: Vec<f64>,
    pub radius: f64,
    pub shade: usize,
}

/// Several of the same mesh.
#[derive(Clone, Debug)]
pub struct Batch {
    level: usize,
    instances: Range<u32>,
}

/// All meshes of a sort, in one buffer.
pub struct Stock {
    pub models: Vec<Model>,
    /// What `vertices` holds, for whoever builds a scene for rays out of it. Empty on cards that trace none.
    pub corners: Vec<Vertex>,
    levels: Vec<Level>,
    vertices: Buffer,
    indices: Buffer,
}

/// Where a mesh is in the buffers of a [`Stock`]: its first corner, and the triangles of everything hard and of its leaves, as
/// places in the list of indices.
pub struct Place {
    pub first: u32,
    pub hard: Range<u32>,
    pub leaves: Range<u32>,
}

/// How detailed something is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Detail {
    /// As its distance asks for. Close to the change both levels are drawn, and share the pixels between them.
    Smooth,
    /// For its shadow, which shows less of it. Never more detailed than this level.
    Shadow(usize),
}

/// A shadow is as detailed as the thing itself so many times farther away.
const SHADOW_AWAY: f64 = 2.;

impl Stock {
    /// `quads`: the triangles of things made of quads.
    pub fn new(gpu: &Gpu, label: &str, entries: &[Entry], quads: &Buffer) -> Self {
        let (mut all, mut levels, mut vertices, mut triangles) =
            (Vec::new(), Vec::new(), Vec::<Vertex>::new(), Vec::new());
        for entry in entries {
            let from = levels.len();
            for mesh in &entry.meshes {
                let from_here = vertices.len();
                vertices.extend(mesh.vertices);
                let (solid, leaves, clear) = if let Some(t) = mesh.triangles {
                    let start = triangles.len() as u32;
                    // the last corner of a triangle says what is the same all over it, and the graphics card looks at the first
                    triangles.extend(t.chunks_exact(3).flat_map(|t| [t[2], t[0], t[1]]));
                    let end = triangles.len() as u32;
                    (start..end, end..end, end..end)
                } else {
                    let (faces, _) = vertices[from_here..][..mesh.clear].as_chunks_mut::<4>();
                    let is_leaf = |f: &[Vertex; 4]| f[0].mat == M::Leaf as u8;
                    faces.sort_by_key(is_leaf);
                    let leaves = faces.partition_point(|f| !is_leaf(f)) as u32 * 6;
                    let (solid, end) = (mesh.clear as u32 / 4 * 6, mesh.vertices.len() as u32 / 4 * 6);
                    (0..solid, leaves..solid, solid..end)
                };
                levels.push(Level { first: from_here as i32, solid, leaves, clear, list: Vec::new() });
            }
            let Entry { reach, radius, shade, .. } = *entry;
            all.push(Model { levels: from..levels.len(), reach: reach.to_vec(), radius, shade });
        }
        let corners = if gpu.traces() { vertices.clone() } else { Vec::new() };
        let vertices = gpu.filled(label, BufferUsages::VERTEX | gpu.for_rays(), &vertices);
        let indices = if triangles.is_empty() {
            quads.clone()
        } else {
            gpu.filled(label, BufferUsages::INDEX | gpu.for_rays(), &triangles)
        };
        Self { models: all, corners, levels, vertices, indices }
    }

    pub fn vertices(&self) -> &Buffer {
        &self.vertices
    }

    pub fn indices(&self) -> &Buffer {
        &self.indices
    }

    /// One of the meshes for a thing. `level`: 0 is the finest, and the coarsest stands for all beyond it.
    pub fn place(&self, model: usize, level: usize) -> Place {
        let levels = &self.levels[self.models[model].levels.clone()];
        let l = &levels[level.min(levels.len() - 1)];
        Place { first: l.first as u32, hard: l.solid.start..l.leaves.start, leaves: l.leaves.clone() }
    }

    /// Puts something on the list of the right level. `away`: how far it is; `shown`: how many of its pixels, of 1.
    pub fn put(&mut self, model: usize, away: f64, detail: Detail, shown: f64, instance: &Instance) {
        let Model { levels, reach, .. } = &self.models[model];
        let Some(level) = reach.iter().position(|&r| away <= r).filter(|&l| l < levels.len()) else { return };
        let mut add = |level: usize, shown: f64| {
            let mut instance = *instance;
            instance[SHOWN] = shown as f32;
            self.levels[levels.start + level].list.push(instance);
        };
        if let Detail::Shadow(best) = detail {
            let level = reach.iter().position(|&r| away * SHADOW_AWAY <= r).unwrap_or(levels.len());
            add(level.max(best).min(levels.len() - 1), 1.);
            return;
        }
        let over = (away / reach[level] - 0.9) * 10.;
        let mut here = shown;
        if over > 0. {
            here = here.min(1. - over);
            if level + 1 < levels.len() && shown >= 1. {
                add(level + 1, -here.max(0.001)); // the other half of the pixels
            }
        }
        if here > 0.004 {
            add(level, here);
        }
    }

    /// Empties the lists into `all`.
    pub fn take(&mut self, all: &mut Vec<Instance>) -> Vec<Batch> {
        let mut batches = Vec::new();
        for (level, l) in self.levels.iter_mut().enumerate().filter(|(_, l)| !l.list.is_empty()) {
            let start = all.len() as u32;
            all.append(&mut l.list);
            batches.push(Batch { level, instances: start..all.len() as u32 });
        }
        batches
    }

    /// Draws them. Their instances have to be bound already.
    pub fn draw(&self, pass: &mut RenderPass, batches: &[Batch]) {
        self.draw_part(pass, batches, |l| l.solid.clone());
    }

    /// Draws them without their leaves, which need another shader.
    pub fn draw_hard(&self, pass: &mut RenderPass, batches: &[Batch]) {
        self.draw_part(pass, batches, |l| l.solid.start..l.leaves.start);
    }

    /// Draws their leaves only.
    pub fn draw_leaves(&self, pass: &mut RenderPass, batches: &[Batch]) {
        self.draw_part(pass, batches, |l| l.leaves.clone());
    }

    /// Draws their clear glass only.
    pub fn draw_clear(&self, pass: &mut RenderPass, batches: &[Batch]) {
        self.draw_part(pass, batches, |l| l.clear.clone());
    }

    fn draw_part(&self, pass: &mut RenderPass, batches: &[Batch], part: impl Fn(&Level) -> Range<u32>) {
        if batches.is_empty() {
            return;
        }
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), IndexFormat::Uint32);
        for b in batches {
            let level = &self.levels[b.level];
            let indices = part(level);
            if !indices.is_empty() {
                pass.draw_indexed(indices, level.first, b.instances.clone());
            }
        }
    }
}

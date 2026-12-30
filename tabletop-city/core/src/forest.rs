//! Trees. There are too many to draw them all: for every picture those are picked that can be seen, each with a shape that is
//! fine enough. A compute shader did that until December 2026, and the graphics card drew its lists by itself. On an Adreno
//! 830 no tree was to be seen then. So the processor picks them, and they are drawn in the same way as all that moves.

use std::ops::Range;

use tabletop_gen::actors::{tree, Grove};
use tabletop_gen::draw::{Mesh, Placed, TreeVertex};
use wgpu::*;

use crate::gpu::*;
use crate::math::*;
use crate::shapes::*;
use crate::stage::Part;

/// Broadleaves, conifers, palms.
const KINDS: usize = 3;
/// Shapes for far away, for the middle, and for close by.
const LEVELS: usize = 3;

/// How finely trees are drawn, seen from here.
#[derive(Clone, Copy, Debug)]
pub struct Detail {
    pub eye: P3,
    /// those that are closer show their finest shape
    pub fine: f64,
    /// those whose size is less than this part of their distance show the simplest one
    pub small: f64,
}
impl Detail {
    /// The simplest shapes for all of them.
    pub const COARSE: Self = Self { eye: [0.0; 3], fine: 0.0, small: 1e9 };
}

/// The trees that one pass draws.
struct Pick {
    /// where they stand; those of a kind and shape follow each other
    places: Buffer,
    /// and which those are, for each kind and shape
    spans: [[Range<u32>; LEVELS]; KINDS],
}
pub struct Forest {
    /// where each tree stands, for what rays meet; those of a kind follow each other
    pub places: Buffer,
    pub list: Vec<Placed>,
    shapes: [[Shape; LEVELS]; KINDS],
    /// a ball round each
    balls: Vec<[f32; 4]>,
    starts: [u32; KINDS + 1],
    picks: [Pick; 3],
    /// kept from pass to pass to save memory from being asked for: the numbers of those of one kind, and the places of all
    found: [Vec<u32>; LEVELS],
    chosen: Vec<Placed>,
}

impl Drop for Forest {
    fn drop(&mut self) {
        self.places.destroy();
        self.picks.iter().for_each(|p| p.places.destroy());
    }
}

impl Forest {
    pub fn new(gpu: &Gpu, groves: &[Grove], shapes: &mut Shapes) -> Self {
        let mut list: Vec<Placed> = vec![];
        let mut balls = vec![];
        let mut starts = [0; KINDS + 1];
        let shapes = std::array::from_fn(|kind| {
            let mesh = |detail| tree(detail, kind as u8, 5.0 + kind as f64);
            let ball = Ball::round(mesh(2).v.iter().map(|v| v.pos));
            for t in groves.iter().filter(|g| usize::from(g.kind) == kind).flat_map(|g| &g.list) {
                let Ball { p, r } = ball.placed(t);
                balls.push([p[0], p[1], p[2], r].map(|v| v as f32));
                list.push(*t);
            }
            starts[kind + 1] = list.len() as u32;
            [far_shape(kind), mesh(1), mesh(2)].map(|m| shapes.tree(&m))
        });
        // buffers must not be empty
        let size = (list.len().max(1) * size_of::<Placed>()) as u64;
        let places = gpu.buffer("trees", BufferUsages::STORAGE, size);
        gpu.write(&places, &list);
        let pick =
            |_| Pick { places: gpu.buffer("picked trees", BufferUsages::VERTEX, size), spans: Default::default() };
        Self {
            places,
            list,
            shapes,
            balls,
            starts,
            picks: [0, 1, 2].map(pick),
            found: Default::default(),
            chosen: vec![],
        }
    }

    /// The finest shape of each kind of tree, and how many there are of it.
    pub fn kinds(&self) -> [(Shape, u32); KINDS] {
        std::array::from_fn(|kind| (self.shapes[kind][LEVELS - 1].clone(), self.starts[kind + 1] - self.starts[kind]))
    }
    /// Picks the trees for one pass: those that can be seen, each with the shape that is fine enough.
    pub fn pick(&mut self, gpu: &Gpu, part: Part, seen: &Sides, detail: &Detail) {
        let Some(pick) = of(part).map(|i| &mut self.picks[i]) else { return };
        let sides = seen.0.map(|s| s.map(|v| v as f32));
        let (eye, fine, small) = (detail.eye.map(|v| v as f32), detail.fine as f32, detail.small as f32);
        self.chosen.clear();
        for (kind, spans) in pick.spans.iter_mut().enumerate() {
            self.found.iter_mut().for_each(Vec::clear);
            for i in self.starts[kind]..self.starts[kind + 1] {
                let [x, y, z, r] = self.balls[i as usize];
                if sides.iter().any(|s| s[0] * x + s[1] * y + s[2] * z + s[3] < -r) {
                    continue;
                }
                let away = ((x - eye[0]).powi(2) + (y - eye[1]).powi(2) + (z - eye[2]).powi(2)).sqrt();
                let level = if away < fine {
                    2
                } else if r < away * small {
                    0
                } else {
                    1
                };
                self.found[level].push(i);
            }
            for (span, found) in spans.iter_mut().zip(&self.found) {
                let from = self.chosen.len() as u32;
                self.chosen.extend(found.iter().map(|&i| self.list[i as usize]));
                *span = from..self.chosen.len() as u32;
            }
        }
        gpu.write(&pick.places, &self.chosen);
    }
    /// Draws the trees that were picked. Their corners must be bound.
    pub fn draw(&self, pass: &mut RenderPass, part: Part) {
        let Some(pick) = of(part).map(|i| &self.picks[i]) else { return };
        pass.set_vertex_buffer(2, pick.places.slice(..));
        for (shapes, spans) in self.shapes.iter().zip(&pick.spans) {
            // near ones first
            for (shape, span) in shapes.iter().zip(spans).rev().filter(|(_, span)| !span.is_empty()) {
                pass.draw_indexed(shape.indices.clone(), shape.base, span.clone());
            }
        }
    }
}
/// Which list a pass draws.
fn of(part: Part) -> Option<usize> {
    match part {
        Part::Picture | Part::Shapes => Some(0),
        Part::Still => Some(1),
        Part::Lasting => Some(2),
        Part::Movers => None,
    }
}

/// A tree that covers a few pixels: no trunk, and a crown with few corners that is as large as the others look.
fn far_shape(kind: usize) -> Mesh<TreeVertex> {
    let mut m = tree(0, kind as u8, 5.0 + kind as f64);
    let crown = |t: &&[u32]| m.v[t[0] as usize].uv[1] < 0.5;
    m.idx = m.idx.chunks_exact(3).filter(crown).flatten().copied().collect();
    if kind == 0 {
        for v in &mut m.v {
            v.pos = [v.pos[0] * 1.1, 5.6 + (v.pos[1] - 5.6) * 1.1, v.pos[2] * 1.1];
        }
    }
    m
}

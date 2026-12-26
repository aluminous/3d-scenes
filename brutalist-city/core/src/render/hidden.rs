//! Leaves out pieces of the city that are hidden behind others. The graphics card finds them by itself, in three steps:
//!
//! 1. It draws the depth of the pieces that were seen in the frame before, and nothing else. Most of them still are.
//! 2. It notes how far one can see in every part of the picture, and tests the box around each piece against that.
//! 3. It paints the pieces that passed. As their depth is mostly there already, nearly every pixel is painted just once.
//!
//! Shaders: hidden.wgsl, hidden_tiles.wgsl, hidden_pieces.wgsl.

use super::gpu::{Gpu, Holds, wgsl};
use super::proof::Proof;
use super::screen::Context;
use super::solid::PAINTERS;
use std::ops::Range;
use wgpu::*;

/// Faces of a stretch that are drawn or left out together. The same shader paints all of them.
pub const PIECE: usize = 32;
/// Stretches of city that can be there at a time, and pieces that each can have.
pub const MOST_STRETCHES: usize = 64;
const MOST_PIECES: usize = 1024;
/// Calls to draw them: one for each shader that paints a part of a stretch.
const MOST_CALLS: usize = MOST_STRETCHES * PAINTERS;
/// Pixels across a small tile and a large one.
const SMALL: u32 = 8;
const LARGE: u32 = 32;
/// Bytes that a call to draw something takes.
const CALL: u64 = 20;

/// The least and the greatest corner of a box.
pub type Bounds = [[f32; 3]; 2];

/// The box around a piece, `Piece` in the shader.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Piece {
    low: [f32; 3],
    seen: u32,
    high: [f32; 3],
    unused: u32,
}

/// All faces of a stretch that the same shader paints, `Part` in the shader.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Part {
    pub offset: [f32; 3],
    pub pieces: u32,
    pub first_piece: u32,
    pub first_corner: u32,
    pub first_face: u32,
    pub faces: u32,
}

/// Whether the graphics card can be trusted with the lists.
enum Trust {
    NotYet,
    Asked(Proof),
    Yes,
    /// Everything has to be drawn, and why.
    No(String),
}

/// A stretch that may be seen.
pub struct Seen<'a> {
    /// Its own among all stretches.
    pub place: usize,
    /// From the camera.
    pub offset: [f32; 3],
    /// Its corners, by the shader that paints them.
    pub painted: &'a [Range<u32>; PAINTERS],
}

pub struct Hidden {
    find_farthest: ComputePipeline,
    list_known: ComputePipeline,
    list_seen: ComputePipeline,
    tiles_layout: BindGroupLayout,
    lists_layout: BindGroupLayout,
    pieces: Buffer,
    parts: Buffer,
    /// A call for each part of a stretch, and the corners of the faces that it draws.
    calls: Buffer,
    corners: Buffer,
    groups: Option<Groups>,
    /// Parts in this frame, and the places for their corners.
    listed: Vec<Part>,
    places: u32,
    trust: Trust,
}

/// What has to be tied together again when the picture gets another size or the lists get longer.
struct Groups {
    depth: TextureView,
    /// Large tiles across the picture and up.
    across: [u32; 2],
    farthest: Buffer,
    tiles: BindGroup,
    lists: BindGroup,
}

impl Hidden {
    pub fn new(gpu: &Gpu, base: &BindGroupLayout) -> Self {
        let layout = |label, kinds: &[(u32, Holds)]| gpu.layout(label, ShaderStages::COMPUTE, kinds);
        let parts = (MOST_CALLS * size_of::<Part>()) as u64;
        let tiles_layout = layout("tiles", &[(0, Holds::Depth), (30, Holds::Fill)]);
        let fill = [32, 33, 34].map(|i| (i, Holds::Fill));
        let lists_layout = layout("pieces", &[&[(30, Holds::List), (31, Holds::Uniform(parts))], &fill[..]].concat());
        let tiles = gpu.module("tiles", wgsl!("common" "frame" "screen" "hidden" "hidden_tiles"));
        let lists = gpu.module("pieces", wgsl!("common" "frame" "screen" "hidden" "hidden_pieces"));
        let worker = |module, entry, layout| gpu.worker(entry, module, entry, &[base, layout]);
        let boxes = MOST_STRETCHES * MOST_PIECES * size_of::<Piece>();
        Self {
            find_farthest: worker(&tiles, "find_farthest", &tiles_layout),
            list_known: worker(&lists, "list_known", &lists_layout),
            list_seen: worker(&lists, "list_seen", &lists_layout),
            tiles_layout,
            lists_layout,
            pieces: gpu.buffer("pieces", BufferUsages::STORAGE, boxes as u64),
            parts: gpu.buffer("parts that may be seen", BufferUsages::UNIFORM, parts),
            calls: gpu.buffer(
                "calls",
                BufferUsages::STORAGE | BufferUsages::INDIRECT | BufferUsages::COPY_SRC,
                MOST_CALLS as u64 * CALL,
            ),
            corners: Self::corners(gpu, 1 << 20),
            groups: None,
            listed: Vec::new(),
            places: 0,
            trust: Trust::NotYet,
        }
    }

    fn corners(gpu: &Gpu, bytes: u64) -> Buffer {
        gpu.buffer("corners", BufferUsages::STORAGE | BufferUsages::INDEX | BufferUsages::COPY_SRC, bytes)
    }

    /// Learns the boxes around the pieces of a stretch. No two stretches have the same `place`, which is below
    /// [`MOST_STRETCHES`].
    pub fn learn<'a>(&self, gpu: &Gpu, place: usize, boxes: impl Iterator<Item = &'a Bounds>) {
        let pieces: Vec<_> = boxes.map(|&[low, high]| Piece { low, seen: 1, high, unused: 0 }).collect();
        assert!(pieces.len() <= MOST_PIECES, "a stretch with too many faces");
        let at = place * MOST_PIECES * size_of::<Piece>();
        gpu.queue.write_buffer(&self.pieces, at as u64, bytemuck::cast_slice(&pieces));
    }

    /// Gets ready for a frame. `depth`: the picture of depth that belongs to it.
    pub fn prepare<'a>(&mut self, gpu: &Gpu, stretches: impl Iterator<Item = Seen<'a>>, depth: &TextureView) {
        if let Trust::Asked(proof) = &self.trust
            && let Some(verdict) = proof.verdict()
        {
            self.trust = verdict.map_or_else(Trust::No, |()| Trust::Yes);
        }
        let mut first_corner = 0;
        let mut parts = Vec::new();
        for Seen { place, offset, painted } in stretches {
            let mut first_piece = (place * MOST_PIECES) as u32;
            for corners in painted {
                let [first_face, faces] = [corners.start, corners.len() as u32].map(|n| n / 4);
                let pieces = faces.div_ceil(PIECE as u32);
                parts.push(Part { offset, pieces, first_piece, first_corner, first_face, faces });
                first_piece += pieces;
                first_corner += faces * 6;
            }
        }
        gpu.queue.write_buffer(&self.parts, 0, bytemuck::cast_slice(&parts));
        (self.listed, self.places) = (parts, first_corner);

        let bytes = u64::from(first_corner) * 4;
        let longer = bytes > self.corners.size();
        if longer {
            self.corners.destroy();
            self.corners = Self::corners(gpu, bytes / 16 * 20);
        }
        if longer || self.groups.as_ref().is_none_or(|g| g.depth != *depth) {
            if let Some(old) = self.groups.take() {
                old.farthest.destroy();
            }
            self.groups = Some(self.tie(gpu, depth));
        }
    }

    fn tie(&self, gpu: &Gpu, depth: &TextureView) -> Groups {
        let size = [depth.texture().width(), depth.texture().height()];
        let tiles = |wide: u32| size.map(|v| v.div_ceil(wide));
        let all: u32 = [SMALL, LARGE].iter().map(|wide| tiles(*wide).iter().product::<u32>()).sum();
        let farthest = gpu.buffer("farthest", BufferUsages::STORAGE | BufferUsages::COPY_SRC, u64::from(all) * 4);
        let depth_view = (0, BindingResource::TextureView(depth));
        let lists = [&farthest, &self.parts, &self.pieces, &self.corners, &self.calls];
        let lists: Vec<_> = (30..).zip(lists.map(Buffer::as_entire_binding)).collect();
        Groups {
            tiles: gpu.bind("tiles", &self.tiles_layout, &[depth_view, (30, farthest.as_entire_binding())]),
            lists: gpu.bind("pieces", &self.lists_layout, &lists),
            across: tiles(LARGE),
            depth: depth.clone(),
            farthest,
        }
    }

    /// Lists what was seen in the frame before.
    pub fn list_known(&self, f: &Context, encoder: &mut CommandEncoder) {
        let Some(groups) = &self.groups else { return };
        let mut pass = f.gpu.work(encoder, "known pieces");
        pass.set_bind_group(0, f.base, &[]);
        pass.set_bind_group(1, &groups.lists, &[]);
        pass.set_pipeline(&self.list_known);
        pass.dispatch_workgroups(self.listed.len() as u32, 1, 1);
    }

    /// Lists all that can be seen, once the depth of what was known is there.
    pub fn list_seen(&self, f: &Context, encoder: &mut CommandEncoder) {
        let Some(groups) = &self.groups else { return };
        let mut pass = f.gpu.work(encoder, "seen pieces");
        pass.set_bind_group(0, f.base, &[]);
        pass.set_bind_group(1, &groups.tiles, &[]);
        pass.set_pipeline(&self.find_farthest);
        pass.dispatch_workgroups(groups.across[0], groups.across[1], 1);
        pass.set_bind_group(1, &groups.lists, &[]);
        pass.set_pipeline(&self.list_seen);
        pass.dispatch_workgroups(self.listed.len() as u32, 1, 1);
    }

    /// Has a look at the lists of this frame, unless that has been done. For a frame in which nothing is still appearing.
    pub fn prove(&mut self, gpu: &Gpu, encoder: &mut CommandEncoder) {
        if let (Trust::NotYet, Some(groups)) = (&self.trust, &self.groups) {
            let from = [&self.calls, &self.corners, &groups.farthest];
            self.trust = Trust::Asked(Proof::new(gpu, encoder, &self.listed, self.places, from));
        }
    }

    /// Why the lists are of no use here and everything has to be drawn instead.
    pub fn trouble(&self) -> Option<&str> {
        if let Trust::No(why) = &self.trust { Some(why) } else { None }
    }

    /// Gets ready to draw what is on the lists.
    pub fn begin(&self, pass: &mut RenderPass) {
        pass.set_index_buffer(self.corners.slice(..), IndexFormat::Uint32);
    }

    /// Draws what is on one of the lists. `number`: which of the stretches in [`Hidden::prepare`] it is. `who`: who paints it.
    pub fn draw(&self, pass: &mut RenderPass, number: usize, who: usize) {
        pass.draw_indexed_indirect(&self.calls, (number * PAINTERS + who) as u64 * CALL);
    }
}

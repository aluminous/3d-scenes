//! Rocks are drawn in patches of 64 triangles. In every frame, and for every view of its own, a compute shader picks those that are in
//! sight and face us (`pick.wgsl`), and one draw shows them all. Without it, three of four triangles would be sent for nothing.

use crate::atlas::FRAME_SLOT;
use crate::gpu::*;
use crate::programs::{Layouts, Programs};
use crate::props::Draw;
use crate::quarry::Quarry;
use std::ops::Range;
use wgpu::*;

/// How many views a frame has. `pick.wgsl` and `boulder.wgsl` have the same number.
pub const VIEWS: usize = 4;
/// Bytes to a draw, and to a patch that was picked.
const DRAW: u64 = 20;
const PICKED: u64 = 8;

/// Bytes for the draws and as many patches.
fn size(patches: u32) -> u64 {
    VIEWS as u64 * DRAW + u64::from(patches) * PICKED
}

/// Up to 64 patches of one copy of a rock. The same as `Chunk` in `pick.wgsl`, which fills in `picked`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Chunk {
    /// Which copy; from the 17th bit on, how often its strips are cut in four (`strip.wgsl`).
    copy: u32,
    /// The first corner and the first patch of its mesh.
    corner: u32,
    patch: u32,
    /// Which patch of the mesh comes first here.
    from: u32,
    picked: [u32; 4],
}

pub struct Patches {
    chunks: Vec<Chunk>,
    /// Which chunks belong to each view, and where its part of `picked` begins.
    views: [(Range<u32>, u32); VIEWS],
    /// Patches so far.
    most: u32,
    list: Stream,
    /// A draw for every view, then the patches that were picked.
    picked: Buffer,
    /// The triangles of a patch.
    triangles: Buffer,
    pick: BindGroup,
    /// What the rocks are painted from.
    pub stone: BindGroup,
    /// Takes the place of what a pass does not read.
    pub nothing: BindGroup,
}

/// Squares along both sides of a patch.
const SIDES: [u16; 2] = [8, 4];

/// Two triangles to each square. The lowest four bits of a corner count along the row, the others count rows.
fn triangles() -> Vec<u16> {
    let [wide, high] = SIDES;
    let squares = (0..high).flat_map(|y| (0..wide).map(move |x| y * 16 + x));
    squares.flat_map(|a| [a, a + 1, a + 16, a + 16, a + 1, a + 17]).collect()
}

impl Patches {
    pub fn new(gpu: &Gpu, layouts: &Layouts, quarry: &Quarry, copies: &Stream) -> Self {
        let list = Stream::new(gpu, "chunks", 1 << 14);
        let picked = Self::room(gpu, 1 << 14);
        let (pick, stone) = Self::bind(gpu, layouts, quarry, copies, &list, &picked);
        Self {
            chunks: vec![],
            views: Default::default(),
            most: 0,
            list,
            picked,
            triangles: gpu.filled("patch", BufferUsages::INDEX, &triangles()),
            pick,
            stone,
            nothing: gpu.bind("nothing", &layouts.nothing, &[]),
        }
    }

    fn room(gpu: &Gpu, patches: u32) -> Buffer {
        gpu.buffer("picked", BufferUsages::STORAGE | BufferUsages::INDIRECT, size(patches))
    }

    fn bind(
        gpu: &Gpu,
        layouts: &Layouts,
        quarry: &Quarry,
        copies: &Stream,
        list: &Stream,
        picked: &Buffer,
    ) -> (BindGroup, BindGroup) {
        let all = |label, layout, buffers: [&Buffer; 4]| {
            let resources: [_; 4] = std::array::from_fn(|i| (i as u32, buffers[i].as_entire_binding()));
            gpu.bind(label, layout, &resources)
        };
        (
            all("pick", &layouts.pick, [&list.buffer, &copies.buffer, &quarry.bounds, picked]),
            all("stone", &layouts.stone, [&quarry.carvings, &copies.buffer, &quarry.corners, picked]),
        )
    }

    /// Begins a new frame.
    pub fn clear(&mut self) {
        self.chunks.clear();
        self.views = Default::default();
        self.most = 0;
    }

    /// The rocks that may be seen in a view, the nearest first.
    pub fn list(&mut self, view: u32, rocks: &[Draw]) {
        let (first, from) = (self.most, self.chunks.len() as u32);
        for d in rocks {
            let patches = d.part.index.len() as u32;
            let fold = (patches / 5).ilog2() / 2;
            let (corner, patch) = (d.part.base as u32, d.part.index.start);
            for copy in d.copies.clone() {
                let chunk = |from| Chunk { copy: copy | fold << 16, corner, patch, from, picked: [0; 4] };
                self.chunks.extend((0..patches).step_by(64).map(chunk));
                self.most += patches;
            }
        }
        self.views[view as usize] = (from..self.chunks.len() as u32, first);
    }

    /// What the frame of a view has to know: which view it is, where its parts of the lists begin, and how many chunks it has.
    pub fn view(&self, view: u32) -> [u32; 4] {
        let (chunks, first) = &self.views[view as usize];
        [view, chunks.start, *first, chunks.len() as u32]
    }

    /// Hands the lists over, when all views have been listed. `moved`: the copies lie in another buffer now.
    pub fn write(&mut self, gpu: &Gpu, layouts: &Layouts, quarry: &Quarry, copies: &Stream, moved: bool) {
        let small = self.picked.size() < size(self.most);
        if small {
            self.picked = Self::room(gpu, self.most * 5 / 4);
        }
        if self.list.write(gpu, &self.chunks) | small | moved {
            (self.pick, self.stone) = Self::bind(gpu, layouts, quarry, copies, &self.list, &self.picked);
        }
        let [wide, high] = SIDES.map(u32::from);
        gpu.queue.write_buffer(&self.picked, 0, bytemuck::cast_slice(&[[wide * high * 6, 0, 0, 0, 0u32]; VIEWS]));
    }

    /// Picks what each view shows.
    pub fn pick(&self, gpu: &Gpu, encoder: &mut CommandEncoder, programs: &Programs, frame: &BindGroup) {
        if self.chunks.is_empty() {
            return;
        }
        let mut pass = gpu.work(encoder, "pick");
        pass.set_bind_group(1, &self.pick, &[]);
        let [look, add, put] = &programs.pick;
        for (step, chunk_by_chunk) in [(look, true), (add, false), (put, true)] {
            pass.set_pipeline(step);
            for (view, (chunks, _)) in (0..).zip(&self.views).filter(|(_, (chunks, _))| !chunks.is_empty()) {
                pass.set_bind_group(0, frame, &[view * FRAME_SLOT as u32]);
                pass.dispatch_workgroups(if chunk_by_chunk { chunks.len() as u32 } else { 1 }, 1, 1);
            }
        }
    }

    pub fn draw(&self, pass: &mut RenderPass, view: u32) {
        pass.set_bind_group(2, &self.stone, &[]);
        pass.set_index_buffer(self.triangles.slice(..), IndexFormat::Uint16);
        pass.draw_indexed_indirect(&self.picked, u64::from(view) * DRAW);
    }
}

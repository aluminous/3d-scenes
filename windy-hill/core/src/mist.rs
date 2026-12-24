//! Mist: from dusk to the morning it lies in the hollows and over the tarn, and what stands in a low sun draws its shafts in it.

use crate::gpu::*;
use crate::land::{raw, SEA};
use crate::programs::Layouts;
use crate::shaders;
use crate::textures::half;
use wgpu::*;

/// Cells of the grid across the page all together, and slices of it in depth.
const ACROSS: f64 = 9216.;
const DEEP: u32 = 48;
/// The map of the valley floor: metres along its side, and cells. `mist.wgsl` has the same width.
const FLOOR: f64 = 6400.;
const CELLS: usize = 128;

pub struct Mist {
    program: ComputePipeline,
    layout: BindGroupLayout,
    floor: TextureView,
}

/// The mist in front of a page of one size.
pub struct Veil {
    pub view: TextureView,
    bound: BindGroup,
    size: [u32; 2],
}

/// For every cell the lowest of those round it, or their mean; `reach`: how many to each side.
fn round_about(map: &[f32], reach: usize, lowest: bool) -> Vec<f32> {
    let near = |i: usize| i.saturating_sub(reach)..(i + reach + 1).min(CELLS);
    let cell = |k: usize| {
        let cells = near(k / CELLS).flat_map(|j| near(k % CELLS).map(move |i| map[j * CELLS + i]));
        if lowest {
            cells.fold(f32::MAX, f32::min)
        } else {
            let (sum, count) = cells.fold((0., 0.), |(s, n), v| (s + v, n + 1.));
            sum / count
        }
    };
    (0..CELLS * CELLS).map(cell).collect()
}

impl Mist {
    pub fn new(gpu: &Gpu, layouts: &Layouts) -> Self {
        let at = |i: usize| ((i as f64 + 0.5) / CELLS as f64 - 0.5) * FLOOR;
        let ground: Vec<_> = (0..CELLS * CELLS).map(|k| raw(at(k % CELLS), at(k / CELLS)).max(SEA) as f32).collect();
        let floor = round_about(&round_about(&round_about(&ground, 4, true), 3, false), 3, false);
        let floor: Vec<_> = floor.into_iter().map(|v| half(v.into())).collect();
        let size = [CELLS as u32, CELLS as u32, 1];
        let layout = gpu.layout("mist", ShaderStages::COMPUTE, &[(0, Kind::Texture), (1, Kind::Field3)]);
        Self {
            program: gpu.compute("mist", shaders::MIST, &[&layouts.frame, &layouts.world, &layout], &[]),
            floor: gpu.image("floor", size, TextureFormat::R16Float, &[bytemuck::cast_slice(&floor)]),
            layout,
        }
    }

    /// The grid for a page of this size.
    pub fn veil(&self, gpu: &Gpu, [w, h]: [u32; 2]) -> Veil {
        let across = (ACROSS * f64::from(w) / f64::from(h)).sqrt().round().clamp(16., 256.);
        let size = [across as u32, (ACROSS / across).round().clamp(16., 256.) as u32];
        let usage = TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING;
        let view = gpu.texture("veil", [size[0], size[1], DEEP], FIELD, usage, 1, 1).create_view(&Default::default());
        let resources = [(0, BindingResource::TextureView(&self.floor)), (1, BindingResource::TextureView(&view))];
        Veil { bound: gpu.bind("mist", &self.layout, &resources), view, size }
    }

    /// Works it out anew.
    pub fn settle(&self, gpu: &Gpu, encoder: &mut CommandEncoder, frame: &BindGroup, world: &BindGroup, veil: &Veil) {
        let mut pass = gpu.work(encoder, "mist");
        pass.set_pipeline(&self.program);
        pass.set_bind_group(0, frame, &[0]);
        pass.set_bind_group(1, world, &[]);
        pass.set_bind_group(2, &veil.bound, &[]);
        pass.dispatch_workgroups(veil.size[0].div_ceil(8), veil.size[1].div_ceil(8), 1);
    }
}

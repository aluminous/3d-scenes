//! What falls from the trees: petals of the cherries, and now and then a yellow leaf of a plane tree. Some are in the air, and
//! many lie on the ground below. Also the water of fountains, which is in the air as well.
//!
//! Shaders: petals.wgsl, petals_air.wgsl, fallen_map.wgsl, fallen.wgsl; fountain.wgsl.

use super::gpu::{ADD, Gpu, Look, paint, target, wgsl};
use super::solid::INSTANCE;
use crate::kinds::Kind;
use std::ops::Range;
use wgpu::*;

/// How far away one sees them in the air, in meters.
pub const SEEN: f64 = 50.;
/// Trees that they fall from at a time, and how many from each.
pub const MOST_TREES: usize = 24;
pub const FROM_A_TREE: u32 = 160;

/// How far away one sees the water of a fountain, and how many corners it has: see fountain.wgsl.
pub const FOUNTAIN_SEEN: f64 = 90.;
pub const FOUNTAIN_CORNERS: u32 = 4680;

/// A map of the city from above needs a red and a green value: petals and leaves.
const FORMAT: TextureFormat = TextureFormat::Rg8Unorm;
const TEXELS: u32 = 512;

/// What a tree is to shaders/petals.wgsl: 1 for a cherry, 0 for a plane tree. Nothing falls from the others, nor from plane
/// trees that are still green. `loses_any` in the shader has the last word on those.
pub fn sheds(kind: Kind, seed: f32) -> Option<f32> {
    match kind {
        Kind::Cherry0 | Kind::Cherry1 => Some(1.),
        Kind::Plane0 | Kind::Plane1 | Kind::Plane2 if rand1(seed * 17.3 + 3.) > 0.899 => Some(0.),
        _ => None,
    }
}

/// The same as in shaders/common.wgsl, but for the last digits.
fn rand1(x: f32) -> f32 {
    let mut p = (x * 0.1031).fract();
    p *= p + 33.33;
    p *= p + p;
    p.fract()
}

/// How much lies where. It covers the same part of the city as the map of heights and is drawn together with it.
pub fn map(gpu: &Gpu) -> TextureView {
    gpu.canvas("fallen", [TEXELS, TEXELS, 1], FORMAT, 1).create_view(&Default::default())
}

/// Draws that map.
pub struct Fallen {
    pipeline: RenderPipeline,
    map: TextureView,
}

impl Fallen {
    /// `map`: see [`map`].
    pub fn new(gpu: &Gpu, frame: &BindGroupLayout, map: TextureView) -> Self {
        let module = gpu.module("fallen", wgsl!("common" "frame" "petals" "fallen_map"));
        let pipeline = gpu.pipeline(&Look {
            layouts: &[frame],
            buffers: &[INSTANCE],
            targets: &[target(FORMAT, Some(ADD))],
            ..Look::new("fallen", &module, "below_tree", Some("paint_fallen"))
        });
        Self { pipeline, map }
    }

    pub fn map(&self) -> &TextureView {
        &self.map
    }

    /// `trees`: which of the instances these are.
    pub fn draw(&self, gpu: &Gpu, frame: &BindGroup, encoder: &mut CommandEncoder, all: &Buffer, trees: Range<u32>) {
        let mut pass = gpu.draw(encoder, "fallen", &[paint(&self.map, false)], None);
        if trees.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, frame, &[]);
        pass.set_vertex_buffer(0, all.slice(..));
        pass.draw(0..6, trees);
    }
}

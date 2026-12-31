//! Blades of grass on the lawns around the camera. A small map from above says where lawns are, how high and in what color. A
//! compute shader puts tufts there and lists those that can be seen, fewer and wider ones the farther away they are.
//!
//! Shaders: lawn_map.wgsl, grass_list.wgsl, grass.wgsl.

use super::gpu::{BYTES, Gpu, Holds, Look, depths, paint, target, wgsl};
use super::screen::Context;
use super::shadows::from_above;
use super::view::View;
use crate::math::{Vec3, round, v3};
use glam::DMat4 as Mat4;
use wgpu::*;

/// How far away the last of them stand, in meters.
pub const SEEN: f64 = 22.;
/// Meters across the map, and texels.
const SIZE: f64 = 64.;
const TEXELS: u32 = 512;
/// How far the camera gets before the map is drawn again.
const STEP: f64 = 8.;
/// The map shows what lies between these heights: nothing that hangs over a lawn.
const TOP: f64 = 2.5;
const DEEP: f64 = 3.;
/// Lawns higher up are on roofs, where nobody gets close to them.
pub const GROUND: f32 = 2.;

/// Tufts are looked for in squares of so many meters, all of a square at once.
pub const SQUARE: f64 = 2.;
pub const MOST_SQUARES: usize = 576;
/// Tufts to a square, along an edge.
pub const TUFTS: i64 = 16;
/// How many can be drawn, and the bytes that each takes.
pub const MOST: u64 = 16_384;
const TUFT: u64 = 32;
/// Blades in a tuft. Each has two corners at its foot, two halfway up and one at its tip.
const BLADES: u16 = 16;

/// Patterns on the ground come round again after so many squares.
const LAP: i64 = (3072. / SQUARE) as i64;

pub struct Grass {
    list: ComputePipeline,
    group: BindGroup,
    look: RenderPipeline,
    /// The map: its color, its height, and what is on top.
    map: [TextureView; 3],
    middle: Option<[f64; 2]>,
    squares: Buffer,
    count: u32,
    tufts: Buffer,
    call: Buffer,
    corners: Buffer,
}

/// The part of a lawn that can be near: the least and the greatest corner, relative to the camera.
pub type Lawn = [Vec3; 2];

impl Grass {
    /// `solid`: the layouts for all that is solid.
    pub fn new(gpu: &Gpu, solid: &[&BindGroupLayout; 3]) -> Self {
        let map =
            [("lawns", BYTES), ("height of lawns", TextureFormat::R16Float), ("depth of lawns", super::gpu::DEPTH)]
                .map(|(label, format)| {
                    gpu.canvas(label, [TEXELS, TEXELS, 1], format, 1).create_view(&Default::default())
                });
        let squares = gpu.buffer("squares", BufferUsages::UNIFORM, MOST_SQUARES as u64 * 16);
        let tufts = gpu.buffer("tufts", BufferUsages::STORAGE | BufferUsages::VERTEX, MOST * TUFT);
        let call = gpu.buffer("call for tufts", BufferUsages::STORAGE | BufferUsages::INDIRECT, 20);
        let layout = gpu.layout(
            "tufts",
            ShaderStages::COMPUTE,
            &[
                (0, Holds::Texture),
                (1, Holds::Texture),
                (30, Holds::Fill),
                (31, Holds::Fill),
                (32, Holds::Uniform(squares.size())),
            ],
        );
        let group = gpu.bind(
            "tufts",
            &layout,
            &[
                (0, BindingResource::TextureView(&map[0])),
                (1, BindingResource::TextureView(&map[1])),
                (30, tufts.as_entire_binding()),
                (31, call.as_entire_binding()),
                (32, squares.as_entire_binding()),
            ],
        );
        let lister = gpu.module("tufts", wgsl!("common" "frame" "noise" "grass_list"));
        let module = gpu.module("grass", wgsl!("common" "frame" "surface" "grass"));
        let tuft = VertexBufferLayout {
            array_stride: TUFT,
            step_mode: VertexStepMode::Instance,
            attributes: &vertex_attr_array![0 => Float32x4, 1 => Unorm8x4, 2 => Snorm8x4, 3 => Float32x2],
        };
        let corners: Vec<u16> =
            (0..BLADES).flat_map(|b| [0, 1, 2, 2, 1, 3, 2, 3, 4].map(|corner| b * 5 + corner)).collect();
        Self {
            list: gpu.worker("tufts", &lister, "list_tufts", &[solid[0], &layout]),
            group,
            look: gpu.pipeline(&Look {
                layouts: solid,
                buffers: &[tuft],
                targets: &super::solid::still(),
                depth: Some(true),
                ..Look::new("grass", &module, "blade_of_grass", Some("paint_grass"))
            }),
            map,
            middle: None,
            squares,
            count: 0,
            tufts,
            call,
            corners: gpu.filled("blades", BufferUsages::INDEX, &corners),
        }
    }

    /// The map has to be drawn again before it is used.
    pub fn forget(&mut self) {
        self.middle = None;
    }

    /// Finds out where to look for tufts. Tells whether the map has to be drawn, too.
    pub fn prepare(&mut self, gpu: &Gpu, eye: Vec3, view: &View, lawns: &[Lawn]) -> bool {
        let squares = squares(eye, view, lawns);
        self.count = squares.len() as u32;
        if squares.is_empty() {
            return false;
        }
        gpu.queue.write_buffer(&self.squares, 0, bytemuck::cast_slice(&squares));
        // the shader counts the tufts
        gpu.queue.write_buffer(&self.call, 0, bytemuck::cast_slice(&[u32::from(BLADES) * 9, 0, 0, 0, 0]));
        let old = self.middle.is_none_or(|[x, z]| (eye.x - x).abs().max((eye.z - z).abs()) > STEP);
        if old {
            // whole texels, so that nothing changes from map to map
            let texel = SIZE / f64::from(TEXELS);
            self.middle = Some([eye.x, eye.z].map(|v| round(v / texel) * texel));
        }
        old
    }

    /// Where the middle of the map is, seen from the camera, and how many meters it has across.
    pub fn place(&self, eye: Vec3) -> [f64; 3] {
        let [x, z] = self.middle.unwrap_or([eye.x, eye.z]);
        [x - eye.x, z - eye.z, SIZE]
    }

    pub fn matrix(&self, eye: Vec3) -> Mat4 {
        from_above(eye, self.middle.unwrap_or_default(), SIZE, TOP, DEEP)
    }

    /// Begins to draw the map.
    pub fn map<'e>(&self, gpu: &Gpu, encoder: &'e mut CommandEncoder) -> RenderPass<'e> {
        let [color, height, depth] = &self.map;
        gpu.draw(encoder, "lawns", &[paint(color, false), paint(height, false)], depths(depth))
    }

    pub fn list(&self, f: &Context, encoder: &mut CommandEncoder) {
        if self.count == 0 {
            return;
        }
        let mut pass = f.gpu.work(encoder, "tufts");
        pass.set_pipeline(&self.list);
        pass.set_bind_group(0, f.base, &[]);
        pass.set_bind_group(1, &self.group, &[]);
        pass.dispatch_workgroups(self.count, 1, 1);
    }

    pub fn draw(&self, pass: &mut RenderPass) {
        if self.count == 0 {
            return;
        }
        pass.set_pipeline(&self.look);
        pass.set_vertex_buffer(0, self.tufts.slice(..));
        pass.set_index_buffer(self.corners.slice(..), IndexFormat::Uint16);
        pass.draw_indexed_indirect(&self.call, 0);
    }
}

/// What the two parts of the map look like.
pub fn map_targets() -> [ColorTargetState; 2] {
    [target(BYTES, None), target(TextureFormat::R16Float, None)]
}

/// The squares of the ground that can be seen and have a lawn: their corner relative to the camera, and the number of their first
/// tuft across the avenue and along it.
fn squares(eye: Vec3, view: &View, lawns: &[Lawn]) -> Vec<[f32; 4]> {
    let near: Vec<_> = lawns.iter().filter(|[min, max]| distance(*min, *max) < SEEN).collect();
    let mut squares = Vec::new();
    if near.is_empty() {
        return squares;
    }
    let numbers = |v: f64| (((v - SEEN) / SQUARE).floor() as i64)..=(((v + SEEN) / SQUARE).floor() as i64);
    for k in numbers(eye.z) {
        for i in numbers(eye.x) {
            let (x, z) = (i as f64 * SQUARE - eye.x, k as f64 * SQUARE - eye.z);
            let seen = near.iter().any(|[min, max]| {
                let low = v3(x.max(min.x), min.y, z.max(min.z));
                let high = v3((x + SQUARE).min(max.x), max.y + 0.15, (z + SQUARE).min(max.z));
                low.x < high.x && low.z < high.z && distance(low, high) < SEEN && view.sees_box(low, high)
            });
            if seen && squares.len() < MOST_SQUARES {
                squares.push([x as f32, z as f32, (i * TUFTS) as f32, (k.rem_euclid(LAP) * TUFTS) as f32]);
            }
        }
    }
    squares
}

/// How far a box is from the camera.
fn distance(min: Vec3, max: Vec3) -> f64 {
    min.max(-max).max(Vec3::ZERO).length()
}

#[cfg(test)]
mod tests {
    use super::super::view::Camera;
    use super::*;

    #[test]
    fn squares_lie_ahead_and_on_the_lawn() {
        let eye = v3(3., 1.6, 5000.);
        let camera = Camera { at: eye, ahead: Vec3::Z, up: Vec3::Y, velocity: Vec3::ZERO, angle: 0.98 };
        let view = View::new(&camera, 1.8, [0.; 2]);
        let lawn = [v3(-4., -1.6, -50.), v3(5., -0.6, 50.)];
        let found = squares(eye, &view, &[lawn]);
        assert!(found.len() > 20 && found.len() < 80, "{}", found.len());
        assert!(found.iter().all(|s| s[0] > -6. && s[0] < 5. && s[1] > -2. && s[1] < 22.));
        assert!(squares(eye, &view, &[[v3(-4., -40., -50.), v3(5., -39., 50.)]]).is_empty(), "far below");
        assert!(squares(eye, &view, &[]).is_empty());
    }
}

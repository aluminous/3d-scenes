//! The waves on the water and the nets of light they throw (`waves.wgsl`).

use crate::chance::Chance;
use crate::gpu::*;
use crate::math::*;
use crate::shaders;
use crate::tiles::TILE;
use wgpu::*;

/// The square of water that repeats, in tiles.
pub const WIDE: f64 = 32.;
/// Twelve waves of each size. From how many to how many of them fit into the square, and how steep all of a size are together.
const SIZES: [([f64; 2], f64); 4] = [([1.2, 3.2], 0.020), ([4., 8.], 0.034), ([9., 17.], 0.034), ([18., 34.], 0.030)];
pub const EACH: usize = 12;
/// How strong the lenses are, the weakest one and each compared with the one before: so many tiles light is moved for a slope of 1.
pub const WEAKEST: f64 = 0.2;
pub const STEP: f64 = 2.2;
/// Pixels of the picture of the slopes.
const SLOPES: u32 = 256;
/// How far the sheet of light reaches over the square on each side, as a share of it.
const OVER: f64 = 0.16;

#[derive(Clone, Copy)]
struct Wave {
    /// Radians for each tile.
    way: [f64; 2],
    slope: f64,
    /// Radians for each second.
    speed: f64,
    start: f64,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniform {
    all: [[f32; 4]; 4 * EACH],
    lens: [[f32; 4]; 8],
    strength: [[f32; 4]; 2],
    more: [f32; 4],
}

pub struct Waves {
    all: Vec<Wave>,
    uniform: Buffer,
    /// How the water slopes across and along: of the two larger sizes of waves, and of the two smaller ones.
    pub slopes: [TextureView; 2],
    /// The nets of light, one for every strength of a lens.
    pub nets: [TextureView; 2],
    levels: Vec<[TextureView; 2]>,
    halving: Vec<BindGroup>,
    sheet: Buffer,
    corners: u32,
    squares: u32,
    side: u32,
    slope_look: RenderPipeline,
    net_look: RenderPipeline,
    halve_look: RenderPipeline,
    numbers: BindGroup,
    lenses: BindGroup,
}

impl Waves {
    /// `side`: pixels of the nets of light, a power of two. `squares`: how finely the sheet of light is cut, along a side.
    pub fn new(gpu: &Gpu, side: u32, squares: u32) -> Self {
        let mut chance = Chance::at(3, &[]);
        let all = SIZES
            .iter()
            .flat_map(|&([least, most], steep)| (0..EACH).map(move |i| (i, least, most, steep)))
            .map(|(i, least, most, steep)| {
                // whole numbers of waves fit into the square, and they go in all directions
                let turn = (i as f64 + chance.between(-0.4, 0.4)) / EACH as f64 * TAU;
                let count = least * (most / least).powf(chance.unit());
                let [a, b] = [turn.cos(), turn.sin()].map(|v| (v * count).round());
                let [a, b] = if a == 0. && b == 0. { [1., 0.] } else { [a, b] };
                let way = [a, b].map(|n| n * TAU / WIDE);
                // gravity drives the long ones and the skin of the water the short ones; and all of it is a little lazy
                let k = way[0].hypot(way[1]) / TILE;
                let speed = (9.81 * k + 7.3e-5 * k * k * k).sqrt() * 0.55;
                Wave { way, slope: steep * (2. / EACH as f64).sqrt(), speed, start: chance.unit() * TAU }
            })
            .collect();

        let module = gpu.module("waves", shaders::waves());
        let numbers_layout = gpu.layout("wave numbers", ShaderStages::VERTEX_FRAGMENT, &[Kind::Uniform]);
        let lenses_layout = gpu.layout("lenses", ShaderStages::VERTEX, &[Kind::Pixels, Kind::Pixels]);
        let halve_layout = gpu.layout("halve", ShaderStages::FRAGMENT, &[Kind::Pixels, Kind::Pixels]);
        let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
        let slopes = ["coarse slopes", "fine slopes"]
            .map(|name| gpu.texture(&plain(name, [SLOPES, SLOPES, 1], LIGHT, usage)).create_view(&Default::default()));
        let count = side.ilog2() - 2;
        let nets = ["net", "wide net"].map(|name| {
            gpu.texture(&TextureDescriptor { mip_level_count: count, ..plain(name, [side, side, 1], LIGHT, usage) })
        });
        let levels: Vec<_> = (0..count).map(|i| [level(&nets[0], i), level(&nets[1], i)]).collect();
        let halving = levels.iter().map(|[a, b]| gpu.bind("halve", &halve_layout, &[view(a), view(b)])).collect();
        let uniform = gpu.buffer("waves", BufferUsages::UNIFORM, size_of::<Uniform>() as u64);
        let across = squares + 1;
        let sheet: Vec<u32> = (0..squares * squares)
            .flat_map(|i| {
                let a = i / squares * across + i % squares;
                [a, a + 1, a + across, a + 1, a + across + 1, a + across]
            })
            .collect();
        Self {
            all,
            nets: nets.map(|n| n.create_view(&Default::default())),
            levels,
            halving,
            sheet: gpu.filled("sheet of light", BufferUsages::INDEX, &sheet),
            corners: sheet.len() as u32,
            squares,
            side,
            slope_look: gpu.pipeline(&Look::picture("slopes", &module, "slopes", &[&numbers_layout], &[LIGHT, LIGHT])),
            net_look: gpu.pipeline(&Look {
                vertex: "drape",
                blend: Blend::Add,
                ..Look::picture("net", &module, "gleam", &[&numbers_layout, &lenses_layout], &[LIGHT])
            }),
            halve_look: gpu.pipeline(&Look::picture("halve", &module, "halve", &[&halve_layout], &[LIGHT, LIGHT])),
            numbers: gpu.bind("wave numbers", &numbers_layout, &[uniform.as_entire_binding()]),
            lenses: gpu.bind("lenses", &lenses_layout, &[view(&slopes[0]), view(&slopes[1])]),
            slopes,
            uniform,
        }
    }

    /// `time` in seconds, `strength`: how high the waves are, 1 as usual.
    pub fn draw(&self, gpu: &Gpu, encoder: &mut CommandEncoder, time: f64, strength: f64) {
        let mut u = Uniform {
            all: [[0.; 4]; 4 * EACH],
            lens: [[0.; 4]; 8],
            strength: [[0.; 4]; 2],
            more: [self.squares as f32, self.side as f32, OVER as f32, 0.],
        };
        for (to, w) in u.all.iter_mut().zip(&self.all) {
            let course = (w.start - w.speed * time).rem_euclid(TAU);
            *to = [w.way[0], w.way[1], course, w.slope * strength].map(|v| v as f32);
        }
        for (i, shares) in u.lens.iter_mut().enumerate() {
            let lens = lens(i);
            *shares = focus(lens, strength).map(|v| v as f32);
            u.strength[i / 4][i % 4] = lens as f32;
        }
        gpu.write(&self.uniform, 0, &[u]);

        let [a, b] = &self.slopes;
        let mut pass = gpu.draw(encoder, "slopes", &[Some(paint(a, None)), Some(paint(b, None))], None);
        pass.set_pipeline(&self.slope_look);
        pass.set_bind_group(0, &self.numbers, &[]);
        pass.draw(0..3, 0..1);
        drop(pass);
        for (i, net) in (0..).zip(&self.levels[0]) {
            let mut pass = gpu.draw(encoder, "nets", &[Some(paint(net, None))], None);
            pass.set_pipeline(&self.net_look);
            pass.set_bind_group(0, &self.numbers, &[]);
            pass.set_bind_group(1, &self.lenses, &[]);
            pass.set_index_buffer(self.sheet.slice(..), IndexFormat::Uint32);
            pass.draw_indexed(0..self.corners, 0, i * 4..i * 4 + 4);
        }
        for (from, [a, b]) in self.halving.iter().zip(&self.levels[1..]) {
            let mut pass = gpu.draw(encoder, "nets", &[Some(paint(a, None)), Some(paint(b, None))], None);
            pass.set_pipeline(&self.halve_look);
            pass.set_bind_group(0, from, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

/// How strong the lens of a net is.
fn lens(i: usize) -> f64 {
    WEAKEST * STEP.powi(i as i32)
}
/// How much each size of wave counts for a lens. Waves that are too short for it would only blur the net, so they count less; and
/// where all of them together are too weak or too strong to make a good one, they are helped a little.
fn focus(lens: f64, strength: f64) -> [f64; 4] {
    let bend = SIZES.map(|([a, b], steep)| (a * b).sqrt() * TAU / WIDE * steep * strength.max(0.05) * lens);
    let share = bend.map(|b| 1. / (1. + (b / 0.5).powi(2)));
    let all = bend.iter().zip(share).map(|(b, s)| (b * s).powi(2)).sum::<f64>().sqrt();
    let help = clamp(0.5 / all, 0.6, 2.2);
    share.map(|s| s * help)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shaders::tests::same;

    #[test]
    fn shaders_know_the_same_fields() {
        same!(Uniform, "Waves" in shaders::waves(), all lens strength more);
    }
}

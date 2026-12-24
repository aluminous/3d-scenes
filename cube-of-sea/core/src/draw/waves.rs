//! Turns the coefficients of the waves into maps of the surface.

use wgpu::*;

use super::gpu::*;
use crate::ocean::{HALF, Ocean, SEA_A, SEA_B, SEA_N};
use crate::quality::Fineness;

/// Texels around the block on the map of the long waves, so that waves shifted in from outside are there.
const PAD: f64 = 8.0;

/// Draws one map from two others.
struct Pass {
    into: Vec<TextureView>,
    from: BindGroup,
    pipeline: RenderPipeline,
}

pub struct Waves {
    tank: TextureView,
    bands: [TextureView; 2],
    passes: Vec<Pass>,
    /// Height, slope and squeeze.
    pub surf: Map,
    /// How far the water was carried sideways.
    pub shift: Map,
}

impl Waves {
    pub fn new(gpu: &Gpu, place: &BindGroupLayout, code: &ShaderModule, q: &Fineness) -> Self {
        let from = gpu.layout(&[NUMBERS, NUMBERS]);
        let layout = gpu.pipeline_layout(&[place, &from]);
        const PAIR: TextureFormat = TextureFormat::Rg32Float;
        const FOUR: TextureFormat = TextureFormat::Rgba32Float;
        let (modes, sea, short) = (q.modes as u32, SEA_N as u32, q.short);
        let long = q.long + 2 * PAD as u32;
        let detail = q.waves();

        let tank = gpu.sheet(PAIR, modes);
        let bands = [(); 2].map(|_| gpu.sheet(FOUR, sea));
        let map = |size| gpu.map(FOUR, size, 1, 1);
        let [tank_x, long_x, long_z] = [[long, modes], [long, sea], [long, long]].map(map);
        let [short_x, short_z] = [[short, sea], [short, short]].map(map);
        let surf = gpu.map(TextureFormat::Rgba16Float, [q.surface; 2], 1, q.surface.ilog2() + 1);
        let shift = gpu.map(TextureFormat::Rg16Float, [q.surface; 2], 1, 1);

        let first = -PAD * detail.long;
        let pass = |paint, into: &[&Map], [a, b]: [&TextureView; 2], formats: &[TextureFormat], constants: &[(&str, f64)]| Pass {
            into: into.iter().map(|m| m.into[0].clone()).collect(),
            from: gpu.bind(&from, &[BindingResource::TextureView(a), BindingResource::TextureView(b)]),
            pipeline: gpu.pipeline(Recipe { paint: Some(paint), into: formats, constants, ..screen(&layout, code) }),
        };
        let passes = vec![
            pass("tank_x", &[&tank_x], [&tank, &tank], &[FOUR], &[("MODES", modes as f64), ("FIRST", first), ("STEP", detail.long)]),
            pass("sea_x", &[&long_x], [&tank, &bands[0]], &[FOUR], &[("FIRST", first - HALF), ("STEP", detail.long), ("TILE", SEA_A)]),
            pass("long_z", &[&long_z], [&tank_x.view, &long_x.view], &[FOUR], &[("MODES", modes as f64), ("FIRST", first), ("STEP", detail.long), ("TILE", SEA_A)]),
            pass("sea_x", &[&short_x], [&tank, &bands[1]], &[FOUR], &[("STEP", detail.short), ("TILE", SEA_B)]),
            pass("sea_z", &[&short_z], [&tank, &short_x.view], &[FOUR], &[("STEP", detail.short), ("TILE", SEA_B)]),
            pass("surface", &[&surf, &shift], [&long_z.view, &short_z.view], &[TextureFormat::Rgba16Float, TextureFormat::Rg16Float], &[("LONG", 1.0 / detail.long), ("SHORT", 1.0 / detail.short)]),
        ];
        Waves { tank, bands, passes, surf, shift }
    }

    /// Works out the surface as it is `ahead` seconds after the last step.
    pub fn draw(&self, gpu: &Gpu, to: &mut CommandEncoder, place: &BindGroup, ocean: &mut Ocean, ahead: f64) {
        ocean.pack(ahead);
        gpu.upload(&self.tank, &ocean.tank);
        for (view, band) in self.bands.iter().zip(&ocean.bands) {
            gpu.upload(view, &band.out);
        }
        for p in &self.passes {
            paint(to, &p.into.iter().collect::<Vec<_>>(), &p.pipeline, &[place, &p.from]);
        }
        gpu.halve(to, &self.surf, 0);
    }
}

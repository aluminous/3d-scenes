//! Turns the coefficients of the waves into maps of the surface.

use std::f64::consts::{PI, TAU};

use wgpu::*;

use super::gpu::*;
use crate::ocean::{HALF, Ocean, REACH, SEA_A, SEA_B, SEA_N, SIDE};
use crate::quality::Fineness;

/// Texels around the block on the map of the long waves, so that waves shifted in from outside are there.
const PAD: f64 = 8.0;

/// Adds up waves in one direction.
struct Sum {
    pipeline: ComputePipeline,
    from: BindGroup,
    /// Workgroups along both axes.
    groups: [u32; 2],
}

pub struct Waves {
    tank: TextureView,
    bands: [TextureView; 2],
    sums: Vec<Sum>,
    maps: BindGroup,
    surface: RenderPipeline,
    /// Height, slope and squeeze.
    pub surf: Map,
    /// How far the water was carried sideways.
    pub shift: Map,
}

impl Waves {
    pub fn new(gpu: &Gpu, place: &BindGroupLayout, waves: &ShaderModule, surface: &ShaderModule, q: &Fineness) -> Self {
        const PAIR: TextureFormat = TextureFormat::Rg32Float;
        const FOUR: TextureFormat = TextureFormat::Rgba32Float;
        const SOFT: TextureFormat = TextureFormat::Rgba16Float;
        const OUT: [TextureFormat; 2] = [TextureFormat::Rgba16Float, TextureFormat::Rg16Float];
        let (modes, sea, short, detail) = (q.modes as u32, SEA_N as u32, q.short, q.waves());
        let long = q.long + 2 * PAD as u32;
        let across = REACH.map(|n| 2 * n as u32 + 1);

        let tank = gpu.sheet(PAIR, modes);
        let bands = [(); 2].map(|_| gpu.sheet(FOUR, sea));
        let map = |size| gpu.board(FOUR, size);
        let [tank_x, long_x, long_z] = [[long, modes], [long, across[0]], [long, long]].map(map);
        let [short_x, short_z] = [[short, across[1]], [short, short]].map(map);
        let [long_shift, short_shift] = [long, short].map(|n| gpu.board(SOFT, [n, n]));
        let unused = gpu.board(SOFT, [1, 1]);

        // Where the texels are, see Place in waves.wgsl
        let places = |band: usize, size: u32, first: f64, step: f64| {
            let turns = |four: u32, k: f64, origin: f64| {
                let angle = [0, 1, 2, 3].map(|i| k * (first + step * f64::from(4 * four + i) - origin));
                [angle.map(|a| a.cos() as f32), angle.map(|a| a.sin() as f32)]
            };
            let k = TAU / [SEA_A, SEA_B][band];
            let all: Vec<_> = (0..size / 4).map(|i| [turns(i, PI / SIDE, -HALF), turns(i, k, 0.0), turns(i, -(REACH[band] as f64) * k, 0.0)]).collect();
            gpu.filled(&all, BufferUsages::STORAGE)
        };
        let places = [places(0, long, -HALF - PAD * detail.long, detail.long), places(1, short, 0.0, detail.short)];

        let layout = gpu.compute_layout(&[NUMBERS, NUMBERS, LIST, written(FOUR), written(SOFT)]);
        let sum = |name, band: usize, from: [&TextureView; 2], into: [&TextureView; 2], along: [u32; 2]| {
            let size = into[0].texture().size();
            let [a, b, c, d] = [from[0], from[1], into[0], into[1]].map(BindingResource::TextureView);
            Sum {
                pipeline: gpu.compute(&[&layout], waves, name, &[("MODES", modes.into()), ("REACH", REACH[band] as f64)]),
                from: gpu.bind(&layout, &[a, b, places[band].as_entire_binding(), c, d]),
                groups: [size.width.div_ceil(8 * along[0]), size.height.div_ceil(8 * along[1])],
            }
        };
        const X: [u32; 2] = [4, 1]; // texels that are worked out together
        const Z: [u32; 2] = [1, 4];
        let sums = vec![
            sum("tank_x", 0, [&tank, &tank], [&tank_x, &unused], X),
            sum("sea_x", 0, [&tank, &bands[0]], [&long_x, &unused], X),
            sum("sea_x", 1, [&tank, &bands[1]], [&short_x, &unused], X),
            sum("long_z", 0, [&tank_x, &long_x], [&long_z, &long_shift], Z),
            sum("short_z", 1, [&tank, &short_x], [&short_z, &short_shift], Z),
        ];

        let from = gpu.layout(&[NUMBERS, NUMBERS, PICTURE, PICTURE]);
        let constants = [("LONG", 1.0 / detail.long), ("SHORT", 1.0 / detail.short), ("PAD", PAD)];
        Waves {
            tank,
            bands,
            sums,
            maps: gpu.bind(&from, &[&long_z, &short_z, &long_shift, &short_shift].map(BindingResource::TextureView)),
            surface: gpu.pipeline(Recipe { paint: Some("surface"), into: &OUT, constants: &constants, ..screen(&gpu.pipeline_layout(&[place, &from]), surface) }),
            surf: gpu.map(OUT[0], [q.surface; 2], 1, q.surface.ilog2() + 1),
            shift: gpu.map(OUT[1], [q.surface; 2], 1, 1),
        }
    }

    /// Works out the surface as it is `ahead` seconds after the last step.
    pub fn draw(&self, gpu: &Gpu, to: &mut CommandEncoder, place: &BindGroup, ocean: &mut Ocean, ahead: f64) {
        ocean.pack(ahead);
        gpu.upload(&self.tank, &ocean.tank);
        for (view, band) in self.bands.iter().zip(&ocean.bands) {
            gpu.upload(view, &band.out);
        }
        let mut pass = to.begin_compute_pass(&Default::default());
        for Sum { pipeline, from, groups: [x, z] } in &self.sums {
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, from, &[]);
            pass.dispatch_workgroups(*x, *z, 1);
        }
        drop(pass);
        paint(to, &[&self.surf.into[0], &self.shift.into[0]], &self.surface, &[place, &self.maps]);
        gpu.halve(to, &self.surf, 0);
    }
}

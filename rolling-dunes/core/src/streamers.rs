//! Sand that the wind drives over the ground. It runs in streamers: narrow ones, about a meter apart, that wander, part and
//! join, and each lasts for some seconds only.
//!
//! Where eddies press fast air on the ground, sand comes up. The air carries it along and draws it out into threads, until
//! it comes to rest. The graphics card works this out for a piece of ground that goes round at its edges and moves along
//! with the wind down there (`streamers.wgsl`). `running.wgsl` lays that piece over all of the land, and what comes to an
//! edge of it flies off there (`smoke.wgsl`).
//!
//! Time here is that of the wind, as in `plume.rs`.

use crate::gpu::*;
use wgpu::*;

/// Points of the piece along the wind, and across, where the streamers are narrow.
const SIZE: [u32; 2] = [256, 512];
/// How large the piece is, in meters.
pub const PIECE: [f32; 2] = [32., 16.];
/// The piece, and how often it is there at half the size of the one before, for what is far away.
const LEVELS: u32 = 7;
const FORMAT: TextureFormat = TextureFormat::R16Float;

/// One of two pictures that take turns.
struct Side {
    all: Texture,
    levels: Vec<TextureView>,
    /// What the other one is made from, and each of the smaller ones of this.
    from: Vec<BindGroup>,
    group: BindGroup,
}

pub struct Streamers {
    params: Buffer,
    run: RenderPipeline,
    half: RenderPipeline,
    sides: [Side; 2],
    now: usize,
    began: bool,
}

impl Streamers {
    /// `seen_by`: one picture, for the passes that draw the ground and what flies off its edges. `round`: a sampler that
    /// goes round.
    pub fn new(gpu: &Gpu, seen_by: &BindGroupLayout, noise: &TextureView, round: &Sampler) -> Self {
        use Kind::{Sampler, Texture, Uniform};
        let params = gpu.buffer("streamers", BufferUsages::UNIFORM, 16);
        let layout = gpu.layout("streamers", ShaderStages::FRAGMENT, &[Uniform, Sampler, Texture, Texture]);
        let module = gpu.module("streamers", include_str!("shaders/streamers.wgsl"));
        let look = |fragment| {
            gpu.pipeline(&Look {
                label: "streamers",
                module: &module,
                vertex: "vs",
                fragment,
                layouts: &[&layout],
                buffers: &[],
                strip: false,
                inside: false,
                target: FORMAT,
                blend: None,
                depth: None,
                samples: 1,
            })
        };
        let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC;
        let sides = [(); 2].map(|_| {
            let all = gpu.texture("streamers", [SIZE[0], SIZE[1], 1], FORMAT, usage, LEVELS, 1);
            let level = |base_mip_level| {
                all.create_view(&TextureViewDescriptor {
                    base_mip_level,
                    mip_level_count: Some(1),
                    ..Default::default()
                })
            };
            let levels: Vec<_> = (0..LEVELS).map(level).collect();
            let from = |level| {
                let sampler = BindingResource::Sampler(round);
                gpu.bind("streamers", &layout, &[params.as_entire_binding(), sampler, seen(noise), seen(level)])
            };
            Side {
                from: levels.iter().map(from).collect(),
                levels,
                group: gpu.bind("streamers", seen_by, &[seen(&all.create_view(&Default::default()))]),
                all,
            }
        });
        Self { run: look("fs_run"), half: look("fs_half"), params, sides, now: 0, began: false }
    }

    pub fn group(&self) -> &BindGroup {
        &self.sides[self.now].group
    }

    /// The piece. For tests.
    pub fn sand(&self) -> &Texture {
        &self.sides[self.now].all
    }

    /// Lets the wind blow for `dt` seconds of its own time, up to `time`.
    pub fn step(&mut self, gpu: &Gpu, dt: f32, time: f32) {
        if !self.began {
            // as if it had blown for a while
            self.began = true;
            for k in (1..=24).rev() {
                self.one(gpu, 0.1, time - 0.1 * k as f32, false);
            }
        }
        // no longer steps than that, but after a pause it need not catch up
        let steps = (dt / 0.05).ceil().clamp(0., 3.) as u32;
        for k in 1..=steps {
            self.one(gpu, (dt / steps as f32).min(0.05), time, k == steps);
        }
    }

    fn one(&mut self, gpu: &Gpu, dt: f32, time: f32, last: bool) {
        gpu.queue.write_buffer(&self.params, 0, bytemuck::cast_slice(&[dt, time, 0., 0.]));
        let mut encoder = gpu.encoder("streamers");
        let old = &self.sides[self.now];
        self.now = 1 - self.now;
        let new = &self.sides[self.now];
        let smaller = if last { &new.levels[1..] } else { &[] };
        let halves = smaller.iter().zip(&new.from).map(|(to, from)| (to, from, &self.half));
        for (to, from, pipeline) in [(&new.levels[0], &old.from[0], &self.run)].into_iter().chain(halves) {
            let mut pass = gpu.draw(&mut encoder, "streamers", to, None, None);
            pass.set_bind_group(0, from, &[]);
            pass.set_pipeline(pipeline);
            pass.draw(0..3, 0..1);
        }
        gpu.submit(encoder);
    }
}

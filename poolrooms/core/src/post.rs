//! From the picture of the maze to the one on the screen (`post.wgsl`): glow, a light meter, and the look of film.

use crate::gpu::*;
use wgpu::*;

/// The longer side of the picture that glow is made of. It is always this large, so that a finer or coarser picture is not brighter.
const GLOW: f64 = 384.;
const LEVELS: usize = 6;
/// This one is measured.
const METER: usize = 4;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniform {
    size: [f32; 4],
    how: [f32; 4],
}

/// How the picture is developed.
#[derive(Clone, Copy, Debug)]
pub struct Develop {
    /// How far the light meter gets towards what it sees, 1 for at once.
    pub ease: f64,
    /// How bright all is wanted, 1 as usual.
    pub exposure: f64,
    /// Seconds, for the grain.
    pub time: f64,
    pub glow: f64,
}

pub struct Post {
    layout: BindGroupLayout,
    shrink: RenderPipeline,
    halve: RenderPipeline,
    grow: RenderPipeline,
    measure: RenderPipeline,
    post: RenderPipeline,
    uniform: Buffer,
    smooth: Sampler,
    /// One pixel: the logarithm of how bright it is.
    meter: TextureView,
    dark: TextureView,
}

/// What depends on the size of the picture.
pub struct Film {
    size: [f32; 4],
    levels: Vec<TextureView>,
    /// For the first step, those from each level to the next, back again, the meter, and the last step.
    first: BindGroup,
    down: Vec<BindGroup>,
    meter: BindGroup,
    last: BindGroup,
}

impl Post {
    pub fn new(gpu: &Gpu, format: TextureFormat) -> Self {
        let brighter = metalfx::brighter(format);
        let module =
            gpu.module("post", &[&brighter, include_str!("shaders/common.wgsl"), include_str!("shaders/post.wgsl")]);
        let kinds = [Kind::Uniform, Kind::Texture, Kind::Texture, Kind::Texture, Kind::Sampler];
        let layout = gpu.layout("post", ShaderStages::FRAGMENT, &kinds);
        let look = |name, blend, target: TextureFormat| {
            gpu.pipeline(&Look { blend, ..Look::picture(name, &module, name, &[&layout], &[target]) })
        };
        let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
        let one = |name| gpu.texture(&plain(name, [1, 1, 1], LIGHT, usage)).create_view(&Default::default());
        Self {
            shrink: look("shrink", Blend::Over, LIGHT),
            halve: look("halve", Blend::Over, LIGHT),
            grow: look("grow", Blend::Add, LIGHT),
            measure: look("measure", Blend::Veil, LIGHT),
            post: look("post", Blend::Over, format),
            uniform: gpu.buffer("post", BufferUsages::UNIFORM, size_of::<Uniform>() as u64),
            smooth: gpu.sampler("smooth", false, 1),
            meter: one("meter"),
            dark: one("nothing"),
            layout,
        }
    }

    /// `picture`: what the maze is drawn on, `size`: how large that is.
    pub fn film(&self, gpu: &Gpu, picture: &TextureView, size: [u32; 2]) -> Film {
        let [w, h] = size.map(|n| f64::from(n.max(1)));
        let small = [w, h].map(|n| (n * GLOW / w.max(h)).round().max(1.) as u32);
        let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
        let levels: Vec<_> = (0..LEVELS)
            .map(|i| {
                let [w, h] = small.map(|n| (n >> i).max(1));
                gpu.texture(&plain("glow", [w, h, 1], LIGHT, usage)).create_view(&Default::default())
            })
            .collect();
        let bind = |from: &TextureView, glow: &TextureView, meter: &TextureView| {
            let all = [self.uniform.as_entire_binding(), view(from), view(glow), view(meter), sampler(&self.smooth)];
            gpu.bind("post", &self.layout, &all)
        };
        Film {
            size: [w, h, 1. / w, 1. / h].map(|v| v as f32),
            first: bind(picture, &self.dark, &self.dark),
            down: levels.iter().map(|l| bind(l, &self.dark, &self.dark)).collect(),
            meter: bind(&levels[METER], &self.dark, &self.dark),
            last: bind(picture, &levels[0], &self.meter),
            levels,
        }
    }

    pub fn draw(&self, gpu: &Gpu, encoder: &mut CommandEncoder, film: &Film, to: &TextureView, how: Develop) {
        let more = [how.ease, how.exposure, how.time.rem_euclid(10.), how.glow].map(|v| v as f32);
        gpu.write(&self.uniform, 0, &[Uniform { size: film.size, how: more }]);
        let mut step = |label, look: &RenderPipeline, from: &BindGroup, to: &TextureView, keep: bool| {
            let mut target = paint(to, None);
            if keep {
                target.ops.load = LoadOp::Load;
            }
            let mut pass = gpu.draw(encoder, label, &[Some(target)], None);
            pass.set_pipeline(look);
            pass.set_bind_group(0, from, &[]);
            pass.draw(0..3, 0..1);
        };
        step("glow", &self.shrink, &film.first, &film.levels[0], false);
        for i in 1..LEVELS {
            step("glow", &self.halve, &film.down[i - 1], &film.levels[i], false);
        }
        step("meter", &self.measure, &film.meter, &self.meter, true);
        for i in (1..LEVELS).rev() {
            step("glow", &self.grow, &film.down[i], &film.levels[i - 1], true);
        }
        step("post", &self.post, &film.last, to, false);
    }
}

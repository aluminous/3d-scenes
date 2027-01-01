//! From the picture of the maze to the one on the screen (`post.wgsl`): glow, a light meter, and the look of film.

use crate::gpu::*;
use crate::shaders;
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
    more: [f32; 4],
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
    /// How much of the picture that was kept is still there, from 1 to 0.
    pub before: f64,
    /// 1 for a picture as it is, 0 for a black one.
    pub shown: f64,
    /// How wet the eyes are: 1 just after a splash, 0 a little later.
    pub wet: f64,
}

pub struct Post {
    layout: BindGroupLayout,
    kept: BindGroupLayout,
    /// The picture to dissolve from, its glow, and how bright it was. Or nothing.
    before: BindGroup,
    shrink: RenderPipeline,
    halve: RenderPipeline,
    grow: RenderPipeline,
    measure: RenderPipeline,
    post: RenderPipeline,
    uniform: Buffer,
    smooth: Sampler,
    /// One pixel: the logarithm of how bright it is.
    meter: Texture,
    dark: TextureView,
}

/// What depends on the size of the picture.
pub struct Film {
    size: [f32; 4],
    glow: Texture,
    levels: Vec<TextureView>,
    /// For the first step, those from each level to the next, back again, the meter, and the last step.
    first: BindGroup,
    down: Vec<BindGroup>,
    meter: BindGroup,
    last: BindGroup,
}

impl Post {
    pub fn new(gpu: &Gpu, format: TextureFormat) -> Self {
        let module = gpu.module("post", shaders::post(format));
        let kinds = [Kind::Uniform, Kind::Texture, Kind::Texture, Kind::Texture, Kind::Sampler];
        let layout = gpu.layout("post", ShaderStages::FRAGMENT, &kinds);
        let kept = gpu.layout("kept", ShaderStages::FRAGMENT, &[Kind::Texture; 3]);
        let look = |name, blend, target: TextureFormat| {
            let layouts: &[&BindGroupLayout] = if name == "post" { &[&layout, &kept] } else { &[&layout] };
            gpu.pipeline(&Look { blend, ..Look::picture(name, &module, name, layouts, &[target]) })
        };
        let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_SRC;
        let one = |name| gpu.texture(&plain(name, [1, 1, 1], LIGHT, usage));
        let dark = one("nothing").create_view(&Default::default());
        Self {
            shrink: look("shrink", Blend::Over, LIGHT),
            halve: look("halve", Blend::Over, LIGHT),
            grow: look("grow", Blend::Add, LIGHT),
            measure: look("measure", Blend::Veil, LIGHT),
            post: look("post", Blend::Over, format),
            uniform: gpu.buffer("post", BufferUsages::UNIFORM, size_of::<Uniform>() as u64),
            smooth: gpu.sampler("smooth", false, 1),
            meter: one("meter"),
            before: gpu.bind("kept", &kept, &[view(&dark), view(&dark), view(&dark)]),
            dark,
            kept,
            layout,
        }
    }

    /// `picture`: what the maze is drawn on, `size`: how large that is.
    pub fn film(&self, gpu: &Gpu, picture: &TextureView, size: [u32; 2]) -> Film {
        let [w, h] = size.map(|n| f64::from(n.max(1)));
        let small = [w, h].map(|n| (n * GLOW / w.max(h)).round().max(1.) as u32);
        let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_SRC;
        let textures: Vec<_> = (0..LEVELS)
            .map(|i| {
                let [w, h] = small.map(|n| (n >> i).max(1));
                gpu.texture(&plain("glow", [w, h, 1], LIGHT, usage))
            })
            .collect();
        let levels: Vec<_> = textures.iter().map(|t| t.create_view(&Default::default())).collect();
        let bind = |from: &TextureView, glow: &TextureView, meter: &TextureView| {
            let all = [self.uniform.as_entire_binding(), view(from), view(glow), view(meter), sampler(&self.smooth)];
            gpu.bind("post", &self.layout, &all)
        };
        Film {
            size: [w, h, 1. / w, 1. / h].map(|v| v as f32),
            first: bind(picture, &self.dark, &self.dark),
            down: levels.iter().map(|l| bind(l, &self.dark, &self.dark)).collect(),
            meter: bind(&levels[METER], &self.dark, &self.dark),
            last: bind(picture, &levels[0], &self.meter.create_view(&Default::default())),
            glow: textures[0].clone(),
            levels,
        }
    }

    /// Keeps the last picture, to dissolve from it. `picture`: what the maze was drawn on.
    pub fn keep(&mut self, gpu: &Gpu, picture: &Texture, film: &Film) {
        let mut encoder = gpu.encoder("keep");
        let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
        let copies = [picture, &film.glow, &self.meter].map(|from| {
            let to = gpu.texture(&plain("kept", [from.width(), from.height(), 1], from.format(), usage));
            encoder.copy_texture_to_texture(from.as_image_copy(), to.as_image_copy(), from.size());
            to.create_view(&Default::default())
        });
        gpu.queue.submit([encoder.finish()]);
        self.before = gpu.bind("kept", &self.kept, &copies.each_ref().map(view));
    }
    /// It is not needed any more.
    pub fn forget(&mut self, gpu: &Gpu) {
        self.before = gpu.bind("kept", &self.kept, &[view(&self.dark), view(&self.dark), view(&self.dark)]);
    }

    pub fn draw(&self, gpu: &Gpu, encoder: &mut CommandEncoder, film: &Film, to: &TextureView, how: Develop) {
        let more = [how.ease, how.exposure, how.time.rem_euclid(10.), how.glow].map(|v| v as f32);
        let rest = [how.before, how.shown, how.wet, 0.].map(|v| v as f32);
        gpu.write(&self.uniform, 0, &[Uniform { size: film.size, how: more, more: rest }]);
        let meter = self.meter.create_view(&Default::default());
        let mut step = |label, look: &RenderPipeline, from: &BindGroup, to: &TextureView, keep: bool| {
            let mut target = paint(to, None);
            if keep {
                target.ops.load = LoadOp::Load;
            }
            let mut pass = gpu.draw(encoder, label, &[Some(target)], None);
            pass.set_pipeline(look);
            pass.set_bind_group(0, from, &[]);
            if label == "post" {
                pass.set_bind_group(1, &self.before, &[]);
            }
            pass.draw(0..3, 0..1);
        };
        step("glow", &self.shrink, &film.first, &film.levels[0], false);
        for i in 1..LEVELS {
            step("glow", &self.halve, &film.down[i - 1], &film.levels[i], false);
        }
        step("meter", &self.measure, &film.meter, &meter, true);
        for i in (1..LEVELS).rev() {
            step("glow", &self.grow, &film.down[i], &film.levels[i - 1], true);
        }
        step("post", &self.post, &film.last, to, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shaders::tests::same;

    #[test]
    fn shaders_know_the_same_fields() {
        same!(Uniform, "Post" in shaders::post(TextureFormat::Rgba8Unorm), size how more);
    }
}

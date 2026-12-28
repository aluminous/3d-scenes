//! Draws the land smaller than the picture and makes it large again: Snapdragon GSR 2 (`upscale.wgsl`).

use crate::gpu::*;
use crate::lens::Lens;
use metalfx::{Seen, Shot, Temporal};
use wgpu::*;

/// How far the view may drift from where the last picture was taken and still count as the same, in pixels.
const DRIFT: f32 = 0.2;

pub struct Upscale {
    params: Buffer,
    layouts: [BindGroupLayout; 2],
    way: RenderPipeline,
    join: RenderPipeline,
    /// Whether Apple's MetalFX puts the pictures together, where it can. It knows nothing of alpha: `finish` adds that.
    metalfx: bool,
    finish: RenderPipeline,
    /// What it has to know about the next picture.
    shot: Shot,
    /// What the picture that is remembered was taken with.
    last: Option<Lens>,
    /// Counts the pictures: each is shifted in another way.
    count: u32,
    /// How many there have been from here, and whether there were others before.
    still: u32,
    seen: bool,
}

/// What it needs for a picture of one size.
pub struct Small {
    pub size: [u32; 2],
    pub light: TextureView,
    way: TextureView,
    way_group: BindGroup,
    /// For the large picture that goes to the first of two, and to the second.
    join_groups: [BindGroup; 2],
    scaled: Option<(Temporal, BindGroup)>,
}

/// Spreads numbers evenly between 0 and 1, whatever their count.
fn halton(mut i: u32, base: u32) -> f32 {
    let (mut part, mut sum) = (1., 0.);
    while i > 0 {
        part /= base as f32;
        sum += part * (i % base) as f32;
        i /= base;
    }
    sum
}

/// How much one picture adds to what is known of a point, on average (`fs_join`).
fn much(scale: f32) -> f32 {
    const N: usize = 16;
    let lanczos = |far2: f32| {
        let y = (far2 * scale * scale * 0.25).min(1.) - 1.;
        let w = (0.75 * y + y * y) * y * y;
        w.max(w * 0.5)
    };
    let sum: f32 = (0..N * N)
        .map(|i| {
            let (x, y) = ((i % N) as f32 / N as f32 - 0.47, (i / N) as f32 / N as f32 - 0.47);
            let all = [[0., 0.], [1., 0.], [-1., 0.], [0., 1.], [0., -1.]];
            all.iter().map(|o| lanczos((x + o[0]).powi(2) + (y + o[1]).powi(2))).sum::<f32>().max(0.)
        })
        .sum();
    sum / (N * N) as f32 / 3.
}

impl Upscale {
    pub fn new(gpu: &Gpu, module: &ShaderModule, all: &BindGroupLayout, metalfx: bool) -> Self {
        use Kind::{Texture, Uniform};
        let layouts = [&[Uniform, Texture][..], &[Uniform, Texture, Texture, Texture]]
            .map(|kinds| gpu.layout("upscale", ShaderStages::FRAGMENT, kinds));
        let steps = [("fs_way", &layouts[0]), ("fs_join", &layouts[1]), ("fs_finish", &layouts[1])];
        let [way, join, finish] = steps.map(|(fragment, own)| {
            gpu.pipeline(&Look {
                label: "upscale",
                module,
                vertex: "vs",
                fragment,
                layouts: &[all, own],
                buffers: &[],
                strip: false,
                inside: false,
                target: LIGHT,
                blend: None,
                depth: None,
                samples: 1,
            })
        });
        let params = gpu.buffer("upscale", BufferUsages::UNIFORM, 7 * 16);
        let (metalfx, shot) =
            (metalfx && metalfx::can(&gpu.device), Shot { shift: [0.; 2], way: [0.; 2], fresh: true });
        Self { params, layouts, way, join, metalfx, finish, shot, last: None, count: 0, still: 0, seen: false }
    }

    /// `depth`: what the small picture is drawn with. `large`: the two pictures that take turns.
    pub fn small(&self, gpu: &Gpu, size: [u32; 2], depth: &TextureView, large: [&TextureView; 2]) -> Small {
        let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
        let [light, way] = [(); 2].map(|_| {
            gpu.texture("small picture", [size[0], size[1], 1], LIGHT, usage, 1, 1).create_view(&Default::default())
        });
        let params = || self.params.as_entire_binding();
        let way_group = gpu.bind("way", &self.layouts[0], &[params(), seen(&light)]);
        let join_groups = [1, 0].map(|last: usize| {
            gpu.bind("join", &self.layouts[1], &[params(), seen(&light), seen(&way), seen(large[last])])
        });
        let whole = |to: &Texture| {
            let [w, h] = [to.width(), to.height()];
            gpu.texture("MetalFX", [w, h, 1], LIGHT, metalfx::OUTPUT, 1, 1)
        };
        let scaled = self.metalfx.then(|| whole(large[0].texture())).and_then(|to| {
            let color = light.texture();
            let of = Seen { color, depth: depth.texture(), near_is_large: true, ways: way.texture() };
            let scaler = Temporal::new(&gpu.device, &gpu.queue, of, &to)?;
            let to = to.create_view(&Default::default());
            let resources = [params(), seen(&light), seen(&way), seen(&to)];
            Some((scaler, gpu.bind("finish", &self.layouts[1], &resources)))
        });
        Small { size, light, way, way_group, join_groups, scaled }
    }

    /// What is remembered no longer fits.
    pub fn forget(&mut self) {
        self.last = None;
    }

    /// Where the next picture goes, the first or the second.
    pub fn side(&self) -> usize {
        (self.count & 1) as usize
    }

    /// Gets ready for the next picture. `up`: how high the eye is above the ground. Returns how far to shift all that is
    /// drawn, where the picture goes from -1 to 1. `slow`: whether nothing but the wind changes in the scene.
    pub fn begin(&mut self, gpu: &Gpu, lens: &Lens, up: f32, small: [u32; 2], large: [u32; 2], slow: bool) -> [f32; 2] {
        self.count = self.count.wrapping_add(1);
        let shift = [2, 3].map(|base| halton(self.count % 32 + 1, base) - 0.5);
        let from = |n: [u32; 2]| n.map(|n| n as f32);
        let (small, large) = (from(small), from(large));
        let scale = [large[0] / small[0], large[1] / small[1]];
        let last = self.last.unwrap_or(*lens);
        let went = [0, 1, 2].map(|i| (lens.exact[i] - last.exact[i]) as f32);
        // how far that went, at most, for ground as near as it gets
        let apart = |a: [f32; 3], b: [f32; 3]| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt();
        let turned = apart(last.ahead, lens.ahead).max(apart(last.right, lens.right));
        let far = (turned + apart(went, [0.; 3]) / up.max(1e-3)) * large[0] * 0.5 / lens.half[0];
        // MetalFX wants to know the way from one picture to the next, however short
        let moves = self.metalfx || far > DRIFT || last.half != lens.half;
        self.still = if moves || self.last.is_none() { 0 } else { self.still + 1 };
        self.seen = self.last.is_some() && (moves || self.seen);
        let four = |a: [f32; 3], w: f32| [a[0], a[1], a[2], w];
        let by = |a: [f32; 3], k: f32| four(a.map(|v| v / k), 0.);
        // as much is known of what does not move as all the pictures of it tell together, but no more than of 100 or so
        let known = (self.still + if self.seen { 10 } else { 0 }) as f32 * much(scale[0].min(1.99));
        let rest = known.min(if slow { 4. } else { 1. });
        let params: [[f32; 4]; 7] = [
            by(last.right, last.half[0]),
            by(last.above, last.half[1]),
            four(last.ahead, 0.),
            four(went, if self.last.is_none() { 1. } else { 0. }),
            [small[0], small[1], shift[0], shift[1]],
            [scale[0].min(1.99), (scale[0] * scale[1]).powi(3).min(20.), lens.half[0], if moves { 1. } else { 0. }],
            [rest, (self.count as f32 * 0.618_034).fract(), 0., 0.],
        ];
        gpu.queue.write_buffer(&self.params, 0, bytemuck::cast_slice(&params));
        self.shot = Shot { shift: shift.map(|s| -s), way: small.map(|n| -n), fresh: self.last.is_none() };
        if moves || self.last.is_none() {
            self.last = Some(*lens);
        }
        [shift[0] * 2. / small[0], -shift[1] * 2. / small[1]]
    }

    /// Makes the large picture.
    pub fn draw(&self, gpu: &Gpu, encoder: &mut CommandEncoder, all: &BindGroup, small: &Small, to: &TextureView) {
        let last = match &small.scaled {
            Some((_, group)) => (to, &self.finish, group),
            None => (to, &self.join, &small.join_groups[self.side()]),
        };
        for (i, (to, pipeline, group)) in [(&small.way, &self.way, &small.way_group), last].into_iter().enumerate() {
            if let Some((scaler, _)) = small.scaled.as_ref().filter(|_| i == 1) {
                scaler.run(&gpu.device, &gpu.queue, encoder, self.shot);
            }
            let mut pass = gpu.draw(encoder, "upscale", to, None, None);
            pass.set_bind_group(0, all, &[]);
            pass.set_bind_group(1, group, &[]);
            pass.set_pipeline(pipeline);
            pass.draw(0..3, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn some_is_learned_from_every_picture() {
        for scale in [1.1, 1.5, 2.] {
            assert!((0.01..0.09).contains(&much(scale)), "{} at {scale}", much(scale));
        }
    }

    #[test]
    fn shifts_are_spread_evenly() {
        let all: Vec<[f32; 2]> = (1..33).map(|i| [halton(i, 2), halton(i, 3)]).collect();
        for k in 0..2 {
            let mean = all.iter().map(|p| p[k]).sum::<f32>() / 32.;
            assert!((mean - 0.5).abs() < 0.03, "{mean}");
            // each quarter gets about as many
            for q in 0..4 {
                let n = all.iter().filter(|p| (p[k] * 4.) as usize == q).count();
                assert!((7..=9).contains(&n), "{n} in quarter {q}");
            }
        }
    }
}

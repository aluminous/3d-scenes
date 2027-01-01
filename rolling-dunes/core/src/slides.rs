//! Sand that slides down a slip face. The wind lets it fall behind the edge of a dune, where it heaps up until it lies too
//! steep: then a layer of it, some centimeters thick, breaks loose and runs down in a tongue, takes sand along, piles up
//! at the front and along its sides, and comes to rest farther down.
//!
//! The graphics card works that out (`slides.wgsl`) for a stretch of slip face in small squares: how high the sand at rest
//! is, and how thick what runs over it. `ground.wgsl` gets the shape of it all, and how fast it moves.

use crate::gpu::*;
use crate::land::Land;
use crate::pack;
use crate::plume::Chance;
use wgpu::*;

/// How many squares along the edge and down the slope, and how long their sides are, in meters.
const SIZE: [u32; 2] = [640, 448];
const CELL: f32 = 1. / 16.;
/// The slope of the dune itself is known for every fourth of them.
const ROUGHLY: u32 = 4;
/// The stretch begins so far above the edge.
const ABOVE: f32 = 2.5;
/// Seconds in a step.
const STEP: f32 = 1. / 60.;
/// New sand from the wind makes the slope smooth again in so many seconds. In a single step that would be too little for
/// numbers of 16 bits, so it happens in one of so many.
const FADES: f32 = 80.;
const SELDOM: u32 = 120;
/// So many heaps can grow at the same time, and each for so many seconds.
pub const HEAPS: usize = 8;
const GROWS: f32 = 2.;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    size: [f32; 4],
    /// Which way the lamp stands, and what is left of old slides after this step.
    lamp: [f32; 4],
    heaps: [[f32; 4]; HEAPS],
}

pub struct Slides {
    /// The corner of the stretch on the land, which way it goes along the edge, and which way down.
    corner: [f32; 2],
    side: [f32; 2],
    down: [f32; 2],
    /// Where the edge is, in meters from the corner, for every so many squares along it.
    edge: Vec<f32>,
    chance: Chance,
    /// What falls down behind the edge: where, how wide, how much a second; and for how many seconds more.
    heaps: Vec<([f32; 4], f32)>,
    /// Seconds until the next one, and those that no step has taken yet.
    calm: f32,
    owed: f32,
    steps: u32,
    /// Seconds, going round.
    clock: f32,
    params: Buffer,
    push: (RenderPipeline, TextureView),
    flow: (RenderPipeline, BindGroup),
    drawn: (RenderPipeline, TextureView),
    /// The sand, twice, and what reads it.
    whole: [Texture; 2],
    sand: [TextureView; 2],
    groups: [BindGroup; 2],
    now: usize,
}

/// Low waves of the slope, which lead what slides now to one side and now to the other. In meters.
fn waves(a: f32, b: f32) -> f32 {
    (0..5)
        .map(|k| {
            let k = k as f32;
            let wide = 2.3 + 1.1 * k;
            0.0042 * (a * std::f32::consts::TAU / wide + 1.9 * (b * 0.21 + k * 2.4).sin() + k * k).sin()
        })
        .sum()
}

impl Slides {
    /// `edge`: a point of the edge above the slip face; `down`: which way that sinks, in degrees.
    pub fn new(
        gpu: &Gpu,
        land: &Land,
        edge: [f32; 2],
        down: f32,
        noise: &TextureView,
        samplers: &[Sampler; 3],
    ) -> Self {
        use Kind::{Sampler, Texture, Uniform};
        let (s, c) = down.to_radians().sin_cos();
        let (side, down) = ([s, -c], [c, s]);
        let wide = SIZE[0] as f32 * CELL;
        let corner = [0, 1].map(|k| edge[k] - side[k] * wide / 2. - down[k] * ABOVE);

        // the slope of the dune, and what of it are the waves
        let [w, l] = SIZE.map(|n| (n / ROUGHLY) as usize);
        let cell = CELL * ROUGHLY as f32;
        let at = |i: usize, j: usize| [(i as f32 - 0.5) * cell, (j as f32 - 0.5) * cell];
        let points = || (0..(w + 2) * (l + 2)).map(|i| at(i % (w + 2), i / (w + 2)));
        let whole: Vec<f32> = points()
            .map(|[a, b]| {
                land.height(corner[0] + side[0] * a + down[0] * b, corner[1] + side[1] * a + down[1] * b) + waves(a, b)
            })
            .collect();
        let waves: Vec<f32> = points().map(|[a, b]| waves(a, b)).collect();
        let sinks = |h: &[f32], i: usize| {
            let k = (i / w + 1) * (w + 2) + i % w + 1;
            [(h[k - 1] - h[k + 1]) / (2. * cell), (h[k - w - 2] - h[k + w + 2]) / (2. * cell)]
        };
        let slopes: Vec<[f32; 2]> = (0..w * l).map(|i| sinks(&whole, i)).collect();
        let all: Vec<f32> = (0..w * l).flat_map(|i| [slopes[i], sinks(&waves, i)].concat()).collect();
        let edge = (0..w)
            .map(|i| (0..l).find(|j| slopes[j * w + i][1] > 0.5).map_or(ABOVE, |j| (j as f32 + 0.5) * cell))
            .collect();
        let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
        let base = gpu.texture("slope", [w as u32, l as u32, 1], LIGHT, usage, 1, 1);
        gpu.fill(&base, 0, &[&halves(&all)]);
        let base = base.create_view(&Default::default());

        let params = gpu.buffer("slides", BufferUsages::UNIFORM, std::mem::size_of::<Params>());
        let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT;
        let make = |format| gpu.texture("slides", [SIZE[0], SIZE[1], 1], format, usage, 1, 1);
        let [push, drawn] = [(); 2].map(|_| make(LIGHT).create_view(&Default::default()));
        let usage = usage | TextureUsages::COPY_DST | TextureUsages::COPY_SRC;
        let sand = [(); 2].map(|_| gpu.texture("sand", [SIZE[0], SIZE[1], 1], LIGHT, usage, 1, 1));
        // some of it has slid before
        let old = pack::unpack_rows(&mut &include_bytes!("../data/slides.bin")[..], SIZE[1] as usize).numbers();
        assert_eq!(old.len(), (SIZE[0] * SIZE[1]) as usize, "slides of another size");
        let old: Vec<f32> = old.iter().flat_map(|h| [*h, 0., 0., (h.abs() * 50.).min(0.7)]).collect();
        gpu.fill(&sand[0], 0, &[&halves(&old)]);
        let module = gpu.module("slides", include_str!("shaders/slides.wgsl"));
        let fragment = ShaderStages::FRAGMENT;
        let one = gpu.layout("sand", fragment, &[Uniform, Sampler, Sampler, Texture, Texture, Texture]);
        let two = gpu.layout("push", fragment, &[Texture]);
        let look = |fragment, target, layouts: &[&BindGroupLayout]| {
            gpu.pipeline(&Look {
                label: "slides",
                module: &module,
                vertex: "vs",
                fragment,
                layouts,
                buffers: &[],
                strip: false,
                inside: false,
                target,
                blend: None,
                depth: None,
                samples: 1,
            })
        };
        let views = [&sand[0], &sand[1]].map(|t| t.create_view(&Default::default()));
        let groups = [&views[0], &views[1]].map(|sand| {
            let resources = [
                params.as_entire_binding(),
                BindingResource::Sampler(&samplers[0]),
                BindingResource::Sampler(&samplers[1]),
                seen(noise),
                seen(&base),
                seen(sand),
            ];
            gpu.bind("sand", &one, &resources)
        });
        Self {
            corner,
            side,
            down,
            edge,
            chance: Chance(5),
            heaps: vec![],
            calm: 0.,
            // one step before the first picture
            owed: STEP,
            steps: 0,
            clock: 0.,
            flow: (look("fs_flow", LIGHT, &[&one, &two]), gpu.bind("push", &two, &[seen(&push)])),
            push: (look("fs_push", LIGHT, &[&one]), push),
            drawn: (look("fs_look", LIGHT, &[&one, &two]), drawn),
            sand: views,
            whole: sand,
            groups,
            params,
            now: 0,
        }
    }

    /// The shape of the sand and how it moves, for who draws the ground.
    pub fn look(&self) -> &TextureView {
        &self.drawn.1
    }

    /// How high the sand at rest is and how thick what runs, and more (`slides.wgsl`). For tests.
    pub fn sand(&self) -> &Texture {
        &self.whole[self.now]
    }

    /// Where that lies: the corner as seen from `middle` and which way is down; 1 / how long and wide it is.
    pub fn place(&self, middle: [f32; 2]) -> [[f32; 4]; 2] {
        let [w, l] = SIZE.map(|n| 1. / (n as f32 * CELL));
        [[self.corner[0] - middle[0], self.corner[1] - middle[1], self.down[0], self.down[1]], [w, l, self.clock, 0.]]
    }

    /// Lets the sand slide for `dt` seconds. `every`: seconds from one heap that falls to the next. Most of them fall where
    /// a point of the land is `seen`.
    pub fn step(&mut self, gpu: &Gpu, dt: f32, wind: f32, every: f32, seen: impl Fn([f32; 2]) -> bool) {
        // after a pause it need not catch up
        self.owed = (self.owed + dt).min(4.5 * STEP);
        self.clock = (self.clock + dt) % 76.8;
        while self.owed >= STEP {
            self.owed -= STEP;
            self.one(gpu, wind, every, &seen);
        }
    }

    fn one(&mut self, gpu: &Gpu, wind: f32, every: f32, seen: &impl Fn([f32; 2]) -> bool) {
        self.heaps.iter_mut().for_each(|h| h.1 -= STEP);
        self.heaps.retain(|h| h.1 > 0.);
        // more falls when the wind is strong
        self.calm -= STEP * (0.3 + 1.4 * wind);
        if self.calm <= 0. && self.heaps.len() < HEAPS {
            let mut next = |from: f32, to: f32| from + (to - from) * self.chance.next();
            self.calm = every * next(0.5, 1.5);
            let (below, wide, much) = (next(0.3, 1.8), next(0.6, 2.3), next(0.09, 0.2));
            let mut at = [0.; 2];
            for _ in 0..8 {
                let a = next(0.04, 0.96);
                at = [a * SIZE[0] as f32 * CELL, self.edge[(a * self.edge.len() as f32) as usize] + below];
                if seen([0, 1].map(|k| self.corner[k] + self.side[k] * at[0] + self.down[k] * at[1])) {
                    break;
                }
            }
            self.heaps.push(([at[0], at[1], wide, much / GROWS], GROWS));
        }
        self.steps += 1;
        let left = if self.steps.is_multiple_of(SELDOM) { (-STEP * SELDOM as f32 / FADES).exp() } else { 1. };
        self.tell(gpu, [0., 0., 0., left]);
        let old = self.now;
        self.now = 1 - old;
        let mut encoder = gpu.encoder("slides");
        {
            let mut pass = gpu.draw(&mut encoder, "slides", &self.push.1, None, None);
            pass.set_bind_group(0, &self.groups[old], &[]);
            pass.set_pipeline(&self.push.0);
            pass.draw(0..3, 0..1);
        }
        {
            let mut pass = gpu.draw(&mut encoder, "slides", &self.sand[self.now], None, None);
            pass.set_bind_group(0, &self.groups[old], &[]);
            pass.set_bind_group(1, &self.flow.1, &[]);
            pass.set_pipeline(&self.flow.0);
            pass.draw(0..3, 0..1);
        }
        gpu.submit(encoder);
    }

    fn tell(&self, gpu: &Gpu, lamp: [f32; 4]) {
        let mut heaps = [[0.; 4]; HEAPS];
        for (to, h) in heaps.iter_mut().zip(&self.heaps) {
            *to = h.0;
        }
        let params = Params { size: [SIZE[0] as f32, SIZE[1] as f32, CELL, STEP], lamp, heaps };
        gpu.queue.write_buffer(&self.params, 0, bytemuck::bytes_of(&params));
    }

    /// Works out how it looks under the lamp that stands there.
    pub fn draw(&self, gpu: &Gpu, encoder: &mut CommandEncoder, lamp: [f32; 3]) {
        let flat = lamp[0].hypot(lamp[1]).max(1e-4);
        let on = |way: [f32; 2]| (lamp[0] * way[0] + lamp[1] * way[1]) / flat;
        self.tell(gpu, [on(self.side), on(self.down), lamp[2] / flat, 1.]);
        let mut pass = gpu.draw(encoder, "slides", &self.drawn.1, None, None);
        pass.set_bind_group(0, &self.groups[self.now], &[]);
        pass.set_bind_group(1, &self.flow.1, &[]);
        pass.set_pipeline(&self.drawn.0);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use crate::numbers::{layout, ours};

    /// Two fields that change places in only one of the two would give a wrong picture and no error.
    #[test]
    fn what_slides_need_is_the_same_for_the_shader() {
        let ours = ours! { super::Params: size, lamp, heaps };
        assert_eq!(layout(include_str!("shaders/slides.wgsl"), "Slides"), ours);
    }
}

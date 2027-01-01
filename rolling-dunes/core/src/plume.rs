//! The air behind a crest, where the wind lets go of the ground, and the sand and dust that it carries off.
//!
//! Between the wind above the edge and the still air behind it lies a thin sheet in which the air turns. Such a sheet
//! rolls up into eddies, they catch and swallow each other, and so grow with their way. Here the sheet is a row of small
//! eddies, each carried along by all the others, in some upright slices along the wind that know nothing of each other.
//! The graphics card works out how fast the air is everywhere in them, and lets it carry what the wind has blown over the
//! edge (`plume.wgsl`). `smoke.wgsl` puts the slices up side by side along the crests of the land.
//!
//! Time here is that of the wind: it always blows with `WIND`, and in a light wind all goes more slowly.

use crate::gpu::*;
use wgpu::*;

/// How fast the wind blows over the edge on the whole, in meters a second.
pub const WIND: f32 = 9.;
/// So many slices, and so many eddies in each, at most.
pub const SLICES: u32 = 8;
const MOST: usize = 96;
/// Parts of a slice, along the wind and up.
pub const SIZE: [u32; 2] = [192, 64];
/// Behind this the sheet is no longer drawn from the edge: there the wind reaches the ground again.
const LANDS: f32 = 75.;
/// How wide an eddy is that has just left the edge, and by how much more for each meter of its way.
const WIDE: [f32; 2] = [0.12, 0.05];
/// Eddies nearer than this to each other are one, and that distance grows in the same way.
const APART: [f32; 2] = [0.1, 0.085];

/// Numbers that look as if left to chance, and are the same each time.
pub struct Chance(pub u32);

impl Chance {
    /// From 0 to 1.
    pub fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(0x9e37_79b9).wrapping_add(0x7f4a_7c15);
        let mut n = self.0;
        n = (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d);
        n = (n ^ (n >> 12)).wrapping_mul(0x297a_2d39);
        ((n ^ (n >> 15)) >> 8) as f32 / 16_777_216.
    }

    /// Mostly close to 0, seldom beyond 2 to either side.
    fn normal(&mut self) -> f32 {
        ((0..6).map(|_| self.next()).sum::<f32>() - 3.) * 1.414
    }
}

struct Slice {
    chance: Chance,
    /// How the wind in this slice is off its mean: what changes in a second or two, and in some ten.
    off: [f32; 2],
    wind: f32,
    /// Where each eddy is, from the edge along the wind and up, and how strongly it turns. The youngest is last.
    eddies: Vec<[f32; 3]>,
}

impl Slice {
    fn new(own: u32) -> Self {
        Self { chance: Chance(own.wrapping_mul(7919) + 17), off: [0.; 2], wind: WIND, eddies: vec![] }
    }

    /// How fast the air is at each eddy.
    fn speeds(&self, at: &[[f32; 3]], to: &mut Vec<[f32; 2]>) {
        const TURN: f32 = std::f32::consts::TAU;
        let u = self.wind;
        to.clear();
        to.extend(at.iter().map(|p| {
            let [x, y, _] = *p;
            // the wind above and the sheet that lies on the ground before the edge, and behind where the wind lands
            let angle = y.atan2(x) - y.atan2(x - LANDS);
            let away = 0.5 * ((x * x + y * y + 0.04) / ((x - LANDS).powi(2) + y * y + 0.5)).ln();
            let half = if y >= 0. { u / 2. } else { -u / 2. };
            let (mut sx, mut sy) = (u / 2. + half + u / TURN * angle, u / TURN * away);
            let wide = WIDE[0] + WIDE[1] * x.max(0.);
            for q in at {
                let (dx, dy) = (x - q[0], y - q[1]);
                let much = q[2] / (TURN * (dx * dx + dy * dy + wide * wide));
                sx += much * dy;
                sy -= much * dx;
            }
            [sx, sy]
        }));
    }

    fn step(&mut self, dt: f32, speeds: &mut Vec<[f32; 2]>, middle: &mut Vec<[f32; 3]>) {
        for (off, time) in self.off.iter_mut().zip([2., 11.]) {
            let left = (-dt / time).exp();
            *off = *off * left + self.chance.normal() * (1. - left * left).sqrt();
        }
        self.wind = WIND * (1. + 0.15 * self.off[0] + 0.18 * self.off[1]).clamp(0.4, 1.8);
        // what the edge sheds: half the square of the wind each second
        let much = 0.5 * self.wind * self.wind * dt * (1. + 0.35 * self.chance.normal());
        self.eddies.push([self.wind * dt * 0.25, 0.05 * self.chance.normal(), much]);
        self.speeds(&self.eddies, speeds);
        middle.clear();
        middle.extend(
            self.eddies.iter().zip(&*speeds).map(|(p, s)| [p[0] + s[0] * dt / 2., p[1] + s[1] * dt / 2., p[2]]),
        );
        self.speeds(middle, speeds);
        for (p, s) in self.eddies.iter_mut().zip(&*speeds) {
            p[0] += s[0] * dt;
            p[1] += s[1] * dt;
        }
        self.eddies.retain(|p| p[0] < LANDS && p[2] > 0.);
        // neighbors that are close become one
        let mut kept: usize = 0;
        for i in 1..self.eddies.len() {
            let (a, b) = (self.eddies[kept], self.eddies[i]);
            if (a[0] - b[0]).hypot(a[1] - b[1]) < APART[0] + APART[1] * a[0].max(0.) {
                let all = a[2] + b[2];
                self.eddies[kept] = [(a[0] * a[2] + b[0] * b[2]) / all, (a[1] * a[2] + b[1] * b[2]) / all, all];
            } else {
                kept += 1;
                self.eddies[kept] = b;
            }
        }
        self.eddies.truncate(kept + 1);
        let more = self.eddies.len().saturating_sub(MOST);
        self.eddies.drain(..more);
    }
}

pub struct Plume {
    slices: Vec<Slice>,
    /// The same for the graphics card: a row for each slice, first how many there are and the wind.
    eddies: Texture,
    params: Buffer,
    /// How fast the air is, what it carries, twice, and that in rough.
    air: (RenderPipeline, TextureView, BindGroup),
    carry: (RenderPipeline, [TextureView; 2], [BindGroup; 2]),
    rough: (RenderPipeline, TextureView, [BindGroup; 2]),
    /// For who draws it.
    groups: [BindGroup; 2],
    /// Which of the two is the last one.
    now: usize,
    began: bool,
}

impl Plume {
    /// `seen_by`: two pictures, for the pass that draws the smoke. `samplers`: the scene's.
    pub fn new(gpu: &Gpu, seen_by: &BindGroupLayout, samplers: &[Sampler; 3]) -> Self {
        use Kind::{Exact, Sampler, Texture, Uniform};
        let all = SLICES;
        let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
        let eddies = gpu.texture("eddies", [MOST as u32 + 1, all, 1], TextureFormat::Rgba32Float, usage, 1, 1);
        let params = gpu.buffer("plume", BufferUsages::UNIFORM, 16);
        let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT;
        let make = |by: u32, format| {
            let size = [SIZE[0] / by, SIZE[1] / by * all, 1];
            gpu.texture("plume", size, format, usage, 1, 1).create_view(&Default::default())
        };
        let air = make(2, TextureFormat::Rg16Float);
        let dust = [(); 2].map(|_| make(1, LIGHT));
        let rough = make(4, LIGHT);
        let module =
            gpu.module("plume", concat!(include_str!("shaders/slice.wgsl"), include_str!("shaders/plume.wgsl")));
        let fragment = ShaderStages::FRAGMENT;
        let one = gpu.layout("air", fragment, &[Uniform, Exact]);
        let two = gpu.layout("carry", fragment, &[Uniform, Sampler, Texture, Texture]);
        let look = |layout, fragment, target| {
            gpu.pipeline(&Look {
                label: "plume",
                module: &module,
                vertex: "vs",
                fragment,
                layouts: &[layout],
                buffers: &[],
                strip: false,
                inside: false,
                target,
                blend: None,
                depth: None,
                samples: 1,
            })
        };
        let from = |a: &TextureView, b: &TextureView| {
            let resources = [params.as_entire_binding(), BindingResource::Sampler(&samplers[0]), seen(a), seen(b)];
            gpu.bind("carry", &two, &resources)
        };
        Self {
            slices: (0..all).map(Slice::new).collect(),
            air: (
                look(&one, "fs_air", TextureFormat::Rg16Float),
                air.clone(),
                gpu.bind("air", &one, &[params.as_entire_binding(), seen(&layers(&eddies))]),
            ),
            rough: (look(&two, "fs_rough", LIGHT), rough.clone(), [0, 1].map(|i| from(&air, &dust[i]))),
            groups: [0, 1].map(|i| gpu.bind("smoke", seen_by, &[seen(&dust[i]), seen(&rough)])),
            carry: (look(&two, "fs_carry", LIGHT), dust.clone(), [1, 0].map(|i: usize| from(&air, &dust[i]))),
            eddies,
            params,
            now: 0,
            began: false,
        }
    }

    pub fn group(&self) -> &BindGroup {
        &self.groups[self.now]
    }

    /// Lets the wind blow for `dt` seconds of its own time.
    pub fn step(&mut self, gpu: &Gpu, dt: f32) {
        if !self.began {
            // as if it had blown for a while
            self.began = true;
            for (times, dt) in [(40, 0.2), (14, 0.08), (8, 0.04)] {
                (0..times).for_each(|_| self.one(gpu, dt));
            }
        }
        // no longer steps than that, but after a pause it need not catch up
        let steps = (dt / 0.05).ceil().clamp(0., 3.);
        for _ in 0..steps as usize {
            self.one(gpu, (dt / steps).min(0.05));
        }
    }

    fn one(&mut self, gpu: &Gpu, dt: f32) {
        let (mut speeds, mut middle) = (vec![], vec![]);
        let row = MOST + 1;
        let mut all = vec![[0_f32; 4]; row * SLICES as usize];
        for (slice, to) in self.slices.iter_mut().zip(all.chunks_mut(row)) {
            slice.step(dt, &mut speeds, &mut middle);
            to[0] = [slice.eddies.len() as f32, slice.wind, 0., 0.];
            for (to, e) in to[1..].iter_mut().zip(&slice.eddies) {
                let wide = WIDE[0] + WIDE[1] * e[0].max(0.);
                *to = [e[0], e[1], e[2], wide * wide];
            }
        }
        gpu.fill(&self.eddies, 0, &[bytemuck::cast_slice(&all)]);
        gpu.queue.write_buffer(&self.params, 0, bytemuck::cast_slice(&[dt, LANDS, SLICES as f32, 0.]));
        let old = self.now;
        self.now = 1 - old;
        let mut encoder = gpu.encoder("plume");
        for (to, pipeline, group) in [
            (&self.air.1, &self.air.0, &self.air.2),
            (&self.carry.1[self.now], &self.carry.0, &self.carry.2[self.now]),
            (&self.rough.1, &self.rough.0, &self.rough.2[self.now]),
        ] {
            let mut pass = gpu.draw(&mut encoder, "plume", to, None, None);
            pass.set_bind_group(0, group, &[]);
            pass.set_pipeline(pipeline);
            pass.draw(0..3, 0..1);
        }
        gpu.submit(encoder);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs one slice for so many seconds.
    fn after(seconds: f32, own: u32) -> Slice {
        let (mut slice, mut a, mut b) = (Slice::new(own), vec![], vec![]);
        for _ in 0..(seconds * 30.) as usize {
            slice.step(1. / 30., &mut a, &mut b);
        }
        slice
    }

    #[test]
    fn eddies_grow_and_none_flies_off() {
        for own in 0..4 {
            let slice = after(25., own);
            let n = slice.eddies.len();
            assert!((25..MOST).contains(&n), "{n} eddies");
            for [x, y, much] in &slice.eddies {
                assert!(*x > -1. && *x < LANDS && y.abs() < 2. + 0.9 * x.max(0.) && *much > 0., "{x} {y} {much}");
            }
            // far from the edge each holds more
            let mean = |from: f32, to: f32| {
                let all: Vec<f32> = slice.eddies.iter().filter(|e| (from..to).contains(&e[0])).map(|e| e[2]).collect();
                all.iter().sum::<f32>() / all.len() as f32
            };
            assert!(mean(20., 60.) > 4. * mean(0., 4.), "{} {}", mean(20., 60.), mean(0., 4.));
        }
    }

    #[test]
    fn slices_differ() {
        let [a, b] = [0, 1].map(|own| after(5., own));
        assert!((a.wind - b.wind).abs() > 0.01 || a.eddies.len() != b.eddies.len());
    }
}

//! Works out the light of the maze on the graphics card (`bake.wgsl`, `smooth.wgsl`): the pipelines, and what one piece of work needs.

use crate::finish::{shine, Shine, GLOWS};
use crate::gpu::*;
use crate::lists::{tables, BYTES, PROBE_BYTES};
use crate::math::*;
use crate::mesh::Glowing;
use crate::shaders;
use crate::site::Lamp;
use wgpu::*;

/// How carefully light is worked out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Care {
    /// Pixels along the side of a chunk's picture of light, at most 256, and how many tiles apart they are at best.
    pub side: u32,
    pub spacing: f64,
    /// Rays for each of them, and for each place in the air, in each of the [`ROUNDS`].
    pub rays: u32,
    pub spread: u32,
}
/// So many times light is handed on from place to place.
pub const ROUNDS: u32 = 12;
/// How much slower light is in water than in air. That is what bends it.
pub const DENSE: f64 = 1.333;

/// The sun as it stands over one level of the maze.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sun {
    /// Where it is.
    pub to: V3,
    pub light: [f64; 3],
}
impl Sun {
    /// Where it seems to be from under water.
    pub fn under(&self) -> V3 {
        let [x, _, z] = self.to.map(|v| v / DENSE);
        [x, (1. - x * x - z * z).sqrt(), z]
    }
}

/// `Job` in `bake.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Job {
    pub corner: [f32; 4],
    pub known: [f32; 4],
    pub sun: [f32; 4],
    pub sun_under: [f32; 4],
    pub sunlight: [f32; 4],
    pub counts: [u32; 4],
    pub lights: [u32; 4],
    pub turn: [[f32; 4]; 3],
}
impl Job {
    pub fn set_sun(&mut self, sun: Option<Sun>) {
        let Some(sun) = sun else { return };
        let four = |[x, y, z]: V3, w: f64| [x, y, z, w].map(|v| v as f32);
        self.sun = four(sun.to, 0.);
        self.sun_under = four(sun.under(), 0.);
        self.sunlight = four(sun.light, 1.);
    }
}

/// `Light` in `bake.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Light {
    at: [f32; 4],
    u: [f32; 4],
    v: [f32; 4],
    up: [f32; 4],
    glow: [f32; 4],
}
/// At most so many flat lights and lamps shine on a chunk.
pub const FLAT: usize = 64;
pub const LAMPS: usize = 20;

impl Light {
    /// `base`: where the graphics card begins to count.
    pub fn flat(l: &Glowing, base: [f64; 2]) -> Self {
        let four = |[x, y, z]: V3, w: f64| [x, y, z, w].map(|v| v as f32);
        let at = [l.at[0] - base[0], l.at[1], l.at[2] - base[1]];
        Self { at: four(at, 0.), u: four(l.u, 0.), v: four(l.v, 0.), up: four(l.up, 0.), glow: GLOWS[l.glow as usize] }
    }
    pub fn lamp(l: &Lamp, base: [f64; 2]) -> Self {
        let u = norm(if l.up[1].abs() > 0.9 { [1., 0., 0.] } else { cross(l.up, [0., 1., 0.]) });
        let v = cross(l.up, u);
        let side = l.radius * 0.8;
        let as_flat = Glowing { at: l.at, u: mul(u, side), v: mul(v, side), up: l.up, glow: l.glow };
        let mut light = Self::flat(&as_flat, base);
        light.at[3] = l.radius as f32;
        light
    }
}
/// About how much of a light arrives at a box, to sort out the ones that matter.
pub fn arrives(at: V3, power: f64, lo: V3, hi: V3) -> f64 {
    let far: f64 = (0..3).map(|i| (lo[i] - at[i]).max(at[i] - hi[i]).max(0.).powi(2)).sum();
    power / (far + 16.)
}
pub fn power(glow: u8, area: f64) -> f64 {
    f64::from(GLOWS[glow as usize][1]) * area
}
/// Whether rays that spread find it by themselves.
pub fn is_lamp(glow: u8) -> bool {
    shine(glow) == Shine::Lamp
}

/// The kinds of work.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Work {
    Spread,
    Gather,
    Glint,
    /// Both rounds of it.
    Smooth,
}

/// So many jobs fit into one frame.
pub const JOBS: u64 = 96;

pub struct Baker {
    pub care: Care,
    spread: ComputePipeline,
    gather: ComputePipeline,
    glint: ComputePipeline,
    smooth: [ComputePipeline; 2],
    rays: BindGroupLayout,
    grain: BindGroupLayout,
    canvases: BindGroupLayout,
    raw: [TextureView; 5],
    jobs: Buffer,
    pub tables: Buffer,
}

/// What a chunk is bound to while its light is worked out.
pub struct Bound {
    spread: BindGroup,
    measure: BindGroup,
    smooth: [BindGroup; 2],
}

/// What all chunks of a window share: what rays meet, the light in the air, and the pictures of light, one for each chunk that is
/// drawn.
pub struct Pictures {
    pub world: Buffer,
    pub probes: Buffer,
    /// The light, and in alpha the share of it that came by way of the water from one of two lamps or windows.
    pub light: Texture,
    /// Two layers for each chunk, one for either of the two: where its light has passed the water and how strong a lens the waves
    /// are. Then in the first how blurred both are, and in the second its share of the two.
    pub path: Texture,
    canvases: BindGroup,
}

const JOB: u64 = size_of::<Job>() as u64;

impl Baker {
    pub fn new(gpu: &Gpu, care: Care) -> Self {
        let bake = gpu.module("bake", shaders::bake());
        let smooth = gpu.module("smooth", shaders::smooth());
        let all = ShaderStages::COMPUTE;
        let rays = gpu.layout(
            "rays",
            all,
            &[Kind::List, Kind::Output, Kind::List, Kind::Slot(JOB), Kind::Uniform, Kind::Uniform],
        );
        let canvases = gpu.layout("canvases", all, &[Kind::Canvas(LIGHT); 4]);
        let (pixels, layers) = (Kind::Pixels, Kind::CanvasLayers(LIGHT));
        let grain = gpu.layout(
            "grain",
            all,
            &[Kind::List, Kind::Slot(JOB), pixels, pixels, Kind::Canvas(LIGHT), layers, pixels, pixels, layers],
        );
        let usage = TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING;
        let raw = ["raw", "shimmer", "once", "way a", "way b"].map(|name| {
            gpu.texture(&plain(name, [care.side, care.side, 1], LIGHT, usage)).create_view(&Default::default())
        });
        Self {
            care,
            spread: gpu.compute(&bake, "spread", &[&rays]),
            gather: gpu.compute(&bake, "gather", &[&rays, &canvases]),
            glint: gpu.compute(&bake, "glint", &[&rays, &canvases]),
            smooth: ["smooth_out", "finish"].map(|name| gpu.compute(&smooth, name, &[&grain])),
            rays,
            grain,
            canvases,
            raw,
            jobs: gpu.buffer("jobs", BufferUsages::UNIFORM, JOBS * SLOT),
            tables: gpu.filled("tables", BufferUsages::UNIFORM, &tables()),
        }
    }

    /// `layers`: how many chunks can be drawn at a time.
    pub fn pictures(&self, gpu: &Gpu, layers: u32) -> Pictures {
        let usage = TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING;
        let make = |name, layers| gpu.texture(&plain(name, [self.care.side, self.care.side, layers], LIGHT, usage));
        let (light, path) = (make("light", layers), make("path", layers * 2));
        let [raw, shimmer, _, a, b] = &self.raw;
        let canvases = gpu.bind("canvases", &self.canvases, &[raw, shimmer, a, b].map(view));
        Pictures {
            world: gpu.buffer("world", BufferUsages::STORAGE, BYTES),
            probes: gpu.buffer("probes", BufferUsages::STORAGE, PROBE_BYTES * 64),
            light,
            path,
            canvases,
        }
    }

    /// `open`: the places in the air, `samples`: those on the surfaces.
    pub fn bound(&self, gpu: &Gpu, to: &Pictures, open: &Buffer, samples: &Buffer, lights: &Buffer) -> Bound {
        let job = || part(&self.jobs, 0, JOB);
        let rays = |of: &Buffer| {
            let all = [
                to.world.as_entire_binding(),
                to.probes.as_entire_binding(),
                of.as_entire_binding(),
                job(),
                lights.as_entire_binding(),
                self.tables.as_entire_binding(),
            ];
            gpu.bind("rays", &self.rays, &all)
        };
        let (light, path) = (stack_of(&to.light), stack_of(&to.path));
        let [raw, shimmer, once, a, b] = &self.raw;
        let grain = |from: &TextureView, to: &TextureView| {
            let all = [from, shimmer, to, &light, a, b, &path].map(view);
            gpu.bind("grain", &self.grain, &[[samples.as_entire_binding(), job()].as_slice(), &all].concat())
        };
        Bound { spread: rays(open), measure: rays(samples), smooth: [grain(raw, once), grain(once, raw)] }
    }

    /// Does some work. `i` is the number of a place for `job`, to be used once before the next submission.
    #[allow(clippy::too_many_arguments)]
    pub fn work(
        &self,
        gpu: &Gpu,
        encoder: &mut CommandEncoder,
        to: &Pictures,
        bound: &Bound,
        what: Work,
        i: u64,
        job: Job,
    ) {
        let offset = i * SLOT;
        gpu.write(&self.jobs, offset, &[job]);
        let groups = (job.counts[1] - job.counts[0]).div_ceil(64);
        let (label, steps): (_, &[(&ComputePipeline, &BindGroup)]) = match what {
            Work::Spread => ("spread", &[(&self.spread, &bound.spread)]),
            Work::Gather => ("gather", &[(&self.gather, &bound.measure)]),
            Work::Glint => ("glint", &[(&self.glint, &bound.measure)]),
            Work::Smooth => ("smooth", &[(&self.smooth[0], &bound.smooth[0]), (&self.smooth[1], &bound.smooth[1])]),
        };
        for (pipeline, group) in steps {
            let mut pass = gpu.work(encoder, label);
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, *group, &[offset as u32]);
            if matches!(what, Work::Gather | Work::Glint) {
                pass.set_bind_group(1, &to.canvases, &[]);
            }
            pass.dispatch_workgroups(groups, 1, 1);
        }
    }
}

/// All layers of a texture.
pub fn stack_of(texture: &Texture) -> TextureView {
    texture.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..Default::default() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shaders::tests::same;

    #[test]
    fn shaders_know_the_same_fields() {
        same!(Job, "Job" in shaders::bake(), corner known sun sun_under sunlight counts lights turn);
        same!(Light, "Light" in shaders::bake(), at u v up glow);
    }
}

//! What a gust tears off and a touch whirls up: petals, seeds, blades of grass, leaves. `drift.wgsl` lets them fly. As long as all
//! of them lie still, nothing is worked out and nothing drawn.

use crate::camera::four;
use crate::gpu::*;
use crate::math::*;
use crate::programs::Layouts;
use crate::shaders;
use wgpu::*;

pub const COUNT: u32 = 4096;
/// Bytes for one of them (`petal.wgsl`).
const PETAL: u64 = 32;
/// Seconds until the last one has come down after a gust, and after a touch.
const GUST: f64 = 18.;
const TOUCH: f64 = 15.;
/// How many a finger whirls up on every metre, if it is faster than this, in metres a second, and at most in a second.
const STRUCK: f64 = 30.;
const QUICK: f64 = 0.6;
const MOST: f64 = 150.;

/// The same as `Drift` in `drift.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Drift {
    crown: [f32; 4],
    wide: [f32; 3],
    dt: f32,
    touch: [f32; 4],
    middle: [f32; 2],
    struck: f32,
    chance: i32,
}

pub struct Petals {
    program: ComputePipeline,
    drift: Buffer,
    petals: Buffer,
    bound: BindGroup,
    seen: BindGroup,
    /// Seconds until all of them lie still.
    awake: f64,
    /// Some may have been in the air when that time was over.
    stale: bool,
    steps: i32,
    /// Where the finger was, where it is, and how many it whirls up on this way.
    from: Option<[f64; 2]>,
    to: Option<[f64; 2]>,
    struck: f64,
}

impl Petals {
    pub fn new(gpu: &Gpu, layouts: &Layouts) -> Self {
        let layout = gpu.layout("drift", ShaderStages::COMPUTE, &[(0, Kind::Uniform), (1, Kind::Output)]);
        let drift = gpu.buffer("drift", BufferUsages::UNIFORM, size_of::<Drift>() as u64);
        let petals = gpu.buffer("petals", BufferUsages::STORAGE, u64::from(COUNT) * PETAL);
        let resources = [(0, drift.as_entire_binding()), (1, petals.as_entire_binding())];
        Self {
            program: gpu.compute("drift", shaders::DRIFT, &[&layouts.frame, &layout], &[]),
            bound: gpu.bind("drift", &layout, &resources),
            seen: gpu.bind("petals", &layouts.petals, &[(0, petals.as_entire_binding())]),
            drift,
            petals,
            awake: 0.,
            stale: false,
            steps: 0,
            from: None,
            to: None,
            struck: 0.,
        }
    }

    /// A gust has been sent off.
    pub fn gust(&mut self) {
        self.awake = GUST;
    }

    /// All of them lie still at once.
    pub fn rest(&mut self) {
        self.stale = true;
        self.awake = 0.;
    }

    /// Lets time pass. `touched`: where a finger is in the grass. Returns whether there is something to work out.
    pub fn wake(&mut self, dt: f64, touched: Option<[f64; 2]>) -> bool {
        (self.from, self.to, self.struck) = (self.to, touched.filter(|_| dt > 0.), 0.);
        if let (Some(a), Some(b)) = (self.from, self.to) {
            let way = hypot(b[0] - a[0], b[1] - a[1]);
            if way > QUICK * dt {
                self.struck = (way * STRUCK).min(dt * MOST);
                self.awake = self.awake.max(TOUCH);
            }
        }
        self.awake -= dt;
        if self.awake <= 0. {
            self.rest();
        }
        self.awake > 0.
    }

    /// Works out where they are after this time. `frame`: what the air is like. `middle`: most of them fly near here (x and z).
    /// `crown`: a box round the nearest tree's leaves.
    pub fn step(
        &mut self,
        gpu: &Gpu,
        encoder: &mut CommandEncoder,
        dt: f64,
        frame: (&BindGroup, u32),
        middle: [f64; 2],
        crown: Option<[V3; 2]>,
    ) {
        if self.stale {
            encoder.clear_buffer(&self.petals, 0, None);
            self.stale = false;
        }
        let [lo, hi] = crown.unwrap_or_default();
        let ([ax, az], [bx, bz]) = (self.from.unwrap_or_default(), self.to.unwrap_or_default());
        self.steps = self.steps.wrapping_add(1);
        let drift = Drift {
            crown: four(mul(add(lo, hi), 0.5), 0.),
            wide: mul(sub(hi, lo), 0.5).map(|v| v as f32),
            dt: dt as f32,
            touch: [ax, az, bx, bz].map(|v| v as f32),
            middle: middle.map(|v| v as f32),
            struck: self.struck as f32,
            chance: self.steps,
        };
        gpu.queue.write_buffer(&self.drift, 0, bytemuck::bytes_of(&drift));
        let mut pass = gpu.work(encoder, "petals");
        pass.set_pipeline(&self.program);
        pass.set_bind_group(0, frame.0, &[frame.1]);
        pass.set_bind_group(1, &self.bound, &[]);
        pass.dispatch_workgroups(COUNT.div_ceil(64), 1, 1);
    }

    /// What is bound to draw them, if some may be in the air.
    pub fn seen(&self) -> Option<&BindGroup> {
        (self.awake > 0.).then_some(&self.seen)
    }
}

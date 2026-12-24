//! Starlings: at dusk they gather in their thousands and turn over the hill as one. `flock.wgsl` steers each by those round it.

use crate::camera::four;
use crate::gpu::*;
use crate::math::*;
use crate::shaders;
use wgpu::*;

/// Seconds in one step. In between they fly straight on.
const STEP: f64 = 1. / 30.;
/// At most so many steps for one picture. Where that is not enough they are slower than the clock.
const MOST: u32 = 3;
/// The hours when they come and when they go to roost: from 0 noon to 1 night.
const COME: [f64; 2] = [0.42, 0.52];
const GO: [f64; 2] = [0.92, 0.82];
/// So much of the flock comes or goes in a second at most, however fast the hours pass.
const JOIN: f64 = 0.3;
/// They fly along to where the visitor goes, this fast. If that is farther than this they leave, and come anew from the left.
const FOLLOW: f64 = 13.;
const FAR: f64 = 260.;
const ASIDE: f64 = 190.;
/// Seconds until a hawk comes again, and how long it stays.
const HAWK: [f64; 2] = [18., 3.4];
/// After so many seconds everything that goes to and fro is where it began. `flock.wgsl` has the same.
const LONG: f64 = 900.;

/// The same as `Turn` in `flock.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Turn {
    home: [f32; 4],
    drift: [f32; 4],
    hawk: [f32; 4],
    right: [f32; 2],
    time: f32,
    dt: f32,
    count: u32,
    fresh: u32,
    rest: [u32; 2],
}
/// Bytes for one bird (`starling.wgsl`).
const STARLING: u64 = 32;

/// Where they gather: a spot in the air, and which way is right as the visitor sees it (x and z).
#[derive(Clone, Copy)]
pub struct Roost {
    pub at: V3,
    pub right: [f64; 2],
}

pub struct Starlings {
    count: u32,
    program: ComputePipeline,
    turn: Buffer,
    since: Buffer,
    /// From one buffer to the other, and to draw from each.
    steer: [BindGroup; 2],
    seen: [BindGroup; 2],
    /// The buffer that holds them now.
    at: usize,
    /// What they circle over. None: they are not here.
    home: Option<V3>,
    /// Seconds that are still to be worked out, and all seconds so far.
    due: f64,
    time: f64,
    /// How many of them are in the air, from 0 to 1, and whether that may change at once.
    share: f64,
    anew: bool,
}

impl Starlings {
    /// `sight`: the layout of what is bound to draw them.
    pub fn new(gpu: &Gpu, sight: &BindGroupLayout, count: u32) -> Self {
        let kinds = [(0, Kind::Uniform), (1, Kind::Storage), (2, Kind::Output)];
        let layout = gpu.layout("flock", ShaderStages::COMPUTE, &kinds);
        let turn = gpu.buffer("turn", BufferUsages::UNIFORM, size_of::<Turn>() as u64);
        let since = gpu.buffer("since", BufferUsages::UNIFORM, 16);
        let size = u64::from(count.max(1)) * STARLING;
        let flocks = [0, 1].map(|_| gpu.buffer("starlings", BufferUsages::STORAGE, size));
        let steer = [[0, 1], [1, 0]].map(|[from, to]| {
            let buffers = [&turn, &flocks[from], &flocks[to]];
            let resources: [_; 3] = std::array::from_fn(|i| (i as u32, buffers[i].as_entire_binding()));
            gpu.bind("flock", &layout, &resources)
        });
        let seen = [0, 1].map(|i: usize| {
            gpu.bind("starlings", sight, &[(0, since.as_entire_binding()), (1, flocks[i].as_entire_binding())])
        });
        Self {
            count,
            program: gpu.compute("flock", shaders::FLOCK, &[&layout], &[]),
            turn,
            since,
            steer,
            seen,
            at: 0,
            home: None,
            due: 0.,
            time: 0.,
            share: 0.,
            anew: true,
        }
    }

    /// Lets time pass. `hour`: from 0 noon to 1 night. Returns whether there is work for the graphics card.
    pub fn step(&mut self, gpu: &Gpu, encoder: &mut CommandEncoder, dt: f64, hour: f64, roost: &Roost) -> bool {
        let far = self.home.is_some_and(|home| len(sub(roost.at, home)) > FAR);
        let share = if far { 0. } else { sstep(COME[0], COME[1], hour) * sstep(GO[0], GO[1], hour) };
        let most = if self.anew || dt == 0. { 1. } else { JOIN * dt };
        self.anew = false;
        self.share += clamp(share - self.share, -most, most);
        if self.count == 0 || self.share == 0. && !far {
            self.home = None;
            return false;
        }
        let [x, z] = roost.right;
        let (home, fresh) = match self.home {
            Some(home) if self.share > 0. => (home, false),
            Some(_) => (sub(roost.at, [x * ASIDE, 0., z * ASIDE]), true),
            None => (roost.at, true),
        };
        self.due = if fresh { STEP } else { self.due + dt };
        let count = ((self.due / STEP + 0.01) as u32).min(MOST);
        if count == 0 {
            return false;
        }
        let time = f64::from(count) * STEP;
        self.due = clamp(self.due - time, 0., STEP);
        self.time = (self.time + time) % LONG;
        let way = sub(roost.at, home);
        let drift = mul(way, (FOLLOW / len(way).max(0.001)).min(0.8));
        self.home = Some(add(home, mul(drift, time)));
        // the hawk flies through the middle of them, each time from another side
        let [pause, stay] = HAWK;
        let through = self.time % pause / stay - 0.5;
        let from = (self.time / pause).floor() * 2.4;
        let hawk = add(home, mul([from.cos(), -0.2, from.sin()], through * 90.));
        let fear = if through < 0.5 { 40. } else { 0. };
        let turn = Turn {
            home: four(home, 0.),
            drift: four(drift, 0.),
            hawk: four(hawk, fear),
            right: roost.right.map(|v| v as f32),
            time: self.time as f32,
            dt: STEP as f32,
            count: self.count,
            fresh: u32::from(fresh),
            rest: [0; 2],
        };
        gpu.queue.write_buffer(&self.turn, 0, bytemuck::bytes_of(&turn));
        let mut pass = gpu.work(encoder, "starlings");
        pass.set_pipeline(&self.program);
        for _ in 0..count {
            pass.set_bind_group(0, &self.steer[self.at], &[]);
            pass.dispatch_workgroups(self.count.div_ceil(64), 1, 1);
            self.at = 1 - self.at;
        }
        true
    }

    /// How many there are to see, and what is bound for that.
    pub fn seen(&self, gpu: &Gpu) -> (u32, &BindGroup) {
        gpu.queue.write_buffer(&self.since, 0, bytemuck::cast_slice(&[self.due as f32, 0., 0., 0.]));
        let count = if self.home.is_some() { (self.share * f64::from(self.count)).ceil() as u32 } else { 0 };
        (count, &self.seen[self.at])
    }

    /// They will be there anew.
    pub fn leave(&mut self) {
        (self.home, self.anew) = (None, true);
    }
}

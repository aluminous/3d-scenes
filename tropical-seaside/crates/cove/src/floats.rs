//! Things that float: a moored dinghy, coconuts, a log. Rigid bodies carried by the simulated water,
//! stepped on the GPU where the water lives.

use crate::gfx::*;
use crate::shared::Shared;
use crate::water::Water;
use crate::wgsl::wgsl;
use glam::{Quat, Vec3, Vec4, vec3};
use wgpu::*;

/// Mirrored in `body.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Debug)]
pub struct Body {
    pos: Vec4,
    rot: Quat,
    vel: Vec4,
    spin: Vec4,
    half: Vec4,
    home: Vec4,
    was: Vec4,
    was_rot: Quat,
    level: Vec4,
}

impl Body {
    /// `density` is relative to water; `half` are the half extents of a box.
    pub fn boxed(at: Vec3, turn: f32, half: Vec3, density: f32) -> Self {
        let rot = Quat::from_rotation_y(turn);
        Self {
            pos: at.extend(density),
            rot,
            vel: Vec4::ZERO,
            spin: Vec4::ZERO,
            half: half.extend(0.0),
            home: at.extend(0.0),
            was: at.extend(density),
            was_rot: rot,
            level: Vec4::ZERO,
        }
    }

    pub fn ball(at: Vec3, radius: f32, density: f32) -> Self {
        let mut b = Self::boxed(at, at.x * 3.0, Vec3::splat(radius), density);
        b.half.w = 1.0;
        b
    }

    /// Tie the bow (+z end) to a point with a rope.
    pub fn moored(mut self, to: Vec3, rope: f32) -> Self {
        self.home = to.extend(rope);
        self
    }

    pub fn place(&self) -> Vec3 {
        vec3(self.pos.x, self.pos.y, self.pos.z)
    }
}

pub struct Floats {
    pub buf: Buffer,
    count: u32,
    pipe: ComputePipeline,
    bind: BindGroup,
}

impl Floats {
    pub fn new(g: &Gfx, s: &Shared, w: &Water, land: &TextureView, buf: Buffer, count: u32) -> Self {
        let l = g.layout(CS, &[B::Rw, B::Tex, B::Tex, B::Tex]);
        let m = g.shader("floats", &[wgsl!("common"), wgsl!("body"), wgsl!("floats")]);
        let pipe = g.compute("floats", &[&s.layout, &l], &m, "cs");
        let bind = g.bind("floats", &l, &[R::B(&buf), R::V(&w.surf.v), R::V(&w.slope.v), R::V(land)]);
        Self { buf, count, pipe, bind }
    }

    pub fn step(&self, enc: &mut CommandEncoder, s: &Shared) {
        let mut p = compute_pass(enc, "floats");
        p.set_pipeline(&self.pipe);
        p.set_bind_group(0, &s.bind, &[]);
        p.set_bind_group(1, &self.bind, &[]);
        p.dispatch_workgroups(self.count, 1, 1);
    }
}

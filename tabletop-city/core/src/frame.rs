//! What the shaders are told about each frame. The order of the fields is that of `shaders/frame.wgsl`.

use bytemuck::{Pod, Zeroable};
use tabletop_gen::actors::Wake;

use crate::light::*;

pub type Two = [[f32; 4]; 2];

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct Frame {
    pub sun_light: Two,
    pub sky_light: Two,
    pub ground_light: Two,
    pub zenith: Two,
    pub middle: Two,
    pub horizon: Two,
    pub cloud_sun: Two,
    pub cloud_sky: Two,
    pub near_shade: [[f32; 4]; 4],
    pub far_shade: [[f32; 4]; 4],
    pub shade_step: [f32; 2],
    pub shade_spread: [f32; 2],
    pub sun: [f32; 3],
    pub night: f32,
    pub eye: [f32; 3],
    pub time: f32,
    pub wipe: [f32; 4],
    pub heights: [f32; 4],
    pub shore: [f32; 4],
    pub relief: [f32; 4],
    pub haze: [f32; 2],
    pub look_out: f32,
    pub look_in: f32,
    pub lit: f32,
    pub glow: f32,
    pub sky_look: f32,
    pub cloud_mix: f32,
    pub drift: f32,
    pub close: f32,
    pub sea: f32,
    pub has_shore: u32,
    pub map: u32,
    pub grain: f32,
    pub fine: f32,
    pub _pad: u32,
    pub wakes: [Wake; 8],
}

impl Frame {
    pub fn set_light(&mut self, l: &Light) {
        let two = |p: Pair| p.map(|c| [c[0] as f32, c[1] as f32, c[2] as f32, 0.0]);
        self.sun_light = two(l.sun_light);
        self.sky_light = two(l.sky_light);
        self.ground_light = two(l.ground_light);
        self.zenith = two(l.zenith);
        self.middle = two(l.middle);
        self.horizon = two(l.horizon);
        self.cloud_sun = two(l.cloud_sun);
        self.cloud_sky = two(l.cloud_sky);
        self.sun = l.sun.map(|v| v as f32);
        self.night = l.night as f32;
        self.lit = l.lit as f32;
        self.glow = l.glow as f32;
    }
}

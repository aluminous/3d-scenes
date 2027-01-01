//! Tables of the sky's light, its reflection and the ambient light. The sky is clear, or has thin clouds of ice in it.

use crate::frame::Frame;
use crate::gfx::*;
use crate::shared::Shared;
use crate::wgsl::wgsl;
use glam::{Vec3, Vec4, vec3};
use wgpu::*;

pub struct Sky {
    /// The sky by direction.
    pub table: Tex,
    /// Haze between the eye and every place in view.
    pub air: Tex,
    /// The sky blurred to several degrees, for reflections.
    pub env: Tex,
    /// Ambient light as spherical harmonics.
    pub sh: Buffer,
    p_sky: ComputePipeline,
    p_air: ComputePipeline,
    p_env: ComputePipeline,
    p_sh: ComputePipeline,
    b_sky: BindGroup,
    b_air: BindGroup,
    b_env: BindGroup,
    env_mips: Vec<(BindGroup, [u32; 3])>,
    /// Sun that the tables were last made for.
    sun: Option<Vec4>,
    /// How many clouds there were then.
    clouds: f32,
}

impl Sky {
    pub fn new(g: &Gfx, s: &Shared, mips: &MipGen) -> Self {
        let trans = g.tex("transmittance", 256, 64, HDR, STORE);
        let ms = g.tex("multiple scattering", 32, 32, HDR, STORE);
        let table = g.tex("sky table", 256, 128, HDR, STORE);
        let cube = Extent3d { width: 32, height: 32, depth_or_array_layers: 32 };
        let air = g.tex_full("aerial perspective", cube, 1, HDR, STORE, TextureDimension::D3);
        let wide = Extent3d { width: 128, height: 64, depth_or_array_layers: 1 };
        let env = g.tex_full("environment", wide, 6, HDR, STORE, TextureDimension::D2);
        let sh = g.buffer("ambient light", 9 * 16, BufferUsages::STORAGE);

        let luts = g.shader("atmosphere", &[wgsl!("common"), wgsl!("sky_lib"), wgsl!("atmosphere"), wgsl!("atmosphere_luts")]);
        let la = g.layout(CS, &[B::Tex, B::Tex, B::Out(HDR)]);
        let lv = g.layout(CS, &[B::Out3(HDR)]);
        let l0 = &s.layout;
        for (entry, tex, a) in [("cs_trans", &trans, &env), ("cs_ms", &ms, &trans)] {
            let p = g.compute(entry, &[l0, &la], &luts, entry);
            let bg = g.bind(entry, &la, &[R::V(&a.v), R::V(&env.v), R::V(&tex.v)]);
            g.once(|enc| {
                let mut pass = g.compute_pass(enc, "atmosphere");
                pass.set_pipeline(&p);
                pass.set_bind_group(0, &s.bind, &[]);
                pass.set_bind_group(1, &bg, &[]);
                pass.dispatch_workgroups(tex.t.width().div_ceil(8), tex.t.height().div_ceil(8), 1);
            });
        }
        let p_sky = g.compute("sky table", &[l0, &la], &luts, "cs_sky");
        let p_air = g.compute("aerial perspective", &[l0, &la, &lv], &luts, "cs_air");
        let b_sky = g.bind("sky", &la, &[R::V(&trans.v), R::V(&ms.v), R::V(&table.v)]);
        let b_air = g.bind("air", &lv, &[R::V(&air.v)]);

        let envs = g.shader("environment", &[wgsl!("common"), wgsl!("sky_lib"), wgsl!("env")]);
        let le = g.layout(CS, &[B::Tex, B::OutArr(HDR), B::Rw]);
        let p_env = g.compute("environment", &[l0, &le], &envs, "cs_env");
        let p_sh = g.compute("ambient light", &[l0, &le], &envs, "cs_sh");
        let b_env = g.bind("environment", &le, &[R::V(&table.v), R::V(&env.mip_arr(0)), R::B(&sh)]);
        let env_mips = mips.prepare(g, &env);
        Self { table, air, env, sh, p_sky, p_air, p_env, p_sh, b_sky, b_air, b_env, env_mips, sun: None, clouds: 0.0 }
    }

    pub fn update(&mut self, g: &Gfx, s: &Shared, mips: &MipGen, enc: &mut CommandEncoder, f: &Frame) {
        let mut pass = g.compute_pass(enc, "sky");
        pass.set_bind_group(0, &s.bind, &[]);
        pass.set_bind_group(1, &self.b_sky, &[]);
        // the tables stay as they are until the sun moves
        let moved = self.sun != Some(f.sun);
        // clouds drift so slowly that what mirrors them need not hurry
        let stale = moved || self.clouds != f.look.y || f.look.y > 0.0 && f.misc.x % 32.0 == 0.0;
        self.clouds = f.look.y;
        if moved {
            self.sun = Some(f.sun);
            pass.set_pipeline(&self.p_sky);
            pass.dispatch_workgroups(32, 16, 1);
        }
        pass.set_pipeline(&self.p_air);
        pass.set_bind_group(2, &self.b_air, &[]);
        pass.dispatch_workgroups(4, 4, 1);
        if stale {
            pass.set_pipeline(&self.p_env);
            pass.set_bind_group(1, &self.b_env, &[]);
            pass.dispatch_workgroups(16, 8, 1);
            pass.set_pipeline(&self.p_sh);
            pass.dispatch_workgroups(1, 1, 1);
            mips.run(&mut pass, HDR, &self.env_mips);
        }
    }
}

/// Direction of the sun for a local solar time in Umbria, early in June. North is -Z, east +X.
pub fn sun_dir(hour: f32) -> Vec3 {
    let lat = 42.6f32.to_radians();
    let dec = 22.4f32.to_radians();
    let ha = (hour - 12.0) * 15f32.to_radians();
    let up = lat.sin() * dec.sin() + lat.cos() * dec.cos() * ha.cos();
    let west = dec.cos() * ha.sin();
    let north = lat.cos() * dec.sin() - lat.sin() * dec.cos() * ha.cos();
    vec3(-west, up, -north).normalize()
}

/// Share of the sun's light that reaches the ground, by the sine of its height; the same air as in the atmosphere shader.
pub fn sun_at_ground(up: f32) -> Vec3 {
    const RG: f32 = 6360.0;
    const RT: f32 = 6460.0;
    let r = RG + 0.05;
    let len = -r * up + (r * r * (up * up - 1.0) + RT * RT).max(0.0).sqrt();
    let mut od = Vec3::ZERO;
    let n = 40;
    for i in 0..n {
        let a = (i as f32 + 0.5) / n as f32;
        let t = len * a * a;
        let dt = len * 2.0 * a / n as f32;
        let h = (r * r + t * t + 2.0 * r * up * t).sqrt() - RG;
        let ray = vec3(0.005802, 0.013558, 0.0331) * (-h / 8.0).exp();
        let mie = 0.01062 * (-h / 1.2).exp() + 0.1133 * (-h.max(0.0) / 0.30).exp();
        let oz = vec3(0.00065, 0.001881, 0.000085) * (1.0 - (h - 25.0).abs() / 15.0).max(0.0);
        od += (ray + mie + oz) * dt;
    }
    let edge = crate::noise::smooth(-0.0075, 0.0055, up);
    vec3((-od.x).exp(), (-od.y).exp(), (-od.z).exp()) * edge
}

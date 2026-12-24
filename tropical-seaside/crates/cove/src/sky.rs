//! Atmosphere tables, cloud panorama, reflections and ambient light.

use crate::frame::Frame;
use crate::gfx::*;
use crate::shared::Shared;
use crate::wgsl::wgsl;
use bytemuck::{Pod, Zeroable};
use glam::{Vec3, Vec4, vec3};
use wgpu::*;

/// Texels along each side of the map of cloud heaps.
const FIELD: u32 = 512;
/// The panorama is painted in TILES x TILES pieces, one a frame. Its sides are multiples of this.
const TILES: u32 = 10;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct CloudPass {
    origin: [u32; 2],
    time: f32,
    cover: f32,
    quality: f32,
    pad: [f32; 3],
}

pub struct SkyQuality {
    pub pano: (u32, u32),
    pub steps: f32,
    pub volume: u32,
}

pub struct Sky {
    pub table: Tex,
    pub air: Tex,
    pub env: Tex,
    pub sh: Buffer,
    pub cloud_shadow: Tex,
    pano: [Tex; 3],
    /// Which panorama is shown first, shown second and being painted.
    order: [usize; 3],
    times: [f32; 3],
    tile: u32,
    /// Panoramas still to repaint quickly after a change of light.
    hurry: u32,
    /// Tiles painted per frame while hurrying.
    rush: u32,
    last_key: (Vec3, f32),
    /// Lights and camera that the sky table and the volume of haze were last made for.
    made_for: [Option<[Vec4; 5]>; 2],
    fresh: bool,
    quality: f32,
    passes: Vec<Buffer>,
    p_sky: ComputePipeline,
    p_air: ComputePipeline,
    p_pano: ComputePipeline,
    p_shadow: ComputePipeline,
    p_field: [ComputePipeline; 2],
    p_env: ComputePipeline,
    p_sh: ComputePipeline,
    b_sky: BindGroup,
    b_air: BindGroup,
    b_pano: [Vec<BindGroup>; 3],
    b_shadow: BindGroup,
    b_field: [BindGroup; 2],
    b_env: [BindGroup; 3],
    b_sh: BindGroup,
    /// Cloud cover the field was last laid out for.
    field_cover: f32,
    env_mips: Vec<(BindGroup, [u32; 3])>,
    dummy: BindGroup,
    frame: u32,
}

impl Sky {
    pub fn new(g: &Gfx, s: &Shared, mips: &MipGen, enc: &mut CommandEncoder, q: &SkyQuality) -> Self {
        let f8 = TextureFormat::Rgba8Unorm;
        let vol = |label, n: u32, format| {
            g.tex_full(
                label,
                Extent3d { width: n, height: n, depth_or_array_layers: n },
                1,
                format,
                STORE,
                TextureDimension::D3,
            )
        };
        let trans = g.tex("transmittance", 256, 64, HDR, STORE);
        let ms = g.tex("multi scattering", 32, 32, HDR, STORE);
        let table = g.tex("sky table", 256, 128, HDR, STORE);
        let air = vol("aerial perspective", 32, HDR);
        let shape = vol("cloud shape", q.volume, f8);
        let detail = vol("cloud detail", 32, f8);
        let pano = [0, 1, 2].map(|_| g.tex("cloud panorama", q.pano.0, q.pano.1, HDR, STORE));
        let env = g.tex_full(
            "environment",
            Extent3d { width: 256, height: 64, depth_or_array_layers: 1 },
            6,
            HDR,
            STORE,
            TextureDimension::D2,
        );
        let cloud_shadow = g.tex("cloud shadow", 256, 256, HDR, STORE);
        let sh = g.buffer("ambient harmonics", 9 * 16, BufferUsages::STORAGE | BufferUsages::COPY_SRC);

        // noise volumes, once
        let noise = g.shader("noise", &[wgsl!("noise_gen")]);
        let l2 = g.layout(CS, &[B::OutArr(f8)]);
        let l3 = g.layout(CS, &[B::Out3(f8)]);
        let b2 = g.bind("noise", &l2, &[R::V(&s.noise.mip_arr(0))]);
        for (entry, tex) in [("cs_shape", &shape), ("cs_detail", &detail)] {
            let p = g.compute(entry, &[&l2, &l3], &noise, entry);
            let b = g.bind(entry, &l3, &[R::V(&tex.v)]);
            let n = tex.t.width().div_ceil(4);
            let mut pass = compute_pass(enc, entry);
            pass.set_pipeline(&p);
            pass.set_bind_group(0, &b2, &[]);
            pass.set_bind_group(1, &b, &[]);
            pass.dispatch_workgroups(n, n, n);
        }

        // atmosphere tables
        let luts = g.shader("atmosphere", &[wgsl!("common"), wgsl!("sky_lib"), wgsl!("atmosphere"), wgsl!("atmosphere_luts")]);
        let la = g.layout(CS, &[B::Tex, B::Tex, B::Out(HDR)]);
        let lv = g.layout(CS, &[B::Out3(HDR)]);
        let l0 = &s.layout;
        for (entry, tex, a, b) in [("cs_trans", &trans, &s.white, &s.white), ("cs_ms", &ms, &trans, &s.white)] {
            let p = g.compute(entry, &[l0, &la], &luts, entry);
            let bg = g.bind(entry, &la, &[R::V(&a.v), R::V(&b.v), R::V(&tex.v)]);
            let mut pass = compute_pass(enc, entry);
            pass.set_pipeline(&p);
            pass.set_bind_group(0, &s.bind, &[]);
            pass.set_bind_group(1, &bg, &[]);
            pass.dispatch_workgroups(tex.t.width().div_ceil(8), tex.t.height().div_ceil(8), 1);
        }
        let p_sky = g.compute("sky table", &[l0, &la], &luts, "cs_sky");
        let p_air = g.compute("aerial perspective", &[l0, &la, &lv], &luts, "cs_air");
        let b_sky = g.bind("sky", &la, &[R::V(&trans.v), R::V(&ms.v), R::V(&table.v)]);
        let scratch = g.tex("scratch", 1, 1, HDR, STORE);
        let dummy = g.bind("air inputs", &la, &[R::V(&trans.v), R::V(&ms.v), R::V(&scratch.v)]);
        let b_air = g.bind("air", &lv, &[R::V(&air.v)]);

        // clouds
        let clouds = g.shader("clouds", &[wgsl!("common"), wgsl!("sky_lib"), wgsl!("atmosphere"), wgsl!("clouds")]);
        let lc = g.layout(CS, &[B::Uni, B::Tex3, B::Tex3, B::Tex, B::Tex, B::Tex, B::Out(HDR)]);
        let lf = g.layout(CS, &[B::Uni, B::Out(HDR), B::Tex]);
        let raw = g.tex("cloud field, raw", FIELD, FIELD, HDR, STORE);
        let field = g.tex("cloud field", FIELD, FIELD, HDR, STORE);
        let p_pano = g.compute("cloud panorama", &[l0, &lc], &clouds, "cs_pano");
        let p_shadow = g.compute("cloud shadow", &[l0, &lc], &clouds, "cs_shadow");
        let p_field = ["cs_field", "cs_slope"].map(|f| g.compute("cloud field", &[l0, &lf], &clouds, f));
        let passes: Vec<_> = (0..TILES * TILES + 1)
            .map(|_| {
                g.buffer(
                    "cloud pass",
                    std::mem::size_of::<CloudPass>() as u64,
                    BufferUsages::UNIFORM | BufferUsages::COPY_DST,
                )
            })
            .collect();
        let cloud_bind = |buf: &Buffer, dst: &Tex| {
            g.bind(
                "clouds",
                &lc,
                &[R::B(buf), R::V(&shape.v), R::V(&detail.v), R::V(&trans.v), R::V(&table.v), R::V(&field.v), R::V(&dst.v)],
            )
        };
        let b_pano = [0, 1, 2].map(|i| passes.iter().map(|b| cloud_bind(b, &pano[i])).collect());
        let b_shadow = cloud_bind(&passes[(TILES * TILES) as usize], &cloud_shadow);
        let b_field = [(&raw, &field), (&field, &raw)]
            .map(|(to, from)| g.bind("cloud field", &lf, &[R::B(&passes[(TILES * TILES) as usize]), R::V(&to.v), R::V(&from.v)]));

        // environment and ambient
        let envs = g.shader("environment", &[wgsl!("common"), wgsl!("sky_lib"), wgsl!("env")]);
        let le = g.layout(CS, &[B::Tex, B::Tex, B::OutArr(HDR)]);
        let ls = g.layout(CS, &[B::Tex, B::Rw]);
        let p_env = g.compute("environment", &[l0, &le], &envs, "cs_env");
        let ambient = g.shader("ambient", &[wgsl!("common"), wgsl!("sky_lib"), wgsl!("ambient")]);
        let p_sh = g.compute("ambient", &[l0, &ls], &ambient, "cs_sh");
        let b_env = [0, 1, 2].map(|i| g.bind("env", &le, &[R::V(&table.v), R::V(&pano[i].v), R::V(&env.mip_arr(0))]));
        let b_sh = g.bind("sh", &ls, &[R::V(&env.v), R::B(&sh)]);
        let env_mips = mips.prepare(g, &env);

        Self {
            table,
            air,
            env,
            sh,
            cloud_shadow,
            pano,
            order: [0, 1, 2],
            times: [0.0; 3],
            tile: 0,
            hurry: 0,
            rush: 4,
            last_key: (Vec3::ZERO, -1.0),
            made_for: [None; 2],
            fresh: true,
            quality: q.steps,
            passes,
            p_sky,
            p_air,
            p_pano,
            p_shadow,
            p_field,
            p_env,
            p_sh,
            b_sky,
            b_air,
            b_pano,
            b_shadow,
            b_field,
            field_cover: -1.0,
            b_env,
            b_sh,
            env_mips,
            dummy,
            frame: 0,
        }
    }

    pub fn panoramas(&self) -> [&TextureView; 3] {
        [&self.pano[0].v, &self.pano[1].v, &self.pano[2].v]
    }

    /// Index of the panorama pair on show; selects a prepared bind group.
    pub fn shown(&self) -> (usize, usize) {
        (self.order[0], self.order[1])
    }

    /// Values for `Frame::sky`: blend factor and the two capture times.
    pub fn blend(&self) -> [f32; 3] {
        let f = self.tile as f32 / (TILES * TILES) as f32;
        [f, self.times[self.order[0]], self.times[self.order[1]]]
    }

    /// Repaint soon: the light or the weather changed.
    pub fn note_light(&mut self, key: Vec3, cover: f32) {
        let (k, c) = self.last_key;
        if k.distance(key) > 2e-3 || (c - cover).abs() > 2e-3 {
            if self.last_key.1 >= 0.0 && self.hurry == 0 {
                self.tile = 0;
            }
            // both pictures on show have to be replaced, sooner after a big step
            self.hurry = 2;
            self.rush = if k.distance(key) > 0.02 || (c - cover).abs() > 0.03 { 10 } else { 5 };
            self.last_key = (key, cover);
        }
    }

    /// Paint the next picture in one go, for a jump to another time of day.
    pub fn renew(&mut self) {
        self.fresh = true;
        self.tile = 0;
        self.hurry = 0;
    }

    pub fn update(&mut self, g: &Gfx, s: &Shared, mips: &MipGen, enc: &mut CommandEncoder, f: &Frame, cover: f32) {
        self.frame += 1;
        let time = f.cam.w;
        let (w, h) = (self.pano[0].t.width(), self.pano[0].t.height());
        let (tw, th) = (w / TILES, h / TILES);
        let all = TILES * TILES;
        let mut pass = compute_pass(enc, "sky");
        pass.set_bind_group(0, &s.bind, &[]);

        // both stay as they are until the lights move, the haze also until the camera turns
        let lights = [f.sun, f.key, Vec4::splat(f.key_col.w)];
        let sky = [lights[0], lights[1], lights[2], Vec4::ZERO, Vec4::ZERO];
        if self.made_for[0].replace(sky) != Some(sky) {
            pass.set_pipeline(&self.p_sky);
            pass.set_bind_group(1, &self.b_sky, &[]);
            pass.dispatch_workgroups(32, 16, 1);
        }
        let air = [lights[0], lights[1], lights[2], f.right, f.up];
        if self.made_for[1].replace(air) != Some(air) {
            pass.set_pipeline(&self.p_air);
            pass.set_bind_group(1, &self.dummy, &[]);
            pass.set_bind_group(2, &self.b_air, &[]);
            pass.dispatch_workgroups(4, 4, 32);
        }

        if self.field_cover != cover {
            self.field_cover = cover;
            let data = CloudPass { origin: [0; 2], time, cover, quality: self.quality, pad: [0.0; 3] };
            g.queue.write_buffer(&self.passes[all as usize], 0, bytemuck::bytes_of(&data));
            for (p, b) in self.p_field.iter().zip(&self.b_field) {
                pass.set_pipeline(p);
                pass.set_bind_group(1, b, &[]);
                pass.dispatch_workgroups(FIELD / 8, FIELD / 8, 1);
            }
        }

        let count = if self.fresh { all } else { (if self.hurry > 0 { self.rush } else { 1 }).min(all - self.tile) };
        let work = self.order[2];
        if self.tile == 0 {
            // aim at the moment this picture will be the newest one shown
            self.times[work] = time;
        }
        pass.set_pipeline(&self.p_pano);
        for i in self.tile..self.tile + count {
            let data = CloudPass {
                origin: [(i % TILES) * tw, (i / TILES) * th],
                time: self.times[work],
                cover,
                quality: self.quality,
                pad: [0.0; 3],
            };
            g.queue.write_buffer(&self.passes[i as usize], 0, bytemuck::bytes_of(&data));
            pass.set_bind_group(1, &self.b_pano[work][i as usize], &[]);
            pass.dispatch_workgroups(tw.div_ceil(8), th.div_ceil(8), 1);
        }
        self.tile += count;
        let done = self.tile >= all;

        let env_due = done || self.fresh;
        if env_due || self.frame % 8 == 1 {
            let data = CloudPass { origin: [0; 2], time, cover, quality: self.quality, pad: [0.0; 3] };
            g.queue.write_buffer(&self.passes[all as usize], 0, bytemuck::bytes_of(&data));
            pass.set_pipeline(&self.p_shadow);
            pass.set_bind_group(1, &self.b_shadow, &[]);
            pass.dispatch_workgroups(32, 32, 1);

            pass.set_pipeline(&self.p_env);
            pass.set_bind_group(1, &self.b_env[if env_due { work } else { self.order[1] }], &[]);
            pass.dispatch_workgroups(32, 8, 1);
            mips.run(&mut pass, HDR, &self.env_mips);
            pass.set_pipeline(&self.p_sh);
            pass.set_bind_group(0, &s.bind, &[]);
            pass.set_bind_group(1, &self.b_sh, &[]);
            pass.dispatch_workgroups(1, 1, 1);
        }
        drop(pass);

        if done {
            self.order.rotate_left(1);
            self.tile = 0;
            if self.fresh {
                // first frame: show the new picture alone
                self.order = [work, work, (work + 1) % 3];
                self.fresh = false;
            } else if self.order[0] == self.order[1] || self.order[2] == self.order[1] || self.order[2] == self.order[0] {
                let (a, b) = (self.order[0], self.order[1]);
                self.order[2] = (0..3).find(|i| *i != a && *i != b).unwrap();
            }
            self.hurry = self.hurry.saturating_sub(1);
        }
    }
}

/// Sun irradiance colour at sea level for a sun height, matching the atmosphere shader.
pub fn sun_at_ground(up: f32) -> Vec3 {
    const RG: f32 = 6360.0;
    const RT: f32 = 6460.0;
    let r = RG + 0.01;
    let len = -r * up + (r * r * (up * up - 1.0) + RT * RT).max(0.0).sqrt();
    let mut od = Vec3::ZERO;
    let n = 40;
    for i in 0..n {
        let a = (i as f32 + 0.5) / n as f32;
        let t = len * a * a;
        let dt = len * 2.0 * a / n as f32;
        let h = (r * r + t * t + 2.0 * r * up * t).sqrt() - RG;
        let ray = vec3(0.005802, 0.013558, 0.0331) * (-h / 8.0).exp();
        let mie = 0.00668 * (-h / 1.2).exp();
        let oz = vec3(0.00065, 0.001881, 0.000085) * (1.0 - (h - 25.0).abs() / 15.0).max(0.0);
        od += (ray + mie + oz) * dt;
    }
    let edge = crate::noise::smooth(-0.0075, 0.0055, up);
    vec3((-od.x).exp(), (-od.y).exp(), (-od.z).exp()) * edge
}

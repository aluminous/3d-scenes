//! Atmosphere tables, cloud panorama, reflections and ambient light.

use crate::frame::{Frame, LAP};
use crate::gfx::*;
use crate::shared::Shared;
use crate::wgsl::wgsl;
use bytemuck::{Pod, Zeroable};
use glam::{Vec3, Vec4, vec3, vec4};
use wgpu::*;

/// Texels along each side of the map of cloud heaps.
const FIELD: u32 = 512;
/// The panorama is painted in TILES x TILES pieces, one a frame. Its sides are multiples of this.
const TILES: u32 = 10;
/// Place in `Sky::passes` after those of the tiles.
const NOW: u32 = TILES * TILES;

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
    /// What the clock has lost by starting over. The clouds drift on regardless.
    gone: f64,
    tile: u32,
    /// Panoramas still to repaint quickly after a change of light.
    hurry: u32,
    /// Tiles painted per frame while hurrying.
    rush: u32,
    last_key: (Vec3, f32),
    /// Sun, key light and night that the sky table was last made for.
    lights: Option<(Vec4, Vec4, f32)>,
    /// The sky has changed since its reflection was made.
    stale: bool,
    fresh: bool,
    quality: f32,
    /// One `CloudPass` for each tile, and one for everything that is made of the cloud field as it is now.
    passes: Buffer,
    p_sky: ComputePipeline,
    p_air: ComputePipeline,
    p_pano: ComputePipeline,
    p_shadow: ComputePipeline,
    p_field: [ComputePipeline; 2],
    p_env: ComputePipeline,
    p_sh: ComputePipeline,
    b_sky: BindGroup,
    b_air: BindGroup,
    b_pano: [BindGroup; 3],
    b_shadow: BindGroup,
    b_field: [BindGroup; 2],
    b_env: [BindGroup; 3],
    b_sh: BindGroup,
    /// Cloud cover the field was last laid out for.
    field_cover: f32,
    env_mips: Vec<(BindGroup, [u32; 3])>,
    frame: u32,
}

impl Sky {
    pub fn new(g: &Gfx, s: &Shared, mips: &MipGen, q: &SkyQuality) -> Self {
        let f8 = TextureFormat::Rgba8Unorm;
        let vol = |label, n: u32, format| {
            g.tex_full(label, Extent3d { width: n, height: n, depth_or_array_layers: n }, 1, format, STORE, TextureDimension::D3)
        };
        let trans = g.tex("transmittance", 256, 64, HDR, STORE);
        let ms = g.tex("multi scattering", 32, 32, HDR, STORE);
        let table = g.tex("sky table", 256, 128, HDR, STORE);
        let air = vol("aerial perspective", 32, HDR);
        let shape = vol("cloud shape", q.volume, f8);
        let detail = vol("cloud detail", 32, f8);
        let pano = [0, 1, 2].map(|_| g.tex("cloud panorama", q.pano.0, q.pano.1, HDR, STORE));
        let env =
            g.tex_full("environment", Extent3d { width: 256, height: 64, depth_or_array_layers: 1 }, 6, HDR, STORE, TextureDimension::D2);
        let cloud_shadow = g.tex("cloud shadow", 256, 256, HDR, STORE);
        let sh = g.buffer("ambient harmonics", 9 * 16, BufferUsages::STORAGE);

        // noise volumes, once
        let noise = g.shader("noise", &[wgsl!("noise_gen")]);
        let l2 = g.layout(CS, &[B::OutArr(f8)]);
        let l3 = g.layout(CS, &[B::Out3(f8)]);
        let b2 = g.bind("noise", &l2, &[R::V(&s.noise.mip_arr(0))]);
        for (entry, tex) in [("cs_shape", &shape), ("cs_detail", &detail)] {
            let p = g.compute(entry, &[&l2, &l3], &noise, entry);
            let b = g.bind(entry, &l3, &[R::V(&tex.v)]);
            let n = tex.t.width().div_ceil(4);
            g.once(|enc| {
                let mut pass = compute_pass(enc, entry);
                pass.set_pipeline(&p);
                pass.set_bind_group(0, &b2, &[]);
                pass.set_bind_group(1, &b, &[]);
                pass.dispatch_workgroups(n, n, n);
            });
        }

        // atmosphere tables
        let luts = g.shader("atmosphere", &[wgsl!("common"), wgsl!("sky_lib"), wgsl!("atmosphere"), wgsl!("atmosphere_luts")]);
        let la = g.layout(CS, &[B::Tex, B::Tex, B::Out(HDR)]);
        let lv = g.layout(CS, &[B::Out3(HDR)]);
        let l0 = &s.layout;
        for (entry, tex, a, b) in [("cs_trans", &trans, &s.white, &s.white), ("cs_ms", &ms, &trans, &s.white)] {
            let p = g.compute(entry, &[l0, &la], &luts, entry);
            let bg = g.bind(entry, &la, &[R::V(&a.v), R::V(&b.v), R::V(&tex.v)]);
            g.once(|enc| {
                let mut pass = compute_pass(enc, entry);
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

        // clouds
        let clouds = g.shader("clouds", &[wgsl!("common"), wgsl!("sky_lib"), wgsl!("atmosphere"), wgsl!("clouds")]);
        let lc = g.layout(CS, &[B::UniDyn, B::Tex3, B::Tex3, B::Tex, B::Tex, B::Tex, B::Out(HDR)]);
        let lf = g.layout(CS, &[B::UniDyn, B::Out(HDR), B::Tex]);
        let raw = g.tex("cloud field, raw", FIELD, FIELD, HDR, STORE);
        let field = g.tex("cloud field", FIELD, FIELD, HDR, STORE);
        let p_pano = g.compute("cloud panorama", &[l0, &lc], &clouds, "cs_pano");
        let p_shadow = g.compute("cloud shadow", &[l0, &lc], &clouds, "cs_shadow");
        let p_field = ["cs_field", "cs_slope"].map(|f| g.compute("cloud field", &[l0, &lf], &clouds, f));
        let passes = g.buffer("cloud passes", (NOW + 1) as u64 * 256, BufferUsages::UNIFORM | BufferUsages::COPY_DST);
        let pass = R::Win(&passes, std::mem::size_of::<CloudPass>() as u64);
        let cloud_bind = |to: &Tex| {
            g.bind("clouds", &lc, &[pass, R::V(&shape.v), R::V(&detail.v), R::V(&trans.v), R::V(&table.v), R::V(&field.v), R::V(&to.v)])
        };
        let b_pano = [0, 1, 2].map(|i| cloud_bind(&pano[i]));
        let b_shadow = cloud_bind(&cloud_shadow);
        let b_field = [(&raw, &field), (&field, &raw)].map(|(to, from)| g.bind("cloud field", &lf, &[pass, R::V(&to.v), R::V(&from.v)]));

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
            gone: 0.0,
            tile: 0,
            hurry: 0,
            rush: 4,
            last_key: (Vec3::ZERO, -1.0),
            lights: None,
            stale: true,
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

    /// Value for `Frame::sky`: blend factor and the moments that the two pictures show. Goes with `shown`, so ask
    /// after `update`.
    pub fn blend(&self) -> Vec4 {
        vec4(self.tile as f32 / NOW as f32, self.times[self.order[0]], self.times[self.order[1]], 0.0)
    }

    /// Repaint soon: the light or the weather changed.
    pub fn note_light(&mut self, key: Vec3, cover: f32) {
        let (k, c) = self.last_key;
        if self.fresh {
            self.last_key = (key, cover);
        } else if k.distance(key) > 2e-3 || (c - cover).abs() > 2e-3 {
            if self.hurry == 0 {
                self.tile = 0;
            }
            // both pictures on show have to be replaced, and a third time if one was begun in the old light
            self.hurry = if self.tile == 0 { 2 } else { 3 };
            // sooner after a big step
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

    /// The clock has started over, a lap back.
    pub fn lap(&mut self) {
        self.gone += LAP;
        self.times = self.times.map(|t| t - LAP as f32);
    }

    pub fn update(&mut self, g: &Gfx, s: &Shared, mips: &MipGen, enc: &mut CommandEncoder, f: &Frame, cover: f32) {
        self.frame += 1;
        let time = f.cam.w;
        let (tw, th) = (self.pano[0].t.width() / TILES, self.pano[0].t.height() / TILES);
        let quality = self.quality;
        let gone = self.gone;
        let note = |i: u32, origin, time: f32| {
            let time = (gone + time as f64) as f32;
            let data = CloudPass { origin, time, cover, quality, pad: [0.0; 3] };
            g.queue.write_buffer(&self.passes, i as u64 * 256, bytemuck::bytes_of(&data));
        };
        note(NOW, [0; 2], time);
        let mut pass = compute_pass(enc, "sky");
        pass.set_bind_group(0, &s.bind, &[]);

        // the sky table stays as it is until the lights move
        let lights = Some((f.sun, f.key, f.key_col.w));
        pass.set_bind_group(1, &self.b_sky, &[]);
        if self.lights != lights {
            self.lights = lights;
            self.stale = true;
            pass.set_pipeline(&self.p_sky);
            pass.dispatch_workgroups(32, 16, 1);
        }
        pass.set_pipeline(&self.p_air);
        pass.set_bind_group(2, &self.b_air, &[]);
        pass.dispatch_workgroups(4, 4, 1);

        if self.field_cover != cover {
            self.field_cover = cover;
            for (p, b) in self.p_field.iter().zip(&self.b_field) {
                pass.set_pipeline(p);
                pass.set_bind_group(1, b, &[NOW * 256]);
                pass.dispatch_workgroups(FIELD / 8, FIELD / 8, 1);
            }
        }

        // the clouds
        let work = self.order[2];
        if self.tile == 0 {
            self.times[work] = time;
        }
        let count = if self.fresh { NOW } else { (if self.hurry > 0 { self.rush } else { 1 }).min(NOW - self.tile) };
        pass.set_pipeline(&self.p_pano);
        for i in self.tile..self.tile + count {
            note(i, [(i % TILES) * tw, (i / TILES) * th], self.times[work]);
            pass.set_bind_group(1, &self.b_pano[work], &[i * 256]);
            pass.dispatch_workgroups(tw.div_ceil(8), th.div_ceil(8), 1);
        }
        self.tile += count;
        // their shadows drift all the time, reflections and ambient light wait for a change
        let due = self.fresh || self.frame % 8 == 1;
        if self.tile == NOW {
            self.tile = 0;
            self.stale = true;
            self.hurry = self.hurry.saturating_sub(1);
            // the picture just finished is the newer of the two on show; after a jump it is alone
            let old = if self.fresh { work } else { self.order[1] };
            self.order = [old, work, (0..3).find(|i| *i != old && *i != work).unwrap()];
            self.fresh = false;
        }
        if due {
            pass.set_pipeline(&self.p_shadow);
            pass.set_bind_group(1, &self.b_shadow, &[NOW * 256]);
            pass.dispatch_workgroups(32, 32, 1);
            if std::mem::take(&mut self.stale) {
                pass.set_pipeline(&self.p_env);
                pass.set_bind_group(1, &self.b_env[self.order[1]], &[]);
                pass.dispatch_workgroups(32, 8, 1);
                mips.run(&mut pass, HDR, &self.env_mips);
                pass.set_pipeline(&self.p_sh);
                pass.set_bind_group(0, &s.bind, &[]);
                pass.set_bind_group(1, &self.b_sh, &[]);
                pass.dispatch_workgroups(1, 1, 1);
            }
        }
    }
}

/// Share of the light of sun or moon that reaches the sea, by the sine of its height; the same air as in the
/// atmosphere shader.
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

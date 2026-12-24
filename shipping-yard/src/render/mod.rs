//! The renderer: geometry buffer, sun cascades, traced probes, fog volume,
//! deferred light, temporal upscaling and the final grade.
pub mod cull;
pub mod gpu;
pub mod sky;

use crate::mesh::{FVert, HVert};
use crate::world::{GVert, Inst, Kind, WATER_Y, World, YARD};
use crate::{grow, noisetex, text};
use bytemuck::{Pod, Zeroable};
use cull::{Batch, Blind, Eye, Slab, Sorter, Sun, View};
use glam::{Mat4, Vec3, Vec4, uvec3, vec3, vec4};
use gpu::{Gpu, K, Tex, assemble};
use wgpu::*;

const HDR: TextureFormat = TextureFormat::Rgba16Float;
const DEPTH: TextureFormat = TextureFormat::Depth32Float;
const GFMT: [TextureFormat; 4] = [TextureFormat::Rgba8Unorm, TextureFormat::Rgb10a2Unorm, TextureFormat::Rgba8Unorm, TextureFormat::Rg16Float];
const NEAR: f32 = 0.06;
const FOG_NEAR: f32 = 0.35;
const FOG_FAR: f32 = 78.0;
pub const HAZE: f32 = 9.0;
const PANO: (u32, u32) = (1024, 512);
const PANO_MIPS: u32 = 7;
const GI_MIN: Vec3 = vec3(-20.0, 0.0, -36.0);
const GI_CELL: f32 = 4.0 / 3.0;
const GI_DIM: glam::UVec3 = uvec3(30, 11, 48);
const BLOOM: usize = 6;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Quality {
    pub shadow: u32,
    pub taps: u32,
    pub pcss: bool,
    pub ssr: u32,
    pub ao: u32,
    pub fog: [u32; 3],
    /// Detail multiplier for foliage.
    pub detail: f32,
    pub motes: u32,
    pub rain: u32,
    pub rays: u32,
    pub stride: u32,
}

impl Quality {
    pub fn tier(n: usize) -> Self {
        match n {
            0 => Self { shadow: 1024, taps: 5, pcss: false, ssr: 9, ao: 1, fog: [96, 54, 40], detail: 0.42, motes: 260, rain: 900, rays: 24, stride: 24 },
            1 => Self { shadow: 1536, taps: 7, pcss: true, ssr: 14, ao: 1, fog: [128, 72, 52], detail: 0.70, motes: 520, rain: 2000, rays: 32, stride: 16 },
            _ => Self { shadow: 2048, taps: 10, pcss: true, ssr: 22, ao: 2, fog: [160, 90, 64], detail: 1.0, motes: 900, rain: 3600, rays: 32, stride: 8 },
        }
    }
}

/// Everything that changes from frame to frame.
#[derive(Clone, Debug)]
pub struct FrameIn {
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    /// Vertical field of view in radians.
    pub fov: f32,
    pub t: f32,
    pub dt: f32,
    /// True direction to the sun, also when it is below the horizon.
    pub sun: Vec3,
    /// Key light: the sun, or the moon at night.
    pub key: Vec3,
    pub key_col: Vec3,
    /// What hangs in the sky at `key`: 0 the sun, 1 the moon, 0.5 nothing.
    pub disc: f32,
    pub penumbra: f32,
    pub cover: f32,
    /// Direction x, direction z, strength.
    pub wind: Vec3,
    /// Density, height falloff, base height, anisotropy.
    pub fog: Vec4,
    pub wet: f32,
    pub rain: f32,
    pub night: f32,
    pub lamps: f32,
    pub lamp_col: Vec3,
    pub ambient: f32,
    pub exposure: f32,
    pub player: Vec4,
    pub touches: [Vec4; 4],
    /// Nearest walk-in container: centre x z, long axis x z | half length, half width, top, present.
    pub roof: [Vec4; 2],
    /// bloom, vignette, grain, sharpen, saturation, contrast, warmth, fade
    pub grade: [f32; 8],
    /// Drop temporal history (after a jump).
    pub cut: bool,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Frame {
    view_proj: Mat4,
    view_proj_nj: Mat4,
    prev_view_proj: Mat4,
    cascades: [Mat4; 3],
    cascade_info: [Vec4; 3],
    cam: Vec4,
    right: Vec4,
    up: Vec4,
    fwd: Vec4,
    prev_cam: Vec4,
    sun_dir: Vec4,
    sun_col: Vec4,
    sky_sun: Vec4,
    wind: Vec4,
    size: Vec4,
    out_size: Vec4,
    jitter: Vec4,
    time: Vec4,
    fog: Vec4,
    env: Vec4,
    misc: Vec4,
    gi_min: Vec4,
    gi_dim: Vec4,
    player: Vec4,
    touches: [Vec4; 4],
    roof: [Vec4; 2],
}

struct Layouts {
    frame: BindGroupLayout,
    geo: BindGroupLayout,
    view: BindGroupLayout,
    light: BindGroupLayout,
    ao: BindGroupLayout,
    blur: BindGroupLayout,
    trace: BindGroupLayout,
    copy: BindGroupLayout,
    scatter: BindGroupLayout,
    integrate: BindGroupLayout,
    sky: [BindGroupLayout; 4],
    taa: BindGroupLayout,
    one: BindGroupLayout,
    expose: BindGroupLayout,
    last: BindGroupLayout,
    fx: BindGroupLayout,
    rain: BindGroupLayout,
}

struct Pipes {
    hard: RenderPipeline,
    leaf: RenderPipeline,
    ground: RenderPipeline,
    hard_sh: RenderPipeline,
    leaf_sh: RenderPipeline,
    trans: RenderPipeline,
    multi: RenderPipeline,
    skyview: RenderPipeline,
    pano: RenderPipeline,
    mip: RenderPipeline,
    trace: ComputePipeline,
    copy: ComputePipeline,
    taa: RenderPipeline,
    down: RenderPipeline,
    up: RenderPipeline,
    expose: ComputePipeline,
    last: RenderPipeline,
    mote: RenderPipeline,
    fly: RenderPipeline,
    rain: RenderPipeline,
    splash: RenderPipeline,
}

/// Passes whose shaders depend on the quality tier.
struct Tiered {
    light: RenderPipeline,
    ao: RenderPipeline,
    blur: RenderPipeline,
    scatter: ComputePipeline,
    integrate: ComputePipeline,
}

struct Targets {
    g: [Tex; 4],
    depth: Tex,
    hdr: Tex,
    ao: Tex,
    ao_soft: Tex,
    b_ao: BindGroup,
    b_blur: BindGroup,
    b_light: [BindGroup; 2],
    b_taa: [BindGroup; 2],
    b_rain: BindGroup,
}

struct History {
    hist: [Tex; 2],
    bloom: Vec<Tex>,
    b_first: [BindGroup; 2],
    b_down: Vec<BindGroup>,
    b_expose: BindGroup,
    b_last: [BindGroup; 2],
}

struct Volumes {
    fog: Tex,
    b_scatter: [BindGroup; 2],
    b_integrate: [BindGroup; 2],
}

pub struct Renderer {
    pub gpu: Gpu,
    pub quality: Quality,
    out: (u32, u32),
    size: (u32, u32),
    l: Layouts,
    p: Pipes,
    tp: Tiered,
    frame_buf: Buffer,
    view_buf: Buffer,
    lamp_buf: Buffer,
    grade_buf: Buffer,
    gi_buf: Buffer,
    eye_buf: Buffer,
    b_frame: BindGroup,
    b_geo: BindGroup,
    b_view: BindGroup,
    b_trace: BindGroup,
    b_copy: BindGroup,
    b_sky: [BindGroup; 3],
    b_mips: Vec<BindGroup>,
    b_fx: BindGroup,
    probe_buf: Buffer,
    box_buf: Buffer,
    blob_buf: Buffer,
    insts: Buffer,
    ids: Buffer,
    ids_cap: u64,
    hv: Buffer,
    hi: Buffer,
    fv: Buffer,
    fi: Buffer,
    gv: Buffer,
    gi: Buffer,
    gn: u32,
    shadow: Texture,
    shadow_view: TextureView,
    shadow_layers: Vec<TextureView>,
    lut: [Tex; 3],
    pano_view: TextureView,
    pano_mips: Vec<TextureView>,
    probes: [Tex; 3],
    tg: Targets,
    hs: History,
    vol: Volumes,
    // frame-to-frame state
    n: u32,
    since_cut: u32,
    prev_vp: Mat4,
    prev_cam: Vec3,
    prev_jit: (f32, f32),
    prev_t: f32,
    slabs: [Slab; 3],
    cmats: [Mat4; 3],
    cinfo: [Vec4; 3],
    sky_key: (Vec3, f32, f32),
    sky_age: u32,
    luts_done: bool,
    gi_key: Vec3,
    gi_quiet: u32,
    far_age: u32,
    sorter: Sorter,
    pub stats: Stats,
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Stats {
    pub tris: u32,
    pub shadow_tris: u32,
    pub draws: u32,
    pub objs: u32,
}

fn halton(mut i: u32, b: u32) -> f32 {
    let (mut f, mut r) = (1.0, 0.0);
    while i > 0 {
        f /= b as f32;
        r += f * (i % b) as f32;
        i /= b;
    }
    r
}

/// Reverse-z infinite projection straight from the camera basis.
fn projection(e: &Eye, j: (f32, f32)) -> Mat4 {
    let row = |v: Vec3| v.extend(-v.dot(e.pos));
    let w = row(e.fwd);
    Mat4::from_cols(row(e.right) / e.tx + w * j.0, row(e.up) / e.ty + w * j.1, vec4(0.0, 0.0, 0.0, NEAR), w).transpose()
}

const V: ShaderStages = ShaderStages::VERTEX;
const FR: ShaderStages = ShaderStages::FRAGMENT;
const CO: ShaderStages = ShaderStages::COMPUTE;

impl Renderer {
    pub fn new(gpu: Gpu, world: &World, out: (u32, u32), scale: f32, format: TextureFormat, quality: Quality) -> Self {
        let vf = V | FR;
        let l = Layouts {
            frame: gpu.layout("frame", vf | CO, &[(0, K::Uni), (1, K::Samp), (2, K::Samp), (3, K::Cmp), (4, K::Tex2), (5, K::Tex2)]),
            geo: gpu.layout("geometry", vf, &[(0, K::Read), (1, K::Uni), (2, K::TexArr), (3, K::Tex2)]),
            view: gpu.layout("view", V, &[(0, K::UniDyn)]),
            light: gpu.layout(
                "light",
                FR,
                &[
                    (0, K::Tex2), (1, K::Tex2), (2, K::Tex2), (3, K::Depth), (4, K::DepthArr), (5, K::Tex3), (6, K::Tex3), (7, K::Tex3),
                    (8, K::Tex2), (9, K::Tex2), (10, K::Tex3), (11, K::Tex2), (12, K::Uni),
                ],
            ),
            ao: gpu.layout("ao", FR, &[(0, K::Depth), (1, K::Tex2)]),
            blur: gpu.layout("ao blur", FR, &[(2, K::Tex2)]),
            trace: gpu.layout(
                "trace",
                CO,
                &[(0, K::Write), (1, K::Read), (2, K::Read), (3, K::Uni), (4, K::DepthArr), (5, K::Tex2), (6, K::Tex3), (7, K::Tex3), (8, K::Tex3)],
            ),
            copy: gpu.layout("probe copy", CO, &[(0, K::Read), (1, K::Store3), (2, K::Store3), (3, K::Store3)]),
            scatter: gpu.layout("scatter", CO, &[(0, K::DepthArr), (1, K::Tex3), (2, K::Tex3), (3, K::Tex3), (4, K::Tex3), (5, K::Store3), (6, K::Uni)]),
            integrate: gpu.layout("integrate", CO, &[(0, K::Tex3), (1, K::Store3)]),
            sky: [
                gpu.layout("sky 0", FR, &[(0, K::Tex2)]),
                gpu.layout("sky 1", FR, &[(0, K::Tex2), (1, K::Tex2)]),
                gpu.layout("sky 2", FR, &[(2, K::Tex2)]),
                gpu.layout("sky mip", FR, &[(3, K::Tex2)]),
            ],
            taa: gpu.layout("taa", FR, &[(0, K::Tex2), (1, K::Tex2), (2, K::Depth), (3, K::Tex2)]),
            one: gpu.layout("one", FR, &[(0, K::Tex2)]),
            expose: gpu.layout("expose", CO, &[(0, K::Tex2), (1, K::Write)]),
            last: gpu.layout("last", FR, &[(0, K::Tex2), (2, K::Tex2), (3, K::Read), (4, K::Uni)]),
            fx: gpu.layout("fx", vf, &[(0, K::DepthArr), (1, K::Tex3), (2, K::Tex3), (3, K::Tex3)]),
            rain: gpu.layout("rain", FR, &[(0, K::Depth)]),
        };
        let p = pipes(&gpu, &l, format);
        let tp = tiered(&gpu, &l, &quality);

        // shared textures and samplers
        let (noise, grad) = noisetex::bake();
        let n = noisetex::N as u32;
        let noise = gpu.image("noise", n, n, &[&noise], TextureFormat::Rgba8Unorm, true).create_view(&Default::default());
        let grad = gpu.image("noise gradient", n, n, &[bytemuck::cast_slice(&grad)], TextureFormat::Rgba8Snorm, true).create_view(&Default::default());
        let samp = |label, mode, cmp| {
            gpu.dev.create_sampler(&SamplerDescriptor {
                label: Some(label),
                address_mode_u: mode,
                address_mode_v: mode,
                address_mode_w: mode,
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                mipmap_filter: if cmp { MipmapFilterMode::Nearest } else { MipmapFilterMode::Linear },
                compare: cmp.then_some(CompareFunction::LessEqual),
                anisotropy_clamp: if mode == AddressMode::Repeat { 4 } else { 1 },
                ..Default::default()
            })
        };
        let clamp = samp("clamp", AddressMode::ClampToEdge, false);
        let repeat = samp("repeat", AddressMode::Repeat, false);
        let compare = samp("compare", AddressMode::ClampToEdge, true);
        let uni = BufferUsages::UNIFORM;
        let sto = BufferUsages::STORAGE;
        let frame_buf = gpu.buffer("frame", size_of::<Frame>() as u64, uni);
        let b_frame = gpu.group(
            "frame",
            &l.frame,
            &[
                (0, frame_buf.as_entire_binding()),
                (1, BindingResource::Sampler(&clamp)),
                (2, BindingResource::Sampler(&repeat)),
                (3, BindingResource::Sampler(&compare)),
                (4, BindingResource::TextureView(&noise)),
                (5, BindingResource::TextureView(&grad)),
            ],
        );

        // geometry
        let bank = &world.bank;
        let insts = gpu.upload("instances", &world.insts, sto);
        let looks = gpu.upload("looks", &grow::palette(), uni);
        let liv = text::liveries();
        let liv: Vec<&[u8]> = liv.iter().map(|v| &v[..]).collect();
        let livery = gpu.image("livery", text::LW as u32, text::LH as u32, &liv, TextureFormat::R8Unorm, true);
        let livery = livery.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..Default::default() });
        let gm = &world.ground;
        let gmap = gpu.image("ground map", gm.map_size.0, gm.map_size.1, &[&gm.map], TextureFormat::Rgba8Unorm, false).create_view(&Default::default());
        let b_geo = gpu.group(
            "geometry",
            &l.geo,
            &[
                (0, insts.as_entire_binding()),
                (1, looks.as_entire_binding()),
                (2, BindingResource::TextureView(&livery)),
                (3, BindingResource::TextureView(&gmap)),
            ],
        );
        let view_buf = gpu.buffer("views", 256 * 3, uni);
        let b_view = gpu.group("view", &l.view, &[(0, BindingResource::Buffer(BufferBinding { buffer: &view_buf, offset: 0, size: BufferSize::new(64) }))]);
        let (vb, ib) = (BufferUsages::VERTEX, BufferUsages::INDEX);
        let ids_cap = (world.objs.len() as u64 * 4 + 64) * 4;

        // sun cascades
        let (shadow, shadow_view, shadow_layers) = shadow_maps(&gpu, quality.shadow);

        // sky
        let lut = [
            gpu.target("transmittance", 256, 64, HDR),
            gpu.target("multiple scattering", 32, 32, HDR),
            gpu.target("sky view", 256, 144, HDR),
        ];
        let pano = gpu.tex("panorama", [PANO.0, PANO.1, 1], PANO_MIPS, TextureDimension::D2, HDR, TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING);
        let pano_view = pano.create_view(&Default::default());
        let pano_mips: Vec<_> = (0..PANO_MIPS)
            .map(|m| pano.create_view(&TextureViewDescriptor { base_mip_level: m, mip_level_count: Some(1), ..Default::default() }))
            .collect();
        let tv = BindingResource::TextureView;
        let b_sky = [
            gpu.group("sky 0", &l.sky[0], &[(0, tv(&lut[0].v))]),
            gpu.group("sky 1", &l.sky[1], &[(0, tv(&lut[0].v)), (1, tv(&lut[1].v))]),
            gpu.group("sky 2", &l.sky[2], &[(2, tv(&lut[2].v))]),
        ];
        let b_mips = pano_mips.iter().map(|v| gpu.group("sky mip", &l.sky[3], &[(3, tv(v))])).collect();

        // light probes
        let gd = [GI_DIM.x, GI_DIM.y, GI_DIM.z];
        let probes = [gpu.volume("probes r", gd), gpu.volume("probes g", gd), gpu.volume("probes b", gd)];
        let probe_buf = gpu.buffer("probes", (GI_DIM.x * GI_DIM.y * GI_DIM.z) as u64 * 64, sto);
        let box_buf = gpu.upload("probe boxes", &world.gi_boxes, sto);
        let blob_buf = gpu.upload("probe blobs", &world.gi_blobs, sto);
        let gi_buf = gpu.buffer("probe info", 32, uni);
        let lamp_buf = gpu.buffer("lamps", 32 + 32 * 16, uni);
        let grade_buf = gpu.buffer("grade", 32, uni);
        let eye_buf = gpu.buffer("eye", 16, sto);

        let (b_trace, b_copy, b_fx) = shadow_users(&gpu, &l, &shadow_view, &pano_view, &probes, &probe_buf, &box_buf, &blob_buf, &gi_buf);
        let vol = volumes(&gpu, &l, &quality, &shadow_view, &probes, &lamp_buf);
        let hs = history(&gpu, &l, out, &eye_buf, &grade_buf);
        let size = render_size(out, scale);
        let tg = targets(&gpu, &l, size, &shadow_view, &probes, &pano_view, &vol, &hs, &lamp_buf);

        let world_slab = Slab::default();
        Self {
            quality,
            out,
            size,
            p,
            tp,
            frame_buf,
            view_buf,
            lamp_buf,
            grade_buf,
            gi_buf,
            eye_buf,
            b_frame,
            b_geo,
            b_view,
            b_trace,
            b_copy,
            b_sky,
            b_mips,
            b_fx,
            probe_buf,
            box_buf,
            blob_buf,
            insts,
            ids: gpu.buffer("instance ids", ids_cap, vb),
            ids_cap,
            hv: gpu.upload("hard vertices", &bank.hv, vb),
            hi: gpu.upload("hard indices", &bank.hi, ib),
            fv: gpu.upload("leaf vertices", &bank.fv, vb),
            fi: gpu.upload("leaf indices", &bank.fi, ib),
            gv: gpu.upload("ground vertices", &gm.v, vb),
            gi: gpu.upload("ground indices", &gm.i, ib),
            gn: gm.i.len() as u32,
            shadow,
            shadow_view,
            shadow_layers,
            lut,
            pano_view,
            pano_mips,
            probes,
            tg,
            hs,
            vol,
            l,
            gpu,
            n: 0,
            since_cut: 0,
            prev_vp: Mat4::IDENTITY,
            prev_cam: Vec3::ZERO,
            prev_jit: (0.0, 0.0),
            prev_t: 0.0,
            slabs: [world_slab; 3],
            cmats: [Mat4::IDENTITY; 3],
            cinfo: [Vec4::ONE; 3],
            sky_key: (Vec3::ZERO, -1.0, -1.0),
            sky_age: 0,
            luts_done: false,
            gi_key: Vec3::ZERO,
            gi_quiet: 0,
            far_age: 0,
            sorter: Sorter::default(),
            stats: Stats::default(),
        }
    }

    pub fn out_size(&self) -> (u32, u32) {
        self.out
    }
    pub fn render_size(&self) -> (u32, u32) {
        self.size
    }

    /// New canvas size and/or internal resolution scale.
    pub fn resize(&mut self, out: (u32, u32), scale: f32) {
        let size = render_size(out, scale);
        if out == self.out && size == self.size {
            return;
        }
        if out != self.out {
            self.out = out;
            self.hs = history(&self.gpu, &self.l, out, &self.eye_buf, &self.grade_buf);
            self.since_cut = 0;
        }
        self.size = size;
        self.tg = targets(&self.gpu, &self.l, size, &self.shadow_view, &self.probes, &self.pano_view, &self.vol, &self.hs, &self.lamp_buf);
    }

    pub fn set_quality(&mut self, q: Quality) {
        if q == self.quality {
            return;
        }
        let g = &self.gpu;
        if q.shadow != self.quality.shadow {
            (self.shadow, self.shadow_view, self.shadow_layers) = shadow_maps(g, q.shadow);
            (self.b_trace, self.b_copy, self.b_fx) =
                shadow_users(g, &self.l, &self.shadow_view, &self.pano_view, &self.probes, &self.probe_buf, &self.box_buf, &self.blob_buf, &self.gi_buf);
        }
        self.quality = q;
        self.tp = tiered(g, &self.l, &q);
        self.vol = volumes(g, &self.l, &q, &self.shadow_view, &self.probes, &self.lamp_buf);
        self.tg = targets(g, &self.l, self.size, &self.shadow_view, &self.probes, &self.pano_view, &self.vol, &self.hs, &self.lamp_buf);
        self.n = 0;
        self.since_cut = 0;
    }

    pub fn frame(&mut self, world: &World, f: &FrameIn, target: &TextureView) {
        let q = self.quality;
        if f.cut {
            self.since_cut = 0;
        }
        let (rw, rh) = self.size;
        let (ow, oh) = self.out;

        // camera
        let (sy, cy) = f.yaw.sin_cos();
        let (sp, cp) = f.pitch.sin_cos();
        let fwd = vec3(sy * cp, sp, -cy * cp);
        let right0 = vec3(cy, 0.0, sy);
        let up0 = right0.cross(fwd);
        let (sr, cr) = f.roll.sin_cos();
        let (right, up) = (right0 * cr + up0 * sr, up0 * cr - right0 * sr);
        let ty = (f.fov * 0.5).tan();
        let eye = Eye { pos: f.pos, right, up, fwd, tx: ty * ow as f32 / oh as f32, ty };
        let period = (8.0 * (ow as f32 / rw as f32).powi(2)).ceil().clamp(8.0, 32.0) as u32;
        let k = self.n % period + 1;
        let jit = ((halton(k, 2) - 0.5) * 2.0 / rw as f32, (halton(k, 3) - 0.5) * 2.0 / rh as f32);
        let vp = projection(&eye, jit);
        let vp_nj = projection(&eye, (0.0, 0.0));
        if self.since_cut == 0 {
            self.prev_vp = vp_nj;
            self.prev_cam = f.pos;
            self.prev_t = f.t;
        }

        // cascades: two follow the viewer, the third covers the whole yard
        let hist_ok = self.since_cut > 0;
        let sun_moved = self.gi_key.dot(f.key) < 0.999_98;
        // the far cascade only needs redrawing when the light moves; its texels
        // are too coarse to show the wind
        self.far_age += 1;
        let far = self.n < 3 || (sun_moved && self.far_age > 2) || self.far_age > 240;
        if far {
            self.far_age = 0;
        }
        let draw_cascade = [true, !hist_ok || sun_moved || self.n % 2 == 0, far];
        let s_right = Vec3::Y.cross(f.key).normalize_or(Vec3::X);
        let s_up = f.key.cross(s_right);
        let k2 = eye.tx * eye.tx + eye.ty * eye.ty;
        for i in 0..3 {
            if !draw_cascade[i] {
                continue;
            }
            let (c, r) = match i {
                2 => (vec3(YARD[0] + YARD[2] * 0.5, 3.0, YARD[1] + YARD[3] * 0.5), 54.0),
                _ => {
                    let far = [7.5f32, 24.0][i];
                    if k2 >= 1.0 { (f.pos + fwd * far, far * k2.sqrt()) } else { (f.pos + fwd * (far * 0.5 * (1.0 + k2)), far * 0.5 * (1.0 + k2)) }
                }
            };
            let texel = 2.0 * r / q.shadow as f32;
            let snap = |v: f32| (v / texel).floor() * texel;
            let c = s_right * snap(c.dot(s_right)) + s_up * snap(c.dot(s_up)) + f.key * c.dot(f.key);
            let back = [70.0, 90.0, 130.0][i];
            let front = r + 4.0;
            let range = back + front;
            let row = |v: Vec3, s: f32, o: f32| (v * s).extend(o - v.dot(c) * s);
            self.cmats[i] = Mat4::from_cols(row(s_right, 1.0 / r, 0.0), row(s_up, 1.0 / r, 0.0), row(-f.key, 1.0 / range, back / range), Vec4::W).transpose();
            self.cinfo[i] = vec4(texel, range, 2.0 * r, 0.0);
            self.slabs[i] = Slab { c, right: s_right, up: s_up, away: -f.key, half: r, front };
        }

        let frame = Frame {
            view_proj: vp,
            view_proj_nj: vp_nj,
            prev_view_proj: self.prev_vp,
            cascades: self.cmats,
            cascade_info: self.cinfo,
            cam: f.pos.extend(NEAR),
            right: right.extend(eye.tx),
            up: up.extend(eye.ty),
            fwd: fwd.extend(0.0),
            prev_cam: self.prev_cam.extend(0.0),
            sun_dir: f.key.extend(f.disc),
            sun_col: f.key_col.extend(f.penumbra),
            sky_sun: f.sun.extend(f.cover),
            wind: f.wind.extend(0.0),
            size: vec4(rw as f32, rh as f32, 1.0 / rw as f32, 1.0 / rh as f32),
            out_size: vec4(ow as f32, oh as f32, 1.0 / ow as f32, 1.0 / oh as f32),
            jitter: vec4(jit.0, jit.1, self.prev_jit.0, self.prev_jit.1),
            time: vec4(f.t, f.dt, self.n as f32, self.prev_t),
            fog: f.fog,
            env: vec4(f.wet, f.rain, f.night, f.lamps),
            misc: vec4(f.ambient, f.exposure, hist_ok as u32 as f32, 0.0),
            gi_min: GI_MIN.extend(GI_CELL),
            gi_dim: GI_DIM.as_vec3().extend(0.0),
            player: f.player,
            touches: f.touches,
            roof: f.roof,
        };
        let qu = &self.gpu.q;
        qu.write_buffer(&self.frame_buf, 0, bytemuck::bytes_of(&frame));
        for (i, m) in self.cmats.iter().enumerate() {
            qu.write_buffer(&self.view_buf, 256 * i as u64, bytemuck::bytes_of(m));
        }
        let mut lamps = [Vec4::ZERO; 34];
        lamps[0].x = world.lamps.len().min(32) as f32;
        lamps[1] = f.lamp_col.extend(0.0);
        for (k, p) in world.lamps.iter().take(32).enumerate() {
            lamps[k + 2] = *p;
        }
        qu.write_buffer(&self.lamp_buf, 0, bytemuck::cast_slice(&lamps));
        qu.write_buffer(&self.grade_buf, 0, bytemuck::cast_slice(&f.grade));
        let from = world.fixed.min(world.insts.len());
        qu.write_buffer(&self.insts, (from * size_of::<Inst>()) as u64, bytemuck::cast_slice(&world.insts[from..]));
        for &i in &world.moved {
            qu.write_buffer(&self.insts, (i as usize * size_of::<Inst>()) as u64, bytemuck::bytes_of(&world.insts[i as usize]));
        }

        // visibility
        let zoom = 1.0 / eye.ty.max(0.2);
        let detail = q.detail * zoom * 0.62;
        let blind = Blind::new(&eye, &world.blinds);
        let mut ids = Vec::with_capacity(world.objs.len() * 2);
        let mut lists: [Vec<Batch>; 4] = Default::default();
        let defs = &world.bank.defs;
        self.sorter.gather(&world.objs, defs, &eye, View::Eye(&blind), detail, &mut ids, &mut lists[3]);
        // room for the view to turn until the second map is drawn again
        let wide = Eye { tx: eye.tx + 0.12, ty: eye.ty + 0.12, ..eye };
        for i in 0..3 {
            if draw_cascade[i] {
                let sun = Sun {
                    slab: &self.slabs[i],
                    detail: [0.62, 0.34, 0.0][i],
                    least: [(0.05, 0.0), (0.16, 0.16), (0.62, 0.85)][i],
                    in_view: i < 2, // the light probes look all around the far one
                };
                self.sorter.gather(&world.objs, defs, &wide, View::Sun(sun), detail, &mut ids, &mut lists[i]);
            }
        }
        let need = ids.len() as u64 * 4;
        if need > self.ids_cap {
            self.ids_cap = need * 3 / 2;
            self.ids = self.gpu.buffer("instance ids", self.ids_cap, BufferUsages::VERTEX);
        }
        qu.write_buffer(&self.ids, 0, bytemuck::cast_slice(&ids));
        let count = |l: &[Batch]| l.iter().map(|b| defs[b.mesh as usize].lods[b.lod as usize].count / 3 * b.count).sum::<u32>();
        self.stats = Stats {
            tris: count(&lists[3]),
            shadow_tris: (0..3).map(|i| count(&lists[i])).sum(),
            draws: lists.iter().map(|l| l.len() as u32).sum(),
            objs: lists[3].iter().map(|b| b.count).sum(),
        };

        let mut enc = self.gpu.dev.create_command_encoder(&CommandEncoderDescriptor { label: Some("frame") });

        // --- sky
        let key = (f.sun, f.cover, f.rain);
        self.sky_age += 1;
        if !self.luts_done {
            self.quad(&mut enc, "transmittance", &self.lut[0].v, &self.p.trans, None);
            self.quad(&mut enc, "multiple scattering", &self.lut[1].v, &self.p.multi, Some(&self.b_sky[0]));
            self.luts_done = true;
        }
        let stale = self.sky_key.0.dot(key.0) < 0.999_999 || (self.sky_key.1 - key.1).abs() > 0.004 || (self.sky_key.2 - key.2).abs() > 0.004;
        if stale || self.sky_age > 10 {
            self.sky_key = key;
            self.sky_age = 0;
            self.quad(&mut enc, "sky view", &self.lut[2].v, &self.p.skyview, Some(&self.b_sky[1]));
            self.quad(&mut enc, "panorama", &self.pano_mips[0], &self.p.pano, Some(&self.b_sky[2]));
            for m in 1..PANO_MIPS as usize {
                self.quad(&mut enc, "panorama mip", &self.pano_mips[m], &self.p.mip, Some(&self.b_mips[m - 1]));
            }
        }

        // --- sun shadows
        for i in 0..3 {
            if !draw_cascade[i] {
                continue;
            }
            let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
                label: Some("sun shadow"),
                color_attachments: &[],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &self.shadow_layers[i],
                    depth_ops: Some(Operations { load: LoadOp::Clear(1.0), store: StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.b_frame, &[]);
            pass.set_bind_group(1, &self.b_geo, &[]);
            pass.set_bind_group(2, &self.b_view, &[256 * i as u32]);
            pass.set_pipeline(&self.p.hard_sh);
            self.draw(&mut pass, Kind::Hard, world, &lists[i]);
            pass.set_pipeline(&self.p.leaf_sh);
            self.draw(&mut pass, Kind::Leaf, world, &lists[i]);
        }

        // --- light probes
        let total = GI_DIM.x * GI_DIM.y * GI_DIM.z;
        if sun_moved {
            self.gi_key = f.key;
            self.gi_quiet = 0;
        } else {
            self.gi_quiet += 1;
        }
        let (stride, rays) = if self.n < 6 { (2, 48) } else { (q.stride, q.rays) };
        let hist = if self.n < 8 { 6 } else if self.gi_quiet < 40 { 5 } else { 28 };
        // step through probes in a scattered order
        let offset = (self.n * 5) % stride;
        let info = [world.gi_boxes.len() as u32, world.gi_blobs.len() as u32, total, rays, stride, offset, hist, 0];
        self.gpu.q.write_buffer(&self.gi_buf, 0, bytemuck::cast_slice(&info));
        {
            let mut pass = enc.begin_compute_pass(&ComputePassDescriptor { label: Some("probes"), timestamp_writes: None });
            pass.set_bind_group(0, &self.b_frame, &[]);
            pass.set_pipeline(&self.p.trace);
            pass.set_bind_group(1, &self.b_trace, &[]);
            pass.dispatch_workgroups(total.div_ceil(stride).div_ceil(16), 1, 1);
        }
        {
            let mut pass = enc.begin_compute_pass(&ComputePassDescriptor { label: Some("probe copy"), timestamp_writes: None });
            pass.set_bind_group(0, &self.b_frame, &[]);
            pass.set_pipeline(&self.p.copy);
            pass.set_bind_group(1, &self.b_copy, &[]);
            pass.dispatch_workgroups(GI_DIM.x.div_ceil(4), GI_DIM.y.div_ceil(4), GI_DIM.z.div_ceil(4));
        }

        // --- geometry
        {
            let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
                label: Some("geometry"),
                color_attachments: &[Some(clear(&self.tg.g[0].v)), Some(clear(&self.tg.g[1].v)), Some(clear(&self.tg.g[2].v)), Some(clear(&self.tg.g[3].v))],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &self.tg.depth.v,
                    depth_ops: Some(Operations { load: LoadOp::Clear(0.0), store: StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.b_frame, &[]);
            pass.set_bind_group(1, &self.b_geo, &[]);
            pass.set_pipeline(&self.p.hard);
            self.draw(&mut pass, Kind::Hard, world, &lists[3]);
            pass.set_pipeline(&self.p.leaf);
            self.draw(&mut pass, Kind::Leaf, world, &lists[3]);
            pass.set_pipeline(&self.p.ground);
            self.draw_ground(&mut pass);
        }

        // --- ambient occlusion
        self.quad(&mut enc, "ao", &self.tg.ao.v, &self.tp.ao, Some(&self.tg.b_ao));
        self.quad(&mut enc, "ao blur", &self.tg.ao_soft.v, &self.tp.blur, Some(&self.tg.b_blur));

        // --- fog
        let a = (self.n % 2) as usize;
        {
            let d = q.fog;
            let mut pass = enc.begin_compute_pass(&ComputePassDescriptor { label: Some("fog"), timestamp_writes: None });
            pass.set_bind_group(0, &self.b_frame, &[]);
            pass.set_pipeline(&self.tp.scatter);
            pass.set_bind_group(1, &self.vol.b_scatter[a], &[]);
            pass.dispatch_workgroups(d[0].div_ceil(4), d[1].div_ceil(4), d[2].div_ceil(4));
            pass.set_pipeline(&self.tp.integrate);
            pass.set_bind_group(1, &self.vol.b_integrate[a], &[]);
            pass.dispatch_workgroups(d[0].div_ceil(8), d[1].div_ceil(8), 1);
        }

        // --- light, then particles on top
        self.quad(&mut enc, "light", &self.tg.hdr.v, &self.tp.light, Some(&self.tg.b_light[a]));
        {
            let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
                label: Some("particles"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &self.tg.hdr.v,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations { load: LoadOp::Load, store: StoreOp::Store },
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment { view: &self.tg.depth.v, depth_ops: None, stencil_ops: None }),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.b_frame, &[]);
            pass.set_bind_group(1, &self.b_fx, &[]);
            if f.rain < 0.95 {
                pass.set_pipeline(&self.p.mote);
                pass.draw(0..6, 0..q.motes);
            }
            if f.night > 0.25 && f.rain < 0.95 {
                pass.set_pipeline(&self.p.fly);
                pass.draw(0..6, 0..70);
            }
        }

        // --- resolve and grade; history[a] is written, history[1 - a] read
        self.quad(&mut enc, "temporal", &self.hs.hist[a].v, &self.p.taa, Some(&self.tg.b_taa[a]));
        self.quad(&mut enc, "bloom down", &self.hs.bloom[0].v, &self.p.down, Some(&self.hs.b_first[a]));
        for i in 1..self.hs.bloom.len() {
            self.quad(&mut enc, "bloom down", &self.hs.bloom[i].v, &self.p.down, Some(&self.hs.b_down[i - 1]));
        }
        {
            let mut pass = enc.begin_compute_pass(&ComputePassDescriptor { label: Some("exposure"), timestamp_writes: None });
            pass.set_bind_group(0, &self.b_frame, &[]);
            pass.set_pipeline(&self.p.expose);
            pass.set_bind_group(1, &self.hs.b_expose, &[]);
            pass.dispatch_workgroups(1, 1, 1);
        }
        for i in (1..self.hs.bloom.len()).rev() {
            let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
                label: Some("bloom up"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &self.hs.bloom[i - 1].v,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations { load: LoadOp::Load, store: StoreOp::Store },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.p.up);
            pass.set_blend_constant(Color { r: 0.62, g: 0.62, b: 0.62, a: 0.62 });
            pass.set_bind_group(0, &self.b_frame, &[]);
            pass.set_bind_group(1, &self.hs.b_down[i], &[]);
            pass.draw(0..3, 0..1);
        }
        self.quad(&mut enc, "grade", target, &self.p.last, Some(&self.hs.b_last[a]));
        if f.rain > 0.01 {
            let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
                label: Some("rain"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations { load: LoadOp::Load, store: StoreOp::Store },
                })],
                ..Default::default()
            });
            pass.set_bind_group(0, &self.b_frame, &[]);
            pass.set_bind_group(1, &self.tg.b_rain, &[]);
            pass.set_pipeline(&self.p.splash);
            pass.draw(0..6, 0..q.rain / 3);
            pass.set_pipeline(&self.p.rain);
            pass.draw(0..6, 0..q.rain);
        }
        self.gpu.q.submit([enc.finish()]);

        self.prev_vp = vp_nj;
        self.prev_cam = f.pos;
        self.prev_jit = jit;
        self.prev_t = f.t;
        self.n += 1;
        self.since_cut += 1;
    }

    fn quad(&self, enc: &mut CommandEncoder, label: &str, view: &TextureView, pipe: &RenderPipeline, group: Option<&BindGroup>) {
        let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
            label: Some(label),
            color_attachments: &[Some(RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: Operations { load: LoadOp::Clear(Color::TRANSPARENT), store: StoreOp::Store },
            })],
            ..Default::default()
        });
        pass.set_pipeline(pipe);
        pass.set_bind_group(0, &self.b_frame, &[]);
        if let Some(g) = group {
            pass.set_bind_group(1, g, &[]);
        }
        pass.draw(0..3, 0..1);
    }

    fn draw(&self, pass: &mut RenderPass, kind: Kind, world: &World, list: &[Batch]) {
        let (v, i) = match kind {
            Kind::Hard => (&self.hv, &self.hi),
            Kind::Leaf => (&self.fv, &self.fi),
        };
        pass.set_vertex_buffer(0, v.slice(..));
        pass.set_vertex_buffer(1, self.ids.slice(..));
        pass.set_index_buffer(i.slice(..), IndexFormat::Uint32);
        for b in list.iter().filter(|b| b.kind == kind) {
            let l = &world.bank.defs[b.mesh as usize].lods[b.lod as usize];
            pass.draw_indexed(l.first..l.first + l.count, l.base, b.first..b.first + b.count);
        }
    }

    fn draw_ground(&self, pass: &mut RenderPass) {
        pass.set_vertex_buffer(0, self.gv.slice(..));
        pass.set_index_buffer(self.gi.slice(..), IndexFormat::Uint32);
        pass.draw_indexed(0..self.gn, 0, 0..1);
    }
}

fn clear(view: &TextureView) -> RenderPassColorAttachment<'_> {
    RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Clear(Color::TRANSPARENT), store: StoreOp::Store } }
}

fn render_size(out: (u32, u32), scale: f32) -> (u32, u32) {
    let f = |v: u32| ((v as f32 * scale / 2.0).round() as u32 * 2).max(16);
    (f(out.0), f(out.1))
}

fn shadow_maps(gpu: &Gpu, n: u32) -> (Texture, TextureView, Vec<TextureView>) {
    let t = gpu.tex("sun shadow", [n, n, 3], 1, TextureDimension::D2, DEPTH, TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING);
    let v = t.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..Default::default() });
    let layers = (0..3)
        .map(|i| t.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2), base_array_layer: i, array_layer_count: Some(1), ..Default::default() }))
        .collect();
    (t, v, layers)
}

#[allow(clippy::too_many_arguments)]
fn shadow_users(gpu: &Gpu, l: &Layouts, sh: &TextureView, pano: &TextureView, pr: &[Tex; 3], probes: &Buffer, boxes: &Buffer, blobs: &Buffer, info: &Buffer) -> (BindGroup, BindGroup, BindGroup) {
    let tv = BindingResource::TextureView;
    (
        gpu.group(
            "trace",
            &l.trace,
            &[
                (0, probes.as_entire_binding()),
                (1, boxes.as_entire_binding()),
                (2, blobs.as_entire_binding()),
                (3, info.as_entire_binding()),
                (4, tv(sh)),
                (5, tv(pano)),
                (6, tv(&pr[0].v)),
                (7, tv(&pr[1].v)),
                (8, tv(&pr[2].v)),
            ],
        ),
        gpu.group("probe copy", &l.copy, &[(0, probes.as_entire_binding()), (1, tv(&pr[0].v)), (2, tv(&pr[1].v)), (3, tv(&pr[2].v))]),
        gpu.group("fx", &l.fx, &[(0, tv(sh)), (1, tv(&pr[0].v)), (2, tv(&pr[1].v)), (3, tv(&pr[2].v))]),
    )
}

fn volumes(gpu: &Gpu, l: &Layouts, q: &Quality, sh: &TextureView, pr: &[Tex; 3], lamps: &Buffer) -> Volumes {
    let scatter = [gpu.volume("scatter a", q.fog), gpu.volume("scatter b", q.fog)];
    let fog = gpu.volume("fog", q.fog);
    let tv = BindingResource::TextureView;
    let b_scatter = [0, 1].map(|a: usize| {
        gpu.group(
            "scatter",
            &l.scatter,
            &[
                (0, tv(sh)),
                (1, tv(&pr[0].v)),
                (2, tv(&pr[1].v)),
                (3, tv(&pr[2].v)),
                (4, tv(&scatter[1 - a].v)),
                (5, tv(&scatter[a].v)),
                (6, lamps.as_entire_binding()),
            ],
        )
    });
    let b_integrate = [0, 1].map(|a: usize| gpu.group("integrate", &l.integrate, &[(0, tv(&scatter[a].v)), (1, tv(&fog.v))]));
    Volumes { fog, b_scatter, b_integrate }
}

fn history(gpu: &Gpu, l: &Layouts, out: (u32, u32), eye: &Buffer, grade: &Buffer) -> History {
    let hist = [gpu.target("history a", out.0, out.1, HDR), gpu.target("history b", out.0, out.1, HDR)];
    let bloom: Vec<Tex> = (0..BLOOM)
        .map(|i| (((out.0 >> (i + 1)).max(1)), ((out.1 >> (i + 1)).max(1))))
        .take_while(|s| s.0 > 3 && s.1 > 3)
        .map(|(w, h)| gpu.target("bloom", w, h, HDR))
        .collect();
    let tv = BindingResource::TextureView;
    let one = |v| gpu.group("one", &l.one, &[(0, tv(v))]);
    let b_first = [one(&hist[0].v), one(&hist[1].v)];
    let b_down = bloom.iter().map(|b| one(&b.v)).collect();
    let small = &bloom[3.min(bloom.len() - 1)].v;
    let b_expose = gpu.group("expose", &l.expose, &[(0, tv(small)), (1, eye.as_entire_binding())]);
    let b_last = [0, 1].map(|a: usize| gpu.group("last", &l.last, &[(0, tv(&hist[a].v)), (2, tv(&bloom[0].v)), (3, eye.as_entire_binding()), (4, grade.as_entire_binding())]));
    History { hist, bloom, b_first, b_down, b_expose, b_last }
}

#[allow(clippy::too_many_arguments)]
fn targets(gpu: &Gpu, l: &Layouts, s: (u32, u32), sh: &TextureView, pr: &[Tex; 3], pano: &TextureView, vol: &Volumes, hs: &History, lamps: &Buffer) -> Targets {
    let (w, h) = s;
    let g = [0, 1, 2, 3].map(|k: usize| gpu.target(["albedo", "normal", "material", "velocity"][k], w, h, GFMT[k]));
    let depth = gpu.target("depth", w, h, DEPTH);
    let hdr = gpu.target("lit", w, h, HDR);
    let (hw, hh) = (w.div_ceil(2), h.div_ceil(2));
    let ao = gpu.target("ao", hw, hh, TextureFormat::Rg16Float);
    let ao_soft = gpu.target("ao soft", hw, hh, TextureFormat::Rg16Float);
    let tv = BindingResource::TextureView;
    let b_ao = gpu.group("ao", &l.ao, &[(0, tv(&depth.v)), (1, tv(&g[1].v))]);
    let b_blur = gpu.group("ao blur", &l.blur, &[(2, tv(&ao.v))]);
    let b_light = [0, 1].map(|a: usize| {
        gpu.group(
            "light",
            &l.light,
            &[
                (0, tv(&g[0].v)),
                (1, tv(&g[1].v)),
                (2, tv(&g[2].v)),
                (3, tv(&depth.v)),
                (4, tv(sh)),
                (5, tv(&pr[0].v)),
                (6, tv(&pr[1].v)),
                (7, tv(&pr[2].v)),
                (8, tv(&ao_soft.v)),
                (9, tv(pano)),
                (10, tv(&vol.fog.v)),
                (11, tv(&hs.hist[1 - a].v)),
                (12, lamps.as_entire_binding()),
            ],
        )
    });
    let b_taa = [0, 1].map(|a: usize| gpu.group("taa", &l.taa, &[(0, tv(&hdr.v)), (1, tv(&g[3].v)), (2, tv(&depth.v)), (3, tv(&hs.hist[1 - a].v))]));
    let b_rain = gpu.group("rain", &l.rain, &[(0, tv(&depth.v))]);
    Targets { g, depth, hdr, ao, ao_soft, b_ao, b_blur, b_light, b_taa, b_rain }
}

/// Constants every shader sees.
fn consts(q: Option<&Quality>) -> String {
    let mut s = format!(
        "const WATER_Y: f32 = {WATER_Y:?};\nconst YARD_MIN: vec2f = vec2f({:?}, {:?});\nconst YARD_SIZE: vec2f = vec2f({:?}, {:?});\n\
         const FOG_NEAR: f32 = {FOG_NEAR:?};\nconst FOG_FAR: f32 = {FOG_FAR:?};\nconst HAZE: f32 = {HAZE:?};\nconst GROUND_ALB: vec3f = vec3f(0.17, 0.125, 0.085);\n",
        YARD[0], YARD[1], YARD[2], YARD[3]
    );
    let (t, r, a) = q.map_or((6, 12, 1), |q| (q.taps, q.ssr, q.ao));
    s += &format!("const SHADOW_TAPS: i32 = {t};\nconst SSR_STEPS: i32 = {r};\nconst AO_SLICES: i32 = {a};\n");
    s
}

fn tiered(gpu: &Gpu, l: &Layouts, q: &Quality) -> Tiered {
    let c = consts(Some(q));
    let mut flags = vec![];
    if q.pcss {
        flags.push("PCSS");
    }
    if q.ssr > 0 {
        flags.push("SSR");
    }
    let light = gpu.shader("light", assemble(&["common", "light"], &c, &flags));
    let ao = gpu.shader("ao", assemble(&["common", "ao"], &c, &flags));
    let fog = gpu.shader("fog", assemble(&["common", "fog"], &c, &flags));
    Tiered {
        light: gpu.full("light", &light, "fs_main", &[&l.frame, &l.light], HDR, None),
        ao: gpu.full("ao", &ao, "fs_ao", &[&l.frame, &l.ao], TextureFormat::Rg16Float, None),
        blur: gpu.full("ao blur", &ao, "fs_blur", &[&l.frame, &l.blur], TextureFormat::Rg16Float, None),
        scatter: gpu.compute("scatter", &fog, "cs_scatter", &[&l.frame, &l.scatter]),
        integrate: gpu.compute("integrate", &fog, "cs_integrate", &[&l.frame, &l.integrate]),
    }
}

fn pipes(gpu: &Gpu, l: &Layouts, format: TextureFormat) -> Pipes {
    let c = consts(None);
    let sh = |n: &str, parts: &[&str]| gpu.shader(n, assemble(parts, &c, &[]));
    let geo = |n: &'static str| sh(n, &["common", "geom", n]);
    let (hard, leaf, ground) = (geo("hard"), geo("foliage"), geo("ground"));

    let at = |k: &[(u32, u64, VertexFormat)]| k.iter().map(|&(shader_location, offset, format)| VertexAttribute { shader_location, offset, format }).collect::<Vec<_>>();
    use VertexFormat::*;
    let ha = at(&[(0, 0, Float32x3), (1, 12, Snorm8x4), (2, 16, Float32x2), (3, 24, Uint8x4)]);
    let fa = at(&[(0, 0, Float32x3), (1, 12, Snorm8x4), (2, 16, Unorm16x2), (3, 20, Unorm8x4), (4, 24, Uint8x4)]);
    let ga = at(&[(0, 0, Float32x3), (1, 12, Snorm8x4)]);
    let hid = at(&[(4, 0, Uint32)]);
    let fid = at(&[(5, 0, Uint32)]);
    fn vbl(stride: usize, a: &[VertexAttribute], step_mode: VertexStepMode) -> Option<VertexBufferLayout<'_>> {
        Some(VertexBufferLayout { array_stride: stride as u64, step_mode, attributes: a })
    }
    let hb = [vbl(size_of::<HVert>(), &ha, VertexStepMode::Vertex), vbl(4, &hid, VertexStepMode::Instance)];
    let fb = [vbl(size_of::<FVert>(), &fa, VertexStepMode::Vertex), vbl(4, &fid, VertexStepMode::Instance)];
    let gb = [vbl(size_of::<GVert>(), &ga, VertexStepMode::Vertex)];

    let lay = gpu.pipe_layout(&[&l.frame, &l.geo]);
    let lay_sh = gpu.pipe_layout(&[&l.frame, &l.geo, &l.view]);
    let solid = |label: &str, m: &ShaderModule, b: &[Option<VertexBufferLayout>]| {
        gpu.dev.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&lay),
            vertex: VertexState { module: m, entry_point: Some("vs_main"), compilation_options: Default::default(), buffers: b },
            primitive: PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil: Some(DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(true),
                depth_compare: Some(CompareFunction::Greater),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(FragmentState {
                module: m,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &GFMT.map(|format| Some(ColorTargetState { format, blend: None, write_mask: ColorWrites::ALL })),
            }),
            multiview_mask: None,
            cache: None,
        })
    };
    let caster = |label: &str, m: &ShaderModule, b: &[Option<VertexBufferLayout>]| {
        gpu.dev.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&lay_sh),
            vertex: VertexState { module: m, entry_point: Some("vs_shadow"), compilation_options: Default::default(), buffers: b },
            primitive: PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil: Some(DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(true),
                depth_compare: Some(CompareFunction::Less),
                stencil: Default::default(),
                bias: DepthBiasState { constant: 0, slope_scale: 1.6, clamp: 0.004 },
            }),
            multisample: Default::default(),
            fragment: None,
            multiview_mask: None,
            cache: None,
        })
    };

    let sky = sh("sky", &["common", "sky"]);
    let gi = sh("probes", &["common", "gi"]);
    let gic = sh("probe copy", &["common", "gi_copy"]);
    let taa = sh("temporal", &["common", "taa"]);
    let post = sh("post", &["common", "post"]);
    let fx = sh("particles", &["common", "fx"]);
    let add = BlendState {
        color: BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
        alpha: BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
    };
    let lerp = {
        let c = BlendComponent { src_factor: BlendFactor::Constant, dst_factor: BlendFactor::OneMinusConstant, operation: BlendOperation::Add };
        BlendState { color: c, alpha: c }
    };
    let lay_fx = gpu.pipe_layout(&[&l.frame, &l.fx]);
    let part = |label: &str, vs: &str, fs: &str| {
        gpu.dev.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&lay_fx),
            vertex: VertexState { module: &fx, entry_point: Some(vs), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(),
            depth_stencil: Some(DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(false),
                depth_compare: Some(CompareFunction::Greater),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(FragmentState {
                module: &fx,
                entry_point: Some(fs),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState { format: HDR, blend: Some(add), write_mask: ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        })
    };
    let lay_rain = gpu.pipe_layout(&[&l.frame, &l.rain]);
    let wet = |label: &str, vs: &str, fs: &str| {
        gpu.dev.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&lay_rain),
            vertex: VertexState { module: &fx, entry_point: Some(vs), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(FragmentState {
                module: &fx,
                entry_point: Some(fs),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState { format, blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        })
    };
    let f = &l.frame;
    Pipes {
        hard: solid("hard", &hard, &hb),
        leaf: solid("foliage", &leaf, &fb),
        ground: solid("ground", &ground, &gb),
        hard_sh: caster("hard shadow", &hard, &hb),
        leaf_sh: caster("foliage shadow", &leaf, &fb),
        trans: gpu.full("transmittance", &sky, "fs_trans", &[f], HDR, None),
        multi: gpu.full("multiple scattering", &sky, "fs_multi", &[f, &l.sky[0]], HDR, None),
        skyview: gpu.full("sky view", &sky, "fs_skyview", &[f, &l.sky[1]], HDR, None),
        pano: gpu.full("panorama", &sky, "fs_pano", &[f, &l.sky[2]], HDR, None),
        mip: gpu.full("panorama mip", &sky, "fs_mip", &[f, &l.sky[3]], HDR, None),
        trace: gpu.compute("probe trace", &gi, "cs_trace", &[f, &l.trace]),
        copy: gpu.compute("probe copy", &gic, "cs_copy", &[f, &l.copy]),
        taa: gpu.full("temporal", &taa, "fs_main", &[f, &l.taa], HDR, None),
        down: gpu.full("bloom down", &post, "fs_down", &[f, &l.one], HDR, None),
        up: gpu.full("bloom up", &post, "fs_up", &[f, &l.one], HDR, Some(lerp)),
        expose: gpu.compute("exposure", &post, "cs_expose", &[f, &l.expose]),
        last: gpu.full("grade", &post, "fs_final", &[f, &l.last], format, None),
        mote: part("motes", "vs_mote", "fs_dot"),
        fly: part("fireflies", "vs_fly", "fs_dot"),
        rain: wet("rain", "vs_rain", "fs_streak"),
        splash: wet("splashes", "vs_splash", "fs_splash"),
    }
}

const _: () = assert!(size_of::<Inst>() == 96);

//! The renderer: geometry buffer, sun cascades, traced probes, fog volume,
//! deferred light, temporal upscaling and the final grade.
pub mod cull;
pub mod gpu;
mod pipes;
pub mod sky;
mod targets;

use crate::util::basis;
use crate::world::{GiBox, Indices, Inst, Kind, World, YARD};
use crate::{grow, noisetex, text};
use bytemuck::{Pod, Zeroable};
use cull::{Batch, Blind, Eye, Patch, Slab, Sorter, Sun, View, patches};
use glam::{Mat4, Vec3, Vec4, uvec3, vec3, vec4};
use gpu::{Gpu, Tex};
use pipes::{Layouts, Pipes, Tiered};
use std::ops::Range;
use targets::{Fog, Full, Groups, Inner, Maps};
use wgpu::*;

const HDR: TextureFormat = TextureFormat::Rgba16Float;
const DEPTH: TextureFormat = TextureFormat::Depth32Float;
/// A millimetre or three over the depth of a sun map, well inside its bias.
const SHADOW: TextureFormat = TextureFormat::Depth16Unorm;
const GFMT: [TextureFormat; 4] =
    [TextureFormat::Rgba8Unorm, TextureFormat::Rgb10a2Unorm, TextureFormat::Rgba8Unorm, TextureFormat::Rg16Float];
const NEAR: f32 = 0.06;
const FOG_NEAR: f32 = 0.35;
const FOG_FAR: f32 = 78.0;
pub const HAZE: f32 = 9.0;
const PANO: (u32, u32) = (1024, 512);
const PANO_MIPS: u32 = 7;
const GI_MIN: Vec3 = vec3(-20.0, 0.0, -36.0);
const GI_CELL: f32 = 4.0 / 3.0;
const GI_DIM: glam::UVec3 = uvec3(30, 11, 48);
/// Turns each light probe takes at a quick pace after a change of light, and
/// turns after which it has seen enough and only keeps watch.
const GI_QUICK: u32 = 12;
const GI_DONE: u32 = 40;
/// Most string lights the shaders have room for.
const LAMPS: usize = 32;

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
    /// Layers of rain rings on open water.
    pub rings: u32,
}

impl Quality {
    #[rustfmt::skip] // rows to compare
    pub fn tier(n: usize) -> Self {
        match n {
            0 => Self { shadow: 1024, taps: 5, pcss: false, ssr: 9, ao: 1, fog: [96, 54, 40], detail: 0.42, motes: 260, rain: 900, rays: 24, stride: 24, rings: 2 },
            1 => Self { shadow: 1536, taps: 7, pcss: true, ssr: 14, ao: 1, fog: [128, 72, 52], detail: 0.70, motes: 520, rain: 2000, rays: 32, stride: 16, rings: 3 },
            _ => Self { shadow: 2048, taps: 10, pcss: true, ssr: 22, ao: 2, fog: [160, 90, 64], detail: 1.0, motes: 900, rain: 3600, rays: 32, stride: 8, rings: 3 },
        }
    }
}

/// Everything that changes from frame to frame.
#[derive(Clone, Debug)]
pub struct FrameIn {
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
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
    /// Direction x, direction z, strength, and how far it has carried things so far.
    pub wind: Vec4,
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
    /// Open containers near by, two entries each: centre x z, axis toward the doors x z |
    /// half length, half width, top, how much of its own light it gets.
    pub open: [Vec4; 8],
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
    open: [Vec4; 8],
}

/// Buffers and textures that last as long as the renderer.
struct Stock {
    frame: Buffer,
    views: Buffer,
    lamps: Buffer,
    grade: Buffer,
    eye: Buffer,
    probe_info: Buffer,
    probes: Buffer,
    /// Boxes for the light probes, and how many of them are there already.
    boxes: (Buffer, usize),
    blobs: Buffer,
    probe_tex: [Tex; 3],
    /// Transmittance, multiple scattering, sky view.
    lut: [Tex; 3],
    pano: TextureView,
    pano_mips: Vec<TextureView>,
    insts: Buffer,
    ids: Buffer,
    /// Vertices, short and long indices by `Kind`, then those of the ground.
    mesh: [(Buffer, [Buffer; 2]); 2],
    ground: (Buffer, Buffer, Vec<Patch>),
}

/// Layouts and pipelines. A browser compiles them on the side: made before the
/// world is built, they are ready once it stands.
pub struct Shaders {
    l: Layouts,
    p: Pipes,
    tp: Tiered,
    quality: Quality,
}

impl Shaders {
    pub fn new(gpu: &Gpu, format: TextureFormat, quality: Quality) -> Self {
        let l = Layouts::new(gpu);
        Self { p: Pipes::new(gpu, &l, format), tp: Tiered::new(gpu, &l, &quality), l, quality }
    }
}

pub struct Renderer {
    pub gpu: Gpu,
    pub quality: Quality,
    /// Whether Apple's MetalFX puts the frames together, where it can, and what does so for this size.
    metalfx: bool,
    scaler: Option<metalfx::Temporal>,
    /// How far beside the middle of its pixels this frame is taken: in both directions, the picture reaching from -1 to 1.
    jitter: (f32, f32),
    out: (u32, u32),
    size: (u32, u32),
    /// Canvas and internal size to take on with the next frame.
    want: ((u32, u32), (u32, u32)),
    /// The size of the window or page, which the finished picture may fall short of.
    canvas: (u32, u32),
    l: Layouts,
    p: Pipes,
    tp: Tiered,
    s: Stock,
    maps: Maps,
    fog: Fog,
    full: Full,
    inner: Inner,
    b: Groups,
    b_frame: BindGroup,
    b_geo: BindGroup,
    b_view: BindGroup,
    b_copy: BindGroup,
    b_sky: [BindGroup; 3],
    b_mips: Vec<BindGroup>,
    // frame-to-frame state
    n: u32,
    since_cut: u32,
    /// Last frame's fog can be blended in.
    fog_ok: bool,
    prev_vp: Mat4,
    prev_t: f32,
    slabs: [Slab; 3],
    cmats: [Mat4; 3],
    cinfo: [Vec4; 3],
    drawn: [Drawn; 3],
    /// A door has moved since the far cascade was drawn.
    ajar: bool,
    /// Sun, cloud cover and rain in the panorama, and frames since it was drawn.
    sky_key: (Vec3, f32, f32),
    sky_age: u32,
    /// Key light, its colour and the rain the probes are learning, and frames
    /// since any of it changed.
    gi_key: (Vec3, Vec3, f32),
    gi_quiet: u32,
    /// Frame of the last jump to another light. What a probe learned before it is dropped.
    gi_from: u32,
    sorter: Sorter,
    ids: Vec<u32>,
    /// What to draw into each cascade, and into the picture.
    lists: [Vec<Batch>; 4],
    /// Runs of ground indices in the picture.
    soil: Vec<Range<u32>>,
    pub stats: Stats,
}

/// From where and for which light a sun cascade was last drawn, frames ago.
#[derive(Clone, Copy)]
struct Drawn {
    pos: Vec3,
    fwd: Vec3,
    key: Vec3,
    age: u32,
}
const NEVER: Drawn = Drawn { pos: Vec3::ZERO, fwd: Vec3::ZERO, key: Vec3::ZERO, age: 99 };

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

impl Renderer {
    pub fn new(gpu: Gpu, world: &World, out: (u32, u32), scale: f32, format: TextureFormat, quality: Quality) -> Self {
        let made = Shaders::new(&gpu, format, quality);
        Self::with(made, gpu, world, out, scale)
    }

    pub fn with(Shaders { l, p, tp, quality }: Shaders, gpu: Gpu, world: &World, out: (u32, u32), scale: f32) -> Self {
        let uni = BufferUsages::UNIFORM;
        let sto = BufferUsages::STORAGE;
        let (vb, ib) = (BufferUsages::VERTEX, BufferUsages::INDEX);
        let tv = BindingResource::TextureView;

        // noise and samplers
        let (noise, grad) = noisetex::bake();
        let n = noisetex::N as u32;
        let noise =
            gpu.image("noise", n, n, &[&noise], TextureFormat::Rgba8Unorm, true).create_view(&Default::default());
        let grad = gpu
            .image("noise gradient", n, n, &[bytemuck::cast_slice(&grad)], TextureFormat::Rgba8Snorm, true)
            .create_view(&Default::default());
        let samp = |label, u, v, cmp: bool| {
            gpu.dev.create_sampler(&SamplerDescriptor {
                label: Some(label),
                address_mode_u: u,
                address_mode_v: v,
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                mipmap_filter: if cmp { MipmapFilterMode::Nearest } else { MipmapFilterMode::Linear },
                compare: cmp.then_some(CompareFunction::LessEqual),
                anisotropy_clamp: if v == AddressMode::Repeat { 4 } else { 1 },
                ..Default::default()
            })
        };
        let (edge, wrap) = (AddressMode::ClampToEdge, AddressMode::Repeat);
        let frame = gpu.buffer("frame", size_of::<Frame>() as u64, uni);
        let b_frame = gpu.group(
            "frame",
            &l.frame,
            &[
                (0, frame.as_entire_binding()),
                (1, BindingResource::Sampler(&samp("clamp", edge, edge, false))),
                (2, BindingResource::Sampler(&samp("repeat", wrap, wrap, false))),
                (3, BindingResource::Sampler(&samp("compare", edge, edge, true))),
                (4, tv(&noise)),
                (5, tv(&grad)),
                (6, BindingResource::Sampler(&samp("sky", wrap, edge, false))),
            ],
        );

        // geometry
        let (bank, gm) = (&world.bank, &world.ground);
        let insts = gpu.upload("instances", &world.insts, sto);
        let looks = gpu.upload("looks", &grow::palette(), uni);
        let liv = text::liveries();
        let liv: Vec<&[u8]> = liv.iter().map(|v| &v[..]).collect();
        let livery = gpu.image("livery", text::LW as u32, text::LH as u32, &liv, TextureFormat::R8Unorm, true);
        let livery = livery.create_view(&TextureViewDescriptor {
            dimension: Some(TextureViewDimension::D2Array),
            ..Default::default()
        });
        let gmap = gpu
            .image("ground map", gm.map_size.0, gm.map_size.1, &[&gm.map], TextureFormat::Rgba8Unorm, false)
            .create_view(&Default::default());
        let b_geo = gpu.group(
            "geometry",
            &l.geo,
            &[(0, insts.as_entire_binding()), (1, looks.as_entire_binding()), (2, tv(&livery)), (3, tv(&gmap))],
        );
        let views = gpu.buffer("views", 256 * 3, uni);
        let b_view = gpu.group(
            "view",
            &l.view,
            &[(0, BindingResource::Buffer(BufferBinding { buffer: &views, offset: 0, size: BufferSize::new(64) }))],
        );

        // sky
        let lut = [
            gpu.target("transmittance", 256, 64, HDR),
            gpu.target("multiple scattering", 32, 32, HDR),
            gpu.target("sky view", 256, 144, HDR),
        ];
        let pano = gpu.tex(
            "panorama",
            [PANO.0, PANO.1, 1],
            PANO_MIPS,
            TextureDimension::D2,
            HDR,
            TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
        );
        let pano_mips: Vec<_> = (0..PANO_MIPS)
            .map(|m| {
                pano.create_view(&TextureViewDescriptor {
                    base_mip_level: m,
                    mip_level_count: Some(1),
                    ..Default::default()
                })
            })
            .collect();
        let b_sky = [
            gpu.group("sky 0", &l.sky[0], &[(0, tv(&lut[0].v))]),
            gpu.group("sky 1", &l.sky[1], &[(0, tv(&lut[0].v)), (1, tv(&lut[1].v))]),
            gpu.group("sky 2", &l.sky[2], &[(2, tv(&lut[2].v))]),
        ];
        let b_mips = pano_mips[..PANO_MIPS as usize - 1]
            .iter()
            .map(|v| gpu.group("sky mip", &l.sky[3], &[(3, tv(v))]))
            .collect();

        // light probes
        let probes = gpu.buffer("probes", GI_DIM.element_product() as u64 * 64, sto);
        let probe_tex = ["probes r", "probes g", "probes b"].map(|label| gpu.volume(label, GI_DIM.to_array()));
        let [p0, p1, p2] = &probe_tex;
        let b_copy = gpu.group(
            "probe copy",
            &l.copy,
            &[(0, probes.as_entire_binding()), (1, tv(&p0.v)), (2, tv(&p1.v)), (3, tv(&p2.v))],
        );

        let (soil, pieces) = patches(gm);
        let indices = |label, i: &Indices| [gpu.upload(label, &i.short, ib), gpu.upload(label, &i.long, ib)];
        // one box becomes five walls when the visitor opens it
        let room = world.gi_boxes.len() + 4 * world.shut.len();
        let s = Stock {
            frame,
            views,
            lamps: gpu.buffer("lamps", 32 + LAMPS as u64 * 16, uni),
            grade: gpu.buffer("grade", 32, uni),
            eye: gpu.buffer("eye", 16, sto),
            probe_info: gpu.buffer("probe info", 32, uni),
            probes,
            boxes: (gpu.buffer("probe boxes", (size_of::<GiBox>() * room.max(1)) as u64, sto), 0),
            blobs: gpu.upload("probe blobs", &world.gi_blobs, sto),
            probe_tex,
            lut,
            pano: pano.create_view(&Default::default()),
            pano_mips,
            insts,
            // every object in every list at once
            ids: gpu.buffer("instance ids", world.objs.len() as u64 * 16, vb),
            mesh: [
                (gpu.upload("hard vertices", &bank.hv, vb), indices("hard indices", &bank.hi)),
                (gpu.upload("leaf vertices", &bank.fv, vb), indices("leaf indices", &bank.fi)),
            ],
            ground: (gpu.upload("ground vertices", &gm.v, vb), gpu.upload("ground indices", &soil, ib), pieces),
        };
        let size = render_size(out, scale);
        let (maps, fog, full, inner) = (
            Maps::new(&gpu, quality.shadow),
            Fog::new(&gpu, quality.fog),
            Full::new(&gpu, out, out, false),
            Inner::new(&gpu, size, false),
        );
        Self {
            b: Groups::new(&gpu, &l, &s, &maps, &fog, &full, &inner),
            quality,
            metalfx: false,
            scaler: None,
            jitter: (0.0, 0.0),
            out,
            size,
            want: (out, size),
            canvas: out,
            l,
            p,
            tp,
            s,
            maps,
            fog,
            full,
            inner,
            b_frame,
            b_geo,
            b_view,
            b_copy,
            b_sky,
            b_mips,
            gpu,
            n: 0,
            since_cut: 0,
            fog_ok: false,
            prev_vp: Mat4::IDENTITY,
            prev_t: 0.0,
            slabs: [Slab::default(); 3],
            cmats: [Mat4::IDENTITY; 3],
            cinfo: [Vec4::ONE; 3],
            drawn: [NEVER; 3],
            ajar: false,
            sky_key: (Vec3::ZERO, -1.0, -1.0),
            sky_age: 0,
            gi_key: (Vec3::ZERO, Vec3::ZERO, 0.0),
            gi_quiet: 0,
            gi_from: 0,
            sorter: Sorter::default(),
            ids: vec![],
            lists: Default::default(),
            soil: vec![],
            stats: Stats::default(),
        }
    }

    pub fn render_size(&self) -> (u32, u32) {
        self.want.1
    }

    /// New canvas size and/or internal resolution scale.
    pub fn resize(&mut self, out: (u32, u32), scale: f32) {
        self.resize_within(out, out, scale);
    }

    /// The same if the finished picture has fewer pixels than the canvas, and whoever shows it makes it larger.
    pub fn resize_within(&mut self, canvas: (u32, u32), out: (u32, u32), scale: f32) {
        self.canvas = canvas;
        self.want = (out, render_size(out, scale));
    }

    /// Lets MetalFX put the frames together from now on, if this chip can do that.
    pub fn use_metalfx(&mut self) {
        self.metalfx = metalfx::can(&self.gpu.dev);
        self.renew(true, true);
    }

    /// Other pictures of the canvas or of the frame. The old ones go first, or a turned phone would hold two sets for a moment.
    /// Only what has been gathered over the last frames is taken along, if the canvas keeps its shape.
    fn renew(&mut self, full: bool, inner: bool) {
        self.scaler = None;
        // more than MetalFX can do is left to our own
        let ours = |a: u32, b: u32| a as f32 / b as f32 > 2.99;
        let by_it = self.metalfx && !ours(self.out.0, self.size.0) && !ours(self.out.1, self.size.1);
        let other = by_it != self.inner.ways.is_some();
        if full || other {
            let at = 1 - (self.n % 2) as usize;
            let last = &self.full.hist[at];
            let goes_on =
                !by_it && !other && self.since_cut > 0 && same_shape((last.t.width(), last.t.height()), self.out);
            let last = goes_on.then(|| last.clone());
            self.full = Full::new(&self.gpu, (1, 1), (1, 1), false);
            self.full = Full::new(&self.gpu, self.out, self.canvas, by_it);
            match last {
                Some(last) => self.stretch(&last, &self.full.hist[at]),
                None => self.since_cut = 0,
            }
        }
        if inner || other {
            self.inner = Inner::new(&self.gpu, (1, 1), false);
            self.inner = Inner::new(&self.gpu, self.size, by_it);
        }
        self.scaler = targets::scaler(&self.gpu, &self.full, &self.inner);
        if self.scaler.is_some() {
            self.since_cut = 0; // it begins anew
        } else if by_it {
            self.metalfx = false;
            return self.renew(true, true);
        }
        self.regroup();
    }

    /// Lays a picture over all of another one.
    fn stretch(&self, from: &Tex, to: &Tex) {
        let group = self.gpu.group("one", &self.l.one, &[(0, BindingResource::TextureView(&from.v))]);
        let mut enc = self.gpu.dev.create_command_encoder(&CommandEncoderDescriptor { label: Some("stretch") });
        self.quad(&mut enc, "stretch", &to.v, &self.p.stretch, Some(&group));
        self.gpu.q.submit([enc.finish()]);
    }

    pub fn set_quality(&mut self, q: Quality) {
        let was = std::mem::replace(&mut self.quality, q);
        if (Quality { detail: was.detail, ..q }) == was {
            return;
        }
        self.tp = Tiered::new(&self.gpu, &self.l, &q);
        if q.shadow != was.shadow {
            self.maps = Maps::new(&self.gpu, q.shadow);
            self.drawn = [NEVER; 3];
        }
        if q.fog != was.fog {
            self.fog = Fog::new(&self.gpu, q.fog);
            self.fog_ok = false;
        }
        self.regroup();
    }

    fn regroup(&mut self) {
        self.b = Groups::new(&self.gpu, &self.l, &self.s, &self.maps, &self.fog, &self.full, &self.inner);
    }

    /// Take on a new size, once per frame however often it changed.
    fn refit(&mut self) {
        let (out, size) = self.want;
        if (out, size) == (self.out, self.size) {
            return;
        }
        let (full, inner) = (out != self.out, size != self.size);
        (self.out, self.size) = (out, size);
        self.renew(full, inner);
    }

    pub fn frame(&mut self, world: &World, f: &FrameIn, target: &TextureView) {
        self.refit();
        if f.cut {
            self.since_cut = 0;
        }
        self.fog_ok &= !f.cut;
        let (fwd, right, up) = basis(f.yaw, f.pitch);
        let ty = (f.fov * 0.5).tan();
        let eye = Eye { pos: f.pos, right, up, fwd, tx: ty * self.out.0 as f32 / self.out.1 as f32, ty };
        let due = self.aim(&eye, f.key, !world.moved.is_empty());
        self.write(world, f, &eye);
        self.sort(world, &eye, due);

        let mut enc = self.gpu.dev.create_command_encoder(&CommandEncoderDescriptor { label: Some("frame") });
        self.draw_sky(&mut enc, f);
        for i in (0..3).filter(|&i| due[i]) {
            self.draw_map(&mut enc, world, i);
        }
        self.run_air(&mut enc, world, f);
        self.draw_yard(&mut enc, world);
        self.draw_light(&mut enc, f);
        self.finish(&mut enc, f, target);
        self.gpu.q.submit([enc.finish()]);
        self.n += 1;
        self.since_cut += 1;
        self.fog_ok = true;
    }

    /// Choose the sun maps to draw this frame and point them. Two follow the
    /// viewer and take turns, so what the wind moves is a few frames old at
    /// most. The third covers the whole yard, too coarse to show the wind: it
    /// waits for the light to move, or a door.
    fn aim(&mut self, eye: &Eye, key: Vec3, stirred: bool) -> [bool; 3] {
        self.ajar |= stirred;
        for d in &mut self.drawn {
            d.age += 1;
        }
        let cut = self.since_cut == 0;
        let turned = |d: &Drawn| d.key.dot(key) < 0.999_98; // a third of a degree
        let left =
            |d: &Drawn, m: f32| cut || turned(d) || (d.pos - eye.pos).length() > m || d.fwd.dot(eye.fwd) < 0.9976; // 4 degrees
        let [a, b, c] = &self.drawn;
        let near = left(a, 0.10) || a.age >= 2;
        let mid = left(b, 0.25) || b.age >= if near { 6 } else { 4 };
        let far = (turned(c) || self.ajar) && c.age > 2;
        self.ajar &= !far;
        let due = [near, mid, far];

        let right = Vec3::Y.cross(key).normalize_or(Vec3::X);
        let up = key.cross(right);
        let k2 = eye.tx * eye.tx + eye.ty * eye.ty;
        for i in (0..3).filter(|&i| due[i]) {
            self.drawn[i] = Drawn { pos: eye.pos, fwd: eye.fwd, key, age: 0 };
            // a ball around the part of the view it serves
            let (c, r) = match i {
                2 => (vec3(YARD[0] + YARD[2] * 0.5, 3.0, YARD[1] + YARD[3] * 0.5), 54.0),
                _ => {
                    let far = [7.5f32, 24.0][i];
                    if k2 >= 1.0 {
                        (eye.pos + eye.fwd * far, far * k2.sqrt())
                    } else {
                        (eye.pos + eye.fwd * (far * 0.5 * (1.0 + k2)), far * 0.5 * (1.0 + k2))
                    }
                }
            };
            let texel = 2.0 * r / self.quality.shadow as f32;
            let snap = |v: f32| (v / texel).floor() * texel;
            let c = right * snap(c.dot(right)) + up * snap(c.dot(up)) + key * c.dot(key);
            let back = [70.0, 90.0, 130.0][i];
            let front = r + 4.0;
            let range = back + front;
            let row = |v: Vec3, s: f32, o: f32| (v * s).extend(o - v.dot(c) * s);
            self.cmats[i] = Mat4::from_cols(
                row(right, 1.0 / r, 0.0),
                row(up, 1.0 / r, 0.0),
                row(-key, 1.0 / range, back / range),
                Vec4::W,
            )
            .transpose();
            self.cinfo[i] = vec4(texel, range, 2.0 * r, 0.0);
            self.slabs[i] = Slab { c, right, up, away: -key, half: r, front };
        }
        due
    }

    /// Hand this frame's numbers to the card.
    fn write(&mut self, world: &World, f: &FrameIn, eye: &Eye) {
        let ((rw, rh), (ow, oh)) = (self.size, self.out);
        // the more output pixels share a rendered one, the more places it samples
        let period = (8.0 * (ow as f32 / rw as f32).powi(2)).ceil().clamp(8.0, 32.0) as u32;
        let k = self.n % period + 1;
        let jit = ((halton(k, 2) - 0.5) * 2.0 / rw as f32, (halton(k, 3) - 0.5) * 2.0 / rh as f32);
        self.jitter = jit;
        let vp_nj = projection(eye, (0.0, 0.0));
        let hist_ok = self.since_cut > 0;
        // a new size alone keeps the last view: the fog still looks back through it
        if f.cut {
            (self.prev_vp, self.prev_t) = (vp_nj, f.t);
        }
        let frame = Frame {
            view_proj: projection(eye, jit),
            view_proj_nj: vp_nj,
            prev_view_proj: self.prev_vp,
            cascades: self.cmats,
            cascade_info: self.cinfo,
            cam: eye.pos.extend(NEAR),
            right: eye.right.extend(eye.tx),
            up: eye.up.extend(eye.ty),
            fwd: eye.fwd.extend(0.0),
            sun_dir: f.key.extend(f.disc),
            sun_col: f.key_col.extend(f.penumbra),
            sky_sun: f.sun.extend(f.cover),
            wind: f.wind,
            size: vec4(rw as f32, rh as f32, 1.0 / rw as f32, 1.0 / rh as f32),
            out_size: vec4(ow as f32, oh as f32, 1.0 / ow as f32, 1.0 / oh as f32),
            jitter: vec4(jit.0, jit.1, 0.0, 0.0),
            // counts on for ever, but in numbers small enough to seed the noise well
            time: vec4(f.t, f.dt, if self.n < 4096 { self.n } else { 4096 + self.n % 4096 } as f32, self.prev_t),
            fog: f.fog,
            env: vec4(f.wet, f.rain, f.night, f.lamps),
            misc: vec4(f.ambient, f.exposure, hist_ok as u32 as f32, self.quality.rings as f32),
            gi_min: GI_MIN.extend(GI_CELL),
            gi_dim: GI_DIM.as_vec3().extend(self.fog_ok as u32 as f32),
            player: f.player,
            touches: f.touches,
            open: f.open,
        };
        (self.prev_vp, self.prev_t) = (vp_nj, f.t);
        let q = &self.gpu.q;
        q.write_buffer(&self.s.frame, 0, bytemuck::bytes_of(&frame));
        for (i, m) in self.cmats.iter().enumerate() {
            q.write_buffer(&self.s.views, 256 * i as u64, bytemuck::bytes_of(m));
        }
        q.write_buffer(&self.s.grade, 0, bytemuck::cast_slice(&f.grade));

        // string lights that reach into the picture, and a ball around them all
        let near = || world.lamps.iter().filter(|p| eye.sees(p.truncate(), p.w)).take(LAMPS);
        let n = near().count() as f32;
        let mid = near().map(|p| p.truncate()).sum::<Vec3>() / n.max(1.0);
        let reach = near().map(|p| (p.truncate() - mid).length() + p.w).fold(0.0, f32::max);
        let lamps: Vec<Vec4> =
            [vec4(n, mid.x, mid.y, mid.z), f.lamp_col.extend(reach)].into_iter().chain(near().copied()).collect();
        q.write_buffer(&self.s.lamps, 0, bytemuck::cast_slice(&lamps));

        // things that move
        let at = |i: usize| (i * size_of::<Inst>()) as u64;
        q.write_buffer(&self.s.insts, at(world.fixed), bytemuck::cast_slice(&world.insts[world.fixed..]));
        for &i in &world.moved {
            q.write_buffer(&self.s.insts, at(i as usize), bytemuck::bytes_of(&world.insts[i as usize]));
        }
    }

    /// List what can be seen, and what throws a shadow into the maps that are due.
    fn sort(&mut self, world: &World, eye: &Eye, due: [bool; 3]) {
        let defs = &world.bank.defs;
        let detail = self.quality.detail * 0.62 / eye.ty.max(0.2);
        // inside a box, a joined one might hide what the open door shows
        let inside = world.blinds.iter().any(|b| b.holds(eye.pos, 0.0));
        let blind = Blind::new(eye, if inside { &world.blinds } else { &world.stacks });
        self.ids.clear();
        for l in &mut self.lists {
            l.clear();
        }
        let [a, b, c, seen] = &mut self.lists;
        self.sorter.gather(world, eye, View::Eye(&blind), detail, &mut self.ids, seen);
        // room for the view to turn until the maps are drawn again
        let wide = Eye { tx: eye.tx + 0.15, ty: eye.ty + 0.15, ..*eye };
        for (i, list) in [a, b, c].into_iter().enumerate() {
            if due[i] {
                let sun = Sun {
                    slab: &self.slabs[i],
                    detail: [0.62, 0.34, 0.0][i],
                    least: [(0.05, 0.0), (0.16, 0.16), (0.62, 0.85)][i],
                    in_view: i < 2, // the light probes look all around the far one
                };
                self.sorter.gather(world, &wide, View::Sun(sun), detail, &mut self.ids, list);
            }
        }
        self.gpu.q.write_buffer(&self.s.ids, 0, bytemuck::cast_slice(&self.ids));
        self.soil.clear();
        for p in self.s.ground.2.iter().filter(|p| eye.sees(p.c, p.r) && !blind.hides(p.c, p.r)) {
            match self.soil.last_mut() {
                Some(l) if l.end == p.i.start => l.end = p.i.end,
                _ => self.soil.push(p.i.clone()),
            }
        }
        let tris =
            |l: &[Batch]| l.iter().map(|b| defs[b.mesh as usize].lods[b.lod as usize].count / 3 * b.count).sum::<u32>();
        let [maps @ .., seen] = &self.lists;
        self.stats = Stats {
            tris: tris(seen) + self.soil.iter().map(|r| r.len() as u32 / 3).sum::<u32>(),
            shadow_tris: maps.iter().map(|l| tris(l)).sum(),
            draws: (self.lists.iter().map(|l| l.len()).sum::<usize>() + self.soil.len()) as u32,
            objs: seen.iter().map(|b| b.count).sum(),
        };
    }

    fn draw_sky(&mut self, enc: &mut CommandEncoder, f: &FrameIn) {
        if self.n == 0 {
            self.quad(enc, "transmittance", &self.s.lut[0].v, &self.p.trans, None);
            self.quad(enc, "multiple scattering", &self.s.lut[1].v, &self.p.multi, Some(&self.b_sky[0]));
        }
        self.sky_age += 1;
        let (sun, cover, rain) = self.sky_key;
        let turned = sun.dot(f.sun) < 0.999_999;
        if turned {
            self.sky_key.0 = f.sun;
            self.quad(enc, "sky view", &self.s.lut[2].v, &self.p.skyview, Some(&self.b_sky[1]));
        }
        // the clouds drift a fraction of a texel in forty frames
        if turned || (cover - f.cover).abs() > 0.004 || (rain - f.rain).abs() > 0.004 || self.sky_age > 40 {
            (self.sky_key.1, self.sky_key.2) = (f.cover, f.rain);
            self.sky_age = 0;
            self.quad(enc, "panorama", &self.s.pano_mips[0], &self.p.pano, Some(&self.b_sky[2]));
            for m in 1..self.s.pano_mips.len() {
                self.quad(enc, "panorama mip", &self.s.pano_mips[m], &self.p.mip, Some(&self.b_mips[m - 1]));
            }
        }
    }

    fn draw_map(&self, enc: &mut CommandEncoder, world: &World, i: usize) {
        let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
            label: Some("sun shadow"),
            color_attachments: &[],
            depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                view: &self.maps.layers[i],
                depth_ops: Some(Operations { load: LoadOp::Clear(1.0), store: StoreOp::Store }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_bind_group(0, &self.b_frame, &[]);
        pass.set_bind_group(1, &self.b_geo, &[]);
        pass.set_bind_group(2, &self.b_view, &[256 * i as u32]);
        pass.set_pipeline(&self.p.hard_sh);
        self.draw(&mut pass, Kind::Hard, world, &self.lists[i]);
        pass.set_pipeline(&self.p.leaf_sh);
        self.draw(&mut pass, Kind::Leaf, world, &self.lists[i]);
    }

    /// Light probes, then the fog they light.
    fn run_air(&mut self, enc: &mut CommandEncoder, world: &World, f: &FrameIn) {
        let q = self.quality;
        // After a change of light every probe hurries through a few turns, then
        // averages in peace, then rests. The slow drift of a real clock only
        // wakes them, a faster one keeps them in a hurry. A door is a small
        // change, too. A jump starts them anew, all at once.
        let (key, col, rain) = self.gi_key;
        let was = self.gi_quiet;
        self.gi_quiet += 1;
        if key.dot(f.key) < 0.999_98
            || (col - f.key_col).abs().max_element() > 0.03 * col.max_element().max(0.1)
            || (rain - f.rain).abs() > 0.02
        {
            let jump = key.dot(f.key) < 0.999 || (rain - f.rain).abs() > 0.1 || was < GI_DONE * q.stride;
            self.gi_key = (f.key, f.key_col, f.rain);
            self.gi_quiet = if jump { 0 } else { GI_QUICK * q.stride };
            if jump && f.cut {
                self.gi_from = self.n;
            }
        } else if !world.moved.is_empty() {
            self.gi_quiet = self.gi_quiet.min(GI_QUICK * q.stride);
        }
        let first = self.n - self.gi_from < 6;
        let hist = if self.gi_quiet < GI_QUICK * q.stride { 5 } else { 28 };
        let rest = if self.gi_quiet > GI_DONE * q.stride { 4 } else { 1 };
        let (stride, rays) = if first { (1, 24) } else { (q.stride * rest, q.rays) };
        // step through the probes in a scattered order
        let offset = (self.n * 5) % stride;
        let total = GI_DIM.element_product();
        let info =
            [world.gi_boxes.len() as u32, world.gi_blobs.len() as u32, total, rays, stride, offset, hist, self.gi_from];
        self.gpu.q.write_buffer(&self.s.probe_info, 0, bytemuck::cast_slice(&info));
        if self.s.boxes.1 != world.gi_boxes.len() {
            self.s.boxes.1 = world.gi_boxes.len();
            self.gpu.q.write_buffer(&self.s.boxes.0, 0, bytemuck::cast_slice(&world.gi_boxes));
        }

        let a = (self.n % 2) as usize;
        let mut pass =
            enc.begin_compute_pass(&ComputePassDescriptor { label: Some("probes and fog"), timestamp_writes: None });
        pass.set_bind_group(0, &self.b_frame, &[]);
        let mut run = |pipe: &ComputePipeline, group: &BindGroup, n: [u32; 3]| {
            pass.set_pipeline(pipe);
            pass.set_bind_group(1, group, &[]);
            pass.dispatch_workgroups(n[0], n[1], n[2]);
        };
        run(&self.p.trace, &self.b.trace, [total.div_ceil(stride).div_ceil(16), 1, 1]);
        run(&self.p.copy, &self.b_copy, GI_DIM.to_array().map(|n| n.div_ceil(4)));
        run(&self.tp.scatter, &self.b.scatter[a], q.fog.map(|n| n.div_ceil(4)));
        run(&self.tp.integrate, &self.b.integrate[a], [q.fog[0].div_ceil(8), q.fog[1].div_ceil(8), 1]);
    }

    fn draw_yard(&self, enc: &mut CommandEncoder, world: &World) {
        let ops = Operations { load: LoadOp::Clear(Color::TRANSPARENT), store: StoreOp::Store };
        let mut pass =
            enc.begin_render_pass(&RenderPassDescriptor {
                label: Some("geometry"),
                color_attachments: &self.inner.g.each_ref().map(|t| {
                    Some(RenderPassColorAttachment { view: &t.v, depth_slice: None, resolve_target: None, ops })
                }),
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &self.inner.depth.v,
                    depth_ops: Some(Operations { load: LoadOp::Clear(0.0), store: StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
        pass.set_bind_group(0, &self.b_frame, &[]);
        pass.set_bind_group(1, &self.b_geo, &[]);
        pass.set_pipeline(&self.p.hard);
        self.draw(&mut pass, Kind::Hard, world, &self.lists[3]);
        pass.set_pipeline(&self.p.leaf);
        self.draw(&mut pass, Kind::Leaf, world, &self.lists[3]);
        let (v, i, _) = &self.s.ground;
        pass.set_pipeline(&self.p.ground);
        pass.set_vertex_buffer(0, v.slice(..));
        pass.set_index_buffer(i.slice(..), IndexFormat::Uint32);
        for r in &self.soil {
            pass.draw_indexed(r.clone(), 0, 0..1);
        }
    }

    /// Ambient occlusion, light, and what drifts in it.
    fn draw_light(&self, enc: &mut CommandEncoder, f: &FrameIn) {
        self.quad(enc, "ao", &self.inner.ao.v, &self.tp.ao, Some(&self.b.ao));
        self.quad(enc, "ao blur", &self.inner.ao_soft.v, &self.tp.blur, Some(&self.b.blur));
        let mut pass =
            self.quad(enc, "light", &self.inner.lit.v, &self.tp.light, Some(&self.b.light[(self.n % 2) as usize]));
        if f.rain < 0.95 {
            pass.set_bind_group(1, &self.b.fx, &[]);
            pass.set_pipeline(&self.p.mote);
            pass.draw(0..6, 0..self.quality.motes);
            if f.night > 0.25 {
                pass.set_pipeline(&self.p.fly);
                pass.draw(0..6, 0..70);
            }
        }
    }

    /// Resolve over time, bloom, expose, grade, and rain over it all.
    fn finish(&self, enc: &mut CommandEncoder, f: &FrameIn, target: &TextureView) {
        let a = (self.n % 2) as usize;
        let bloom = &self.full.bloom;
        if let (Some(scaler), Some(ways)) = (&self.scaler, &self.inner.ways) {
            self.quad(enc, "ways", &ways.v, &self.p.ways, Some(&self.b.taa[a]));
            let size = [self.size.0 as f32, self.size.1 as f32];
            let shift = [-0.5 * self.jitter.0 * size[0], 0.5 * self.jitter.1 * size[1]];
            let shot = metalfx::Shot { shift, way: size.map(|n| -n), fresh: self.since_cut == 0 };
            scaler.run(&self.gpu.dev, &self.gpu.q, enc, shot);
        } else {
            self.quad(enc, "temporal", &self.full.hist[a].v, &self.p.taa, Some(&self.b.taa[a]));
        }
        self.quad(enc, "bloom down", &bloom[0].v, &self.p.down, Some(&self.b.first[a]));
        for (small, large) in bloom[1..].iter().zip(&self.b.bloom) {
            self.quad(enc, "bloom down", &small.v, &self.p.down, Some(large));
        }
        {
            let mut pass =
                enc.begin_compute_pass(&ComputePassDescriptor { label: Some("exposure"), timestamp_writes: None });
            pass.set_pipeline(&self.p.expose);
            pass.set_bind_group(0, &self.b_frame, &[]);
            pass.set_bind_group(1, &self.b.expose, &[]);
            pass.dispatch_workgroups(1, 1, 1);
        }
        for i in (1..bloom.len()).rev() {
            let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
                label: Some("bloom up"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &bloom[i - 1].v,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations { load: LoadOp::Load, store: StoreOp::Store },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.p.up);
            pass.set_blend_constant(Color { r: 0.62, g: 0.62, b: 0.62, a: 0.62 });
            pass.set_bind_group(0, &self.b_frame, &[]);
            pass.set_bind_group(1, &self.b.bloom[i], &[]);
            pass.draw(0..3, 0..1);
        }
        let mut pass = self.quad(enc, "grade", target, &self.p.last, Some(&self.b.last[a]));
        if f.rain > 0.01 {
            pass.set_bind_group(1, &self.b.fx, &[]);
            pass.set_pipeline(&self.p.splash);
            pass.draw(0..6, 0..self.quality.rain / 3);
            pass.set_pipeline(&self.p.rain);
            pass.draw(0..6, 0..self.quality.rain);
        }
    }

    /// Fill a picture with one full-screen draw; the pass stays open for more.
    fn quad<'e>(
        &self,
        enc: &'e mut CommandEncoder,
        label: &str,
        view: &TextureView,
        pipe: &RenderPipeline,
        group: Option<&BindGroup>,
    ) -> RenderPass<'e> {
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
        pass
    }

    fn draw(&self, pass: &mut RenderPass, kind: Kind, world: &World, list: &[Batch]) {
        let (v, i) = &self.s.mesh[kind as usize];
        pass.set_vertex_buffer(0, v.slice(..));
        pass.set_vertex_buffer(1, self.s.ids.slice(..));
        for (long, format) in [(false, IndexFormat::Uint16), (true, IndexFormat::Uint32)] {
            pass.set_index_buffer(i[long as usize].slice(..), format);
            for b in list.iter().filter(|b| b.kind == kind) {
                let l = &world.bank.defs[b.mesh as usize].lods[b.lod as usize];
                if l.long == long {
                    pass.draw_indexed(l.first..l.first + l.count, l.base, b.first..b.first + b.count);
                }
            }
        }
    }
}

fn render_size(out: (u32, u32), scale: f32) -> (u32, u32) {
    let f = |v: u32| ((v as f32 * scale / 2.0).round() as u32 * 2).max(16);
    (f(out.0), f(out.1))
}

/// Whether a picture of one size, made larger or smaller, is one of the other. Sizes are whole pixels, cut off or rounded.
fn same_shape((w, h): (u32, u32), (width, height): (u32, u32)) -> bool {
    let [w, h, width, height] = [w, h, width, height].map(|v| v as f32);
    (w * height - h * width).abs() <= w + h + width + height
}

const _: () = assert!(size_of::<Inst>() == 96);

#[cfg(test)]
mod tests {
    use std::mem::offset_of;

    use wgpu::naga;

    use super::*;
    use crate::app::App;
    use crate::scene::Builder;

    /// A graphics device that does nothing: wgpu checks all shaders and everything else that it is told, and any complaint ends the test.
    fn device() -> Gpu {
        let mut d = InstanceDescriptor::new_without_display_handle();
        d.backends = Backends::NOOP;
        d.backend_options.noop.enable = true;
        let adapter = pollster::block_on(Instance::new(d).request_adapter(&Default::default())).expect("no adapter");
        let (dev, q) = pollster::block_on(adapter.request_device(&DeviceDescriptor::default())).expect("no device");
        Gpu { dev, q }
    }

    #[test]
    fn all_qualities_draw_without_complaints() {
        let mut app = App::new(Builder::new(false).finish());
        app.raining = true;
        for (tier, format) in [(0, TextureFormat::Rgba8Unorm), (2, TextureFormat::Rgba16Float)] {
            let size = (320, 180);
            let mut r = Renderer::new(device(), &app.yard.world, size, 1.0, format, Quality::tier(tier));
            let target = r.gpu.target("test", size.0, size.1, format);
            for i in 0..12 {
                app.hour_to = [12.0, 21.0][i / 6];
                app.settle();
                let f = app.update(1.0 / 30.0);
                r.frame(&app.yard.world, &f, &target.v);
                if i == 8 {
                    r.set_quality(Quality::tier(1));
                    r.resize((180, 320), 0.7);
                }
                r.gpu.dev.poll(PollType::Poll).expect("the device is gone");
            }
        }
    }

    /// Name and offset of each field, in order.
    macro_rules! layout {
        ($($field:ident)*) => { [$((stringify!($field), offset_of!(Frame, $field))),*] };
    }

    /// Two fields that change places in only one of the two would give a wrong picture and no error.
    #[test]
    fn layout_matches_the_shaders() {
        // what else is in that file needs constants from elsewhere
        let common = include_str!("../../shaders/common.wgsl");
        let from = common.find("struct Frame {").expect("the struct");
        let to = from + common[from..].find("\n};").expect("its end") + 3;
        let module = naga::front::wgsl::parse_str(&common[from..to]).expect("common.wgsl");
        let (_, theirs) = module.types.iter().find(|(_, t)| t.name.as_deref() == Some("Frame")).expect("the struct");
        let naga::TypeInner::Struct { members, span } = &theirs.inner else { panic!("Frame is not a struct") };
        let theirs: Vec<_> = members.iter().map(|m| (m.name.as_deref().unwrap(), m.offset as usize)).collect();
        #[rustfmt::skip]
        let ours = layout! {
            view_proj view_proj_nj prev_view_proj cascades cascade_info cam right up fwd sun_dir sun_col
            sky_sun wind size out_size jitter time fog env misc gi_min gi_dim player touches open
        };
        assert_eq!(theirs, ours);
        assert_eq!(*span as usize, size_of::<Frame>());
    }
}

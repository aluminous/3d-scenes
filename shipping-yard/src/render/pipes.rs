//! What the passes are made of: bind group layouts and pipelines.
use super::gpu::{Gpu, K, assemble};
use super::{DEPTH, FOG_FAR, FOG_NEAR, GFMT, HAZE, HDR, Quality, SHADOW, sky};
use crate::grow::m;
use crate::hard::{hf, hm};
use crate::mesh::{FVert, HVert, STEM_UV};
use crate::noisetex;
use crate::world::{GVert, WATER_Y, YARD};
use wgpu::*;

const V: ShaderStages = ShaderStages::VERTEX;
const FR: ShaderStages = ShaderStages::FRAGMENT;
const CO: ShaderStages = ShaderStages::COMPUTE;

pub struct Layouts {
    pub frame: BindGroupLayout,
    pub geo: BindGroupLayout,
    pub view: BindGroupLayout,
    pub light: BindGroupLayout,
    pub ao: BindGroupLayout,
    pub blur: BindGroupLayout,
    pub trace: BindGroupLayout,
    pub copy: BindGroupLayout,
    pub scatter: BindGroupLayout,
    pub integrate: BindGroupLayout,
    pub sky: [BindGroupLayout; 4],
    pub taa: BindGroupLayout,
    pub one: BindGroupLayout,
    pub expose: BindGroupLayout,
    pub last: BindGroupLayout,
    pub fx: BindGroupLayout,
}

impl Layouts {
    pub fn new(gpu: &Gpu) -> Self {
        let vf = V | FR;
        Self {
            frame: gpu.layout(
                "frame",
                vf | CO,
                &[(0, K::Uni), (1, K::Samp), (2, K::Samp), (3, K::Cmp), (4, K::Tex2), (5, K::Tex2), (6, K::Samp)],
            ),
            geo: gpu.layout("geometry", vf, &[(0, K::Read), (1, K::Uni), (2, K::TexArr), (3, K::Tex2)]),
            view: gpu.layout("view", V, &[(0, K::UniDyn)]),
            light: gpu.layout(
                "light",
                FR,
                &[
                    (0, K::Tex2),
                    (1, K::Tex2),
                    (2, K::Tex2),
                    (3, K::Depth),
                    (4, K::DepthArr),
                    (5, K::Tex3),
                    (6, K::Tex3),
                    (7, K::Tex3),
                    (8, K::Tex2),
                    (9, K::Tex2),
                    (10, K::Tex3),
                    (11, K::Tex2),
                    (12, K::Uni),
                ],
            ),
            ao: gpu.layout("ao", FR, &[(0, K::Depth), (1, K::Tex2)]),
            blur: gpu.layout("ao blur", FR, &[(2, K::Tex2)]),
            trace: gpu.layout(
                "trace",
                CO,
                &[
                    (0, K::Write),
                    (1, K::Read),
                    (2, K::Read),
                    (3, K::Uni),
                    (4, K::DepthArr),
                    (5, K::Tex2),
                    (6, K::Tex3),
                    (7, K::Tex3),
                    (8, K::Tex3),
                ],
            ),
            copy: gpu.layout("probe copy", CO, &[(0, K::Read), (1, K::Store3), (2, K::Store3), (3, K::Store3)]),
            scatter: gpu.layout(
                "scatter",
                CO,
                &[
                    (0, K::DepthArr),
                    (1, K::Tex3),
                    (2, K::Tex3),
                    (3, K::Tex3),
                    (4, K::Tex3),
                    (5, K::Store3),
                    (6, K::Uni),
                ],
            ),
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
            fx: gpu.layout("fx", vf, &[(0, K::DepthArr), (1, K::Tex3), (2, K::Tex3), (3, K::Tex3), (4, K::Depth)]),
        }
    }
}

pub struct Pipes {
    pub hard: RenderPipeline,
    pub leaf: RenderPipeline,
    pub ground: RenderPipeline,
    pub hard_sh: RenderPipeline,
    pub leaf_sh: RenderPipeline,
    pub trans: RenderPipeline,
    pub multi: RenderPipeline,
    pub skyview: RenderPipeline,
    pub pano: RenderPipeline,
    pub mip: RenderPipeline,
    pub trace: ComputePipeline,
    pub copy: ComputePipeline,
    pub taa: RenderPipeline,
    /// The way of each pixel since the last frame, for MetalFX.
    pub ways: RenderPipeline,
    pub down: RenderPipeline,
    /// A picture as it is, larger or smaller.
    pub stretch: RenderPipeline,
    pub up: RenderPipeline,
    pub expose: ComputePipeline,
    pub last: RenderPipeline,
    pub mote: RenderPipeline,
    pub fly: RenderPipeline,
    pub rain: RenderPipeline,
    pub splash: RenderPipeline,
}

impl Pipes {
    pub fn new(gpu: &Gpu, l: &Layouts, format: TextureFormat) -> Self {
        let c = consts(None);
        let sh = |n: &str, parts: &[&str]| gpu.shader(n, assemble(parts, &c, &[]));
        let geo = |n: &'static str| sh(n, &["common", "geom", n]);
        let (hard, leaf, ground) = (geo("hard"), geo("foliage"), geo("ground"));

        let at = |k: &[(u32, u64, VertexFormat)]| {
            k.iter()
                .map(|&(shader_location, offset, format)| VertexAttribute { shader_location, offset, format })
                .collect::<Vec<_>>()
        };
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
                vertex: VertexState {
                    module: m,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: b,
                },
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
                    targets: &GFMT
                        .map(|format| Some(ColorTargetState { format, blend: None, write_mask: ColorWrites::ALL })),
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let caster = |label: &str, m: &ShaderModule, b: &[Option<VertexBufferLayout>]| {
            gpu.dev.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&lay_sh),
                vertex: VertexState {
                    module: m,
                    entry_point: Some("vs_shadow"),
                    compilation_options: Default::default(),
                    buffers: b,
                },
                primitive: PrimitiveState { cull_mode: None, ..Default::default() },
                depth_stencil: Some(DepthStencilState {
                    format: SHADOW,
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

        let sky = gpu.shader("sky", assemble(&["common", "sky"], &(c.clone() + &sky::wgsl()), &[]));
        let gi = sh("probes", &["common", "gi"]);
        let gic = sh("probe copy", &["common", "gi_copy"]);
        let taa = sh("temporal", &["common", "taa"]);
        let bright = c.clone() + &metalfx::brighter(format);
        let post = gpu.shader("post", assemble(&["common", "post"], &bright, &[]));
        let fx = sh("particles", &["common", "fx"]);
        let add = BlendState {
            color: BlendComponent {
                src_factor: BlendFactor::One,
                dst_factor: BlendFactor::One,
                operation: BlendOperation::Add,
            },
            alpha: BlendComponent {
                src_factor: BlendFactor::Zero,
                dst_factor: BlendFactor::One,
                operation: BlendOperation::Add,
            },
        };
        let lerp = {
            let c = BlendComponent {
                src_factor: BlendFactor::Constant,
                dst_factor: BlendFactor::OneMinusConstant,
                operation: BlendOperation::Add,
            };
            BlendState { color: c, alpha: c }
        };
        // drawn inside a full-screen pass, so they compare depth by hand
        let lay_fx = gpu.pipe_layout(&[&l.frame, &l.fx]);
        let over = BlendState::PREMULTIPLIED_ALPHA_BLENDING;
        let part = |label: &str, vs: &str, fs: &str, format: TextureFormat, blend: BlendState| {
            gpu.dev.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&lay_fx),
                vertex: VertexState {
                    module: &fx,
                    entry_point: Some(vs),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(FragmentState {
                    module: &fx,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(ColorTargetState { format, blend: Some(blend), write_mask: ColorWrites::ALL })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let f = &l.frame;
        Self {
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
            ways: gpu.full("ways", &taa, "fs_ways", &[f, &l.taa], GFMT[3], None),
            down: gpu.full("bloom down", &post, "fs_down", &[f, &l.one], HDR, None),
            stretch: gpu.full("stretch", &post, "fs_stretch", &[f, &l.one], HDR, None),
            up: gpu.full("bloom up", &post, "fs_up", &[f, &l.one], HDR, Some(lerp)),
            expose: gpu.compute("exposure", &post, "cs_expose", &[f, &l.expose]),
            last: gpu.full("grade", &post, "fs_final", &[f, &l.last], format, None),
            mote: part("motes", "vs_mote", "fs_dot", HDR, add),
            fly: part("fireflies", "vs_fly", "fs_dot", HDR, add),
            rain: part("rain", "vs_rain", "fs_streak", format, over),
            splash: part("splashes", "vs_splash", "fs_splash", format, over),
        }
    }
}

/// Passes whose shaders depend on the quality tier.
pub struct Tiered {
    pub light: RenderPipeline,
    pub ao: RenderPipeline,
    pub blur: RenderPipeline,
    pub scatter: ComputePipeline,
    pub integrate: ComputePipeline,
}

impl Tiered {
    pub fn new(gpu: &Gpu, l: &Layouts, q: &Quality) -> Self {
        let c = consts(Some(q));
        let mut flags = vec![];
        if q.pcss {
            flags.push("PCSS");
        }
        let light = gpu.shader("light", assemble(&["common", "light"], &c, &flags));
        let ao = gpu.shader("ao", assemble(&["common", "ao"], &c, &flags));
        let fog = gpu.shader("fog", assemble(&["common", "fog"], &c, &flags));
        Self {
            light: gpu.full("light", &light, "fs_main", &[&l.frame, &l.light], HDR, None),
            ao: gpu.full("ao", &ao, "fs_ao", &[&l.frame, &l.ao], TextureFormat::Rg16Float, None),
            blur: gpu.full("ao blur", &ao, "fs_blur", &[&l.frame, &l.blur], TextureFormat::Rg16Float, None),
            scatter: gpu.compute("scatter", &fog, "cs_scatter", &[&l.frame, &l.scatter]),
            integrate: gpu.compute("integrate", &fog, "cs_integrate", &[&l.frame, &l.integrate]),
        }
    }
}

/// Constants every shader sees.
fn consts(q: Option<&Quality>) -> String {
    let mut s = format!(
        "const WATER_Y: f32 = {WATER_Y:?};\nconst YARD_MIN: vec2f = vec2f({:?}, {:?});\nconst YARD_SIZE: vec2f = vec2f({:?}, {:?});\n\
         const FOG_NEAR: f32 = {FOG_NEAR:?};\nconst FOG_FAR: f32 = {FOG_FAR:?};\nconst HAZE: f32 = {HAZE:?};\nconst GROUND_ALB: vec3f = vec3f(0.17, 0.125, 0.085);\n\
         const STEM_UV: f32 = {STEM_UV:?};\nconst NOISE_SIZE: f32 = {:?};\n{}{}{}",
        YARD[0],
        YARD[1],
        YARD[2],
        YARD[3],
        noisetex::N as f32,
        hm::WGSL,
        hf::WGSL,
        m::WGSL
    );
    let (t, r, a) = q.map_or((6, 12, 1), |q| (q.taps, q.ssr, q.ao));
    s += &format!("const SHADOW_TAPS: i32 = {t};\nconst SSR_STEPS: i32 = {r};\nconst AO_SLICES: i32 = {a};\n");
    s
}

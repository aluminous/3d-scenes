//! Screen-sized targets and every pass that works on them.

use crate::gfx::*;
use crate::shared::Shared;
use crate::sky::Sky;
use crate::water::Water;
use crate::wgsl::wgsl;
use crate::world::GBUF;
use wgpu::*;

const BLOOM: usize = 6;

/// Group 1 of lighting passes, one bind group per pair of cloud panoramas.
pub struct Light {
    pub layout: BindGroupLayout,
    binds: Vec<BindGroup>,
}

impl Light {
    pub fn new(g: &Gfx, sky: &Sky, shadows: &TextureView) -> Self {
        let layout = g.layout(FS, &[B::Tex, B::Tex, B::Tex3, B::Buf, B::Tex, B::DepthArr, B::Tex, B::Tex]);
        let v = sky.panoramas();
        let binds = (0..9)
            .map(|i| {
                g.bind(
                    "light",
                    &layout,
                    &[
                        R::V(&sky.table.v),
                        R::V(&sky.env.v),
                        R::V(&sky.air.v),
                        R::B(&sky.sh),
                        R::V(&sky.cloud_shadow.v),
                        R::V(shadows),
                        R::V(v[i / 3]),
                        R::V(v[i % 3]),
                    ],
                )
            })
            .collect();
        Self { layout, binds }
    }

    pub fn bind(&self, sky: &Sky) -> &BindGroup {
        let (a, b) = sky.shown();
        &self.binds[a * 3 + b]
    }
}

/// Everything that depends on the size of the picture.
pub struct Targets {
    pub size: (u32, u32),
    pub out: (u32, u32),
    pub gbuf: [Tex; 4],
    pub depth: Tex,
    pub lit: Tex,
    /// The picture and depth behind the water surface.
    pub under: Tex,
    pub under_depth: Tex,
    ao: [Tex; 2],
    shafts: Tex,
    hist: [Tex; 2],
    /// How far away the thing was that gave each spot of the history its colour.
    seen: [Tex; 2],
    bloom: Vec<Tex>,
    b_ao: BindGroup,
    b_blur: BindGroup,
    b_light: BindGroup,
    b_march: BindGroup,
    b_apply: BindGroup,
    b_taa: [BindGroup; 2],
    b_down: Vec<BindGroup>,
    b_first: [BindGroup; 2],
    b_up: Vec<BindGroup>,
    b_expose: BindGroup,
    b_final: [BindGroup; 2],
}

pub struct Post {
    l_ao: BindGroupLayout,
    l_light: BindGroupLayout,
    l_shaft: BindGroupLayout,
    l_taa: BindGroupLayout,
    l_one: BindGroupLayout,
    l_expose: BindGroupLayout,
    l_final: BindGroupLayout,
    p_ao: RenderPipeline,
    p_blur: RenderPipeline,
    p_light: RenderPipeline,
    p_march: RenderPipeline,
    p_apply: RenderPipeline,
    p_taa: RenderPipeline,
    p_down: RenderPipeline,
    p_up: RenderPipeline,
    p_expose: ComputePipeline,
    p_final: RenderPipeline,
    l_stretch: BindGroupLayout,
    p_stretch: RenderPipeline,
    ev: Buffer,
}

impl Targets {
    /// Give back the memory at once rather than when the browser gets round to it, but not that of the picture so far:
    /// `Post::targets` may still want it.
    fn free(&self) {
        let sized = self.gbuf.iter().chain(&self.ao).chain([&self.depth, &self.lit, &self.under, &self.under_depth, &self.shafts]);
        sized.for_each(|t| t.t.destroy());
    }

    /// Whether a picture of this size shows the same, only larger or smaller.
    pub fn same_shape(&self, out: (u32, u32)) -> bool {
        let aspect = |s: (u32, u32)| s.0 as f32 / s.1 as f32;
        (aspect(out) / aspect(self.out) - 1.0).abs() < 0.02
    }
}

impl Post {
    pub fn new(g: &Gfx, s: &Shared, light: &Light, out_format: TextureFormat, shaft_steps: u32) -> Self {
        let l0 = &s.layout;
        let l1 = &light.layout;
        let common = wgsl!("common").to_string();
        let sky = wgsl!("sky_lib").to_string();
        let lib = wgsl!("light").to_string();
        let r8 = TextureFormat::R8Unorm;

        let l_ao = g.layout(FS, &[B::Depth, B::Tex, B::Tex]);
        let m = g.shader("ssao", &[&common, wgsl!("ssao")]);
        let p_ao = g.fullscreen("ambient occlusion", &[l0, &l_ao], &m, "fs_ao", &[target(r8)]);
        let p_blur = g.fullscreen("occlusion blur", &[l0, &l_ao], &m, "fs_blur", &[target(r8)]);

        let l_light = g.layout(FS, &[B::Tex, B::Tex, B::Tex, B::Depth, B::Tex, B::Tex, B::Tex]);
        let m = g.shader("lighting", &[&common, &sky, &lib, wgsl!("lighting")]);
        let p_light = g.fullscreen("lighting", &[l0, l1, &l_light], &m, "fs", &[target(HDR)]);

        let l_shaft = g.layout(FS, &[B::Depth, B::Tex]);
        let steps = format!("const SHAFT_STEPS = {shaft_steps}.0;");
        let m = g.shader("shafts", &[&common, &sky, &lib, &steps, wgsl!("shafts")]);
        let p_march = g.fullscreen("light shafts", &[l0, l1, &l_shaft], &m, "fs_march", &[target(HDR)]);
        let over = BlendState {
            color: BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::SrcAlpha, operation: BlendOperation::Add },
            alpha: BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
        };
        let p_apply = g.fullscreen("apply shafts", &[l0, l1, &l_shaft], &m, "fs_apply", &[blended(HDR, over)]);

        let l_taa = g.layout(FS, &[B::Tex, B::Tex, B::Depth, B::Tex, B::Tex, B::Tex]);
        let m = g.shader("taa", &[&common, wgsl!("taa")]);
        let p_taa = g.fullscreen("temporal", &[l0, &l_taa], &m, "fs", &[target(HDR), target(TextureFormat::R16Float)]);

        let l_one = g.layout(FS, &[B::Tex]);
        let m = g.shader("bloom", &[&common, wgsl!("bloom")]);
        let p_down = g.fullscreen("bloom down", &[l0, &l_one], &m, "fs_down", &[target(HDR)]);
        let lerp =
            BlendComponent { src_factor: BlendFactor::Constant, dst_factor: BlendFactor::OneMinusConstant, operation: BlendOperation::Add };
        let p_up = g.fullscreen("bloom up", &[l0, &l_one], &m, "fs_up", &[blended(HDR, BlendState { color: lerp, alpha: lerp })]);

        let l_expose = g.layout(CS, &[B::Tex, B::Rw]);
        let m = g.shader("expose", &[&common, wgsl!("expose")]);
        let p_expose = g.compute("exposure", &[l0, &l_expose], &m, "cs");
        let ev = g.buffer("exposure", 16, BufferUsages::STORAGE);

        let l_final = g.layout(FS, &[B::Tex, B::Tex, B::Buf]);
        let beyond = metalfx::brighter(out_format);
        let m = g.shader("final", &[&common, "const SHARPEN = 0.55;", &beyond, wgsl!("final")]);
        let p_final = g.fullscreen("final", &[l0, &l_final], &m, "fs", &[target(out_format)]);

        let l_stretch = g.layout(FS, &[B::Tex, B::Tex]);
        let m = g.shader("stretch", &[&common, wgsl!("stretch")]);
        let p_stretch = g.fullscreen("stretch", &[l0, &l_stretch], &m, "fs", &[target(HDR), target(TextureFormat::R16Float)]);
        Self {
            l_ao,
            l_light,
            l_shaft,
            l_taa,
            l_one,
            l_expose,
            l_final,
            p_ao,
            p_blur,
            p_light,
            p_march,
            p_apply,
            p_taa,
            p_down,
            p_up,
            p_expose,
            p_final,
            l_stretch,
            p_stretch,
            ev,
        }
    }

    /// Make what a picture of size `out` needs. `old` is what was used so far, and of no use afterwards.
    pub fn targets(&self, g: &Gfx, s: &Shared, out: (u32, u32), scale: f32, water: &Water, old: Option<&Targets>) -> Targets {
        old.iter().for_each(|t| t.free());
        let part = |n: u32, k: f32| ((n as f32 * k).round() as u32).max(8);
        let size = (part(out.0, scale), part(out.1, scale));
        let half = (size.0.div_ceil(2), size.1.div_ceil(2));
        let names = ["albedo", "normals", "extra", "velocity"];
        let gbuf = [0, 1, 2, 3].map(|i| g.tex(names[i], size.0, size.1, GBUF[i], RT));
        let copy = TextureUsages::COPY_SRC;
        let depth = g.tex("depth", size.0, size.1, DEPTH, RT | copy);
        let lit = g.tex("lit", size.0, size.1, HDR, RT | copy);
        let under = g.tex("under water", size.0, size.1, HDR, TEX | TextureUsages::COPY_DST);
        let under_depth = g.tex("depth under water", size.0, size.1, DEPTH, TEX | TextureUsages::COPY_DST);
        let ao = [0, 1].map(|_| g.tex("occlusion", half.0, half.1, TextureFormat::R8Unorm, RT));
        let shafts = g.tex("shafts", half.0, half.1, HDR, RT);
        let (hist, seen, bloom) = match old {
            Some(t) if t.out == out => (t.hist.clone(), t.seen.clone(), t.bloom.clone()),
            _ => (
                [0, 1].map(|_| g.tex("history", out.0, out.1, HDR, RT)),
                [0, 1].map(|_| g.tex("seen", out.0, out.1, TextureFormat::R16Float, RT)),
                (1..=BLOOM as u32).map(|i| g.tex("bloom", (out.0 >> i).max(1), (out.1 >> i).max(1), HDR, RT)).collect::<Vec<_>>(),
            ),
        };
        if let Some(t) = old.filter(|t| t.out != out) {
            if t.same_shape(out) {
                g.once(|enc| self.stretch(g, s, enc, t, &hist, &seen));
            }
            t.hist.iter().chain(&t.seen).chain(&t.bloom).for_each(|t| t.t.destroy());
        }

        let b_ao = g.bind("ao", &self.l_ao, &[R::V(&depth.v), R::V(&gbuf[1].v), R::V(&ao[1].v)]);
        let b_blur = g.bind("ao blur", &self.l_ao, &[R::V(&depth.v), R::V(&gbuf[1].v), R::V(&ao[0].v)]);
        let b_light = g.bind(
            "lighting",
            &self.l_light,
            &[
                R::V(&gbuf[0].v),
                R::V(&gbuf[1].v),
                R::V(&gbuf[2].v),
                R::V(&depth.v),
                R::V(&ao[1].v),
                R::V(&water.surf.v),
                R::V(&water.caustic.v),
            ],
        );
        // the march does not read the half-size picture it is drawing
        let b_march = g.bind("march", &self.l_shaft, &[R::V(&depth.v), R::V(&ao[1].v)]);
        let b_apply = g.bind("apply", &self.l_shaft, &[R::V(&depth.v), R::V(&shafts.v)]);
        let b_taa = [0, 1].map(|k| {
            let (hist, seen) = (&hist[1 - k].v, &seen[1 - k].v);
            g.bind("temporal", &self.l_taa, &[R::V(&lit.v), R::V(&gbuf[3].v), R::V(&depth.v), R::V(hist), R::V(&gbuf[2].v), R::V(seen)])
        });
        let one = |t: &Tex| g.bind("bloom", &self.l_one, &[R::V(&t.v)]);
        let b_first = [one(&hist[0]), one(&hist[1])];
        let b_down = bloom[..BLOOM - 1].iter().map(one).collect();
        let b_up = bloom[1..].iter().map(one).collect();
        let b_expose = g.bind("exposure", &self.l_expose, &[R::V(&bloom[2].v), R::B(&self.ev)]);
        let b_final = [0, 1].map(|k| g.bind("final", &self.l_final, &[R::V(&hist[k].v), R::V(&bloom[0].v), R::B(&self.ev)]));
        Targets {
            size,
            out,
            gbuf,
            depth,
            lit,
            under,
            under_depth,
            ao,
            shafts,
            hist,
            seen,
            bloom,
            b_ao,
            b_blur,
            b_light,
            b_march,
            b_apply,
            b_taa,
            b_down,
            b_first,
            b_up,
            b_expose,
            b_final,
        }
    }

    fn stretch(&self, g: &Gfx, s: &Shared, enc: &mut CommandEncoder, from: &Targets, hist: &[Tex; 2], seen: &[Tex; 2]) {
        for k in 0..2 {
            let from = g.bind("stretch", &self.l_stretch, &[R::V(&from.hist[k].v), R::V(&from.seen[k].v)]);
            let black = Some(Color::BLACK);
            let mut p = color_pass(enc, "stretch", &[(&hist[k].v, black), (&seen[k].v, black)], None);
            p.set_pipeline(&self.p_stretch);
            p.set_bind_group(0, &s.bind, &[]);
            p.set_bind_group(1, &from, &[]);
            p.draw(0..3, 0..1);
        }
    }

    fn full(&self, enc: &mut CommandEncoder, label: &str, pipe: &RenderPipeline, to: &TextureView, load: bool, binds: &[&BindGroup]) {
        let mut p = color_pass(enc, label, &[(to, if load { None } else { Some(Color::BLACK) })], None);
        p.set_pipeline(pipe);
        for (i, b) in binds.iter().enumerate() {
            p.set_bind_group(i as u32, *b, &[]);
        }
        p.draw(0..3, 0..1);
    }

    /// Occlusion and light on everything solid, and the sky behind it.
    pub fn light(&self, enc: &mut CommandEncoder, s: &Shared, t: &Targets, light: &BindGroup) {
        self.full(enc, "ambient occlusion", &self.p_ao, &t.ao[0].v, false, &[&s.bind, &t.b_ao]);
        self.full(enc, "occlusion blur", &self.p_blur, &t.ao[1].v, false, &[&s.bind, &t.b_blur]);
        self.full(enc, "lighting", &self.p_light, &t.lit.v, false, &[&s.bind, light, &t.b_light]);
    }

    /// Keep the picture so far for refraction.
    pub fn copy_under(&self, enc: &mut CommandEncoder, t: &Targets) {
        enc.copy_texture_to_texture(t.lit.t.as_image_copy(), t.under.t.as_image_copy(), t.lit.t.size());
        enc.copy_texture_to_texture(t.depth.t.as_image_copy(), t.under_depth.t.as_image_copy(), t.depth.t.size());
    }

    pub fn shafts(&self, enc: &mut CommandEncoder, s: &Shared, t: &Targets, light: &BindGroup) {
        self.full(enc, "light shafts", &self.p_march, &t.shafts.v, false, &[&s.bind, light, &t.b_march]);
        self.full(enc, "apply shafts", &self.p_apply, &t.lit.v, true, &[&s.bind, light, &t.b_apply]);
    }

    /// Temporal filter, bloom, exposure and grade. `k` alternates every frame.
    pub fn finish(&self, enc: &mut CommandEncoder, s: &Shared, t: &Targets, out: &TextureView, k: usize) {
        {
            let black = Some(Color::BLACK);
            let mut p = color_pass(enc, "temporal", &[(&t.hist[k].v, black), (&t.seen[k].v, black)], None);
            p.set_pipeline(&self.p_taa);
            p.set_bind_group(0, &s.bind, &[]);
            p.set_bind_group(1, &t.b_taa[k], &[]);
            p.draw(0..3, 0..1);
        }
        self.full(enc, "bloom down", &self.p_down, &t.bloom[0].v, false, &[&s.bind, &t.b_first[k]]);
        for i in 1..BLOOM {
            self.full(enc, "bloom down", &self.p_down, &t.bloom[i].v, false, &[&s.bind, &t.b_down[i - 1]]);
        }
        {
            let mut p = compute_pass(enc, "exposure");
            p.set_pipeline(&self.p_expose);
            p.set_bind_group(0, &s.bind, &[]);
            p.set_bind_group(1, &t.b_expose, &[]);
            p.dispatch_workgroups(1, 1, 1);
        }
        for i in (0..BLOOM - 1).rev() {
            let mut p = color_pass(enc, "bloom up", &[(&t.bloom[i].v, None)], None);
            p.set_pipeline(&self.p_up);
            p.set_blend_constant(Color { r: 0.6, g: 0.6, b: 0.6, a: 0.6 });
            p.set_bind_group(0, &s.bind, &[]);
            p.set_bind_group(1, &t.b_up[i], &[]);
            p.draw(0..3, 0..1);
        }
        self.full(enc, "final", &self.p_final, out, false, &[&s.bind, &t.b_final[k]]);
    }
}

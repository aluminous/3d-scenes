//! The waterfall: falling water and mist, drawn at half the size of the picture and laid over it.

use crate::frame::Frame;
use crate::gfx::*;
use crate::land::POOL;
use crate::post::{GBUF, Light, Targets};
use crate::shared::Shared;
use crate::wgsl::wgsl;
use glam::{Vec3, vec3};
use wgpu::*;

struct Sized {
    veil: Tex,
    b_veil: BindGroup,
    b_up: BindGroup,
}

pub struct Falls {
    l_veil: BindGroupLayout,
    l_up: BindGroupLayout,
    p_veil: RenderPipeline,
    p_up: RenderPipeline,
    water: Tex,
    brink: Buffer,
    sized: Option<Sized>,
}

impl Falls {
    /// `brink`: see fall_lib.wgsl.
    pub fn new(g: &Gfx, s: &Shared, mips: &MipGen, light: &Light, brink: &[[f32; 4]; 128]) -> Self {
        let f8 = TextureFormat::Rgba8Unorm;
        let size = Extent3d { width: 512, height: 512, depth_or_array_layers: 1 };
        let water = g.tex_full("falling water", size, 10, f8, STORE, TextureDimension::D2);
        let l = g.layout(CS, &[B::OutArr(f8)]);
        let m = g.shader("falling water", &[wgsl!("water_gen")]);
        let p = g.compute("falling water", &[&l], &m, "main");
        let b = g.bind("falling water", &l, &[R::V(&water.mip_arr(0))]);
        let steps = mips.prepare(g, &water);
        g.once(|enc| {
            let mut pass = g.compute_pass(enc, "falling water");
            pass.set_pipeline(&p);
            pass.set_bind_group(0, &b, &[]);
            pass.dispatch_workgroups(64, 64, 1);
            mips.run(&mut pass, f8, &steps);
        });
        let l_veil = g.layout(FS, &[B::Buf, B::Tex, B::Depth]);
        let m = g.shader("falls", &[wgsl!("common"), wgsl!("sky_lib"), wgsl!("light"), wgsl!("fall_lib"), wgsl!("falls")]);
        let p_veil = g.fullscreen("falls", &[&s.layout, &light.layout, &l_veil], &m, "fs", &[target(HDR)]);
        let l_up = g.layout(FS, &[B::Buf, B::Tex, B::Depth]);
        let m = g.shader("falls over all", &[wgsl!("common"), wgsl!("fall_lib"), wgsl!("falls_up")]);
        let over = BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::OneMinusSrcAlpha, operation: BlendOperation::Add };
        // the alpha of the picture is a mark for the temporal filter, which stays
        let keep = BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::One, operation: BlendOperation::Add };
        let lit = blended(HDR, BlendState { color: over, alpha: keep });
        let speed = blended(GBUF[3], BlendState::ALPHA_BLENDING);
        let p_up = g.fullscreen("falls over all", &[&s.layout, &light.layout, &l_up], &m, "fs", &[lit, speed]);
        let brink = g.buffer_init("brink", brink, BufferUsages::STORAGE);
        Self { l_veil, l_up, p_veil, p_up, water, brink, sized: None }
    }

    pub fn resize(&mut self, g: &Gfx, t: &Targets) {
        if let Some(s) = &self.sized {
            s.veil.t.destroy();
        }
        let veil = g.tex("falls", t.size.0.div_ceil(2), t.size.1.div_ceil(2), HDR, RT);
        let b_veil = g.bind("falls", &self.l_veil, &[R::B(&self.brink), R::V(&self.water.v), R::V(&t.depth.v)]);
        let b_up = g.bind("falls over all", &self.l_up, &[R::B(&self.brink), R::V(&veil.v), R::V(&t.depth.v)]);
        self.sized = Some(Sized { veil, b_veil, b_up });
    }

    /// The part of the picture where water or mist can be, in its halved size: x, y, width, height.
    fn part(f: &Frame, size: (u32, u32)) -> Option<[u32; 4]> {
        let (lo, hi) = (POOL + vec3(-80.0, -3.0, -40.0), POOL + vec3(120.0, 112.0, 72.0));
        let cam = f.cam.truncate();
        if cam.cmpge(lo - 1.0).all() && cam.cmple(hi + 1.0).all() {
            return Some([0, 0, size.0, size.1]);
        }
        let (mut a, mut b) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        let mut behind = 0;
        for k in 0..8 {
            let p = vec3(if k & 1 == 0 { lo.x } else { hi.x }, if k & 2 == 0 { lo.y } else { hi.y }, if k & 4 == 0 { lo.z } else { hi.z });
            let q = f.vp_cur * p.extend(1.0);
            if q.w < 0.1 {
                behind += 1;
                continue;
            }
            let q = q.truncate() / q.w;
            (a, b) = (a.min(q), b.max(q));
        }
        if behind == 8 {
            return None;
        }
        if behind > 0 {
            return Some([0, 0, size.0, size.1]);
        }
        let px = |v: f32, n: u32| ((v * 0.5 + 0.5) * n as f32).clamp(0.0, n as f32);
        let (x0, x1) = (px(a.x, size.0).floor() as u32, px(b.x, size.0).ceil() as u32);
        let (y0, y1) = (px(-b.y, size.1).floor() as u32, px(-a.y, size.1).ceil() as u32);
        (x1 > x0 && y1 > y0).then(|| [x0, y0, x1 - x0, y1 - y0])
    }

    pub fn draw(&self, g: &Gfx, enc: &mut CommandEncoder, s: &Shared, light: &Light, t: &Targets, f: &Frame) {
        let half = (t.size.0.div_ceil(2), t.size.1.div_ceil(2));
        let (Some(v), Some([x, y, w, h])) = (&self.sized, Self::part(f, half)) else { return };
        {
            let mut p = g.color_pass(enc, "falls", &[(&v.veil.v, Some(Color::TRANSPARENT))], None);
            p.set_scissor_rect(x, y, w, h);
            p.set_pipeline(&self.p_veil);
            p.set_bind_group(0, &s.bind, &[]);
            p.set_bind_group(1, &light.bind, &[]);
            p.set_bind_group(2, &v.b_veil, &[]);
            p.draw(0..3, 0..1);
        }
        let mut p = g.color_pass(enc, "falls over all", &[(&t.lit.v, None), (&t.gbuf[3].v, None)], None);
        let (x, y) = (x * 2, y * 2);
        p.set_scissor_rect(x, y, (w * 2).min(t.size.0 - x), (h * 2).min(t.size.1 - y));
        p.set_pipeline(&self.p_up);
        p.set_bind_group(0, &s.bind, &[]);
        p.set_bind_group(1, &light.bind, &[]);
        p.set_bind_group(2, &v.b_up, &[]);
        p.draw(0..3, 0..1);
    }
}

//! The waterfall: falling water and mist, drawn at half the size of the picture and laid over it.

use crate::frame::Frame;
use crate::gfx::*;
use crate::land::POOL;
use crate::noise::{Rng, h2, mix};
use crate::post::{GBUF, Light, Targets};
use crate::shared::Shared;
use crate::wgsl::wgsl;
use glam::{Vec2, Vec3, vec2, vec3};
use wgpu::*;

/// Texels along each side of the pattern of falling water, metres that it reaches across, and seconds along.
const N: usize = 512;
const WIDE: f32 = 27.0;
const LONG: f32 = 2.4;

/// What has been laid down on a sheet that repeats.
struct Sheet(Vec<f32>);

impl Sheet {
    fn new() -> Self {
        Self(vec![0.0; N * N])
    }

    /// A soft line from `p` along `d`, in texels.
    fn strand(&mut self, p: Vec2, d: Vec2, much: f32) {
        let steps = d.length().ceil().max(1.0);
        for k in 0..steps as usize {
            let t = (k as f32 + 0.5) / steps;
            let q = p + d * t + N as f32 * 8.0 - 0.5;
            let w = much * (4.0 * t * (1.0 - t)).sqrt();
            let (i, j) = (q.x as usize, q.y as usize);
            let (x, y) = (q.x.fract(), q.y.fract());
            let (i1, j1) = ((i + 1) % N, (j + 1) % N * N);
            let (i, j) = (i % N, j % N * N);
            self.0[j + i] += w * (1.0 - x) * (1.0 - y);
            self.0[j + i1] += w * x * (1.0 - y);
            self.0[j1 + i] += w * (1.0 - x) * y;
            self.0[j1 + i1] += w * x * y;
        }
    }

    /// Strands gathered into comets: a blunt, lumpy head that runs ahead, and a tail that spreads and tears behind it.
    /// `wide`: half of one in metres, `long` in seconds, how many strands a large one has, and how long these are.
    fn comets(&mut self, r: &mut Rng, count: usize, wide: f32, long: f32, strands: f32, strand: f32) {
        let all = N as f32;
        for _ in 0..count {
            let at = vec2(r.f(), r.f()) * all;
            let size = 0.35 + 0.9 * r.f().powf(2.2);
            let w = wide * size / WIDE * all;
            let l = long * size.powf(0.6) / LONG * all * r.range(0.7, 1.3);
            let lumps = [r.f() * 6.28, r.f() * 6.28, r.f() * 6.28];
            let bend = r.s() * 0.35;
            let bright = r.range(0.35, 1.0);
            for _ in 0..(strands * size * size) as usize {
                // across it, crowded in the middle, and back from its front
                let u = ((r.f() + r.f() + r.f() + r.f() - 2.0) * 0.73).clamp(-1.1, 1.1);
                let b = (-(1.0 - r.f()).ln() * 0.30).min(1.4);
                let nose = 0.16 * u.abs().powf(1.6)
                    + 0.05 * (u * 3.1 + lumps[0]).sin()
                    + 0.05 * (u * 7.1 + lumps[1]).sin()
                    + 0.03 * (u * 15.8 + lumps[2]).sin();
                let p = vec2(w * (u * (0.34 + 0.85 * b.powf(0.55)) + bend * b * b), -l * (nose + b));
                let back = strand * r.range(0.4, 1.4) * (0.35 + 1.3 * b) / LONG * all;
                let d = vec2(back / l * w * (u * 0.55 + (r.f() + r.f() - 1.0) * 0.4), -back);
                self.strand(at + p, d, bright * (-1.7 * b).exp() * r.range(0.6, 1.4));
            }
        }
    }
}

/// The pattern of falling water: across the fall, and along the time that the water has been falling. Red: large comets, green:
/// small ones, blue: strands that keep to their place, all as tenths of how thick the water lies; alpha: soft clouds.
fn pattern() -> Vec<[u8; 4]> {
    let all = N as f32;
    let mut r = Rng::new(431);
    let [mut big, mut small, mut thread] = [Sheet::new(), Sheet::new(), Sheet::new()];
    big.comets(&mut r, 70, 2.4, 0.55, 3600.0, 0.060);
    small.comets(&mut r, 620, 0.95, 0.24, 420.0, 0.030);
    let places: Vec<f32> = (0..150).map(|_| r.f() * all).collect();
    for _ in 0..9000 {
        let at = vec2(places[r.below(150)] + (r.f() + r.f() + r.f() - 1.5) * 6.4, r.f() * all);
        let long = 0.1 + r.f().powi(2);
        thread.strand(at, vec2(r.s() * 5.0, long / LONG * all), r.range(0.5, 1.0));
    }
    let cloud = |p: Vec2| {
        let (mut sum, mut a, mut n) = (0.0, 0.5, 5);
        for k in 0..4 {
            let q = p * n as f32;
            let (i, f) = (q.floor(), q - q.floor());
            let f = f * f * (3.0 - 2.0 * f);
            let v = |x: i32, y: i32| (h2((i.x as i32 + x) % n, (i.y as i32 + y) % n, 500 + k) >> 16) as f32 / 65535.0;
            sum += a * mix(mix(v(0, 0), v(1, 0), f.x), mix(v(0, 1), v(1, 1), f.x), f.y);
            (a, n) = (a * 0.5, n * 2);
        }
        sum / 0.9375
    };
    let byte = |v: f32| (v * 255.0 + 0.5) as u8;
    (0..N * N)
        .map(|k| {
            let c = cloud(vec2((k % N) as f32 + 0.5, (k / N) as f32 + 0.5) / all);
            [byte(big.0[k] * 0.1), byte(small.0[k] * 0.1), byte(thread.0[k] * 0.1), byte(c)]
        })
        .collect()
}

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
    billows: Tex,
    brink: Buffer,
    sized: Option<Sized>,
}

impl Falls {
    /// `brink`: see fall_lib.wgsl.
    pub fn new(g: &Gfx, s: &Shared, mips: &MipGen, light: &Light, brink: &[[f32; 4]; 128]) -> Self {
        let f8 = TextureFormat::Rgba8Unorm;
        let size = Extent3d { width: N as u32, height: N as u32, depth_or_array_layers: 1 };
        let water = g.tex_full("falling water", size, 10, f8, STORE | TextureUsages::COPY_DST, TextureDimension::D2);
        g.queue.write_texture(
            water.t.as_image_copy(),
            bytemuck::cast_slice(&pattern()),
            TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(N as u32 * 4), rows_per_image: None },
            size,
        );
        let size = Extent3d { width: 64, height: 64, depth_or_array_layers: 64 };
        let billows = g.tex_full("billows", size, 1, f8, STORE, TextureDimension::D3);
        let l = g.layout(CS, &[B::Out3(f8)]);
        let p = g.compute("billows", &[&l], &g.shader("billows", &[wgsl!("billow_gen")]), "main");
        let b = g.bind("billows", &l, &[R::V(&billows.v)]);
        let steps = mips.prepare(g, &water);
        g.once(|enc| {
            let mut pass = g.compute_pass(enc, "falling water");
            mips.run(&mut pass, f8, &steps);
            pass.set_pipeline(&p);
            pass.set_bind_group(0, &b, &[]);
            pass.dispatch_workgroups(16, 16, 16);
        });
        let l_veil = g.layout(FS, &[B::Buf, B::Tex, B::Depth, B::Tex3]);
        let m = g.shader("falls", &[wgsl!("common"), wgsl!("sky_lib"), wgsl!("light"), wgsl!("fall_lib"), wgsl!("falls")]);
        let p_veil = g.fullscreen("falls", &[&s.layout, &light.layout, &l_veil], &m, "fs", &[target(HDR)]);
        let l_up = g.layout(FS, &[B::Buf, B::Tex, B::Depth, B::Tex]);
        let m = g.shader("falls over all", &[wgsl!("common"), wgsl!("fall_lib"), wgsl!("falls_up")]);
        let over =
            BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::OneMinusSrcAlpha, operation: BlendOperation::Add };
        // the alpha of the picture is a mark for the temporal filter, which stays
        let keep = BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::One, operation: BlendOperation::Add };
        let lit = blended(HDR, BlendState { color: over, alpha: keep });
        let speed = blended(GBUF[3], BlendState::ALPHA_BLENDING);
        let p_up = g.fullscreen("falls over all", &[&s.layout, &light.layout, &l_up], &m, "fs", &[lit, speed]);
        let brink = g.buffer_init("brink", brink, BufferUsages::STORAGE);
        Self { l_veil, l_up, p_veil, p_up, water, billows, brink, sized: None }
    }

    pub fn resize(&mut self, g: &Gfx, t: &Targets) {
        if let Some(s) = &self.sized {
            s.veil.t.destroy();
        }
        let veil = g.tex("falls", t.size.0.div_ceil(2), t.size.1.div_ceil(2), HDR, RT);
        let b_veil = g.bind("falls", &self.l_veil, &[R::B(&self.brink), R::V(&self.water.v), R::V(&t.depth.v), R::V(&self.billows.v)]);
        let b_up = g.bind("falls over all", &self.l_up, &[R::B(&self.brink), R::V(&veil.v), R::V(&t.depth.v), R::V(&self.water.v)]);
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

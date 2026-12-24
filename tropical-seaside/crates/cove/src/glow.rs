//! Fire, sparks, smoke and fireflies, all computed from the clock.

use crate::gfx::*;
use crate::noise::Rng;
use crate::post::{Light, Targets};
use crate::shared::Shared;
use crate::terrain::Terrain;
use crate::wgsl::wgsl;
use glam::{Vec3, vec2};
use wgpu::*;

pub struct Glow {
    motes: Buffer,
    count: u32,
    layout: BindGroupLayout,
    pipe: RenderPipeline,
    bind: Option<BindGroup>,
}

impl Glow {
    pub fn new(g: &Gfx, s: &Shared, light: &Light, land: &Terrain, fire: Vec3) -> Self {
        let mut r = Rng::new(5);
        let mut motes: Vec<[f32; 8]> = vec![];
        let mut add = |p: Vec3, size: f32, kind: u32, seed: f32| motes.push([p.x, p.y, p.z, size, kind as f32, seed, 0.0, 0.0]);
        for i in 0..18 {
            add(fire, 0.30, 2, i as f32 / 18.0);
        }
        add(fire, 1.0, 0, 0.0);
        for _ in 0..54 {
            add(fire, 0.0052, 1, r.f());
        }
        // fireflies keep to the shade and the undergrowth
        let mut n = 0;
        while n < 130 {
            let p = vec2(r.range(-22.0, 22.0), r.range(6.0, 30.0));
            let c = land.cover_at(p);
            if c[0].max(c[2]) > 0.35 {
                add(land.on_ground(p.x, p.y) + Vec3::Y * r.range(0.4, 2.6), 0.014, 3, r.f());
                n += 1;
            }
        }
        let layout = g.layout(VF, &[B::Buf, B::Depth]);
        let m = g.shader("glow", &[wgsl!("common"), wgsl!("sky_lib"), wgsl!("light"), wgsl!("glow")]);
        // The picture's alpha is free to carry a mark: below zero means a spark is here, which the temporal
        // filter must not smear. The least value wins, so smoke in front does not wipe it out.
        let marked = BlendState {
            color: BlendComponent::OVER,
            alpha: BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::One, operation: BlendOperation::Min },
        };
        let pipe = g.raster(Raster {
            label: "glow",
            layouts: &[&s.layout, &light.layout, &layout],
            targets: &[blended(HDR, marked)],
            depth: Some((DEPTH, false, CompareFunction::Greater)),
            topology: PrimitiveTopology::TriangleStrip,
            ..Raster::new(&m)
        });
        Self { count: motes.len() as u32, motes: g.buffer_init("motes", &motes, BufferUsages::STORAGE), layout, pipe, bind: None }
    }

    pub fn attach(&mut self, g: &Gfx, t: &Targets) {
        self.bind = Some(g.bind("glow", &self.layout, &[R::B(&self.motes), R::V(&t.under_depth.v)]));
    }

    pub fn draw(&self, enc: &mut CommandEncoder, s: &Shared, t: &Targets, light: &BindGroup) {
        let mut p = color_pass(enc, "glow", &[(&t.lit.v, None)], Some((&t.depth.v, None)));
        p.set_pipeline(&self.pipe);
        p.set_bind_group(0, &s.bind, &[]);
        p.set_bind_group(1, light, &[]);
        p.set_bind_group(2, self.bind.as_ref().unwrap(), &[]);
        p.draw(0..4, 0..self.count);
    }
}

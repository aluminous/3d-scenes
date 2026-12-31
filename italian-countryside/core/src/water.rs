//! The surface of the pool, of the stream that leaves it, and of the river above the waterfall.

use crate::gfx::*;
use crate::ground::Maps;
use crate::land::{LIP, LIP_WIDE, Land, POOL, POOL_R, STREAM, stream_at, stream_level, stream_white, streamed};
use crate::noise::{mix, smooth};
use crate::post::GBUF;
use crate::shared::Shared;
use crate::sight::Sight;
use crate::wgsl::wgsl;
use glam::{Vec2, Vec3, vec2, vec3};
use wgpu::*;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    pos: [f32; 3],
    /// Metres a second along x and z, how churned up it is, how rough its ripples are.
    flow: [f32; 4],
}

/// A stretch of water that is drawn at once.
struct Part {
    mid: Vec3,
    half: Vec3,
    idx: std::ops::Range<u32>,
}

pub struct Water {
    verts: Buffer,
    idx: Buffer,
    parts: Vec<Part>,
    seen: Vec<std::ops::Range<u32>>,
    pipe: RenderPipeline,
}

impl Water {
    /// `edge`, `brink`: where the river goes over the rock, see `Wall::brink`.
    pub fn new(g: &Gfx, s: &Shared, maps: &Maps, land: &Land, edge: Vec3, brink: &[[f32; 4]; 128]) -> Self {
        let mut verts: Vec<Vertex> = vec![];
        let mut idx: Vec<u32> = vec![];
        let mut parts = vec![];
        let mut sheet = |rows: &[Vec<Vertex>]| {
            for part in rows.windows(2).collect::<Vec<_>>().chunks(12) {
                let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
                let first = idx.len() as u32;
                for pair in part {
                    let base = verts.len() as u32;
                    let n = pair[0].len() as u32;
                    for v in pair[0].iter().chain(&pair[1]) {
                        (lo, hi) = (lo.min(v.pos.into()), hi.max(v.pos.into()));
                        verts.push(*v);
                    }
                    for k in 0..n - 1 {
                        let (a, b, c, d) = (base + k, base + k + 1, base + n + k, base + n + k + 1);
                        idx.extend([a, b, c, b, d, c]);
                    }
                }
                parts.push(Part { mid: (lo + hi) * 0.5, half: (hi - lo) * 0.5 + 0.1, idx: first..idx.len() as u32 });
            }
        };

        // the pool, in rings; the water runs away from where it falls and then towards the stream
        let mid = vec2(POOL.x, POOL.z);
        let hit = vec2(edge.x, edge.z + 14.5);
        let out = (vec2(STREAM[1][0], STREAM[1][1]) - mid).normalize();
        let rings: Vec<Vec<Vertex>> = (0..=16)
            .map(|j| {
                (0..=64)
                    .map(|k| {
                        let a = k as f32 / 64.0 * std::f32::consts::TAU;
                        let r = (j as f32 / 16.0).powf(0.8) * (POOL_R + 5.0);
                        let p = mid + vec2(a.cos(), a.sin()) * r;
                        // the fall is as wide as the edge
                        let q = vec2((p.x - hit.x) - (p.x - hit.x).clamp(-LIP_WIDE * 0.5, LIP_WIDE * 0.5), p.y - hit.y);
                        let d = q.length();
                        let speed = q.normalize_or_zero() * 2.6 * (-d / 14.0).exp() + out * 0.7;
                        let churn = (-(d / 13.0).powi(2)).exp() + 0.42 * (-d / 26.0).exp();
                        Vertex { pos: [p.x, POOL.y, p.y], flow: [speed.x, speed.y, churn.min(1.1), 0.35 + 0.65 * (-d / 12.0).exp()] }
                    })
                    .collect()
            })
            .collect();
        sheet(&rings);

        // the stream
        let last = STREAM.len() - 1;
        let mut rows = vec![];
        let mut t = 0.42;
        while t < last as f32 - 0.01 {
            let (a, b) = (streamed(t), streamed(t + 0.01));
            let along = (b - a).normalize_or(Vec2::X);
            let row = (0..=14)
                .map(|k| {
                    let s = k as f32 / 7.0 - 1.0;
                    // vec2::perp turns to the right here, so that triangles face up
                    let p = a + along.perp() * s * 11.0;
                    let (_, t) = stream_at(p);
                    let white = stream_white(t);
                    let speed = along * mix(1.3, 0.5, s * s) * (1.0 + 1.3 * white);
                    let churn = 0.10 + 0.80 * white + 0.40 * smooth(1.1, 0.42, t);
                    Vertex { pos: [p.x, stream_level(t), p.y], flow: [speed.x, speed.y, churn.min(0.92), 0.30 + 0.55 * white] }
                })
                .collect::<Vec<_>>();
            rows.push(row);
            t += mix(1.1, 3.5, smooth(6.5, 9.0, t)) / (b - a).length().max(1e-3) * 0.01;
        }
        sheet(&rows);

        // the river above, as wide as the edge, which it reaches where the water begins to fall
        let half = LIP_WIDE * 0.5 + 1.0;
        let rows: Vec<Vec<Vertex>> = (0..60)
            .rev()
            .map(|j| {
                let back = if j == 0 { 0.0 } else { 0.8 + (j as f32 - 1.0) * 4.0 };
                let x = LIP.x + 14.0 * ((back / 47.0).sin() * smooth(0.0, 60.0, back));
                let bed = land.smooth_height(vec2(x, edge.z - 6.0 - back));
                let level = mix(edge.y, bed + 1.1, smooth(0.0, 14.0, back));
                let wide = half - 5.0 * smooth(4.0, 40.0, back);
                (0..=40)
                    .map(|k| {
                        let s = 1.0 - k as f32 / 20.0;
                        let at = brink[(((-s * half / (LIP_WIDE * 0.5 + 12.0)) * 0.5 + 0.5) * 128.0) as usize];
                        let near = smooth(5.0, 0.0, back);
                        let speed = mix(1.2, 3.3, smooth(12.0, 0.0, back));
                        let p = [x - s * wide, level + at[0] * near, edge.z + at[1] * near - back];
                        Vertex { pos: p, flow: [0.0, speed, 0.22 + 0.45 * smooth(9.0, 0.0, back), 0.5] }
                    })
                    .collect()
            })
            .collect();
        sheet(&rows);

        let m = g.shader("water", &[wgsl!("common"), wgsl!("land"), wgsl!("gbuf"), wgsl!("water")]);
        let attrs = vertex_attr_array![0 => Float32x3, 1 => Float32x4];
        let buffers = [Some(VertexBufferLayout { array_stride: 28, step_mode: VertexStepMode::Vertex, attributes: &attrs })];
        let pipe = g.raster(Raster {
            label: "water",
            layouts: &[&s.layout, &maps.layout],
            targets: &GBUF.map(target),
            buffers: &buffers,
            depth: Some((DEPTH, true, CompareFunction::Greater)),
            ..Raster::new(&m)
        });
        Self {
            verts: g.buffer_init("water", &verts, BufferUsages::VERTEX),
            idx: g.buffer_init("water", &idx, BufferUsages::INDEX),
            parts,
            seen: vec![],
            pipe,
        }
    }

    pub fn choose(&mut self, eye: &Sight) {
        self.seen.clear();
        self.seen.extend(self.parts.iter().filter(|p| eye.sees_box(p.mid, p.half)).map(|p| p.idx.clone()));
    }

    pub fn draw(&self, p: &mut RenderPass) {
        if self.seen.is_empty() {
            return;
        }
        p.set_pipeline(&self.pipe);
        p.set_vertex_buffer(0, self.verts.slice(..));
        p.set_index_buffer(self.idx.slice(..), IndexFormat::Uint32);
        self.seen.iter().for_each(|d| p.draw_indexed(d.clone(), 0, 0..1));
    }
}

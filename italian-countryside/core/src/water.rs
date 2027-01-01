//! The surface of the pool, of the stream that leaves it, and of the river above the waterfall.

use crate::gfx::*;
use crate::ground::Maps;
use crate::land::{LIP, LIP_WIDE, Land, POOL, POOL_R, STREAM, stream_at, stream_level, stream_white, streamed};
use crate::noise::{fbm2, mix, smooth};
use crate::post::GBUF;
use crate::shared::Shared;
use crate::sight::Sight;
use crate::wgsl::wgsl;
use glam::{Vec2, Vec3, Vec4, vec2};
use wgpu::*;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    pos: [f32; 3],
    /// Metres a second along x and z, how churned up it is, how rough its ripples are.
    flow: [f32; 4],
    /// How much it falls on a metre to the south.
    tilt: f32,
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
                        Vertex {
                            pos: [p.x, POOL.y, p.y],
                            flow: [speed.x, speed.y, churn.min(1.1), 0.35 + 0.65 * (-d / 12.0).exp()],
                            tilt: 0.0,
                        }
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
                    Vertex { pos: [p.x, stream_level(t), p.y], flow: [speed.x, speed.y, churn.min(0.92), 0.30 + 0.55 * white], tilt: 0.0 }
                })
                .collect::<Vec<_>>();
            rows.push(row);
            t += mix(1.1, 3.5, smooth(6.5, 9.0, t)) / (b - a).length().max(1e-3) * 0.01;
        }
        sheet(&rows);

        // the river above, as wide as the edge; it bends over that as clear water, which is lost behind the white
        let half = LIP_WIDE * 0.5;
        let across = |s: f32| {
            let x = ((s / (half + 12.0) * 0.5 + 0.5) * 128.0 - 0.5).clamp(0.0, 126.99);
            Vec4::from(brink[x as usize]).lerp(brink[x as usize + 1].into(), x.fract())
        };
        let upstream =
            (0..60).rev().map(|j| (if j < 7 { [0.0, 0.4, 0.9, 1.6, 2.6, 4.0, 5.8][j] } else { 8.0 + (j - 7) as f32 * 4.0 }, 0.0));
        let falling = [0.07, 0.14, 0.22, 0.32, 0.44, 0.58, 0.75, 0.95].map(|t| (0.0, t));
        let rows: Vec<Vec<Vertex>> = upstream
            .chain(falling)
            .map(|(back, t): (f32, f32)| {
                let x = LIP.x + 14.0 * ((back / 47.0).sin() * smooth(0.0, 60.0, back));
                let bed = land.smooth_height(vec2(x, edge.z - 6.0 - back));
                let level = mix(edge.y, bed + 1.1, smooth(0.0, 14.0, back)) + 0.35 * smooth(0.0, 6.0, back);
                let near = smooth(6.0, 0.0, back);
                (-48..=48)
                    .map(|k| {
                        let s = k as f32 / 48.0 * (half + 0.8);
                        // it hides under the rock beside it and between its streams
                        let runs = smooth(0.06, 0.40, across(s).z);
                        let at = across(s.clamp(1.0 - half, half - 1.0));
                        let wave = 0.17 * fbm2(vec2(s / 1.5, back / 3.0), 2, 78) * smooth(14.0, 1.0, back);
                        let y = level + (at.x - (1.0 - runs)) * near + wave - 0.5 * 9.81 * t * t;
                        let z = edge.z + at.y * near - back + (at.w * t - 1.5 * smooth(0.5, 0.95, t)) * runs - (1.0 - runs) * near;
                        let speed = mix(1.2, 3.3, smooth(12.0, 0.0, back));
                        let churn = 0.25 + 0.55 * smooth(12.0, 0.0, back) + 0.20 * t;
                        Vertex {
                            pos: [x + s * (1.0 - 0.24 * smooth(4.0, 40.0, back)), y, z],
                            flow: [0.0, speed, churn, 0.5],
                            tilt: 9.81 * t / at.w,
                        }
                    })
                    .collect()
            })
            .collect();
        sheet(&rows);

        let m = g.shader("water", &[wgsl!("common"), wgsl!("land"), wgsl!("gbuf"), wgsl!("rock"), wgsl!("water")]);
        let attrs = vertex_attr_array![0 => Float32x3, 1 => Float32x4, 2 => Float32];
        let buffers = [Some(VertexBufferLayout { array_stride: 32, step_mode: VertexStepMode::Vertex, attributes: &attrs })];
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

//! Draws the ground as rings of a grid round the eye, each twice as coarse as the one inside it.

use crate::assets::Set;
use crate::frame::CASCADES;
use crate::gfx::*;
use crate::land::{self, Cover, Land, N};
use crate::post::GBUF;
use crate::shadows::BIAS;
use crate::shared::Shared;
use crate::sight::Sight;
use crate::stage::Copies;
use crate::wgsl::wgsl;
use glam::{Vec2, Vec3, vec2, vec3};
use wgpu::*;

/// Cells along each side of a block, and blocks along each side of a ring.
const CELLS: u32 = 16;
const BLOCKS: i32 = 8;
/// Metres to a cell of the finest ring, and how many rings there are.
const FINEST: f32 = 0.125;
const RINGS: i32 = 11;
/// Room for blocks in the picture and in all shadows.
const MOST: usize = (BLOCKS * BLOCKS * RINGS) as usize * (CASCADES + 1);

/// Group 1 of whatever is on the land: its maps, the scans, and the copies of all things.
pub struct Maps {
    pub layout: BindGroupLayout,
    pub bind: BindGroup,
}

impl Maps {
    /// `shade`: how much of the sky trees leave to the ground, for every cell of the near map.
    #[allow(clippy::too_many_arguments)]
    pub fn new(g: &Gfx, s: &Shared, land: &Land, shade: &[f32], mat: &Set, plants: &Set, afar: &Set, copies: &Copies) -> Self {
        let n = N as u32;
        let up = TEX | TextureUsages::COPY_DST;
        let heights = |label, v: &[f32]| {
            let t = g.tex(label, n, n, TextureFormat::R32Float, up);
            g.upload(&t.t, v, n * 4);
            t
        };
        let near = heights("heights", &land.near);
        let far = heights("far heights", &land.far);
        // slopes, from the heights on both sides
        let lie = |label, v: &[f32], step: f32, more: &dyn Fn(usize, usize) -> [f32; 2]| {
            let mut out = Vec::with_capacity(N * N);
            for y in 0..N {
                for x in 0..N {
                    let at = |a: usize, b: usize| v[b.min(N - 1) * N + a.min(N - 1)];
                    let dx = at(x + 1, y) - at(x.saturating_sub(1), y);
                    let dz = at(x, y + 1) - at(x, y.saturating_sub(1));
                    let up = vec3(-dx, 2.0 * step, -dz).normalize();
                    let [a, b] = more(x, y);
                    out.push([up.x, up.z, a, b].map(half));
                }
            }
            let t = g.tex(label, n, n, HDR, up);
            g.upload(&t.t, &out, n * 8);
            t
        };
        let near_lie = lie("lie of the land", &land.near, land::NEAR_STEP, &|x, y| {
            [land.lane[y * N + x], openness(&land.near, x, y) * shade[y * N + x]]
        });
        let far_lie = lie("lie of the far land", &land.far, land::FAR_STEP, &|x, y| {
            let (at, k) = ((vec2(x as f32, y as f32) + 0.5) * land::FAR_STEP - land::FAR_HALF, y * N + x);
            let slope =
                vec2(land.far[(k + 1).min(N * N - 1)] - land.far[k], land.far[(k + N).min(N * N - 1)] - land.far[k]) / land::FAR_STEP;
            [land::wooded(at, slope.length()), 1.0]
        });
        let cover = g.tex_full(
            "cover",
            Extent3d { width: n, height: n, depth_or_array_layers: 3 },
            1,
            TextureFormat::Rgba8Unorm,
            up,
            TextureDimension::D2,
        );
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        let first = land.cover.iter().map(|c: &Cover| [c.tall, c.wheat, c.wood, c.bare].map(byte));
        let second = land.cover.iter().map(|c| [c.dry, c.poppies, c.daisies, c.tone].map(byte));
        // how high the water stands beside pool and stream: metres above -64, and what is left in parts of 256
        let block = |k: usize| land::along(land::STREAM, land::near_place(k % 64 * 16 + 8, k / 64 * 16 + 8)).0 < 70.0;
        let watered: Vec<bool> = (0..64 * 64).map(block).collect();
        let third = (0..N * N).map(|k| {
            let (x, y) = (k % N, k / N);
            let level = watered[y / 16 * 64 + x / 16].then(|| land::level(land::near_place(x, y), 4.0)).flatten();
            let [high, low] = level.map_or(0, |l| ((l + 64.0) * 256.0) as u16).to_be_bytes();
            [high, low, 0, 0]
        });
        let texels: Vec<[u8; 4]> = first.chain(second).chain(third).collect();
        g.queue.write_texture(
            cover.t.as_image_copy(),
            bytemuck::cast_slice(&texels),
            TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(n * 4), rows_per_image: Some(n) },
            cover.t.size(),
        );
        let layout = g.layout(
            VF,
            &[
                B::TexNf,
                B::TexNf,
                B::Tex,
                B::Tex,
                B::TexArr,
                B::TexArr,
                B::TexArr,
                B::TexArr,
                B::TexArr,
                B::Buf,
                B::Buf,
                B::Tex,
                B::TexArr,
                B::TexArr,
            ],
        );
        let bind = |turf: &Tex| {
            g.bind(
                "land",
                &layout,
                &[
                    R::V(&near.v),
                    R::V(&far.v),
                    R::V(&near_lie.v),
                    R::V(&far_lie.v),
                    R::V(&cover.v),
                    R::V(&mat.c.v),
                    R::V(&mat.n.v),
                    R::V(&plants.c.v),
                    R::V(&plants.n.v),
                    R::B(&copies.insts),
                    R::B(&copies.listed),
                    R::V(&turf.v),
                    R::V(&afar.c.v),
                    R::V(&afar.n.v),
                ],
            )
        };
        // the colour of the turf is drawn once from the other maps
        let f8 = TextureFormat::Rgba8Unorm;
        let turf = g.tex("turf", n, n, f8, TEX | TextureUsages::RENDER_ATTACHMENT);
        let none = bind(&g.tex("no turf yet", 1, 1, f8, TEX));
        let m = g.shader("turf", &[wgsl!("common"), wgsl!("land"), wgsl!("turf")]);
        let p = g.fullscreen("turf", &[&s.layout, &layout], &m, "fs", &[target(f8)]);
        g.once(|enc| {
            let mut pass = g.color_pass(enc, "turf", &[(&turf.v, Some(Color::BLACK))], None);
            pass.set_pipeline(&p);
            pass.set_bind_group(0, &s.bind, &[]);
            pass.set_bind_group(1, &none, &[]);
            pass.draw(0..3, 0..1);
        });
        let bind = bind(&turf);
        Self { layout, bind }
    }
}

/// How much of the sky a place sees, from the slopes around it.
fn openness(v: &[f32], x: usize, y: usize) -> f32 {
    let at = |a: i32, b: i32| v[b.clamp(0, N as i32 - 1) as usize * N + a.clamp(0, N as i32 - 1) as usize];
    let (x, y) = (x as i32, y as i32);
    let h = at(x, y);
    let mut hidden = 0.0;
    for (dx, dy) in [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)] {
        let mut top = 0.0f32;
        for k in [2, 5, 11, 24, 50] {
            let far = k as f32 * land::NEAR_STEP * if dx * dy == 0 { 1.0 } else { std::f32::consts::SQRT_2 };
            top = top.max((at(x + dx * k, y + dy * k) - h) / far);
        }
        hidden += top / (1.0 + top * top).sqrt();
    }
    1.0 - hidden / 8.0
}

/// A number with 16 bits.
pub fn half(v: f32) -> u16 {
    let bits = v.to_bits();
    let sign = (bits >> 16 & 0x8000) as u16;
    let e = (bits >> 23 & 255) as i32 - 112;
    match e {
        ..=0 => sign,
        31.. => sign | 0x7bff,
        _ => sign | (e as u16) << 10 | (bits >> 13 & 0x3ff) as u16,
    }
}

type Block = [f32; 6];

pub struct Ground {
    corners: Buffer,
    index: Buffer,
    blocks: Buffer,
    count: u32,
    p_main: RenderPipeline,
    p_cast: RenderPipeline,
    /// Lowest and highest ground in squares of the near map, for leaving out what is not in view.
    bounds: Vec<[f32; 2]>,
    draws: [std::ops::Range<u32>; CASCADES + 1],
    list: Vec<Block>,
    pub drawn: u32,
}

/// Cells of the near map to a square of `Ground::bounds`.
const SQUARE: usize = 16;

impl Ground {
    pub fn new(g: &Gfx, s: &Shared, maps: &Maps, land: &Land, light: &BindGroupLayout) -> Self {
        let mut corners = vec![];
        let mut index = vec![];
        for j in 0..=CELLS {
            for i in 0..=CELLS {
                corners.push([i as f32, j as f32]);
                if i < CELLS && j < CELLS {
                    let a = j * (CELLS + 1) + i;
                    // the diagonals alternate, so that ridges do not lean one way
                    let (b, c, d) = (a + 1, a + CELLS + 1, a + CELLS + 2);
                    if (i + j) % 2 == 0 {
                        index.extend([a, c, b, b, c, d]);
                    } else {
                        index.extend([a, c, d, a, d, b]);
                    }
                }
            }
        }
        let m = g.shader("ground", &[wgsl!("common"), wgsl!("land"), wgsl!("gbuf"), wgsl!("rock"), wgsl!("ground")]);
        let a = vertex_attr_array![0 => Float32x2];
        let b = vertex_attr_array![1 => Float32x4, 2 => Float32x2];
        let buffers = [
            Some(VertexBufferLayout { array_stride: 8, step_mode: VertexStepMode::Vertex, attributes: &a }),
            Some(VertexBufferLayout { array_stride: 24, step_mode: VertexStepMode::Instance, attributes: &b }),
        ];
        let near = Some((DEPTH, true, CompareFunction::Greater));
        let p_main = g.raster(Raster {
            label: "ground",
            layouts: &[&s.layout, &maps.layout],
            targets: &GBUF.map(target),
            buffers: &buffers,
            depth: near,
            cull: Some(Face::Back),
            ..Raster::new(&m)
        });
        let p_cast = g.raster(Raster {
            label: "ground shadows",
            layouts: &[&s.layout, &maps.layout, light],
            vs: "vs_shadow",
            fs: None,
            buffers: &buffers,
            depth: near,
            bias: BIAS,
            ..Raster::new(&m)
        });
        let squares = N / SQUARE;
        let bounds = (0..squares * squares)
            .map(|k| {
                let (mut lo, mut hi) = (f32::MAX, f32::MIN);
                for y in 0..=SQUARE {
                    for x in 0..=SQUARE {
                        let (a, b) = ((k % squares * SQUARE + x).min(N - 1), (k / squares * SQUARE + y).min(N - 1));
                        let h = land.near[b * N + a];
                        (lo, hi) = (lo.min(h), hi.max(h));
                    }
                }
                [lo, hi]
            })
            .collect();
        Self {
            corners: g.buffer_init("corners", &corners, BufferUsages::VERTEX),
            count: index.len() as u32,
            index: g.buffer_init("corner order", &index, BufferUsages::INDEX),
            blocks: g.buffer("blocks", (MOST * std::mem::size_of::<Block>()) as u64, BufferUsages::VERTEX | BufferUsages::COPY_DST),
            p_main,
            p_cast,
            bounds,
            draws: Default::default(),
            list: vec![],
            drawn: 0,
        }
    }

    /// Lowest and highest ground in a square with corner `o` and side `size`.
    fn span(&self, o: Vec2, size: f32) -> [f32; 2] {
        let squares = (N / SQUARE) as i32;
        let side = SQUARE as f32 * land::NEAR_STEP;
        let (a, b) = (((o + land::NEAR_HALF) / side).floor().as_ivec2(), ((o + size + land::NEAR_HALF) / side).floor().as_ivec2());
        if a.min_element() < 0 || b.max_element() >= squares {
            return [-40.0, 1100.0];
        }
        let mut out = [f32::MAX, f32::MIN];
        for y in a.y..=b.y {
            for x in a.x..=b.x {
                let [lo, hi] = self.bounds[(y * squares + x) as usize];
                out = [out[0].min(lo), out[1].max(hi)];
            }
        }
        [out[0] - 0.4, out[1] + 0.4]
    }

    /// Chooses the blocks for the picture and for the shadows that are due.
    pub fn choose(&mut self, g: &Gfx, eye: Vec3, picture: &Sight, shadows: &[Option<Sight>; CASCADES]) {
        self.list.clear();
        let eye = vec2(eye.x, eye.z);
        let ring = |k: i32| {
            let step = FINEST * (1 << k) as f32;
            let block = step * CELLS as f32;
            // on the lattice of the next ring's blocks, so that the hole in it is made of whole ones
            let middle = (eye / (block * 2.0)).round() * block * 2.0;
            (step, block, middle)
        };
        let mut views: Vec<Option<(&Sight, i32)>> = vec![Some((picture, 0))];
        // shadows do not need the finest rings
        views.extend(shadows.iter().enumerate().map(|(i, s)| s.as_ref().map(|s| (s, i as i32 + 1))));
        for (v, view) in views.into_iter().enumerate() {
            let first = self.list.len() as u32;
            if let Some((sight, from)) = view {
                for k in from..RINGS {
                    let (step, block, middle) = ring(k);
                    let inner = (k > from).then(|| ring(k - 1));
                    for j in 0..BLOCKS {
                        for i in 0..BLOCKS {
                            let o = middle + (vec2(i as f32, j as f32) - BLOCKS as f32 * 0.5) * block;
                            if let Some((_, b, m)) = inner {
                                let q = (o + block * 0.5 - m).abs().max_element();
                                if q < b * BLOCKS as f32 * 0.5 {
                                    continue;
                                }
                            }
                            let [lo, hi] = self.span(o, block);
                            let c = vec3(o.x + block * 0.5, (lo + hi) * 0.5, o.y + block * 0.5);
                            if sight.sees_box(c, vec3(block * 0.5, (hi - lo) * 0.5, block * 0.5)) {
                                self.list.push([o.x, o.y, step, block * BLOCKS as f32 * 0.5, middle.x, middle.y]);
                            }
                        }
                    }
                }
            }
            self.draws[v] = first..self.list.len() as u32;
        }
        self.drawn = self.draws[0].len() as u32 * self.count / 3;
        g.queue.write_buffer(&self.blocks, 0, bytemuck::cast_slice(&self.list));
    }

    /// `view`: 0 the picture, then the shadows. The land's group has to be bound.
    pub fn draw(&self, p: &mut RenderPass, view: usize) {
        if self.draws[view].is_empty() {
            return;
        }
        p.set_pipeline(if view == 0 { &self.p_main } else { &self.p_cast });
        p.set_vertex_buffer(0, self.corners.slice(..));
        p.set_vertex_buffer(1, self.blocks.slice(..));
        p.set_index_buffer(self.index.slice(..), IndexFormat::Uint32);
        p.draw_indexed(0..self.count, 0, self.draws[view].clone());
    }
}

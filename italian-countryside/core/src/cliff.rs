//! The rock wall at the waterfall. Maps of heights cannot show it, so that it is a surface of its own that stands in front of the
//! steep step in the land: beds of rock that dip to the west, broken into blocks, with ledges between them.

use crate::frame::CASCADES;
use crate::gfx::*;
use crate::ground::Maps;
use crate::land::{LIP, LIP_WIDE, Land, scarp_foot};
use crate::noise::{fbm2, h2, mix, smooth};
use crate::post::GBUF;
use crate::shadows::BIAS;
use crate::shared::Shared;
use crate::sight::Sight;
use crate::wgsl::wgsl;
use glam::{Vec2, Vec3, vec2, vec3};
use wgpu::*;

/// How far it goes to both sides of the waterfall, metres between its points, and points to a block that is drawn at once.
const REACH: f32 = 189.0;
const STEP: f32 = 0.7;
const BLOCK: usize = 30;
/// Every so many points are used from afar, and from how far away.
const COARSE: usize = 3;
const FAR: f32 = 210.0;
/// How far back the profile of the land is looked at, in half metres.
const DEEP: usize = 300;
/// Rows that go back over the edge: how far from it, and how deep under the ground.
const OVER: [(f32, f32); 5] = [(0.8, 0.05), (2.2, 0.05), (4.4, 0.15), (7.5, 0.5), (12.0, 1.6)];

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    pos: [f32; 3],
    nrm: [i8; 4],
}

struct Block {
    mid: Vec3,
    half: Vec3,
    /// Fine and coarse.
    idx: [std::ops::Range<u32>; 2],
}

pub struct Cliff {
    verts: Buffer,
    idx: Buffer,
    blocks: Vec<Block>,
    p_main: RenderPipeline,
    p_cast: RenderPipeline,
    draws: [Vec<std::ops::Range<u32>>; CASCADES + 1],
    pub drawn: usize,
}

/// The bed of rock at a point of the wall, by the height at which it passes behind the middle of the waterfall.
fn bed(x: f32, y: f32) -> f32 {
    y + 0.17 * (x - LIP.x) + 2.4 * fbm2(vec2(x / 45.0, y / 45.0), 2, 204)
}

/// How high a bed lies at `x`.
fn height_of(bed_: f32, x: f32) -> f32 {
    (0..5).fold(bed_ - 0.17 * (x - LIP.x), |y, _| y + bed_ - bed(x, y))
}

/// How far the rock stands out from the wall, in metres, and how much of it there is; `steep`: how much the land rises there on a metre.
fn rock(x: f32, y: f32, steep: f32) -> (f32, f32) {
    let warp = fbm2(vec2(x / 60.0, y / 60.0), 3, 201);
    // buttresses and gullies
    let a = fbm2(vec2(x / 36.0 + warp * 0.5, y / 150.0), 4, 202);
    let b = fbm2(vec2(x / 15.0 + warp * 0.9, y / 48.0), 3, 203);
    let mut d = 3.4 + 5.2 * a + 2.3 * b;
    // beds of rock, each broken into blocks that stand out by different amounts
    let lay = bed(x, y);
    for (thick, out, wide, seed) in [(6.3, 1.9, 15.0, 205u32), (2.6, 1.05, 6.5, 206), (1.5, 0.55, 3.4, 207)] {
        let k = lay / thick + 0.3 * fbm2(vec2(x / (wide * 4.0), lay / (thick * 3.0)), 2, seed + 10);
        let i = k.floor();
        let f = k - i;
        let row = |i: f32| {
            let c = x / wide + (h2(i as i32, 3, seed) & 255) as f32 / 37.0;
            let j = c.floor();
            let v = |j: f32| (h2(i as i32, j as i32, seed) >> 16) as f32 / 65535.0;
            mix(v(j), v(j + 1.0), smooth(0.84, 1.0, c - j))
        };
        d += out * (mix(row(i), row(i + 1.0), smooth(0.80, 1.0, f)) - 0.5 + 0.22 * f);
    }
    // the water has worn a flat channel
    let at = (x - LIP.x).abs();
    d = mix(d, 0.9 + 0.22 * (d - 3.4), smooth(LIP_WIDE * 0.5 + 9.0, LIP_WIDE * 0.5 - 2.0, at));
    // it runs out in single crags where the slope is gentle enough for grass
    let near = smooth(0.85, 1.45, steep + 0.75 * warp + 0.35 * b) * smooth(REACH - 4.0, REACH - 24.0, at);
    (d.max(0.4) * near - 2.6 * (1.0 - near), near)
}

/// Rocks that part the water at its edge, from west to east: how far from the middle, half as wide as they are, how high.
pub const PARTS: [(f32, f32, f32); 6] =
    [(-14.8, 0.8, 0.9), (-9.3, 1.1, 1.2), (-2.6, 0.5, 0.6), (5.8, 1.5, 1.4), (11.6, 0.6, 0.8), (16.4, 0.8, 1.0)];
/// Between them the edge is broken into ledges: how much higher each is than the edge on the whole, and how much farther in front.
/// The outer ones are low, or the water would stand higher than its banks.
const LEDGES: [(f32, f32); 7] = [(-0.7, -1.0), (0.3, 0.9), (-0.4, -0.9), (-0.8, 0.9), (0.6, -1.4), (0.1, 1.1), (-0.6, -0.6)];

fn parting(s: f32) -> f32 {
    PARTS.iter().map(|(at, half, high)| high * smooth(1.9, 0.6, ((s - at) / half).abs())).fold(0.0, f32::max)
}

fn ledge(s: f32) -> Vec2 {
    PARTS
        .iter()
        .zip(&LEDGES[1..])
        .fold(LEDGES[0].into(), |v: Vec2, ((at, half, _), next)| v.lerp((*next).into(), smooth(-half - 0.35, half + 0.35, s - at)))
}

/// 1 where the river goes over the edge.
fn washed(s: f32) -> f32 {
    smooth(LIP_WIDE * 0.5 + 4.0, LIP_WIDE * 0.5, s.abs())
}

/// Its points row by row from below, `(columns, rows, points)`. A row follows a bed of rock, or ledges would look like the teeth of
/// a comb where they cross from one row to the next. Below and above the wall, all points of a column are the same.
fn surface(land: &Land) -> (usize, usize, Vec<Vec3>) {
    let cols = (2.0 * REACH / STEP / BLOCK as f32).ceil() as usize * BLOCK + 1;
    let x_of = |i: usize| LIP.x - REACH + i as f32 * STEP;
    // the profile of the step in the land at each column: how far north a height is reached, and where the steep part ends
    let mut profile: Vec<(f32, f32, Vec<f32>, usize)> = (0..cols)
        .map(|i| {
            let x = x_of(i);
            let (foot, _) = scarp_foot(x);
            let y: Vec<f32> = (0..DEEP).map(|k| land.smooth_height(vec2(x, foot + 6.0 - k as f32 * 0.5))).collect();
            // from its steepest place on to where it has been gentle for five metres
            let rise = |k: usize| y[(k + 1).min(DEEP - 1)] - y[k];
            let steepest = (0..120).max_by(|a, b| rise(*a).total_cmp(&rise(*b))).unwrap_or(0);
            let top = (steepest..DEEP - 12).find(|k| (*k..k + 10).all(|k| rise(k) < 0.4)).unwrap_or(DEEP - 12).max(10);
            (foot + 6.0, y[top], y, top)
        })
        .collect();
    // not a jagged line
    let tops: Vec<f32> = profile.iter().map(|p| p.1).collect();
    for (i, p) in profile.iter_mut().enumerate() {
        let part = &tops[i.saturating_sub(3)..(i + 4).min(cols)];
        p.1 = part.iter().sum::<f32>() / part.len() as f32;
        let s = x_of(i) - LIP.x;
        p.1 += washed(s) * (parting(s) + ledge(s).x + 0.7 * fbm2(vec2(s / 5.0, 3.3), 3, 208));
    }
    // the rock stands out over ground that may fall away
    let below = |i: usize| {
        let (z0, _, ys, _) = &profile[i];
        [2.0, 7.0, 13.0].iter().map(|d| land.smooth_height(vec2(x_of(i), z0 - 6.0 + d))).fold(ys[14], f32::min) - 2.5
    };
    let lows: Vec<f32> = (0..cols).map(below).collect();
    let first_bed = (0..cols).map(|i| bed(x_of(i), lows[i])).fold(f32::MAX, f32::min);
    let last_bed = (0..cols).map(|i| bed(x_of(i), profile[i].1)).fold(f32::MIN, f32::max);
    let wall = ((last_bed - first_bed) / STEP).ceil() as usize + 1;
    let rows = (wall + OVER.len()).div_ceil(BLOCK) * BLOCK + 1;
    let wall = rows - 1 - OVER.len();
    let mut out = vec![Vec3::ZERO; cols * rows];
    for i in 0..cols {
        let x = x_of(i);
        let (z0, hi, ys, top) = &profile[i];
        let lo = lows[i];
        let (_, ahead) = scarp_foot(x);
        let n = vec2(-ahead, 1.0).normalize();
        let reached = |y: f32| {
            let k = ys.iter().position(|h| *h >= y).unwrap_or(ys.len() - 1).clamp(1, top + 1);
            let t = ((y - ys[k - 1]) / (ys[k] - ys[k - 1]).max(1e-3)).clamp(0.0, 1.0);
            let steep = (ys[(k + 3).min(DEEP - 1)] - ys[k.saturating_sub(3)]) / ((k + 3).min(DEEP - 1) - k.saturating_sub(3)) as f32 * 2.0;
            (z0 - (k as f32 - 1.0 + t) * 0.5, steep)
        };
        let mut first = None;
        for j in 0..=wall {
            let y = height_of(first_bed + j as f32 * STEP, x).clamp(lo, *hi);
            let v = (y - lo) / (hi - lo);
            let (z, steep) = reached(y);
            // the edge itself is always rock
            let (d, whole) = rock(x, y, steep + smooth(0.90, 0.97, v));
            let d = d * (1.0 - 0.75 * smooth(0.93, 1.0, v)) + washed(x - LIP.x) * ledge(x - LIP.x).y * smooth(0.72, 0.97, v);
            out[j * cols + i] = vec3(x + n.x * d, y, z + n.y * d);
            if whole > 0.75 && first.is_none() {
                first = Some(j);
            }
        }
        // from where it begins it goes straight down into the ground
        if let Some(first) = first.filter(|j| out[j * cols + i].y < 0.5 * (lo + hi)) {
            let from = out[first * cols + i];
            for j in 0..first {
                let p = &mut out[j * cols + i];
                *p = vec3(from.x, p.y, from.z) + vec3(n.x, 0.0, n.y) * 0.12 * (from.y - p.y);
            }
        }
        let edge = out[wall * cols + i];
        for (k, (back, below)) in OVER.iter().enumerate() {
            let z = edge.z - back;
            out[(wall + 1 + k) * cols + i] = vec3(edge.x, land.smooth_height(vec2(edge.x, z)) - below, z);
        }
    }
    (cols, rows, out)
}

/// The wall as it is made, for whatever stands on it.
pub struct Wall {
    cols: usize,
    rows: usize,
    points: Vec<Vec3>,
    normals: Vec<Vec3>,
}

impl Wall {
    pub fn new(land: &Land) -> Self {
        let (cols, rows, points) = surface(land);
        let at = |i: usize, j: usize| points[j * cols + i.min(cols - 1)];
        let normals = (0..cols * rows)
            .map(|k| {
                let (i, j) = (k % cols, k / cols);
                let across = at(i + 1, j) - at(i.saturating_sub(1), j);
                // points of a column may be the same
                let here = at(i, j);
                let above = (j + 1..rows).map(|j| at(i, j)).find(|p| *p != here).unwrap_or(here);
                let below = (0..j).rev().map(|j| at(i, j)).find(|p| *p != here).unwrap_or(here);
                across.cross(above - below).normalize_or(Vec3::Z)
            })
            .collect();
        Self { cols, rows, points, normals }
    }

    /// The middle of the edge that the river goes over, at the height of its water, and how it differs from place to place across;
    /// see fall_lib.wgsl.
    pub fn brink(&self) -> (Vec3, [[f32; 4]; 128]) {
        let half = LIP_WIDE * 0.5;
        let top = self.rows - 1 - OVER.len();
        // height and front of the rock's edge without the stones that part the water, and how far back its top is
        let edge = |s: f32| {
            let k = ((s + REACH) / STEP).clamp(0.0, self.cols as f32 - 2.0);
            let (i, f) = (k as usize, k.fract());
            let at = |i: usize| {
                let edge = self.points[top * self.cols + i];
                let front = (0..=top).rev().map(|j| self.points[j * self.cols + i]).take_while(|p| p.y > edge.y - 2.8);
                let front = front.map(|p| p.z).fold(f32::MIN, f32::max);
                vec3(edge.y - parting(i as f32 * STEP - REACH), front, edge.z)
            };
            at(i).lerp(at(i + 1), f)
        };
        let inside: Vec<_> = (0..=40).map(|k| edge(half * (k as f32 / 20.0 - 1.0))).collect();
        let mean = inside.iter().sum::<Vec3>() / inside.len() as f32;
        let mid = vec3(LIP.x, mean.x + 0.7, mean.y);
        let table = std::array::from_fn(|k| {
            let s = ((k as f32 + 0.5) / 64.0 - 1.0) * (half + 12.0);
            let e = edge(s) - vec3(mean.x, mean.y, mean.y);
            let gaps = PARTS.iter().map(|(at, half, _)| smooth(half * 0.6, half * 0.6 + 1.9, (s - at).abs())).product::<f32>();
            let main = smooth(half + 0.4, half - 1.8, s.abs()) * (0.80 + 0.55 * fbm2(vec2(s / 6.0, 7.7), 3, 209)) * gaps;
            // a few threads of water find their own way beside it
            let side = [(half + 3.1, 0.9, 0.62), (half + 5.6, 0.4, 0.45), (-half - 2.4, 0.5, 0.5), (-half - 6.0, 0.7, 0.36)];
            let more = side.iter().map(|(at, wide, much)| much * (-((s - at) / wide).powi(2)).exp()).fold(0.0, f32::max);
            // but not out of the middle of the rock
            let more = more * smooth(3.2, 1.6, e.x);
            let give = main.max(more).clamp(0.0, 1.2);
            // threads come from between the stones and run down close to the rock
            let thread = smooth(half - 0.6, half + 1.4, s.abs());
            [e.x - 1.5 * thread, mix(e.y, e.z, thread) + 0.1, give, mix(2.3 + 1.2 * give, 1.5, thread)]
        });
        (mid, table)
    }

    /// Where it comes out of the ground, from west to east, and which way it faces there.
    pub fn foot(&self, land: &Land) -> Vec<(Vec3, Vec3)> {
        let up = |i: usize| {
            let k = (0..self.rows - 1 - OVER.len())
                .map(|j| j * self.cols + i)
                .find(|k| self.points[*k].y > land.height(vec2(self.points[*k].x, self.points[*k].z)))?;
            Some((self.points[k], self.normals[k]))
        };
        (0..self.cols).filter_map(up).collect()
    }

    /// Points where something could grow, and others for rocks that stick out: all, with which way they face.
    pub fn spots(&self) -> impl Iterator<Item = (Vec3, Vec3)> + '_ {
        let new = |k: &usize| *k < self.cols || self.points[*k] != self.points[*k - self.cols];
        (0..self.points.len()).filter(new).map(|k| (self.points[k], self.normals[k]))
    }
}

impl Cliff {
    pub fn new(g: &Gfx, s: &Shared, maps: &Maps, light: &BindGroupLayout, wall: &Wall) -> Self {
        let Wall { cols, rows, points, normals } = wall;
        let (cols, rows) = (*cols, *rows);
        // hollows are darker: how far the points round about stand out before this one
        let out = |i: i32, j: i32, k: usize| {
            let q = points[j.clamp(0, rows as i32 - 1) as usize * cols + i.clamp(0, cols as i32 - 1) as usize];
            (q - points[k]).dot(normals[k])
        };
        let verts: Vec<Vertex> = (0..cols * rows)
            .map(|k| {
                let (i, j) = ((k % cols) as i32, (k / cols) as i32);
                let mut hidden = 0.0;
                for (di, dj, w) in [
                    (3, 0, 1.0),
                    (-3, 0, 1.0),
                    (0, 3, 1.6),
                    (0, -3, 0.4),
                    (7, 0, 0.7),
                    (-7, 0, 0.7),
                    (0, 7, 1.2),
                    (4, 5, 0.8),
                    (-4, 5, 0.8),
                ] {
                    let far = vec2(di as f32, dj as f32).length() * STEP;
                    hidden += w * (out(i + di, j + dj, k) / far).clamp(0.0, 1.2);
                }
                let n = (normals[k] * 127.0).round();
                let ao = (1.0 - 0.17 * hidden).clamp(0.22, 1.0);
                Vertex { pos: points[k].to_array(), nrm: [n.x as i8, n.y as i8, n.z as i8, (ao * 127.0) as i8] }
            })
            .collect();
        let mut idx: Vec<u32> = vec![];
        let mut blocks = vec![];
        for bj in 0..(rows - 1) / BLOCK {
            for bi in 0..(cols - 1) / BLOCK {
                let mut part = |step: usize| {
                    let first = idx.len() as u32;
                    for j in (bj * BLOCK..(bj + 1) * BLOCK).step_by(step) {
                        for i in (bi * BLOCK..(bi + 1) * BLOCK).step_by(step) {
                            let v = |a: usize, b: usize| ((j + b * step) * cols + i + a * step) as u32;
                            // the shorter diagonal keeps edges sharp
                            let p = |k: u32| points[k as usize];
                            let two = if p(v(0, 0)).distance_squared(p(v(1, 1))) < p(v(1, 0)).distance_squared(p(v(0, 1))) {
                                [[v(0, 0), v(1, 0), v(1, 1)], [v(0, 0), v(1, 1), v(0, 1)]]
                            } else {
                                [[v(0, 0), v(1, 0), v(0, 1)], [v(1, 0), v(1, 1), v(0, 1)]]
                            };
                            let real = |t: &[u32; 3]| p(t[0]) != p(t[1]) && p(t[1]) != p(t[2]) && p(t[2]) != p(t[0]);
                            idx.extend(two.into_iter().filter(real).flatten());
                        }
                    }
                    first..idx.len() as u32
                };
                let idx = [part(1), part(COARSE)];
                let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
                for j in bj * BLOCK..=(bj + 1) * BLOCK {
                    for i in bi * BLOCK..=(bi + 1) * BLOCK {
                        (lo, hi) = (lo.min(points[j * cols + i]), hi.max(points[j * cols + i]));
                    }
                }
                blocks.push(Block { mid: (lo + hi) * 0.5, half: (hi - lo) * 0.5, idx });
            }
        }
        let m = g.shader("cliff", &[wgsl!("common"), wgsl!("land"), wgsl!("gbuf"), wgsl!("rock"), wgsl!("cliff")]);
        let attrs = vertex_attr_array![0 => Float32x3, 1 => Snorm8x4];
        let buffers = [Some(VertexBufferLayout { array_stride: 16, step_mode: VertexStepMode::Vertex, attributes: &attrs })];
        let depth = Some((DEPTH, true, CompareFunction::Greater));
        Self {
            p_main: g.raster(Raster {
                label: "cliff",
                layouts: &[&s.layout, &maps.layout],
                targets: &GBUF.map(target),
                buffers: &buffers,
                depth,
                cull: Some(Face::Back),
                ..Raster::new(&m)
            }),
            p_cast: g.raster(Raster {
                label: "cliff shadows",
                layouts: &[&s.layout, &maps.layout, light],
                vs: "vs_shadow",
                fs: None,
                buffers: &buffers,
                depth,
                bias: BIAS,
                ..Raster::new(&m)
            }),
            verts: g.buffer_init("cliff", &verts, BufferUsages::VERTEX),
            idx: g.buffer_init("cliff", &idx, BufferUsages::INDEX),
            blocks,
            draws: Default::default(),
            drawn: 0,
        }
    }

    pub fn choose(&mut self, eye: Vec3, picture: &Sight, suns: &[Option<Sight>; CASCADES]) {
        let near = self.blocks.iter().map(|b| ((b.mid - eye).abs() - b.half).max(Vec3::ZERO).length()).fold(f32::MAX, f32::min);
        self.drawn = 0;
        for (v, sight) in std::iter::once(Some(picture)).chain(suns.iter().map(|s| s.as_ref())).enumerate() {
            self.draws[v].clear();
            let Some(sight) = sight else { continue };
            let level = (near > FAR || v > 3) as usize;
            for b in self.blocks.iter().filter(|b| !b.idx[level].is_empty() && sight.sees_box(b.mid, b.half)) {
                self.draws[v].push(b.idx[level].clone());
                self.drawn += if v == 0 { b.idx[level].len() / 3 } else { 0 };
            }
        }
    }

    /// `view`: 0 the picture, then the shadows. The land's group has to be bound.
    pub fn draw(&self, p: &mut RenderPass, view: usize) {
        if self.draws[view].is_empty() {
            return;
        }
        p.set_pipeline(if view == 0 { &self.p_main } else { &self.p_cast });
        p.set_vertex_buffer(0, self.verts.slice(..));
        p.set_index_buffer(self.idx.slice(..), IndexFormat::Uint32);
        for d in &self.draws[view] {
            p.draw_indexed(d.clone(), 0, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_river_goes_over_the_rock_and_threads_come_out_of_it() {
        let wall = Wall::new(&Land::build());
        let (edge, brink) = wall.brink();
        let mut river = 0;
        for (k, [up, front, give, _]) in brink.into_iter().enumerate() {
            let s = ((k as f32 + 0.5) / 64.0 - 1.0) * (LIP_WIDE * 0.5 + 12.0);
            let rock = wall.points[(wall.rows - 1 - OVER.len()) * wall.cols + ((s + REACH) / STEP).round() as usize];
            let (above, before) = (edge.y + up - rock.y, edge.z + front - rock.z);
            if s.abs() < LIP_WIDE * 0.5 && give > 0.5 {
                river += 1;
                assert!(above > 0.3 && above < 1.2 && before > 0.0, "{above} m over the rock and {before} m before it at {s}");
            } else if s.abs() > LIP_WIDE * 0.5 + 1.5 {
                assert!(above < -0.3 && before < 0.9, "{above} m over the rock and {before} m before it at {s}");
            }
        }
        assert!(river > 30, "{river} of 80");
    }
}

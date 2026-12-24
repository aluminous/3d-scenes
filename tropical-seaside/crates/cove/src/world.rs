//! Solid world on the GPU: geometry pool, instances, culling, shadow cascades and draws.

use crate::camera::Camera;
use crate::frame::{CASCADES, Frame};
use crate::gfx::*;
use crate::mesh::*;
use crate::shared::Shared;
use crate::terrain::*;
use crate::wgsl::wgsl;
use glam::{Mat4, Vec3, Vec4, vec2, vec3, vec4};
use wgpu::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Kind {
    Solid,
    Blade,
    Leaf,
}

#[derive(Clone, Copy)]
struct Part {
    first: u32,
    count: u32,
    base: i32,
    center: Vec3,
    radius: f32,
}

struct Batch {
    kind: Kind,
    /// Mesh and the distance up to which it is used.
    lods: Vec<(usize, f32)>,
    /// Casts shadows in cascades below this index.
    shadow: usize,
    first: u32,
    spheres: Vec<(Vec3, f32)>,
}

struct Draw {
    kind: Kind,
    part: usize,
    first: u32,
    count: u32,
}

/// Stands in for a mesh where a batch draws nothing, because another one takes over there.
pub const NOTHING: usize = usize::MAX;

/// Collects meshes and instances while the scene is being built.
#[derive(Default)]
pub struct Stage {
    verts: Vec<Vertex>,
    idx: Vec<u32>,
    parts: Vec<Part>,
    insts: Vec<Inst>,
    batches: Vec<Batch>,
}

impl Stage {
    pub fn mesh(&mut self, m: &Mesh) -> usize {
        let (center, radius) = m.bounds();
        self.parts.push(Part {
            first: self.idx.len() as u32,
            count: m.idx.len() as u32,
            base: self.verts.len() as i32,
            center,
            radius,
        });
        self.verts.extend_from_slice(&m.verts);
        self.idx.extend_from_slice(&m.idx);
        self.parts.len() - 1
    }

    pub fn place(&mut self, kind: Kind, lods: &[(usize, f32)], shadow: usize, insts: &[Inst]) {
        if insts.is_empty() {
            return;
        }
        let part = self.parts[lods.iter().find(|l| l.0 != NOTHING).expect("a mesh to place").0];
        let spheres = insts
            .iter()
            .map(|i| (i.pos.truncate() + i.rot * (part.center * i.pos.w), part.radius * i.pos.w * 1.08))
            .collect();
        self.batches.push(Batch { kind, lods: lods.to_vec(), shadow, first: self.insts.len() as u32, spheres });
        self.insts.extend_from_slice(insts);
    }

    /// Place instances that wander up to `roam` metres from where they start.
    pub fn roaming(&mut self, kind: Kind, lods: &[(usize, f32)], shadow: usize, roam: f32, at: Vec3, insts: &[Inst]) {
        if insts.is_empty() {
            return;
        }
        self.place(kind, lods, shadow, insts);
        for s in &mut self.batches.last_mut().unwrap().spheres {
            *s = (at, roam);
        }
    }

    /// Add a mesh used once.
    pub fn single(&mut self, kind: Kind, m: &Mesh, shadow: usize, i: Inst) {
        let id = self.mesh(m);
        self.place(kind, &[(id, 1e9)], shadow, &[i]);
    }

    pub fn stats(&self) -> String {
        let tris: usize = self.batches.iter().filter(|b| b.lods[0].0 != NOTHING).map(|b| self.parts[b.lods[0].0].count as usize / 3 * b.spheres.len()).sum();
        format!("{} verts, {} meshes, {} instances, {:.2} M triangles placed", self.verts.len(), self.parts.len(), self.insts.len(), tris as f32 / 1e6)
    }
}

/// Textures and buffers the world shaders read.
pub struct WorldInputs<'a> {
    pub mat: &'a TextureView,
    pub leaf: &'a TextureView,
    pub leaf_n: &'a TextureView,
    pub surf: &'a TextureView,
    /// Foam is double buffered.
    pub foam: [&'a TextureView; 2],
    pub marks: &'a Buffer,
    pub bodies: &'a Buffer,
}

pub struct WorldQuality {
    pub shadow: u32,
    /// Scales the distance at which plants thin out.
    pub reach: f32,
}

const TILE: f32 = 16.0;
const TILES: usize = (LAND_SIZE / TILE) as usize;
const TILE_LODS: [(u32, f32); 4] = [(64, 30.0), (32, 66.0), (16, 130.0), (8, 1e9)];

pub struct World {
    binds: [BindGroup; 2],
    verts: Buffer,
    idx: Buffer,
    visible: Buffer,
    visible_cap: usize,
    parts: Vec<Part>,
    batches: Vec<Batch>,
    lists: Vec<u32>,
    main: Vec<Draw>,
    cast: [Vec<Draw>; CASCADES],
    // ground tiles
    tile_verts: Buffer,
    tile_idx: Buffer,
    tile_insts: Buffer,
    tile_parts: Vec<(u32, u32, i32)>,
    tile_bounds: Vec<(Vec3, f32)>,
    tile_draws: Vec<(usize, u32, u32)>,
    tile_cast: [Vec<(usize, u32, u32)>; CASCADES],
    // shadows
    pub shadow_map: Tex,
    pub shadow_array: TextureView,
    shadow_layers: [TextureView; CASCADES],
    light_buf: Buffer,
    light_bind: BindGroup,
    cascades: [(Mat4, Vec4); CASCADES],
    due: [bool; CASCADES],
    last_key: Vec3,
    reach: f32,
    pub land: Tex,
    p_solid: RenderPipeline,
    p_leaf: RenderPipeline,
    p_blade: RenderPipeline,
    p_tile: RenderPipeline,
    s_solid: RenderPipeline,
    s_leaf: RenderPipeline,
    s_tile: RenderPipeline,
    pub drawn: u32,
}

/// G-buffer formats in shader order.
pub const GBUF: [TextureFormat; 4] =
    [TextureFormat::Rgba8Unorm, TextureFormat::Rgb10a2Unorm, TextureFormat::Rgba8Unorm, TextureFormat::Rg16Float];

impl World {
    pub fn new(g: &Gfx, s: &Shared, enc: &mut CommandEncoder, terrain: &Terrain, stage: Stage, inp: WorldInputs, q: &WorldQuality) -> Self {
        let raw = g.tex("terrain height", LAND_N as u32, LAND_N as u32, TextureFormat::R32Float, TEX | TextureUsages::COPY_DST);
        g.upload(&raw.t, &terrain.height, LAND_N as u32 * 4);
        let cover = g.tex("ground cover", COVER_N as u32, COVER_N as u32, TextureFormat::Rgba8Unorm, TEX | TextureUsages::COPY_DST);
        g.upload(&cover.t, &terrain.cover, COVER_N as u32 * 4);
        let land = g.tex("terrain", LAND_N as u32, LAND_N as u32, HDR, STORE);
        {
            let l = g.layout(CS, &[B::TexNf, B::Out(HDR)]);
            let m = g.shader("land", &[wgsl!("land")]);
            let p = g.compute("land", &[&l], &m, "main");
            let b = g.bind("land", &l, &[R::V(&raw.v), R::V(&land.v)]);
            let mut pass = compute_pass(enc, "land");
            pass.set_pipeline(&p);
            pass.set_bind_group(0, &b, &[]);
            pass.dispatch_workgroups(LAND_N as u32 / 8, LAND_N as u32 / 8, 1);
        }

        let st = BufferUsages::STORAGE;
        let insts = g.buffer_init("instances", &stage.insts, st);
        let visible_cap = (stage.insts.len() * 3).max(1024);
        let visible = g.buffer("visible instances", visible_cap as u64 * 4, st | BufferUsages::COPY_DST);
        let verts = g.buffer_init("vertices", &stage.verts, BufferUsages::VERTEX);
        let idx = g.buffer_init("indices", &stage.idx, BufferUsages::INDEX);

        let layout = g.layout(
            VF,
            &[B::Buf, B::Buf, B::TexArr, B::TexArr, B::TexArr, B::Tex, B::Tex, B::Tex, B::Tex, B::Buf, B::Buf],
        );
        let binds = [0, 1].map(|k| {
            g.bind(
                "world",
                &layout,
                &[
                    R::B(&insts),
                    R::B(&visible),
                    R::V(inp.mat),
                    R::V(inp.leaf),
                    R::V(inp.leaf_n),
                    R::V(&land.v),
                    R::V(&cover.v),
                    R::V(inp.surf),
                    R::V(inp.foam[k]),
                    R::B(inp.marks),
                    R::B(inp.bodies),
                ],
            )
        });

        // one grid per level of detail, with skirts that hide cracks between levels
        let (mut tv, mut ti, mut tile_parts) = (Vec::<[f32; 3]>::new(), Vec::<u32>::new(), vec![]);
        for (n, _) in TILE_LODS {
            let (base, first) = (tv.len() as i32, ti.len() as u32);
            for j in 0..=n {
                for i in 0..=n {
                    tv.push([i as f32 / n as f32, j as f32 / n as f32, 0.0]);
                }
            }
            for j in 0..n {
                for i in 0..n {
                    let a = j * (n + 1) + i;
                    ti.extend([a, a + n + 1, a + 1, a + 1, a + n + 1, a + n + 2]);
                }
            }
            let edges: [Box<dyn Fn(u32) -> [u32; 2]>; 4] =
                [Box::new(|k| [k, 0]), Box::new(|k| [n, k]), Box::new(|k| [n - k, n]), Box::new(|k| [0, n - k])];
            for e in edges {
                let start = tv.len() as u32 - base as u32;
                for k in 0..=n {
                    let [i, j] = e(k);
                    tv.push([i as f32 / n as f32, j as f32 / n as f32, 1.0]);
                }
                for k in 0..n {
                    let id = |k: u32| {
                        let [i, j] = e(k);
                        j * (n + 1) + i
                    };
                    ti.extend([id(k), id(k + 1), start + k, start + k, id(k + 1), start + k + 1]);
                }
            }
            tile_parts.push((first, ti.len() as u32 - first, base));
        }
        let tile_verts = g.buffer_init("tile vertices", &tv, BufferUsages::VERTEX);
        let tile_idx = g.buffer_init("tile indices", &ti, BufferUsages::INDEX);
        let tile_insts =
            g.buffer("tiles", (TILES * TILES * (CASCADES + 1) * 16) as u64, BufferUsages::VERTEX | BufferUsages::COPY_DST);
        let mut tile_bounds = vec![];
        for j in 0..TILES {
            for i in 0..TILES {
                let o = LAND_MIN + vec2(i as f32, j as f32) * TILE;
                let (mut lo, mut hi) = (1e9f32, -1e9f32);
                for b in 0..=8 {
                    for a in 0..=8 {
                        let h = terrain.at(o + vec2(a as f32, b as f32) * TILE / 8.0);
                        lo = lo.min(h);
                        hi = hi.max(h);
                    }
                }
                let c = o + TILE * 0.5;
                tile_bounds.push((vec3(c.x, (lo + hi) * 0.5, c.y), TILE * 0.71 + (hi - lo) * 0.5 + 0.8));
            }
        }

        // shadows
        let n = q.shadow;
        let shadow_map = g.tex_full(
            "shadow cascades",
            Extent3d { width: n, height: n, depth_or_array_layers: CASCADES as u32 },
            1,
            DEPTH,
            RT,
            TextureDimension::D2,
        );
        let light_buf = g.buffer("light matrices", 256 * CASCADES as u64, BufferUsages::UNIFORM | BufferUsages::COPY_DST);
        let ll = g.layout(ShaderStages::VERTEX, &[B::UniDyn]);
        let light_bind = g.bind("light", &ll, &[R::Win(&light_buf, 64)]);

        // pipelines
        let mesh_mod = g.shader("mesh", &[wgsl!("common"), wgsl!("body"), wgsl!("world"), wgsl!("mesh")]);
        let tile_mod = g.shader("terrain", &[wgsl!("common"), wgsl!("body"), wgsl!("world"), &crate::water::marks_consts(), wgsl!("terrain")]);
        let targets = GBUF.map(target);
        let attrs = vertex_attr_array![0 => Float32x3, 1 => Snorm8x4, 2 => Float32x2, 3 => Unorm8x4, 4 => Unorm8x4];
        let vb = [Some(VertexBufferLayout { array_stride: 32, step_mode: VertexStepMode::Vertex, attributes: &attrs })];
        let ta = vertex_attr_array![0 => Float32x3];
        let tb = vertex_attr_array![1 => Float32x4];
        let tiles_vb = [
            Some(VertexBufferLayout { array_stride: 12, step_mode: VertexStepMode::Vertex, attributes: &ta }),
            Some(VertexBufferLayout { array_stride: 16, step_mode: VertexStepMode::Instance, attributes: &tb }),
        ];
        let near = Some((DEPTH, true, CompareFunction::Greater));
        let l0 = &s.layout;
        let main = |label, module, fs, buffers, cull| {
            g.raster(Raster {
                label,
                layouts: &[l0, &layout],
                fs: Some(fs),
                targets: &targets,
                buffers,
                depth: near,
                cull,
                ..Raster::new(module)
            })
        };
        let cast = |label, module, fs, buffers, cull| {
            g.raster(Raster {
                label,
                layouts: &[l0, &layout, &ll],
                vs: "vs_shadow",
                fs,
                buffers,
                depth: near,
                cull,
                bias: DepthBiasState { constant: -2, slope_scale: -1.6, clamp: 0.0 },
                ..Raster::new(module)
            })
        };
        let p_solid = main("solids", &mesh_mod, "fs_solid", &vb[..], Some(Face::Back));
        let p_leaf = main("leaves", &mesh_mod, "fs_leaf", &vb[..], None);
        let p_blade = main("blades", &mesh_mod, "fs_blade", &vb[..], None);
        let p_tile = main("ground", &tile_mod, "fs", &tiles_vb[..], Some(Face::Back));
        let s_solid = cast("solid shadows", &mesh_mod, None, &vb[..], None);
        let s_leaf = cast("leaf shadows", &mesh_mod, Some("fs_shadow_leaf"), &vb[..], None);
        let s_tile = cast("ground shadows", &tile_mod, None, &tiles_vb[..], None);

        Self {
            binds,
            verts,
            idx,
            visible,
            visible_cap,
            parts: stage.parts,
            batches: stage.batches,
            lists: vec![],
            main: vec![],
            cast: Default::default(),
            tile_verts,
            tile_idx,
            tile_insts,
            tile_parts,
            tile_bounds,
            tile_draws: vec![],
            tile_cast: Default::default(),
            shadow_array: shadow_map.array(),
            shadow_layers: [0, 1, 2, 3].map(|i| shadow_map.layer(i)),
            shadow_map,
            light_buf,
            light_bind,
            cascades: [(Mat4::IDENTITY, Vec4::ZERO); CASCADES],
            due: [true; CASCADES],
            last_key: Vec3::ZERO,
            reach: q.reach,
            land,
            p_solid,
            p_leaf,
            p_blade,
            p_tile,
            s_solid,
            s_leaf,
            s_tile,
            drawn: 0,
        }
    }

    /// Fit the shadow cascades to the view. Far ones are refreshed less often.
    pub fn fit_shadows(&mut self, f: &mut Frame, cam: &Camera, aspect: f32, frame: u32) {
        const SPLIT: [f32; 5] = [0.0, 8.0, 25.0, 75.0, 230.0];
        const EVERY: [u32; 4] = [1, 1, 2, 5];
        let l = f.key.truncate();
        let moved = self.last_key.distance(l) > 1e-4;
        self.last_key = l;
        let t = cam.tans(aspect);
        let n = self.shadow_map.t.width() as f32;
        let right = Vec3::Y.cross(l).normalize_or(Vec3::X);
        let up = l.cross(right);
        for i in 0..CASCADES {
            self.due[i] = frame < 2 || moved || frame % EVERY[i] == i as u32 % EVERY[i];
            if self.due[i] {
                let (a, b) = (SPLIT[i], SPLIT[i + 1]);
                // smallest sphere round the slice of the view frustum
                let k = t.length_squared();
                let mid = ((a + b) * 0.5 * (1.0 + k)).min(b);
                let r = ((b - mid).powi(2) + b * b * k).sqrt().max(((mid - a).powi(2) + a * a * k).sqrt());
                let r = (r * 8.0).ceil() / 8.0;
                let c = cam.pos + cam.fwd() * mid;
                let texel = 2.0 * r / n;
                let snap = |x: f32| (x / texel).floor() * texel;
                let (cx, cy, cz) = (snap(c.dot(right)), snap(c.dot(up)), c.dot(l));
                let range = 340.0;
                let row = |v: Vec3, s: f32, o: f32| vec4(v.x * s, v.y * s, v.z * s, o);
                let m = Mat4::from_cols(
                    row(right, 1.0 / r, -cx / r),
                    row(up, 1.0 / r, -cy / r),
                    row(l, 1.0 / range, 0.5 - cz / range),
                    Vec4::W,
                )
                .transpose();
                self.cascades[i] = (m, vec4(b, texel, range, 1.0 / n));
            }
            f.csm[i] = self.cascades[i].0;
            f.csm_info[i] = self.cascades[i].1;
        }
    }

    /// Choose what every view draws this frame.
    pub fn cull(&mut self, g: &Gfx, f: &Frame, cam: &Camera) {
        self.lists.clear();
        self.main.clear();
        let planes = frustum(&f.vp_cur);
        let seen = |c: Vec3, r: f32| planes.iter().all(|p| p.truncate().dot(c) + p.w > -r);
        let eye = cam.pos;
        let mut tiles: Vec<[f32; 4]> = vec![];
        let tile_at = |k: usize| {
            let o = LAND_MIN + vec2((k % TILES) as f32, (k / TILES) as f32) * TILE;
            [o.x, o.y, TILE, 0.0]
        };
        collect(&self.batches, &self.parts, &mut self.lists, &mut self.main, eye, self.reach, usize::MAX, &seen);
        self.tile_draws = tile_lists(&self.tile_bounds, eye, 0, &seen, &mut tiles, &tile_at);
        for i in 0..CASCADES {
            self.cast[i].clear();
            self.tile_cast[i].clear();
            if !self.due[i] {
                continue;
            }
            let m = self.cascades[i].0;
            let grow = m.row(0).truncate().length();
            let seen = |c: Vec3, r: f32| {
                let q = m * c.extend(1.0);
                q.x.abs() < 1.0 + r * grow && q.y.abs() < 1.0 + r * grow
            };
            collect(&self.batches, &self.parts, &mut self.lists, &mut self.cast[i], eye, self.reach, i, &seen);
            if i >= 1 {
                self.tile_cast[i] = tile_lists(&self.tile_bounds, eye, 1, &seen, &mut tiles, &tile_at);
            }
            g.queue.write_buffer(&self.light_buf, 256 * i as u64, bytemuck::bytes_of(&m));
        }
        self.lists.truncate(self.visible_cap);
        g.queue.write_buffer(&self.visible, 0, bytemuck::cast_slice(&self.lists));
        g.queue.write_buffer(&self.tile_insts, 0, bytemuck::cast_slice(&tiles));
        self.drawn = self.main.iter().map(|d| self.parts[d.part].count / 3 * d.count).sum();
    }

    pub fn draw_shadows(&self, enc: &mut CommandEncoder, s: &Shared, foam: usize) {
        for i in 0..CASCADES {
            if !self.due[i] {
                continue;
            }
            let mut p = color_pass(enc, "shadow cascade", &[], Some((&self.shadow_layers[i], Some(0.0))));
            p.set_bind_group(0, &s.bind, &[]);
            p.set_bind_group(1, &self.binds[foam], &[]);
            p.set_bind_group(2, &self.light_bind, &[256 * i as u32]);
            self.draw(&mut p, &self.cast[i], [&self.s_solid, &self.s_solid, &self.s_leaf]);
            p.set_pipeline(&self.s_tile);
            self.tiles(&mut p, &self.tile_cast[i]);
        }
    }

    pub fn draw_main(&self, p: &mut RenderPass, s: &Shared, foam: usize) {
        p.set_bind_group(0, &s.bind, &[]);
        p.set_bind_group(1, &self.binds[foam], &[]);
        self.draw(p, &self.main, [&self.p_solid, &self.p_blade, &self.p_leaf]);
        p.set_pipeline(&self.p_tile);
        self.tiles(p, &self.tile_draws);
    }

    fn draw(&self, p: &mut RenderPass, draws: &[Draw], pipes: [&RenderPipeline; 3]) {
        p.set_vertex_buffer(0, self.verts.slice(..));
        p.set_index_buffer(self.idx.slice(..), IndexFormat::Uint32);
        for (kind, pipe) in [Kind::Solid, Kind::Blade, Kind::Leaf].into_iter().zip(pipes) {
            let mut set = false;
            for d in draws.iter().filter(|d| d.kind == kind) {
                if d.first + d.count > self.visible_cap as u32 {
                    continue;
                }
                if !set {
                    p.set_pipeline(pipe);
                    set = true;
                }
                let m = self.parts[d.part];
                p.draw_indexed(m.first..m.first + m.count, m.base, d.first..d.first + d.count);
            }
        }
    }

    fn tiles(&self, p: &mut RenderPass, draws: &[(usize, u32, u32)]) {
        p.set_vertex_buffer(0, self.tile_verts.slice(..));
        p.set_vertex_buffer(1, self.tile_insts.slice(..));
        p.set_index_buffer(self.tile_idx.slice(..), IndexFormat::Uint32);
        for &(lod, first, count) in draws {
            let (i, n, b) = self.tile_parts[lod];
            p.draw_indexed(i..i + n, b, first..first + count);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn collect(
    batches: &[Batch],
    parts: &[Part],
    lists: &mut Vec<u32>,
    draws: &mut Vec<Draw>,
    eye: Vec3,
    reach: f32,
    cascade: usize,
    seen: &dyn Fn(Vec3, f32) -> bool,
) {
    let shadow = cascade != usize::MAX;
    for b in batches {
        if shadow && cascade >= b.shadow {
            continue;
        }
        let mut near = 0.0;
        for (lod, &(part, far)) in b.lods.iter().enumerate() {
            let first = lists.len() as u32;
            let far = if far > 1e8 { far } else { far * reach };
            if part == NOTHING {
                near = far;
                continue;
            }
            for (k, &(c, r)) in b.spheres.iter().enumerate() {
                let d = (c.distance(eye) - r * 0.6).max(0.0);
                if d >= near && d < far && seen(c, r) {
                    lists.push(b.first + k as u32);
                }
            }
            let count = lists.len() as u32 - first;
            if count > 0 {
                draws.push(Draw { kind: b.kind, part, first, count });
            }
            near = far;
            let _ = (lod, parts);
        }
    }
}

fn tile_lists(
    bounds: &[(Vec3, f32)],
    eye: Vec3,
    coarser: usize,
    seen: &dyn Fn(Vec3, f32) -> bool,
    out: &mut Vec<[f32; 4]>,
    tile: &dyn Fn(usize) -> [f32; 4],
) -> Vec<(usize, u32, u32)> {
    let mut draws = vec![];
    let mut near = 0.0;
    for (lod, (_, far)) in TILE_LODS.iter().enumerate() {
        let first = out.len() as u32;
        for (k, &(c, r)) in bounds.iter().enumerate() {
            let d = (c.distance(eye) - r).max(0.0);
            if d >= near && d < *far && seen(c, r) {
                out.push(tile(k));
            }
        }
        let count = out.len() as u32 - first;
        if count > 0 {
            draws.push(((lod + coarser).min(TILE_LODS.len() - 1), first, count));
        }
        near = *far;
    }
    draws
}

/// Side and near planes of a view-projection with an infinite far plane.
fn frustum(m: &Mat4) -> [Vec4; 5] {
    let (x, y, z, w) = (m.row(0), m.row(1), m.row(2), m.row(3));
    [w + x, w - x, w + y, w - y, w - z].map(|p| p / p.truncate().length().max(1e-9))
}

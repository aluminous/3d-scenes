//! Solid world on the GPU: geometry pool, instances, culling, shadow cascades and draws.

use crate::camera::Camera;
use crate::frame::{CASCADES, Frame, LAP};
use crate::gfx::*;
use crate::mesh::*;
use crate::shared::Shared;
use crate::terrain::*;
use crate::wgsl::wgsl;
use glam::{Mat4, Vec3, Vec4, vec2, vec3, vec4};
use std::ops::Range;
use wgpu::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Kind {
    Solid,
    Blade,
    Leaf,
}

/// Some of the triangles of a mesh, shown or left out together.
struct Part {
    idx: Range<u32>,
    /// The same with flat leaves, for shadows and from some way off.
    flat: Range<u32>,
    center: Vec3,
    radius: f32,
}

struct Model {
    parts: Vec<Part>,
    base: i32,
    center: Vec3,
    radius: f32,
    /// How far the wind can move it, in metres for each m/s.
    give: f32,
}

/// How a thing is drawn up to some distance: with which mesh, and as what.
pub type Level = (Kind, usize, f32);

/// Copies of one thing.
struct Batch {
    levels: Vec<Level>,
    /// Casts shadows in cascades below this index.
    shadow: usize,
    first: usize,
    /// Around each copy, the same for every level of detail so that they take turns at one distance.
    spheres: Vec<(Vec3, f32)>,
    give: f32,
}

struct Draw {
    kind: Kind,
    /// Only some of its pixels are drawn, because it is coming or going.
    part: bool,
    idx: Range<u32>,
    base: i32,
    /// Where the copies to draw are listed.
    listed: Range<u32>,
}

/// Which level of detail a copy shows in the picture, which one it had before, and since when.
#[derive(Clone, Copy)]
struct Shown {
    level: usize,
    was: usize,
    since: f32,
}

/// The level of what is too far away to be drawn.
const GONE: usize = usize::MAX;

impl Shown {
    /// Seconds in which one level takes over from another, pixel by pixel.
    const CHANGE: f32 = 0.5;

    fn steady(level: usize) -> Self {
        Self { level, was: level, since: f32::MIN }
    }

    /// The levels to draw now. The numbers tell the shader which pixels are left for each, 0 being all of them.
    fn levels(&self, now: f32) -> [(usize, u32); 2] {
        let t = (now - self.since) / Self::CHANGE;
        if t >= 1.0 {
            return [(self.level, 0), (GONE, 0)];
        }
        let t = (t * 128.0) as u32;
        [(self.level, t.max(1)), (self.was, 128 + t)]
    }
}

/// A view that needs to know what to draw: the picture itself or a shadow cascade.
struct Sight<'a> {
    eye: Vec3,
    /// Scales the distances at which things lose detail.
    reach: f32,
    wind: f32,
    seen: &'a dyn Fn(Vec3, f32) -> bool,
    of: Of<'a>,
}

enum Of<'a> {
    /// What each copy shows, the time, and whether the visitor has only just got here.
    Picture { shown: &'a mut [Shown], now: f32, new: bool },
    /// Things show the same as in the picture, but no more detail than they have at the distance `coarse`.
    Shadows { cascade: usize, coarse: f32, shown: &'a [Shown] },
}

/// The bounding sphere of a placed copy, with a little room to spare.
fn sphere(center: Vec3, radius: f32, i: &Inst) -> (Vec3, f32) {
    (i.pos.truncate() + i.rot * (center * i.pos.w), radius * i.pos.w * 1.08)
}

/// A long list that is kept in pieces until it is on the GPU. A single one would be copied each time it outgrows its
/// place, and a page never gives back the memory that takes.
struct Pool<T>(Vec<Vec<T>>);

impl<T> Default for Pool<T> {
    fn default() -> Self {
        Self(vec![])
    }
}

impl<T: bytemuck::Pod> Pool<T> {
    fn len(&self) -> u32 {
        self.0.iter().map(|p| p.len() as u32).sum()
    }

    /// Returns where the piece is in the whole list.
    fn add(&mut self, piece: &[T]) -> Range<u32> {
        let first = self.len();
        self.0.push(piece.to_vec());
        first..first + piece.len() as u32
    }

    /// Move the list to the GPU.
    fn hand_over(&mut self, g: &Gfx, label: &str, usage: BufferUsages) -> Buffer {
        let size = size_of::<T>() as u64;
        let b = g.buffer(label, self.len() as u64 * size, usage | BufferUsages::COPY_DST);
        let mut at = 0;
        for piece in std::mem::take(&mut self.0) {
            g.queue.write_buffer(&b, at, bytemuck::cast_slice(&piece));
            at += piece.len() as u64 * size;
        }
        b
    }
}

/// Collects meshes and copies of them while the scene is being built, then tells what to draw.
#[derive(Default)]
pub struct Stage {
    verts: Pool<Vertex>,
    idx: Pool<u32>,
    models: Vec<Model>,
    insts: Vec<Inst>,
    batches: Vec<Batch>,
}

impl Stage {
    pub fn mesh(&mut self, m: &Mesh) -> usize {
        self.add(m, std::slice::from_ref(&m.idx))
    }

    /// For something large: cubes of this size are left out one by one when they are out of sight.
    pub fn mesh_in_cubes(&mut self, m: &Mesh, size: f32) -> usize {
        self.add(m, &m.in_cubes(size))
    }

    fn add(&mut self, m: &Mesh, parts: &[Vec<u32>]) -> usize {
        let parts = parts.iter().map(|all| {
            let (center, radius) = m.bounds(all);
            let idx = self.idx.add(all);
            let flat = m.with_flat_leaves(all);
            Part { flat: if flat.len() < all.len() { self.idx.add(&flat) } else { idx.clone() }, idx, center, radius }
        });
        let parts = parts.collect();
        let (center, radius) = m.bounds(&m.idx);
        let base = self.verts.add(&m.verts).start as i32;
        self.models.push(Model { parts, base, center, radius, give: m.give() });
        self.models.len() - 1
    }

    pub fn place(&mut self, levels: &[Level], shadow: usize, insts: &[Inst]) {
        if insts.is_empty() {
            return;
        }
        let models = || levels.iter().map(|l| &self.models[l.1]);
        let (lo, hi) = models().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), m| (lo.min(m.center - m.radius), hi.max(m.center + m.radius)));
        let center = (lo + hi) * 0.5;
        let radius = models().map(|m| m.center.distance(center) + m.radius).fold(0.0, f32::max);
        let size = insts.iter().map(|i| i.pos.w).fold(1.0, f32::max);
        let give = models().map(|m| m.give).fold(0.0, f32::max) * size * size;
        let spheres = insts.iter().map(|i| sphere(center, radius, i)).collect();
        self.batches.push(Batch { levels: levels.to_vec(), shadow, first: self.insts.len(), spheres, give });
        self.insts.extend_from_slice(insts);
    }

    /// Place things that wander up to `roam` metres from `at`.
    pub fn roaming(&mut self, levels: &[Level], shadow: usize, roam: f32, at: Vec3, insts: &[Inst]) {
        let n = self.batches.len();
        self.place(levels, shadow, insts);
        self.batches[n..].iter_mut().for_each(|b| b.spheres.fill((at, roam)));
    }

    /// Add a mesh used once.
    pub fn single(&mut self, kind: Kind, m: &Mesh, shadow: usize, i: Inst) {
        let id = self.mesh(m);
        self.place(&[(kind, id, 1e9)], shadow, &[i]);
    }

    pub fn stats(&self) -> String {
        let (v, i) = (self.verts.len(), self.idx.len() / 3);
        format!("{v} vertices, {i} triangles, {} meshes, {} copies placed", self.models.len(), self.insts.len())
    }

    /// The most that all views together can list.
    fn most_listed(&self) -> usize {
        let parts = |b: &Batch| b.levels.iter().map(|l| self.models[l.1].parts.len()).max().unwrap();
        // two levels at once in the picture
        self.batches.iter().map(|b| (b.shadow + 2) * b.spheres.len() * parts(b)).sum()
    }

    /// Find what is in sight, each thing at the level of detail for its distance, and add the copies to `list`.
    fn look(&self, v: &mut Sight, list: &mut Vec<u32>) -> Vec<Draw> {
        // from here on the fold of a leaf is smaller than a pixel
        const FLAT_FROM: f32 = 9.0;
        let mut draws = vec![];
        for b in &self.batches {
            let level = |d: f32| b.levels.iter().position(|l| d < l.2).unwrap_or(GONE);
            let least = match v.of {
                Of::Picture { .. } => 0,
                Of::Shadows { cascade, .. } if cascade >= b.shadow => continue,
                Of::Shadows { coarse, .. } => level(coarse).min(b.levels.len() - 1),
            };
            let slack = b.give * v.wind;
            let mut found: Vec<(Draw, Vec<u32>)> = vec![];
            for (i, &(c, r)) in (b.first..).zip(&b.spheres) {
                let levels = match &mut v.of {
                    Of::Shadows { shown, .. } => {
                        let level = shown[i].level;
                        if level == GONE || !(v.seen)(c, r + slack) {
                            continue;
                        }
                        [(level.max(least), 0), (GONE, 0)]
                    }
                    Of::Picture { shown, now, new } => {
                        let s = &mut shown[i];
                        let d = (c.distance(v.eye) - r * 0.6).max(0.0) / v.reach;
                        let want = level(d);
                        if (want, s.level, s.was) == (GONE, GONE, GONE) {
                            continue;
                        }
                        let seen = (v.seen)(c, r + slack);
                        if *new || !seen {
                            *s = Shown::steady(want);
                        }
                        if !seen {
                            continue;
                        }
                        // a step back does not undo a change at once
                        let want = if want > s.level { level(d * 0.97) } else { want };
                        if want != s.level && *now - s.since >= Shown::CHANGE {
                            *s = Shown { level: want, was: s.level, since: *now };
                        }
                        s.levels(*now)
                    }
                };
                for (level, pixels) in levels.into_iter().filter(|l| l.0 != GONE) {
                    let (kind, model, _) = b.levels[level];
                    let m = &self.models[model];
                    for p in &m.parts {
                        let (c, r) = if m.parts.len() > 1 { sphere(p.center, p.radius, &self.insts[i]) } else { (c, r) };
                        if m.parts.len() > 1 && !(v.seen)(c, r + slack) {
                            continue;
                        }
                        let near = matches!(v.of, Of::Picture { .. }) && c.distance(v.eye) - r < FLAT_FROM * v.reach;
                        let (idx, part, who) = (if near { &p.idx } else { &p.flat }, pixels > 0, i as u32 | pixels << 24);
                        match found.iter_mut().find(|(d, _)| (d.part, &d.idx) == (part, idx)) {
                            Some((_, list)) => list.push(who),
                            None => found.push((Draw { kind, part, idx: idx.clone(), base: m.base, listed: 0..0 }, vec![who])),
                        }
                    }
                }
            }
            for (draw, who) in found {
                let first = list.len() as u32;
                list.extend(who);
                draws.push(Draw { listed: first..list.len() as u32, ..draw });
            }
        }
        draws
    }
}

/// All shadow cascades but the nearest are drawn in every second frame: the second one in turn with the last two.
/// For the frame in between they also hold what the view may come to see if it moves by so many metres.
const ROOM: [f32; CASCADES] = [0.0, 2.0, 5.0, 12.0];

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
    stage: Stage,
    shown: Vec<Shown>,
    list: Vec<u32>,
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
    /// Scales the distances at which things lose detail.
    pub reach: f32,
    pub land: Tex,
    p_solid: RenderPipeline,
    p_solid_part: RenderPipeline,
    p_leaf: RenderPipeline,
    p_blade: RenderPipeline,
    p_blade_part: RenderPipeline,
    p_tile: RenderPipeline,
    s_solid: RenderPipeline,
    s_leaf: RenderPipeline,
    s_tile: RenderPipeline,
    /// Triangles in the picture and in the shadow maps of the last frame, not counting the ground.
    pub drawn: [u32; 2],
}

/// G-buffer formats in shader order.
pub const GBUF: [TextureFormat; 4] =
    [TextureFormat::Rgba8Unorm, TextureFormat::Rgb10a2Unorm, TextureFormat::Rgba8Unorm, TextureFormat::Rg16Float];

impl World {
    pub fn new(g: &Gfx, s: &Shared, terrain: &Terrain, mut stage: Stage, inp: WorldInputs, q: &WorldQuality) -> Self {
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
            g.once(|enc| {
                let mut pass = compute_pass(enc, "land");
                pass.set_pipeline(&p);
                pass.set_bind_group(0, &b, &[]);
                pass.dispatch_workgroups(LAND_N as u32 / 8, LAND_N as u32 / 8, 1);
            });
            raw.t.destroy();
        }

        let st = BufferUsages::STORAGE;
        let insts = g.buffer_init("instances", &stage.insts, st);
        let visible = g.buffer("visible instances", stage.most_listed() as u64 * 4, st | BufferUsages::COPY_DST);
        let verts = stage.verts.hand_over(g, "vertices", BufferUsages::VERTEX);
        let idx = stage.idx.hand_over(g, "indices", BufferUsages::INDEX);

        let layout = g.layout(VF, &[B::Buf, B::Buf, B::TexArr, B::TexArr, B::TexArr, B::Tex, B::Tex, B::Tex, B::Tex, B::Buf, B::Buf]);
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
        let tile_insts = g.buffer("tiles", (TILES * TILES * (CASCADES + 1) * 16) as u64, BufferUsages::VERTEX | BufferUsages::COPY_DST);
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
        let shared = [wgsl!("detail"), wgsl!("common"), wgsl!("body"), wgsl!("world")];
        let mesh_mod = g.shader("mesh", &[&shared[..], &[mat::WGSL, wgsl!("mesh")]].concat());
        let tile_mod = g.shader("terrain", &[&shared[..], &[&crate::water::marks_consts(), wgsl!("terrain")]].concat());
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
        let p_solid_part = main("parts of solids", &mesh_mod, "fs_solid_part", &vb[..], Some(Face::Back));
        let p_leaf = main("leaves", &mesh_mod, "fs_leaf", &vb[..], None);
        let p_blade = main("blades", &mesh_mod, "fs_blade", &vb[..], None);
        let p_blade_part = main("parts of blades", &mesh_mod, "fs_blade_part", &vb[..], None);
        let p_tile = main("ground", &tile_mod, "fs", &tiles_vb[..], Some(Face::Back));
        let s_solid = cast("solid shadows", &mesh_mod, None, &vb[..], None);
        let s_leaf = cast("leaf shadows", &mesh_mod, Some("fs_shadow_leaf"), &vb[..], None);
        let s_tile = cast("ground shadows", &tile_mod, None, &tiles_vb[..], None);

        Self {
            binds,
            verts,
            idx,
            visible,
            shown: vec![Shown::steady(GONE); stage.insts.len()],
            stage,
            list: vec![],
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
            p_solid_part,
            p_leaf,
            p_blade,
            p_blade_part,
            p_tile,
            s_solid,
            s_leaf,
            s_tile,
            drawn: [0; 2],
        }
    }

    /// Fit the shadow cascades to the view, those that are drawn anew.
    pub fn fit_shadows(&mut self, f: &mut Frame, cam: &Camera, aspect: f32, frame: u32) {
        const SPLIT: [f32; 5] = [0.0, 8.0, 25.0, 75.0, 230.0];
        let l = f.key.truncate();
        // while the day runs, a map may be a little late: it is looked up with the matrix it was drawn with
        let moved = self.last_key.distance(l) > 0.02;
        self.last_key = l;
        let t = cam.tans(aspect);
        let n = self.shadow_map.t.width() as f32;
        let right = Vec3::Y.cross(l).normalize_or(Vec3::X);
        let up = l.cross(right);
        for i in 0..CASCADES {
            self.due[i] = frame < 2 || moved || i == 0 || (frame % 2 == 1) == (i == 1);
            if self.due[i] {
                let (a, b) = (SPLIT[i], SPLIT[i + 1]);
                // smallest sphere round the slice of the view frustum
                let k = t.length_squared();
                let mid = ((a + b) * 0.5 * (1.0 + k)).min(b);
                let r = ((b - mid).powi(2) + b * b * k).sqrt().max(((mid - a).powi(2) + a * a * k).sqrt());
                let r = ((r + ROOM[i]) * 8.0).ceil() / 8.0;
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
                self.cascades[i] = (m, vec4(texel, range, 1.0 / n, 0.0));
            }
            f.csm[i] = self.cascades[i].0;
            f.csm_info[i] = self.cascades[i].1;
        }
    }

    /// The clock has started over, a lap back.
    pub fn lap(&mut self) {
        self.shown.iter_mut().for_each(|s| s.since -= LAP as f32);
    }

    /// Choose what every view draws this frame.
    pub fn cull(&mut self, g: &Gfx, f: &Frame, cam: &Camera, frame: u32) {
        // Far cascades are too coarse to show single leaves, so they get what is drawn at about these distances.
        const COARSE: [f32; CASCADES] = [0.0, 12.0, 37.0, 76.0];
        self.list.clear();
        let planes = frustum(&f.vp_cur);
        let in_view = |c: Vec3, r: f32| planes.iter().all(|p| p.truncate().dot(c) + p.w > -r);
        // The shadow of a sphere, followed down to the sea bed. The spare room is for soft edges and light bent by water.
        let l = f.key.truncate();
        let shade_in_view = |c: Vec3, r: f32| {
            let end = c - l * ((c.y + r + OFFSHORE + 1.0).max(0.0) / l.y.max(0.05));
            planes.iter().all(|p| p.truncate().dot(c).max(p.truncate().dot(end)) + p.w > -(r + 1.5))
        };
        let mut tiles: Vec<[f32; 4]> = vec![];
        let tile_at = |k: usize| {
            let o = LAND_MIN + vec2((k % TILES) as f32, (k / TILES) as f32) * TILE;
            [o.x, o.y, TILE, 0.0]
        };
        let (eye, reach, wind, now) = (cam.pos, self.reach, f.wind.z, f.cam.w);
        let mut picture = Sight { eye, reach, wind, seen: &in_view, of: Of::Picture { shown: &mut self.shown, now, new: frame < 2 } };
        self.main = self.stage.look(&mut picture, &mut self.list);
        self.tile_draws = tile_lists(&self.tile_bounds, cam.pos, 0, &in_view, &mut tiles, &tile_at);
        for i in 0..CASCADES {
            self.cast[i].clear();
            self.tile_cast[i].clear();
            if !self.due[i] {
                continue;
            }
            let m = self.cascades[i].0;
            let grow = m.row(0).truncate().length();
            // what only shades places that the finer map covers is not looked up in this one
            let finer = self.cascades[i.max(1) - 1].0;
            let shrink = finer.row(0).truncate().length();
            let covered = |c: Vec3, r: f32| {
                let q = finer * c.extend(1.0);
                i > 0 && q.x.abs().max(q.y.abs()) < 0.97 - (r + 1.5) * shrink
            };
            let seen = |c: Vec3, r: f32| {
                let q = m * c.extend(1.0);
                let wide = r + ROOM[i];
                q.x.abs().max(q.y.abs()) < 1.0 + r * grow && shade_in_view(c, wide) && !covered(c, wide)
            };
            let of = Of::Shadows { cascade: i, coarse: COARSE[i], shown: &self.shown };
            let mut shadows = Sight { eye, reach, wind, seen: &seen, of };
            self.cast[i] = self.stage.look(&mut shadows, &mut self.list);
            // next to the eye the ground has to shade itself with just the shape that is drawn
            self.tile_cast[i] = tile_lists(&self.tile_bounds, cam.pos, (i > 0) as usize, &seen, &mut tiles, &tile_at);
            g.queue.write_buffer(&self.light_buf, 256 * i as u64, bytemuck::bytes_of(&m));
        }
        g.queue.write_buffer(&self.visible, 0, bytemuck::cast_slice(&self.list));
        g.queue.write_buffer(&self.tile_insts, 0, bytemuck::cast_slice(&tiles));
        let count = |l: &[Draw]| l.iter().map(|d| d.idx.len() as u32 / 3 * d.listed.len() as u32).sum::<u32>();
        self.drawn = [count(&self.main), self.cast.iter().map(|l| count(l)).sum()];
    }

    pub fn draw_shadows(&self, enc: &mut CommandEncoder, s: &Shared, foam: usize) {
        for i in 0..CASCADES {
            if !self.due[i] {
                continue;
            }
            let mut p =
                color_pass(enc, ["shadows 0", "shadows 1", "shadows 2", "shadows 3"][i], &[], Some((&self.shadow_layers[i], Some(0.0))));
            p.set_bind_group(0, &s.bind, &[]);
            p.set_bind_group(1, &self.binds[foam], &[]);
            p.set_bind_group(2, &self.light_bind, &[256 * i as u32]);
            self.draw(&mut p, &self.cast[i], [[&self.s_solid; 2], [&self.s_solid; 2], [&self.s_leaf; 2]]);
            p.set_pipeline(&self.s_tile);
            self.tiles(&mut p, &self.tile_cast[i]);
        }
    }

    pub fn draw_main(&self, p: &mut RenderPass, s: &Shared, foam: usize) {
        p.set_bind_group(0, &s.bind, &[]);
        p.set_bind_group(1, &self.binds[foam], &[]);
        self.draw(p, &self.main, [[&self.p_solid, &self.p_solid_part], [&self.p_blade, &self.p_blade_part], [&self.p_leaf; 2]]);
        p.set_pipeline(&self.p_tile);
        self.tiles(p, &self.tile_draws);
    }

    /// `pipes` are for solids, blades and leaves: whole ones, and those of which only a part is drawn.
    fn draw(&self, p: &mut RenderPass, draws: &[Draw], pipes: [[&RenderPipeline; 2]; 3]) {
        p.set_vertex_buffer(0, self.verts.slice(..));
        p.set_index_buffer(self.idx.slice(..), IndexFormat::Uint32);
        for (kind, pipes) in [Kind::Solid, Kind::Blade, Kind::Leaf].into_iter().zip(pipes) {
            for (part, pipe) in [false, true].into_iter().zip(pipes) {
                let mut set = false;
                for d in draws.iter().filter(|d| (d.kind, d.part) == (kind, part)) {
                    if !set {
                        p.set_pipeline(pipe);
                        set = true;
                    }
                    p.draw_indexed(d.idx.clone(), d.base, d.listed.clone());
                }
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

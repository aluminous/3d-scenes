//! Things that are drawn in many copies: their meshes in one pool, which copies are seen, and how finely.

use crate::frame::CASCADES;
use crate::gfx::*;
use crate::mesh::{Copy, Instance, Mesh, PARTS, Vertex};
use crate::post::GBUF;
use crate::shadows::BIAS;
use crate::shared::Shared;
use crate::sight::Sight;
use crate::wgsl::wgsl;
use glam::{Vec3, vec3};
use std::ops::Range;
use wgpu::*;

struct Level {
    parts: [Range<u32>; PARTS],
    base: i32,
    /// Used up to this distance.
    far: f32,
}

struct Kind {
    levels: Vec<Level>,
    /// Around a copy of size 1, and how far it reaches to the sides.
    ball: (Vec3, f32),
    width: f32,
    /// Number of its first level among all levels.
    slot: usize,
    name: &'static str,
}

/// All meshes, while they are made.
#[derive(Default)]
pub struct Stage {
    /// What the next kinds are called in a log.
    pub name: &'static str,
    verts: Vec<Vertex>,
    idx: Vec<u32>,
    kinds: Vec<Kind>,
    slots: usize,
}

impl Stage {
    /// Adds a kind of thing: its mesh for each distance, the finest first.
    pub fn kind(&mut self, levels: Vec<(Mesh, f32)>) -> u16 {
        let ball = levels[0].0.ball();
        let width = levels[0].0.verts.iter().map(|v| v.pos[0].hypot(v.pos[2])).fold(0.0, f32::max);
        let levels: Vec<Level> = levels
            .into_iter()
            .map(|(m, far)| {
                let base = self.verts.len() as i32;
                self.verts.extend(&m.verts);
                let parts = m.idx.map(|idx| {
                    let first = self.idx.len() as u32;
                    self.idx.extend(idx);
                    first..self.idx.len() as u32
                });
                Level { parts, base, far }
            })
            .collect();
        let slot = self.slots;
        self.slots += levels.len();
        self.kinds.push(Kind { levels, ball, width, slot, name: self.name });
        self.kinds.len() as u16 - 1
    }

    pub fn ball(&self, kind: u16) -> (Vec3, f32) {
        self.kinds[kind as usize].ball
    }
    pub fn width(&self, kind: u16) -> f32 {
        self.kinds[kind as usize].width
    }

    pub fn stats(&self) -> String {
        format!(
            "{} kinds, {:.2} M triangles, {:.1} MB",
            self.kinds.len(),
            self.idx.len() as f32 / 3e6,
            (self.verts.len() * 24 + self.idx.len() * 4) as f32 / 1e6
        )
    }
}

/// The copies to draw in one view, by level of each kind.
pub struct Lists<'a> {
    kinds: &'a [Kind],
    of: &'a mut [Vec<u32>],
    /// Things look as if they were so many times as far away, and at least so far.
    narrow: f32,
    coarse: f32,
}

impl Lists<'_> {
    /// A run of copies that lie side by side in memory, all of about the same `scale` and so many metres `away`.
    pub fn run(&mut self, kind: u16, copies: Range<u32>, away: f32, scale: f32) {
        let k = &self.kinds[kind as usize];
        let dist = (away * self.narrow).max(self.coarse) / scale;
        let l = k.levels.iter().position(|l| dist < l.far).unwrap_or(k.levels.len() - 1);
        self.of[k.slot + l].extend(copies);
    }
}

/// A copy that stays where it is.
pub struct Fixed {
    kind: u16,
    ball: (Vec3, f32),
    scale: f32,
}

/// Copies of one square of the land.
struct Cell {
    mid: Vec3,
    half: Vec3,
    copies: Range<u32>,
}

struct Draw {
    part: usize,
    idx: Range<u32>,
    base: i32,
    listed: Range<u32>,
}

pub struct World {
    kinds: Vec<Kind>,
    verts: Buffer,
    idx: Buffer,
    pub insts: Buffer,
    listed: Buffer,
    fixed: Vec<Fixed>,
    cells: Vec<Cell>,
    p_main: [RenderPipeline; PARTS],
    p_cast: [RenderPipeline; PARTS],
    lists: Vec<Vec<u32>>,
    all: Vec<u32>,
    draws: [Vec<Draw>; CASCADES + 1],
    /// Triangles in the picture and in the shadow maps of the last frame.
    pub drawn: [usize; 2],
}

/// Most copies in all lists of a frame.
const MOST: usize = 1 << 20;
/// Metres along each side of a square whose copies are looked at together.
const SQUARE: f32 = 48.0;

/// Buffers that the shaders need to know, made before everything else.
pub struct Copies {
    pub insts: Buffer,
    pub listed: Buffer,
}

impl Copies {
    pub fn new(g: &Gfx, most: usize) -> Self {
        let st = BufferUsages::STORAGE | BufferUsages::COPY_DST;
        Self { insts: g.buffer("copies", most as u64 * 32, st), listed: g.buffer("listed copies", MOST as u64 * 4, st) }
    }
}

impl World {
    /// `fixed`: copies that stay, which get the first places in the buffer. `layout`: of the group with the land and the copies.
    pub fn new(
        g: &Gfx,
        s: &Shared,
        layout: &BindGroupLayout,
        light: &BindGroupLayout,
        stage: Stage,
        copies: Copies,
        mut fixed: Vec<(u16, Copy)>,
    ) -> Self {
        let square = |c: &Copy| ((c.pos.x / SQUARE).floor() as i32, (c.pos.z / SQUARE).floor() as i32);
        fixed.sort_by_key(|(_, c)| square(c));
        let packed: Vec<Instance> = fixed.iter().map(|(_, c)| c.pack()).collect();
        g.queue.write_buffer(&copies.insts, 0, bytemuck::cast_slice(&packed));
        let mut cells = vec![];
        let list: Vec<Fixed> = fixed
            .iter()
            .map(|(kind, c)| {
                let (mid, r) = stage.kinds[*kind as usize].ball;
                let up = vec3(mid.x, mid.y * c.stretch, mid.z) * c.scale;
                Fixed { kind: *kind, ball: (c.pos + up, r * c.scale * c.stretch.max(1.0) + 0.2), scale: c.scale }
            })
            .collect();
        let mut from = 0;
        while from < fixed.len() {
            let to = from + fixed[from..].iter().take_while(|f| square(&f.1) == square(&fixed[from].1)).count();
            let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
            for f in &list[from..to] {
                (lo, hi) = (lo.min(f.ball.0 - f.ball.1), hi.max(f.ball.0 + f.ball.1));
            }
            cells.push(Cell { mid: (lo + hi) * 0.5, half: (hi - lo) * 0.5, copies: from as u32..to as u32 });
            from = to;
        }

        let m = g.shader("things", &[wgsl!("common"), wgsl!("land"), wgsl!("gbuf"), wgsl!("rock"), wgsl!("things")]);
        let attrs = vertex_attr_array![0 => Float32x3, 1 => Snorm8x4, 2 => Unorm16x2, 3 => Unorm8x4];
        let buffers = [Some(VertexBufferLayout { array_stride: 24, step_mode: VertexStepMode::Vertex, attributes: &attrs })];
        let depth = Some((DEPTH, true, CompareFunction::Greater));
        let main = |label, vs, fs, cull| {
            g.raster(Raster {
                label,
                layouts: &[&s.layout, layout],
                vs,
                fs: Some(fs),
                targets: &GBUF.map(target),
                buffers: &buffers,
                depth,
                cull,
                ..Raster::new(&m)
            })
        };
        let cast = |label, vs, fs| {
            let layouts = &[&s.layout, layout, light];
            g.raster(Raster { label, layouts, vs, fs, buffers: &buffers, depth, bias: BIAS, ..Raster::new(&m) })
        };
        Self {
            p_main: [
                main("solids", "vs_solid", "fs_solid", Some(Face::Back)),
                main("blades", "vs_blade", "fs_blade", None),
                main("leaves", "vs_leaf", "fs_leaf", None),
                main("sprays", "vs_spray", "fs_spray", None),
                main("trees afar", "vs_far", "fs_far", None),
            ],
            p_cast: [
                cast("solid shadows", "vs_solid_shadow", None),
                cast("blade shadows", "vs_blade_shadow", None),
                cast("leaf shadows", "vs_leaf_shadow", Some("fs_leaf_shadow")),
                cast("spray shadows", "vs_spray_shadow", Some("fs_spray_shadow")),
                cast("shadows of trees afar", "vs_far_shadow", Some("fs_far_shadow")),
            ],
            verts: g.buffer_init("vertices", &stage.verts, BufferUsages::VERTEX),
            idx: g.buffer_init("indices", &stage.idx, BufferUsages::INDEX),
            lists: vec![vec![]; stage.slots],
            kinds: stage.kinds,
            insts: copies.insts,
            listed: copies.listed,
            fixed: list,
            cells,
            all: vec![],
            draws: Default::default(),
            drawn: [0; 2],
        }
    }

    /// Chooses what the picture and the shadows that are due show. `meadow` adds the copies that come and go: it gets the
    /// number of the view (0 the picture, then the shadows) and what is seen there.
    /// `narrow`: how much smaller the angle of view is than usual, as a share of it. `coarse`: distance from which each view
    /// shows things at best.
    #[allow(clippy::too_many_arguments)]
    pub fn choose(
        &mut self,
        g: &Gfx,
        eye: Vec3,
        narrow: f32,
        coarse: [f32; CASCADES + 1],
        picture: &Sight,
        suns: &[Option<Sight>; CASCADES],
        meadow: impl Fn(usize, &Sight, &mut Lists),
    ) {
        self.all.clear();
        self.drawn = [0; 2];
        let views = std::iter::once(Some(picture)).chain(suns.iter().map(|s| s.as_ref()));
        for (v, sight) in views.enumerate() {
            self.draws[v].clear();
            let Some(sight) = sight else { continue };
            self.lists.iter_mut().for_each(|l| l.clear());
            let mut lists = Lists { kinds: &self.kinds, of: &mut self.lists, narrow, coarse: coarse[v] };
            for c in self.cells.iter().filter(|c| sight.sees_box(c.mid, c.half)) {
                for i in c.copies.clone() {
                    let f = &self.fixed[i as usize];
                    if sight.sees_ball(f.ball.0, f.ball.1) {
                        lists.run(f.kind, i..i + 1, f.ball.0.distance(eye) - f.ball.1 * 0.5, f.scale);
                    }
                }
            }
            meadow(v, sight, &mut lists);
            for k in &self.kinds {
                for (n, l) in k.levels.iter().enumerate() {
                    let list = &self.lists[k.slot + n];
                    if list.is_empty() || self.all.len() + list.len() > MOST {
                        continue;
                    }
                    let first = self.all.len() as u32;
                    self.all.extend(list);
                    for (part, idx) in l.parts.iter().enumerate().filter(|(_, i)| !i.is_empty()) {
                        self.drawn[v.min(1)] += idx.len() / 3 * list.len();
                        self.draws[v].push(Draw { part, idx: idx.clone(), base: l.base, listed: first..first + list.len() as u32 });
                    }
                }
            }
            self.draws[v].sort_by_key(|d| d.part);
        }
        g.queue.write_buffer(&self.listed, 0, bytemuck::cast_slice(&self.all));
    }

    /// Triangles of the last frame by name and level: in the picture, and in the shadow maps drawn anew.
    pub fn count(&self) -> Vec<(String, [usize; 2])> {
        let mut all: Vec<(String, [usize; 2])> = vec![];
        for (v, draws) in self.draws.iter().enumerate() {
            for d in draws {
                let owner = self.kinds.iter().find_map(|k| {
                    let n = k.levels.iter().position(|l| l.parts[d.part] == d.idx && l.base == d.base)?;
                    Some(format!("{} {n}", k.name))
                });
                let (name, n) = (owner.unwrap_or_default(), d.idx.len() / 3 * d.listed.len());
                match all.iter_mut().find(|a| a.0 == name) {
                    Some(a) => a.1[v.min(1)] += n,
                    None => all.push((name, if v == 0 { [n, 0] } else { [0, n] })),
                }
            }
        }
        all
    }

    /// `view`: 0 the picture, then the shadows. The land's group has to be bound.
    pub fn draw(&self, p: &mut RenderPass, view: usize) {
        p.set_vertex_buffer(0, self.verts.slice(..));
        p.set_index_buffer(self.idx.slice(..), IndexFormat::Uint32);
        let pipes = if view == 0 { &self.p_main } else { &self.p_cast };
        let mut last = usize::MAX;
        for d in &self.draws[view] {
            if d.part != last {
                p.set_pipeline(&pipes[d.part]);
                last = d.part;
            }
            p.draw_indexed(d.idx.clone(), d.base, d.listed.clone());
        }
    }
}

//! What the renderer draws: a bank of meshes with detail levels, placed
//! instances, the ground, and simplified shapes for light and collision.
use crate::mesh::{FMesh, FVert, HMesh, HVert, bounds, pack_n};
use bytemuck::{Pod, Zeroable};
use glam::{Affine3A, Quat, Vec3, Vec4, vec2, vec3};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Hard,
    Leaf,
}

#[derive(Clone, Copy, Debug)]
pub struct Lod {
    pub first: u32,
    pub count: u32,
    pub base: i32,
    /// Its indices are among the long ones.
    pub long: bool,
}

/// Indices of two or four bytes; few detail levels have vertices enough for the
/// long ones.
#[derive(Clone, Default)]
pub struct Indices {
    pub short: Vec<u16>,
    pub long: Vec<u32>,
}

impl Indices {
    /// Take in a mesh of `n` vertices that start at `base`.
    fn add(&mut self, i: &[u32], n: usize, base: usize) -> Lod {
        // the largest number means "start over" to some graphics cards
        let long = n >= u16::MAX as usize;
        let first = if long { self.long.len() } else { self.short.len() };
        if long {
            self.long.extend_from_slice(i);
        } else {
            self.short.extend(i.iter().map(|&i| i as u16));
            if i.len() % 2 == 1 {
                self.short.push(0); // uploads go by four bytes
            }
        }
        Lod { first: first as u32, count: i.len() as u32, base: base as i32, long }
    }
    /// Those of one detail level.
    pub fn of(&self, l: &Lod) -> Vec<u32> {
        let r = l.first as usize..(l.first + l.count) as usize;
        if l.long { self.long[r].to_vec() } else { self.short[r].iter().map(|&i| i as u32).collect() }
    }
}

/// The triangles that have an area; at the tip of a leaf or a ball half have none.
fn solid(i: &[u32], at: impl Fn(u32) -> [f32; 3]) -> Vec<u32> {
    let any = |t: &&[u32]| {
        let [a, b, c] = [t[0], t[1], t[2]].map(|k| Vec3::from(at(k)));
        (b - a).cross(c - a).length_squared() > 1e-16
    };
    i.chunks_exact(3).filter(any).flatten().copied().collect()
}

#[derive(Clone)]
pub struct MeshDef {
    pub kind: Kind,
    pub lods: Vec<Lod>,
    pub c: Vec3,
    pub r: f32,
    /// Height of the mesh; low things are left out of the distant shadow maps.
    pub tall: f32,
    /// Apparent sizes (radius over distance) at which the next detail level takes over.
    pub steps: [f32; 3],
    /// Apparent size (radius over distance) below which it is not drawn.
    pub fade: f32,
}

impl MeshDef {
    /// Where the bounding ball ends up, and how large it is there.
    fn ball(&self, m: &Affine3A) -> (Vec3, f32) {
        let s = [m.x_axis, m.y_axis, m.z_axis].iter().map(|v| v.length()).fold(0.0, f32::max);
        (m.transform_point3(self.c), self.r * s)
    }
}

/// Apparent size of a blade (its size over distance) that no longer needs its shape.
const GRAIN: f32 = 0.004;

#[derive(Clone, Default)]
pub struct Bank {
    pub hv: Vec<HVert>,
    pub hi: Indices,
    pub fv: Vec<FVert>,
    pub fi: Indices,
    pub defs: Vec<MeshDef>,
}

impl Bank {
    /// Free the vertex data.
    pub fn drop_data(&mut self) {
        self.hv = vec![];
        self.hi = Indices::default();
        self.fv = vec![];
        self.fi = Indices::default();
    }
    pub fn hard(&mut self, lods: Vec<HMesh>) -> u32 {
        let (c, r) = bounds(lods.iter().flat_map(|m| m.v.iter().map(|v| v.pos)));
        let mut out = vec![];
        for m in &lods {
            out.push(self.hi.add(&solid(&m.i, |k| m.v[k as usize].pos), m.v.len(), self.hv.len()));
            self.hv.extend_from_slice(&m.v);
        }
        let tall = height(lods[0].v.iter().map(|v| v.pos[1]));
        self.defs.push(MeshDef { kind: Kind::Hard, lods: out, c, r, tall, steps: [0.50, 0.155, 0.0], fade: 0.0 });
        self.defs.len() as u32 - 1
    }
    /// The detail levels of a plant: all four, or only the coarser three or two.
    /// Other things have one. `keep` scales how large it must look to keep its detail.
    pub fn leaf(&mut self, lods: Vec<FMesh>, keep: f32, fade: f32) -> u32 {
        let (c, r) = bounds(lods.iter().flat_map(|m| m.v.iter().map(|v| v.pos)));
        let mut out = vec![];
        for m in &lods {
            out.push(self.fi.add(&solid(&m.i, |k| m.v[k as usize].pos), m.v.len(), self.fv.len()));
            self.fv.extend_from_slice(&m.v);
        }
        let tall = height(lods[0].v.iter().map(|v| v.pos[1]));
        // the last level may take over once a blade is a speck
        let far = lods.iter().rev().nth(1).and_then(FMesh::grain).map_or(0.0, |g| GRAIN * r / g);
        let steps = match lods.len() {
            4 => [0.50 / keep, 0.155 / keep, far],
            3 => [0.28 / keep, far * 0.75, 0.0],
            2 => [far * 0.75, 0.0, 0.0],
            _ => [0.0; 3],
        };
        self.defs.push(MeshDef { kind: Kind::Leaf, lods: out, c, r, tall, steps, fade });
        self.defs.len() as u32 - 1
    }
}

fn height(y: impl Iterator<Item = f32>) -> f32 {
    let (lo, hi) = y.fold((f32::MAX, f32::MIN), |(a, b), y| (a.min(y), b.max(y)));
    (hi - lo).max(0.0)
}

/// GPU instance; see `Inst` in geom.wgsl for the meaning of a, b and c.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Inst {
    pub m: [[f32; 4]; 3],
    pub a: [f32; 4],
    pub b: [f32; 4],
    pub c: [f32; 4],
}

impl Inst {
    pub fn new(m: &Affine3A, a: [f32; 4], b: [f32; 4]) -> Self {
        let mut s = Self { m: [[0.0; 4]; 3], a, b, c: [0.0; 4] };
        s.set(m);
        s
    }
    pub fn set(&mut self, m: &Affine3A) {
        let (x, y, z, t) = (m.x_axis, m.y_axis, m.z_axis, m.translation);
        for k in 0..3 {
            self.m[k] = [x[k], y[k], z[k], t[k]];
        }
    }
}

#[derive(Clone, Copy)]
pub struct Obj {
    pub mesh: u32,
    pub inst: u32,
    pub c: Vec3,
    pub r: f32,
    /// How far wind may carry its parts out of that ball.
    pub sway: f32,
    pub cast: bool,
    pub show: bool,
}

/// Oriented box: centre, half extents, axes. Used for light, sight and feet.
#[derive(Clone, Copy, Debug)]
pub struct Obb {
    pub c: Vec3,
    pub h: Vec3,
    pub ax: [Vec3; 3],
}

impl Obb {
    pub fn new(c: Vec3, h: Vec3, yaw: f32) -> Self {
        let q = Quat::from_rotation_y(yaw);
        Self { c, h, ax: [q * Vec3::X, Vec3::Y, q * Vec3::Z] }
    }
    pub fn local(&self, p: Vec3) -> Vec3 {
        let d = p - self.c;
        vec3(d.dot(self.ax[0]), d.dot(self.ax[1]), d.dot(self.ax[2]))
    }
    pub fn world(&self, l: Vec3) -> Vec3 {
        self.c + self.ax[0] * l.x + self.ax[1] * l.y + self.ax[2] * l.z
    }
    /// Distance along a ray to the first hit, if any.
    pub fn ray(&self, o: Vec3, d: Vec3) -> Option<f32> {
        let ro = self.local(o);
        let rd = vec3(d.dot(self.ax[0]), d.dot(self.ax[1]), d.dot(self.ax[2]));
        let (mut t0, mut t1) = (0.0f32, f32::MAX);
        for k in 0..3 {
            if rd[k].abs() < 1e-7 {
                if ro[k].abs() > self.h[k] {
                    return None;
                }
                continue;
            }
            let (a, b) = ((-self.h[k] - ro[k]) / rd[k], (self.h[k] - ro[k]) / rd[k]);
            t0 = t0.max(a.min(b));
            t1 = t1.min(a.max(b));
        }
        (t0 <= t1).then_some(t0)
    }
    /// How far beside the box this place lies on the plan; negative within.
    pub fn beside(&self, x: f32, z: f32) -> f32 {
        let l = self.local(vec3(x, self.c.y, z)).abs() - self.h;
        vec2(l.x.max(0.0), l.z.max(0.0)).length() + l.x.max(l.z).min(0.0)
    }
    /// Is a point inside, or no farther outside than `gap`?
    pub fn holds(&self, p: Vec3, gap: f32) -> bool {
        self.local(p).abs().cmple(self.h + gap).all()
    }
    /// Floor, roof and walls of a container: all but its doors, which are where the first axis points.
    pub fn sheets(&self) -> [Obb; 5] {
        let (h, t) = (self.h, 0.05);
        [
            (vec3(0.0, 0.075 - h.y, 0.0), vec3(h.x, 0.075, h.z)),
            (vec3(0.0, h.y - t, 0.0), vec3(h.x, t, h.z)),
            (vec3(0.0, 0.0, h.z - t), vec3(h.x, h.y, t)),
            (vec3(0.0, 0.0, t - h.z), vec3(h.x, h.y, t)),
            (vec3(t - h.x, 0.0, 0.0), vec3(t, h.y, h.z)),
        ]
        .map(|(c, h)| Obb { c: self.world(c), h, ax: self.ax })
    }
    /// How far each axis of `b` runs along axis `k` of this box.
    fn along(&self, b: &Obb, k: usize) -> Vec3 {
        Vec3::from(b.ax.map(|a| a.dot(self.ax[k]).abs()))
    }
    /// Does `b` cover this box, but for a rim?
    fn within(&self, b: &Obb) -> bool {
        let d = b.local(self.c).abs();
        (0..3).all(|k| d[k] + b.along(self, k).dot(self.h) < b.h[k] + 0.3)
    }
    /// The biggest box inside this one and a neighbour, if they face the same way
    /// and leave no more than a slit between them along axis `k`.
    fn join(&self, b: &Obb, k: usize) -> Option<Obb> {
        let d = self.local(b.c);
        let (mut lo, mut hi) = (-self.h, self.h);
        for i in 0..3 {
            let m = self.along(b, i);
            let j = m.max_position();
            // half of `b` along this axis, less what its tilt takes away
            let e = 2.0 * m[j] * b.h[j] - m.dot(b.h);
            if m[j] < 0.996 || (i == k && d[k].abs() > self.h[k] + e + 0.16) {
                return None;
            }
            let (a, z) = (d[i] - e, d[i] + e);
            (lo[i], hi[i]) = if i == k { (lo[i].min(a), hi[i].max(z)) } else { (lo[i].max(a), hi[i].min(z)) };
        }
        let h = (hi - lo) * 0.5;
        (h.min_element() > 0.3).then(|| Obb { c: self.world(lo + h), h, ax: self.ax })
    }
}

/// Boxes that stand together hide more as one. This adds the biggest box inside
/// every such pair, and pairs of those, and drops what a bigger one covers.
pub fn joined(boxes: &[Obb]) -> Vec<Obb> {
    let size = |b: &Obb| b.h.element_product();
    let mut all = boxes.to_vec();
    let mut n = 1;
    while n < all.len() {
        for (a, b) in (0..n).flat_map(|i| [(i, n), (n, i)]) {
            for k in 0..3 {
                if let Some(m) = all[a].join(&all[b], k)
                    && size(&m) > 1.2 * size(&all[a]).max(size(&all[b]))
                    && !all.iter().any(|b| m.within(b))
                {
                    all.push(m);
                }
            }
        }
        n += 1;
    }
    let covered = |s: &Obb| all.iter().any(|b| size(b) > 1.05 * size(s) && s.within(b));
    all.iter().filter(|b| !covered(b)).copied().collect()
}

/// Box as the light probes see it.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct GiBox {
    pub c: [f32; 4],
    pub x: [f32; 4],
    pub y: [f32; 4],
    pub z: [f32; 4],
    pub col: [f32; 4],
}

impl GiBox {
    pub fn new(b: &Obb, col: Vec3) -> Self {
        let ax = |k: usize| b.ax[k].extend(b.h[k]).to_array();
        Self { c: b.c.extend(0.0).to_array(), x: ax(0), y: ax(1), z: ax(2), col: col.extend(1.0).to_array() }
    }
    /// The sheets of an open container, in the colour of its lining.
    pub fn lining(body: &Obb) -> [Self; 5] {
        body.sheets().map(|b| Self::new(&b, vec3(0.26, 0.24, 0.20)))
    }
}

/// A container that nobody has opened yet. The light probes take it for a solid block.
#[derive(Clone)]
pub struct Shut {
    /// Its place among the doors, two to a container.
    pub pair: usize,
    /// The block among `gi_boxes`.
    pub block: usize,
    pub body: Obb,
}

/// Soft foliage volume for the light probes: centre and radius, colour and density.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Blob {
    pub c: [f32; 4],
    pub col: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct GVert {
    pub pos: [f32; 3],
    pub nrm: [i8; 4],
}

impl GVert {
    pub fn new(p: Vec3, n: Vec3) -> Self {
        Self { pos: p.into(), nrm: pack_n(n, 0.0) }
    }
}

#[derive(Clone, Default)]
pub struct Ground {
    pub v: Vec<GVert>,
    pub i: Vec<u32>,
    /// rgba8: how deep under water, moss, dirt, occlusion.
    pub map: Vec<u8>,
    pub map_size: (u32, u32),
}

/// Extent of the walkable yard: min x, min z, size x, size z.
pub const YARD: [f32; 4] = [-34.0, -44.0, 68.0, 78.0];
pub const WATER_Y: f32 = -0.035;

#[derive(Clone, Default)]
pub struct World {
    pub bank: Bank,
    pub insts: Vec<Inst>,
    pub objs: Vec<Obj>,
    pub ground: Ground,
    pub gi_boxes: Vec<GiBox>,
    pub shut: Vec<Shut>,
    /// The other containers. Light and rain know their insides.
    pub open: Vec<Obb>,
    pub gi_blobs: Vec<Blob>,
    /// xyz and reach of each festoon lamp.
    pub lamps: Vec<Vec4>,
    /// Solid boxes for walking.
    pub solids: Vec<Obb>,
    /// Boxes big and opaque enough to hide things behind them.
    pub blinds: Vec<Obb>,
    /// The same, joined where they stand together.
    pub stacks: Vec<Obb>,
    /// Instances below this index stand still, except those listed in `moved`.
    pub fixed: usize,
    pub moved: Vec<u32>,
}

impl World {
    pub fn place(&mut self, mesh: u32, m: &Affine3A, a: [f32; 4], b: [f32; 4]) -> usize {
        let d = &self.bank.defs[mesh as usize];
        let (c, r) = d.ball(m);
        let sway = if d.kind == Kind::Leaf { a[1] + 0.15 * a[2] } else { 0.0 };
        let inst = self.insts.len() as u32;
        self.insts.push(Inst::new(m, a, b));
        self.objs.push(Obj { mesh, inst, c, r, sway, cast: true, show: true });
        self.objs.len() - 1
    }
    /// Move an object and its bounds.
    pub fn move_to(&mut self, obj: usize, m: &Affine3A) {
        let o = &mut self.objs[obj];
        (o.c, o.r) = self.bank.defs[o.mesh as usize].ball(m);
        self.insts[o.inst as usize].set(m);
    }
    /// Free what only the graphics card needs, once it has its copy.
    pub fn drop_data(&mut self) {
        self.bank.drop_data();
        self.ground = Ground::default();
    }
    /// Let the light probes into a container, once.
    pub fn unseal(&mut self, pair: usize) {
        if let Some(k) = self.shut.iter().position(|s| s.pair == pair) {
            let Shut { block, body, .. } = self.shut.swap_remove(k);
            let [first, rest @ ..] = GiBox::lining(&body);
            self.gi_boxes[block] = first;
            self.gi_boxes.extend(rest);
            self.open.push(body);
        }
    }
}

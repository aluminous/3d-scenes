//! Building blocks of plants and things: ribbons, cards, tubes.

use crate::atlas::{Cell, SHEET};
use glam::{Mat3, Quat, Vec2, Vec3, vec2, vec3};

/// What a triangle is drawn as.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    /// Opaque, one of the scanned surfaces, seen from one side.
    Solid,
    /// A blade or a stem: opaque, seen from both sides, never thinner than a pixel.
    Blade,
    /// From a plant sheet, with its cut-out.
    Leaf,
    /// Many twigs in one picture, painted when the scene is made.
    Spray,
    /// A picture of a whole tree that turns to the eye.
    Far,
}
pub const PARTS: usize = 5;

/// Half of this many metres is the widest that a blade can be.
const BLADE: f32 = 0.06;
/// A solid's texture repeats up to this often over a mesh.
const REPEATS: f32 = 16.0;

/// Flags next to the number of the texture's layer.
pub const STEM: u8 = 16; // turns to face the eye
pub const PETAL: u8 = 32; // keeps its colour when the plant dries

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Debug, Default)]
pub struct Vertex {
    pub pos: [f32; 3],
    /// Last: for blades how far to the side, -1 to 1.
    pub nrm: [i8; 4],
    pub uv: [u16; 2],
    /// Occlusion, how far the wind moves it, its place in the wind's rhythm, texture layer and flags.
    pub mat: [u8; 4],
}

fn unit(v: Vec3) -> [i8; 3] {
    (v.normalize_or(Vec3::Y) * 127.0).round().to_array().map(|a| a as i8)
}
fn byte(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}
fn wide(v: f32) -> u16 {
    (v.clamp(0.0, 1.0) * 65535.0 + 0.5) as u16
}

/// How a piece is shaded and moves.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub ao: f32,
    pub sway: f32,
    pub phase: f32,
    pub layer: u8,
}

#[derive(Default, Clone)]
pub struct Mesh {
    pub verts: Vec<Vertex>,
    pub idx: [Vec<u32>; PARTS],
}

/// A point along a blade: where, half its width, and its texture from foot (0) to tip (1).
#[derive(Clone, Copy, Debug)]
pub struct Rib {
    pub at: Vec3,
    pub half: f32,
    pub t: f32,
}

impl Mesh {
    pub fn tris(&self) -> usize {
        self.idx.iter().map(|i| i.len() / 3).sum()
    }

    /// The same shape from far away: what lies in one of `n` cells to a side becomes one point.
    pub fn coarse(&self, n: f32) -> Mesh {
        let at = |v: &Vertex| Vec3::from_array(v.pos);
        let (lo, hi) = self.verts.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), v| (lo.min(at(v)), hi.max(at(v))));
        let cell = (hi - lo).max_element() / n;
        let mut points: std::collections::BTreeMap<[i32; 3], (u32, Vec3, Vec3, f32)> = Default::default();
        let mut m = Mesh::default();
        let to: Vec<u32> = self
            .verts
            .iter()
            .map(|v| {
                let key = ((at(v) - lo) / cell).floor().as_ivec3().to_array();
                let next = points.len() as u32;
                let p = points.entry(key).or_insert_with(|| {
                    m.verts.push(*v);
                    (next, Vec3::ZERO, Vec3::ZERO, 0.0)
                });
                p.1 += at(v);
                p.2 += vec3(v.nrm[0] as f32, v.nrm[1] as f32, v.nrm[2] as f32);
                p.3 += 1.0;
                p.0
            })
            .collect();
        for (k, sum, n, count) in points.values() {
            let v = &mut m.verts[*k as usize];
            v.pos = (*sum / *count).to_array();
            v.nrm[..3].copy_from_slice(&unit(*n));
        }
        for (part, idx) in self.idx.iter().enumerate() {
            let mut seen = std::collections::BTreeSet::new();
            for t in idx.chunks_exact(3) {
                let [a, b, c] = [to[t[0] as usize], to[t[1] as usize], to[t[2] as usize]];
                let mut key = [a, b, c];
                key.sort();
                if a != b && b != c && c != a && seen.insert(key) {
                    m.idx[part].extend([a, b, c]);
                }
            }
        }
        m
    }

    pub fn put(&mut self, pos: Vec3, nrm: Vec3, side: f32, uv: Vec2, l: Look) -> u32 {
        let [x, y, z] = unit(nrm);
        self.verts.push(Vertex {
            pos: pos.to_array(),
            nrm: [x, y, z, (side.clamp(-1.0, 1.0) * 127.0).round() as i8],
            uv: [wide(uv.x), wide(uv.y)],
            mat: [byte(l.ao), byte(l.sway), byte(l.phase), l.layer],
        });
        self.verts.len() as u32 - 1
    }

    pub fn tri(&mut self, part: Part, a: u32, b: u32, c: u32) {
        self.idx[part as usize].extend([a, b, c]);
    }
    pub fn quad(&mut self, part: Part, a: u32, b: u32, c: u32, d: u32) {
        self.idx[part as usize].extend([a, b, c, c, b, d]);
    }

    /// A blade along `ribs`, its flat side towards `face`; the last point closes it to a tip. `look` gives the shading by `t`.
    pub fn blade(&mut self, ribs: &[Rib], face: Vec3, cell: Cell, look: impl Fn(f32) -> Look) {
        let ([x, y, w, h], _) = cell;
        let uv = |s: f32, t: f32| vec2(x as f32 + w as f32 * (0.5 + 0.46 * s), y as f32 + 2.0 + (h as f32 - 4.0) * (1.0 - t)) / SHEET;
        let mut last = None;
        for (i, r) in ribs.iter().enumerate() {
            let l = look(r.t);
            if i + 1 == ribs.len() && r.half <= 0.0 {
                let tip = self.put(r.at, face, 0.0, uv(0.0, r.t), l);
                if let Some((a, b)) = last {
                    self.tri(Part::Blade, a, b, tip);
                }
                return;
            }
            let a = self.put(r.at, face, -r.half * 2.0 / BLADE, uv(-1.0, r.t), l);
            let b = self.put(r.at, face, r.half * 2.0 / BLADE, uv(1.0, r.t), l);
            if let Some((c, d)) = last {
                self.quad(Part::Blade, c, d, a, b);
            }
            last = Some((a, b));
        }
    }

    /// A stem that always faces the eye.
    pub fn stem(&mut self, ribs: &[Rib], cell: Cell, look: impl Fn(f32) -> Look) {
        let n = ribs.len();
        self.blade(ribs, (ribs[n - 1].at - ribs[0].at).normalize_or(Vec3::Y), cell, |t| {
            let l = look(t);
            Look { layer: l.layer | STEM, ..l }
        });
    }

    /// A picture of a leaf or flower. `foot`: where its stalk ends; `up` and `right`: how it lies, as long as it is large;
    /// `bend`: how far its tip hangs back, as an angle; `parts`: how many pieces to bend it in. `cup`: how far its sides fold up.
    #[allow(clippy::too_many_arguments)]
    pub fn leaf(&mut self, cell: Cell, foot: Vec3, up: Vec3, right: Vec3, bend: f32, cup: f32, parts: usize, look: impl Fn(f32) -> Look) {
        let ([x, y, w, h], stalk) = cell;
        let uv = |s: f32, t: f32| vec2(x as f32 + w as f32 * s, y as f32 + h as f32 * (1.0 - t)) / SHEET;
        let face = right.cross(up).normalize_or(Vec3::Y);
        let (axis, long) = (right.normalize_or(Vec3::X), up.length());
        let mut at = foot;
        let mut last: Option<[u32; 3]> = None;
        let sides = if cup.abs() > 0.01 { 3 } else { 2 };
        for i in 0..=parts {
            let t = i as f32 / parts as f32;
            let turn = Quat::from_axis_angle(axis, -bend * t);
            let n = turn * face;
            let l = look(t);
            let row: [u32; 3] = std::array::from_fn(|k| {
                if k >= sides {
                    return 0;
                }
                let s = k as f32 / (sides - 1) as f32;
                let off = right * (s - stalk);
                let lift = n * (off.length() * cup);
                let tilt = -(off.normalize_or_zero()) * cup;
                self.put(at + off + lift, (n + tilt).normalize(), 0.0, uv(s, t), l)
            });
            if let Some(b) = last {
                for k in 0..sides - 1 {
                    self.quad(Part::Leaf, b[k], b[k + 1], row[k], row[k + 1]);
                }
            }
            last = Some(row);
            at += Quat::from_axis_angle(axis, -bend * (t + 0.5 / parts as f32)) * (up / up.length()) * (long / parts as f32);
        }
    }

    /// A round flower seen from above: a disc that rises (or sinks) to the rim by `cup`. `size` is its radius.
    pub fn disc(&mut self, cell: Cell, at: Vec3, face: Vec3, size: f32, cup: f32, sides: usize, look: Look) {
        let ([x, y, w, h], _) = cell;
        let q = Quat::from_rotation_arc(Vec3::Y, face.normalize_or(Vec3::Y));
        let mid = vec2(x as f32 + w as f32 * 0.5, y as f32 + h as f32 * 0.5);
        let half = vec2(w as f32, h as f32) * 0.5;
        let c = self.put(at, face, 0.0, mid / SHEET, look);
        // the corners reach beyond the round picture, but stay inside its cell
        let reach = 1.0 / (std::f32::consts::PI / sides as f32).cos();
        let ring: Vec<u32> = (0..sides)
            .map(|k| {
                let a = (k as f32 + 0.5) / sides as f32 * std::f32::consts::TAU;
                let d = vec2(a.cos(), a.sin()) * reach;
                let uv = (mid + (d.clamp(Vec2::NEG_ONE, Vec2::ONE)) * half * 0.98) / SHEET;
                let d = d.clamp(Vec2::NEG_ONE, Vec2::ONE);
                let n = q * vec3(-d.x * cup, 1.0, -d.y * cup);
                self.put(at + q * vec3(d.x, cup, d.y) * size, n, 0.0, uv, look)
            })
            .collect();
        for k in 0..sides {
            self.tri(Part::Leaf, c, ring[(k + 1) % sides], ring[k]);
        }
    }

    /// A round bar through points with radii, its texture going `around` times round it and once along every `long` metres.
    /// `shape` makes it uneven: a factor for the radius by angle, place and radius.
    pub fn tube(
        &mut self,
        path: &[(Vec3, f32)],
        sides: usize,
        around: f32,
        long: f32,
        shape: impl Fn(f32, Vec3, f32) -> f32,
        look: impl Fn(f32) -> Look,
    ) {
        let n = path.len();
        let dir = |i: usize| (path[(i + 1).min(n - 1)].0 - path[i.saturating_sub(1)].0).normalize_or(Vec3::Y);
        let mut frame = Mat3::from_quat(Quat::from_rotation_arc(Vec3::Y, dir(0)));
        let (mut last, mut gone): (Option<u32>, f32) = (None, 0.0);
        for (i, (p, r)) in path.iter().enumerate() {
            let turn = Quat::from_rotation_arc(frame.y_axis, dir(i));
            frame = Mat3::from_quat(turn) * frame;
            if i > 0 {
                gone += p.distance(path[i - 1].0);
            }
            let l = look(i as f32 / (n - 1).max(1) as f32);
            let first = self.verts.len() as u32;
            for k in 0..=sides {
                let a = k as f32 / sides as f32 * std::f32::consts::TAU;
                let d = frame.x_axis * a.cos() + frame.z_axis * a.sin();
                let uv = vec2(k as f32 / sides as f32 * around, (gone / long).min(REPEATS)) / REPEATS;
                // the slope of the unevenness turns the normal
                let e = 0.12;
                let side = frame.z_axis * a.cos() - frame.x_axis * a.sin();
                let at = |a: f32| shape(a % std::f32::consts::TAU, *p, *r);
                let bend = (at(a + e) - at(a - e + std::f32::consts::TAU)) / (2.0 * e);
                self.put(*p + d * *r * at(a), d - side * bend, 0.0, uv, l);
            }
            if let Some(b) = last {
                for k in 0..sides as u32 {
                    self.quad(Part::Solid, b + k, first + k, b + k + 1, first + k + 1);
                }
            }
            last = Some(first);
        }
    }

    /// Adds a copy of another mesh: turned, `size` times as large and moved.
    pub fn add(&mut self, m: &Mesh, turn: Quat, size: f32, to: Vec3) {
        let first = self.verts.len() as u32;
        self.verts.extend(m.verts.iter().map(|v| {
            let [x, y, z, w] = v.nrm;
            let [a, b, c] = unit(turn * vec3(x as f32, y as f32, z as f32));
            let w = (w as f32 * size).clamp(-127.0, 127.0) as i8;
            Vertex { pos: (turn * Vec3::from(v.pos) * size + to).to_array(), nrm: [a, b, c, w], ..*v }
        }));
        for (to, from) in self.idx.iter_mut().zip(&m.idx) {
            to.extend(from.iter().map(|i| i + first));
        }
    }

    /// The smallest ball around the middle of the mesh's box.
    pub fn ball(&self) -> (Vec3, f32) {
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for v in &self.verts {
            (lo, hi) = (lo.min(v.pos.into()), hi.max(v.pos.into()));
        }
        let c = (lo + hi) * 0.5;
        let r = self.verts.iter().map(|v| Vec3::from(v.pos).distance_squared(c)).fold(0.0, f32::max).sqrt();
        (c, r)
    }
}

/// Texture coordinates of a solid with a sheet of its own, 0 to 1.
pub fn whole(uv: Vec2) -> Vec2 {
    uv / REPEATS
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Debug, Default)]
pub struct Instance {
    pub pos: [f32; 3],
    pub scale: f32,
    /// Turn round the upright axis (16 bits), lean along x and z (8 bits each).
    pub turn: u32,
    /// Red, green and blue of its tint, half of which is 1; how dry it is.
    pub tint: u32,
    /// How high it is stretched (half is 1), when it goes with distance, how much the wind moves it, which reach it has.
    pub more: u32,
    pub spare: u32,
}

/// One copy of a kind, before it is packed.
#[derive(Clone, Copy, Debug)]
pub struct Copy {
    pub pos: Vec3,
    pub yaw: f32,
    pub lean: Vec2,
    pub scale: f32,
    pub stretch: f32,
    pub tint: Vec3,
    pub dry: f32,
    pub prio: f32,
    pub give: f32,
    /// 0 to 3: goes with the distance like the layers of the meadow; 4: stays.
    pub reach: u8,
}

impl Default for Copy {
    fn default() -> Self {
        Self {
            pos: Vec3::ZERO,
            yaw: 0.0,
            lean: Vec2::ZERO,
            scale: 1.0,
            stretch: 1.0,
            tint: Vec3::ONE,
            dry: 0.0,
            prio: 1.0,
            give: 1.0,
            reach: 4,
        }
    }
}

impl Copy {
    pub fn pack(&self) -> Instance {
        let turn = (self.yaw / std::f32::consts::TAU).rem_euclid(1.0);
        let lean = (self.lean.clamp(Vec2::NEG_ONE, Vec2::ONE) * 127.0).round();
        let bytes = |b: [u8; 4]| u32::from_le_bytes(b);
        let t = self.tint * 0.5;
        Instance {
            pos: self.pos.to_array(),
            scale: self.scale,
            turn: (turn * 65535.0) as u32 | (lean.x as i8 as u8 as u32) << 16 | (lean.y as i8 as u8 as u32) << 24,
            tint: bytes([byte(t.x), byte(t.y), byte(t.z), byte(self.dry)]),
            more: bytes([byte(self.stretch * 0.5), byte(self.prio), byte(self.give), self.reach]),
            spare: 0,
        }
    }
}

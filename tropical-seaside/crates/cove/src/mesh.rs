//! Vertex format and a small mesh builder.

use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Quat, Vec2, Vec3, Vec4, vec2, vec3};
use std::collections::BTreeMap;
use std::f32::consts::TAU;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    /// Normal and ambient occlusion.
    pub nrm: [i8; 4],
    pub uv: [f32; 2],
    /// Material, tint, branch sway, flutter.
    pub a: [u8; 4],
    /// Lean, phase, light let through, follows ground.
    pub b: [u8; 4],
}

/// How a vertex is shaded and how it moves in the wind. All values 0..1 except `lean` (0..2.55).
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub mat: u8,
    pub tint: f32,
    pub sway: f32,
    pub flutter: f32,
    pub lean: f32,
    pub phase: f32,
    pub through: f32,
    pub ground: bool,
    pub ao: f32,
}

impl Default for Look {
    fn default() -> Self {
        Self { mat: 0, tint: 0.5, sway: 0.0, flutter: 0.0, lean: 0.0, phase: 0.0, through: 0.0, ground: false, ao: 1.0 }
    }
}

/// Kinds of surface. The shaders know them by the same names: `ROCK` is `M_ROCK` there.
pub mod mat {
    macro_rules! kinds {
        ($($name:ident = $value:literal,)*) => {
            $(pub const $name: u8 = $value;)*
            pub const WGSL: &str = concat!($("const M_", stringify!($name), " = ", stringify!($value), ";\n"),*);
        };
    }
    kinds! {
        ROCK = 0,
        BARK = 1,
        DRIFT = 2,
        CANVAS = 3,
        ROPE = 4,
        PALM = 5,
        PLAIN = 6,
        EMBER = 7,
        HUSK = 8,
        SHELL = 9,
        PAINT = 10,
        GLOW = 11,
        FAR = 12,
        // modelled blades
        GRASS = 200,
        FROND = 201,
        BROAD = 202,
        FERN = 203,
        PETAL = 204,
        GLORY = 205,
        DRY = 206,
        FEATHER = 207,
        LEAF = 208,
        SHED = 209,
    }
}

#[derive(Default, Clone)]
pub struct Mesh {
    pub verts: Vec<Vertex>,
    pub idx: Vec<u32>,
}

fn u8n(x: f32) -> u8 {
    (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

impl Mesh {
    pub fn push(&mut self, p: Vec3, n: Vec3, uv: Vec2, l: &Look) -> u32 {
        let q = |x: f32| (x.clamp(-1.0, 1.0) * 127.0).round() as i8;
        self.verts.push(Vertex {
            pos: p.into(),
            nrm: [q(n.x), q(n.y), q(n.z), q(l.ao)],
            uv: uv.into(),
            a: [l.mat, u8n(l.tint), u8n(l.sway), u8n(l.flutter)],
            b: [u8n(l.lean / 2.55), u8n(l.phase.rem_euclid(1.0)), u8n(l.through), if l.ground { 255 } else { 0 }],
        });
        self.verts.len() as u32 - 1
    }

    pub fn tri(&mut self, a: u32, b: u32, c: u32) {
        self.idx.extend([a, b, c]);
    }

    pub fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.idx.extend([a, b, c, a, c, d]);
    }

    pub fn append(&mut self, o: &Mesh, at: Vec3, rot: Quat) {
        let base = self.verts.len() as u32;
        for v in &o.verts {
            let n = rot * vec3(v.nrm[0] as f32, v.nrm[1] as f32, v.nrm[2] as f32);
            let mut w = *v;
            w.pos = (at + rot * Vec3::from(v.pos)).into();
            w.nrm = [n.x.round() as i8, n.y.round() as i8, n.z.round() as i8, v.nrm[3]];
            self.verts.push(w);
        }
        self.idx.extend(o.idx.iter().map(|i| i + base));
    }

    /// How far the wind can move any part of it, in metres for each m/s. Follows `sway` in `world.wgsl`.
    pub fn give(&self) -> f32 {
        let most = |v: &Vertex| {
            let [_, _, sway, flutter] = v.a.map(|x| x as f32 / 255.0);
            let lean = v.b[0] as f32 / 100.0;
            0.125 * (1.1 * lean * lean + 0.47 * sway + 0.08 * flutter)
        };
        self.verts.iter().map(most).fold(0.0, f32::max)
    }

    /// Sphere round these triangles, centred in their box.
    pub fn bounds(&self, idx: &[u32]) -> (Vec3, f32) {
        let points = || idx.iter().map(|i| Vec3::from(self.verts[*i as usize].pos));
        let (lo, hi) = points().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
        let c = (lo + hi) * 0.5;
        (c, points().map(|p| c.distance(p)).fold(0.0, f32::max))
    }

    /// The triangles sorted by which cube of a grid they are in.
    pub fn in_cubes(&self, size: f32) -> Vec<Vec<u32>> {
        let at = |i: u32| Vec3::from(self.verts[i as usize].pos);
        let mut cubes: BTreeMap<[i32; 3], Vec<u32>> = BTreeMap::new();
        for t in self.idx.chunks_exact(3) {
            let c = (at(t[0]) + at(t[1]) + at(t[2])) / (3.0 * size);
            cubes.entry(c.floor().as_ivec3().to_array()).or_default().extend(t);
        }
        cubes.into_values().collect()
    }

    /// The same triangles, but with single leaves flat instead of folded along the rib. The outline stays, at half the
    /// triangles. `leaflet` puts each vertex on a rib right after the one beside it on the edge, which takes its place.
    pub fn with_flat_leaves(&self, idx: &[u32]) -> Vec<u32> {
        let flat = |i: u32| {
            let v = &self.verts[i as usize];
            let on_rib = v.a[0] == mat::LEAF && v.uv[0] == 0.5 && v.uv[1] > 0.0 && v.uv[1] < 1.0;
            if on_rib { i - 1 } else { i }
        };
        let tris = idx.chunks_exact(3).map(|t| [flat(t[0]), flat(t[1]), flat(t[2])]);
        tris.filter(|[a, b, c]| a != b && b != c && c != a).flatten().collect()
    }

    /// Hold it still at its foot, so that it does not slide about on what it grows from. `len` is how far off it is free.
    pub fn rooted(mut self, len: f32) -> Self {
        for v in &mut self.verts {
            let free = (Vec3::from(v.pos).length() / len).min(1.0);
            for x in [&mut v.a[2], &mut v.b[0]] {
                *x = (*x as f32 * free) as u8;
            }
        }
        self
    }

    /// Recompute smooth normals from the faces, keeping occlusion.
    pub fn smooth_normals(&mut self) {
        let mut n = vec![Vec3::ZERO; self.verts.len()];
        for t in self.idx.chunks(3) {
            let p = [0, 1, 2].map(|k| Vec3::from(self.verts[t[k] as usize].pos));
            let c = (p[1] - p[0]).cross(p[2] - p[0]);
            for k in t {
                n[*k as usize] += c;
            }
        }
        for (v, n) in self.verts.iter_mut().zip(n) {
            let n = n.normalize_or(Vec3::Y) * 127.0;
            v.nrm = [n.x as i8, n.y as i8, n.z as i8, v.nrm[3]];
        }
    }

    /// A tapered tube along `pts` (position, radius). `look` is asked once per ring.
    /// `shape` scales the radius by angle and ring, for flutes, roots and dents.
    pub fn tube(
        &mut self,
        pts: &[Vec4],
        sides: usize,
        uv_scale: Vec2,
        mut look: impl FnMut(usize) -> Look,
        mut shape: impl FnMut(f32, usize, Vec3) -> f32,
    ) {
        if pts.len() < 2 {
            return;
        }
        let at = |i: usize| pts[i].truncate();
        let mut t = (at(1) - at(0)).normalize_or(Vec3::Y);
        let mut side = t.any_orthonormal_vector();
        let base = self.verts.len() as u32;
        let mut run = 0.0;
        for i in 0..pts.len() {
            let next = (at((i + 1).min(pts.len() - 1)) - at(i.saturating_sub(1))).normalize_or(t);
            // carry the frame along without twist
            side = (Quat::from_rotation_arc(t, next) * side).normalize();
            t = next;
            let other = t.cross(side);
            if i > 0 {
                run += at(i).distance(at(i - 1));
            }
            let l = look(i);
            for s in 0..=sides {
                let a = s as f32 / sides as f32 * TAU;
                let d = side * a.cos() + other * a.sin();
                let r = pts[i].w * shape(a, i, at(i) + d * pts[i].w);
                self.push(at(i) + d * r, d, vec2(s as f32 / sides as f32 * uv_scale.x, run * uv_scale.y), &l);
            }
        }
        let w = sides as u32 + 1;
        for i in 0..pts.len() as u32 - 1 {
            for s in 0..sides as u32 {
                let a = base + i * w + s;
                self.quad(a, a + 1, a + w + 1, a + w);
            }
        }
    }

    /// Close the end of the last tube ring with a fan.
    pub fn cap(&mut self, ring_start: u32, sides: u32, n: Vec3, flip: bool, l: &Look) {
        let mut c = Vec3::ZERO;
        for i in 0..sides {
            c += Vec3::from(self.verts[(ring_start + i) as usize].pos);
        }
        c /= sides as f32;
        let m = self.push(c, n, vec2(0.5, 0.5), l);
        let mut ring = vec![];
        for i in 0..=sides {
            let p = Vec3::from(self.verts[(ring_start + i) as usize].pos);
            let q = p - c;
            ring.push(self.push(p, n, vec2(0.5 + q.x * 2.0, 0.5 + q.z * 2.0), l));
        }
        for i in 0..sides as usize {
            if flip { self.tri(m, ring[i + 1], ring[i]) } else { self.tri(m, ring[i], ring[i + 1]) }
        }
    }

    /// A strip along a curve: `pts` give centre and half width, `across` the sideways direction.
    /// `fold` lifts the edges to make a V section (three vertices per row when not zero).
    pub fn ribbon(&mut self, pts: &[(Vec4, Vec3)], fold: f32, mut look: impl FnMut(f32) -> Look) {
        let base = self.verts.len() as u32;
        let n = pts.len();
        let cols = if fold != 0.0 { 3 } else { 2 };
        for i in 0..n {
            let p = pts[i].0.truncate();
            let t = (pts[(i + 1).min(n - 1)].0.truncate() - pts[i.saturating_sub(1)].0.truncate()).normalize_or(Vec3::Y);
            let s = pts[i].1.normalize_or(Vec3::X);
            let up = s.cross(t).normalize_or(Vec3::Y);
            let w = pts[i].0.w;
            let v = i as f32 / (n - 1) as f32;
            let l = look(v);
            for c in 0..cols {
                let x = c as f32 / (cols - 1) as f32 * 2.0 - 1.0;
                let q = p + s * (x * w) + up * (x.abs() * w * fold);
                let nn = (up - s * (x * fold)).normalize_or(up);
                self.push(q, nn, vec2(x * 0.5 + 0.5, v), &l);
            }
        }
        let c = cols as u32;
        for i in 0..n as u32 - 1 {
            for k in 0..c - 1 {
                let a = base + i * c + k;
                self.quad(a, a + 1, a + c + 1, a + c);
            }
        }
    }

    /// A subdivided sphere pushed about by `f`, which maps a unit direction to a point.
    pub fn blob(&mut self, detail: u32, l: &Look, f: impl Fn(Vec3) -> Vec3) {
        let mut b = Mesh::default();
        // cube sphere: even quads and simple indexing
        let n = detail.max(1);
        let faces = [
            Mat3::from_cols(Vec3::X, Vec3::Y, Vec3::Z),
            Mat3::from_cols(-Vec3::X, Vec3::Y, -Vec3::Z),
            Mat3::from_cols(-Vec3::Z, Vec3::Y, Vec3::X),
            Mat3::from_cols(Vec3::Z, Vec3::Y, -Vec3::X),
            Mat3::from_cols(Vec3::X, -Vec3::Z, Vec3::Y),
            Mat3::from_cols(Vec3::X, Vec3::Z, -Vec3::Y),
        ];
        for (k, m) in faces.into_iter().enumerate() {
            let base = b.verts.len() as u32;
            for j in 0..=n {
                for i in 0..=n {
                    let q = vec2(i as f32, j as f32) / n as f32 * 2.0 - 1.0;
                    // spread the grid evenly over the sphere
                    let t = (q * std::f32::consts::FRAC_PI_4).to_array().map(f32::tan);
                    let d = (m * vec3(t[0], t[1], 1.0)).normalize();
                    // the texture starts over at the far edge of the second face rather than in the middle of it
                    let round = if k == 1 { (-d.x).atan2(-d.z) / TAU + 1.0 } else { d.x.atan2(d.z) / TAU + 0.5 };
                    b.push(f(d), d, vec2(round, d.y * 0.5 + 0.5), l);
                }
            }
            for j in 0..n {
                for i in 0..n {
                    let a = base + j * (n + 1) + i;
                    b.quad(a, a + 1, a + n + 2, a + n + 1);
                }
            }
        }
        b.smooth_normals();
        // stitch normals across face borders by averaging coincident vertices
        let mut map = std::collections::HashMap::<[i32; 3], Vec3>::new();
        let key = |p: [f32; 3]| p.map(|x| (x * 4096.0).round() as i32);
        for v in &b.verts {
            *map.entry(key(v.pos)).or_default() += vec3(v.nrm[0] as f32, v.nrm[1] as f32, v.nrm[2] as f32);
        }
        for v in &mut b.verts {
            let n = map[&key(v.pos)].normalize_or(Vec3::Y) * 127.0;
            v.nrm = [n.x as i8, n.y as i8, n.z as i8, v.nrm[3]];
        }
        self.append(&b, Vec3::ZERO, Quat::IDENTITY);
    }

    pub fn boxy(&mut self, half: Vec3, l: &Look) {
        for (n, u, v) in [
            (Vec3::X, Vec3::Y, Vec3::Z),
            (-Vec3::X, Vec3::Z, Vec3::Y),
            (Vec3::Y, Vec3::Z, Vec3::X),
            (-Vec3::Y, Vec3::X, Vec3::Z),
            (Vec3::Z, Vec3::X, Vec3::Y),
            (-Vec3::Z, Vec3::Y, Vec3::X),
        ] {
            let q = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .map(|(a, b)| self.push((n + u * a + v * b) * half, n, vec2(a * 0.5 + 0.5, b * 0.5 + 0.5), l));
            self.quad(q[0], q[1], q[2], q[3]);
        }
    }
}

/// Ways an instance moves by itself, mirrored in `mesh.wgsl`.
pub mod moves {
    /// Rides on the simulated water.
    pub const AFLOAT: u32 = 1;
    /// Flies in circles round its position. The rotation holds radius, speed and phase instead.
    pub const FLYING: u32 = 2;
    /// Tumbles down from its position on the wind.
    pub const DRIFTING: u32 = 3;
}

/// One placed copy of a mesh.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Inst {
    pub pos: Vec4,
    pub rot: Quat,
    /// Colour and a random seed.
    pub tint: Vec4,
}

impl Inst {
    pub fn new(pos: Vec3, scale: f32, rot: Quat, tint: Vec3, seed: f32) -> Self {
        Self { pos: pos.extend(scale), rot, tint: tint.extend(seed) }
    }

    /// Make it move by itself; see [`moves`]. For things afloat `body` is the number of the body, and
    /// position and rotation are relative to it.
    pub fn moving(mut self, how: u32, body: usize) -> Self {
        self.tint.w = self.tint.w.clamp(0.0, 0.98) + (how + 16 * body as u32) as f32;
        self
    }
}

/// Smooth curve through points (position, radius), `n` steps per span.
pub fn spline(pts: &[Vec4], n: usize) -> Vec<Vec4> {
    let get = |i: i32| pts[i.clamp(0, pts.len() as i32 - 1) as usize];
    let mut out = vec![];
    for i in 0..pts.len() as i32 - 1 {
        let (a, b, c, d) = (get(i - 1), get(i), get(i + 1), get(i + 2));
        for k in 0..n {
            let t = k as f32 / n as f32;
            let (t2, t3) = (t * t, t * t * t);
            out.push(0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2 + (3.0 * b - a - 3.0 * c + d) * t3));
        }
    }
    out.push(*pts.last().unwrap());
    out
}

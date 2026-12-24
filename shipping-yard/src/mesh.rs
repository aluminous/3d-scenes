//! Vertex formats and the geometry builders shared by all generators.
use crate::util::perp;
use bytemuck::{Pod, Zeroable};
use glam::{Vec3, vec3};

/// Hard-surface vertex: `nrm.w` carries a recess/ao term, `uv` is in metres.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct HVert {
    pub pos: [f32; 3],
    pub nrm: [i8; 4],
    pub uv: [f32; 2],
    pub mat: [u8; 4],
}

/// Foliage vertex.
/// wind = (bend, flutter, phase, bob); tint = (hue, ao, material id, dryness).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct FVert {
    pub pos: [f32; 3],
    pub nrm: [i8; 4],
    pub uv: [u16; 2],
    pub wind: [u8; 4],
    pub tint: [u8; 4],
}

pub fn u8n(x: f32) -> u8 {
    (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}
fn i8n(x: f32) -> i8 {
    (x.clamp(-1.0, 1.0) * 127.0).round() as i8
}
pub fn pack_n(n: Vec3, w: f32) -> [i8; 4] {
    [i8n(n.x), i8n(n.y), i8n(n.z), i8n(w)]
}

#[derive(Default, Clone)]
pub struct HMesh {
    pub v: Vec<HVert>,
    pub i: Vec<u32>,
}

#[derive(Default, Clone)]
pub struct FMesh {
    pub v: Vec<FVert>,
    pub i: Vec<u32>,
    /// The leaf blades among all this, in the order they were made.
    blades: Vec<Blade>,
}

/// First vertex and index of one blade, and those that follow it.
#[derive(Clone, Copy)]
struct Blade {
    v: [usize; 2],
    i: [usize; 2],
}

/// Bounding sphere of a set of points.
pub fn bounds(points: impl Iterator<Item = [f32; 3]> + Clone) -> (Vec3, f32) {
    let (mut lo, mut hi) = (Vec3::splat(1e9), Vec3::splat(-1e9));
    for p in points.clone() {
        lo = lo.min(p.into());
        hi = hi.max(p.into());
    }
    let c = (lo + hi) * 0.5;
    let r = points.map(|p| (Vec3::from(p) - c).length()).fold(0.0, f32::max);
    (c, r)
}

impl HMesh {
    pub fn push(&mut self, p: Vec3, n: Vec3, recess: f32, uv: [f32; 2], mat: [u8; 4]) -> u32 {
        self.v.push(HVert { pos: p.into(), nrm: pack_n(n, recess), uv, mat });
        self.v.len() as u32 - 1
    }
    /// Quad a,b,c,d counter-clockwise seen from the front; normal from winding.
    pub fn quad(&mut self, p: [Vec3; 4], uv: [[f32; 2]; 4], recess: [f32; 4], mat: [u8; 4]) {
        let n = (p[1] - p[0]).cross(p[3] - p[0]).normalize_or(Vec3::Y);
        let b = self.v.len() as u32;
        for k in 0..4 {
            self.push(p[k], n, recess[k], uv[k], mat);
        }
        self.i.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
    }
    /// Axis-oriented box given centre, half extents and an orthonormal basis.
    pub fn boxed(&mut self, c: Vec3, h: Vec3, basis: [Vec3; 3], mat: [u8; 4]) {
        self.boxed_faces(c, h, basis, mat, 0b111111);
    }
    /// `faces` bit order: +x -x +y -y +z -z.
    pub fn boxed_faces(&mut self, c: Vec3, h: Vec3, b: [Vec3; 3], mat: [u8; 4], faces: u32) {
        let (x, y, z) = (b[0] * h.x, b[1] * h.y, b[2] * h.z);
        // (normal axis, u axis, v axis, half-u, half-v)
        let fs = [
            (x, -z, y, h.z, h.y),
            (-x, z, y, h.z, h.y),
            (y, x, -z, h.x, h.z),
            (-y, x, z, h.x, h.z),
            (z, x, y, h.x, h.y),
            (-z, -x, y, h.x, h.y),
        ];
        for (k, (n, u, v, hu, hv)) in fs.into_iter().enumerate() {
            if faces & (1 << k) == 0 {
                continue;
            }
            let o = c + n;
            let (uo, vo) = (o.dot(u.normalize_or(Vec3::X)), o.dot(v.normalize_or(Vec3::Y)));
            self.quad(
                [o - u - v, o + u - v, o + u + v, o - u + v],
                [[uo - hu, vo - hv], [uo + hu, vo - hv], [uo + hu, vo + hv], [uo - hu, vo + hv]],
                [1.0; 4],
                mat,
            );
        }
    }
    pub fn aabb(&mut self, lo: Vec3, hi: Vec3, mat: [u8; 4]) {
        self.boxed((lo + hi) * 0.5, (hi - lo) * 0.5, [Vec3::X, Vec3::Y, Vec3::Z], mat);
    }
    /// Box beam between two points with a square-ish section.
    pub fn beam(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, mat: [u8; 4]) {
        let d = (b - a).normalize_or(Vec3::Y);
        let s = perp(d);
        let u = s.cross(d);
        self.boxed((a + b) * 0.5, vec3((b - a).length() * 0.5, h * 0.5, w * 0.5), [d, u, s], mat);
    }
    /// Smooth tube along a polyline.
    pub fn tube(&mut self, path: &[Vec3], radius: impl Fn(f32) -> f32, sides: usize, mat: [u8; 4], caps: bool) {
        let n = path.len();
        if n < 2 {
            return;
        }
        let mut d = (path[1] - path[0]).normalize_or(Vec3::Y);
        let mut s = perp(d);
        let base = self.v.len() as u32;
        let mut len = 0.0;
        for k in 0..n {
            let nd = if k + 1 < n { path[k + 1] - path[k] } else { path[k] - path[k - 1] };
            let nd = nd.normalize_or(d);
            let bis = (d + nd).normalize_or(nd);
            s = (s - bis * s.dot(bis)).normalize_or(perp(bis));
            let u = bis.cross(s);
            let r = radius(k as f32 / (n - 1) as f32);
            if k > 0 {
                len += (path[k] - path[k - 1]).length();
            }
            for j in 0..=sides {
                let a = j as f32 / sides as f32 * std::f32::consts::TAU;
                let nn = s * a.cos() + u * a.sin();
                self.push(path[k] + nn * r, nn, 1.0, [a * r, len], mat);
            }
            d = nd;
        }
        let w = sides as u32 + 1;
        for k in 0..n as u32 - 1 {
            for j in 0..sides as u32 {
                let a = base + k * w + j;
                self.i.extend([a, a + 1, a + w + 1, a, a + w + 1, a + w]);
            }
        }
        if caps {
            for (k, sgn) in [(0usize, -1.0f32), (n - 1, 1.0)] {
                let dir = if k == 0 { path[1] - path[0] } else { path[n - 1] - path[n - 2] };
                let nn = dir.normalize_or(Vec3::Y) * sgn;
                let c = self.push(path[k], nn, 1.0, [0.0, 0.0], mat);
                let ring = base + k as u32 * w;
                let first = self.v.len() as u32;
                for j in 0..=sides as u32 {
                    let p = Vec3::from(self.v[(ring + j) as usize].pos);
                    let uv = self.v[(ring + j) as usize].uv;
                    self.push(p, nn, 1.0, uv, mat);
                }
                for j in 0..sides as u32 {
                    if sgn > 0.0 {
                        self.i.extend([c, first + j, first + j + 1]);
                    } else {
                        self.i.extend([c, first + j + 1, first + j]);
                    }
                }
            }
        }
    }
    /// Surface of revolution around +Y; `prof` is (radius, height) from bottom to top.
    pub fn lathe(&mut self, prof: &[(f32, f32)], sides: usize, mat: [u8; 4]) {
        for w in prof.windows(2) {
            let ((r0, y0), (r1, y1)) = (w[0], w[1]);
            let nn = vec3(y1 - y0, r0 - r1, 0.0).normalize_or(Vec3::Y);
            let base = self.v.len() as u32;
            for j in 0..=sides {
                let a = j as f32 / sides as f32 * std::f32::consts::TAU;
                let (s, c) = a.sin_cos();
                let n = vec3(nn.x * c, nn.y, nn.x * s);
                self.push(vec3(r0 * c, y0, r0 * s), n, 1.0, [a * r0.max(r1), y0], mat);
                self.push(vec3(r1 * c, y1, r1 * s), n, 1.0, [a * r0.max(r1), y1], mat);
            }
            for j in 0..sides as u32 {
                let a = base + j * 2;
                self.i.extend([a, a + 1, a + 3, a, a + 3, a + 2]);
            }
        }
    }
    pub fn append(&mut self, o: &HMesh, f: impl Fn(Vec3) -> Vec3, nf: impl Fn(Vec3) -> Vec3) {
        let b = self.v.len() as u32;
        for v in &o.v {
            let n = vec3(v.nrm[0] as f32, v.nrm[1] as f32, v.nrm[2] as f32) / 127.0;
            let nn = nf(n);
            self.v.push(HVert {
                pos: f(v.pos.into()).into(),
                nrm: [i8n(nn.x), i8n(nn.y), i8n(nn.z), v.nrm[3]],
                ..*v
            });
        }
        self.i.extend(o.i.iter().map(|i| i + b));
    }
}

/// Per-vertex wind weights handed around while growing a plant.
#[derive(Clone, Copy, Debug)]
pub struct Wind {
    pub bend: f32,
    pub flutter: f32,
    pub phase: f32,
    pub bob: f32,
}

#[derive(Clone, Copy)]
pub struct Tint {
    pub hue: f32,
    pub ao: f32,
    pub mat: u8,
    pub dry: f32,
}

/// Shape of a single leaf blade.
#[derive(Clone, Copy)]
pub struct Leaf {
    pub len: f32,
    pub width: f32,
    /// Angle (radians) each half lifts from flat, forming a V along the midrib.
    pub fold: f32,
    /// Bend toward gravity over the blade, in radians.
    pub droop: f32,
    /// Rotation about the midrib over the blade, in radians.
    pub twist: f32,
    pub rows: usize,
    pub shape: Shape,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Shape {
    /// Pointed oval, widest near the middle.
    Oval,
    /// Long lance shape, widest near the base.
    Lance,
    /// Strap: nearly parallel sides, blunt tip.
    Strap,
    /// Heart shaped, very wide near the base.
    Heart,
    /// Grass blade.
    Blade,
    /// One pleat of a fan palm leaf: a wedge that splits free and tapers.
    Fan,
}

impl Shape {
    pub fn w(self, t: f32) -> f32 {
        match self {
            Shape::Oval => {
                let s = (std::f32::consts::PI * t.powf(0.82)).sin().max(0.0);
                s.powf(0.8)
            }
            Shape::Lance => {
                let a = (t / 0.22).min(1.0);
                let b = ((1.0 - t) / 0.78).clamp(0.0, 1.0);
                (a * (2.0 - a)).powf(0.7) * b.powf(0.75)
            }
            Shape::Strap => {
                let a = (t / 0.3).min(1.0);
                let b = ((1.0 - t) / 0.18).clamp(0.0, 1.0);
                (0.45 + 0.55 * a) * (b * (2.0 - b)).sqrt()
            }
            Shape::Heart => {
                let a = ((t + 0.02) / 0.25).min(1.0);
                let b = ((1.0 - t) / 0.75).clamp(0.0, 1.0);
                (a * (2.0 - a)).sqrt() * b.powf(0.62)
            }
            Shape::Blade => (1.0 - t).powf(0.65),
            Shape::Fan => {
                let s = 0.60;
                if t < s { 0.04 + 0.96 * (t / s) } else { ((1.0 - t) / (1.0 - s)).powf(0.72) }
            }
        }
    }
}

/// Metres of stem that fit into a packed texture coordinate.
pub const STEM_UV: f32 = 16.0;

impl FMesh {
    pub fn push(&mut self, p: Vec3, n: Vec3, uv: [f32; 2], w: Wind, t: Tint) -> u32 {
        self.v.push(FVert {
            pos: p.into(),
            nrm: pack_n(n, 0.0),
            uv: [
                (uv[0].clamp(0.0, 1.0) * 65535.0) as u16,
                (uv[1].clamp(0.0, 1.0) * 65535.0) as u16,
            ],
            wind: [u8n(w.bend), u8n(w.flutter), (w.phase.rem_euclid(1.0) * 255.0) as u8, u8n(w.bob)],
            tint: [u8n(t.hue), u8n(t.ao), t.mat, u8n(t.dry)],
        });
        self.v.len() as u32 - 1
    }

    /// Grow one leaf blade. `dir` points along the blade, `up` is the desired
    /// upper face. `soft` blends blade normals toward `soft_n` for dense crowns.
    #[allow(clippy::too_many_arguments)]
    pub fn leaf(
        &mut self,
        base: Vec3,
        dir: Vec3,
        up: Vec3,
        l: &Leaf,
        w0: Wind,
        w1: Wind,
        tint: Tint,
        soft: Option<(Vec3, f32)>,
    ) {
        let start = (self.v.len(), self.i.len());
        let mut d = dir.normalize_or(Vec3::X);
        let mut side = d.cross(up).normalize_or(perp(d));
        let rows = l.rows.max(1);
        let ds = l.len / rows as f32;
        let mut c = base;
        let (sf, cf) = l.fold.sin_cos();
        let mut prev: Option<[u32; 3]> = None;
        let mut prev_tip = false;
        for k in 0..=rows {
            let t = k as f32 / rows as f32;
            let nrm = side.cross(d).normalize_or(Vec3::Y);
            let hw = l.width * 0.5 * l.shape.w(t);
            let wind = Wind {
                bend: w0.bend + (w1.bend - w0.bend) * t,
                flutter: w0.flutter + (w1.flutter - w0.flutter) * t,
                phase: w0.phase,
                bob: w0.bob + (w1.bob - w0.bob) * t,
            };
            let sn = |n: Vec3| match soft {
                Some((s, k)) => (n * (1.0 - k) + s * k).normalize_or(n),
                None => n,
            };
            let row = if hw < l.width * 0.02 {
                let i = self.push(c, sn(nrm), [0.5, t], wind, tint);
                [i, i, i]
            } else {
                let off = side * (hw * cf);
                let lift = nrm * (hw * sf);
                let nl = (nrm * cf + side * sf).normalize_or(nrm);
                let nr = (nrm * cf - side * sf).normalize_or(nrm);
                let a = self.push(c - off + lift, sn(nl), [0.0, t], wind, tint);
                let m = self.push(c, sn(nrm), [0.5, t], wind, tint);
                let b = self.push(c + off + lift, sn(nr), [1.0, t], wind, tint);
                [a, m, b]
            };
            let tip = row[0] == row[2];
            if let Some(p) = prev {
                match (prev_tip, tip) {
                    (true, true) => {}
                    (true, false) => {
                        self.i.extend([p[1], row[1], row[0], p[1], row[2], row[1]]);
                    }
                    (false, true) => {
                        self.i.extend([p[0], p[1], row[1], p[1], p[2], row[1]]);
                    }
                    (false, false) => {
                        self.i.extend([
                            p[0], p[1], row[1], p[0], row[1], row[0], p[1], p[2], row[2], p[1], row[2], row[1],
                        ]);
                    }
                }
            }
            prev = Some(row);
            prev_tip = tip;
            if k < rows {
                c += d * ds;
                // gravity droop, stronger toward the tip
                let g = l.droop / rows as f32 * (0.5 + t);
                let down = (Vec3::NEG_Y - d * d.dot(Vec3::NEG_Y)).normalize_or(Vec3::ZERO);
                d = (d * g.cos() + down * g.sin()).normalize_or(d);
                side = (side - d * side.dot(d)).normalize_or(perp(d));
                if l.twist != 0.0 {
                    let a = l.twist / rows as f32;
                    let n2 = side.cross(d);
                    side = side * a.cos() + n2 * a.sin();
                }
            }
        }
        self.blade(start);
    }

    /// Note that everything since `start` is one blade.
    fn blade(&mut self, start: (usize, usize)) {
        self.blades.push(Blade { v: [start.0, self.v.len()], i: [start.1, self.i.len()] });
    }

    /// Tapered stem or trunk along a polyline with per-point wind. Its texture
    /// runs over `uv_len` metres, which the shader unpacks again.
    pub fn stem(
        &mut self,
        path: &[Vec3],
        radius: impl Fn(f32) -> f32,
        sides: usize,
        wind: impl Fn(f32) -> Wind,
        tint: impl Fn(f32) -> Tint,
        uv_len: f32,
    ) {
        let n = path.len();
        if n < 2 {
            return;
        }
        let mut d = (path[1] - path[0]).normalize_or(Vec3::Y);
        let mut s = perp(d);
        let base = self.v.len() as u32;
        let total = path.windows(2).map(|w| (w[1] - w[0]).length()).sum::<f32>().max(1e-6);
        let mut run = 0.0;
        for k in 0..n {
            if k > 0 {
                run += (path[k] - path[k - 1]).length();
            }
            let nd = if k + 1 < n { path[k + 1] - path[k] } else { path[k] - path[k - 1] };
            let nd = nd.normalize_or(d);
            let bis = (d + nd).normalize_or(nd);
            s = (s - bis * s.dot(bis)).normalize_or(perp(bis));
            let u = bis.cross(s);
            let t = (run / total).min(1.0);
            let r = radius(t);
            for j in 0..=sides {
                let a = j as f32 / sides as f32;
                let (sa, ca) = (a * std::f32::consts::TAU).sin_cos();
                let nn = s * ca + u * sa;
                self.push(path[k] + nn * r, nn, [a, t * uv_len / STEM_UV], wind(t), tint(t));
            }
            d = nd;
        }
        let w = sides as u32 + 1;
        for k in 0..n as u32 - 1 {
            for j in 0..sides as u32 {
                let a = base + k * w + j;
                self.i.extend([a, a + 1, a + w + 1, a, a + w + 1, a + w]);
            }
        }
    }

    pub fn append(&mut self, o: &FMesh, m: &glam::Affine3A) {
        let b = self.v.len() as u32;
        for v in &o.v {
            let p = m.transform_point3(v.pos.into());
            let n = vec3(v.nrm[0] as f32, v.nrm[1] as f32, v.nrm[2] as f32) / 127.0;
            let n = m.transform_vector3(n).normalize_or(Vec3::Y);
            self.v.push(FVert { pos: p.into(), nrm: pack_n(n, 0.0), ..*v });
        }
        self.i.extend(o.i.iter().map(|i| i + b));
    }
    pub fn tris(&self) -> usize {
        self.i.len() / 3
    }
}

impl FMesh {
    /// Cheapest leaf: a rhombus folded along its midrib (2 triangles).
    #[allow(clippy::too_many_arguments)]
    pub fn leaf2(&mut self, base: Vec3, dir: Vec3, up: Vec3, len: f32, width: f32, fold: f32, w0: Wind, w1: Wind, t: Tint, soft: Option<(Vec3, f32)>) {
        let d = dir.normalize_or(Vec3::X);
        let side = d.cross(up).normalize_or(perp(d));
        let nrm = side.cross(d);
        let (sf, cf) = fold.sin_cos();
        let mid = base + d * (len * 0.42);
        let off = side * (width * 0.5 * cf);
        let lift = nrm * (width * 0.5 * sf);
        let sn = |n: Vec3| match soft {
            Some((s, k)) => (n * (1.0 - k) + s * k).normalize_or(n),
            None => n,
        };
        let wm = Wind { flutter: (w0.flutter + w1.flutter) * 0.5, ..w1 };
        let start = (self.v.len(), self.i.len());
        let b = self.push(base, sn(nrm), [0.5, 0.0], w0, t);
        self.push(mid - off + lift, sn(nrm * cf + side * sf), [0.0, 0.42], wm, t);
        self.push(mid + off + lift, sn(nrm * cf - side * sf), [1.0, 0.42], wm, t);
        self.push(base + d * len - nrm * (len * 0.12), sn(nrm), [0.5, 1.0], w1, t);
        self.i.extend([b + 1, b, b + 3, b, b + 2, b + 3]);
        self.blade(start);
    }
}

/// Cheaper copies of a finished plant, for looking at it from farther away.
impl FMesh {
    /// Every blade without its midrib: the same outline and the same shading from
    /// edge to edge with half the triangles.
    pub fn flat(&self) -> FMesh {
        self.remake(|g, _, v| {
            let mut last: Option<[u32; 2]> = None;
            for r in rows(v) {
                let l = g.copy(&v[r[0]]);
                let row = [l, if r[1] == r[0] { l } else { g.copy(&v[r[1]]) }];
                if let Some(p) = last {
                    if p[0] != p[1] {
                        g.i.extend([p[0], p[1], row[1]]);
                    }
                    if row[0] != row[1] {
                        g.i.extend([p[0], row[1], row[0]]);
                    }
                }
                last = Some(row);
            }
        })
    }

    /// Every blade as one triangle, every other blade gone, and the rest grown until
    /// the plant shows as much leaf as before.
    pub fn far(&self) -> FMesh {
        self.remake(|g, n, v| {
            // leaflets come in left and right pairs: thin out both sides alike
            if n % 4 == 1 || n % 4 == 2 {
                return;
            }
            let (mut first, mut last, mut wide) = (None, [0, 0], ([0, 0], -1.0));
            for r in rows(v) {
                first = first.or(Some(r));
                last = r;
                let w = across(v, r).1;
                if w > wide.1 {
                    wide = (r, w);
                }
            }
            let (Some(first), (wide, _)) = (first, wide) else { return };
            let long = 1.2;
            let (base, tip) = (across(v, first).0, across(v, last).0);
            let axis = tip - base;
            let foot = base - axis * ((long - 1.0) * 0.5);
            let side = (Vec3::from(v[wide[1]].pos) - Vec3::from(v[wide[0]].pos)).normalize_or_zero();
            // a triangle has half the area of its box, and each covers what two blades did
            let half = side * (2.0 * area(v) / (axis.length() * long).max(1e-5));
            let a = g.copy(&FVert { pos: (foot - half).into(), nrm: v[wide[0]].nrm, uv: [0, 0], ..v[first[0]] });
            let b = g.copy(&FVert { pos: (foot + half).into(), nrm: v[wide[1]].nrm, uv: [u16::MAX, 0], ..v[first[1]] });
            let c = g.copy(&FVert { pos: (foot + axis * long).into(), ..v[last[0]] });
            g.i.extend([a, b, c]);
        })
    }

    /// Edge of a square as large as the typical blade.
    pub fn grain(&self) -> Option<f32> {
        let mut a: Vec<f32> = self.blades.iter().map(|b| area(&self.v[b.v[0]..b.v[1]])).collect();
        a.sort_unstable_by(f32::total_cmp);
        a.get(a.len() / 2).map(|a| a.sqrt())
    }

    fn copy(&mut self, v: &FVert) -> u32 {
        self.v.push(*v);
        self.v.len() as u32 - 1
    }

    /// Copy the mesh, but let `f` build each blade anew from its number and vertices.
    fn remake(&self, mut f: impl FnMut(&mut FMesh, usize, &[FVert])) -> FMesh {
        let mut g = FMesh::default();
        let mut done = Blade { v: [0, 0], i: [0, 0] };
        let end = Blade { v: [self.v.len(); 2], i: [self.i.len(); 2] };
        for (n, b) in self.blades.iter().chain([&end]).enumerate() {
            // stems and other solid parts since the blade before
            let move_by = g.v.len() as i64 - done.v[1] as i64;
            g.v.extend_from_slice(&self.v[done.v[1]..b.v[0]]);
            g.i.extend(self.i[done.i[1]..b.i[0]].iter().map(|i| (*i as i64 + move_by) as u32));
            if n < self.blades.len() {
                let start = (g.v.len(), g.i.len());
                f(&mut g, n, &self.v[b.v[0]..b.v[1]]);
                g.blade(start);
            }
            done = *b;
        }
        g
    }
}

/// The left and right edge of each row of a blade, from base to tip. A row that
/// is a single point gives it twice; a midrib in between is passed over.
fn rows(v: &[FVert]) -> impl Iterator<Item = [usize; 2]> {
    let mut k = 0;
    std::iter::from_fn(move || {
        let a = k;
        if a >= v.len() {
            return None;
        }
        let b = if v[a].uv[0] != 0 { a } else if v[a + 1].uv[0] == u16::MAX { a + 1 } else { a + 2 };
        k = b + 1;
        Some([a, b])
    })
}

/// Middle and width of a row.
fn across(v: &[FVert], r: [usize; 2]) -> (Vec3, f32) {
    let (a, b) = (Vec3::from(v[r[0]].pos), Vec3::from(v[r[1]].pos));
    ((a + b) * 0.5, a.distance(b))
}

fn area(v: &[FVert]) -> f32 {
    let mut sum = 0.0;
    let mut last: Option<(Vec3, f32)> = None;
    for (m, w) in rows(v).map(|r| across(v, r)) {
        if let Some((m0, w0)) = last {
            sum += (w0 + w) * 0.5 * m0.distance(m);
        }
        last = Some((m, w));
    }
    sum
}

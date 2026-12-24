//! Tools for modelling living and frozen things in code.
//!
//! Rounded shapes are written as distance fields: functions that say how far a point is from the surface, negative
//! inside. Fields melt into each other smoothly, which is what makes a fin grow out of a body instead of being
//! stuck on. `Shape::field` then wraps a field in a mesh. Stalks and branches are drawn as tubes, plates as sheets.

use std::f64::consts::TAU;

use crate::math::{V3, clamp01, mix, v3};
use crate::terrain::paint;
use crate::work::pause;

// ---------------------------------------------------------------- fields

/// The nearer of two surfaces, with the joint filled in over a width of k.
pub fn melt(a: f64, b: f64, k: f64) -> f64 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}
/// What is left of a where b has been taken away, with a rounded edge.
pub fn carve(a: f64, b: f64, k: f64) -> f64 {
    -melt(-a, b, k)
}
/// An ellipsoid round the origin with radii r.
pub fn egg(p: V3, r: V3) -> f64 {
    let (a, b) = ((p / r).length(), (p / (r * r)).length());
    if b < 1e-9 { -r.min_element() } else { a * (a - 1.0) / b }
}
/// A rounded bar from a to b, whose radius goes from ra to rb.
pub fn limb(p: V3, a: V3, b: V3, ra: f64, rb: f64) -> f64 {
    let t = clamp01((p - a).dot(b - a) / (b - a).length_squared());
    p.distance(a.lerp(b, t)) - mix(ra, rb, t)
}

/// Smooth curves through points [t, value, value, ...] with rising t: one curve for each of the values.
pub struct Curves {
    from: f64,
    to: f64,
    tables: Vec<Vec<f64>>,
}

impl Curves {
    const N: usize = 256;

    pub fn new<const K: usize>(points: &[[f64; K]]) -> Self {
        let last = points.len() - 1;
        let (from, to) = (points[0][0], points[last][0]);
        let table = |k: usize| {
            let rise = |i: usize| (points[i + 1][k] - points[i][k]) / (points[i + 1][0] - points[i][0]);
            // Tangents that never overshoot
            let tangent = |i: usize| match i {
                0 => rise(0),
                i if i == last => rise(last - 1),
                i => {
                    let (a, b) = (rise(i - 1), rise(i));
                    if a * b <= 0.0 { 0.0 } else { 2.0 * a * b / (a + b) }
                }
            };
            let mut i = 0;
            let value = |j: usize| {
                let t = mix(from, to, j as f64 / Self::N as f64);
                while i + 2 <= last && t > points[i + 1][0] {
                    i += 1;
                }
                let h = points[i + 1][0] - points[i][0];
                let u = (t - points[i][0]) / h;
                let (u2, u3) = (u * u, u * u * u);
                (2.0 * u3 - 3.0 * u2 + 1.0) * points[i][k] + (u3 - 2.0 * u2 + u) * h * tangent(i) + (3.0 * u2 - 2.0 * u3) * points[i + 1][k] + (u3 - u2) * h * tangent(i + 1)
            };
            (0..=Self::N).map(value).collect()
        };
        Curves { from, to, tables: (1..K).map(table).collect() }
    }
    /// The value number k at t.
    pub fn at(&self, t: f64, k: usize) -> f64 {
        let u = clamp01((t - self.from) / (self.to - self.from)) * Self::N as f64;
        let (i, table) = ((u as usize).min(Self::N - 1), &self.tables[k]);
        table[i] + (table[i + 1] - table[i]) * (u - i as f64)
    }
}

/// A body along x given by its cross-sections: [x, top, bottom, half width, height of the widest line].
/// square: 2 for ellipses, more for boxier sections.
pub fn torso(sections: &[[f64; 5]], square: f64) -> impl Fn(V3) -> f64 {
    let curves = Curves::new(sections);
    move |p| {
        let c = p.x.clamp(curves.from, curves.to);
        let middle = curves.at(c, 3);
        let (dy, w) = (p.y - middle, curves.at(c, 2).max(1e-4));
        let h = if dy > 0.0 { curves.at(c, 0) - middle } else { middle - curves.at(c, 1) }.max(1e-4);
        let (u, v) = (p.z.abs() / w, dy.abs() / h);
        let r = if square == 2.0 { u.hypot(v) } else { (u.powf(square) + v.powf(square)).powf(1.0 / square) };
        let l = p.z.hypot(dy);
        let d = if r < 1e-6 || l < 1e-6 { -w.min(h) } else { l - l / r };
        if p.x == c { d * 0.92 } else { (p.x - c).hypot(d.max(0.0)) }
    }
}

/// A fin: a thin blade that grows from `root` towards `tip`. Its outline is given along its length s (0 to 1) as
/// [s, front edge, back edge, half thickness, bend], measured along `front` (the direction it cuts the water) and
/// square to the blade.
pub fn blade(root: V3, tip: V3, front: V3, outline: &[[f64; 5]]) -> impl Fn(V3) -> f64 {
    let length = (tip - root).length();
    let along = (tip - root) / length;
    let front = (front - along * front.dot(along)).normalize_or_zero();
    let up = front.cross(along);
    let curves = Curves::new(outline);
    move |p| {
        let p = p - root;
        let past = p.dot(along) / length;
        let s = clamp01(past);
        let (e0, e1, t) = (curves.at(s, 0), curves.at(s, 1), curves.at(s, 2).max(1e-4));
        let (c, w) = (p.dot(front) - (e0 + e1) / 2.0, ((e0 - e1) / 2.0).max(1e-4));
        let q = p.dot(up) - curves.at(s, 3);
        let (r, l) = ((c / w).hypot(q / t), c.hypot(q));
        let d = if l < 1e-6 { -t } else { l - l / r };
        if past == s { d * 0.9 } else { ((past - s) * length).hypot(d.max(0.0)) }
    }
}

// ---------------------------------------------------------------- meshes

/// How finely a model is made.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Fine {
    /// For low quality, or for what is small.
    Rough,
    Plain,
    Rich,
}
impl Fine {
    /// The one of three that is meant for it.
    pub fn of<T: Copy>(self, each: [T; 3]) -> T {
        each[self as usize]
    }
}

/// The colour of a corner, and how open it is to the sky if the model has an opinion about that.
pub struct Dye([f64; 3], Option<f64>);
impl From<[f64; 3]> for Dye {
    fn from(c: [f64; 3]) -> Self {
        Dye(c, None)
    }
}
impl From<[f64; 4]> for Dye {
    fn from([r, g, b, open]: [f64; 4]) -> Self {
        Dye([r, g, b], Some(open))
    }
}

/// Four numbers that say how a corner moves with its joints or its spine, see things.wgsl.
pub type Rig = [f64; 4];

/// A mesh, ready for the graphics chip.
#[derive(Default)]
pub struct Model {
    pub position: Vec<[f32; 3]>,
    pub normal: Vec<[f32; 3]>,
    /// Square root of the colour, and openness.
    pub paint: Vec<[u8; 4]>,
    pub rig: Vec<[f32; 4]>,
    /// Triangles of closed shapes, whose insides nobody sees, and of thin ones, which have two sides.
    pub index: Vec<u32>,
    pub thin: Vec<u32>,
}

/// A mesh that is being built.
#[derive(Default)]
pub struct Shape {
    points: Vec<V3>,
    normals: Vec<V3>,
    colours: Vec<[f64; 4]>,
    rigs: Vec<Rig>,
    index: Vec<u32>,
    thin: Vec<u32>,
}

impl Shape {
    /// Adds a corner and returns its number.
    pub fn add(&mut self, p: V3, n: V3, dye: impl Into<Dye>, rig: Rig) -> u32 {
        let Dye([r, g, b], open) = dye.into();
        self.points.push(p);
        self.normals.push(n);
        self.colours.push([r, g, b, open.unwrap_or(1.0)]);
        self.rigs.push(rig);
        self.points.len() as u32 - 1
    }
    /// Adds something thin between corners that are there already.
    pub fn faces(&mut self, corners: &[u32]) {
        self.thin.extend(corners);
    }
    fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.index.extend([a, b, c, a, c, d]);
    }

    /// Wraps a field in a mesh with one corner in every cell that the surface passes through ("surface nets").
    /// within: two corners of the box that holds it. room: how far around it looks for things that shade it.
    /// paint: from a point, its normal and its openness. rig: from a point.
    pub async fn field<C: Into<Dye>>(&mut self, f: impl Fn(V3) -> f64, within: [V3; 2], cell: f64, room: f64, paint: impl Fn(V3, V3, f64) -> C, rig: impl Fn(V3) -> Rig) {
        let [lo, hi] = within;
        let [nx, ny, nz] = ((hi - lo) / cell).to_array().map(|n| n.ceil() as usize + 1);
        let at = |x: usize, y: usize, z: usize| (z * ny + y) * nx + x;
        let point = |x: usize, y: usize, z: usize| lo + v3(x as f64, y as f64, z as f64) * cell;
        // Whole blocks far from the surface need only one look
        const B: usize = 6;
        let far = 0.87 * B as f64 * cell * 1.35;
        let mut field = vec![0f32; nx * ny * nz];
        for z0 in (0..nz).step_by(B) {
            for y0 in (0..ny).step_by(B) {
                for x0 in (0..nx).step_by(B) {
                    let d = f(point(x0, y0, z0) + B as f64 / 2.0 * cell);
                    for z in z0..(z0 + B).min(nz) {
                        for y in y0..(y0 + B).min(ny) {
                            for x in x0..(x0 + B).min(nx) {
                                field[at(x, y, z)] = if d.abs() > far { d } else { f(point(x, y, z)) } as f32;
                            }
                        }
                    }
                }
            }
            pause().await;
        }

        // A corner for every cell that has points on both sides of the surface
        const NONE: u32 = u32::MAX;
        const EDGES: [[usize; 2]; 12] = [[0, 1], [2, 3], [4, 5], [6, 7], [0, 2], [1, 3], [4, 6], [5, 7], [0, 4], [1, 5], [2, 6], [3, 7]];
        let corner = |k: usize| v3((k & 1) as f64, (k >> 1 & 1) as f64, (k >> 2) as f64);
        let e = cell * 0.35;
        let slope = |p: V3| v3(f(p + V3::X * e) - f(p - V3::X * e), f(p + V3::Y * e) - f(p - V3::Y * e), f(p + V3::Z * e) - f(p - V3::Z * e));
        let mut corners = vec![NONE; nx * ny * nz];
        for z in 0..nz - 1 {
            for y in 0..ny - 1 {
                for x in 0..nx - 1 {
                    let o = at(x, y, z);
                    let around: [f64; 8] = std::array::from_fn(|k| field[o + (k & 1) + (k >> 1 & 1) * nx + (k >> 2) * nx * ny] as f64);
                    let inside = around.iter().filter(|d| **d < 0.0).count();
                    if inside == 0 || inside == 8 {
                        continue;
                    }
                    let (mut sum, mut m) = (V3::ZERO, 0.0);
                    for [a, b] in EDGES {
                        let (fa, fb) = (around[a], around[b]);
                        if (fa < 0.0) != (fb < 0.0) {
                            sum += corner(a).lerp(corner(b), fa / (fa - fb));
                            m += 1.0;
                        }
                    }
                    let mut p = lo + (v3(x as f64, y as f64, z as f64) + sum / m) * cell;
                    // Settle right on the surface
                    let g = slope(p);
                    let steep = (g.length() / (2.0 * e)).max(0.3);
                    p += g.normalize_or_zero() * (-f(p) / steep).clamp(-0.5 * cell, 0.5 * cell);
                    let n = slope(p).normalize_or_zero();
                    let open = |r: f64| clamp01(f(p + n * r) / r + 0.05);
                    let open = 0.5 * open(room * 0.3) + 0.5 * open(room);
                    let Dye(c, own) = paint(p, n, open).into();
                    corners[o] = self.add(p, n, [c[0], c[1], c[2], own.unwrap_or(0.25 + 0.75 * open)], rig(p));
                }
            }
            pause().await;
        }
        for z in 0..nz - 1 {
            for y in 0..ny - 1 {
                for x in 0..nx - 1 {
                    let o = at(x, y, z);
                    let (sx, sy, sz) = (1, nx, nx * ny);
                    // A face across every edge of the grid that leads through the surface
                    for (there, along, a, b) in [(y > 0 && z > 0, sx, sy, sz), (x > 0 && z > 0, sy, sz, sx), (x > 0 && y > 0, sz, sx, sy)] {
                        if there && (field[o] < 0.0) != (field[o + along] < 0.0) {
                            let [p, q, r, s] = [o, o - a, o - a - b, o - b].map(|i| corners[i]);
                            if ![p, q, r, s].contains(&NONE) {
                                self.quad(p, q, r, s);
                            }
                        }
                    }
                }
            }
        }
    }

    /// A tube along points, whose radius may change on the way. radius, paint and rig get how far along it they are,
    /// from 0 to 1, and the latter two also the point. cap: whether its end is closed.
    pub fn tube<C: Into<Dye>>(&mut self, points: &[V3], radius: impl Fn(f64) -> f64, sides: u32, cap: bool, paint: impl Fn(f64, V3) -> C, rig: impl Fn(f64, V3) -> Rig) {
        let (n, base) = (points.len(), self.points.len() as u32);
        let length = points[n - 1].distance(points[0]);
        let mut side = None;
        for i in 0..n {
            let t = i as f64 / (n - 1) as f64;
            let d = (points[(i + 1).min(n - 1)] - points[i.saturating_sub(1)]).normalize_or_zero();
            let before = side.unwrap_or(if d.y.abs() > 0.9 { V3::X } else { V3::Y });
            let x = before.cross(d).normalize_or_zero();
            let y = d.cross(x);
            side = Some(y);
            let slope = (radius((t + 0.02).min(1.0)) - radius((t - 0.02).max(0.0))) / (0.04 * length).max(1e-6);
            for j in 0..sides {
                let (s, c) = (j as f64 / sides as f64 * TAU).sin_cos();
                let u = x * c + y * s;
                let p = points[i] + u * radius(t);
                self.add(p, (u - d * slope).normalize_or_zero(), paint(t, p), rig(t, p));
            }
        }
        for i in 0..n as u32 - 1 {
            for j in 0..sides {
                let (a, b) = (base + i * sides + j, base + i * sides + (j + 1) % sides);
                self.quad(a, b, b + sides, a + sides);
            }
        }
        if cap {
            let d = (points[n - 1] - points[n - 2]).normalize_or_zero();
            let p = points[n - 1] + d * radius(1.0) * 0.7;
            let (last, tip) = (base + (n as u32 - 1) * sides, self.add(p, d, paint(1.0, p), rig(1.0, p)));
            for j in 0..sides {
                self.index.extend([last + j, last + (j + 1) % sides, tip]);
            }
        }
    }

    /// A skin (u, v) -> point round something closed. It is seen from where the direction of u, crossed with that of v, points.
    /// paint and rig get (u, v, point).
    pub fn sheet<C: Into<Dye>>(&mut self, f: impl Fn(f64, f64) -> V3, nu: u32, nv: u32, paint: impl Fn(f64, f64, V3) -> C, rig: impl Fn(f64, f64, V3) -> Rig) {
        const E: f64 = 1e-3;
        let base = self.points.len() as u32;
        for j in 0..=nv {
            for i in 0..=nu {
                let (u, v) = (i as f64 / nu as f64, j as f64 / nv as f64);
                let (a, b) = (u.clamp(0.02, 0.98), v.clamp(0.02, 0.98));
                let n = (f(a + E, b) - f(a - E, b)).cross(f(a, b + E) - f(a, b - E)).normalize_or_zero();
                let p = f(u, v);
                self.add(p, n, paint(u, v, p), rig(u, v, p));
            }
        }
        let w = nu + 1;
        for j in 0..nv {
            for i in 0..nu {
                let a = base + j * w + i;
                self.quad(a, a + 1, a + w + 1, a + w);
            }
        }
    }

    /// The same for something thin, which is seen from both sides.
    pub fn leaf<C: Into<Dye>>(&mut self, f: impl Fn(f64, f64) -> V3, nu: u32, nv: u32, paint: impl Fn(f64, f64, V3) -> C, rig: impl Fn(f64, f64, V3) -> Rig) {
        let first = self.index.len();
        self.sheet(f, nu, nv, paint, rig);
        self.thin.extend(self.index.drain(first..));
    }

    /// Packs everything up for the graphics chip, with every triangle wound the way its normals point.
    pub fn pack(mut self) -> Model {
        for t in self.index.chunks_exact_mut(3).chain(self.thin.chunks_exact_mut(3)) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| i as usize);
            let (p, n) = (&self.points, &self.normals);
            if (p[b] - p[a]).cross(p[c] - p[a]).dot(n[a] + n[b] + n[c]) < 0.0 {
                t.swap(1, 2);
            }
        }
        let single = |list: Vec<V3>| list.iter().map(|v| v.as_vec3().to_array()).collect();
        Model {
            position: single(self.points),
            normal: single(self.normals),
            paint: self.colours.iter().map(|&[r, g, b, open]| [paint(r), paint(g), paint(b), (255.0 * clamp01(open)) as u8]).collect(),
            rig: self.rigs.iter().map(|r| r.map(|v| v as f32)).collect(),
            index: self.index,
            thin: self.thin,
        }
    }
}

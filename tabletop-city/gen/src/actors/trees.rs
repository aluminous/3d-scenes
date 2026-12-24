//! Shapes of trees, and where each one stands.

use std::collections::HashMap;

use indexmap::IndexMap;

use crate::draw::*;
use crate::prelude::*;

/// Shape of a tree: kind as in `Tree`; detail 2 close by, 1 further away.
pub fn tree(detail: u32, kind: u8, seed: f64) -> Mesh<TreeVertex> {
    let (fine, mut rng) = (detail > 1, Rng::new(seed));
    let mut m = Mesh::default();
    match kind {
        CONIFER => {
            tiers(&mut m, fine);
            trunk(&mut m);
        }
        PALM => {
            fronds(&mut m, fine, &mut rng);
            leaning_trunk(&mut m);
        }
        _ => {
            crown(&mut m, detail, &mut rng);
            trunk(&mut m);
        }
    }
    m.shade();
    m
}

impl Mesh<TreeVertex> {
    fn n(&self) -> u32 {
        self.v.len() as u32
    }
    fn leaf(&mut self, p: P3, light: f64) {
        self.corner(p, [light, 0.0]);
    }
    fn bark(&mut self, p: P3, light: f64) {
        self.corner(p, [light, 1.0]);
    }
    fn corner(&mut self, p: P3, uv: P2) {
        self.v.push(TreeVertex { pos: p.map(|v| v as f32), nor: [0.0; 3], uv: uv.map(|v| v as f32) });
    }
    /// Normals that blend the triangles round each corner, large ones more than small ones.
    fn shade(&mut self) {
        let mut sums = vec![[0f32; 3]; self.v.len()];
        for t in self.idx.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| self.v[i as usize].pos.map(f64::from));
            let from_b = |p: P3| [p[0] - b[0], p[1] - b[1], p[2] - b[2]];
            let n = cross3(from_b(c), from_b(a));
            for &i in t {
                for (sum, n) in sums[i as usize].iter_mut().zip(n) {
                    *sum = (f64::from(*sum) + n) as f32;
                }
            }
        }
        for (v, sum) in self.v.iter_mut().zip(sums) {
            v.nor = unit_by_root(sum.map(f64::from)).map(|c| c as f32);
        }
    }
}
/// The same as `unit3`, but rounded in another way: here the last digits decide which corners are one.
fn unit_by_root(p: P3) -> P3 {
    let k = 1.0 / or1((p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt());
    p.map(|v| v * k)
}

/// The point of a ball at the height y, in the direction a.
pub fn on_ball(a: f64, y: f64) -> P3 {
    let r = (1.0 - y * y).max(0.0).sqrt();
    [cos(a) * r, y, sin(a) * r]
}
/// The round crown of a broadleaf: a ball with nine bulges.
pub struct Crown {
    bulges: [P3; 9],
}
impl Crown {
    pub fn new(rng: &mut Rng) -> Self {
        let mut bulge = || {
            let a = rng.next() * TAU;
            on_ball(a, rng.range(-0.3, 0.95))
        };
        Self { bulges: std::array::from_fn(|_| bulge()) }
    }
    /// How far it bulges at a point of the ball, from 0 to 1.
    pub fn bulge(&self, p: P3) -> f64 {
        let towards = |l: &P3| pow((p[0] * l[0] + p[1] * l[1] + p[2] * l[2]).max(0.0), 7.0);
        self.bulges.iter().map(towards).fold(0.0, f64::max)
    }
    /// Where a point of the ball lies on the tree. Leaves grow a little further in or out, by the factor k.
    pub fn at(p: P3, bulge: f64, k: f64) -> P3 {
        let r = 4.0 * (0.72 + 0.36 * bulge) * k;
        [p[0] * r, 5.6 + p[1] * r * 0.84, p[2] * r]
    }
}
fn crown(m: &mut Mesh<TreeVertex>, detail: u32, rng: &mut Rng) {
    let (crown, (points, idx)) = (Crown::new(rng), ball(detail));
    for p in points {
        let k = crown.bulge(p);
        m.leaf(Crown::at(p, k, 1.0), clamp(0.3 + 0.5 * k + 0.3 * p[1], 0.05, 1.0));
    }
    m.idx.extend(idx);
}
/// A ball of triangles: an icosahedron whose edges are cut into `detail + 1` pieces.
fn ball(detail: u32) -> (Vec<P3>, Vec<u32>) {
    const FACES: [[usize; 3]; 20] = [
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    let t = (1.0 + 5f64.sqrt()) / 2.0;
    let corners: [P3; 12] = [
        [-1.0, t, 0.0],
        [1.0, t, 0.0],
        [-1.0, -t, 0.0],
        [1.0, -t, 0.0],
        [0.0, -1.0, t],
        [0.0, 1.0, t],
        [0.0, -1.0, -t],
        [0.0, 1.0, -t],
        [t, 0.0, -1.0],
        [t, 0.0, 1.0],
        [-t, 0.0, -1.0],
        [-t, 0.0, 1.0],
    ];
    // triangles meet in points that agree in four decimals; -0 and 0 count as different there
    let key = |v: f64| (v < 0.0, (v.abs() * 1e4).round() as i64);
    let (mut points, mut idx, mut known) = (Vec::new(), Vec::new(), HashMap::new());
    for f in FACES {
        for p in cut(f.map(|i| corners[i]), detail as usize + 1) {
            let p = unit_by_root(p).map(|v| f64::from(v as f32));
            let i = *known.entry(p.map(key)).or_insert_with(|| {
                points.push(p);
                points.len() as u32 - 1
            });
            idx.push(i);
        }
    }
    (points, idx)
}
/// Cuts a triangle into n * n small ones and lists their corners.
fn cut([a, b, c]: [P3; 3], n: usize) -> Vec<P3> {
    let towards = |p: P3, q: P3, t: f64| -> P3 { std::array::from_fn(|k| p[k] + (q[k] - p[k]) * t) };
    let row = |i: usize| -> Vec<P3> {
        let t = i as f64 / n as f64;
        let (from, to, last) = (towards(a, c, t), towards(b, c, t), n - i);
        (0..=last).map(|j| if last == 0 { from } else { towards(from, to, j as f64 / last as f64) }).collect()
    };
    let rows: Vec<_> = (0..=n).map(row).collect();
    let mut out = Vec::with_capacity(3 * n * n);
    for (i, pair) in rows.windows(2).enumerate() {
        let (low, high) = (&pair[0], &pair[1]);
        for k in 0..n - i {
            out.extend([low[k + 1], high[k], low[k]]);
            if k + 1 < n - i {
                out.extend([low[k + 1], high[k + 1], high[k]]);
            }
        }
    }
    out
}

/// The crown of a conifer: cones on top of each other, with a jagged edge.
fn tiers(m: &mut Mesh<TreeVertex>, fine: bool) {
    let (n, tiers) = if fine { (10, 4) } else { (6, 2) };
    let count = f64::from(tiers);
    for l in (0..tiers).map(f64::from) {
        let foot = 1.6 + l * (8.0 / count);
        let (top, r) = (foot + 11.0 / count + 1.2, 3.1 * (1.0 - l / (count + 0.6)));
        let b = m.n();
        for i in 0..n {
            let (a, k) = (f64::from(i) / f64::from(n) * TAU + l, if i % 2 == 1 { 0.78 } else { 1.0 });
            m.leaf([cos(a) * r * k, foot, sin(a) * r * k], 0.3);
        }
        m.leaf([0.0, top, 0.0], 1.0);
        for i in 0..n {
            m.idx.extend([b + i, b + n, b + (i + 1) % n]);
        }
    }
}
/// The short straight trunk of broadleaves and conifers.
fn trunk(m: &mut Mesh<TreeVertex>) {
    let b = m.n();
    for i in 0..5 {
        let a = f64::from(i) / 5.0 * TAU;
        m.bark([cos(a) * 0.42, 0.0, sin(a) * 0.42], 0.5);
        m.bark([cos(a) * 0.3, 3.4, sin(a) * 0.3], 0.4);
    }
    for i in 0..5 {
        let (a, c) = (b + i * 2, b + (i + 1) % 5 * 2);
        m.idx.extend([a, a + 1, c, c, a + 1, c + 1]);
    }
}

/// Where the fronds of a palm grow from its trunk.
const PALM_TOP: P3 = [1.1, 9.6, 0.3];
/// A palm that is seen close by has so many fronds.
pub const FRONDS: usize = 11;

/// An arching frond of a palm.
pub struct Frond {
    /// the way it grows
    pub u: P2,
    len: f64,
    rise: f64,
}
impl Frond {
    /// Frond i of n.
    pub fn new(i: usize, n: usize, rng: &mut Rng) -> Self {
        let a = i as f64 / n as f64 * TAU + rng.range(-0.2, 0.2);
        let len = rng.range(4.2, 5.4);
        let rise = if i.is_multiple_of(3) { 1.9 } else { rng.range(0.7, 1.4) };
        Self { u: [cos(a), sin(a)], len, rise }
    }
    /// Its midrib, from the trunk at 0 to the tip at 1.
    pub fn rib(&self, t: f64) -> P3 {
        let (d, [x, y, z]) = (self.len * (t - 0.12 * t * t), PALM_TOP);
        [x + self.u[0] * d, y + self.rise * t * 1.6 - 3.6 * t * t, z + self.u[1] * d]
    }
}
/// Fronds folded along their midribs.
fn fronds(m: &mut Mesh<TreeVertex>, fine: bool, rng: &mut Rng) {
    let (n, parts) = if fine { (FRONDS, 4) } else { (7, 2) };
    for i in 0..n {
        let frond = Frond::new(i, n, rng);
        // a point at a share t of its length, on side s of the midrib or on it, and its light
        let at = |t: f64, s: f64| {
            let w = s * 0.95 * sin(PI * (0.16 + t * 0.86).min(1.0));
            let ([x, y, z], [ux, uz]) = (frond.rib(t), frond.u);
            ([x - uz * w, y - s.abs() * 0.55, z + ux * w], 0.45 + 0.55 * t)
        };
        let mut triangle = |q: [(P3, f64); 3], light: f64| {
            let i = m.n();
            q.into_iter().for_each(|(p, l)| m.leaf(p, l * light));
            m.idx.extend([i, i + 1, i + 2]);
        };
        for k in 0..parts {
            let (t, u) = (f64::from(k) / f64::from(parts), f64::from(k + 1) / f64::from(parts));
            for s in [-1.0, 1.0] {
                let [p, q, r, v] = [at(t, 0.0), at(u, 0.0), at(u, s), at(t, s)];
                let halves = if s > 0.0 { [[p, r, q], [p, v, r]] } else { [[p, q, r], [p, r, v]] };
                for [a, b, c] in halves {
                    triangle([a, b, c], 1.0);
                    if fine {
                        triangle([a, c, b], 0.6); // the underside
                    }
                }
            }
        }
    }
}
fn leaning_trunk(m: &mut Mesh<TreeVertex>) {
    let b = m.n();
    for ([x, y, z], r) in [([0.0; 3], 0.42), ([0.35, 4.0, 0.1], 0.27), (PALM_TOP, 0.2)] {
        for i in 0..5 {
            let a = f64::from(i) / 5.0 * TAU;
            m.bark([x + cos(a) * r, y, z + sin(a) * r], 0.6);
        }
    }
    for j in 0..2 {
        for i in 0..5 {
            let (a, c) = (b + j * 5 + i, b + j * 5 + (i + 1) % 5);
            m.idx.extend([a, a + 5, c, c, a + 5, c + 5]);
        }
    }
}

/// One tree as it stands.
pub fn stand(t: &Tree) -> Placed {
    let s = t.s * if t.kind > 0 { 1.15 } else { 1.0 };
    let size = [s * (0.9 + t.r * 0.25), s * (0.85 + ((t.r * 7.0) % 1.0) * 0.35), s];
    Placed { own: [t.r as f32, t.kind as f32], ..Placed::turned([t.x, t.y(), t.z], t.r * TAU, size) }
}
/// Trees of one kind that stand close together.
pub struct Grove {
    pub kind: u8,
    pub list: Vec<Placed>,
    /// highest foot
    pub y: f64,
}
/// The trees that are drawn, if only a share of them is wanted.
pub fn drawn(trees: &[Tree], share: f64) -> impl Iterator<Item = &Tree> {
    let standing = trees.iter().filter(|t| !t.gone).enumerate();
    standing.filter(move |(i, _)| share >= 1.0 || hash2i(*i as i32, 7) <= share).map(|(_, t)| t)
}
/// Sorts the trees into squares of 480 m; `share` is the part of them that is drawn.
pub fn groves(trees: &[Tree], share: f64) -> Vec<Grove> {
    step!("plantTrees", Vec::new());
    const SIDE: f64 = 480.0;
    let mut groves = IndexMap::new();
    for t in drawn(trees, share) {
        let square = [t.x, t.z].map(|v| (v / SIDE).floor() as i32);
        let g = groves.entry((square, t.kind)).or_insert_with(|| Grove { kind: t.kind, list: Vec::new(), y: 0.0 });
        g.list.push(stand(t));
        g.y = g.y.max(t.y.unwrap_or(0.0));
    }
    groves.into_values().collect()
}

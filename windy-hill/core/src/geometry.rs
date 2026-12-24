//! Shapes made of triangles: spheres to carve rocks from, trees, shrubs, and the sixteen models of the far country.

use crate::math::*;
use std::collections::HashMap;

/// Corners as plain numbers, a fixed count to each, and triangles between them.
pub struct Mesh {
    pub data: Vec<f32>,
    pub index: Vec<u32>,
}

/// A sphere of even triangles: 20 cut into four, `sub` times over. Three numbers to a corner.
pub fn sphere(sub: u32) -> Mesh {
    let t = (1. + 5f64.sqrt()) / 2.;
    #[rustfmt::skip]
    let mut v: Vec<V3> = [
        [-1., t, 0.], [1., t, 0.], [-1., -t, 0.], [1., -t, 0.], [0., -1., t], [0., 1., t],
        [0., -1., -t], [0., 1., -t], [t, 0., -1.], [t, 0., 1.], [-t, 0., -1.], [-t, 0., 1.],
    ].map(norm).to_vec();
    #[rustfmt::skip]
    let mut index: Vec<u32> = vec![
        0, 11, 5, 0, 5, 1, 0, 1, 7, 0, 7, 10, 0, 10, 11, 1, 5, 9, 5, 11, 4, 11, 10, 2, 10, 7, 6, 7, 1, 8,
        3, 9, 4, 3, 4, 2, 3, 2, 6, 3, 6, 8, 3, 8, 9, 4, 9, 5, 2, 4, 11, 6, 2, 10, 8, 6, 7, 9, 8, 1,
    ];
    for _ in 0..sub {
        let mut halves = HashMap::with_capacity(index.len() / 2);
        let mut finer = Vec::with_capacity(index.len() * 4);
        let mut half = |a: u32, b: u32| {
            *halves.entry((a.min(b), a.max(b))).or_insert_with(|| {
                v.push(norm(add(v[a as usize], v[b as usize])));
                v.len() as u32 - 1
            })
        };
        for f in index.chunks_exact(3) {
            let (a, b, c) = (f[0], f[1], f[2]);
            let (x, y, z) = (half(a, b), half(b, c), half(c, a));
            finer.extend([a, x, z, b, y, x, c, z, y, x, y, z]);
        }
        index = finer;
    }
    Mesh { data: v.iter().flatten().map(|&x| x as f32).collect(), index }
}

/// Puts a normal behind each position, weighted by the area of the triangles around it, then the `extra` numbers of each corner.
pub fn finish(p: &[V3], index: Vec<u32>, extra: &[f32]) -> Mesh {
    let mut normals = vec![[0f64; 3]; p.len()];
    for f in index.chunks_exact(3) {
        let [a, b, c] = [f[0], f[1], f[2]].map(|i| i as usize);
        let n = cross(sub(p[b], p[a]), sub(p[c], p[a]));
        for k in [a, b, c] {
            normals[k] = add(normals[k], n);
        }
    }
    let ne = extra.len() / p.len().max(1);
    let mut data = Vec::with_capacity(p.len() * (6 + ne));
    for (i, (p, n)) in p.iter().zip(&normals).enumerate() {
        data.extend(p.iter().chain(&norm(*n)).map(|&v| v as f32));
        data.extend(&extra[i * ne..(i + 1) * ne]);
    }
    Mesh { data, index }
}

/// Directions spread evenly over the sphere.
pub fn directions(n: usize) -> impl Iterator<Item = V3> {
    (0..n).map(move |i| {
        let y = 1. - 2. * (i as f64 + 0.5) / n as f64;
        let a = i as f64 * 2.39996;
        let r = (1. - y * y).sqrt();
        [a.cos() * r, y, a.sin() * r]
    })
}

/// A ball of leaves.
#[derive(Clone, Copy)]
pub struct Clump {
    pub at: V3,
    pub r: f64,
    /// Its height, as a share of its width.
    pub flat: f64,
    /// What its leaves turn away from, if not the middle of all clumps.
    pub from: Option<V3>,
}

impl Clump {
    fn new(at: V3, r: f64, flat: f64, from: V3) -> Self {
        Self { at, r, flat, from: Some(from) }
    }
}

/// Clusters of leaves: corners share a centre, and take their normal from the clump they sit in.
/// Ten numbers to a corner: centre, normal, which corner, size, seed.
pub fn sprays(clumps: &[Clump], seed: i64, per: f64, size: f64) -> Mesh {
    let mut rng = Rng::new(seed);
    let middle = clumps.iter().fold([0.; 3], |a, c| add(a, mul(c.at, 1. / clumps.len() as f64)));
    let (mut data, mut index) = (Vec::new(), Vec::new());
    for c in clumps {
        let from = c.from.unwrap_or(middle);
        for _ in 0..round(per * c.r * c.r) as usize {
            let y = 1. - 2. * rng.next();
            let a = rng.angle();
            let r = (1. - y * y).sqrt();
            let u = [a.cos() * r, y, a.sin() * r];
            let k = 0.62 + 0.40 * rng.next().sqrt();
            let p = add(c.at, [u[0] * c.r * k, u[1] * c.r * k * c.flat, u[2] * c.r * k]);
            let o = norm(sub(p, from));
            let n = norm([u[0] * 0.85 + o[0] * 0.28, u[1] * 1.05 + o[1] * 0.28 + 0.04, u[2] * 0.85 + o[2] * 0.28]);
            let s = size * (0.7 + 0.6 * rng.next());
            let seed = rng.next();
            let b = (data.len() / 10) as u32;
            for [x, z] in [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]] {
                data.extend([p[0], p[1], p[2], n[0], n[1], n[2], x, z, s, seed].map(|v| v as f32));
            }
            index.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
        }
    }
    Mesh { data, index }
}

/// Tubes along bent paths.
#[derive(Default)]
pub struct Limbs {
    points: Vec<V3>,
    /// Round the tube, and along it.
    uv: Vec<f32>,
    index: Vec<u32>,
}

/// Which way a bent line runs at its point `i`, and two directions square to it.
pub fn frame(points: &[V3], i: usize) -> (V3, V3, V3) {
    let along = norm(sub(points[(i + 1).min(points.len() - 1)], points[i.max(1) - 1]));
    let a = norm(cross(along, if along[0].abs() < 0.8 { [1., 0., 0.] } else { [0., 0., 1.] }));
    (along, a, cross(along, a))
}

impl Limbs {
    /// `sides`: how many corners go round.
    pub fn tube(&mut self, points: &[V3], radii: &[f64], sides: u32) {
        let first = self.points.len() as u32;
        let mut length = 0.;
        for (i, &p) in points.iter().enumerate() {
            if i > 0 {
                length += len(sub(p, points[i - 1]));
            }
            let (_, a, c) = frame(points, i);
            for k in 0..=sides {
                let w = f64::from(k) / f64::from(sides) * TAU;
                let r = radii[i] * (1. + 0.16 * (w * 3. + i as f64 * 0.9).sin());
                self.points.push(add(p, add(mul(a, w.cos() * r), mul(c, w.sin() * r))));
                self.uv.extend([k as f32 / sides as f32, length as f32]);
            }
        }
        for i in 0..points.len() as u32 - 1 {
            for k in 0..sides {
                let a = first + i * (sides + 1) + k;
                let (c, e) = (a + 1, a + sides + 1);
                self.index.extend([a, c, e, c, e + 1, e]);
            }
        }
    }

    /// Eight numbers to a corner: position, normal, round the tube, along it.
    fn mesh(self) -> Mesh {
        finish(&self.points, self.index, &self.uv)
    }

    /// Without the last two. None if nothing has been drawn.
    fn plain_mesh(self) -> Option<Mesh> {
        (!self.points.is_empty()).then(|| finish(&self.points, self.index, &[]))
    }
}

/// What makes one oak different from the next.
#[derive(Clone, Copy)]
pub struct OakShape {
    pub height: f64,
    pub width: f64,
    /// Where the trunk forks.
    pub fork: f64,
    pub clumps: usize,
    pub lean: f64,
    /// How far down the crown reaches.
    pub low: f64,
    pub leaves: f64,
    pub leaf_size: f64,
    /// Length of the long bough that a swing can hang from, 0 for none.
    pub arm: f64,
    pub puff: f64,
}

pub const OAK: OakShape = OakShape {
    height: 8.,
    width: 3.6,
    fork: 2.5,
    clumps: 19,
    lean: 0.5,
    low: -0.42,
    leaves: 64.,
    leaf_size: 0.31,
    arm: 0.,
    puff: 1.,
};

pub struct Oak {
    pub wood: Mesh,
    pub leaf: Mesh,
    /// Where the ropes of a swing go round the long bough.
    pub hang: Option<[V3; 2]>,
}

/// The trunk twists up out of the ground, boughs reach for every clump, and the crown is clumps with sky between them.
pub fn oak(seed: f64, o: &OakShape) -> Oak {
    let mut rng = Rng::new(seed as i64);
    let mut limbs = Limbs::default();
    // t of the way from a to b, and off to a side by chance
    let between = |rng: &mut Rng, a: V3, b: V3, t: f64, j: f64| -> V3 {
        std::array::from_fn(|i| mix(a[i], b[i], t) + rng.around(j))
    };
    const K: usize = 8;
    let (mut trunk, mut radii) = (Vec::new(), Vec::new());
    let (mut x, mut z) = (0., 0.);
    for i in 0..=K {
        let (i, t) = (i as f64, i as f64 / K as f64);
        trunk.push([x, -1. + (o.fork + 1.) * t, z]);
        radii.push(mix(0.52, 0.29, t.powf(0.6)) * (1. + 0.10 * (i * 2.1 + seed).sin()));
        x += (i * 1.25 + seed).sin() * 0.26 + o.lean * 0.13;
        z += (i * 1.05 + seed * 2.).cos() * 0.12;
    }
    limbs.tube(&trunk, &radii, 11);
    // roots
    for i in 0..6 {
        let a = f64::from(i) / 6. * TAU + rng.next();
        let r = 0.8 + rng.next() * 0.7;
        let at = |k: f64, y: f64| [a.cos() * r * k, y, a.sin() * r * k];
        limbs.tube(&[[0., 0.45, 0.], at(0.42, -0.02), at(0.8, -0.30), at(1.2, -0.85)], &[0.34, 0.22, 0.14, 0.06], 7);
    }
    // boughs
    let (f, w, h) = (trunk[K], o.width, o.height);
    let m = [f[0] + o.lean * 0.7, mix(o.fork, h, 0.50), f[2]];
    let mut boughs = Vec::new();
    for i in 0..6 {
        let a = f64::from(i) / 5. * TAU + rng.next() * 0.6;
        let up = i == 5;
        let e = if up {
            [m[0], h * 0.80, m[2]]
        } else {
            [m[0] + a.cos() * w * 0.55, mix(o.fork, h, 0.30 + rng.next() * 0.26), m[2] + a.sin() * w * 0.48]
        };
        let mut q = between(&mut rng, f, e, 0.5, 0.5);
        q[1] -= if up { 0. } else { 0.25 };
        let p = [f, between(&mut rng, f, q, 0.55, 0.22), q, between(&mut rng, q, e, 0.55, 0.22), e];
        limbs.tube(&p, &[0.27, 0.21, 0.16, 0.11, 0.07], 8);
        boughs.push(p);
    }
    let mut clumps = Vec::new();
    let mut hang = None;
    if o.arm > 0. {
        let b = trunk[K - 1];
        let at = |u: f64, y: f64, z: f64| [b[0] - o.arm * u, b[1] + y, b[2] + z];
        let q = [b, at(0.22, 0.42, 0.10), at(0.48, 0.60, -0.04), at(0.76, 0.70, 0.06), at(1., 1.05, -0.05)];
        limbs.tube(&q, &[0.27, 0.20, 0.155, 0.11, 0.05], 9);
        hang = Some([0.05, 0.62].map(|t| lerp3(q[2], q[3], t)));
        // the two draws that `between` would have made for each rope: the leaves after them must not change
        for _ in 0..6 {
            rng.next();
        }
        #[rustfmt::skip]
        let tufts = [
            [1.02, 1.35, 0.1, 0.72], [0.86, 1.55, -0.5, 0.85], [0.80, 1.45, 0.55, 0.78],
            [0.62, 1.9, 0.1, 0.95], [1.10, 1.0, -0.35, 0.55], [1.08, 0.9, 0.45, 0.50],
        ];
        for [u, y, z, r] in tufts {
            let c = at(u, y, z);
            clumps.push(Clump::new(c, r, 0.8, [c[0] + 0.4, c[1] - 1.2, c[2]]));
            let from = q[if u > 0.9 { 4 } else { 3 }];
            limbs.tube(&[from, between(&mut rng, from, c, 0.5, 0.25), c], &[0.05, 0.035, 0.015], 5);
        }
    }
    for d in directions(o.clumps) {
        if d[1] < o.low {
            continue;
        }
        let k = 0.72 + rng.next() * 0.22;
        let r = w * (0.255 + rng.next() * 0.115) * if d[1] > 0.6 { 0.95 } else { 1. } * o.puff;
        let c = [m[0] + d[0] * w * k, m[1] + d[1] * (h - m[1]) * 0.80 * k + 0.1, m[2] + d[2] * w * k * 0.9];
        clumps.push(Clump::new(c, r, 0.82, [m[0], m[1] - 0.8, m[2]]));
        // a twig from the nearest bough
        let (mut b, mut nearest) = (f, 1e9);
        for p in &boughs {
            for &p in &p[2..5] {
                let l = len(sub(p, c));
                if l < nearest {
                    (b, nearest) = (p, l);
                }
            }
        }
        let q = between(&mut rng, b, c, 0.5, 0.35);
        limbs.tube(&[b, q, [c[0], c[1] + r * 0.2, c[2]]], &[0.075, 0.05, 0.02], 5);
    }
    clumps.push(Clump::new([m[0], m[1] + 0.3, m[2]], w * 0.40 * o.puff, 0.8, [m[0], m[1] - 1.5, m[2]]));
    Oak { wood: limbs.mesh(), leaf: sprays(&clumps, seed as i64 + 3, o.leaves, o.leaf_size), hang }
}

/// A round shrub about two metres wide, one of three kinds.
pub fn shrub(rng: &mut Rng, kind: usize) -> Mesh {
    let n = 4 + kind * 2;
    let clump = |at: V3, r: f64| Clump { at, r, flat: 0.85, from: None };
    let mut clumps: Vec<Clump> = (0..n)
        .map(|i| {
            let a = i as f64 / n as f64 * TAU + rng.next();
            let r = 0.45 + rng.next() * 0.25;
            clump([a.cos() * r, 0.26 + rng.next() * 0.38, a.sin() * r], 0.36 + rng.next() * 0.2)
        })
        .collect();
    clumps.push(clump([0.05, 0.70, 0.], 0.46));
    clumps.push(clump([-0.3, 0.52, 0.2], 0.36));
    sprays(&clumps, kind as i64 + 60, 330., 0.165)
}

/// One of the sixteen pictures that stand for the trees of the far country.
pub struct Sprite {
    /// Width in heights of the tree, and the height that has to fit.
    pub width: f64,
    pub height: f64,
    pub wood: Option<Mesh>,
    pub leaf: Mesh,
}

fn far_tree(limbs: &mut Limbs, clumps: &mut Vec<Clump>, [x, z]: [f64; 2], h: f64, w: f64, seed: i64) {
    let mut q = Rng::new(seed);
    let n = 9 + q.below(4) as usize;
    let th = h * (0.20 + 0.08 * q.next());
    let mid = [x, h * 0.62, z];
    for i in 0..n {
        let y = (i as f64 + 0.5) / n as f64;
        let a = i as f64 * 2.39996 + q.next() * 1.2;
        let rr = w * 0.5 * (PI * (y * 0.86 + 0.10).powf(0.8)).sin() * (0.62 + 0.35 * q.next());
        let cy = th + (h - th) * (y * 0.84 + 0.05);
        let c = [x + a.cos() * rr * 0.72, cy, z + a.sin() * rr * 0.72];
        clumps.push(Clump::new(c, w * (0.155 + 0.075 * q.next()) * (1.1 - 0.25 * y), 0.80, mid));
        if i % 2 == 1 {
            let bend = [mix(x, c[0], 0.5), mix(th, cy, 0.55), mix(z, c[2], 0.5)];
            limbs.tube(&[[x, th * 0.7, z], bend, c], &[0.022 * h, 0.014 * h, 0.005 * h], 5);
        }
    }
    clumps.push(Clump::new([x, h * 0.60, z], w * 0.27, 0.95, mid));
    clumps.push(Clump::new([x + w * 0.06, h * 0.80, z], w * 0.19, 0.8, mid));
    limbs.tube(&[[x, -0.03, z], [x + 0.01, th * 0.5, z], [x, th * 1.2, z]], &[0.040 * h, 0.028 * h, 0.022 * h], 6);
}

fn far_shrub(clumps: &mut Vec<Clump>, [x, z]: [f64; 2], h: f64, w: f64, seed: i64) {
    let mut q = Rng::new(seed);
    let n = 5 + q.below(3);
    let mid = [x, h * 0.25, z];
    for i in 0..n {
        let u = (f64::from(i) + 0.5) / f64::from(n) * 2. - 1.;
        let c =
            [x + u * w * 0.38, h * (0.30 + 0.36 * (1. - u * u) * (0.6 + 0.6 * q.next())), z + q.around(1.) * w * 0.25];
        clumps.push(Clump::new(c, h * (0.26 + 0.14 * q.next()), 0.85, mid));
    }
}

/// In tree heights: four single trees, two shrubs, two runs of hedge, four copses, four treelines.
pub fn sprites() -> Vec<Sprite> {
    let mut out: Vec<Sprite> = Vec::new();
    let mut rng = Rng::new(404);
    let mut add = |width: f64, per: f64, size: f64, build: &mut dyn FnMut(&mut Limbs, &mut Vec<Clump>, &mut Rng)| {
        let (mut l, mut c) = (Limbs::default(), Vec::new());
        build(&mut l, &mut c, &mut rng);
        let leaf = sprays(&c, out.len() as i64 + 90, per, size);
        out.push(Sprite { width, height: 1.06, wood: l.plain_mesh(), leaf });
    };
    add(1.25, 620., 0.088, &mut |l, c, _| far_tree(l, c, [0., 0.], 1., 1.10, 1));
    add(0.95, 760., 0.080, &mut |l, c, _| far_tree(l, c, [0., 0.], 1., 0.76, 2));
    add(1.35, 700., 0.082, &mut |l, c, _| {
        far_tree(l, c, [-0.24, 0.], 0.92, 0.74, 3);
        far_tree(l, c, [0.27, 0.05], 1., 0.72, 4);
    });
    add(1.20, 560., 0.092, &mut |l, c, _| far_tree(l, c, [0.02, 0.], 1., 1.02, 9));
    add(1.55, 340., 0.125, &mut |_, c, _| far_shrub(c, [0., 0.], 1., 1.35, 5));
    add(1.9, 330., 0.125, &mut |_, c, _| {
        far_shrub(c, [-0.35, 0.], 0.85, 1.05, 6);
        far_shrub(c, [0.42, 0.1], 1., 0.95, 7);
    });
    add(3.2, 300., 0.13, &mut |_, c, r| {
        for i in 0..6 {
            let z = r.next() * 0.2;
            far_shrub(c, [-1.3 + f64::from(i) * 0.52, z], 0.62 + r.next() * 0.36, 0.85, 20 + i64::from(i));
        }
    });
    add(3.2, 320., 0.12, &mut |l, c, r| {
        for i in 0..5 {
            let z = r.next() * 0.2;
            far_shrub(c, [-1.25 + f64::from(i) * 0.62, z], 0.42 + r.next() * 0.32, 0.9, 30 + i64::from(i));
        }
        far_tree(l, c, [0.35, 0.1], 1., 0.72, 41);
    });
    for k in 0..4 {
        add(2.5, 460., 0.10, &mut |l, c, r| {
            let n = 5 + k % 2;
            for i in 0..n {
                let x = (f64::from(i) / f64::from(n - 1) - 0.5) * 1.75 + r.next() * 0.12;
                let z = r.around(1.) * 0.8;
                let h = 0.66 + r.next() * 0.34;
                far_tree(l, c, [x, z], h, 0.62 + r.next() * 0.2, i64::from(50 + k * 9 + i));
            }
            for i in 0..3 {
                far_shrub(c, [-0.8 + f64::from(i) * 0.8, 0.5], 0.30 + r.next() * 0.1, 0.6, i64::from(90 + k * 5 + i));
            }
        });
    }
    for k in 0..4 {
        add(4.4, 300., 0.115, &mut |l, c, r| {
            for i in 0..10 {
                let x = (f64::from(i) / 9. - 0.5) * 3.7 + r.next() * 0.2;
                let z = r.around(1.) * 0.9;
                let h = 0.58 + r.next() * 0.42;
                far_tree(l, c, [x, z], h, 0.58 + r.next() * 0.26, i64::from(130 + k * 17 + i));
            }
            for i in 0..6 {
                far_shrub(
                    c,
                    [-1.8 + f64::from(i) * 0.72, 0.55],
                    0.26 + r.next() * 0.12,
                    0.66,
                    i64::from(200 + k * 9 + i),
                );
            }
        });
    }
    out
}

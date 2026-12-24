//! Leaves.
//!
//! From far away a tree is a smooth crown. Close to the camera it also grows leaves: small folded cards over the same
//! crown, which come out as you approach and fold away as you leave.

use std::collections::HashMap;

use crate::actors::{drawn, on_ball, stand, Crown, Frond, FRONDS};
use crate::draw::*;
use crate::prelude::*;

/// Trees further away than this carry no leaves.
const REACH: f64 = 185.0;
/// Side of the squares into which the trees are sorted.
const SQUARE: f64 = 60.0;
/// So many trees of a kind carry leaves at most.
const MOST: usize = 420;
/// Turned by this angle from the one before, points spread evenly over a crown.
const GOLDEN_ANGLE: f64 = 2.39996;

struct Leaf {
    /// where it grows
    at: P3,
    /// the way the crown faces there, and the way the leaf points
    out: P3,
    along: P3,
    len: f64,
    wide: f64,
    /// how much light reaches it
    light: f64,
    /// a random number for its colour
    tone: f64,
}
impl Leaf {
    /// Two triangles that share the midrib, their outer corners bent up.
    fn add_to(&self, mesh: &mut Mesh<LeafVertex>) {
        let (n, t, l, w) = (self.out, self.along, self.len, self.wide);
        let s = unit3(cross3(n, t));
        let end = |k: f64| (t.map(|v| k * v * l / 2.0), n);
        let side = |k: f64| {
            let off = std::array::from_fn(|j| k * s[j] * w / 2.0 + n[j] * w * 0.22 - t[j] * l * 0.06);
            (off, unit3(std::array::from_fn(|j| n[j] - k * s[j] * 0.35)))
        };
        let i = mesh.v.len() as u32;
        mesh.v.extend([end(-1.0), side(1.0), end(1.0), side(-1.0)].map(|(off, nor)| LeafVertex {
            pos: self.at.map(|v| v as f32),
            off: off.map(|v| v as f32),
            nor: nor.map(|v| v as f32),
            uv: [self.light as f32, self.tone as f32],
        }));
        mesh.idx.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
}

/// The leaves of one tree of a kind. The seed is that of the tree's own shape.
pub fn leaves_of(kind: u8, seed: f64) -> Mesh<LeafVertex> {
    step!("leafGeometry", Mesh::default());
    let (mut shape, mut rng) = (Rng::new(seed), Rng::new(seed + 61.0));
    let leaves = match kind {
        BROADLEAF => foliage(&mut shape, &mut rng),
        CONIFER => needles(&mut rng),
        _ => feathers(&mut shape, &mut rng),
    };
    let mut mesh = Mesh::default();
    leaves.iter().for_each(|l| l.add_to(&mut mesh));
    mesh
}
/// Leaves all over a round crown.
fn foliage(shape: &mut Rng, rng: &mut Rng) -> Vec<Leaf> {
    const N: usize = 760;
    let crown = Crown::new(shape);
    let mut leaves = Vec::with_capacity(N);
    for i in 0..N {
        let y = 1.0 - (i as f64 + 0.5) / N as f64 * 1.74;
        let p = on_ball(i as f64 * GOLDEN_ANGLE + rng.range(-0.05, 0.05), y);
        let bulge = crown.bulge(p);
        let at = Crown::at(p, bulge, rng.range(0.95, 1.09));
        let out = unit3([p[0] + rng.range(-0.55, 0.55), p[1] + rng.range(-0.35, 0.65), p[2] + rng.range(-0.55, 0.55)]);
        let along = unit3(cross3(out, std::array::from_fn(|_| rng.range(-1.0, 1.0))));
        leaves.push(Leaf {
            at,
            out,
            along,
            len: rng.range(0.62, 0.92),
            wide: rng.range(0.36, 0.52),
            light: clamp(0.42 + 0.45 * bulge + 0.32 * p[1], 0.1, 1.0),
            tone: rng.next(),
        });
    }
    leaves
}
/// Twigs over the four cones of a conifer.
fn needles(rng: &mut Rng) -> Vec<Leaf> {
    let mut leaves = Vec::new();
    for tier in 0..4 {
        let (l, n) = (tier as f64, 130 - tier * 24);
        let (y0, y1) = (1.6 + l * 2.0, 1.6 + l * 2.0 + 3.95);
        for i in 0..n {
            let u = 1.0 - ((i as f64 + 0.5) / n as f64).sqrt();
            let a = i as f64 * GOLDEN_ANGLE + l;
            let r = 3.1 * (1.0 - l / 4.6) * (1.0 - u) * rng.range(0.86, 1.04);
            let (x, z) = (cos(a), sin(a));
            let droop = -0.62 + rng.range(-0.2, 0.2);
            leaves.push(Leaf {
                at: [x * r, y0 + (y1 - y0) * u + 0.05, z * r],
                out: unit3([x * 0.7, 0.9, z * 0.7]),
                along: unit3([x + rng.range(-0.3, 0.3), droop, z + rng.range(-0.3, 0.3)]),
                len: rng.range(0.9, 1.35),
                wide: rng.range(0.26, 0.4),
                light: clamp(0.3 + 0.5 * (1.0 - u) + 0.1 * l, 0.1, 1.0),
                tone: rng.next(),
            });
        }
    }
    leaves
}
/// Feathers along both sides of every frond of a palm.
fn feathers(shape: &mut Rng, rng: &mut Rng) -> Vec<Leaf> {
    const PAIRS: usize = 17;
    let mut leaves = Vec::with_capacity(FRONDS * PAIRS * 2);
    for i in 0..FRONDS {
        let frond = Frond::new(i, FRONDS, shape);
        let [x, z] = frond.u;
        for k in 0..PAIRS {
            let t = 0.1 + k as f64 / PAIRS as f64 * 0.9;
            let (c, p, q) = (frond.rib(t), frond.rib(t - 0.04), frond.rib((t + 0.04).min(1.0)));
            let g = unit3([q[0] - p[0], q[1] - p[1], q[2] - p[2]]);
            let len = 0.62 + 1.05 * sin(PI * (0.14 + t * 0.82).min(1.0));
            for s in [-1.0, 1.0] {
                let along = unit3([-z * s + g[0] * 0.75, -0.55 + g[1] * 0.6, x * s + g[2] * 0.75]);
                leaves.push(Leaf {
                    at: std::array::from_fn(|j| c[j] + along[j] * len * 0.48),
                    out: unit3([-z * s * 0.4, 1.0, x * s * 0.4]),
                    along,
                    len,
                    wide: 0.15,
                    light: 0.5 + 0.5 * t,
                    tone: rng.next(),
                });
            }
        }
    }
    leaves
}

/// For each kind of tree, if there are any: the leaves of one tree, and the trees that carry them.
#[derive(Default)]
pub struct Leaves {
    pub sets: [Option<Crowd<Placed, Mesh<LeafVertex>>>; 3],
    squares: HashMap<[i32; 2], Vec<Tree>>,
    /// the camera for which the lists were made
    seen: Option<Eye>,
    /// trees within reach: distance, number in the order in which they were found
    near: Vec<(f64, usize, Tree)>,
}
impl Leaves {
    /// `share` is the part of the trees that is drawn at all.
    pub fn new(trees: &[Tree], share: f64) -> Self {
        step!("growLeaves", Self::default());
        let mut squares: HashMap<_, Vec<Tree>> = HashMap::new();
        for t in drawn(trees, share) {
            squares.entry([square(t.x), square(t.z)]).or_default().push(*t);
        }
        let sets = [BROADLEAF, CONIFER, PALM].map(|kind| {
            let any = trees.iter().any(|t| t.kind == kind && !t.gone);
            any.then(|| Crowd::new(leaves_of(kind, 5.0 + kind as f64), MOST))
        });
        Self { sets, squares, ..Self::default() }
    }
    /// Lists the trees around the camera if the view has changed, the closest first.
    pub fn update(&mut self, eye: &Eye) {
        if self.seen.is_some_and(|was| eye.stays(&was)) {
            return;
        }
        self.seen = Some(*eye);
        self.sets.iter_mut().flatten().for_each(Crowd::restart);
        self.near.clear();
        let [x, y, z] = eye.p;
        if y > REACH + 260.0 {
            return;
        }
        for i in square(x - REACH)..=square(x + REACH) {
            for j in square(z - REACH)..=square(z + REACH) {
                for t in self.squares.get(&[i, j]).into_iter().flatten() {
                    let crown = [t.x, t.y() + 5.0, t.z];
                    let d = dist3(crown, eye.p);
                    if d <= REACH && !eye.misses(crown, 16.0) {
                        self.near.push((d, self.near.len(), *t));
                    }
                }
            }
        }
        self.near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for (.., t) in &self.near {
            if let Some(Some(set)) = self.sets.get_mut(t.kind as usize) {
                if !set.full() {
                    set.put(stand(t));
                }
            }
        }
    }
}
fn square(v: f64) -> i32 {
    (v / SQUARE).floor() as i32
}

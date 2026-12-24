//! Grows plants: trees by space colonisation, palms, shrubs, ferns, grasses and creepers.

use crate::leaves::layer;
use crate::mesh::*;
use crate::noise::*;
use glam::{Quat, Vec2, Vec3, Vec4, vec2, vec3, vec4};
use std::f32::consts::{PI, TAU};

/// A slowly varying phase, so touching parts of a plant move together.
fn phase_at(p: Vec3) -> f32 {
    0.5 + 0.24 * (p.x * 0.55 + p.y * 0.35).sin() + 0.24 * (p.z * 0.5 - p.y * 0.3 + 1.0).sin()
}

struct Node {
    p: Vec3,
    parent: i32,
    r: f32,
    kids: Vec<u32>,
}

impl Node {
    /// The thickest branch that goes on from here.
    fn leader(&self, all: &[Node]) -> Option<u32> {
        self.kids.iter().copied().max_by(|a, b| all[*a as usize].r.total_cmp(&all[*b as usize].r))
    }
}

/// What a tree should become: trunks to start from and the space its crown fills.
pub struct Grow<'a> {
    pub seed: u64,
    /// Guide curves from the ground up: position and radius.
    pub trunks: Vec<Vec<Vec4>>,
    /// Ellipsoids of foliage: centre and radii.
    pub pads: &'a [(Vec3, Vec3)],
    pub points: usize,
    pub step: f32,
    pub kill: f32,
    pub lift: f32,
    pub wiggle: f32,
    pub tip: f32,
}

pub struct Tree {
    nodes: Vec<Node>,
    pads: Vec<(Vec3, Vec3)>,
    height: f32,
}

impl Tree {
    pub fn grow(g: &Grow) -> Self {
        let mut r = Rng::new(g.seed);
        let mut nodes: Vec<Node> = vec![];
        let mut guided = vec![];
        for t in &g.trunks {
            let curve = spline(t, 8);
            let mut last = -1i32;
            // stems may spring from ones already there
            if let Some((i, d)) = nodes
                .iter()
                .enumerate()
                .map(|(i, n): (usize, &Node)| (i, n.p.distance(curve[0].truncate())))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                && d < 0.6
            {
                last = i as i32;
            }
            let mut from = curve[0].truncate();
            for (i, q) in curve.iter().enumerate() {
                if i > 0 && q.truncate().distance(from) < g.step * 0.8 && i + 1 < curve.len() {
                    continue;
                }
                from = q.truncate();
                if last >= 0 {
                    let id = nodes.len() as u32;
                    nodes[last as usize].kids.push(id);
                }
                nodes.push(Node { p: from, parent: last, r: q.w, kids: vec![] });
                guided.push(q.w);
                last = nodes.len() as i32 - 1;
            }
        }
        // attraction points, denser towards the surface of each pad
        let vol: Vec<f32> = g.pads.iter().map(|p| (p.1.x * p.1.y * p.1.z).powf(0.8)).collect();
        let total: f32 = vol.iter().sum();
        let mut pts: Vec<(Vec3, usize, f32)> = vec![];
        for (p, v) in g.pads.iter().zip(&vol) {
            for _ in 0..(g.points as f32 * v / total) as usize {
                let q = r.dir() * r.range(0.25, 1.0).powf(0.45);
                pts.push((p.0 + q * p.1, 0, 1e9));
            }
        }
        let mut fresh = 0;
        for _ in 0..160 {
            for a in &mut pts {
                for (i, n) in nodes.iter().enumerate().skip(fresh) {
                    let d = n.p.distance(a.0);
                    if d < a.2 {
                        (a.1, a.2) = (i, d);
                    }
                }
            }
            fresh = nodes.len();
            pts.retain(|a| a.2 > g.kill);
            if pts.is_empty() {
                break;
            }
            let mut pull = std::collections::BTreeMap::<usize, Vec3>::new();
            for a in &pts {
                *pull.entry(a.1).or_default() += (a.0 - nodes[a.1].p).normalize_or_zero();
            }
            for (i, d) in pull {
                let was = if nodes[i].parent >= 0 { (nodes[i].p - nodes[nodes[i].parent as usize].p).normalize_or_zero() } else { Vec3::Y };
                let dir = d.normalize_or(Vec3::Y) + Vec3::Y * g.lift + r.dir() * g.wiggle + was * 0.45;
                let p = nodes[i].p + dir.normalize_or(Vec3::Y) * g.step;
                if nodes[i].kids.iter().any(|k| nodes[*k as usize].p.distance(p) < g.step * 0.4) {
                    continue;
                }
                let id = nodes.len() as u32;
                nodes[i].kids.push(id);
                nodes.push(Node { p, parent: i as i32, r: 0.0, kids: vec![] });
            }
            if nodes.len() == fresh || nodes.len() > 9000 {
                break;
            }
        }
        // thickness: cross sections add up on the way down
        let e = 2.35;
        let mut sum = vec![0f32; nodes.len()];
        for i in (0..nodes.len()).rev() {
            let own = if nodes[i].kids.is_empty() { g.tip } else { sum[i].powf(1.0 / e) + 0.0006 };
            let own = guided.get(i).map_or(own, |w| own.clamp(w * 0.8, w * 1.25));
            nodes[i].r = own;
            if nodes[i].parent >= 0 {
                sum[nodes[i].parent as usize] += own.powf(e);
            }
        }
        // ease the kinks out of the young wood
        for _ in 0..2 {
            let old: Vec<Vec3> = nodes.iter().map(|n| n.p).collect();
            for i in guided.len()..nodes.len() {
                if let Some(k) = nodes[i].leader(&nodes) {
                    let mid = (old[nodes[i].parent as usize] + old[k as usize]) * 0.5;
                    nodes[i].p = old[i].lerp(mid, 0.4);
                }
            }
        }
        let height = nodes.iter().map(|n| n.p.y).fold(0.1, f32::max);
        Self { nodes, pads: g.pads.to_vec(), height }
    }

    fn motion(&self, p: Vec3, r: f32, limp: f32) -> Look {
        Look {
            lean: limp * (p.y.max(0.0) / self.height).powf(1.2),
            sway: smooth(0.10, 0.012, r) * 0.55,
            phase: phase_at(p),
            ..Default::default()
        }
    }

    /// Outward direction of the crown at a point, and how exposed the point is.
    fn crown(&self, p: Vec3) -> (Vec3, f32) {
        let (mut n, mut open) = (Vec3::Y * 0.15, 1.0f32);
        for (c, r) in &self.pads {
            let q = (p - *c) / *r;
            let d = q.length();
            let w = (-(d * d) * 1.6).exp();
            n += (q / *r).normalize_or(Vec3::Y) * w;
            open = open.min(mix(0.30, 1.0, smooth(0.15, 1.05, d + 0.28 * q.y)));
        }
        (n.normalize_or(Vec3::Y), open)
    }

    /// Trunk and branches down to radius `least`.
    pub fn wood(&self, m: &mut Mesh, sides: f32, least: f32, limp: f32, gnarl: f32) {
        let mut starts: Vec<u32> = (0..self.nodes.len() as u32).filter(|i| self.nodes[*i as usize].parent < 0).collect();
        while let Some(s) = starts.pop() {
            let mut path = vec![];
            let first = &self.nodes[s as usize];
            if first.parent >= 0 {
                let q = &self.nodes[first.parent as usize];
                path.push(q.p.extend((first.r * 1.35).min(q.r)));
            }
            let mut i = s;
            loop {
                let n = &self.nodes[i as usize];
                if n.r < least {
                    break;
                }
                path.push(n.p.extend(n.r));
                let Some(k) = n.leader(&self.nodes) else { break };
                starts.extend(n.kids.iter().filter(|x| **x != k && self.nodes[**x as usize].r >= least));
                i = k;
            }
            if path.len() < 2 {
                continue;
            }
            let thick = path[path.len().min(3) - 1].w;
            let around = ((3.0 + thick.sqrt() * 32.0) * sides).round().clamp(3.0, 22.0) as usize;
            let pts = if thick > 0.05 { spline(&path, 2) } else { path };
            let turns = (TAU * thick / 0.75).round().max(1.0);
            let root = first.parent < 0;
            let base = pts[0].truncate();
            let ground = base.y;
            m.tube(
                &pts,
                around,
                vec2(turns, 0.95),
                |i| {
                    let p = pts[i].truncate();
                    let (_, open) = self.crown(p);
                    Look { mat: mat::BARK, ao: mix(open, 1.0, 0.35), ..self.motion(p, pts[i].w, limp) }
                },
                |a, i, p| {
                    let r = pts[i].w;
                    if r < 0.05 {
                        return 1.0;
                    }
                    // muscles, burls and flaring roots
                    let h = (p.y - ground).max(0.0);
                    let flare = if root { (-h / (r * 2.6)).exp() } else { 0.0 };
                    let lobes = (a * 5.0 + 1.3 * noise3(base * 0.7, 3) * 3.0 + h * 0.8).sin() * 0.5 + 0.5;
                    1.0 + gnarl * (0.42 * noise3(p * vec3(2.3, 0.9, 2.3), 5) + 0.16 * noise3(p * 6.0, 6))
                        + flare * (0.35 + 1.15 * lobes * lobes)
                },
            );
        }
    }

    /// Twig ends and nearby nodes that carry leaves: position, direction, radius.
    fn twigs(&self, thick: f32) -> Vec<(Vec3, Vec3, f32, bool)> {
        self.nodes
            .iter()
            .filter(|n| n.r < thick && n.parent >= 0)
            .map(|n| (n.p, (n.p - self.nodes[n.parent as usize].p).normalize_or(Vec3::Y), n.r, n.kids.is_empty()))
            .collect()
    }

    /// Clothe the twigs in cards. `keep` thins them out for distant versions, `size` grows to make up.
    pub fn leaves(&self, m: &mut Mesh, seed: u64, l: &Foliage) {
        let mut r = Rng::new(seed);
        for (p, d, rad, tip) in self.twigs(l.thick) {
            let (out, open) = self.crown(p);
            let n = if tip { l.at_tip } else { l.along };
            for k in 0..r.about(n) {
                if !r.chance(l.keep) {
                    continue;
                }
                let mut look = self.motion(p, rad, l.limp);
                look.sway = look.sway.max(0.30);
                look.ao = open * r.range(0.82, 1.05);
                look.tint = mix(r.f(), 0.5, l.mass * 0.6);
                look.through = l.through;
                let size = l.size * r.range(0.78, 1.18);
                if tip && k == 0 && r.chance(l.rosette) {
                    let face = (d * 0.5 + out * 0.8 + Vec3::Y * 0.25 + r.dir() * 0.35).normalize_or(Vec3::Y);
                    look.mat = l.face;
                    whorl(m, p + d * 0.05, face, size, r.f() * TAU, out, l.mass, &look);
                } else {
                    let side = r.dir();
                    let dir = (d * 0.55 + out * 0.65 + side * 0.75 + Vec3::Y * l.rise).normalize_or(Vec3::Y);
                    look.mat = l.spray;
                    let across = dir.cross(out + r.dir() * 0.6).normalize_or(Vec3::X);
                    card(m, &Card { base: p, dir, across, w: size, h: size, rows: 1, droop: l.droop, soft: out, mass: l.mass }, &look);
                }
            }
        }
    }

    /// Clothe the twigs in separate leaves, for trees the visitor stands under.
    pub fn leafage(&self, m: &mut Mesh, seed: u64, l: &Leafage) {
        let mut r = Rng::new(seed);
        for (p, d, rad, tip) in self.twigs(l.thick) {
            let (out, open) = self.crown(p);
            let look = Look { mat: mat::LEAF, through: 0.95, ao: open, ..self.motion(p, rad, l.limp) };
            let look = Look { sway: look.sway.max(0.30), flutter: 0.75, ..look };
            if tip {
                for k in 0..r.about(l.whorls) {
                    // the first whorl ends the twig, the others sit on short shoots around it
                    let (c, axis) = if k == 0 {
                        (p + d * 0.03, d * 0.55 + out * 0.45 + Vec3::Y * 0.40 + r.dir() * 0.25)
                    } else {
                        let s = (r.dir() + out * 0.35 + Vec3::Y * 0.10).normalize_or(out);
                        (p - d * r.range(0.0, 0.30) + s * (l.leaf.len * r.range(0.8, 2.3)), s * 0.7 + out * 0.35 + Vec3::Y * 0.45)
                    };
                    whorl_of(m, &mut r, c, axis.normalize_or(Vec3::Y), out, &l.leaf, &look);
                }
            } else {
                for _ in 0..r.about(l.along) {
                    let dir = (d * 0.35 + r.dir() + out * 0.4).normalize_or(out);
                    let up = (Vec3::Y * 0.8 + out * 0.5 + r.dir() * 0.4).normalize_or(Vec3::Y);
                    let len = l.leaf.len * r.range(0.65, 1.05);
                    let look = Look { tint: l.leaf.tint(&mut r, 0.3), ao: look.ao * 0.85, ..look };
                    leaflet(m, p, dir, up, out, len, len * l.leaf.wide, l.leaf.shape, r.range(0.1, 0.5), l.leaf.rows, &look);
                }
            }
        }
    }

    /// Vines hanging below the crown: a thin stem with leaves on alternating sides.
    pub fn vines(&self, m: &mut Mesh, seed: u64, count: usize, len: (f32, f32), limp: f32, rows: usize) {
        let mut r = Rng::new(seed);
        let twigs: Vec<_> = self.nodes.iter().filter(|n| n.r > 0.014 && n.r < 0.10 && n.p.y > self.height * 0.45).collect();
        for _ in 0..count.min(twigs.len()) {
            let n = twigs[r.below(twigs.len())];
            let (out, open) = self.crown(n.p);
            let l = r.range(len.0, len.1);
            let base = Look { mat: mat::LEAF, flutter: 0.5, through: 0.9, ao: mix(open, 1.0, 0.4), ..self.motion(n.p, 0.05, limp) };
            let at = |t: f32| Look { sway: 0.30 + 0.75 * t, ..base };
            let gap = 0.042;
            let count = (l / gap) as usize;
            let (mut p, mut d) = (n.p, -Vec3::Y);
            let mut stem = vec![p.extend(0.0085)];
            let mut side = r.dir();
            for i in 0..count {
                let t = (i + 1) as f32 / count as f32;
                d = (d + r.dir() * 0.10 - Vec3::Y * 0.25).normalize();
                p += d * gap;
                if i % 3 == 2 || i + 1 == count {
                    stem.push(p.extend(mix(0.0080, 0.0035, t)));
                }
                side = (-side + r.dir() * 0.7) * vec3(1.0, 0.25, 1.0);
                let ray = side.normalize_or(Vec3::X);
                let len = mix(0.115, 0.055, t * t) * r.range(0.8, 1.15);
                let tint = 0.25 + 0.55 * r.f() * (0.5 + 0.5 * t);
                let dir = (ray * 0.75 - Vec3::Y * r.range(0.25, 0.9)).normalize();
                let up = ray * 0.6 + Vec3::Y * 0.8 + r.dir() * 0.2;
                leaflet(m, p + ray * 0.02, dir, up, out, len, len * 0.40, -0.35, 0.25, rows, &Look { tint, ..at(t) });
            }
            let k = stem.len();
            m.tube(&stem, 3, vec2(1.0, 1.0), |i| Look { mat: mat::FERN, tint: 0.4, ..at(i as f32 / k as f32) }, |_, _, _| 1.0);
        }
    }
}

/// How a tree near the visitor carries its separate leaves.
#[derive(Clone, Copy)]
pub struct Leafage {
    pub thick: f32,
    /// Whorls at each twig end, and single leaves at each node before it.
    pub whorls: f32,
    pub along: f32,
    pub limp: f32,
    pub leaf: Leaves,
}

/// The separate leaves of a tree or bush.
#[derive(Clone, Copy)]
pub struct Leaves {
    /// Leaves in a whorl.
    pub count: usize,
    pub len: f32,
    /// Half the width as a share of the length.
    pub wide: f32,
    /// Widest in the middle at 0, towards the tip at 1, near the stalk below 0.
    pub shape: f32,
    /// Rows of triangles in a leaf: 1 makes a lozenge, 5 a smooth outline.
    pub rows: usize,
    /// Share of leaves turning yellow and red.
    pub old: f32,
}

impl Leaves {
    /// Shade of a leaf by its age in the whorl, 0 oldest; from 0.9 up it is turning.
    fn tint(&self, r: &mut Rng, t: f32) -> f32 {
        if r.chance(self.old * (1.4 - t)) { r.range(0.91, 1.0) } else { (0.10 + 0.62 * t * t + 0.16 * r.f()).min(0.88) }
    }
}

/// Leaves around the end of a shoot.
#[allow(clippy::too_many_arguments)]
fn whorl_of(m: &mut Mesh, r: &mut Rng, c: Vec3, axis: Vec3, out: Vec3, l: &Leaves, look: &Look) {
    let s = axis.any_orthonormal_vector();
    let q = axis.cross(s);
    let spin = r.f() * TAU;
    let n = l.count + r.below(3);
    for i in 0..n {
        // from the old leaves spread out below to the young ones standing up in the middle
        let t = (i as f32 + 0.5) / n as f32;
        let a = spin + i as f32 * 2.39996 + r.s() * 0.25;
        let ray = s * a.cos() + q * a.sin();
        let el = mix(-0.20, 1.05, t.powf(1.3)) + r.s() * 0.16;
        let dir = ray * el.cos() + axis * el.sin();
        let up = axis * el.cos() - ray * el.sin() + r.dir() * 0.22;
        let len = l.len * mix(1.12, 0.58, t) * r.range(0.86, 1.12);
        let tint = l.tint(r, t);
        leaflet(
            m,
            c + dir * (len * 0.10),
            dir,
            up,
            out,
            len,
            len * l.wide * r.range(0.9, 1.1),
            l.shape,
            mix(0.42, 0.08, t) * r.range(0.5, 1.3),
            l.rows,
            &Look { tint, ..*look },
        );
    }
}

/// One leaf of a tree: folded along its rib and arching over, its upper side towards `up`.
/// `soft` is where the crown faces here; shading leans on it a little.
#[allow(clippy::too_many_arguments)]
fn leaflet(m: &mut Mesh, at: Vec3, dir: Vec3, up: Vec3, soft: Vec3, len: f32, half: f32, shape: f32, sag: f32, rows: usize, look: &Look) {
    let across = dir.cross(up).normalize_or(Vec3::X);
    let up = across.cross(dir);
    // half the width along the leaf, 1 where it is widest
    let top = 0.46 + 0.22 * shape;
    let wide = |t: f32| (t / top).powf(1.5 * top) * ((1.0 - t) / (1.0 - top)).powf(1.5 - 1.5 * top);
    // the middle row lies there, and others crowd towards both ends
    let row = |k: usize| (0.5 - 0.5 * (PI * k as f32 / (rows + 1) as f32).cos()).powf(-top.log2());
    let fall = (up * 0.35 + Vec3::Y * 0.65) * (sag * len);
    let spot = |t: f32| at + dir * (len * t) - fall * (t * t);
    let nrm = |t: f32| (up + dir * (1.6 * sag * (t - 0.25)) + soft * 0.30).normalize_or(up);
    let shade = |t: f32| Look { flutter: look.flutter * (0.25 + 0.75 * t), ao: look.ao * mix(0.70, 1.0, t.min(0.6) / 0.6), ..*look };
    let foot = m.push(at, nrm(0.0), vec2(0.5, 0.0), &shade(0.0));
    let mut was = [foot; 3];
    for k in 1..=rows {
        let t = row(k);
        let (p, n, l, w) = (spot(t), nrm(t), shade(t), wide(t));
        let (side, rise) = (across * (half * w), n * (half * w * 0.34));
        let a = m.push(p - side + rise, (n + across * 0.45).normalize(), vec2(0.5 - 0.5 * w, t), &l);
        let b = m.push(p, n, vec2(0.5, t), &l);
        let c = m.push(p + side + rise, (n - across * 0.45).normalize(), vec2(0.5 + 0.5 * w, t), &l);
        if k == 1 {
            m.tri(foot, c, b);
            m.tri(foot, b, a);
        } else {
            m.quad(was[1], was[2], c, b);
            m.quad(was[0], was[1], b, a);
        }
        was = [a, b, c];
    }
    let tip = m.push(spot(1.0), nrm(1.0), vec2(0.5, 1.0), &shade(1.0));
    m.tri(was[1], was[2], tip);
    m.tri(was[0], was[1], tip);
}

/// How a tree further off is clothed in pictures of leaves.
pub struct Foliage {
    pub thick: f32,
    /// Cards at each twig end and at each node before it.
    pub at_tip: f32,
    pub along: f32,
    pub keep: f32,
    pub size: f32,
    /// Share of tips that end in a whorl.
    pub rosette: f32,
    /// Layers of the leaf textures: for the whorls and for the rest.
    pub face: u8,
    pub spray: u8,
    pub rise: f32,
    pub droop: f32,
    pub limp: f32,
    pub through: f32,
    /// How much a card is lit as part of the crown rather than by its own facing.
    pub mass: f32,
}

struct Card {
    base: Vec3,
    dir: Vec3,
    across: Vec3,
    w: f32,
    h: f32,
    rows: usize,
    droop: f32,
    /// Direction the crown faces here; shading leans on it so foliage reads as a soft mass.
    soft: Vec3,
    mass: f32,
}

fn card(m: &mut Mesh, c: &Card, look: &Look) {
    let dir = c.dir.normalize_or(Vec3::Y);
    let across = (c.across - dir * c.across.dot(dir)).normalize_or(Vec3::X);
    let mut face = across.cross(dir);
    if face.dot(c.soft) < 0.0 {
        face = -face;
    }
    let base = m.verts.len() as u32;
    for i in 0..=c.rows {
        let t = i as f32 / c.rows as f32;
        let p = c.base + dir * (c.h * t) - Vec3::Y * (c.droop * c.h * t * t);
        let l = Look { flutter: look.flutter.max(0.35) * (0.25 + 0.75 * t), ..*look };
        for x in [-0.5f32, 0.5] {
            // tilt the card a little so it catches light unevenly
            let q = p + across * (x * c.w) - face * (0.10 * c.w * (1.0 - t * 0.5));
            let own = 1.0 - 0.65 * c.mass;
            let n = (c.soft * 0.80 + face * (0.38 * own) + across * (x * 0.55 * own) + Vec3::Y * 0.12).normalize_or(Vec3::Y);
            m.push(q, n, vec2(x + 0.5, 1.0 - t), &l);
        }
    }
    for i in 0..c.rows as u32 {
        let a = base + i * 2;
        m.quad(a, a + 1, a + 3, a + 2);
    }
}

/// A whorl facing `face`, slightly conical.
#[allow(clippy::too_many_arguments)]
fn whorl(m: &mut Mesh, c: Vec3, face: Vec3, size: f32, spin: f32, soft: Vec3, mass: f32, look: &Look) {
    let s = face.any_orthonormal_vector();
    let t = face.cross(s);
    let l0 = Look { flutter: 0.15, ..*look };
    let l1 = Look { flutter: 0.6, ..*look };
    let mid =
        m.push(c + face * size * 0.10, (soft * mix(0.6, 1.0, mass) + face * mix(0.6, 0.22, mass)).normalize_or(face), vec2(0.5, 0.5), &l0);
    let mut ring = [0; 4];
    for (k, r) in ring.iter_mut().enumerate() {
        let a = spin + k as f32 * PI * 0.5;
        let d = s * a.cos() + t * a.sin();
        let (u, v) = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)][k];
        *r = m.push(
            c + d * size * 0.707 - face * size * 0.06,
            (soft * mix(0.65, 1.0, mass) + face * mix(0.4, 0.15, mass) + d * mix(0.35, 0.22, mass)).normalize_or(face),
            vec2(u, v),
            &l1,
        );
    }
    for k in 0..4 {
        m.tri(mid, ring[k], ring[(k + 1) % 4]);
    }
}

/// Coconut palm leaning along +x. The crown sits at the returned point. The one for a distance, not `full`, has the same
/// fronds with fewer and wider leaflets.
pub fn palm(seed: u64, height: f32, lean: f32, full: bool) -> (Mesh, Mesh, Vec3) {
    let mut r = Rng::new(seed);
    let (mut wood, mut fronds) = (Mesh::default(), Mesh::default());
    let n = if full { 22 } else { 8 };
    let pts: Vec<Vec4> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            // leans out, then turns up again towards the light
            let x = lean * (t * 1.35 - 0.45 * t * t) + 0.10 * (t * 5.0).sin() * t;
            let z = 0.22 * (t * 3.1 + seed as f32).sin() * t;
            let rad = mix(0.155, 0.095, t) + 0.12 * (-t * height * 1.6).exp();
            vec4(x, t * height - 0.25, z, rad)
        })
        .collect();
    let bend = |t: f32| 0.95 * t.powf(1.5);
    wood.tube(
        &pts,
        if full { 14 } else { 6 },
        vec2(1.0, 0.55),
        |i| Look { mat: mat::PALM, lean: bend(i as f32 / n as f32), phase: 0.5, ..Default::default() },
        |_, _, _| 1.0,
    );
    let top = pts[n].truncate();
    let count = 25;
    for i in 0..count {
        let t = i as f32 / count as f32;
        let az = i as f32 * 2.39996 + r.s() * 0.2;
        // young fronds stand up, old ones hang
        let el = mix(1.30, -0.62, t.powf(0.85)) + r.s() * 0.08;
        let len = mix(2.7, 4.5, (t * 2.2).min(1.0)) * r.range(0.9, 1.08);
        let dry = i + 2 >= count && r.chance(0.8);
        frond(&mut fronds, &mut r, top, az, el, len, t, dry, full, bend(1.0));
    }
    if full {
        // a bunch of nuts under the crown
        for i in 0..9 {
            let a = i as f32 * 2.2 + 0.4;
            let c = top + vec3(a.cos() * 0.24, -0.22 - 0.10 * (i % 3) as f32, a.sin() * 0.24);
            let size = if i < 6 { 1.0 } else { 0.9 };
            let l = Look { mat: mat::HUSK, tint: 0.5, lean: bend(1.0), phase: 0.5, ..Default::default() };
            let mut b = Mesh::default();
            b.blob(4, &l, |d| d * vec3(0.105, 0.135, 0.105) * size);
            wood.append(&b, c, Quat::IDENTITY);
        }
    }
    (wood, fronds, top)
}

#[allow(clippy::too_many_arguments)]
fn frond(m: &mut Mesh, r: &mut Rng, top: Vec3, az: f32, el: f32, len: f32, age: f32, dry: bool, full: bool, lean: f32) {
    let out = vec3(az.cos(), 0.0, az.sin());
    let across = vec3(-az.sin(), 0.0, az.cos());
    let segs = 12;
    let phase = r.f();
    let droop = mix(0.65, 1.15, age) + r.s() * 0.1;
    let twist = r.s() * 0.35;
    // the midrib bends under its own weight
    let mut spine = vec![];
    let (mut p, mut a) = (top, el);
    for i in 0..=segs {
        let t = i as f32 / segs as f32;
        spine.push((p, a));
        a -= droop / segs as f32 * (0.35 + 1.5 * t);
        p += (out * a.cos() + Vec3::Y * a.sin()) * (len / segs as f32);
    }
    let look = |t: f32, kind: u8, tint: f32| Look {
        mat: kind,
        tint,
        lean,
        phase: 0.5 + (phase - 0.5) * smooth(0.0, 0.25, t),
        sway: 0.9 * t,
        flutter: 0.35 * t,
        through: 0.65,
        ao: mix(0.45, 1.0, smooth(0.0, 0.35, t)),
        ..Default::default()
    };
    let kind = if dry { mat::DRY } else { mat::FROND };
    let rib = spine.iter().enumerate().map(|(i, (p, _))| (p.extend(mix(0.040, 0.008, i as f32 / segs as f32)), across));
    let rib: Vec<_> = rib.step_by(if full { 1 } else { 2 }).collect();
    m.ribbon(&rib, 0.5, |t| look(t, kind, 0.75));
    let pairs = 62;
    for i in 0..pairs {
        let t = 0.13 + 0.87 * (i as f32 + 0.5) / pairs as f32;
        let f = t * segs as f32;
        let k = (f as usize).min(segs - 1);
        let (p0, a0) = spine[k];
        let (p1, a1) = spine[k + 1];
        let q = p0.lerp(p1, f - k as f32);
        let a = mix(a0, a1, f - k as f32);
        let along = out * a.cos() + Vec3::Y * a.sin();
        let up = -out * a.sin() + Vec3::Y * a.cos();
        let size = 0.78 * (PI * (0.10 + 0.86 * t)).sin().powf(0.62) * (len / 4.4);
        for side in [-1.0f32, 1.0] {
            if r.chance(if dry { 0.25 } else { 0.02 }) {
                continue;
            }
            // leaflets sweep forward, lift off the rib, then hang
            let lift = 0.30 - 0.5 * age + twist * side + r.s() * 0.10;
            let sweep = mix(0.55, 1.35, t) + r.s() * 0.07;
            let d = (across * side + along * sweep + up * lift).normalize();
            let l = size * r.range(0.88, 1.08);
            let hang = if dry { 0.9 } else { 0.42 + 0.35 * age } * l;
            let w = if full { 0.021 } else { 0.060 } * (len / 4.4);
            let n = if full { 3 } else { 2 };
            let tint = (0.35 + 0.4 * r.f() + if dry { 0.2 } else { 0.0 }).min(if dry { 1.0 } else { 0.78 });
            if !full && i % 4 != 1 {
                continue;
            }
            let pts: Vec<_> = (0..=n)
                .map(|j| {
                    let s = j as f32 / n as f32;
                    let c = q + d * (l * s) - Vec3::Y * (hang * s * s);
                    (c.extend(w * (1.0 - s * s * 0.92)), along - d * along.dot(d))
                })
                .collect();
            let base = look(t, kind, tint);
            m.ribbon(&pts, 0.0, |s| Look { flutter: base.flutter + 0.5 * s, ..base });
        }
    }
}

/// The round masses a bush is made of. `shrub` and `bush` start from the same ones, since they take turns.
fn mounds(r: &mut Rng, size: f32) -> [(Vec3, f32); 4] {
    [0, 1, 2, 3].map(|i| {
        let d = r.disk() * size * if i == 0 { 0.0 } else { 0.42 };
        (vec3(d.x, size * r.range(0.16, 0.30), d.y), size * r.range(0.30, 0.44))
    })
}

/// A rounded bush of cards about `size` across.
pub fn shrub(seed: u64, size: f32, layers: &[u8], cards: usize, card_size: f32) -> Mesh {
    let mut r = Rng::new(seed);
    let mut m = Mesh::default();
    let blobs = mounds(&mut r, size);
    for i in 0..cards {
        let (c, rad) = blobs[i % blobs.len()];
        let mut d = r.dir();
        d.y = d.y.abs() * 1.1 - 0.12;
        let d = d.normalize();
        let p = c + d * rad * r.range(0.35, 0.95);
        if p.y < 0.02 {
            continue;
        }
        let deep = blobs.iter().map(|(c, r)| 1.0 - p.distance(*c) / r).fold(0.0, f32::max);
        let k = p.y / size;
        let look = Look {
            mat: layers[r.below(layers.len())],
            tint: r.f(),
            lean: 0.55 * k,
            sway: 0.35,
            flutter: 0.4,
            phase: phase_at(p * 1.4),
            through: 0.85,
            ao: mix(1.0, 0.35, smooth(0.0, 0.6, deep)) * mix(0.45, 1.0, smooth(0.0, 0.35, k)),
            ..Default::default()
        };
        let s = card_size * r.range(0.8, 1.2);
        if look.mat == layer::ROSETTE {
            whorl(&mut m, p, (d + r.dir() * 0.4).normalize_or(Vec3::Y), s, r.f() * TAU, d, 0.0, &look);
        } else {
            let dir = (d + Vec3::Y * 0.5 + r.dir() * 0.4).normalize_or(Vec3::Y);
            let across = dir.cross(d + r.dir() * 0.7).normalize_or(Vec3::X);
            card(&mut m, &Card { base: p - dir * s * 0.45, dir, across, w: s, h: s, rows: 2, droop: 0.18, soft: d, mass: 0.0 }, &look);
        }
    }
    m
}

/// The same kind of bush close up: shoots ending in whorls of separate leaves, with small white flowers if `bloom`.
pub fn bush(seed: u64, size: f32, shoots: usize, l: &Leaves, bloom: f32) -> Mesh {
    let mut r = Rng::new(seed);
    let mut m = Mesh::default();
    let blobs = mounds(&mut r, size);
    for i in 0..shoots {
        let (c, rad) = blobs[i % blobs.len()];
        let mut d = r.dir();
        d.y = d.y.abs() * 1.1 - 0.10;
        let d = d.normalize();
        let p = c + d * rad * r.range(0.45, 1.05);
        if p.y < 0.03 {
            continue;
        }
        let deep = blobs.iter().map(|(c, r)| 1.0 - p.distance(*c) / r).fold(0.0, f32::max);
        let k = p.y / size;
        let look = Look {
            mat: mat::LEAF,
            lean: 0.55 * k,
            sway: 0.35,
            flutter: 0.6,
            phase: phase_at(p * 1.4),
            through: 0.9,
            ao: mix(1.0, 0.30, smooth(0.0, 0.55, deep)) * mix(0.45, 1.0, smooth(0.0, 0.35, k)),
            ..Default::default()
        };
        let axis = (d + Vec3::Y * 0.7 + r.dir() * 0.35).normalize_or(Vec3::Y);
        if deep < 0.35 {
            // the shoot itself
            let foot = p - axis * (l.len * 1.1) - Vec3::Y * 0.02;
            let stem = [foot.extend(0.0036 * size), p.extend(0.0026 * size)];
            m.tube(&stem, 3, vec2(1.0, 1.0), |_| Look { mat: mat::FERN, tint: 0.3, ..look }, |_, _, _| 1.0);
        }
        whorl_of(&mut m, &mut r, p, axis, d, l, &look);
        if deep < 0.15 && r.chance(bloom) {
            // half a dozen flowers tucked between the upper leaves
            for _ in 0..3 + r.below(4) {
                let q = p + (axis * 0.45 + r.dir() * 0.6) * l.len * 0.8;
                let face = (axis + d * 0.5 + r.dir() * 0.6).normalize_or(Vec3::Y);
                let s = face.any_orthonormal_vector();
                let t = face.cross(s);
                let a0 = r.f() * TAU;
                let half = l.len * r.range(0.16, 0.22);
                let look = Look { mat: mat::PETAL, ao: 1.0, ..look };
                let mid = m.push(q, face, vec2(0.5, 0.0), &look);
                // points round a petal: across, and from the middle outwards
                let rim: &[_] = match l.rows {
                    0..3 => &[(-0.40, 0.75), (0.0, 1.0), (0.40, 0.75)],
                    _ => &[(-0.27, 0.40), (-0.43, 0.72), (-0.23, 0.98), (0.23, 0.98), (0.43, 0.72), (0.27, 0.40)],
                };
                for j in 0..5 {
                    let first = m.verts.len() as u32;
                    for (i, (x, k)) in (first..).zip(rim) {
                        let a = a0 + (j as f32 + x) / 5.0 * TAU;
                        let p = q + (s * a.cos() + t * a.sin()) * (half * k) + face * (half * 0.25 * k);
                        m.push(p, face, vec2(0.5, *k), &look);
                        if i > first {
                            m.tri(mid, i - 1, i);
                        }
                    }
                }
            }
        }
    }
    m
}

/// Arching fronds from one crown.
pub fn fern(seed: u64, len: f32, fronds: usize, rows: usize) -> Mesh {
    let mut r = Rng::new(seed);
    let mut m = Mesh::default();
    for i in 0..fronds {
        let t = i as f32 / fronds as f32;
        let az = i as f32 * 2.39996 + r.s() * 0.2;
        let out = vec3(az.cos(), 0.0, az.sin());
        let el = mix(1.25, 0.45, t) + r.s() * 0.1;
        let l = len * mix(0.75, 1.05, t) * r.range(0.85, 1.1);
        let dir = out * el.cos() + Vec3::Y * el.sin();
        let look = Look {
            mat: layer::FERN,
            tint: r.f(),
            lean: 0.25,
            sway: 0.55,
            flutter: 0.3,
            phase: r.f(),
            through: 0.9,
            ao: mix(0.6, 1.0, t),
            ..Default::default()
        };
        let across = vec3(-az.sin(), r.s() * 0.25, az.cos());
        let soft = (Vec3::Y + out * 0.35).normalize();
        card(
            &mut m,
            &Card { base: Vec3::Y * 0.02, dir, across, w: l * 0.62, h: l, rows, droop: r.range(0.55, 0.85), soft, mass: 0.0 },
            &look,
        );
    }
    m.rooted(len)
}

/// A tuft of dune grass.
pub fn tuft(seed: u64, height: f32, blades: usize, rows: usize, wide: f32) -> Mesh {
    let mut r = Rng::new(seed);
    let mut m = Mesh::default();
    for _ in 0..blades {
        let q = r.disk() * 0.13;
        let az = q.y.atan2(q.x) + r.s() * 0.9;
        let out = vec3(az.cos(), 0.0, az.sin());
        let h = height * r.range(0.55, 1.1);
        let bend = r.range(0.18, 0.75) * h;
        let side = vec3(-az.sin(), 0.0, az.cos());
        let twist = r.s() * 0.6;
        let pts: Vec<_> = (0..=rows)
            .map(|k| {
                let t = k as f32 / rows as f32;
                let p = vec3(q.x, h * (t - 0.28 * t * t * (bend / h)) - 0.03, q.y) + out * (bend * t * t);
                (p.extend(wide * (1.0 - 0.9 * t * t)), side + out * (twist * t))
            })
            .collect();
        let (tint, phase) = (r.f(), r.f());
        m.ribbon(&pts, 0.0, |t| Look {
            mat: mat::GRASS,
            tint,
            lean: 0.62 * t,
            sway: 0.8 * t,
            flutter: 0.5 * t,
            phase,
            through: 0.7,
            ao: mix(0.45, 1.0, smooth(0.0, 0.5, t)),
            ground: false,
        });
    }
    // light it as a tuft rather than as separate ribbons
    for v in &mut m.verts {
        let n = vec3(v.nrm[0] as f32, v.nrm[1] as f32, v.nrm[2] as f32) / 127.0;
        let n = (n * 0.45 + vec3(v.pos[0] * 1.5, 0.8, v.pos[2] * 1.5)).normalize() * 127.0;
        v.nrm = [n.x as i8, n.y as i8, n.z as i8, v.nrm[3]];
    }
    m
}

/// One modelled leaf blade: a grid with a folded midrib and a drooping tip.
#[allow(clippy::too_many_arguments)]
fn blade(m: &mut Mesh, base: Vec3, dir: Vec3, up: Vec3, len: f32, half: f32, rows: usize, droop: f32, fold: f32, heart: f32, look: &Look) {
    let dir = dir.normalize_or(Vec3::X);
    let across = dir.cross(up).normalize_or(Vec3::Z);
    let start = m.verts.len() as u32;
    let cols = 4;
    let mut p = base - dir * (heart * len * 0.18);
    let mut a = 0.0f32;
    for i in 0..=rows {
        let t = i as f32 / rows as f32;
        let along = (dir * a.cos() - up * a.sin()).normalize();
        let nrm = across.cross(along).normalize();
        let w = half * (PI * mix(0.06, 1.0, t).powf(mix(0.8, 0.52, heart))).sin().max(0.0).powf(0.7);
        for c in 0..=cols {
            let x = c as f32 / cols as f32 * 2.0 - 1.0;
            let wave = 0.05 * half * ((t * 11.0 + x * 2.0 + look.phase * 9.0).sin()) * x.abs();
            let q = p + across * (x * w) + nrm * (fold * w * x.abs() + wave);
            let n = (nrm - across * (x.signum() * fold * 0.8 * x.abs().min(0.6))).normalize();
            let l = Look { flutter: look.flutter * (0.3 + 0.7 * t), ..*look };
            m.push(q, n, vec2(x * 0.5 + 0.5, t), &l);
        }
        p += along * (len / rows as f32);
        a += droop / rows as f32;
    }
    let w = cols as u32 + 1;
    for i in 0..rows as u32 {
        for c in 0..cols as u32 {
            let k = start + i * w + c;
            m.quad(k, k + 1, k + w + 1, k + w);
        }
    }
}

/// Big-leaved plant for the edge of the forest: heart-shaped leaves on arching stalks.
pub fn taro(seed: u64, height: f32, leaves: usize) -> Mesh {
    let mut r = Rng::new(seed);
    let mut m = Mesh::default();
    for i in 0..leaves {
        let t = i as f32 / leaves as f32;
        let az = i as f32 * 2.39996 + r.s() * 0.25;
        let out = vec3(az.cos(), 0.0, az.sin());
        let h = height * mix(1.05, 0.45, t) * r.range(0.85, 1.1);
        let reach = height * mix(0.18, 0.75, t);
        let tip = vec3(out.x * reach, h, out.z * reach);
        let phase = r.f();
        let move_ = |k: f32| Look { lean: 0.35 * k, sway: 0.75 * k, flutter: 0.15 * k, phase, through: 0.55, ..Default::default() };
        let stalk: Vec<Vec4> = (0..=5)
            .map(|k| {
                let s = k as f32 / 5.0;
                vec3(tip.x * s * s, h * (1.0 - (1.0 - s) * (1.0 - s)), tip.z * s * s).extend(mix(0.016, 0.008, s) * height)
            })
            .collect();
        m.tube(
            &stalk,
            5,
            vec2(1.0, 1.0),
            |k| Look { mat: mat::FERN, tint: 0.35, ao: 0.4 + 0.1 * k as f32, ..move_(k as f32 / 5.0) },
            |_, _, _| 1.0,
        );
        let len = height * r.range(0.48, 0.68) * mix(0.75, 1.0, t.min(0.5) * 2.0);
        let look = Look { mat: mat::BROAD, tint: r.range(0.1, 0.95), ao: mix(1.0, 0.75, t), flutter: 0.25, ..move_(1.0) };
        let dir = out * 0.9 - Vec3::Y * r.range(0.25, 0.7);
        let up = (Vec3::Y + out * 0.45 + r.dir() * 0.15).normalize();
        blade(&mut m, tip, dir, up, len, len * 0.40, 13, 0.7, 0.16, 1.0, &look);
    }
    m
}

/// Strappy rosette like a bird's nest fern or a spider lily, also used as an epiphyte on trunks.
pub fn nest(seed: u64, len: f32, leaves: usize) -> Mesh {
    let mut r = Rng::new(seed);
    let mut m = Mesh::default();
    for i in 0..leaves {
        let t = i as f32 / leaves as f32;
        let az = i as f32 * 2.39996 + r.s() * 0.2;
        let el = mix(1.35, 0.35, t);
        let out = vec3(az.cos(), 0.0, az.sin());
        let dir = out * el.cos() + Vec3::Y * el.sin();
        let up = -out * el.sin() + Vec3::Y * el.cos();
        let l = len * mix(0.7, 1.05, t) * r.range(0.85, 1.1);
        let look = Look {
            mat: mat::FERN,
            tint: r.f(),
            lean: 0.12,
            sway: 0.35,
            flutter: 0.35,
            phase: r.f(),
            through: 0.65,
            ao: mix(0.55, 1.0, t),
            ..Default::default()
        };
        blade(&mut m, out * 0.03, dir, up, l, l * 0.085, 6, r.range(0.9, 1.6), 0.18, 0.0, &look);
    }
    m.rooted(len)
}

/// Beach morning glory: runners creeping over the sand, round leaves standing on stalks, a few flowers. `rows` of
/// triangles make a leaf.
pub fn creeper(seed: u64, len: f32, rows: usize) -> Mesh {
    let mut r = Rng::new(seed);
    let mut m = Mesh::default();
    let calm = Look { ground: true, sway: 0.05, ..Default::default() };
    // the main runner first, then the side shoots it sends out
    let mut todo = vec![(Vec2::ZERO, r.f() * 0.6 - 0.3, len, true)];
    while let Some((mut p, mut a, len, main)) = todo.pop() {
        let n = ((len / 0.10) as usize).max(3);
        let mut line = vec![];
        for i in 0..n {
            let t = i as f32 / n as f32;
            line.push(vec4(p.x, 0.014 + 0.010 * (i as f32 * 0.9).sin(), p.y, mix(0.0045, 0.0022, t) * if main { 1.0 } else { 0.8 }));
            a += r.s() * 0.24;
            p += vec2(a.cos(), a.sin()) * 0.10;
            if main && i > 2 && i + 5 < n && r.chance(0.16) {
                todo.push((p, a + if r.chance(0.5) { 1.0 } else { -1.0 } * r.range(0.5, 1.1), len * r.range(0.14, 0.38), false));
            }
        }
        m.tube(&line, 4, vec2(1.0, 1.0), |i| Look { mat: mat::DRY, tint: mix(0.35, 0.75, i as f32 / n as f32), ..calm }, |_, _, _| 1.0);
        for (i, q) in line.iter().enumerate().skip(1) {
            let old = i as f32 / n as f32;
            for side in [-1.0f32, 1.0] {
                if !r.chance(0.70) {
                    continue;
                }
                let b = a_dir(&line, i) + side * r.range(0.6, 1.5);
                let out = vec3(b.cos(), 0.0, b.sin());
                let l = r.range(0.050, 0.092) * mix(1.0, 0.5, old * old);
                let foot = q.truncate();
                let tip = foot + out * r.range(0.02, 0.07) + Vec3::Y * r.range(0.030, 0.085) * mix(1.0, 0.6, old);
                let knee = foot.lerp(tip, 0.55) + Vec3::Y * 0.008;
                m.tube(
                    &[foot.extend(0.0021), knee.extend(0.0017), tip.extend(0.0013)],
                    3,
                    vec2(1.0, 1.0),
                    |_| Look { mat: mat::FERN, tint: 0.55, ..calm },
                    |_, _, _| 1.0,
                );
                let look = Look { mat: mat::BROAD, tint: r.range(0.2, 1.0), flutter: 0.12, through: 0.5, phase: r.f(), ..calm };
                let up = (Vec3::Y - out * r.range(0.0, 0.5) + r.dir() * 0.35).normalize();
                blade(&mut m, tip, out + Vec3::Y * r.range(0.0, 0.3), up, l, l * 0.50, rows, 0.35, 0.30, 0.8, &look);
            }
            if r.chance(0.05) {
                let c = q.truncate() + Vec3::Y * r.range(0.07, 0.11);
                m.tube(
                    &[q.truncate().extend(0.0018), c.extend(0.0024)],
                    3,
                    vec2(1.0, 1.0),
                    |_| Look { mat: mat::FERN, tint: 0.5, ..calm },
                    |_, _, _| 1.0,
                );
                flower(&mut m, c, (Vec3::Y + r.dir() * 0.4).normalize(), 0.036, mat::GLORY, 5, &calm);
            }
        }
    }
    m
}

fn a_dir(l: &[Vec4], i: usize) -> f32 {
    let d = l[i] - l[i - 1];
    d.z.atan2(d.x)
}

fn flower(m: &mut Mesh, c: Vec3, up: Vec3, size: f32, kind: u8, petals: usize, calm: &Look) {
    let s = up.any_orthonormal_vector();
    let t = up.cross(s);
    let look = Look { mat: kind, tint: 0.5, through: 0.7, flutter: 0.15, ..*calm };
    for i in 0..petals {
        let a = i as f32 / petals as f32 * TAU;
        let d = s * a.cos() + t * a.sin();
        blade(m, c, d + up * 0.65, (up - d * 0.65).normalize(), size, size * 0.42, 2, 0.6, 0.05, 0.6, &look);
    }
}

/// A single leaf lying on the ground.
pub fn fallen(seed: u64, len: f32) -> Mesh {
    let mut r = Rng::new(seed);
    let mut m = Mesh::default();
    let look = Look { mat: mat::SHED, tint: r.f(), through: 0.42, phase: r.f(), ..Default::default() };
    // curled along its length and folded along the midrib, as they dry
    let curl = r.range(0.35, 1.15) * if r.f() < 0.7 { -1.0 } else { 0.7 };
    blade(
        &mut m,
        vec3(-len * 0.5, len * 0.05, 0.0),
        Vec3::X,
        Vec3::Y,
        len,
        len * r.range(0.21, 0.29),
        7,
        curl,
        r.range(0.18, 0.55),
        0.0,
        &look,
    );
    // what is left of the stalk
    let stalk = [vec4(-len * 0.70, len * 0.10, len * r.range(-0.06, 0.06), len * 0.011), vec4(-len * 0.49, len * 0.052, 0.0, len * 0.014)];
    m.tube(&stalk, 3, vec2(1.0, 1.0), |_| Look { mat: mat::SHED, tint: 1.0, ..Default::default() }, |_, _, _| 1.0);
    m
}

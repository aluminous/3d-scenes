//! Lays out the cove: rocks, trees, undergrowth, the camp and what the sea has washed up.

use crate::floats::Body;
use crate::flora::*;
use crate::leaves::layer;
use crate::mesh::*;
use crate::noise::*;
use crate::props;
use crate::terrain::*;
use crate::world::{Kind, NOTHING, Stage};
use glam::{Quat, Vec2, Vec3, Vec4, vec2, vec3, vec4};
use std::f32::consts::TAU;

/// How much greenery to plant, for slower devices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plenty {
    pub leaves: f32,
    pub cover: f32,
}

const WHITE: Vec3 = Vec3::ONE;

/// What other parts of the engine need to know about the camp.
pub struct Layout {
    pub fire: Vec3,
    pub lamp: Vec3,
    pub bodies: Vec<Body>,
}

const TENT: Vec2 = vec2(-2.9, 8.5);
const FIRE: Vec2 = vec2(0.1, 11.4);

/// `tick` is told how far along the work is, 0..1, and may pause it.
pub async fn build(terrain: &mut Terrain, stage: &mut Stage, plenty: Plenty, tick: &mut impl AsyncFnMut(f32)) -> Layout {
    boulders(terrain, stage);
    tick(0.1).await;
    framing_trees(terrain, stage, plenty);
    tick(0.45).await;
    forest(terrain, stage, plenty);
    tick(0.8).await;
    palms(terrain, stage);
    tick(0.9).await;
    undergrowth(terrain, stage, plenty);
    tick(0.95).await;
    horizon(stage);
    let bodies = afloat(terrain, stage);
    washed_up(terrain, stage);
    let (fire, lamp) = camp(terrain, stage);
    tick(1.0).await;
    Layout { fire, lamp, bodies }
}

fn spin(r: &mut Rng) -> Quat {
    Quat::from_rotation_y(r.f() * TAU)
}

/// Spots already taken: position and radius.
#[derive(Default)]
struct Spots(Vec<(Vec2, f32)>);

impl Spots {
    fn free(&self, p: Vec2, r: f32) -> bool {
        self.0.iter().all(|(q, s)| q.distance(p) > r + s)
    }
    fn take(&mut self, p: Vec2, r: f32) -> bool {
        let ok = self.free(p, r);
        if ok {
            self.0.push((p, r));
        }
        ok
    }
}

// --- rocks ---

/// A worn granite boulder of about unit radius.
fn boulder(seed: u32, detail: u32) -> Mesh {
    let mut m = Mesh::default();
    let mut r = Rng::new(seed as u64 + 900);
    let cuts: Vec<(Vec3, f32)> = (0..11).map(|_| (r.dir(), r.range(0.52, 0.92))).collect();
    let stretch = vec3(r.range(0.85, 1.25), r.range(0.62, 0.85), r.range(0.85, 1.15));
    m.blob(detail, &Look { mat: mat::ROCK, ..Default::default() }, |d| {
        let mut p = d * (1.0 + 0.30 * fbm3(d * 1.3, 3, seed));
        // soft planar faces, as if split and then worn round
        for (n, h) in &cuts {
            let over = p.dot(*n) - h;
            if over > 0.0 {
                p -= *n * (over * 0.88);
            }
        }
        p * (1.0 + 0.07 * fbm3(d * 4.0, 4, seed + 9)) * stretch
    });
    // hollows are darker
    for v in &mut m.verts {
        let y = v.pos[1];
        v.nrm[3] = (127.0 * mix(0.55, 1.0, smooth(-0.35, 0.25, y))) as i8;
    }
    m
}

fn boulders(terrain: &mut Terrain, stage: &mut Stage) {
    let kinds: Vec<_> = (0..6).map(|i| (stage.mesh(&boulder(i, 26)), stage.mesh(&boulder(i, 9)))).collect();
    let mut r = Rng::new(7);
    let mut sets: Vec<Vec<Inst>> = vec![vec![]; kinds.len()];
    let mut put = |t: &mut Terrain, r: &mut Rng, x: f32, z: f32, s: f32, sink: f32| {
        let p = t.on_ground(x, z) - Vec3::Y * s * sink;
        let k = r.below(6);
        let tilt = Quat::from_rotation_x(r.s() * 0.35);
        sets[k].push(Inst::new(p, s, spin(r) * tilt, WHITE * r.range(0.85, 1.1), r.f()));
        if s > 0.3 && t.at(vec2(x, z)) < 1.0 && z < 12.0 {
            t.solids.push(vec4(x, z, s * 0.95, p.y + s * 0.72));
        }
        if s > 0.4 {
            t.posts.push(vec3(x, z, s * 0.85));
        }
    };
    // lichen rocks beside the viewpoint, a few on the beach and in the surf
    for (x, z, s, k) in [
        (-3.35, 16.9, 0.62, 0.32),
        (-4.35, 17.5, 0.85, 0.35),
        (-2.65, 17.6, 0.34, 0.25),
        (-4.0, 16.0, 0.30, 0.25),
        (3.9, 15.6, 0.42, 0.30),
        (7.6, 9.2, 0.55, 0.35),
        (8.5, 8.6, 0.95, 0.40),
        (9.4, 9.6, 0.45, 0.30),
        (-11.5, 5.2, 0.9, 0.35),
        (-12.8, 4.2, 1.35, 0.35),
        (-13.6, 5.9, 0.6, 0.30),
        (-9.7, 3.4, 0.45, 0.35),
        (16.5, 1.2, 1.25, 0.30),
        (18.3, 0.3, 1.75, 0.30),
        (17.4, -1.8, 0.95, 0.30),
        (20.6, 1.7, 1.1, 0.30),
        (14.6, -3.4, 0.75, 0.25),
        (22.6, -3.0, 1.5, 0.30),
        (-20.0, -2.5, 1.3, 0.30),
        (-22.5, -0.8, 1.7, 0.30),
        (-18.2, 0.8, 0.8, 0.30),
        (25.5, -9.0, 1.6, 0.25),
        (28.0, -13.0, 1.9, 0.25),
        (-29.0, -8.0, 1.8, 0.25),
        (34.0, -50.0, 2.2, 0.0),
        (41.5, -54.0, 2.6, 0.0),
        (-41.0, -25.0, 1.9, 0.1),
        (-44.5, -29.0, 2.2, 0.0),
    ] {
        put(terrain, &mut r, x, z, s, k);
    }
    // scree along the feet of the headlands
    for _ in 0..3200 {
        let (x, z) = (r.range(-90.0, 90.0), r.range(-62.0, 30.0));
        let q = vec2(x, z);
        let h = terrain.at(q);
        let c = terrain.cover_at(q);
        if c[1] < 0.25 || c[1] > 0.93 || h < -2.5 || h > 4.0 {
            continue;
        }
        let s = 0.26 + 1.9 * r.f().powi(3);
        put(terrain, &mut r, x, z, s, 0.3);
    }
    for (k, s) in kinds.iter().zip(&sets) {
        stage.place(Kind::Solid, &[(k.0, 24.0), (k.1, 1e9)], 4, s);
    }
}

// --- trees ---

fn framing_trees(terrain: &mut Terrain, stage: &mut Stage, plenty: Plenty) {
    let up = |t: &Terrain, x: f32, z: f32| t.at(vec2(x, z));
    // left: one heavy trunk leaning out over the path
    let g = up(terrain, -5.7, 14.0);
    let left = Grow {
        seed: 11,
        trunks: vec![
            vec![
                vec4(-5.75, g - 0.35, 14.2, 0.44),
                vec4(-5.60, g + 0.9, 14.1, 0.37),
                vec4(-5.95, g + 2.1, 13.8, 0.33),
                vec4(-5.05, g + 3.5, 13.5, 0.27),
                vec4(-3.70, g + 4.6, 13.3, 0.20),
                vec4(-2.30, g + 5.3, 13.0, 0.12),
            ],
            vec![
                vec4(-5.90, g + 2.0, 13.9, 0.26),
                vec4(-7.10, g + 3.1, 14.3, 0.22),
                vec4(-7.70, g + 4.5, 14.8, 0.17),
                vec4(-8.70, g + 5.4, 14.9, 0.11),
            ],
        ],
        pads: &[
            (vec3(-3.9, g + 6.0, 13.4), vec3(2.9, 1.30, 2.7)),
            (vec3(-1.3, g + 6.35, 12.9), vec3(2.3, 0.95, 2.2)),
            (vec3(-6.5, g + 7.0, 14.0), vec3(3.0, 1.45, 2.9)),
            (vec3(-9.3, g + 5.9, 14.8), vec3(2.8, 1.45, 2.6)),
            (vec3(-6.4, g + 5.6, 11.2), vec3(2.2, 1.00, 1.7)),
            (vec3(-5.2, g + 6.1, 17.0), vec3(2.4, 1.10, 1.9)),
        ],
        points: (1500.0 * plenty.leaves) as usize,
        step: 0.24,
        kill: 0.40,
        lift: 0.10,
        wiggle: 0.42,
        tip: 0.0075,
    };
    // right: several stems from one root, hung with ferns
    let g = up(terrain, 5.6, 12.8);
    let right = Grow {
        seed: 23,
        trunks: vec![
            vec![
                vec4(5.70, g - 0.35, 12.9, 0.40),
                vec4(5.55, g + 0.8, 12.8, 0.32),
                vec4(5.05, g + 2.2, 12.6, 0.27),
                vec4(5.15, g + 3.6, 12.3, 0.22),
                vec4(4.10, g + 4.8, 12.1, 0.16),
                vec4(3.10, g + 5.5, 12.0, 0.09),
            ],
            vec![
                vec4(5.95, g - 0.25, 12.7, 0.32),
                vec4(6.35, g + 1.3, 12.5, 0.27),
                vec4(6.25, g + 2.9, 12.0, 0.22),
                vec4(7.10, g + 4.5, 11.8, 0.16),
                vec4(7.90, g + 5.5, 11.6, 0.10),
            ],
            vec![
                vec4(5.62, g + 0.6, 12.9, 0.24),
                vec4(6.05, g + 1.9, 13.6, 0.21),
                vec4(5.75, g + 3.4, 14.3, 0.16),
                vec4(6.10, g + 4.8, 15.1, 0.11),
            ],
        ],
        pads: &[
            (vec3(3.6, g + 6.1, 12.0), vec3(2.5, 1.15, 2.4)),
            (vec3(6.1, g + 7.0, 12.8), vec3(3.0, 1.45, 2.8)),
            (vec3(8.9, g + 6.1, 11.6), vec3(2.7, 1.45, 2.5)),
            (vec3(6.2, g + 6.0, 16.0), vec3(2.5, 1.10, 2.0)),
            (vec3(1.5, g + 6.6, 12.4), vec3(1.5, 0.75, 1.6)),
        ],
        points: (1350.0 * plenty.leaves) as usize,
        step: 0.24,
        kill: 0.40,
        lift: 0.08,
        wiggle: 0.45,
        tip: 0.0075,
    };
    for (k, (g, limp)) in [(left, 0.30), (right, 0.30)].into_iter().enumerate() {
        let tree = Tree::grow(&g);
        let mut wood = Mesh::default();
        tree.wood(&mut wood, 1.0, 0.0085, limp, 0.55);
        let fol = Foliage {
            thick: 0.020,
            at_tip: 3.1,
            along: 0.55,
            keep: 1.0,
            size: 0.64,
            rosette: 0.8,
            faces: &[layer::ROSETTE],
            sprays: &[layer::SPRAY],
            rise: 0.05,
            droop: 0.22,
            rows: 2,
            limp,
            through: 0.95,
            mass: 0.0,
        };
        // every leaf by itself while the visitor is anywhere near
        let mut leaves = Mesh::default();
        let own = Leafage { thick: 0.020, whorls: 7.0, along: 3.2, count: 7, len: 0.195, wide: 0.22, shape: 0.8, fine: plenty.leaves > 0.8, limp, old: 0.018 };
        tree.leafage(&mut leaves, 50 + k as u64, &own);
        tree.vines(&mut leaves, 60 + k as u64, if k == 0 { 9 } else { 15 }, (0.6, 2.3), limp, own.fine);
        // from afar: thicker twigs only, fewer and larger cards
        let (mut wood2, mut leaves2) = (Mesh::default(), Mesh::default());
        tree.wood(&mut wood2, 0.45, 0.035, limp, 0.4);
        tree.leaves(&mut leaves2, 50 + k as u64, &Foliage { keep: 0.42, size: 1.30, rows: 1, rosette: 0.7, faces: &[layer::CLUMP], sprays: &[layer::FINE], mass: 0.7, ..fol });
        let one = [Inst::new(Vec3::ZERO, 1.0, Quat::IDENTITY, WHITE, 0.2 + 0.35 * k as f32)];
        let a = [(stage.mesh(&wood), 36.0), (stage.mesh(&wood2), 1e9)];
        stage.place(Kind::Solid, &a, 4, &one);
        let (near, far) = (stage.mesh(&leaves), stage.mesh(&leaves2));
        stage.place(Kind::Blade, &[(near, 36.0)], 4, &one);
        stage.place(Kind::Leaf, &[(NOTHING, 36.0), (far, 1e9)], 4, &one);
        for t in &g.trunks {
            terrain.posts.push(vec3(t[0].x, t[0].z, t[0].w * 1.15));
        }
        for (c, r) in g.pads {
            terrain.shade(vec2(c.x, c.z), r.x.max(r.z) * 1.1, 0.75);
            terrain.litter(vec2(c.x, c.z), r.x.max(r.z) * 0.9, 0.34);
        }
    }
}

struct Species {
    wood: [usize; 2],
    /// Separate leaves for trees close by, then two sets of cards.
    leaf: [usize; 3],
    tint: Vec3,
}

/// A free-standing tree about 7 m tall, wind-shorn towards +x.
fn species(stage: &mut Stage, seed: u64, plenty: Plenty) -> Species {
    let mut r = Rng::new(seed * 77 + 5);
    let h = r.range(4.6, 6.4);
    let lean = r.range(0.3, 1.3);
    let mut pads = vec![(vec3(lean, h, 0.0), vec3(2.5, 1.35, 2.4))];
    let n = 3 + r.below(3);
    for i in 0..n {
        let a = i as f32 / n as f32 * TAU + r.s() * 0.5;
        let d = r.range(1.7, 2.6);
        pads.push((vec3(lean + a.cos() * d, h - r.range(0.3, 1.5), a.sin() * d), vec3(r.range(1.5, 2.1), r.range(0.85, 1.25), r.range(1.5, 2.1))));
    }
    // lower boughs, so the crown is deep rather than a parasol
    for _ in 0..2 + seed as usize % 2 {
        let a = r.f() * TAU;
        pads.push((vec3(lean * 0.6 + a.cos() * 1.5, h * r.range(0.50, 0.68), a.sin() * 1.5), vec3(r.range(1.2, 1.7), r.range(0.75, 1.0), r.range(1.2, 1.7))));
    }
    let g = Grow {
        seed: seed + 100,
        trunks: vec![vec![
            vec4(0.0, -0.5, 0.0, 0.30),
            vec4(lean * 0.05 + r.s() * 0.12, 1.1, r.s() * 0.15, 0.23),
            vec4(lean * 0.45, h * 0.48, r.s() * 0.3, 0.18),
            vec4(lean * 0.8, h * 0.80, r.s() * 0.3, 0.11),
        ]],
        pads: &pads,
        points: 520,
        step: 0.36,
        kill: 0.62,
        lift: 0.08,
        wiggle: 0.45,
        tip: 0.011,
    };
    let t = Tree::grow(&g);
    let limp = 0.42;
    let (mut w0, mut w1) = (Mesh::default(), Mesh::default());
    t.wood(&mut w0, 0.6, 0.018, limp, 0.45);
    t.wood(&mut w1, 0.3, 0.07, limp, 0.2);
    // each kind of tree has its own leaves
    let sets: [(&[u8], &[u8], f32, Vec3, u8); 6] = [
        (&[layer::ROSETTE], &[layer::SPRAY], 0.6, vec3(1.05, 1.05, 0.95), layer::CLUMP),
        (&[layer::SPRAY], &[layer::SPRAY, layer::FINE], 0.0, vec3(0.62, 0.82, 0.90), layer::CLUMP_FINE),
        (&[layer::FINE], &[layer::FINE, layer::FINE, layer::SPRAY], 0.0, vec3(1.32, 1.12, 0.66), layer::CLUMP_FINE),
        (&[layer::ROSETTE], &[layer::SPRAY, layer::SPRAY, layer::FINE], 0.3, vec3(0.95, 0.86, 0.78), layer::CLUMP),
        (&[layer::FINE], &[layer::FINE, layer::SPRAY], 0.0, vec3(0.80, 0.96, 0.80), layer::CLUMP_FINE),
        (&[layer::ROSETTE], &[layer::SPRAY], 0.5, vec3(1.22, 1.20, 1.05), layer::CLUMP),
    ];
    let (faces, sprays, rosette, tint, far) = sets[seed as usize % sets.len()];
    let fol = Foliage {
        thick: 0.030,
        at_tip: 2.4 * plenty.leaves.max(0.6),
        along: 0.35,
        keep: 1.0,
        size: 0.92,
        rosette,
        faces,
        sprays,
        rise: 0.10,
        droop: 0.18,
        rows: 1,
        limp,
        through: 0.85,
        mass: 0.0,
    };
    let mut l = [Mesh::default(), Mesh::default(), Mesh::default()];
    // broad leaves in whorls, or small ones along the twigs
    let own = if rosette > 0.0 {
        Leafage { thick: 0.030, whorls: 5.2, along: 1.6, count: 6, len: 0.235, wide: 0.23, shape: 0.8, fine: false, limp, old: 0.012 }
    } else {
        Leafage { thick: 0.030, whorls: 6.5, along: 4.0, count: 6, len: 0.185, wide: 0.24, shape: 0.1, fine: false, limp, old: 0.010 }
    };
    let lush = 0.55 + 0.45 * plenty.leaves;
    t.leafage(&mut l[0], seed, &Leafage { whorls: own.whorls * lush, along: own.along * lush, ..own });
    t.leaves(&mut l[1], seed, &Foliage { keep: 0.80, size: 1.12, rosette: 0.75, faces: &[far], sprays: &[layer::FINE], mass: 0.7, ..fol });
    t.leaves(&mut l[2], seed, &Foliage { size: 1.34, at_tip: 1.75, along: 0.0, rosette: 0.85, faces: &[far], sprays: &[far], mass: 1.0, ..fol });
    Species { wood: [stage.mesh(&w0), stage.mesh(&w1)], leaf: [0, 1, 2].map(|i| stage.mesh(&l[i])), tint }
}

fn forest(terrain: &mut Terrain, stage: &mut Stage, plenty: Plenty) {
    let kinds: Vec<Species> = (0..6).map(|i| species(stage, i, plenty)).collect();
    let mut sets: Vec<Vec<Inst>> = vec![vec![]; kinds.len()];
    let mut r = Rng::new(31);
    let mut spots = Spots::default();
    // keep the viewpoint, the path and the framing trees clear
    for (x, z, s) in [(-1.0, 21.5, 4.5), (0.0, 27.0, 3.0), (0.5, 33.0, 3.0), (-5.7, 14.1, 4.0), (5.7, 12.9, 4.0), (-1.0, 12.0, 6.0)] {
        spots.0.push((vec2(x, z), s));
    }
    let mut plant = |t: &mut Terrain, r: &mut Rng, p: Vec2, s: f32, face: f32| {
        let k = r.below(kinds.len());
        let tint = kinds[k].tint * r.range(0.72, 1.18) * vec3(r.range(0.84, 1.16), 1.0, r.range(0.75, 1.15));
        sets[k].push(Inst::new(t.on_ground(p.x, p.y), s, Quat::from_rotation_y(face), tint, r.f()));
        t.shade(p, 3.4 * s, 0.62);
        t.posts.push(vec3(p.x, p.y, 0.32 * s));
    };
    // chosen trees along the back of the beach, reaching for the light over the sand
    for (x, z, s) in [
        (-12.6, 14.5, 1.05),
        (-17.5, 13.0, 1.15),
        (-23.5, 12.5, 1.0),
        (12.8, 14.2, 1.1),
        (17.6, 12.0, 1.0),
        (23.0, 12.8, 1.2),
        (-7.5, 23.5, 1.15),
        (6.8, 22.8, 1.1),
    ] {
        spots.take(vec2(x, z), 1.6 * s);
        let face = std::f32::consts::FRAC_PI_2 + r.s() * 0.7;
        plant(terrain, &mut r, vec2(x, z), s, face);
    }
    for _ in 0..5200 {
        let p = vec2(r.range(-108.0, 118.0), r.range(-52.0, 118.0));
        let c = terrain.cover_at(p);
        let h = terrain.at(p);
        let n = terrain.normal(p);
        let wild = c[0] > 0.55 && c[1] < 0.3;
        let rocky = c[1] > 0.5 && h > 3.2 && n.y > 0.62;
        if !(wild || rocky) || h < 1.3 {
            continue;
        }
        // thin towards the exposed tips, dense inland
        let shelter = if rocky { smooth(3.0, 9.0, h) * 0.8 + 0.1 } else { 0.9 };
        if !r.chance(shelter) {
            continue;
        }
        let far = smooth(45.0, 100.0, p.y);
        let s = if rocky { r.range(0.50, 0.95) * mix(0.65, 1.0, smooth(3.0, 12.0, h)) } else { r.range(0.9, 1.45) };
        if !spots.take(p, 1.55 * s * mix(1.0, 1.6, far)) {
            continue;
        }
        // crowns lean away from the sea wind
        let face = -std::f32::consts::FRAC_PI_2 + r.s() * 0.9;
        plant(terrain, &mut r, p, s, face);
    }
    for (k, s) in kinds.iter().zip(&sets) {
        stage.place(Kind::Solid, &[(k.wood[0], 26.0), (k.wood[1], 130.0)], 4, s);
        stage.place(Kind::Blade, &[(k.leaf[0], 24.0)], 4, s);
        stage.place(Kind::Leaf, &[(NOTHING, 24.0), (k.leaf[1], 52.0), (k.leaf[2], 1e9)], 4, s);
    }
}

fn palms(terrain: &mut Terrain, stage: &mut Stage) {
    let mut kinds = vec![];
    for (i, (h, lean)) in [(7.6, 2.6), (9.2, 1.7), (6.2, 3.0)].into_iter().enumerate() {
        let (w0, f0, top) = palm(200 + i as u64, h, lean, true);
        let (w1, f1, _) = palm(200 + i as u64, h, lean, false);
        kinds.push(([stage.mesh(&w0), stage.mesh(&w1)], [stage.mesh(&f0), stage.mesh(&f1)], top));
    }
    let mut r = Rng::new(17);
    let mut sets: Vec<Vec<Inst>> = vec![vec![]; kinds.len()];
    // x, z, direction of lean in degrees from +x towards the sea
    for (x, z, a, s) in [
        (-10.4, 10.2, 35.0, 1.0),
        (-13.6, 9.4, 70.0, 0.92),
        (-15.0, 11.6, 110.0, 1.05),
        (10.6, 10.0, 125.0, 1.0),
        (13.4, 8.7, 95.0, 0.95),
        (15.6, 10.8, 60.0, 1.08),
        (-25.0, 9.5, 80.0, 1.0),
        (-28.5, 11.0, 50.0, 0.9),
        (-33.0, 12.0, 100.0, 1.1),
        (22.0, 8.6, 110.0, 1.0),
        (26.5, 9.8, 75.0, 1.1),
        (30.5, 9.0, 120.0, 0.9),
        (-9.0, 26.0, 60.0, 1.1),
        (10.5, 27.0, 130.0, 1.05),
    ] {
        let k = r.below(kinds.len());
        let rot = Quat::from_rotation_y((a as f32).to_radians());
        let p = terrain.on_ground(x, z);
        let tint = WHITE * r.range(0.9, 1.1);
        sets[k].push(Inst::new(p, s, rot, tint, r.f()));
        terrain.posts.push(vec3(x, z, 0.26 * s));
        let top = rot * kinds[k].2 * s;
        terrain.shade(vec2(x + top.x, z + top.z), 3.4, 0.35);
    }
    for (k, s) in kinds.iter().zip(&sets) {
        stage.place(Kind::Solid, &[(k.0[0], 30.0), (k.0[1], 1e9)], 4, s);
        stage.place(Kind::Blade, &[(k.1[0], 30.0), (k.1[1], 1e9)], 4, s);
    }
}

// --- undergrowth ---

fn undergrowth(terrain: &mut Terrain, stage: &mut Stage, plenty: Plenty) {
    let mut r = Rng::new(53);
    let mixes: [&[u8]; 5] = [
        &[layer::ROSETTE, layer::SPRAY],
        &[layer::SPRAY, layer::FINE],
        &[layer::BLOSSOM, layer::BLOSSOM, layer::ROSETTE],
        &[layer::HERB, layer::SPRAY],
        &[layer::FINE, layer::FINE, layer::DRY],
    ];
    let shrubs: Vec<[usize; 2]> = mixes
        .iter()
        .enumerate()
        .map(|(i, l)| {
            [stage.mesh(&shrub(400 + i as u64, 1.5, l, 120, 0.50)), stage.mesh(&shrub(400 + i as u64, 1.5, l, 34, 0.95))]
        })
        .collect();
    // the same bushes with every leaf modelled, for when the visitor stands beside them
    let close = Leafage { thick: 0.0, whorls: 0.0, along: 0.0, count: 7, len: 0.125, wide: 0.22, shape: 0.85, fine: false, limp: 0.0, old: 0.012 };
    let shoots = (330.0 * (0.4 + 0.6 * plenty.leaves)) as usize;
    let bushes: Vec<[usize; 2]> = [
        (close, 0.0),
        (Leafage { len: 0.105, wide: 0.25, shape: 0.1, count: 8, ..close }, 0.0),
        (Leafage { len: 0.135, ..close }, 0.55),
        (Leafage { len: 0.115, wide: 0.31, shape: 0.2, ..close }, 0.12),
        (Leafage { len: 0.090, wide: 0.17, shape: 0.0, count: 9, old: 0.06, ..close }, 0.0),
    ]
    .iter()
    .enumerate()
    .map(|(i, (l, bloom))| [true, false].map(|fine| stage.mesh(&bush(400 + i as u64, 1.5, shoots, &Leafage { fine, ..*l }, *bloom))))
    .collect();
    let ferns = [0, 1].map(|i| [stage.mesh(&fern(420 + i, 0.95, 15, 4)), stage.mesh(&fern(420 + i, 0.95, 9, 1))]);
    let taros = [0, 1, 2].map(|i| stage.mesh(&taro(430 + i, 0.85, 9 + i as usize * 2)));
    let nests = [0, 1].map(|i| stage.mesh(&nest(440 + i, 0.62, 22)));
    let tufts = [0, 1, 2].map(|i| {
        [
            stage.mesh(&tuft(450 + i, 0.72, 34, 5, 0.0042)),
            stage.mesh(&tuft(450 + i, 0.72, 13, 3, 0.0095)),
            stage.mesh(&tuft(450 + i, 0.72, 5, 2, 0.026)),
        ]
    });
    let creepers = [0, 1, 2].map(|i| stage.mesh(&creeper(460 + i, 3.6)));
    let mut s_shrub: Vec<Vec<Inst>> = vec![vec![]; shrubs.len()];
    let mut s_fern: Vec<Vec<Inst>> = vec![vec![]; 2];
    let mut s_taro: Vec<Vec<Inst>> = vec![vec![]; 3];
    let mut s_nest: Vec<Vec<Inst>> = vec![vec![]; 2];
    let mut s_tuft: Vec<Vec<Inst>> = vec![vec![]; 3];
    let mut s_creep: Vec<Vec<Inst>> = vec![vec![]; 3];

    let mut spots = Spots::default();
    for (x, z, s) in [(-1.0, 21.0, 2.4), (0.3, 26.0, 1.6), (0.4, 31.0, 1.4), (-1.4, 11.5, 2.6), (1.6, 14.5, 1.8), (0.5, 17.5, 1.6), (3.4, 13.4, 1.0)] {
        spots.0.push((vec2(x, z), s));
    }
    spots.0.push((TENT, 2.9));
    spots.0.push((TENT + vec2(1.1, 1.9), 2.3));
    spots.0.push((FIRE, 1.7));
    // placed by hand to frame the view
    for (x, z, s, k) in [
        (-7.3, 12.6, 1.1, 0usize),
        (-6.9, 15.9, 1.0, 1),
        (-4.55, 12.9, 0.72, 2),
        (6.9, 14.2, 1.0, 2),
        (4.55, 11.7, 0.62, 2),
        (7.6, 11.5, 1.1, 0),
        (9.8, 13.0, 1.3, 3),
        (-9.7, 13.3, 1.3, 2),
        (-10.8, 15.8, 1.4, 1),
        (5.2, 18.6, 0.9, 3),
        (-6.4, 18.9, 1.1, 0),
    ] {
        spots.take(vec2(x, z), 0.5 * s);
        s_shrub[k].push(Inst::new(terrain.on_ground(x, z), s, spin(&mut r), WHITE * r.range(0.9, 1.08), r.f()));
    }
    for (x, z, s, k) in [(1.75, 17.35, 1.05, 0usize), (2.55, 17.0, 1.25, 1), (3.1, 17.9, 1.4, 2), (-5.3, 18.2, 1.1, 1), (2.2, 18.1, 0.95, 2), (-3.4, 18.6, 0.85, 0)] {
        spots.take(vec2(x, z), 0.35);
        s_taro[k].push(Inst::new(terrain.on_ground(x, z), s, spin(&mut r), WHITE, r.f()));
    }
    // epiphytes on the framing trunks
    let g = terrain.at(vec2(5.6, 12.8));
    for (p, s) in [
        (vec3(5.28, g + 2.15, 12.88), 0.75),
        (vec3(6.30, g + 2.6, 12.42), 0.62),
        (vec3(4.95, g + 3.55, 12.62), 0.60),
        (vec3(6.0, g + 1.55, 13.30), 0.55),
    ] {
        s_nest[r.below(2)].push(Inst::new(p, s, spin(&mut r), WHITE, r.f()));
    }
    let g = terrain.at(vec2(-5.7, 14.0));
    for (p, s) in [(vec3(-5.65, g + 2.2, 14.10), 0.7), (vec3(-6.55, g + 2.85, 14.25), 0.6), (vec3(-4.75, g + 3.95, 13.65), 0.55)] {
        s_nest[r.below(2)].push(Inst::new(p, s, spin(&mut r), WHITE, r.f()));
    }

    // the edge of the forest and its floor
    for _ in 0..(5200.0 * plenty.cover) as usize {
        let p = vec2(r.range(-70.0, 70.0), r.range(6.0, 62.0));
        let c = terrain.cover_at(p);
        if c[0] < 0.25 || c[1] > 0.5 {
            continue;
        }
        let edge = smooth(0.95, 0.4, c[0]);
        let q = terrain.on_ground(p.x, p.y);
        let what = r.f();
        if what < 0.30 + 0.35 * edge {
            let s = r.range(0.75, 1.5);
            if spots.take(p, 0.55 * s) {
                let k = r.below(shrubs.len());
                let tint = vec3(r.range(0.88, 1.12), 1.0, r.range(0.85, 1.05)) * r.range(0.85, 1.08);
                s_shrub[k].push(Inst::new(q, s, spin(&mut r), tint, r.f()));
                terrain.shade(p, 0.8 * s, 0.35);
            }
        } else if what < 0.75 {
            if spots.take(p, 0.35) {
                let k = r.below(2);
                s_fern[k].push(Inst::new(q, r.range(0.7, 1.3), spin(&mut r), WHITE * r.range(0.85, 1.1), r.f()));
            }
        } else if what < 0.9 && spots.take(p, 0.4) {
            let k = r.below(3);
            s_taro[k].push(Inst::new(q, r.range(0.8, 1.5), spin(&mut r), WHITE * r.range(0.85, 1.05), r.f()));
        }
    }
    // scrub on the headlands
    for _ in 0..(2600.0 * plenty.cover) as usize {
        let p = vec2(r.range(-100.0, 112.0), r.range(-52.0, 60.0));
        let c = terrain.cover_at(p);
        let h = terrain.at(p);
        if c[1] < 0.5 || h < 2.4 || terrain.normal(p).y < 0.55 || !r.chance(smooth(2.0, 7.0, h) * 0.8 + 0.1) {
            continue;
        }
        let k = [0, 1, 3, 4][r.below(4)];
        let s = r.range(0.8, 1.9);
        s_shrub[k].push(Inst::new(terrain.on_ground(p.x, p.y), s, spin(&mut r), vec3(r.range(0.85, 1.1), 0.95, 0.85), r.f()));
    }
    // dune grass in drifts along the top of the beach, golden where it is driest
    for _ in 0..(5200.0 * plenty.cover) as usize {
        let p = vec2(r.range(-60.0, 60.0), r.range(5.0, 27.0));
        let s = inland(p);
        let drift = fbm2(p * 0.17, 3, 77) + 0.35 * fbm2(p * 0.6, 2, 78);
        let want = smooth(9.5, 14.0, s) * smooth(27.0, 21.0, s);
        if want * smooth(0.02, 0.30, drift) < r.f() || !spots.free(p, 0.05) {
            continue;
        }
        if terrain.cover_at(p)[1] > 0.4 {
            continue;
        }
        let k = r.below(3);
        let gold = mix(0.75, 1.15, r.f());
        s_tuft[k].push(Inst::new(terrain.on_ground(p.x, p.y), r.range(0.6, 1.25), spin(&mut r), vec3(1.05, 0.98, 0.85) * gold, r.f()));
    }
    for (x, z) in [(-2.9, 15.9), (-3.75, 15.4), (-4.7, 16.4), (-2.45, 16.7), (-3.0, 18.0), (4.3, 15.2), (3.45, 15.9), (4.9, 14.2), (-4.1, 11.9), (3.9, 11.0), (8.0, 9.9), (6.9, 9.6), (7.0, 8.6)] {
        for _ in 0..3 {
            let p = vec2(x, z) + r.disk() * 0.38;
            s_tuft[r.below(3)].push(Inst::new(terrain.on_ground(p.x, p.y), r.range(0.7, 1.15), spin(&mut r), vec3(1.1, 1.0, 0.85), r.f()));
        }
    }
    // morning glory runs down from the dunes towards the water
    for (x, z, a) in [
        (-8.5, 10.4, 60.0),
        (-7.0, 9.9, 95.0),
        (-9.5, 11.0, 80.0),
        (3.2, 10.6, 80.0),
        (4.4, 9.9, 110.0),
        (5.6, 10.2, 70.0),
        (9.0, 10.8, 100.0),
        (-17.0, 10.5, 90.0),
        (-19.5, 10.0, 70.0),
        (18.5, 9.8, 95.0),
        (20.0, 9.6, 80.0),
        (-22.0, 10.6, 100.0),
    ] {
        let k = r.below(3);
        let rot = Quat::from_rotation_y((a as f32 + r.s() * 12.0).to_radians());
        s_creep[k].push(Inst::new(terrain.on_ground(x, z), r.range(0.9, 1.25), rot, WHITE, r.f()));
    }
    // leaves that have come down under the trees
    let falls: Vec<usize> = (0..6).map(|i| stage.mesh(&fallen(470 + i, if i < 4 { 0.15 } else { 0.11 }))).collect();
    let mut s_fall: Vec<Vec<Inst>> = vec![vec![]; falls.len()];
    for _ in 0..(2600.0 * plenty.cover) as usize {
        let p = vec2(r.range(-26.0, 26.0), r.range(4.0, 24.0));
        let shade = terrain.cover_at(p)[2];
        if r.f() > 0.05 + 0.75 * shade {
            continue;
        }
        let n = terrain.normal(p);
        let tilt = Quat::from_rotation_arc(Vec3::Y, (n + r.dir() * 0.22).normalize());
        let k = r.below(falls.len());
        let tint = vec3(r.range(0.85, 1.15), r.range(0.85, 1.05), r.range(0.75, 1.0));
        s_fall[k].push(Inst::new(terrain.on_ground(p.x, p.y) + Vec3::Y * 0.008, r.range(0.6, 1.25), tilt * spin(&mut r), tint, r.f()));
    }

    for ((m, near), s) in shrubs.iter().zip(&bushes).zip(&s_shrub) {
        stage.place(Kind::Blade, &[(near[0], 4.0), (near[1], 12.0)], 3, s);
        stage.place(Kind::Leaf, &[(NOTHING, 12.0), (m[0], 20.0), (m[1], 95.0)], 3, s);
    }
    for (m, s) in ferns.iter().zip(&s_fern) {
        stage.place(Kind::Leaf, &[(m[0], 12.0), (m[1], 42.0)], 2, s);
    }
    for (m, s) in taros.iter().zip(&s_taro) {
        stage.place(Kind::Blade, &[(*m, 34.0)], 3, s);
    }
    for (m, s) in nests.iter().zip(&s_nest) {
        stage.place(Kind::Blade, &[(*m, 40.0)], 3, s);
    }
    for (m, s) in tufts.iter().zip(&s_tuft) {
        stage.place(Kind::Blade, &[(m[0], 7.0), (m[1], 19.0), (m[2], 62.0)], 2, s);
    }
    for (m, s) in creepers.iter().zip(&s_creep) {
        stage.place(Kind::Blade, &[(*m, 30.0)], 2, s);
    }
    for (m, s) in falls.iter().zip(&s_fall) {
        stage.place(Kind::Blade, &[(*m, 20.0)], 2, s);
    }
}

// --- the camp and what the sea has left ---

fn camp(terrain: &mut Terrain, stage: &mut Stage) -> (Vec3, Vec3) {
    let mut r = Rng::new(83);
    let one = |tint: Vec3| Inst::new(Vec3::ZERO, 1.0, Quat::IDENTITY, tint, 0.4);
    let turn = 0.5;
    let rot = Quat::from_rotation_y(turn);
    let local = |x: f32, z: f32| {
        let q = rot * vec3(x, 0.0, z);
        TENT + vec2(q.x, q.z)
    };
    let tent = props::tent(terrain, TENT, turn);
    stage.single(Kind::Solid, &tent.cloth, 3, one(vec3(0.42, 0.445, 0.345)));
    stage.single(Kind::Solid, &tent.wood, 3, one(vec3(0.70, 0.60, 0.50)));
    stage.single(Kind::Solid, &tent.ropes, 2, one(vec3(0.66, 0.085, 0.055)));
    stage.single(Kind::Solid, &tent.inside, 2, one(vec3(0.52, 0.36, 0.24)));
    for z in [-1.0, 0.0, 1.0] {
        let p = local(0.0, z);
        terrain.posts.push(vec3(p.x, p.y, 1.15));
    }

    // a lantern hangs just inside
    let (frame, glass) = props::lantern();
    let p = local(0.03, 0.95);
    let lamp = vec3(p.x, terrain.at(TENT) + 1.36, p.y);
    let i = Inst::new(lamp, 1.0, rot, vec3(0.10, 0.11, 0.12), 0.3);
    stage.single(Kind::Solid, &frame, 1, i);
    stage.single(Kind::Solid, &glass, 0, i);
    let mut line = Mesh::default();
    props::rope(&mut line, lamp + Vec3::Y * 0.29, lamp + Vec3::Y * 0.62, 0.0, 0.004, Look { mat: mat::ROPE, ..Default::default() });
    stage.single(Kind::Solid, &line, 0, one(vec3(0.5, 0.44, 0.34)));

    // the fire in its ring of stones
    let fire = terrain.on_ground(FIRE.x, FIRE.y);
    stage.single(Kind::Solid, &props::embers(), 2, Inst::new(fire, 1.0, Quat::IDENTITY, WHITE, 0.1));
    let stones = [0, 1, 2].map(|i| stage.mesh(&boulder(20 + i, 7)));
    let mut sets = [vec![], vec![], vec![]];
    for i in 0..12 {
        let a = i as f32 / 12.0 * TAU + r.s() * 0.09;
        let p = FIRE + vec2(a.cos(), a.sin()) * r.range(0.54, 0.62);
        let s = r.range(0.115, 0.175);
        sets[i % 3].push(Inst::new(terrain.on_ground(p.x, p.y) + Vec3::Y * 0.02, s, spin(&mut r), WHITE * r.range(0.5, 0.85), r.f()));
    }
    for (m, s) in stones.iter().zip(&sets) {
        stage.place(Kind::Solid, &[(*m, 60.0)], 2, s);
    }
    terrain.posts.push(vec3(FIRE.x, FIRE.y, 0.5));

    // seats, a box and a canister
    for (seed, x, z, len, rad, a) in [(31u64, 1.75, 12.1, 2.1, 0.17, 1.15f32), (32, -0.75, 13.15, 1.5, 0.15, 0.12)] {
        let m = props::driftwood(seed, len, rad, false, 6);
        let q = terrain.on_ground(x, z);
        stage.single(Kind::Solid, &m, 3, Inst::new(q + Vec3::Y * 0.02, 1.0, Quat::from_rotation_y(a), vec3(0.92, 0.88, 0.82), r.f()));
        let d = Quat::from_rotation_y(a) * Vec3::X * len * 0.3;
        for k in [-1.0, 0.0, 1.0] {
            terrain.posts.push(vec3(x + d.x * k, z + d.z * k, 0.2));
        }
    }
    let half = vec3(0.30, 0.20, 0.21);
    let p = local(-1.05, 2.35);
    let c = terrain.on_ground(p.x, p.y) + Vec3::Y * 0.19;
    stage.single(Kind::Solid, &props::crate_box(half), 2, Inst::new(c, 1.0, Quat::from_rotation_y(0.9), vec3(0.95, 0.86, 0.74), 0.7));
    terrain.posts.push(vec3(c.x, c.z, 0.34));
    let can = props::canister();
    let q = terrain.on_ground(-2.25, 15.75) + Vec3::Y * 0.075;
    let lie = Quat::from_rotation_y(0.7) * Quat::from_rotation_z(1.45);
    stage.single(Kind::Solid, &can, 2, Inst::new(q, 1.0, lie, vec3(0.80, 0.79, 0.74), 0.2));
    let q = c + vec3(0.62, -0.06, 0.12);
    stage.single(Kind::Solid, &can, 2, Inst::new(q, 0.95, Quat::from_rotation_y(2.2), vec3(0.78, 0.60, 0.22), 0.6));

    // a swing on the old bough, and a length of rope somebody climbed by
    let g = terrain.at(vec2(-5.7, 14.0));
    let (a, b) = (vec3(-3.62, g + 4.66, 13.28), vec3(-3.10, g + 4.92, 13.18));
    let seat = terrain.at(vec2(-3.3, 13.2)) + 0.58;
    let (ropes, wood) = props::swing(a, b, seat);
    let hemp = vec3(0.62, 0.52, 0.38);
    stage.single(Kind::Solid, &ropes, 3, one(hemp));
    stage.single(Kind::Solid, &wood, 3, one(vec3(0.95, 0.85, 0.72)));
    (fire, lamp)
}

/// Tip a log up until it lies on top of the ones below it, one end still on the sand. False if it would
/// have to hang in the air.
fn rest(log: &mut Inst, heart: &[Vec4], pile: &mut Vec<Vec4>) -> bool {
    let size = log.pos.w;
    let half = heart.last().unwrap().x * size;
    let points = |log: &Inst| -> Vec<Vec4> {
        heart.iter().map(|h| (log.pos.truncate() + log.rot * (h.truncate() * size)).extend(h.w * size)).collect()
    };
    let mut hang = 0.0;
    for _ in 0..4 {
        // how far each point is still sunk into another log
        let lying = points(log);
        let sunk = lying.iter().zip(heart).map(|(p, h)| {
            let need = pile.iter().map(|q| {
                let touch = (p.w + q.w) * 0.86;
                let off = vec2(p.x - q.x, p.z - q.z).length();
                if off < touch { q.y + (touch * touch - off * off).sqrt() - p.y } else { 0.0 }
            });
            (need.fold(0.0, f32::max), h.x * size)
        });
        let (lift, at) = sunk.fold((0.0, 0.0), |a, b| if b.0 > a.0 { b } else { a });
        if lift < 0.01 {
            break;
        }
        let arm = (at.abs() + half).max(0.1);
        let tip = (lift / arm).min(0.28);
        hang += lift - tip * arm;
        log.rot *= Quat::from_rotation_z(tip.asin() * at.signum());
        log.pos.y += tip * half + lift - tip * arm;
    }
    let fits = hang < 0.07;
    if fits {
        pile.extend(points(log));
    }
    fits
}

/// Driftwood, sticks and shells along the lines the tide has drawn.
fn washed_up(terrain: &mut Terrain, stage: &mut Stage) {
    let mut r = Rng::new(97);
    let logs = [
        (3.3, 0.150, false),
        (2.4, 0.100, false),
        (1.9, 0.075, false),
        (1.5, 0.050, false),
        (1.2, 0.034, false),
        (2.6, 0.170, true),
        (0.9, 0.022, false),
    ];
    let seeded = |i: usize| 500 + i as u64;
    let kinds: Vec<[usize; 2]> = (0..logs.len())
        .map(|i| [5, 0].map(|d| stage.mesh(&props::driftwood(seeded(i), logs[i].0, logs[i].1, logs[i].2, d))))
        .collect();
    let hearts: Vec<Vec<Vec4>> = (0..logs.len())
        .map(|i| props::heartwood(&mut Rng::new(seeded(i)), seeded(i), logs[i].0, logs[i].1, 18))
        .collect();
    let mut sets: Vec<Vec<Inst>> = vec![vec![]; kinds.len()];
    let lay = |sets: &mut Vec<Vec<Inst>>, t: &mut Terrain, r: &mut Rng, k: usize, p: Vec2, a: f32, up: f32, s: f32| {
        let n = t.normal(p);
        let rot = Quat::from_rotation_arc(Vec3::Y, n) * Quat::from_rotation_y(a) * Quat::from_rotation_z(r.s() * if up > 0.03 { 0.22 } else { 0.04 });
        let grey = r.range(0.72, 1.12);
        sets[k].push(Inst::new(t.on_ground(p.x, p.y) + Vec3::Y * up, s, rot, vec3(1.0, r.range(0.90, 0.98), r.range(0.78, 0.94)) * grey, r.f()));
        if k == 0 || k == 5 {
            t.posts.push(vec3(p.x, p.y, 0.30 * s));
        }
    };
    // heaps where storms have thrown everything together
    for (x, z, size, n) in [(9.6, 6.6, 2.5, 26), (-8.4, 8.0, 1.9, 17), (-17.5, 6.8, 2.2, 15), (23.0, 6.0, 2.8, 20), (4.2, 8.4, 1.0, 6)] {
        let mut pile: Vec<Vec4> = vec![]; // points inside the logs already lying there
        for i in 0..n {
            let o = r.disk() * vec2(size, size * 0.62);
            let k = if i < 2 { [0, 5][i] } else { 1 + r.below(6) };
            let up = 0.02 + 0.34 * r.f() * (1.0 - o.length() / size).max(0.0) * if i < 2 { 0.0 } else { 1.0 };
            let s = r.range(0.8, 1.2);
            let a = r.f() * TAU;
            lay(&mut sets, terrain, &mut r, k, vec2(x, z) + o, a, up.min(0.05), s);
            if !rest(sets[k].last_mut().unwrap(), &hearts[k], &mut pile) {
                sets[k].pop();
            }
        }
    }
    // strays, mostly parallel to the shore
    for _ in 0..420 {
        let p = vec2(r.range(-44.0, 44.0), r.range(1.0, 13.0));
        let h = terrain.at(p);
        if !(0.55..1.25).contains(&h) || terrain.cover_at(p)[1] > 0.4 || p.distance(TENT) < 3.0 || p.distance(FIRE) < 1.6 {
            continue;
        }
        if !r.chance(0.42) {
            continue;
        }
        let k = [2, 3, 4, 4, 6, 6, 6][r.below(7)];
        let (a, s) = (r.s() * 0.6, r.range(0.6, 1.1));
        lay(&mut sets, terrain, &mut r, k, p, a, 0.0, s);
    }
    for (k, x, z, a, s) in [(4usize, -1.95, 14.7, 0.5f32, 1.0f32), (3, 2.75, 15.4, 2.2, 1.0), (6, 1.1, 16.4, 0.9, 1.1), (4, -3.4, 15.0, 1.9, 0.9), (6, -0.4, 14.6, 2.6, 1.2), (2, 3.4, 12.0, 1.0, 0.9)] {
        lay(&mut sets, terrain, &mut r, k, vec2(x, z), a, 0.0, s);
    }
    for (k, s) in kinds.iter().zip(&sets) {
        stage.place(Kind::Solid, &[(k[0], 15.0), (k[1], 70.0)], 3, s);
    }

    // shells gather on the wrack lines
    let shells: Vec<usize> = (0..4).map(|i| stage.mesh(&props::shell(520 + i))).collect();
    let mut sets: Vec<Vec<Inst>> = vec![vec![]; shells.len()];
    for _ in 0..1500 {
        let p = vec2(r.range(-24.0, 26.0), r.range(1.0, 12.0));
        let h = terrain.at(p);
        let line = (-((h - 0.66) / 0.09).powi(2)).exp() + 0.5 * (-((h - 0.95) / 0.10).powi(2)).exp() + 0.05;
        if h < 0.3 || h > 1.25 || !r.chance(line * 0.8) {
            continue;
        }
        let tint = [vec3(0.86, 0.72, 0.60), vec3(0.90, 0.60, 0.50), vec3(0.62, 0.50, 0.46), vec3(0.92, 0.86, 0.78)][r.below(4)];
        let lie = Quat::from_rotation_arc(Vec3::Y, (terrain.normal(p) + r.dir() * 0.35).normalize()) * spin(&mut r);
        sets[r.below(4)].push(Inst::new(terrain.on_ground(p.x, p.y) + Vec3::Y * 0.004, r.range(0.013, 0.034), lie, tint, r.f()));
    }
    for (m, s) in shells.iter().zip(&sets) {
        stage.place(Kind::Solid, &[(*m, 15.0)], 1, s);
    }
}

/// Things that ride on the water, in the order the shaders know them: the dinghy comes first.
fn afloat(terrain: &Terrain, stage: &mut Stage) -> Vec<Body> {
    use crate::mesh::moves::AFLOAT;
    let mut r = Rng::new(61);
    let anchor = vec2(8.4, -10.2);
    let bed = terrain.at(anchor);
    let mut bodies = vec![
        Body::boxed(vec3(8.4, 0.10, -6.7), std::f32::consts::PI + 0.15, vec3(0.60, 0.26, 1.62), 0.31).moored(vec3(anchor.x, bed.max(-0.5) + 0.35, anchor.y), 2.1),
    ];
    let (paint, wood, line) = props::dinghy();
    // the mesh is drawn about its waterline, the body about its middle
    let i = |tint: Vec3| Inst::new(vec3(0.0, -0.10, 0.0), 1.0, Quat::IDENTITY, tint, 0.35).moving(AFLOAT, 0);
    let near = vec3(anchor.x, 0.0, anchor.y + 3.0);
    for (m, tint, shadow) in [(&paint, WHITE, 4), (&wood, vec3(0.95, 0.80, 0.62), 3), (&line, vec3(0.62, 0.52, 0.38), 1)] {
        let id = stage.mesh(m);
        stage.roaming(Kind::Solid, &[(id, 1e9)], shadow, 9.0, near, &[i(tint)]);
    }
    let mut nut = Mesh::default();
    nut.blob(9, &Look { mat: mat::HUSK, ..Default::default() }, |d| {
        let a = d.z.atan2(d.x);
        d * (1.0 + 0.055 * (a * 3.0).cos() * (1.0 - d.y * d.y)) * vec3(0.92, 1.18, 0.92)
    });
    for v in &mut nut.verts {
        v.uv = [v.uv[0] * 3.0, v.uv[1] * 0.7];
    }
    let nut = stage.mesh(&nut);
    for (x, z) in [(3.2, -3.2), (5.6, -1.4), (11.5, -4.4), (-4.2, -2.7), (0.8, -5.5), (13.0, -0.8), (-7.5, -3.6), (6.8, -7.0)] {
        let rad = r.range(0.105, 0.130);
        bodies.push(Body::ball(vec3(x, 0.05, z), rad, 0.70));
        let tint = vec3(1.0, r.range(0.85, 1.1), r.range(0.7, 1.0)) * r.range(0.9, 1.5);
        stage.roaming(Kind::Solid, &[(nut, 48.0)], 3, 24.0, vec3(x, 0.0, z), &[Inst::new(Vec3::ZERO, rad, Quat::IDENTITY, tint, r.f()).moving(AFLOAT, bodies.len() - 1)]);
    }
    bodies.push(Body::boxed(vec3(-9.5, 0.05, -7.0), 0.5, vec3(0.14, 0.12, 1.0), 0.62));
    let id = stage.mesh(&props::driftwood(540, 2.0, 0.13, false, 5));
    let i = Inst::new(vec3(0.0, -0.09, 0.0), 1.0, Quat::from_rotation_y(std::f32::consts::FRAC_PI_2), vec3(0.62, 0.56, 0.48), 0.8);
    stage.roaming(Kind::Solid, &[(id, 80.0)], 3, 24.0, bodies.last().unwrap().place(), &[i.moving(AFLOAT, bodies.len() - 1)]);
    bodies
}

/// Birds, leaves on the wind and islands far away.
fn horizon(stage: &mut Stage) {
    use crate::mesh::moves::{DRIFTING, FLYING};
    let mut r = Rng::new(43);
    let gull = stage.mesh(&props::gull());
    for (c, spread, n) in [(vec3(9.0, 15.0, -30.0), 16.0, 8), (vec3(46.0, 24.0, -14.0), 13.0, 5), (vec3(-34.0, 19.0, -40.0), 15.0, 4)] {
        for i in 0..n {
            let at = c + vec3(r.s() * 9.0, r.s() * 4.5, r.s() * 8.0);
            let radius = r.range(0.45, 1.0) * spread;
            let speed = r.range(6.5, 9.0) * if i % 3 == 0 { -1.0 } else { 1.0 };
            let path = Quat::from_xyzw(radius, speed, r.f() * TAU, 0.0);
            let bird = Inst::new(at, r.range(0.95, 1.15), path, WHITE, r.f()).moving(FLYING, 0);
            stage.roaming(Kind::Blade, &[(gull, 160.0)], 0, radius * 1.3 + 3.0, at, &[bird]);
        }
    }
    let leaves = [0.105, 0.085].map(|len| stage.mesh(&fallen(480 + (len * 1e3) as u64, len)));
    for m in &leaves {
        let list: Vec<Inst> = (0..26)
            .map(|_| {
                let p = vec3(r.range(-10.0, 9.0), r.range(5.2, 8.2), r.range(6.0, 18.5));
                Inst::new(p, r.range(0.8, 1.25), Quat::IDENTITY, WHITE, r.f()).moving(DRIFTING, 0)
            })
            .collect();
        // no shadows: specks that small, moving that fast, only smear
        stage.roaming(Kind::Blade, &[(*m, 60.0)], 0, 14.0, vec3(0.0, 4.0, 13.0), &list);
    }
    for (seed, at, half, high, turn) in [
        (3u32, vec3(-1650.0, 0.0, -4300.0), vec2(1050.0, 330.0), 330.0, 0.16f32),
        (8, vec3(900.0, 0.0, -7800.0), vec2(1500.0, 420.0), 420.0, -0.1),
        (5, vec3(-420.0, 0.0, -2500.0), vec2(95.0, 46.0), 52.0, 0.3),
    ] {
        let m = props::island(seed, half, high);
        stage.single(Kind::Solid, &m, 0, Inst::new(at, 1.0, Quat::from_rotation_y(turn), WHITE, 0.5));
    }
}

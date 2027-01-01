//! Grasses and flowers of the meadow, each in several levels of detail.

use crate::atlas::{self, BLADES, BROME, BUTTERCUP, CORNFLOWER, CRANESBILL, Cell, DAISY, HEART, LANCE, LOBED, OAT, UMBEL, WEED};
use crate::mesh::*;
use crate::noise::{Rng, mix, smooth};
use crate::props::pebble;
use crate::stage::Stage;
use glam::{Quat, Vec3, vec3};
use std::f32::consts::{PI, TAU};

/// Meshes by number in the [`Stage`], a list where there are several alike.
#[derive(Default, Debug, Clone)]
pub struct Plants {
    /// Grass by how tall it is (short, middling, tall) and by how far it is seen: nearby in several forms, then wide tufts
    /// that stand for more and more of it.
    pub grass: [[Vec<u16>; 3]; 3],
    pub oats: Vec<u16>,
    pub brome: Vec<u16>,
    pub weeds: Vec<u16>,
    pub poppies: Vec<u16>,
    pub daisies: Vec<u16>,
    pub umbels: Vec<u16>,
    pub cornflowers: Vec<u16>,
    pub buttercups: Vec<u16>,
    pub wheat: [Vec<u16>; 3],
    /// Stones on the track and beside the water, light and dark ones.
    pub pebbles: [Vec<u16>; 2],
    /// Several flowers that stand for those of a whole patch, farther off: poppies, white ones, yellow ones, tall grasses.
    pub bunches: [[u16; 2]; 4],
}

/// How tall the three sorts of grass are at scale 1, in metres.
pub const TALL: [f32; 3] = [0.13, 0.36, 0.62];

const G: Look = Look { ao: 1.0, sway: 0.0, phase: 0.0, layer: 0 };

/// Points along something that grows from `foot` towards `yaw`, first leaning by `lean` and then bending over by `curl`.
fn arc(foot: Vec3, yaw: f32, lean: f32, curl: f32, long: f32, half: f32, n: usize, shape: impl Fn(f32) -> f32) -> Vec<Rib> {
    let out = vec3(yaw.sin(), 0.0, -yaw.cos());
    let mut at = foot;
    let mut ribs = vec![];
    for i in 0..=n {
        let t = i as f32 / n as f32;
        ribs.push(Rib { at, half: half * shape(t), t });
        let a = lean + curl * ((i as f32 + 0.5) / n as f32).powf(1.4);
        at += (out * a.sin() + Vec3::Y * a.cos()) * (long / n as f32);
    }
    ribs
}

/// Outline of a blade of grass.
fn blade(t: f32) -> f32 {
    if t >= 0.999 { 0.0 } else { mix(0.62, 1.0, smooth(0.0, 0.25, t)) * (1.0 - t.powf(2.6)).powf(0.8) }
}

struct Tuft {
    blades: usize,
    pieces: usize,
    tall: f32,
    /// How far from the middle blades stand.
    wide: f32,
    /// Half the width of a blade.
    half: f32,
    lean: f32,
    curl: f32,
}

/// The first `keep` blades of a tuft, so that a coarser one is part of a finer one.
fn tuft(seed: u32, t: &Tuft, keep: usize, pieces: usize, fatter: f32) -> Mesh {
    let mut m = Mesh::default();
    for k in 0..keep.min(t.blades) {
        let mut r = Rng::new((seed * 1000 + k as u32) as u64);
        let yaw = (k as f32 * 0.618 + r.f() * 0.25) * TAU;
        let out = r.f().sqrt();
        let foot = vec3(yaw.sin(), 0.0, -yaw.cos()) * out * t.wide;
        let long = t.tall * r.range(0.55, 1.12);
        let lean = t.lean * (0.25 + out) * r.range(0.5, 1.3);
        let curl = t.curl * r.range(0.25, 1.5);
        let half = t.half * r.range(0.7, 1.3) * fatter;
        let face_turn = yaw + r.range(-0.6, 0.6);
        let ribs = arc(foot, yaw + r.range(-0.5, 0.5), lean, curl, long, half, pieces.min(t.pieces), blade);
        let face = vec3(-face_turn.sin(), 0.55, face_turn.cos()).normalize();
        let cell = BLADES[[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 13, 15][r.below(14)]];
        let phase = r.f();
        m.blade(&ribs, face, cell, |s| Look { ao: mix(0.30, 1.0, smooth(0.0, 0.75, s)), sway: s.powf(1.5), phase, layer: 0 });
    }
    m
}

fn stalk(m: &mut Mesh, ribs: &[Rib], phase: f32, tall: f32) {
    m.stem(ribs, BLADES[6], |t| {
        let h = ribs[(t * (ribs.len() - 1) as f32).round() as usize].at.y / tall;
        Look { ao: mix(0.4, 1.0, smooth(0.0, 0.5, h)), sway: h.max(0.0).powf(1.5), phase, ..G }
    });
}

fn seeds(r: &mut Rng, cells: &[Cell], stems: usize, tall: f32, size: f32, fine: usize) -> Mesh {
    let mut m = Mesh::default();
    for k in 0..stems {
        let yaw = (k as f32 / stems as f32 + r.f() * 0.2) * TAU;
        let long = tall * r.range(0.72, 1.08);
        let foot = vec3(yaw.sin(), 0.0, -yaw.cos()) * 0.035;
        let ribs = arc(foot, yaw, r.range(0.02, 0.16), r.range(0.10, 0.55), long, 0.0011, [4, 2, 1][fine], |t| 1.0 - 0.5 * t);
        let phase = r.f();
        let top = *ribs.last().unwrap();
        let before = ribs[ribs.len() - 2];
        stalk(&mut m, &ribs, phase, tall);
        let dir = (top.at - before.at).normalize();
        let cell = cells[r.below(cells.len())];
        let h = size * r.range(0.8, 1.2);
        let w = h * cell.0[2] as f32 / cell.0[3] as f32;
        let turn = r.f() * PI;
        for c in 0..if fine == 0 { 2 } else { 1 } {
            let a = turn + c as f32 * PI * 0.5;
            let side = Quat::from_rotation_arc(Vec3::Y, dir) * vec3(a.cos(), 0.0, a.sin());
            // the panicle starts some way down the stem
            m.leaf(cell, top.at - dir * h * 0.12, dir * h, side * w, 0.35, 0.0, if fine == 0 { 2 } else { 1 }, |_| Look {
                ao: 1.0,
                sway: 1.0,
                phase,
                ..G
            });
        }
    }
    m
}

/// A cup of four petals, or fewer pieces from afar. `open`: 0 half closed, 1 wide open.
fn poppy(m: &mut Mesh, r: &mut Rng, at: Vec3, face: Vec3, size: f32, open: f32, phase: f32, fine: usize) {
    let q = Quat::from_rotation_arc(Vec3::Y, face.normalize()) * Quat::from_rotation_y(r.f() * TAU);
    let l = Look { ao: 1.0, sway: 1.0, phase, layer: PETAL };
    let n = if fine >= 2 { 2 } else { 4 };
    for k in 0..n {
        let a = k as f32 / n as f32 * TAU + r.range(-0.15, 0.15);
        let rise = mix(1.25, 0.42, open) + if k % 2 == 0 { 0.0 } else { 0.16 };
        let out = vec3(a.sin(), 0.0, -a.cos());
        let up = q * (out * rise.cos() + Vec3::Y * rise.sin()) * size;
        let right = q * vec3(a.cos(), 0.0, a.sin()) * size * if n == 2 { 1.9 } else { 1.18 };
        let cell = atlas::PETAL[r.below(atlas::PETAL.len())];
        m.leaf(cell, at, up, right, r.range(0.05, 0.55), if fine == 0 { 0.30 } else { 0.0 }, [3, 1, 1][fine.min(2)], |t| Look {
            ao: mix(0.55, 1.0, t),
            ..l
        });
    }
    if fine == 0 {
        m.disc(HEART[0], at + q * Vec3::Y * size * 0.16, face, size * 0.24, -0.15, 6, l);
    }
}
/// Leaves round the foot of a plant.
fn rosette(m: &mut Mesh, r: &mut Rng, cells: &[Cell], n: usize, size: f32, rise: f32, fine: usize) {
    for k in 0..n {
        let yaw = (k as f32 * 0.618 + r.f() * 0.2) * TAU;
        let cell = cells[r.below(cells.len())];
        let long = size * r.range(0.65, 1.15);
        let up = rise * r.range(0.7, 1.2);
        let out = vec3(yaw.sin(), 0.0, -yaw.cos());
        let dir = out * up.cos() + Vec3::Y * up.sin();
        let right = vec3(yaw.cos(), 0.0, yaw.sin()) * long * cell.0[2] as f32 / cell.0[3] as f32;
        let phase = r.f();
        let pieces = [3, 2, 1][fine.min(2)];
        m.leaf(cell, out * 0.01, dir * long, right, r.range(0.5, 1.2), if fine == 0 { 0.22 } else { 0.0 }, pieces, |t| Look {
            ao: mix(0.45, 0.95, t),
            sway: 0.35 * t * t,
            phase,
            ..G
        });
    }
}

fn poppy_plant(seed: u64, fine: usize) -> Mesh {
    let mut r = Rng::new(seed);
    let mut m = Mesh::default();
    rosette(&mut m, &mut r, LOBED, if fine == 0 { 5 } else { 3 }, 0.13, 0.7, fine);
    let tall = 0.52;
    let heads = 1 + r.below(2);
    for k in 0..heads {
        let yaw = r.f() * TAU;
        let long = tall * if k == 0 { 1.0 } else { r.range(0.6, 0.85) };
        let ribs = arc(Vec3::ZERO, yaw, r.range(0.03, 0.22), r.range(0.0, 0.35), long, 0.0013, [6, 3, 1][fine.min(2)], |_| 1.0);
        let phase = r.f();
        stalk(&mut m, &ribs, phase, tall);
        let top = ribs.last().unwrap().at;
        let lean = r.range(0.15, 0.75);
        let a = r.f() * TAU;
        let face = vec3(a.sin() * lean, 1.0, a.cos() * lean);
        let (size, open) = (r.range(0.036, 0.046), r.range(0.25, 1.0));
        poppy(&mut m, &mut r, top, face, size, open, phase, fine);
    }
    // a bud that still hangs its head
    if fine < 2 && r.f() < 0.7 {
        let yaw = r.f() * TAU;
        let ribs = arc(Vec3::ZERO, yaw, 0.12, 0.1, tall * r.range(0.6, 0.9), 0.0012, [4, 2][fine.min(1)], |_| 1.0);
        let phase = r.f();
        stalk(&mut m, &ribs, phase, tall);
        let top = ribs.last().unwrap().at;
        let down = arc(top, yaw, 1.7, 1.2, 0.045, 0.0011, 2, |_| 1.0);
        stalk(&mut m, &down, phase, tall);
        let tip = down.last().unwrap().at;
        let bud = [(0.0, 0.0030), (0.35, 0.0068), (0.7, 0.0060), (1.0, 0.0012)];
        let ribs: Vec<Rib> = bud.iter().map(|(t, half)| Rib { at: tip - Vec3::Y * 0.022 * *t, half: *half, t: *t }).collect();
        m.stem(&ribs, BLADES[1], |_| Look { sway: 0.8, phase, ..G });
    }
    m
}

/// Flowers on thin stems from one foot. `flower` sets one on its stem's end.
#[allow(clippy::too_many_arguments)]
fn posy(
    r: &mut Rng,
    stems: usize,
    tall: f32,
    leaves: &[Cell],
    leaf: f32,
    fine: usize,
    half: f32,
    mut flower: impl FnMut(&mut Mesh, &mut Rng, Vec3, Vec3, f32),
) -> Mesh {
    let mut m = Mesh::default();
    if fine < 2 {
        rosette(&mut m, r, leaves, if fine == 0 { 6 } else { 3 }, leaf, 0.75, fine);
    }
    for k in 0..stems {
        let yaw = (k as f32 / stems as f32 + r.f() * 0.25) * TAU;
        let ribs = arc(
            Vec3::ZERO,
            yaw,
            r.range(0.05, 0.30),
            r.range(-0.1, 0.35),
            tall * r.range(0.65, 1.05),
            half,
            [5, 2, 1][fine.min(2)],
            |_| 1.0,
        );
        let phase = r.f();
        stalk(&mut m, &ribs, phase, tall);
        // a small leaf or two on the stem
        if fine == 0 {
            for t in [2, 3] {
                let a = r.f() * TAU;
                let cell = leaves[r.below(leaves.len())];
                let long = leaf * 0.42;
                let dir = vec3(a.sin() * 0.8, 0.6, -a.cos() * 0.8);
                let right = vec3(a.cos(), 0.0, a.sin()) * long * cell.0[2] as f32 / cell.0[3] as f32;
                m.leaf(cell, ribs[t].at, dir * long, right, 0.6, 0.0, 1, |_| Look { ao: 0.9, sway: 0.4, phase, ..G });
            }
        }
        let lean = r.range(0.05, 0.6);
        let a = r.f() * TAU;
        flower(&mut m, r, ribs.last().unwrap().at, vec3(a.sin() * lean, 1.0, a.cos() * lean), phase);
    }
    m
}

fn umbel(m: &mut Mesh, r: &mut Rng, at: Vec3, face: Vec3, size: f32, phase: f32, fine: usize) {
    let q = Quat::from_rotation_arc(Vec3::Y, face.normalize());
    let l = Look { ao: 1.0, sway: 1.0, phase, layer: PETAL };
    if fine > 0 {
        m.disc(UMBEL[r.below(3)], at + q * Vec3::Y * size * 0.5, face, size, -0.22, if fine == 1 { 6 } else { 4 }, l);
        return;
    }
    // rays that carry smaller umbels like an umbrella
    let n = 14;
    for k in 0..n {
        let out = ((k as f32 + 0.4) / n as f32).sqrt();
        let a = k as f32 * 2.39996 + r.s() * 0.2;
        let way = vec3(a.cos() * out, 0.98 - 0.42 * out * out, a.sin() * out);
        let tip = at + q * way * size;
        let ribs = [Rib { at, half: 0.0005, t: 0.4 }, Rib { at: tip, half: 0.0004, t: 0.8 }];
        m.stem(&ribs, BLADES[6], |_| Look { layer: 0, ..l });
        let up = q * vec3(way.x * 0.7, 1.0, way.z * 0.7);
        m.disc(UMBEL[r.below(3)], tip, up, size * r.range(0.22, 0.30), -0.35, 5, Look { ao: r.range(0.75, 1.0), ..l });
    }
}

/// `fine`: 0 to 3, the finest first. `fat`: how much wider stems are than in nature.
fn wheat(seed: u64, stems: usize, wide: f32, fine: usize, fat: f32) -> Mesh {
    let mut r = Rng::new(seed);
    let mut m = Mesh::default();
    let tall = 0.74;
    for k in 0..stems {
        let yaw = (k as f32 * 0.618 + r.f() * 0.3) * TAU;
        let foot = vec3(yaw.sin(), 0.0, -yaw.cos()) * r.f().sqrt() * wide;
        let phase = r.f();
        let ribs = arc(
            foot,
            r.f() * TAU,
            r.range(0.0, 0.10),
            r.range(0.05, 0.4),
            tall * r.range(0.86, 1.06),
            0.0016 * fat,
            [3, 1, 1, 1][fine],
            |_| 1.0,
        );
        let shade = |h: f32| Look { ao: mix(0.25, 1.0, smooth(0.15, 0.95, h / tall)), sway: (h / tall).max(0.0).powf(1.5), phase, ..G };
        if fine < 2 {
            m.stem(&ribs, BLADES[7], |t| shade(t * tall));
        } else {
            // it ends in a point where nobody sees it
            m.stem(&[ribs[1], Rib { half: 0.0, ..ribs[0] }], BLADES[7], |t| shade(t * tall));
        }
        let top = ribs.last().unwrap().at;
        let dir = (top - ribs[ribs.len() - 2].at).normalize();
        let long = r.range(0.075, 0.105);
        // the ear, a little knobbly
        let outline: &[(f32, f32)] = match fine {
            0 => &[(0.0, 0.0030), (0.2, 0.0066), (0.55, 0.0070), (0.85, 0.0048), (1.0, 0.0)],
            1 | 2 => &[(0.0, 0.004), (0.5, 0.007), (1.0, 0.0)],
            _ => &[(0.0, 0.007), (1.0, 0.0)],
        };
        let ear: Vec<Rib> =
            outline.iter().map(|(t, h)| Rib { at: top + dir * long * *t, half: h * mix(1.0, fat, 0.8), t: 0.1 + 0.8 * t }).collect();
        m.stem(&ear, BLADES[7], |_| shade(tall));
        // beards
        for j in 0..[8, 2, 0, 0][fine] {
            let a = j as f32 * 2.4;
            let side = Quat::from_rotation_arc(Vec3::Y, dir) * vec3(a.cos(), 0.0, a.sin());
            let from = top + dir * long * r.range(0.25, 0.95);
            let to = from + (dir * 0.95 + side * 0.32) * r.range(0.05, 0.08);
            m.stem(&[Rib { at: from, half: 0.0005 * fat, t: 0.5 }, Rib { at: to, half: 0.0, t: 1.0 }], BLADES[7], |_| shade(tall));
        }
        // dry leaves that hang down
        if fine < 2 && r.f() < [0.9, 0.5][fine] {
            let at = ribs[ribs.len() / 2].at;
            let leaf = arc(at, r.f() * TAU, 0.6, 1.6, 0.20, 0.0045 * fat.sqrt(), [4, 2][fine], blade);
            let a = r.f() * TAU;
            m.blade(&leaf, vec3(a.sin(), 0.7, a.cos()).normalize(), BLADES[11], |_| shade(tall * 0.6));
        }
    }
    m
}

/// `size`, `half`: of a clump that stands for many plants.
fn bunch(seed: u64, n: usize, wide: f32, tall: f32, mut one: impl FnMut(&mut Mesh, &mut Rng, Vec3, f32)) -> Mesh {
    let mut r = Rng::new(seed);
    let mut m = Mesh::default();
    for k in 0..n {
        let a = k as f32 * 2.4 + r.f();
        let at = vec3(a.cos(), 0.0, a.sin()) * ((k as f32 + 0.5) / n as f32).sqrt() * wide + Vec3::Y * tall * r.range(0.7, 1.05);
        let phase = r.f();
        one(&mut m, &mut r, at, phase);
    }
    m
}

pub fn grow(stage: &mut Stage) -> Plants {
    let mut p = Plants::default();
    let sorts = [
        Tuft { blades: 34, pieces: 2, tall: TALL[0], wide: 0.110, half: 0.0024, lean: 0.55, curl: 0.9 },
        Tuft { blades: 20, pieces: 5, tall: TALL[1], wide: 0.075, half: 0.0021, lean: 0.42, curl: 1.15 },
        Tuft { blades: 18, pieces: 6, tall: TALL[2], wide: 0.080, half: 0.0026, lean: 0.30, curl: 1.25 },
    ];
    for (k, t) in sorts.iter().enumerate() {
        stage.name = "grass";
        let s = 40 * k as u32;
        for v in 0..4 {
            let near = tuft(s + v, t, t.blades, t.pieces, 1.0);
            let mid = tuft(s + v, t, t.blades * 2 / 3, (t.pieces / 2).max(2), 1.35);
            let [far, farther] = [2, 1].map(|pieces| tuft(s + v, t, t.blades / 2, pieces, 1.8));
            p.grass[k][0].push(stage.kind(vec![(near, 5.0), (mid, 13.0), (far, 20.0), (farther, 1e9)]));
        }
        stage.name = "grass farther off";
        for v in 0..3 {
            let wide = Tuft { blades: 15, wide: 0.30, half: t.half * 2.6, ..*t };
            let a = tuft(s + 10 + v, &wide, 15, 2, 1.0);
            let b = tuft(s + 10 + v, &wide, 10, 1, 1.6);
            p.grass[k][1].push(stage.kind(vec![(a, 34.0), (b, 1e9)]));
        }
        stage.name = "grass far off";
        for v in 0..3 {
            let broad = Tuft { blades: 9, wide: 0.75, half: t.half * 9.0, ..*t };
            p.grass[k][2].push(stage.kind(vec![(tuft(s + 20 + v, &broad, 9, 1, 1.0), 1e9)]));
        }
    }
    let far = [4.5, 12.0, 1e9];
    stage.name = "pebbles";
    for (k, layer) in [(0, 0), (1, 5)] {
        p.pebbles[k] = (0..5)
            .map(|v| stage.kind(vec![(pebble(950 + v, 2, layer), 3.0), (pebble(950 + v, 1, layer), 9.0), (pebble(950 + v, 0, layer), 1e9)]))
            .collect();
    }
    for s in 0..4u64 {
        stage.name = "flowers and tall grasses";
        let mut three = |make: &mut dyn FnMut(usize) -> Mesh| stage.kind((0..3).map(|f| (make(f), far[f])).collect());
        p.oats.push(three(&mut |f| seeds(&mut Rng::new(700 + s), OAT, 4, 0.72, 0.21, f)));
        p.brome.push(three(&mut |f| seeds(&mut Rng::new(720 + s), BROME, 4, 0.55, 0.17, f)));
        p.weeds.push(three(&mut |f| {
            let mut m = Mesh::default();
            let mut r = Rng::new(740 + s);
            let (cells, size, rise) = [(WEED, 0.17, 0.9), (LANCE, 0.20, 1.1), (LOBED, 0.16, 0.6), (CRANESBILL, 0.10, 0.9)][s as usize];
            rosette(&mut m, &mut r, cells, [9, 6, 4][f], size, rise, f);
            m
        }));
        p.poppies.push(three(&mut |f| poppy_plant(760 + s, f)));
        p.daisies.push(three(&mut |f| {
            posy(&mut Rng::new(780 + s), 4, 0.40, WEED, 0.09, f, 0.0009, |m, r, at, face, phase| {
                let l = Look { sway: 1.0, phase, layer: PETAL, ..G };
                m.disc(DAISY[r.below(6)], at, face, r.range(0.018, 0.026), 0.08, [8, 4, 4][f], l);
            })
        }));
        p.umbels.push(three(&mut |f| {
            posy(&mut Rng::new(800 + s), 3, 0.78, CRANESBILL, 0.15, f, 0.0018, |m, r, at, face, phase| {
                let size = r.range(0.034, 0.060);
                umbel(m, r, at, vec3(face.x * 0.4, 1.0, face.z * 0.4), size, phase, f);
            })
        }));
        p.cornflowers.push(three(&mut |f| {
            posy(&mut Rng::new(820 + s), 3, 0.50, LANCE, 0.10, f, 0.0010, |m, r, at, face, phase| {
                let l = Look { sway: 1.0, phase, layer: PETAL, ..G };
                m.disc(CORNFLOWER[r.below(2)], at, face, r.range(0.018, 0.023), 0.35, [7, 4, 4][f], l);
            })
        }));
        p.buttercups.push(three(&mut |f| {
            posy(&mut Rng::new(840 + s), 5, 0.30, CRANESBILL, 0.07, f, 0.0008, |m, r, at, face, phase| {
                let l = Look { sway: 1.0, phase, layer: PETAL, ..G };
                m.disc(BUTTERCUP[r.below(2)], at, face, r.range(0.010, 0.0135), 0.45, [6, 4, 4][f], l);
            })
        }));
        stage.name = "wheat";
        p.wheat[0].push(stage.kind(vec![
            (wheat(860 + s, 6, 0.10, 0, 1.0), 5.0),
            (wheat(860 + s, 6, 0.10, 1, 1.9), 8.5),
            (wheat(860 + s, 6, 0.10, 2, 2.3), 17.0),
            (wheat(860 + s, 6, 0.10, 3, 3.2), 1e9),
        ]));
        stage.name = "wheat farther off";
        p.wheat[1].push(stage.kind(vec![(wheat(870 + s, 10, 0.33, 1, 1.9), 22.0), (wheat(870 + s, 10, 0.33, 3, 4.5), 1e9)]));
        stage.name = "wheat far off";
        p.wheat[2].push(stage.kind(vec![(wheat(880 + s, 9, 0.80, 3, 4.5), 1e9)]));
    }
    // farther off a few larger flowers stand for many
    stage.name = "bunches of flowers";
    for (k, (n, wide, size)) in [(7, 0.55, 0.075), (6, 1.1, 0.16)].into_iter().enumerate() {
        let red = bunch(900 + k as u64, n, wide, 0.55, |m, r, at, phase| {
            let face = vec3(r.range(-0.7, 0.7), 1.0, r.range(-0.7, 0.7));
            let size = size * r.range(0.7, 1.1);
            poppy(m, r, at, face, size, 0.7, phase, 2);
        });
        let flat = |cells: &'static [Cell], size: f32, tall: f32, seed: u64| {
            bunch(seed + k as u64, n, wide, tall, |m, r, at, phase| {
                let l = Look { sway: 1.0, phase, layer: PETAL, ..G };
                let face = vec3(r.range(-0.6, 0.6), 1.0, r.range(-0.6, 0.6));
                m.disc(cells[r.below(cells.len())], at, face, size * r.range(0.7, 1.1), 0.1, 4, l);
            })
        };
        let white = flat(UMBEL, size * 0.85, 0.62, 910);
        let yellow = flat(BUTTERCUP, size * 0.55, 0.32, 920);
        let mut r = Rng::new(930 + k as u64);
        let tall = seeds(&mut r, OAT, n, 0.72, 0.24, 2);
        for (j, m) in [red, white, yellow, tall].into_iter().enumerate() {
            p.bunches[j][k] = stage.kind(vec![(m, 1e9)]);
        }
    }
    p
}

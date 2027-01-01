//! Scanned rocks: where they lie, and what stands on the rock wall.

use crate::cliff::{PARTS, Wall};
use crate::land::{self, LIP, LIP_WIDE, Land, POOL, POOL_R};
use crate::mesh::{Copy, Look, Mesh, Part, Vertex, whole};
use crate::noise::{Rng, fbm2, mix, smooth};
use crate::plants::Plants;
use crate::stage::Stage;
use crate::trees::Trees;
use glam::{Vec2, Vec3, vec2, vec3};

/// Made by tools/rocks.mjs from scans; its layout is described there.
static SCANS: &[u8] = include_bytes!("../../assets/rocks.bin");

pub struct Rocks {
    /// Two pieces of a wall and six boulders.
    faces: Vec<u16>,
    boulders: Vec<u16>,
}

fn read() -> Vec<Mesh> {
    let mut at = 0;
    let mut take = |n: usize| {
        at += n;
        &SCANS[at - n..at]
    };
    let int = |b: &[u8]| u32::from_le_bytes(b.try_into().unwrap()) as usize;
    let float = |b: &[u8]| f32::from_le_bytes(b.try_into().unwrap());
    let short = |b: &[u8], k: usize| u16::from_le_bytes([b[k], b[k + 1]]) as f32 / 65535.0;
    let count = int(take(4));
    (0..count)
        .map(|k| {
            let (nv, ni) = (int(take(4)), int(take(4)));
            let six: [f32; 6] = std::array::from_fn(|_| float(take(4)));
            let (lo, size) = (vec3(six[0], six[1], six[2]), vec3(six[3], six[4], six[5]));
            let mut m = Mesh::default();
            let layer = [12, 13, 14][(k / 3).min(2)];
            for v in take(nv * 16).chunks_exact(16) {
                let p = lo + size * vec3(short(v, 0), short(v, 2), short(v, 4));
                let n = vec3(v[8] as i8 as f32, v[9] as i8 as f32, v[10] as i8 as f32);
                m.put(p, n, 0.0, whole(vec2(short(v, 12), short(v, 14))), Look { ao: 1.0, sway: 0.0, phase: 0.0, layer });
            }
            let part = &mut m.idx[Part::Solid as usize];
            part.extend(take((ni * 2).next_multiple_of(4)).chunks_exact(2).take(ni).map(|b| u16::from_le_bytes([b[0], b[1]]) as u32));
            m
        })
        .collect()
}

/// The scan of a wall is a sheet, which shows from behind as well.
fn both_sides(m: &Mesh) -> Mesh {
    let mut m = m.clone();
    let n = m.verts.len() as u32;
    let back: Vec<Vertex> = m.verts.iter().map(|v| Vertex { nrm: v.nrm.map(|c| c.saturating_neg()), ..*v }).collect();
    m.verts.extend(back);
    let part = &mut m.idx[Part::Solid as usize];
    let turned: Vec<u32> = part.chunks_exact(3).flat_map(|t| [t[0] + n, t[2] + n, t[1] + n]).collect();
    part.extend(turned);
    m
}

impl Rocks {
    pub fn new(stage: &mut Stage) -> Self {
        stage.name = "rocks";
        let mut all = read().into_iter();
        let mut next = |n: usize| all.by_ref().take(n).collect::<Vec<_>>();
        let faces = (0..2).map(|_| stage.kind(next(3).iter().map(both_sides).zip([22.0, 60.0, 1e9]).collect())).collect();
        let boulders = (0..6)
            .map(|_| {
                let mut all = next(3);
                let (far, farther) = (all[2].coarse(7.0), all[2].coarse(4.0));
                all.extend([far, farther, Mesh::default()]);
                stage.kind(all.into_iter().zip([4.0, 11.0, 34.0, 110.0, 520.0, 1e9]).collect())
            })
            .collect();
        Self { faces, boulders }
    }

    /// Boulders and slabs on the ground, and pieces of rock, bushes and grass on the wall.
    pub fn place(&self, land: &Land, wall: &Wall, trees: &Trees, plants: &Plants) -> Vec<(u16, Copy)> {
        let mut out = vec![];
        let mut stones = vec![];
        let mut r = Rng::new(77);
        let grey = |r: &mut Rng, k: f32| vec3(1.0, r.range(0.95, 1.0), r.range(0.86, 0.98)) * r.range(0.75, 1.15) * k;
        let mut lay = |r: &mut Rng, kind: u16, p: Vec2, scale: f32, deep: f32| {
            let tint = grey(r, 0.9);
            let c = Copy {
                pos: land.at(p) - Vec3::Y * deep * scale,
                yaw: r.f() * 6.28,
                lean: vec2(r.s(), r.s()) * 0.22,
                scale,
                stretch: r.range(0.8, 1.15),
                tint,
                give: 0.0,
                ..Default::default()
            };
            out.push((kind, c));
        };
        let any = |list: &[u16], r: &mut Rng| list[r.below(list.len())];
        // round the pool, thick where the water falls
        for _ in 0..150 {
            let a = r.f() * 6.28;
            let d = POOL_R + mix(-6.0, 15.0, r.f() * r.f());
            let p = vec2(POOL.x, POOL.z) + vec2(a.cos(), a.sin()) * d;
            let size = mix(0.12, 0.85, r.f().powi(3)) * mix(1.0, 1.7, smooth(-0.2, -1.0, a.sin()));
            if land.lane(p).abs() > 3.4 + size {
                lay(&mut r, any(&self.boulders, &mut Rng::new((a * 1e6) as u64)), p, size, 0.35);
            }
        }
        // on the edge that the river goes over: large ones that part it, and small ones round them
        let (edge, brink) = wall.brink();
        let mut own = Rng::new(301);
        for (at, half, _) in PARTS {
            for k in 0..6 {
                let size = [half * 1.20 + 0.75, half * 0.8 + 0.45].get(k).copied().unwrap_or_else(|| own.range(0.25, 0.8));
                let s = at + if k == 0 { 0.0 } else { own.s() * (half + 1.6) };
                let b = brink[((s / (LIP_WIDE * 0.5 + 12.0) * 0.5 + 0.5) * 128.0) as usize];
                let back = if k < 2 { (0.55 + 0.8 * k as f32) * size } else { own.range(0.2, 3.0) };
                let p = vec3(edge.x + s, edge.y + b[0] - 0.7 - if k < 2 { 0.05 } else { 0.22 } * size, edge.z + b[1] - back);
                let tint = grey(&mut own, 0.95);
                let lean = vec2(own.s(), own.s()) * 0.25;
                stones.push((
                    self.boulders[own.below(6)],
                    Copy {
                        pos: p,
                        yaw: own.f() * 6.28,
                        lean,
                        scale: size,
                        stretch: own.range(0.75, 1.1),
                        tint,
                        give: 0.0,
                        ..Default::default()
                    },
                ));
            }
        }
        // along the stream, and across it where it goes down a step
        for k in 0..900 {
            let mut t = r.f() * 7.6;
            let stair = k % 3 != 0 && t > 0.8 && t < 6.4;
            if stair {
                t = ((t * land::STEPS).floor() + r.range(0.55, 1.0)) / land::STEPS;
            }
            let (a, b) = (land::streamed(t), land::streamed(t + 0.01));
            let p = a + (b - a).normalize().perp() * r.s() * if stair { 7.5 } else { 10.5 };
            // the narrower the valley, the larger the stones in it
            let most = mix(1.25, 0.5, smooth(4.5, 7.0, t));
            let mut size = mix(0.12, most, r.f().powf(if stair { 1.7 } else { 2.8 }));
            // some stand out of the water
            if let (Some(deep), true) = (land.water(p), k % 5 < 3) {
                size = size.max((deep + r.range(0.05, 0.40)) / 0.8);
            }
            if land.lane(p).abs() > 3.4 + size {
                lay(&mut r, self.boulders[k % 6], p, size, 0.25);
            }
        }
        // fallen from the wall
        for k in 0..800 {
            let x = LIP.x + r.s() * 150.0;
            let (foot, _) = land::scarp_foot(x);
            let p = vec2(x, foot + r.f() * r.f() * 66.0 - 1.0);
            let spot = fbm2(p / 18.0, 2, 71);
            let size = mix(0.15, 1.9, r.f().powi(3));
            if spot > -0.1 && (x - LIP.x).abs() > 6.0 && land.lane(p).abs() > 3.4 + size * 1.5 {
                lay(&mut r, self.boulders[k % 6], p, size, 0.3);
            }
        }
        // slabs that come out of the grass beside the last part of the track: where, how large, which, and to where they face
        let mut slabs = vec![];
        let end = land.end();
        for (back, side, size, k) in [
            (30.0, -5.4, 0.85, 1),
            (47.0, 6.5, 0.62, 0),
            (64.0, -7.5, 1.3, 1),
            (96.0, -5.2, 0.7, 0),
            (118.0, 7.0, 0.9, 1),
            (151.0, -8.0, 1.2, 0),
            (190.0, -6.0, 0.8, 1),
            (236.0, 6.2, 0.7, 0),
            (270.0, -7.0, 1.0, 1),
        ] {
            let m = land.mark(end - back);
            let (at, dir) = (vec2(m.pos.x, m.pos.z), m.dir);
            slabs.push((at + vec2(-dir.y, dir.x) * side, size, k, at - dir * 5.0));
        }
        // and on the slope from where the whole of the fall is seen
        for (x, z, size, k) in
            [(106.6, -823.6, 0.62, 0), (109.4, -827.2, 0.95, 1), (104.0, -829.6, 0.8, 0), (101.0, -826.0, 0.45, 1), (108.0, -834.0, 1.1, 0)]
        {
            slabs.push((vec2(x, z), size, k, vec2(108.0, -816.0)));
        }
        for k in 0..110 {
            let m = land.mark(end - r.f() * 420.0);
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            let p = vec2(m.pos.x, m.pos.z) + vec2(-m.dir.y, m.dir.x) * side * r.range(3.4, 22.0);
            let size = mix(0.06, 0.45, r.f().powi(3));
            lay(&mut r, self.boulders[k % 6], p, size, 0.4);
        }

        out.extend(stones);
        for (p, scale, k, to) in slabs {
            let ahead = (to - p).normalize_or(Vec2::Y);
            let tint = grey(&mut r, 0.9);
            let c = Copy {
                pos: land.at(p) - Vec3::Y * 1.02 * scale,
                yaw: ahead.x.atan2(ahead.y) + 0.35 * r.s(),
                scale,
                stretch: r.range(0.85, 1.1),
                tint,
                give: 0.0,
                ..Default::default()
            };
            out.push((self.faces[k], c));
            // the scan of a wall is open at its back, where a boulder closes it
            let q = p - ahead * 1.0 * scale;
            let c = Copy { pos: land.at(q) - Vec3::Y * 0.55 * scale, yaw: c.yaw + 1.4, scale: 1.55 * scale, ..c };
            out.push((self.boulders[2 + k], c));
        }

        // bushes, ferns and rubble where the wall comes out of the ground
        for (p, n) in wall.foot(land) {
            let from_fall = (p.x - LIP.x).abs();
            if from_fall < LIP_WIDE * 0.5 + 4.0 || r.f() < 0.25 {
                continue;
            }
            let ahead = vec2(n.x, n.z).normalize_or(Vec2::Y);
            for _ in 0..2 {
                let q = vec2(p.x, p.z) + ahead * (0.2 + 4.5 * r.f() * r.f()) + ahead.perp() * r.s();
                let luck = r.f();
                let at = land.at(q);
                if luck < 0.30 {
                    let size = mix(0.10, 0.75, r.f().powi(2));
                    let tint = grey(&mut r, 0.9);
                    let c = Copy {
                        pos: at - Vec3::Y * 0.3 * size,
                        yaw: r.f() * 6.28,
                        lean: vec2(r.s(), r.s()) * 0.3,
                        scale: size,
                        stretch: r.range(0.8, 1.1),
                        tint,
                        give: 0.0,
                        ..Default::default()
                    };
                    out.push((self.boulders[r.below(6)], c));
                } else if luck < 0.85 {
                    let kinds = if luck < 0.36 {
                        &trees.firs
                    } else if luck < 0.42 {
                        &trees.brooms
                    } else {
                        &trees.bushes
                    };
                    let green = vec3(r.range(0.8, 1.1), 1.0, r.range(0.75, 1.0)) * r.range(0.78, 1.08);
                    let c = Copy {
                        pos: at - Vec3::Y * 0.1,
                        yaw: r.f() * 6.28,
                        scale: r.range(0.14, 0.55),
                        stretch: r.range(0.9, 1.15),
                        tint: green,
                        reach: 5,
                        ..Default::default()
                    };
                    out.push((any(kinds, &mut r), c));
                }
            }
        }

        // on the wall
        for (p, n) in wall.spots() {
            let luck = r.f();
            let from_fall = (p.x - LIP.x).abs();
            if from_fall > 112.0 || p.y < POOL.y + 3.0 {
                continue;
            }
            let yaw = n.x.atan2(n.z);
            if luck < 0.0016 && n.y.abs() < 0.4 && from_fall > LIP_WIDE * 0.5 + 5.0 {
                let scale = r.range(0.9, 2.5);
                let c = Copy {
                    pos: p - vec3(n.x, 0.0, n.z) * scale * 1.2 - Vec3::Y * scale * 1.6,
                    yaw: yaw + r.s() * 0.5,
                    lean: vec2(r.s(), r.s()) * 0.2,
                    scale,
                    stretch: r.range(0.8, 1.2),
                    tint: grey(&mut r, 0.85),
                    give: 0.0,
                    ..Default::default()
                };
                out.push((any(&self.faces, &mut r), c));
            }
            let damp = smooth(LIP_WIDE * 0.5 + 1.0, LIP_WIDE * 0.5 + 6.0, from_fall);
            if n.y > 0.52 && luck > 1.0 - 0.10 * damp {
                let green = vec3(r.range(0.8, 1.1), 1.0, r.range(0.75, 1.0)) * r.range(0.8, 1.05);
                let c = Copy {
                    pos: p - Vec3::Y * 0.10,
                    yaw: r.f() * 6.28,
                    tint: green,
                    dry: r.range(0.0, 0.35),
                    reach: 5,
                    ..Default::default()
                };
                if luck > 1.0 - 0.012 * damp {
                    let bush = if r.f() < 0.3 { any(&trees.firs, &mut r) } else { any(&trees.bushes, &mut r) };
                    out.push((bush, Copy { scale: r.range(0.18, 0.62), dry: 0.0, ..c }));
                } else {
                    // tufts that hang over the edge of the ledge
                    out.push((any(&plants.grass[2][1], &mut r), Copy { scale: r.range(0.7, 1.5), give: 0.25, reach: 4, ..c }));
                }
            }
        }
        out
    }
}

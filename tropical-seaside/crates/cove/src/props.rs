//! Things people and the sea have left on the beach: a tent, ropes, a dinghy, driftwood, a fire, shells,
//! and the birds and islands beyond.

use crate::mesh::*;
use crate::noise::*;
use crate::terrain::*;
use glam::{Quat, Vec2, Vec3, Vec4, vec2, vec3, vec4};
use std::f32::consts::{PI, TAU};

/// Give a sheet a back, a little behind its front.
fn double(m: &mut Mesh, thick: f32, ao: f32) {
    let base = m.verts.len() as u32;
    for i in 0..m.verts.len() {
        let mut v = m.verts[i];
        for k in 0..3 {
            v.pos[k] -= v.nrm[k] as f32 / 127.0 * thick;
            v.nrm[k] = -v.nrm[k];
        }
        v.nrm[3] = (v.nrm[3] as f32 * ao) as i8;
        m.verts.push(v);
    }
    for t in m.idx.clone().chunks(3) {
        m.idx.extend([t[0] + base, t[2] + base, t[1] + base]);
    }
}

/// A straight-ish stick or pole with knots. Its ends carry their radius.
fn pole(m: &mut Mesh, a: Vec4, b: Vec4, kind: u8, crook: f32, seed: u32) {
    let n = 9;
    let dir = (b - a).truncate().normalize();
    let side = dir.any_orthonormal_vector();
    let other = dir.cross(side);
    let pts: Vec<Vec4> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let w = vec2(noise2(vec2(t * 2.6, 0.3), seed), noise2(vec2(t * 2.6, 7.3), seed)) * crook * (t * (1.0 - t) * 4.0).sqrt();
            a.lerp(b, t) + (side * w.x + other * w.y).extend(0.0)
        })
        .collect();
    stick(m, &pts, kind, 9, seed);
}

/// A piece of wood along a path, ends closed.
fn stick(m: &mut Mesh, pts: &[Vec4], kind: u8, sides: usize, seed: u32) {
    let look = Look { mat: kind, tint: 0.5, ..Default::default() };
    let turns = (TAU * pts[0].w / 0.35).round().max(1.0);
    let start = m.verts.len() as u32;
    m.tube(
        pts,
        sides,
        vec2(turns, 1.4),
        |_| look,
        |a, i, p| 1.0 + 0.16 * noise3(p * vec3(5.0, 5.0, 5.0) + a.sin() * 0.2, seed) + 0.10 * (a * 3.0 + i as f32 * 0.7).sin(),
    );
    let w = sides as u32 + 1;
    let n = pts.len();
    let dir = |i: usize, j: usize| (pts[i].truncate() - pts[j].truncate()).normalize_or(Vec3::Y);
    m.cap(start, sides as u32, dir(0, 1), true, &look);
    m.cap(start + (n as u32 - 1) * w, sides as u32, dir(n - 1, n - 2), false, &look);
}

/// Rope hanging between two points.
pub fn rope(m: &mut Mesh, a: Vec3, b: Vec3, sag: f32, r: f32, look: Look) {
    let n = 14;
    let pts: Vec<Vec4> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            (a.lerp(b, t) - Vec3::Y * (sag * 4.0 * t * (1.0 - t))).extend(r)
        })
        .collect();
    m.tube(&pts, 5, vec2(1.0, 1.0), |i| Look { sway: look.sway * (PI * i as f32 / n as f32).sin(), ..look }, |_, _, _| 1.0);
}

pub struct Tent {
    pub cloth: Mesh,
    pub wood: Mesh,
    pub ropes: Mesh,
    pub inside: Mesh,
}

/// A spring in the cloth: the two points it joins, its length and its strength.
type Link = (usize, usize, f32, f32);

/// Pull every spring towards its length. A function of its own for the same reason as `terrain::row`.
#[inline(never)]
fn relax(p: &mut [Vec3], links: &[Link]) {
    for &(a, b, rest, k) in links {
        let d = p[b] - p[a];
        let len = d.length().max(1e-5);
        // cloth resists stretching, hardly resists being pushed together
        let k = if len > rest { k } else { k * 0.25 };
        let c = d * ((len - rest) / len * 0.5 * k);
        p[a] += c;
        p[b] -= c;
    }
}

/// A canvas sheet thrown over a ridge pole and pegged down, settled by a small cloth simulation.
pub fn tent(t: &Terrain, at: Vec2, facing: f32) -> Tent {
    let rot = Quat::from_rotation_y(facing);
    // tent space: x across, z towards the opening
    let place = |p: Vec3| {
        let q = rot * vec3(p.x, 0.0, p.z);
        let (x, z) = (at.x + q.x, at.y + q.z);
        vec3(x, t.at(vec2(x, z)) + p.y, z)
    };
    let base = t.at(at);
    let level = |p: Vec3| {
        let q = rot * vec3(p.x, 0.0, p.z);
        vec3(at.x + q.x, base + p.y, at.y + q.z)
    };
    let (front, back) = (level(vec3(0.0, 2.02, 1.55)), level(vec3(0.05, 1.72, -1.55)));
    const NU: usize = 47;
    const NV: usize = 33;
    let id = |u: usize, v: usize| v * NU + u;
    let mid = NU / 2;
    let mut p = vec![Vec3::ZERO; NU * NV];
    let mut pins: Vec<(usize, Vec3)> = vec![];
    let foot = |s: f32, k: f32| {
        // where the hem meets the ground; the near side is drawn out wide like an awning
        let z = mix(-1.62, 1.62, k);
        if s < 0.0 {
            place(vec3(-1.42 - 0.10 * k, 0.05, z))
        } else {
            place(vec3(1.40 + 0.95 * k * k, 0.05 + 0.16 * k * k, z + 0.35 * k * k))
        }
    };
    for v in 0..NV {
        let k = v as f32 / (NV - 1) as f32;
        let top = back.lerp(front, k) + Vec3::Y * 0.035;
        for u in 0..NU {
            let s = (u as f32 - mid as f32) / mid as f32;
            let q = top.lerp(foot(s, k), s.abs());
            p[id(u, v)] = q;
        }
    }
    for v in [0, NV / 3, 2 * NV / 3, NV - 1] {
        for u in [0, NU - 1] {
            pins.push((id(u, v), p[id(u, v)]));
        }
    }
    for v in [0, NV - 1] {
        pins.push((id(mid, v), p[id(mid, v)]));
    }
    // springs a little longer than the gap they span leave the slack that makes folds
    let mut links: Vec<Link> = vec![];
    for v in 0..NV {
        for u in 0..NU {
            let a = id(u, v);
            let mut add = |b: usize, slack: f32, k: f32| links.push((a, b, p[a].distance(p[b]) * slack, k));
            if u + 1 < NU {
                add(id(u + 1, v), 1.022, 1.0);
            }
            if v + 1 < NV {
                add(id(u, v + 1), 1.016, 1.0);
            }
            if u + 1 < NU && v + 1 < NV {
                add(id(u + 1, v + 1), 1.02, 0.35);
            }
            if u > 0 && v + 1 < NV {
                add(id(u - 1, v + 1), 1.02, 0.35);
            }
            if u + 3 < NU {
                add(id(u + 3, v), 1.022, 0.06);
            }
            if v + 3 < NV {
                add(id(u, v + 3), 1.016, 0.06);
            }
        }
    }
    let mut r = Rng::new(71);
    let mut old: Vec<Vec3> = p.iter().map(|q| *q + r.dir() * 0.006).collect();
    let (ridge_a, ridge_b) = (back, front);
    for _ in 0..170 {
        for (p, old) in p.iter_mut().zip(&mut old) {
            let v = (*p - *old) * 0.965;
            *old = *p;
            *p += v - Vec3::Y * 0.0011;
        }
        for _ in 0..7 {
            relax(&mut p, &links);
            for &(i, q) in &pins {
                p[i] = q;
            }
            // lie on the ridge pole
            for v in 0..NV {
                for u in mid - 3..=mid + 3 {
                    let q = &mut p[id(u, v)];
                    let ab = ridge_b - ridge_a;
                    let k = ((*q - ridge_a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
                    let c = ridge_a + ab * k;
                    let d = *q - c;
                    if d.length_squared() < 0.05 * 0.05 {
                        *q = c + d.normalize_or(Vec3::Y) * 0.05;
                    }
                }
            }
        }
        for q in &mut p {
            q.y = q.y.max(t.at(vec2(q.x, q.z)) + 0.02);
        }
    }
    let mut cloth = Mesh::default();
    for v in 0..NV {
        for u in 0..NU {
            let q = p[id(u, v)];
            let loose = pins.iter().map(|(_, c)| c.distance(q)).fold(9.0, f32::min);
            let off_ridge = smooth(0.0, 0.5, (u as f32 - mid as f32).abs() / mid as f32);
            let free = smooth(0.05, 0.9, loose) * off_ridge;
            let l = Look {
                mat: mat::CANVAS,
                tint: 0.5,
                sway: 0.10 * free,
                flutter: 0.42 * free,
                phase: 0.3,
                through: 0.5,
                ..Default::default()
            };
            cloth.push(q, Vec3::Y, vec2(u as f32 * 0.047, v as f32 * 0.050), &l);
        }
    }
    for v in 0..NV as u32 - 1 {
        for u in 0..NU as u32 - 1 {
            let a = v * NU as u32 + u;
            cloth.quad(a, a + 1, a + NU as u32 + 1, a + NU as u32);
        }
    }
    cloth.smooth_normals();
    // the winding decides which way is out; make it the sky side
    if cloth.verts[id(mid, NV / 2)].nrm[1] < 0 {
        for t in cloth.idx.chunks_mut(3) {
            t.swap(1, 2);
        }
        cloth.smooth_normals();
    }
    double(&mut cloth, 0.006, 0.55);

    let mut wood = Mesh::default();
    let out = (front - back).normalize();
    pole(&mut wood, (back - out * 0.35).extend(0.034), (front + out * 0.42).extend(0.026), mat::DRIFT, 0.03, 5);
    for (top, z, s) in [(front, 1.62, 1.0), (back, -1.62, 0.9)] {
        pole(
            &mut wood,
            place(vec3(-0.72 * s, -0.2, z)).extend(0.030),
            (top + rot * vec3(0.10, 0.20, 0.0)).extend(0.022),
            mat::DRIFT,
            0.04,
            9 + s as u32,
        );
        pole(
            &mut wood,
            place(vec3(0.70 * s, -0.2, z)).extend(0.030),
            (top + rot * vec3(-0.12, 0.22, 0.02)).extend(0.021),
            mat::DRIFT,
            0.05,
            19 + s as u32,
        );
    }
    // guy ropes and their pegs
    let mut ropes = Mesh::default();
    let line = Look { mat: mat::ROPE, sway: 0.12, phase: 0.4, ..Default::default() };
    let peg = |w: &mut Mesh, q: Vec3, lean: Vec3| {
        pole(w, (q - lean * 0.10 - Vec3::Y * 0.16).extend(0.014), (q + lean * 0.05 + Vec3::Y * 0.13).extend(0.012), mat::DRIFT, 0.004, 3)
    };
    for (a, b, sag) in [
        (front + out * 0.30, place(vec3(0.20, 0.05, 3.6)), 0.05), // well clear of the fire
        (front + out * 0.30, place(vec3(-1.35, 0.05, 3.7)), 0.05),
        (back - out * 0.25, place(vec3(0.3, 0.05, -3.7)), 0.05),
        (p[id(NU - 1, NV - 1)], place(vec3(3.55, 0.05, 3.0)), 0.02),
        (p[id(NU - 1, 2 * NV / 3)], place(vec3(3.0, 0.05, 0.85)), 0.02),
        (p[id(0, NV - 1)], place(vec3(-2.35, 0.05, 2.25)), 0.02),
        (p[id(0, NV / 3)], place(vec3(-2.3, 0.05, -0.55)), 0.01),
    ] {
        rope(&mut ropes, a, b, sag, 0.0085, line);
        let lean = vec3(b.x - a.x, 0.0, b.z - a.z).normalize_or(Vec3::X);
        peg(&mut wood, b, lean);
    }
    // a few turns where the ridge is lashed
    for c in [front + out * 0.02, back] {
        for i in 0..4 {
            let q = c + out * (0.016 * i as f32 - 0.03);
            let ring: Vec<Vec4> = (0..=10)
                .map(|k| {
                    let a = k as f32 / 10.0 * TAU;
                    (q + (rot * Vec3::X) * (a.cos() * 0.055) + Vec3::Y * (a.sin() * 0.055)).extend(0.008)
                })
                .collect();
            ropes.tube(&ring, 5, vec2(1.0, 1.0), |_| Look { sway: 0.0, ..line }, |_, _, _| 1.0);
        }
    }
    // bedding seen through the opening: a ground sheet and rolled blankets
    let mut inside = Mesh::default();
    let soft = Look { mat: mat::CANVAS, tint: 0.5, ao: 0.7, ..Default::default() };
    let n = 12;
    for j in 0..=n {
        for i in 0..=n {
            let (x, z) = (mix(-1.0, 1.0, i as f32 / n as f32), mix(-1.45, 1.55, j as f32 / n as f32));
            let q = place(vec3(x, 0.03 + 0.018 * noise2(vec2(x, z) * 3.1, 8), z));
            inside.push(q, Vec3::Y, vec2(x, z) * 0.5, &soft);
        }
    }
    for j in 0..n {
        for i in 0..n {
            let a = j * (n + 1) + i;
            inside.quad(a, a + n + 1, a + n + 2, a + 1);
        }
    }
    inside.smooth_normals();
    for (x, z, r0, len) in [(-0.45, 1.0, 0.15, 0.85), (0.05, -0.2, 0.13, 0.7)] {
        let mut b = Mesh::default();
        b.blob(9, &soft, |d| {
            let y = d.x.abs().powf(0.35) * d.x.signum();
            let ring = (1.0 - (d.x.abs()).powf(6.0)).max(0.0).sqrt();
            let q = vec2(d.y, d.z).normalize_or_zero() * ring;
            let dent = 1.0 - 0.12 * (-((y.abs() - 0.45) * 9.0).powi(2)).exp();
            vec3(y * len * 0.5, q.x * r0 * dent, q.y * r0 * dent)
        });
        inside.append(&b, place(vec3(x, r0 + 0.03, z)), rot * Quat::from_rotation_y(0.35));
    }
    Tent { cloth, wood, ropes, inside }
}

/// The line down the middle of a log, with its radius.
pub fn heartwood(r: &mut Rng, seed: u64, len: f32, r0: f32, n: usize) -> Vec<Vec4> {
    let bend = vec2(r.s(), r.s()) * 0.16 * len;
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let arch = (t * (1.0 - t)) * 4.0;
            let wob = vec2(noise2(vec2(t * 4.0, 0.0), seed as u32), noise2(vec2(t * 4.0, 5.0), seed as u32)) * r0 * 1.6;
            vec4((t - 0.5) * len, r0 * 0.55 + bend.x.abs() * 0.5 * arch + wob.x, bend.y * arch + wob.y, r0 * mix(1.0, 0.42, t.powf(1.2)))
        })
        .collect()
}

/// Grey, wave-worn trunk or branch lying on the sand: a bent main stem with the stumps of limbs. A plainer one, with
/// `detail` 0, has them in the same places.
pub fn driftwood(seed: u64, len: f32, r0: f32, roots: bool, detail: usize) -> Mesh {
    let mut r = Rng::new(seed);
    let mut m = Mesh::default();
    let n = 8 + detail.max(5) * 2;
    let main = heartwood(&mut r, seed, len, r0, n);
    let stem: Vec<Vec4> = main.iter().copied().step_by(if detail < 5 { 2 } else { 1 }).collect();
    stick(&mut m, &stem, mat::DRIFT, 7 + detail, seed as u32);
    let limbs = if roots { 8 } else { 2 + r.below(4) };
    for i in 0..limbs {
        let t = if roots { r.range(0.0, 0.10) } else { r.range(0.25, 0.95) };
        let k = (t * n as f32) as usize;
        let q = main[k];
        let a = if roots { i as f32 / limbs as f32 * TAU + r.s() * 0.3 } else { r.range(-0.4, PI + 0.4) };
        let out = vec3(if roots { -0.75 } else { r.range(0.2, 0.9) }, a.sin(), a.cos()).normalize();
        let l = if roots { r0 * r.range(2.2, 5.0) } else { len * r.range(0.08, 0.28) };
        let w = q.w * if roots { r.range(0.22, 0.42) } else { r.range(0.25, 0.5) };
        let mut p = q.truncate() + out * q.w * 0.4;
        let mut d = out;
        let mut pts = vec![];
        for j in 0..=5 {
            let s = j as f32 / 5.0;
            pts.push(p.extend(w * (1.0 - 0.78 * s)));
            d = (d + r.dir() * 0.45).normalize();
            p += d * (l / 5.0);
        }
        stick(&mut m, &pts, mat::DRIFT, 5 + detail / 3, seed as u32 + i as u32);
    }
    m
}

/// Clinker-built dinghy, 3.3 m long, bow towards +z, waterline at y = 0. `aboard` in `water.wgsl` repeats
/// its lines to keep the sea out.
pub fn dinghy() -> (Mesh, Mesh, Mesh) {
    let len = 3.3f32;
    let beam = |t: f32| {
        let a = 0.50 + 0.14 * (PI * (t * 1.15).min(1.0)).sin();
        a * (1.0 - ((t - 0.42).max(0.0) / 0.58).powf(2.5)).max(0.0).powf(0.72) + 0.012
    };
    let sheer = |t: f32| 0.36 + 0.30 * (t - 0.35).max(0.0).powf(1.8) * 1.8 + 0.04 * (0.35 - t).max(0.0);
    let keel = |t: f32| -0.16 + 0.50 * smooth(0.70, 1.02, t).powf(1.6) + 0.05 * smooth(0.2, 0.0, t);
    let section = |t: f32, k: f32, inset: f32| {
        // k: 0 keel .. 1 gunwale
        let a = k * PI * 0.5;
        let b = (beam(t) - inset).max(0.004);
        let (y0, y1) = (keel(t) + inset * 0.8, sheer(t));
        vec2(b * a.sin().powf(0.78), y0 + (y1 - y0) * (1.0 - a.cos()).powf(0.86))
    };
    let mut paint = Mesh::default();
    let mut wood = Mesh::default();
    const N: usize = 30;
    const STRAKES: usize = 6;
    let z = |t: f32| (t - 0.47) * len;
    let grid = |m: &mut Mesh, side: f32, k0: f32, k1: f32, inset: [f32; 2], look: &Look, inward: bool| {
        let base = m.verts.len();
        let first = m.idx.len();
        for i in 0..=N {
            let t = i as f32 / N as f32;
            for j in 0..=2 {
                let f = j as f32 / 2.0;
                let q = section(t, mix(k0, k1, f), mix(inset[0], inset[1], f));
                let e = 0.01;
                let qa = section(t, (mix(k0, k1, f) - e).max(0.0), 0.0);
                let qb = section(t, (mix(k0, k1, f) + e).min(1.0), 0.0);
                let ta = section((t - e).max(0.0), mix(k0, k1, f), 0.0);
                let tb = section((t + e).min(1.0), mix(k0, k1, f), 0.0);
                let du = vec3((qb.x - qa.x) * side, qb.y - qa.y, 0.0);
                let dv = vec3((tb.x - ta.x) * side, tb.y - ta.y, 2.0 * e * len);
                let mut n = du.cross(dv).normalize_or(Vec3::X * side);
                if n.x * side < 0.0 {
                    n = -n;
                }
                if inward {
                    n = -n;
                }
                m.push(vec3(q.x * side, q.y, z(t)), n, vec2(z(t) * 0.8, mix(k0, k1, f) * 0.9), look);
            }
        }
        for i in 0..N {
            for j in 0..2 {
                let a = (base + i * 3 + j) as u32;
                m.quad(a, a + 1, a + 4, a + 3);
            }
        }
        // make the winding agree with the normals
        for t in m.idx[first..].chunks_mut(3) {
            let p = [0, 1, 2].map(|k| Vec3::from(m.verts[t[k] as usize].pos));
            let n = m.verts[t[0] as usize].nrm;
            if (p[1] - p[0]).cross(p[2] - p[0]).dot(vec3(n[0] as f32, n[1] as f32, n[2] as f32)) < 0.0 {
                t.swap(1, 2);
            }
        }
    };
    let outer = Look { mat: mat::PAINT, tint: 0.35, ..Default::default() };
    let top = Look { mat: mat::PAINT, tint: 0.95, ..Default::default() };
    let inner = Look { mat: mat::PAINT, tint: 0.60, ao: 0.62, ..Default::default() };
    for side in [-1.0, 1.0] {
        for s in 0..STRAKES {
            let (a, b) = (s as f32 / STRAKES as f32, (s + 1) as f32 / STRAKES as f32);
            // each plank laps over the one below
            grid(&mut paint, side, a, b, [-0.012, 0.002], if s + 1 == STRAKES { &top } else { &outer }, false);
        }
        grid(&mut paint, side, 0.0, 0.55, [0.022, 0.022], &inner, true);
        grid(&mut paint, side, 0.55, 1.0, [0.022, 0.022], &inner, true);
        let rail: Vec<Vec4> = (0..=N)
            .map(|i| {
                let t = i as f32 / N as f32;
                let q = section(t, 1.0, 0.004);
                vec4(q.x * side, q.y + 0.006, z(t), 0.021)
            })
            .collect();
        wood.tube(&rail, 7, vec2(0.4, 0.9), |_| Look { mat: mat::DRIFT, tint: 0.3, ..Default::default() }, |_, _, _| 1.0);
    }
    // transom
    let l = Look { mat: mat::PAINT, tint: 0.95, ..Default::default() };
    for (dz, n, inset) in [(-0.008, -Vec3::Z, 0.0), (0.028, Vec3::Z, 0.01)] {
        let c = paint.push(vec3(0.0, 0.12, z(0.0) + dz), n, vec2(0.5, 0.5), &l);
        let mut ring = vec![];
        for s in 0..=24 {
            let k = s as f32 / 24.0 * 2.0 - 1.0;
            let q = section(0.0, k.abs(), inset);
            ring.push(paint.push(vec3(q.x * k.signum(), q.y, z(0.0) + dz), n, vec2(q.x * k.signum(), q.y), &l));
        }
        for w in ring.windows(2) {
            if n.z < 0.0 { paint.tri(c, w[1], w[0]) } else { paint.tri(c, w[0], w[1]) }
        }
        let (a, b) = (ring[0], ring[24]);
        if n.z < 0.0 { paint.tri(c, a, b) } else { paint.tri(c, b, a) }
    }
    // thwarts, ribs, floor boards, oars
    let plank = Look { mat: mat::DRIFT, tint: 0.4, ao: 0.9, ..Default::default() };
    for t in [0.16, 0.47, 0.76] {
        let w = section(t, 0.72, 0.03);
        let mut b = Mesh::default();
        b.boxy(vec3(w.x, 0.014, 0.12), &plank);
        for v in &mut b.verts {
            v.uv = [v.pos[0] * 1.5, v.pos[2] * 2.0];
        }
        wood.append(&b, vec3(0.0, w.y, z(t)), Quat::IDENTITY);
    }
    for i in 0..9 {
        let t = 0.08 + i as f32 * 0.098;
        let pts: Vec<Vec4> = (0..=14)
            .map(|j| {
                let k = j as f32 / 14.0 * 2.0 - 1.0;
                let q = section(t, k.abs() * 0.97, 0.030);
                vec4(q.x * k.signum(), q.y, z(t), 0.013)
            })
            .collect();
        wood.tube(&pts, 5, vec2(0.3, 1.0), |_| Look { ao: 0.6, ..plank }, |_, _, _| 1.0);
    }
    for x in [-0.24, -0.08, 0.08, 0.24] {
        let mut b = Mesh::default();
        b.boxy(vec3(0.066, 0.008, 1.02), &Look { ao: 0.55, ..plank });
        for v in &mut b.verts {
            v.uv = [v.pos[0] * 3.0, v.pos[2] * 0.8];
        }
        wood.append(&b, vec3(x, -0.045, -0.12), Quat::IDENTITY);
    }
    for (a, b) in [(vec3(-0.34, 0.37, -1.25), vec3(-0.12, 0.40, 1.15)), (vec3(0.20, 0.37, -1.30), vec3(0.30, 0.41, 1.05))] {
        let d = (b - a).normalize();
        pole(&mut wood, a.extend(0.017), b.extend(0.020), mat::DRIFT, 0.002, 4);
        let mut blade = Mesh::default();
        blade.blob(6, &plank, |q| vec3(q.x * 0.075, q.y * 0.010, q.z * 0.30));
        wood.append(&blade, a - d * 0.22, Quat::from_rotation_arc(Vec3::Z, d));
    }
    // the mooring line drops from the bow into the water
    let mut line = Mesh::default();
    let bow = vec3(0.0, sheer(1.0) - 0.05, z(1.0));
    rope(&mut line, bow, bow + vec3(0.35, -1.55, 1.7), 0.06, 0.011, Look { mat: mat::ROPE, ..Default::default() });
    (paint, wood, line)
}

/// A slatted box.
pub fn crate_box(half: Vec3) -> Mesh {
    let mut m = Mesh::default();
    let mut r = Rng::new(81);
    let l = Look { mat: mat::DRIFT, tint: 0.4, ..Default::default() };
    let mut put = |c: Vec3, h: Vec3, r: &mut Rng| {
        let mut b = Mesh::default();
        b.boxy(h, &l);
        let o = vec2(r.f(), r.f()) * 3.0;
        for v in &mut b.verts {
            let p = Vec3::from(v.pos);
            // grain runs along each board
            let long = if h.x > h.y.max(h.z) {
                (p.x, p.y + p.z)
            } else if h.z > h.y {
                (p.z, p.x + p.y)
            } else {
                (p.y, p.x + p.z)
            };
            v.uv = [long.1 * 2.0 + o.x, long.0 * 1.3 + o.y];
        }
        m.append(&b, c, Quat::from_rotation_y(r.s() * 0.012) * Quat::from_rotation_z(r.s() * 0.01));
    };
    let n = 4;
    for i in 0..n {
        let y = -half.y + (i as f32 + 0.5) / n as f32 * 2.0 * half.y;
        let h = half.y / n as f32 * 0.86;
        for s in [-1.0, 1.0] {
            put(vec3(0.0, y, s * half.z), vec3(half.x, h, 0.009), &mut r);
            put(vec3(s * half.x, y, 0.0), vec3(0.009, h, half.z), &mut r);
        }
    }
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        put(vec3(x * (half.x - 0.02), 0.0, z * (half.z - 0.02)), vec3(0.018, half.y * 1.02, 0.018), &mut r);
    }
    for i in 0..5 {
        let z = -half.z + (i as f32 + 0.5) / 5.0 * 2.0 * half.z;
        put(vec3(0.0, half.y + 0.01, z), vec3(half.x * 1.02, 0.009, half.z / 5.0 * 0.9), &mut r);
    }
    m
}

/// A plastic canister with a handle, washed up long ago.
pub fn canister() -> Mesh {
    let mut m = Mesh::default();
    let l = Look { mat: mat::PLAIN, tint: 0.35, ..Default::default() };
    m.blob(12, &l, |d| {
        let p = d / (d.x.abs().powf(5.0) + d.y.abs().powf(5.0) + d.z.abs().powf(5.0)).powf(0.2);
        let taper = 1.0 - 0.10 * smooth(0.4, 1.0, p.y);
        vec3(p.x * 0.085 * taper, p.y * 0.15, p.z * 0.12 * taper) * (1.0 + 0.02 * noise3(p * 2.0, 3))
    });
    let arc: Vec<Vec4> = (0..=8)
        .map(|i| {
            let a = i as f32 / 8.0 * PI;
            vec4(0.0, 0.145 + 0.045 * a.sin(), 0.03 - 0.075 * a.cos(), 0.013)
        })
        .collect();
    m.tube(&arc, 7, vec2(1.0, 1.0), |_| l, |_, _, _| 1.0);
    let cap: Vec<Vec4> =
        [(0.145, 0.022), (0.175, 0.022), (0.176, 0.028), (0.20, 0.028), (0.201, 0.002)].map(|(y, r)| vec4(0.0, y, -0.075, r)).to_vec();
    m.tube(&cap, 10, vec2(1.0, 1.0), |_| Look { tint: 0.6, ..l }, |_, _, _| 1.0);
    m
}

/// Storm lantern: a frame around a glass that glows after dark.
pub fn lantern() -> (Mesh, Mesh) {
    let mut frame = Mesh::default();
    let l = Look { mat: mat::PLAIN, tint: 0.1, ..Default::default() };
    for (a, b) in
        [((0.0, 0.055), (0.05, 0.060)), ((0.05, 0.060), (0.06, 0.035)), ((0.19, 0.030), (0.21, 0.045)), ((0.21, 0.045), (0.24, 0.016))]
    {
        frame.tube(&[vec4(0.0, a.0, 0.0, a.1), vec4(0.0, b.0, 0.0, b.1)], 12, vec2(1.0, 1.0), |_| l, |_, _, _| 1.0);
    }
    for i in 0..4 {
        let a = i as f32 * PI * 0.5 + 0.4;
        let d = vec3(a.cos(), 0.0, a.sin()) * 0.048;
        frame.tube(&[(d + Vec3::Y * 0.05).extend(0.0035), (d + Vec3::Y * 0.20).extend(0.0035)], 4, vec2(1.0, 1.0), |_| l, |_, _, _| 1.0);
    }
    let ring: Vec<Vec4> = (0..=12)
        .map(|i| {
            let a = i as f32 / 12.0 * PI;
            vec4(a.cos() * 0.055, 0.21 + a.sin() * 0.085, 0.0, 0.0035)
        })
        .collect();
    frame.tube(&ring, 4, vec2(1.0, 1.0), |_| l, |_, _, _| 1.0);
    let mut glass = Mesh::default();
    glass.blob(6, &Look { mat: mat::GLOW, tint: 1.0, ..Default::default() }, |d| vec3(d.x * 0.032, 0.125 + d.y * 0.062, d.z * 0.032));
    (frame, glass)
}

/// Charred logs leaning together.
pub fn embers() -> Mesh {
    let mut m = Mesh::default();
    let mut r = Rng::new(91);
    for i in 0..7 {
        let a = i as f32 / 7.0 * TAU + r.s() * 0.2;
        let d = vec3(a.cos(), 0.0, a.sin());
        let from = d * r.range(0.30, 0.42) + Vec3::Y * 0.02;
        let to = d * -0.05 + Vec3::Y * r.range(0.15, 0.30);
        let start = m.verts.len();
        pole(&mut m, from.extend(r.range(0.030, 0.045)), to.extend(0.020), mat::EMBER, 0.02, i);
        for v in &mut m.verts[start..] {
            // hottest at the heart
            let q = vec3(v.pos[0], v.pos[1] - 0.10, v.pos[2]).length();
            v.a[1] = (255.0 * smooth(0.34, 0.06, q)) as u8;
        }
    }
    m
}

/// Ribbed bivalve shell, open side down.
pub fn shell(seed: u64) -> Mesh {
    let mut r = Rng::new(seed);
    let (wide, high) = (r.range(0.85, 1.1), r.range(0.28, 0.42));
    let mut m = Mesh::default();
    m.blob(7, &Look { mat: mat::SHELL, tint: r.f(), ..Default::default() }, |d| {
        let a = d.x.atan2(d.z + 0.001);
        let fan = 0.62 + 0.38 * (a * 0.5).cos().abs();
        let rib = 1.0 + 0.035 * (a * 14.0).cos() * (1.0 - d.y.abs());
        vec3(d.x * wide * fan * rib, d.y.max(-0.08) * high * (0.6 + 0.4 * d.z), d.z * fan * rib)
    });
    for v in &mut m.verts {
        let a = v.pos[0].atan2(v.pos[2] + 0.75);
        v.uv = [a, 0.0];
    }
    m
}

/// A gull seen from afar. Wing vertices carry their place along the wing in the sway channel.
pub fn gull() -> Mesh {
    let mut m = Mesh::default();
    let body = Look { mat: mat::FEATHER, tint: 0.5, ..Default::default() };
    let wing = Look { through: 0.6, ..body }; // against the sky they glow
    m.blob(5, &body, |d| {
        let taper = 1.0 - 0.45 * smooth(-0.2, -1.0, d.z);
        vec3(d.x * 0.065 * taper, d.y * 0.060 * taper, d.z * 0.23)
    });
    for v in &mut m.verts {
        v.uv = [0.5, 0.0];
    }
    m.blob(3, &body, |d| vec3(d.x * 0.045, 0.02 + d.y * 0.045, 0.24 + d.z * 0.06));
    for side in [-1.0f32, 1.0] {
        let pts: Vec<(Vec4, Vec3)> = (0..=8)
            .map(|i| {
                let t = i as f32 / 8.0;
                let sweep = if t < 0.4 { 0.05 * t / 0.4 } else { 0.05 - 0.24 * (t - 0.4) / 0.6 };
                let chord = 0.085 * (1.0 - t * 0.35) * (1.0 - smooth(0.75, 1.0, t) * 0.8);
                (vec4(side * (0.03 + 0.62 * t), 0.015, sweep, chord), Vec3::Z)
            })
            .collect();
        m.ribbon(&pts, 0.06, |t| Look { sway: t, ..wing });
    }
    let tail: Vec<(Vec4, Vec3)> = (0..=2).map(|i| (vec4(0.0, 0.0, -0.20 - 0.07 * i as f32, 0.03 + 0.03 * i as f32), Vec3::X)).collect();
    m.ribbon(&tail, 0.0, |_| wing);
    m
}

/// A far island: a ridge of steep green hills.
pub fn island(seed: u32, half: Vec2, height: f32) -> Mesh {
    let mut m = Mesh::default();
    let (nx, nz) = (110usize, 34usize);
    let h = |p: Vec2| {
        let q = p / half;
        let body = (1.0 - (q.x * q.x).powf(1.3) - q.y * q.y).max(-0.4);
        let crag = ridge2(vec2(q.x * 4.0, q.y * 1.6), 5, seed);
        let peaks = 0.35 + 0.85 * smooth(-0.35, 0.55, fbm2(vec2(q.x * 2.1 + 3.0, 0.5), 2, seed + 4));
        body.signum() * body.abs().powf(0.75) * height * peaks * (0.42 + 0.75 * crag) - 6.0
    };
    let look = Look { mat: mat::FAR, ..Default::default() };
    for j in 0..=nz {
        for i in 0..=nx {
            let p = vec2(i as f32 / nx as f32 * 2.0 - 1.0, j as f32 / nz as f32 * 2.0 - 1.0) * half * 1.05;
            m.push(vec3(p.x, h(p), p.y), Vec3::Y, p * 0.001, &look);
        }
    }
    for j in 0..nz as u32 {
        for i in 0..nx as u32 {
            let a = j * (nx as u32 + 1) + i;
            m.quad(a, a + nx as u32 + 1, a + nx as u32 + 2, a + 1);
        }
    }
    m.smooth_normals();
    m
}

/// A plank at height `seat` on two ropes that hang from `a` and `b`.
pub fn swing(a: Vec3, b: Vec3, seat: f32) -> (Mesh, Mesh) {
    let mut ropes = Mesh::default();
    let mut wood = Mesh::default();
    let len = a.y.min(b.y) - seat;
    let n = 12;
    let lean = |y: f32| 0.62 * ((a.y.max(b.y) - y) / len).clamp(0.0, 1.0).powf(0.75);
    for p in [a, b] {
        let pts: Vec<Vec4> = (0..=n).map(|i| vec3(p.x, mix(p.y, seat - 0.05, i as f32 / n as f32), p.z).extend(0.010)).collect();
        ropes.tube(
            &pts,
            5,
            vec2(1.0, 1.0),
            |i| Look { mat: mat::ROPE, lean: lean(pts[i].y), phase: 0.5, ..Default::default() },
            |_, _, _| 1.0,
        );
        // a loose tail below the knot, frayed
        let tail: Vec<Vec4> =
            (0..=3).map(|i| vec3(p.x + 0.01 * i as f32, seat - 0.05 - 0.05 * i as f32, p.z).extend(0.010 + 0.002 * i as f32)).collect();
        ropes.tube(
            &tail,
            5,
            vec2(1.0, 1.0),
            |_| Look { mat: mat::ROPE, lean: lean(seat), phase: 0.5, ..Default::default() },
            |_, _, _| 1.0,
        );
    }
    let d = b - a;
    let mut s = Mesh::default();
    s.boxy(
        vec3(d.length() * 0.5 + 0.09, 0.016, 0.10),
        &Look { mat: mat::DRIFT, tint: 0.4, lean: lean(seat), phase: 0.5, ..Default::default() },
    );
    for v in &mut s.verts {
        v.uv = [v.pos[2] * 2.0, v.pos[0] * 1.2];
    }
    let c = (a + b) * 0.5;
    wood.append(&s, vec3(c.x, seat, c.z), Quat::from_rotation_y((-d.z).atan2(d.x)));
    (ropes, wood)
}

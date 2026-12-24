//! Plants of the flooded forecourt, and the creatures that visit.
use super::*;
use glam::Vec2;

/// Round leaf held at its centre, with veins fanning out from the stalk.
/// `dish` curls the rim up, `notch` cuts a lily pad's slit (radians).
fn disc(
    g: &mut FMesh,
    c: Vec3,
    up: Vec3,
    r: f32,
    dish: f32,
    notch: f32,
    spin: f32,
    w: Wind,
    t: Tint,
    q: usize,
    rng: &mut Rng,
) {
    let up = up.normalize_or(Vec3::Y);
    let s = perp(up);
    let f = s.cross(up);
    let n = q3(q, [18, 12, 8]);
    let hub = g.push(c, up, [0.5, 0.4], w, t);
    let rings = q3(q, [2, 2, 1]);
    let wav = rng.f() * TAU;
    let start = g.v.len() as u32;
    for k in 0..=n {
        let a = spin + notch * 0.5 + (TAU - notch) * k as f32 / n as f32;
        for j in 1..=rings {
            let u = j as f32 / rings as f32;
            let rr = r * u * (1.0 + 0.035 * (a * 5.0 + wav).sin() * u);
            let h = dish * r * u * u * (1.0 + 0.5 * (a * 3.0 + wav).sin());
            let dir = s * a.cos() + f * a.sin();
            let nn = (up - dir * dish * 1.6 * u).normalize_or(up);
            let uv = [0.5 + a.cos() * u * 0.45, 0.4 + a.sin() * u * 0.38];
            g.push(c + dir * rr + up * h, nn, uv, Wind { flutter: w.flutter + 0.25 * u, ..w }, t);
        }
    }
    let rg = rings as u32;
    for k in 0..n as u32 {
        let (a, b) = (start + k * rg, start + (k + 1) * rg);
        g.i.extend([hub, a, b]);
        for j in 1..rg {
            g.i.extend([a + j - 1, a + j, b + j, a + j - 1, b + j, b + j - 1]);
        }
    }
}

/// Raft of floating lily pads, a few with flowers.
pub fn pads(seed: u64, radius: f32, count: usize, flowers: usize, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    let mut put: Vec<(Vec2, f32)> = vec![];
    for i in 0..count * 6 {
        if put.len() >= count {
            break;
        }
        let r = rng.r(0.07, 0.21) * if i % 5 == 0 { 1.35 } else { 1.0 };
        let p = rng.in_disc() * radius;
        if put.iter().any(|(o, s)| (*o - p).length() < (s + r) * 0.86) {
            continue;
        }
        put.push((p, r));
        let old = rng.chance(0.12);
        let ph = rng.f();
        disc(
            &mut g,
            vec3(p.x, 0.008 + 0.006 * rng.f(), p.y),
            vec3(rng.s(0.03), 1.0, rng.s(0.03)),
            r,
            rng.r(0.0, 0.10),
            0.32,
            rng.f() * TAU,
            wind(0.0, 0.1, ph, 0.10),
            tint(if old { 1.0 } else { rng.r(0.25, 0.9) }, 1.0, m::TARO, if old { 0.8 } else { 0.0 }),
            q,
            &mut rng,
        );
    }
    for (_, mut rng) in kept(flowers, 1.0, &mut rng) {
        let p = rng.in_disc() * radius * 0.8;
        lotus_flower(
            &mut g,
            vec3(p.x, rng.r(0.03, 0.09), p.y),
            rng.r(0.07, 0.10),
            rng.r(0.5, 1.0),
            wind(0.05, 0.1, rng.f(), 0.1),
            q,
            &mut rng,
        );
    }
    g
}

fn lotus_flower(g: &mut FMesh, c: Vec3, size: f32, open: f32, w: Wind, q: usize, rng: &mut Rng) {
    let rings = q3(q, [3, 2, 2]);
    for k in 0..rings {
        let f = k as f32 / rings as f32;
        let n = q3(q, [8, 7, 5]);
        for i in 0..n {
            let a = (i as f32 + 0.5 * k as f32) / n as f32 * TAU + rng.s(0.1);
            let el = lerp(0.30, 1.25, f) + (1.0 - open) * 0.5;
            let l = Leaf {
                len: size * lerp(1.0, 0.72, f),
                width: size * 0.46,
                fold: 0.42,
                droop: -0.42,
                twist: 0.0,
                rows: q3(q, [4, 3, 2]),
                shape: Shape::Oval,
            };
            g.leaf(
                c,
                dir_ae(a, el),
                Vec3::Y,
                &l,
                w,
                w,
                tint(lerp(0.15, 1.0, f * 0.7 + 0.3 * rng.f()), lerp(1.0, 0.8, f), m::PINK, 0.0),
                None,
            );
        }
    }
    g.ball(c + Vec3::Y * size * 0.18, size * 0.16, q3(q, [7, 5, 4]), w, tint(0.9, 1.0, m::BLOSSOM, 0.0));
}

/// Lotus standing clear of the water on tall stalks.
pub fn lotus(seed: u64, leaves: usize, flowers: usize, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    let total = leaves + flowers;
    for (i, mut rng) in kept(total, 1.0, &mut rng) {
        let is_flower = i >= leaves;
        let a = i as f32 * GOLDEN;
        let rr = ((i as f32 + 0.5) / total as f32).sqrt() * 0.75;
        let base = vec3(a.cos() * rr, -0.35, a.sin() * rr) + rng.unit() * 0.06;
        let h = 0.35 + if is_flower { rng.r(0.50, 0.95) } else { rng.r(0.12, 0.70) };
        let lean = vec3(a.cos(), 0.0, a.sin()) * rng.r(0.02, 0.16);
        let top = vec3(base.x, 0.0, base.z) + lean + Vec3::Y * (h - 0.35);
        let ph = rng.f();
        let tip = wind(0.35, 0.0, ph, 0.25);
        let path = [vec3(base.x, -0.35, base.z), base.lerp(top, 0.5) + rng.unit() * 0.02, top];
        g.stem(
            &path,
            |_| 0.0065,
            q3(q, [5, 4, 3]),
            |t, _| wind(0.35 * t * t, 0.0, ph, 0.25 * t),
            |t| tint(0.55, 0.5 + 0.5 * t, m::STEM, 0.0),
            h,
        );
        if is_flower {
            lotus_flower(&mut g, top, rng.r(0.10, 0.145), rng.r(0.25, 1.0), tip, q, &mut rng);
        } else {
            let up = (Vec3::Y + lean * 1.5 + rng.unit() * 0.22).normalize();
            disc(
                &mut g,
                top,
                up,
                rng.r(0.13, 0.27),
                rng.r(-0.10, 0.30),
                0.0,
                rng.f() * TAU,
                tip,
                tint(rng.r(0.2, 0.95), 1.0, m::TARO, rng.f().powi(8)),
                q,
                &mut rng,
            );
        }
    }
    g
}

/// Papyrus: bare stems carrying mops of fine rays.
pub fn papyrus(seed: u64, stems: usize, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    for (i, mut rng) in kept(stems, 1.0, &mut rng) {
        let a = i as f32 * GOLDEN + rng.s(0.4);
        let f = (i as f32 + 0.5) / stems as f32;
        let base = vec3(a.cos(), 0.0, a.sin()) * f.sqrt() * 0.22;
        let h = rng.r(0.85, 1.75);
        let el = lerp(1.52, 1.18, f) + rng.s(0.05);
        let nd = arch(base, dir_ae(a, el), Vec3::X, h, q3(q, [5, 3, 2]), 0.12, 1.6);
        let path = line(&nd);
        let ph = rng.f();
        let ride = |t: f32, p: Vec3| wind(give(p.y, 1.75, 1.6), 0.0, ph, 0.1 * t);
        g.stem(
            &path,
            |t| 0.0075 * (1.0 - 0.45 * t),
            q3(q, [5, 3, 3]),
            ride,
            |t| tint(0.45, 0.35 + 0.65 * t, m::STEM, 0.0),
            h,
        );
        let top = at(&nd, 1.0);
        let w = ride(1.0, top.p);
        let rays = 56;
        for (k, mut rng) in kept(rays, q3(q, [1.0, 0.5, 0.25]), &mut rng) {
            let u = k as f32 / rays as f32;
            let az = k as f32 * GOLDEN;
            let l = Leaf {
                len: rng.r(0.24, 0.40),
                width: 0.0068 * q3(q, [1.0, 1.9, 4.0]),
                fold: 0.3,
                droop: rng.r(0.30, 0.96),
                twist: 0.0,
                rows: q3(q, [4, 3, 2]),
                shape: Shape::Blade,
            };
            let end = Wind { flutter: 0.7, phase: ph + rng.f() * 0.2, bob: 0.5, ..w };
            g.leaf(
                top.p,
                dir_ae(az, lerp(1.45, -0.15, u)),
                Vec3::Y,
                &l,
                w,
                end,
                tint(rng.r(0.3, 1.0), 0.95, m::GRASS, 0.0),
                None,
            );
        }
    }
    g
}

/// Four-winged butterfly with its wings raised by `lift` radians.
pub fn butterfly(lift: f32) -> FMesh {
    let mut g = FMesh::default();
    let w = wind(0.0, 0.0, 0.0, 0.0);
    for s in [-1.0f32, 1.0] {
        let up = vec3(-lift.sin() * s, lift.cos(), 0.0);
        let out = vec3(lift.cos() * s, lift.sin(), 0.0);
        for (dz, len, wid, h) in [(0.75, 0.052, 0.040, 0.9), (-0.65, 0.040, 0.036, 0.3)] {
            let l = Leaf { len, width: wid, fold: 0.0, droop: 0.0, twist: 0.0, rows: 4, shape: Shape::Oval };
            g.leaf(
                vec3(0.0, 0.0, dz * 0.006),
                (out + Vec3::Z * dz).normalize(),
                up,
                &l,
                w,
                w,
                tint(h, 1.0, m::BUTTERFLY, 0.0),
                None,
            );
        }
    }
    g.stem(
        &[vec3(0.0, -0.002, -0.022), Vec3::ZERO, vec3(0.0, 0.001, 0.017)],
        |t| 0.0032 * (1.0 - (t * 2.0 - 1.2).abs() * 0.4),
        5,
        |_, _| w,
        |_| bark(0.003, 0.6),
        0.04,
    );
    g
}

/// Soaring white bird, wings bent by `flap` (-1..1). Flies toward +Z.
pub fn bird(flap: f32) -> FMesh {
    let mut g = FMesh::default();
    let w = wind(0.0, 0.0, 0.0, 0.0);
    let t = |h: f32| tint(h, 1.0, m::BIRD, 0.0);
    g.stem(
        &[
            vec3(0.0, 0.0, -0.30),
            vec3(0.0, 0.0, -0.16),
            vec3(0.0, 0.0, 0.0),
            vec3(0.0, 0.01, 0.14),
            vec3(0.0, 0.03, 0.24),
            vec3(0.0, 0.025, 0.34),
        ],
        |u| [0.012, 0.035, 0.055, 0.045, 0.026, 0.004][(u * 5.0).round() as usize],
        6,
        |_, _| w,
        |u| t(1.0 - u * 0.3),
        0.6,
    );
    for s in [-1.0f32, 1.0] {
        let (a1, a2) = (flap * 0.55 + 0.10, flap * 0.35 - 0.16);
        let mid = vec3(s * 0.34 * a1.cos(), 0.34 * a1.sin(), 0.05);
        let end = mid + vec3(s * 0.46 * (a1 + a2).cos(), 0.46 * (a1 + a2).sin(), -0.10);
        let rows =
            [(Vec3::Y * 0.02, 0.17, 0.02), (mid, 0.15, 0.04), (mid.lerp(end, 0.6), 0.09, 0.01), (end, 0.012, -0.05)];
        let mut prev: Option<[u32; 2]> = None;
        for (k, (c, chord, z)) in rows.into_iter().enumerate() {
            let n = vec3(-s * (a1 * 0.7).sin(), 1.0, 0.0).normalize();
            let dark = if k >= 2 { 0.0 } else { 0.9 };
            let a = g.push(c + Vec3::Z * (z + chord * 0.45), n, [0.0, 0.0], w, t(dark));
            let b = g.push(c + Vec3::Z * (z - chord * 0.55), n, [0.0, 1.0], w, t(dark));
            if let Some(p) = prev {
                g.i.extend([p[0], a, b, p[0], b, p[1]]);
            }
            prev = Some([a, b]);
        }
    }
    let l = Leaf { len: 0.17, width: 0.12, fold: 0.05, droop: 0.0, twist: 0.0, rows: 2, shape: Shape::Fan };
    g.leaf(vec3(0.0, 0.0, -0.24), Vec3::NEG_Z, Vec3::Y, &l, w, w, t(0.9), None);
    g
}

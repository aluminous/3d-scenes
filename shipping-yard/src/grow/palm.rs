//! Palms and ferns: everything built from pinnate or fan-shaped fronds.
use super::*;

fn q3<T: Copy>(q: usize, v: [T; 3]) -> T {
    v[q.min(2)]
}

/// Tall leaning coconut palm.
pub fn coconut(seed: u64, height: f32, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    let lean = rng.r(0.10, 0.24);
    let az = rng.f() * 0.0; // always leans toward +X; the planting turns it
    let out = vec3(az.cos(), 0.0, az.sin());
    let wob = vec3(-az.sin(), 0.0, az.cos());
    let segs = q3(q, [22, 12, 6]);
    let path: Vec<Vec3> = (0..=segs)
        .map(|k| {
            let t = k as f32 / segs as f32;
            // leans out at the base and straightens toward the light
            let l = lean * height * (1.0 - (1.0 - t).powf(1.9));
            out * l + wob * (t * 3.0).sin() * 0.10 * height * 0.12 + Vec3::Y * t * height
        })
        .collect();
    let bend = |t: f32| t.powf(1.8);
    g.stem(
        &path,
        |t| 0.115 + 0.075 * (1.0 - t).powi(6) + 0.028 * (1.0 - t) + 0.035 * smoothstep(0.93, 1.0, t),
        q3(q, [14, 9, 6]),
        |t| wind(bend(t), 0.0, 0.0, 0.0),
        |t| tint(0.5 + 0.3 * (t * 9.0).sin(), 0.55 + 0.45 * smoothstep(0.0, 0.08, t), m::PALM_TRUNK, 0.0),
        height,
    );
    let top = path[segs];
    let axis = (path[segs] - path[segs - 1]).normalize();
    let n = q3(q, [21, 18, 13]);
    for i in 0..n {
        let f = i as f32 / (n - 1) as f32;
        let az = i as f32 * GOLDEN + rng.s(0.22);
        let el = lerp(1.38, -0.42, f.powf(0.86)) + rng.s(0.09);
        let old = smoothstep(0.86, 1.0, f);
        let d = (dir_ae(az, el) + axis * 0.25).normalize();
        let fr = Frond {
            len: rng.r(3.5, 4.5) * lerp(0.80, 1.0, smoothstep(0.0, 0.35, f)),
            pairs: q3(q, [58, 32, 16]),
            leaflet: rng.r(0.72, 0.86),
            width: q3(q, [0.046, 0.070, 0.125]),
            arch: lerp(0.95, 1.65, f) + rng.s(0.15),
            arch_pow: 1.45,
            bare: 0.17,
            vee: lerp(0.32, -0.30, f) + rng.s(0.1),
            ldroop: lerp(0.65, 1.35, f),
            fold: 0.42,
            rows: q3(q, [3, 2, 2]),
            segs: q3(q, [12, 8, 6]),
            stem_r: 0.034,
            stem_sides: q3(q, [5, 4, 3]),
            ragged: 0.16 + 0.25 * old,
            ..Default::default()
        };
        let c = FrondCtx {
            bend0: 1.0,
            bend1: 1.0,
            phase: rng.f(),
            hue: rng.r(0.25, 0.75),
            ao0: 0.50,
            ao1: 1.0,
            dry: old * rng.r(0.55, 1.0),
        };
        g.frond(top + d * 0.05, d, axis, &fr, &c, &mut rng);
    }
    if q < 2 {
        // fruit and fibre at the crown
        for i in 0..11 {
            let a = i as f32 * GOLDEN;
            let p = top + vec3(a.cos() * 0.21, -0.12 - 0.13 * (i % 3) as f32, a.sin() * 0.21);
            let hue = rng.r(0.1, 0.9);
            g.ball(p, rng.r(0.085, 0.115), q3(q, [10, 6, 4]), wind(1.0, 0.0, 0.0, 0.0), tint(hue, 0.7, m::STEM, 0.1));
        }
    }
    g
}

/// Multi-stemmed areca (butterfly) palm, the golden-lit understorey palm.
pub fn areca(seed: u64, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    let stems = q3(q, [9, 8, 6]);
    let hmax = 3.2;
    for i in 0..stems {
        let az = i as f32 * GOLDEN + rng.s(0.3);
        let r0 = 0.05 + 0.24 * (i as f32 / stems as f32).sqrt();
        let base = vec3(az.cos() * r0, 0.0, az.sin() * r0);
        let lean = rng.r(0.04, 0.30) * (0.4 + r0 * 3.0);
        let h = rng.r(0.55, 1.75) * (1.15 - r0);
        let nodes = arch(base, dir_ae(az, PI * 0.5 - lean), dir_ae(az + PI, 0.3), h, 5, 0.12, 1.0);
        let path: Vec<Vec3> = nodes.iter().map(|n| n.p).collect();
        let bend = |y: f32| (y / hmax).clamp(0.0, 1.0).powf(1.5);
        g.stem(
            &path,
            |t| 0.030 - 0.008 * t,
            q3(q, [8, 5, 3]),
            |t| wind(bend(h * t), 0.0, 0.0, 0.0),
            |t| tint(0.75 - 0.3 * t, 0.35 + 0.5 * t, m::STEM, 0.05),
            h,
        );
        let tip = nodes[5];
        let nf = q3(q, [6, 5, 4]);
        for k in 0..nf {
            let f = k as f32 / (nf - 1) as f32;
            let a = az + k as f32 * PI * 0.92 + rng.s(0.45);
            let el = lerp(1.36, 0.62, f) + rng.s(0.10);
            let d = (dir_ae(a, el) + tip.d * 0.35).normalize();
            let len = rng.r(1.25, 1.85) * lerp(0.85, 1.0, f);
            let fr = Frond {
                len,
                pairs: q3(q, [34, 20, 11]),
                leaflet: rng.r(0.40, 0.52),
                width: q3(q, [0.036, 0.055, 0.095]),
                arch: rng.r(1.15, 1.75),
                arch_pow: 1.55,
                bare: 0.26,
                vee: 0.52,
                ldroop: 0.95,
                fold: 0.40,
                rows: q3(q, [3, 2, 2]),
                segs: q3(q, [10, 7, 5]),
                stem_r: 0.014,
                stem_sides: q3(q, [4, 3, 3]),
                ragged: 0.10,
                ..Default::default()
            };
            let y = tip.p.y;
            let c = FrondCtx {
                bend0: bend(y),
                bend1: bend(y + len * 0.7),
                phase: rng.f(),
                hue: rng.r(0.35, 0.95),
                ao0: 0.42,
                ao1: 1.0,
                dry: if rng.chance(0.10) { rng.r(0.3, 0.8) } else { rng.f().powi(4) * 0.2 },
            };
            g.frond(tip.p, d, tip.d, &fr, &c, &mut rng);
        }
    }
    g
}

/// Pygmy date palm: short trunk and a fountain of fine arching fronds.
pub fn pygmy(seed: u64, trunk: f32, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    let hmax = trunk + 1.2;
    let nodes = arch(Vec3::ZERO, vec3(rng.s(0.12), 1.0, rng.s(0.12)), Vec3::X, trunk, 6, 0.0, 1.0);
    let path: Vec<Vec3> = nodes.iter().map(|n| n.p).collect();
    g.stem(
        &path,
        |t| 0.055 + 0.022 * t,
        q3(q, [9, 6, 4]),
        |t| wind(0.25 * t, 0.0, 0.0, 0.0),
        |t| tint(0.35, 0.4 + 0.3 * t, m::PALM_TRUNK, 0.4),
        trunk,
    );
    let top = nodes[6].p;
    let n = q3(q, [26, 20, 13]);
    for i in 0..n {
        let f = i as f32 / (n - 1) as f32;
        let az = i as f32 * GOLDEN + rng.s(0.2);
        let el = lerp(1.35, 0.02, f.powf(0.9)) + rng.s(0.1);
        let len = rng.r(1.0, 1.35);
        let fr = Frond {
            len,
            pairs: q3(q, [38, 22, 12]),
            leaflet: rng.r(0.22, 0.28),
            width: q3(q, [0.017, 0.030, 0.055]),
            arch: lerp(1.4, 1.9, f),
            arch_pow: 1.3,
            bare: 0.12,
            vee: 0.18,
            ldroop: 0.5,
            fold: 0.3,
            rows: 2,
            segs: q3(q, [9, 7, 5]),
            stem_r: 0.010,
            stem_sides: 3,
            ragged: 0.10,
            ..Default::default()
        };
        let old = smoothstep(0.88, 1.0, f);
        let c = FrondCtx {
            bend0: 0.3,
            bend1: 0.3 + 0.5 * len / hmax,
            phase: rng.f(),
            hue: rng.r(0.25, 0.8),
            ao0: 0.38,
            ao1: 1.0,
            dry: old * rng.r(0.3, 0.9),
        };
        g.frond(top, dir_ae(az, el), Vec3::Y, &fr, &c, &mut rng);
    }
    g
}

/// Fan palm. `trunk` of zero gives a ground-level clump.
pub fn fan(seed: u64, trunk: f32, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    let hmax = trunk + 1.8;
    let mut top = Vec3::ZERO;
    if trunk > 0.05 {
        let nodes = arch(Vec3::ZERO, vec3(rng.s(0.1), 1.0, rng.s(0.1)), Vec3::X, trunk, 8, 0.0, 1.0);
        let path: Vec<Vec3> = nodes.iter().map(|n| n.p).collect();
        g.stem(
            &path,
            |t| 0.10 - 0.02 * t,
            q3(q, [11, 7, 5]),
            |t| wind((t * trunk / hmax).powf(1.6), 0.0, 0.0, 0.0),
            |t| tint(0.4, 0.5 + 0.4 * t, m::PALM_TRUNK, 0.2),
            trunk,
        );
        top = nodes[8].p;
    }
    let n = q3(q, [19, 16, 11]);
    let segs = q3(q, [30, 20, 12]);
    for i in 0..n {
        let f = i as f32 / (n - 1) as f32;
        let az = i as f32 * GOLDEN + rng.s(0.25);
        let el = lerp(1.35, if trunk > 0.05 { -0.15 } else { 0.35 }, f) + rng.s(0.1);
        let old = if trunk > 0.05 { smoothstep(0.85, 1.0, f) * rng.r(0.4, 1.0) } else { rng.f().powi(5) * 0.6 };
        let pl = rng.r(0.75, 1.25) * lerp(1.1, 0.9, f);
        let nodes = arch(top, dir_ae(az, el), Vec3::Y, pl, 5, 0.55, 1.4);
        let phase = rng.f();
        let bw = |y: f32| (y.max(0.0) / hmax).clamp(0.0, 1.0).powf(1.4);
        let path: Vec<Vec3> = nodes.iter().map(|n| n.p).collect();
        let hue = rng.r(0.25, 0.75);
        g.stem(
            &path,
            |t| 0.014 - 0.005 * t,
            q3(q, [5, 4, 3]),
            |t| wind(bw(top.y + t * pl), 0.0, phase, t * t * 0.5),
            |t| tint(0.4, 0.4 + 0.5 * t, m::STEM, old),
            pl,
        );
        let hub = nodes[5];
        let r = rng.r(0.52, 0.74);
        let span = 5.35f32; // about 306 degrees
        let side = hub.d.cross(hub.n).normalize_or(Vec3::X);
        // the blade tips forward so its upper face looks up and out
        let tilt = rng.r(0.35, 0.75);
        let fwd = (hub.d * tilt.cos() - hub.n * tilt.sin()).normalize();
        let nrm = (hub.n * tilt.cos() + hub.d * tilt.sin()).normalize();
        for k in 0..segs {
            let u = (k as f32 + 0.5) / segs as f32 - 0.5;
            let a = u * span;
            let cup = 0.22 + 0.20 * (u * 2.0).abs();
            let d = ((fwd * a.cos() + side * a.sin()) * cup.cos() + nrm * cup.sin()).normalize();
            let len = r * (1.0 - 0.32 * (u * 2.0).abs().powf(2.2)) * rng.r(0.95, 1.05);
            let leaf = Leaf {
                len,
                width: 2.15 * (span / segs as f32 * 0.5).tan() * len * 0.60,
                fold: 0.42,
                droop: rng.r(0.75, 1.15),
                twist: rng.s(0.12),
                rows: q3(q, [5, 4, 3]),
                shape: Shape::Fan,
            };
            g.leaf(
                hub.p,
                d,
                nrm,
                &leaf,
                wind(bw(hub.p.y), 0.0, phase, 0.5),
                wind(bw(hub.p.y), 0.6, phase + u * 0.4, 0.85),
                tint((hue + rng.s(0.1)).clamp(0.0, 1.0), 0.92, m::PALM, (old + rng.f().powi(5) * 0.4).min(1.0)),
                None,
            );
        }
    }
    g
}

/// Sword fern: a dense arching tuft.
pub fn sword_fern(seed: u64, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    let n = q3(q, [38, 26, 15]);
    for i in 0..n {
        let f = (i as f32 + 0.5) / n as f32;
        let az = i as f32 * GOLDEN + rng.s(0.35);
        let el = lerp(1.42, 0.32, f.powf(0.8)) + rng.s(0.12);
        let len = rng.r(0.52, 0.92) * lerp(0.75, 1.0, f);
        let fr = Frond {
            len,
            pairs: q3(q, [30, 18, 10]),
            leaflet: rng.r(0.075, 0.100),
            width: q3(q, [0.019, 0.031, 0.056]),
            arch: rng.r(1.2, 2.0),
            arch_pow: 1.6,
            bare: 0.10,
            vee: 0.16,
            ldroop: 0.5,
            fold: 0.25,
            rows: 2,
            segs: q3(q, [8, 6, 4]),
            stem_r: 0.0035,
            stem_sides: q3(q, [3, 3, 0]),
            mat: m::FERN,
            taper: (0.45, 0.12),
            angles: (84.0, 60.0),
            ragged: 0.10,
            shape: Shape::Oval,
            ..Default::default()
        };
        let c = FrondCtx {
            bend0: 0.05,
            bend1: 0.75,
            phase: rng.f(),
            hue: rng.r(0.25, 0.95),
            ao0: 0.28,
            ao1: 1.0,
            dry: if rng.chance(0.08) { rng.r(0.4, 1.0) } else { 0.0 },
        };
        g.frond(vec3(rng.s(0.04), 0.0, rng.s(0.04)), dir_ae(az, el), Vec3::Y, &fr, &c, &mut rng);
    }
    g
}

/// Tree fern with lacy twice-divided fronds.
pub fn tree_fern(seed: u64, trunk: f32, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    let hmax = trunk + 1.4;
    let nodes = arch(Vec3::ZERO, vec3(rng.s(0.16), 1.0, rng.s(0.16)), Vec3::X, trunk, 7, 0.05, 1.0);
    let path: Vec<Vec3> = nodes.iter().map(|n| n.p).collect();
    g.stem(
        &path,
        |t| 0.085 + 0.03 * (1.0 - t).powi(3) + 0.02 * t,
        q3(q, [10, 7, 5]),
        |t| wind((t * trunk / hmax).powf(1.7), 0.0, 0.0, 0.0),
        |t| tint(0.1, 0.45 + 0.3 * t, m::BARK, 0.0),
        trunk,
    );
    let top = nodes[7].p;
    let n = q3(q, [15, 13, 10]);
    for i in 0..n {
        let f = i as f32 / (n - 1) as f32;
        let az = i as f32 * GOLDEN + rng.s(0.2);
        let el = lerp(1.15, 0.12, f) + rng.s(0.08);
        let len = rng.r(1.45, 2.05);
        let hue = rng.r(0.25, 0.8);
        let phase = rng.f();
        let old = smoothstep(0.92, 1.0, f) * rng.r(0.2, 0.9);
        let b0 = (top.y / hmax).powf(1.7);
        let main = arch(top, dir_ae(az, el), Vec3::Y, len, q3(q, [10, 7, 5]), rng.r(1.05, 1.55), 1.35);
        let mp: Vec<Vec3> = main.iter().map(|n| n.p).collect();
        g.stem(
            &mp,
            |t| 0.013 * (1.0 - 0.85 * t),
            q3(q, [4, 3, 3]),
            |t| wind(b0, 0.0, phase, t * t),
            |t| tint(0.5, 0.5 + 0.5 * t, m::STEM, old),
            len,
        );
        if q == 2 {
            // far: pinnae become single tapered blades
            for k in 0..15 {
                let u = (k as f32 + 0.5) / 15.0;
                let nd = at(&main, 0.12 + 0.88 * u);
                let prof = (PI * (0.16 + 0.80 * u)).sin().powf(0.8);
                for s in [-1.0f32, 1.0] {
                    let side = nd.d.cross(nd.n) * s;
                    let d = side * 0.93 + nd.d * 0.36;
                    let leaf = Leaf { len: 0.40 * prof, width: 0.115, fold: 0.1, droop: 0.5, twist: 0.0, rows: 2, shape: Shape::Lance };
                    g.leaf(nd.p, d, nd.n, &leaf, wind(b0, 0.1, phase, u * u), wind(b0, 0.5, phase, u * u), tint(hue, 0.55 + 0.45 * u, m::FERN, old), None);
                }
            }
            continue;
        }
        let pn = q3(q, [22, 16, 0]);
        for k in 0..pn {
            let u = (k as f32 + 0.5) / pn as f32;
            let nd = at(&main, 0.10 + 0.90 * u);
            let prof = (PI * (0.16 + 0.80 * u)).sin().powf(0.8);
            for s in [-1.0f32, 1.0] {
                let side = nd.d.cross(nd.n) * s;
                let d = (side * 0.93 + nd.d * 0.36 + nd.n * 0.06).normalize();
                let fr = Frond {
                    len: 0.40 * prof * rng.r(0.92, 1.08),
                    pairs: q3(q, [13, 8, 0]),
                    leaflet: 0.062 * (0.5 + 0.5 * prof),
                    width: q3(q, [0.022, 0.034, 0.0]),
                    arch: 0.55,
                    arch_pow: 1.4,
                    bare: 0.04,
                    vee: 0.05,
                    ldroop: 0.25,
                    fold: 0.0,
                    rows: 2,
                    segs: 3,
                    stem_r: 0.002,
                    stem_sides: 0,
                    mat: m::FERN,
                    taper: (1.0, 0.18),
                    angles: (80.0, 58.0),
                    ragged: 0.06,
                    shape: Shape::Oval,
                    ..Default::default()
                };
                let c = FrondCtx {
                    bend0: b0,
                    bend1: b0,
                    phase: phase + u * 0.2,
                    hue,
                    ao0: 0.55 + 0.45 * u,
                    ao1: 1.0,
                    dry: old,
                };
                let v0 = g.v.len();
                g.frond(nd.p, d, nd.n, &fr, &c, &mut rng);
                // the pinna rides the main rachis: carry its bob weight
                for v in &mut g.v[v0..] {
                    let own = v.wind[3] as f32 / 255.0;
                    v.wind[3] = u8n(u * u * 0.95 + own * 0.05);
                }
            }
        }
    }
    g
}

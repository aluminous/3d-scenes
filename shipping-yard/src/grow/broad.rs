//! Broad-leaved plants: banana, heliconia, taro, monstera, shrubs, grasses.
use super::*;

/// Large paddle leaf built from lateral strips so it can tear along the veins.
#[derive(Clone, Copy)]
struct Paddle {
    len: f32,
    width: f32,
    droop: f32,
    strips: usize,
    rows: usize,
    tear: f32,
    vee: f32,
    sag: f32,
    /// Ripples along the edge; none where the strips are too wide for them.
    wave: f32,
    mat: u8,
    rib: f32,
    /// From afar there is none (0) and the midrib only drawn.
    rib_sides: usize,
}

fn paddle(
    g: &mut FMesh,
    base: Vec3,
    dir: Vec3,
    up: Vec3,
    p: &Paddle,
    w0: Wind,
    w1: Wind,
    hue: f32,
    ao: f32,
    dry: f32,
    rng: &mut Rng,
) {
    let nodes = arch(base, dir, up, p.len, 14, p.droop, 1.45);
    let path: Vec<Vec3> = nodes.iter().step_by(2).map(|n| n.p - n.n * p.rib * 0.4).collect();
    let mixw = |t: f32, q: f32| Wind {
        bend: lerp(w0.bend, w1.bend, t),
        flutter: 0.75 * q * q,
        phase: w0.phase + t * 0.25,
        bob: lerp(w0.bob, w1.bob, t * t),
    };
    if p.rib_sides >= 3 {
        g.stem(
            &path,
            |t| p.rib * (1.0 - 0.85 * t),
            p.rib_sides,
            |t, _| mixw(t, 0.0),
            |_| tint(0.9, ao, m::STEM, dry),
            p.len,
        );
    }
    let prof = |t: f32| (PI * t.clamp(0.0, 1.0).powf(0.80)).sin().max(0.0).powf(0.48);
    let ph = rng.f() * TAU;
    for s in [-1.0f32, 1.0] {
        let mut sag = p.sag * rng.r(0.7, 1.3);
        let mut lift = 0.0f32;
        for j in 0..p.strips {
            let torn = j > 0 && rng.chance(p.tear);
            if torn {
                sag = p.sag * rng.r(0.5, 2.0);
                lift = rng.s(0.18);
            }
            let (t0, t1) = (j as f32 / p.strips as f32, (j + 1) as f32 / p.strips as f32);
            let gap = if torn { rng.r(0.15, 0.55) / p.strips as f32 } else { 0.0 };
            let f = |t: f32, q: f32| -> Vec3 {
                let nd = at(&nodes, t);
                let side = nd.d.cross(nd.n).normalize_or(Vec3::X) * s;
                let lat = side * 0.955 + nd.d * 0.296;
                let hw = p.width * 0.5 * prof(t);
                let a = p.vee + lift * q - sag * q;
                let x = q * hw;
                nd.p + lat * (x * a.cos()) + nd.n * (x * a.sin() + (t * 30.0 + ph).sin() * p.wave * q * q * hw)
            };
            let b = g.v.len() as u32;
            for r in 0..=p.rows {
                let q = r as f32 / p.rows as f32;
                for t in [t0 + gap * q, t1] {
                    let h = 0.02;
                    let dt = f((t + h).min(1.0), q) - f((t - h).max(0.0), q);
                    let dq = f(t, (q + 0.05).min(1.0)) - f(t, (q - 0.05).max(0.0));
                    let mut n = dt.cross(dq).normalize_or(nodes[0].n);
                    if n.dot(at(&nodes, t).n) < 0.0 {
                        n = -n;
                    }
                    let edge_dry = if q > 0.95 { rng.f().powi(2) * 0.6 } else { 0.0 };
                    g.push(
                        f(t, q),
                        n,
                        [0.5 + 0.5 * s * q, t],
                        mixw(t, q),
                        tint(
                            (hue + rng.s(0.03)).clamp(0.0, 1.0),
                            ao * lerp(0.82, 1.0, q),
                            p.mat,
                            (dry + edge_dry).min(1.0),
                        ),
                    );
                }
            }
            grid(&mut g.i, b, p.rows, 1);
        }
    }
}

/// Banana plant with torn paddle leaves.
pub fn banana(seed: u64, h: f32, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    let nodes = arch(Vec3::ZERO, vec3(rng.s(0.09), 1.0, rng.s(0.09)), Vec3::X, h, 7, 0.02, 1.0);
    let path = line(&nodes);
    let bend = |y: f32| give(y, h + 1.9, 1.7);
    g.stem(
        &path,
        |t| 0.115 - 0.045 * t + 0.03 * (1.0 - t).powi(5),
        q3(q, [12, 8, 5]),
        |_, p| wind(bend(p.y), 0.0, 0.0, 0.0),
        |t| tint(0.45 + 0.3 * t, 0.4 + 0.5 * t, m::STEM, 0.65 - 0.45 * t),
        h,
    );
    let top = nodes[7].p;
    let n = 10;
    for (i, mut rng) in kept(n, 1.0, &mut rng) {
        let f = i as f32 / (n - 1) as f32;
        let az = i as f32 * GOLDEN + rng.s(0.25);
        let el = lerp(1.42, 0.30, f.powf(0.85)) + rng.s(0.08);
        let d = dir_ae(az, el);
        let old = smoothstep(0.82, 1.0, f) * rng.r(0.3, 0.9);
        let pet = 0.32;
        let base = top - Vec3::Y * (0.10 * f) + vec3(d.x, 0.0, d.z) * 0.03;
        let w = wind(bend(base.y), 0.0, rng.f(), 0.0);
        g.stem(
            &[base, base + d * pet * 0.5, base + d * pet],
            |t| 0.034 - 0.014 * t,
            q3(q, [6, 5, 3]),
            |_, _| w,
            |_| tint(0.8, 0.75, m::STEM, old * 0.5),
            pet,
        );
        let p = Paddle {
            len: rng.r(1.55, 2.15) * lerp(0.82, 1.0, smoothstep(0.0, 0.4, f)),
            width: rng.r(0.50, 0.62),
            droop: lerp(0.41, 1.61, f) + rng.s(0.11),
            strips: q3(q, [24, 14, 8]),
            rows: q3(q, [4, 3, 2]),
            tear: lerp(0.06, 0.42, f),
            vee: 0.34,
            sag: lerp(0.25, 1.05, f),
            wave: q3(q, [0.055, 0.03, 0.0]),
            mat: m::BANANA,
            rib: 0.017,
            rib_sides: q3(q, [4, 3, 0]),
        };
        let tip = wind((w.bend + 0.12).min(1.0), 0.0, w.phase, 0.75);
        paddle(&mut g, base + d * pet, d, Vec3::Y, &p, w, tip, rng.r(0.3, 0.9), 0.95, old, &mut rng);
    }
    g
}

/// Heliconia / bird-of-paradise clump, optionally in flower.
pub fn heliconia(seed: u64, flowers: usize, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    let bend = |y: f32| give(y, 2.0, 1.5);
    for (i, mut rng) in kept(15, 1.0, &mut rng) {
        let az = i as f32 * GOLDEN + rng.s(0.3);
        let r0 = rng.r(0.03, 0.22);
        let base = vec3(az.cos() * r0, 0.0, az.sin() * r0);
        let el = 1.5 - rng.r(0.05, 0.42);
        let pl = rng.r(0.45, 1.15);
        let phase = rng.f();
        let nd = arch(base, dir_ae(az, el), dir_ae(az + PI, 0.3), pl, q3(q, [4, 3, 2]), 0.12, 1.0);
        let path = line(&nd);
        let ride = |t: f32, p: Vec3| wind(bend(p.y), 0.0, phase, 0.2 * t * t);
        g.stem(&path, |t| 0.015 - 0.006 * t, q3(q, [6, 4, 3]), ride, |t| tint(0.6, 0.35 + 0.5 * t, m::STEM, 0.0), pl);
        let tip = at(&nd, 1.0);
        let p = Paddle {
            len: rng.r(0.62, 0.98),
            width: rng.r(0.17, 0.235),
            droop: rng.r(0.46, 1.06),
            strips: q3(q, [13, 8, 5]),
            rows: q3(q, [3, 2, 2]),
            tear: 0.05,
            vee: 0.36,
            sag: rng.r(0.2, 0.7),
            wave: q3(q, [0.05, 0.03, 0.0]),
            mat: m::BANANA,
            rib: 0.008,
            rib_sides: q3(q, [4, 3, 0]),
        };
        let end = wind(bend(tip.p.y + p.len * 0.7), 0.0, phase, 0.8);
        paddle(
            &mut g,
            tip.p,
            tip.d,
            tip.n,
            &p,
            ride(1.0, tip.p),
            end,
            rng.r(0.0, 0.55),
            lerp(0.62, 1.0, tip.p.y / 1.2),
            rng.f().powi(5) * 0.5,
            &mut rng,
        );
    }
    for (i, mut rng) in kept(flowers, 1.0, &mut rng) {
        let az = i as f32 * 2.1 + rng.s(0.5);
        let h = rng.r(1.0, 1.5);
        let nd = arch(
            vec3(az.cos() * 0.1, 0.0, az.sin() * 0.1),
            dir_ae(az, 1.32),
            dir_ae(az + PI, 0.3),
            h,
            q3(q, [5, 3, 2]),
            0.08,
            1.0,
        );
        let path = line(&nd);
        let phase = rng.f();
        let ride = |t: f32, p: Vec3| wind(bend(p.y), 0.0, phase, 0.12 * t * t);
        g.stem(&path, |_| 0.010, q3(q, [4, 3, 3]), ride, |_| tint(0.6, 0.7, m::STEM, 0.0), h);
        let tip = at(&nd, 1.0);
        // zigzag spike of boat-shaped bracts
        let ax = arch(tip.p, tip.d, tip.n, 0.44, 8, 0.44, 1.0);
        let sidev = tip.d.cross(tip.n);
        let bracts = q3(q, [8, 7, 5]);
        for k in 0..bracts {
            let u = k as f32 / bracts as f32;
            let nn = at(&ax, u);
            let s = if k % 2 == 0 { 1.0 } else { -1.0 };
            let d = (sidev * s * 0.86 + nn.d * 0.62 + nn.n * 0.1).normalize();
            let wide = 0.066 * (1.0 - 0.4 * u) * q3(q, [1.0, 1.1, 1.5]);
            let l = Leaf {
                len: 0.20 * (1.0 - 0.6 * u),
                width: wide,
                fold: 1.05,
                droop: -0.34,
                twist: 0.0,
                rows: q3(q, [5, 3, 2]),
                shape: Shape::Lance,
            };
            let w = ride(1.0, nn.p);
            g.leaf(nn.p, d, nn.d, &l, w, w, tint(rng.r(0.2, 1.0), 1.0, m::HELICONIA, 0.0), None);
        }
    }
    g
}

/// Taro / elephant ear: heart-shaped blades on tall arching stalks.
pub fn taro(seed: u64, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    let bend = |y: f32| give(y, 1.7, 1.4);
    let n = 13;
    for (i, mut rng) in kept(n, 1.0, &mut rng) {
        let f = i as f32 / (n - 1) as f32;
        let az = i as f32 * GOLDEN + rng.s(0.3);
        let el = lerp(1.46, 0.75, f) + rng.s(0.08);
        let pl = rng.r(0.65, 1.30) * lerp(1.1, 0.8, f);
        let phase = rng.f();
        let nd = arch(
            vec3(az.cos(), 0.0, az.sin()) * 0.05,
            dir_ae(az, el),
            dir_ae(az + PI, 0.4),
            pl,
            q3(q, [6, 4, 3]),
            rng.r(0.28, 0.59),
            1.8,
        );
        let path = line(&nd);
        let ride = |t: f32, p: Vec3| wind(bend(p.y), 0.0, phase, 0.3 * t * t);
        g.stem(&path, |t| 0.019 - 0.010 * t, q3(q, [6, 5, 3]), ride, |t| tint(0.55, 0.35 + 0.5 * t, m::STEM, 0.0), pl);
        let hub = at(&nd, 1.0);
        let out = vec3(az.cos(), 0.0, az.sin());
        // blade hangs from the stalk with its tip out and down
        let tilt = rng.r(0.35, 0.95);
        let tipd = (out * tilt.cos() - Vec3::Y * tilt.sin()).normalize();
        let nrm = (out * tilt.sin() + Vec3::Y * tilt.cos()).normalize();
        let len = rng.r(0.36, 0.56) * lerp(0.8, 1.1, f);
        heart(
            &mut g,
            hub.p,
            tipd,
            nrm,
            len,
            q3(q, [26, 16, 10]),
            q3(q, [4, 3, 2]),
            ride(1.0, hub.p),
            rng.r(0.15, 0.85),
            lerp(0.7, 1.0, hub.p.y),
            rng.f().powi(6) * 0.7,
            &mut rng,
        );
    }
    g
}

fn heart(
    g: &mut FMesh,
    hub: Vec3,
    tip: Vec3,
    nrm: Vec3,
    len: f32,
    seg: usize,
    rings: usize,
    w: Wind,
    hue: f32,
    ao: f32,
    dry: f32,
    rng: &mut Rng,
) {
    const A: [f32; 12] = [0.0, 10.0, 22.0, 38.0, 58.0, 82.0, 108.0, 132.0, 150.0, 164.0, 174.0, 180.0];
    const R: [f32; 12] = [1.0, 0.93, 0.83, 0.735, 0.665, 0.625, 0.615, 0.640, 0.625, 0.510, 0.280, 0.130];
    let outline = |a: f32| {
        let d = a.abs().to_degrees();
        for k in 0..11 {
            if d <= A[k + 1] {
                return lerp(
                    R[k],
                    R[k + 1],
                    smoothstep(A[k], A[k + 1], d) * 0.5 + 0.5 * (d - A[k]) / (A[k + 1] - A[k]),
                );
            }
        }
        R[11]
    };
    let side = tip.cross(nrm).normalize_or(Vec3::X);
    let (k1, k2, k3) = (rng.r(0.18, 0.42), rng.r(0.22, 0.38), rng.r(0.30, 0.55));
    let ph = rng.f() * TAU;
    let f = |a: f32, q: f32| -> (Vec3, f32, f32) {
        let r = q * len * outline(a);
        let (x, y) = (r * a.sin(), r * a.cos());
        let z = k2 * x.abs() - k3 * x * x / len * 1.6 - k1 * y * y.abs() / len
            + (a * 11.0 + ph).sin() * 0.026 * len * q * q * q;
        (hub + side * x + tip * y + nrm * z, x / len, y / len)
    };
    let b = g.v.len() as u32;
    for r in 0..=rings {
        let q = r as f32 / rings as f32;
        for s in 0..=seg {
            let a = (s as f32 / seg as f32 * 2.0 - 1.0) * PI;
            let (p, x, y) = f(a, q);
            let q = q.max(0.02); // the middle has a slope too
            let h = 0.04;
            let n = {
                let da = f(a + h, q).0 - f(a - h, q).0;
                let dq = f(a, (q + 0.06).min(1.0)).0 - f(a, (q - 0.06).max(0.0)).0;
                let n = dq.cross(da).normalize_or(nrm);
                if n.dot(nrm) < 0.0 { -n } else { n }
            };
            let wv = Wind { flutter: 0.65 * q * q, bob: (w.bob + 0.35 * q).min(1.0), ..w };
            let ed = if r == rings { rng.f().powi(3) * 0.5 } else { 0.0 };
            g.push(
                p,
                n,
                [0.5 + x * 0.70, (y + 0.68) / 1.70],
                wv,
                tint(hue, ao * lerp(0.85, 1.0, q), m::TARO, (dry + ed).min(1.0)),
            );
        }
    }
    grid(&mut g.i, b, rings, seg);
}

/// One deeply lobed monstera blade.
fn lobed(
    g: &mut FMesh,
    base: Vec3,
    dir: Vec3,
    up: Vec3,
    len: f32,
    w: Wind,
    hue: f32,
    ao: f32,
    dry: f32,
    q: usize,
    mat: u8,
    rng: &mut Rng,
) {
    let nodes = arch(base, dir, up, len, 8, rng.r(0.43, 0.91), 1.3);
    let k = q3(q, [7, 6, 4]);
    // each lobe has a raised middle, except from afar
    let (rows, cols) = q3(q, [(5, 2), (3, 1), (2, 1)]);
    let width = len * rng.r(0.84, 1.0);
    let (vee, sag) = (rng.r(0.15, 0.4), rng.r(0.5, 1.0));
    for s in [-1.0f32, 1.0] {
        for f in 0..k {
            let (t0, t1) = (f as f32 / k as f32 * 0.95, (f + 1) as f32 / k as f32 * 0.95);
            let tc = (t0 + t1) * 0.5;
            let nd = at(&nodes, tc);
            let side = nd.d.cross(nd.n).normalize_or(Vec3::X) * s;
            let ang = lerp(118.0, 24.0, tc.powf(0.80)).to_radians();
            let env =
                if tc < 0.22 { lerp(0.72, 1.0, tc / 0.22) } else { (1.0 - ((tc - 0.22) / 0.86).powf(1.7)).max(0.05) };
            let lf = (width * 0.5 * env / ang.sin().max(0.55)).min(len * 0.55) * rng.r(0.94, 1.04);
            let hb = (t1 - t0) * 0.5 * len;
            let b = g.v.len() as u32;
            let curve = 0.42;
            let droop = sag * rng.r(0.8, 1.2);
            for r in 0..=rows {
                let u = r as f32 / rows as f32;
                let a = ang - curve * u;
                let cd = nd.d * a.cos() + side * a.sin();
                let mid = ang - curve * u * 0.5;
                let md = nd.d * mid.cos() + side * mid.sin();
                let z = lf * (vee * u - droop * 0.5 * u * u);
                let c = nd.p + md * (lf * u) + nd.n * z;
                let ws = if u < 0.5 {
                    lerp(1.02, 1.0, u * 2.0)
                } else {
                    (1.0 - ((u - 0.5) / 0.5).powf(2.6)).max(0.0).powf(0.62)
                };
                // width axis swings from the midrib to perpendicular of the lobe
                let perpv = (nd.d * a.sin() - side * a.cos()).normalize_or(nd.d);
                let ax = nd.d.lerp(perpv, smoothstep(0.0, 0.35, u)).normalize_or(nd.d);
                let n = (nd.n - cd * (vee - droop * u)).normalize_or(nd.n);
                let wv = Wind { flutter: 0.6 * u * u, bob: (w.bob + 0.25 * u + 0.2 * tc).min(1.0), ..w };
                for j in 0..=cols {
                    let e = j as f32 / cols as f32 * 2.0 - 1.0;
                    let ridge = nd.n * (-0.10 * hb * (1.0 - u) * e.abs());
                    let nn = (n + ax * e * 0.22).normalize_or(n);
                    g.push(
                        c + ax * (e * hb * ws) + ridge,
                        nn,
                        [0.5 + 0.5 * s * u, tc + e * (t1 - t0) * 0.5],
                        wv,
                        tint(hue, ao * lerp(0.8, 1.0, u), mat, dry),
                    );
                }
            }
            grid(&mut g.i, b, rows, cols);
        }
    }
}

/// Monstera / split-leaf philodendron clump.
pub fn monstera(seed: u64, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    let bend = |y: f32| give(y, 1.3, 1.4);
    let n = 19;
    for (i, mut rng) in kept(n, 1.0, &mut rng) {
        let f = i as f32 / (n - 1) as f32;
        let az = i as f32 * GOLDEN + rng.s(0.3);
        let el = lerp(1.40, 0.28, f.powf(0.9)) + rng.s(0.1);
        let pl = rng.r(0.42, 0.82) * lerp(1.0, 0.9, f);
        let phase = rng.f();
        let nd = arch(
            vec3(az.cos(), 0.0, az.sin()) * 0.05,
            dir_ae(az, el),
            dir_ae(az + PI, 0.4),
            pl,
            q3(q, [5, 3, 2]),
            rng.r(0.12, 0.31),
            1.5,
        );
        let path = line(&nd);
        let ride = |t: f32, p: Vec3| wind(bend(p.y), 0.0, phase, 0.3 * t * t);
        g.stem(&path, |t| 0.011 - 0.004 * t, q3(q, [5, 4, 3]), ride, |t| tint(0.3, 0.3 + 0.5 * t, m::STEM, 0.0), pl);
        let hub = at(&nd, 1.0);
        let tilt = rng.r(0.0, 0.55);
        let out = vec3(az.cos(), 0.0, az.sin());
        let d = (out * tilt.cos() - Vec3::Y * tilt.sin() + vec3(rng.s(0.2), 0.0, rng.s(0.2))).normalize();
        let len = rng.r(0.30, 0.50);
        let ao = lerp(0.45, 1.0, smoothstep(0.05, 0.7, hub.p.y));
        let hue = if i < 3 { rng.r(0.7, 1.0) } else { rng.r(0.05, 0.6) };
        lobed(
            &mut g,
            hub.p,
            d,
            (Vec3::Y + out * 0.35).normalize(),
            len,
            ride(1.0, hub.p),
            hue,
            ao,
            0.0,
            q,
            m::MONSTERA,
            &mut rng,
        );
    }
    g
}

/// Rosette of strap leaves: bird's-nest fern, bromeliad, snake plant.
#[derive(Clone, Copy)]
pub struct Rosette {
    pub n: usize,
    pub len: f32,
    pub width: f32,
    pub el: (f32, f32),
    pub droop: f32,
    pub fold: f32,
    pub mat: u8,
    /// Material and count of the coloured heart leaves.
    pub heart: Option<(u8, usize)>,
    pub shape: Shape,
    pub base_r: f32,
}

pub fn rosette(seed: u64, r: &Rosette, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    for (i, mut rng) in kept(r.n, q3(q, [1.0, 0.8, 0.55]), &mut rng) {
        let f = i as f32 / (r.n - 1) as f32;
        let az = i as f32 * GOLDEN + rng.s(0.25);
        let el = lerp(r.el.0, r.el.1, f) + rng.s(0.08);
        let len = r.len * rng.r(0.82, 1.12) * lerp(0.72, 1.0, smoothstep(0.0, 0.4, f));
        let phase = rng.f();
        let mat = r.heart.filter(|h| i < h.1).map_or(r.mat, |h| h.0);
        let l = Leaf {
            len,
            width: r.width * rng.r(0.85, 1.12) * q3(q, [1.0, 1.2, 1.65]),
            fold: r.fold,
            droop: r.droop * rng.r(0.75, 1.3),
            twist: rng.s(0.35),
            rows: q3(q, [8, 5, 3]),
            shape: r.shape,
        };
        let base = vec3(az.cos(), 0.0, az.sin()) * r.base_r * rng.f();
        g.leaf(
            base,
            dir_ae(az, el),
            Vec3::Y,
            &l,
            wind(0.0, 0.0, phase, 0.0),
            wind(0.45, 0.35, phase, 0.6),
            tint(rng.r(0.2, 0.9), lerp(0.55, 1.0, f), mat, rng.f().powi(6) * 0.8),
            None,
        );
    }
    g
}

/// Generic leafy shrub: arching stems with side shoots.
#[derive(Clone, Copy)]
pub struct Shrub {
    pub h: f32,
    pub spread: f32,
    pub stems: usize,
    pub shoots: usize,
    pub leaves: usize,
    pub leaf: Leaf,
    pub mat: u8,
    /// Flower material, chance per shoot, petal size, petals.
    pub flower: Option<(u8, f32, f32, usize)>,
    pub hue: (f32, f32),
}

pub fn shrub(seed: u64, p: &Shrub, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    let cen = Vec3::Y * p.h * 0.45;
    let bend = |y: f32| give(y, p.h, 1.4);
    let grow = q3(q, [1.0, 1.38, 1.95]);
    for (i, mut rng) in kept(p.stems, 1.0, &mut rng) {
        let az = i as f32 * GOLDEN + rng.s(0.4);
        let f = (i as f32 + 0.5) / p.stems as f32;
        let el = lerp(1.45, 0.62, f * p.spread.min(1.0)) + rng.s(0.08);
        let sl = p.h * rng.r(0.72, 1.08) / el.sin().max(0.62) * lerp(1.0, 0.78, f);
        let nd = arch(
            vec3(az.cos(), 0.0, az.sin()) * 0.08 * p.spread,
            dir_ae(az, el),
            dir_ae(az + PI, 0.2),
            sl,
            6,
            0.28 + 0.28 * f,
            1.5,
        );
        let path = line(&nd);
        let phase = rng.f();
        let ride = |t: f32, p: Vec3| wind(bend(p.y), 0.0, phase, 0.3 * t * t);
        if q < 2 {
            let r = 0.012 * p.h.sqrt();
            g.stem(&path, |t| r * (1.0 - 0.75 * t), q3(q, [5, 3, 3]), ride, |t| bark(r, 0.3 + 0.4 * t), sl);
        }
        for (s, mut rng) in kept(p.shoots + 1, 1.0, &mut rng) {
            // the last "shoot" is the stem tip itself
            let tipshoot = s == p.shoots;
            let t = if tipshoot { 0.72 } else { lerp(0.22, 0.92, (s as f32 + rng.f()) / p.shoots as f32) };
            let nn = at(&nd, t);
            let a2 = s as f32 * GOLDEN + rng.s(0.5);
            let sd = nn.d.cross(nn.n);
            let out = (nn.p - cen).normalize_or(Vec3::Y);
            let d = if tipshoot {
                nn.d
            } else {
                (nn.d * 0.55 + (nn.n * a2.cos() + sd * a2.sin()) * 0.75 + out * 0.45 + Vec3::Y * 0.15).normalize()
            };
            let len = p.h * rng.r(0.26, 0.46) * if tipshoot { 0.75 } else { lerp(1.0, 0.65, t) };
            let sh = arch(nn.p, d, Vec3::Y, len, 4, rng.r(0.07, 0.37), 1.4);
            // starts out moving with the stem and ends with a swing of its own
            let (w0, own) = (ride(t, nn.p), rng.f());
            let ride = |t: f32, p: Vec3| wind(bend(p.y), 0.0, lerp(phase, own, t), w0.bob + 0.35 * t);
            if q == 0 {
                let sp = line(&sh);
                g.stem(&sp, |t| 0.0045 * (1.0 - 0.6 * t), 3, ride, |_| tint(0.7, 0.6, m::STEM, 0.2), len);
            }
            for (k, mut rng) in kept(p.leaves, q3(q, [1.0, 0.5, 0.25]), &mut rng) {
                let u = lerp(0.12, 1.0, (k as f32 + 0.5 * rng.f()) / p.leaves as f32);
                let ln = at(&sh, u);
                let ph = k as f32 * GOLDEN + a2;
                let s2 = ln.d.cross(ln.n);
                let radial = ln.n * ph.cos() + s2 * ph.sin();
                let opening = lerp(1.15, 0.55, u); // leaves close toward the shoot tip
                let ld = (ln.d * opening.cos() + radial * opening.sin() + Vec3::Y * 0.12).normalize();
                let up = (Vec3::Y * 0.8 + ln.d * 0.5 - ld * 0.2 + rng.unit() * 0.25).normalize();
                let sz = rng.r(0.72, 1.12) * lerp(1.0, 0.72, u) * grow;
                let l = Leaf {
                    len: p.leaf.len * sz,
                    width: p.leaf.width * sz,
                    rows: q3(q, [p.leaf.rows, 2, 2]),
                    droop: p.leaf.droop * rng.r(0.6, 1.4),
                    twist: rng.s(0.3),
                    ..p.leaf
                };
                let o = ln.p - cen;
                let wide = p.h * 0.62 * p.spread.max(0.6);
                let depth = (o / vec3(wide, p.h * 0.62, wide)).length();
                let ao = lerp(0.24, 1.0, smoothstep(0.25, 0.95, depth))
                    * lerp(0.55, 1.0, smoothstep(0.0, 0.45, ln.p.y / p.h));
                let young = smoothstep(0.65, 1.0, u) * 0.35;
                let hue = (rng.r(p.hue.0, p.hue.1) + young).clamp(0.0, 1.0);
                let w = ride(u, ln.p);
                let tip = Wind { flutter: 0.9, phase: w.phase + 0.2 * rng.f(), bob: w.bob + 0.05 + 0.1 * u, ..w };
                g.leaf(
                    ln.p,
                    ld,
                    up,
                    &l,
                    w,
                    tip,
                    tint(hue, ao, p.mat, rng.f().powi(9)),
                    Some((o.normalize_or(Vec3::Y), 0.30)),
                );
            }
            if let Some((fm, ch, size, petals)) = p.flower
                && rng.chance(ch)
            {
                let tip = sh[4];
                flower(&mut g, tip.p, (tip.d + out * 0.6).normalize(), size, petals, fm, ride(1.0, tip.p), q, &mut rng);
            }
        }
    }
    g
}

/// A simple open flower; at the lowest detail three plain petals stand for it.
pub fn flower(g: &mut FMesh, p: Vec3, dir: Vec3, size: f32, petals: usize, mat: u8, w: Wind, q: usize, rng: &mut Rng) {
    let s = perp(dir);
    let u = dir.cross(s);
    let hue = rng.r(0.15, 1.0);
    let off = rng.f() * TAU;
    let open = rng.r(0.55, 1.0);
    let n = if q < 2 { petals } else { 3 };
    for k in 0..n {
        let a = off + k as f32 / n as f32 * TAU;
        let r = s * a.cos() + u * a.sin();
        let d = (r * open + dir * (1.15 - open)).normalize();
        let up = (dir - r * 0.4).normalize();
        let len = size * rng.r(0.9, 1.1);
        let tip = Wind { flutter: 0.8, ..w };
        let t = tint((hue + rng.s(0.12)).clamp(0.0, 1.0), 1.0, mat, 0.0);
        if q < 2 {
            let l = Leaf {
                len,
                width: size * 2.9 / n as f32,
                fold: 0.18,
                droop: 0.0,
                twist: 0.15,
                rows: 3,
                shape: Shape::Oval,
            };
            g.leaf(p, d, up, &l, w, tip, t, None);
        } else {
            g.leaf2(p, d, up, len, size * 1.35, 0.18, w, tip, t, None);
        }
    }
}

/// Coloured ti plant: canes topped by burgundy lance leaves.
pub fn cordyline(seed: u64, canes: usize, mat: u8, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    let bend = |y: f32| give(y, 1.8, 1.4);
    for (i, mut rng) in kept(canes, 1.0, &mut rng) {
        let az = i as f32 * GOLDEN + rng.s(0.4);
        let h = rng.r(0.18, 1.10);
        let nd =
            arch(vec3(az.cos(), 0.0, az.sin()) * 0.10, dir_ae(az, 1.45 - rng.r(0.0, 0.25)), Vec3::X, h, 4, 0.0, 1.0);
        let path = line(&nd);
        g.stem(
            &path,
            |_| 0.012,
            q3(q, [6, 4, 3]),
            |_, p| wind(bend(p.y), 0.0, 0.0, 0.0),
            |t| bark(0.012, 0.4 + 0.4 * t),
            h,
        );
        let n = 22;
        for (k, mut rng) in kept(n, q3(q, [1.0, 0.68, 0.4]), &mut rng) {
            let f = k as f32 / (n - 1) as f32;
            let a = k as f32 * GOLDEN + az;
            let el = lerp(1.38, 0.12, f) + rng.s(0.1);
            let p = nd[4].p - nd[4].d * (f * 0.16);
            let l = Leaf {
                len: rng.r(0.34, 0.50) * lerp(0.7, 1.0, smoothstep(0.0, 0.35, f)),
                width: rng.r(0.065, 0.092) * q3(q, [1.0, 1.3, 1.9]),
                fold: 0.38,
                droop: rng.r(0.6, 1.2),
                twist: rng.s(0.5),
                rows: q3(q, [7, 4, 3]),
                shape: Shape::Lance,
            };
            let phase = rng.f();
            let hue = lerp(1.0, 0.12, f) * rng.r(0.75, 1.0);
            g.leaf(
                p,
                dir_ae(a, el),
                Vec3::Y,
                &l,
                wind(bend(p.y), 0.0, phase, 0.0),
                wind(bend(p.y + 0.2), 0.45, phase, 0.6),
                tint(hue, lerp(1.0, 0.62, f * f), mat, rng.f().powi(6) * 0.6),
                None,
            );
        }
    }
    g
}

/// Grass tuft.
pub fn grass(seed: u64, h: f32, blades: usize, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    for (i, mut rng) in kept(blades, q3(q, [1.0, 0.5, 0.25]), &mut rng) {
        let az = i as f32 * GOLDEN + rng.s(0.5);
        let f = (i as f32 / blades as f32).sqrt();
        let base = vec3(az.cos(), 0.0, az.sin()) * f * h * 0.24;
        let el = lerp(1.50, 0.85, f) + rng.s(0.12);
        let len = h * rng.r(0.55, 1.15);
        let l = Leaf {
            len,
            width: (0.0075 + 0.008 * h) * rng.r(0.8, 1.2) * q3(q, [1.0, 1.7, 3.0]),
            fold: 0.35,
            droop: rng.r(0.42, 1.14),
            twist: rng.s(0.5),
            rows: q3(q, [4, 3, 2]),
            shape: Shape::Blade,
        };
        let phase = rng.f();
        g.leaf(
            base,
            dir_ae(az, el),
            dir_ae(az + PI, 0.5),
            &l,
            wind(0.0, 0.0, phase, 0.0),
            wind(0.8, 0.3, phase, 0.5),
            tint(rng.r(0.1, 1.0), 0.72 + 0.28 * f, m::GRASS, rng.f().powi(4)),
            None,
        );
    }
    g
}

/// Low carpet of small round leaves.
pub fn carpet(seed: u64, radius: f32, count: usize, size: f32, mat: u8, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    let grow = q3(q, [1.0, 1.4, 2.0]);
    for (_, mut rng) in kept(count, q3(q, [1.0, 0.5, 0.25]), &mut rng) {
        let d = rng.in_disc() * radius;
        let r = d.length() / radius;
        let edge = perlin2(d.x * 3.0 + 7.0, d.y * 3.0, 0, seed as u32) * 0.35;
        if r > 0.82 + edge {
            continue;
        }
        let y = (1.0 - r * r) * 0.09 + rng.r(0.0, 0.045);
        let az = rng.f() * TAU;
        let l = Leaf {
            len: size * rng.r(0.7, 1.2) * grow,
            width: size * rng.r(0.65, 0.95) * grow,
            fold: 0.22,
            droop: 0.15,
            twist: 0.0,
            rows: q3(q, [3, 2, 2]),
            shape: Shape::Oval,
        };
        let up = (Vec3::Y + rng.unit() * 0.45).normalize();
        let phase = rng.f();
        g.leaf(
            vec3(d.x, y, d.y),
            dir_ae(az, rng.r(0.0, 0.7)),
            up,
            &l,
            wind(0.05, 0.0, phase, 0.0),
            wind(0.2, 0.6, phase, 0.2),
            tint(rng.r(0.1, 0.95), rng.r(0.55, 1.0), mat, rng.f().powi(7)),
            None,
        );
    }
    g
}

/// Fallen leaves scattered flat on the ground.
pub fn litter(seed: u64, radius: f32, count: usize, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    for (_, mut rng) in kept(count, q3(q, [1.0, 0.75, 0.5]), &mut rng) {
        let d = rng.in_disc() * radius;
        let az = rng.f() * TAU;
        let big = rng.f().powi(4);
        let len = (lerp(0.05, 0.15, rng.f()) + 0.10 * big) * q3(q, [1.0, 1.1, 1.3]);
        let l = Leaf {
            len,
            width: len * rng.r(0.32, 0.55),
            fold: rng.r(-0.35, 0.55),
            droop: rng.r(-0.64, 0.29),
            twist: rng.s(0.9),
            rows: 3,
            shape: Shape::Oval,
        };
        let up = (Vec3::Y + rng.unit() * 0.22).normalize();
        let green = rng.chance(0.12);
        g.leaf(
            vec3(d.x, 0.006 + rng.f() * 0.012, d.y),
            dir_ae(az, 0.06),
            up,
            &l,
            wind(0.0, 0.0, 0.0, 0.0),
            wind(0.0, 0.0, 0.0, 0.0),
            tint(
                rng.f(),
                rng.r(0.75, 1.0),
                if green { m::SHRUB } else { m::DRY },
                if green { 0.5 } else { rng.f() * 0.6 },
            ),
            None,
        );
    }
    g
}

//! Canopy trees: a recursive skeleton shared by every detail level, then leaves.
use super::*;
use glam::Quat;

#[derive(Clone, Copy)]
pub struct Tree {
    pub height: f32,
    pub trunk_r: f32,
    /// Height of the first fork.
    pub fork: f32,
    /// Crown radius.
    pub spread: f32,
    pub levels: usize,
    /// 0 = rounded crown, 1 = flat umbrella.
    pub umbrella: f32,
    pub clusters: usize,
    pub leaves: usize,
    pub leaf: f32,
    pub aspect: f32,
    pub cluster_r: f32,
    pub mat: u8,
    pub buttress: f32,
    pub hue: (f32, f32),
}

struct Branch {
    path: Vec<Vec3>,
    r0: f32,
    r1: f32,
    level: usize,
}

pub struct Skeleton {
    branches: Vec<Branch>,
    tips: Vec<(Vec3, Vec3)>,
    /// Points along main limbs where hangers can attach.
    pub anchors: Vec<Vec3>,
}

pub fn skeleton(seed: u64, t: &Tree) -> Skeleton {
    let mut rng = Rng::new(seed);
    let mut s = Skeleton { branches: vec![], tips: vec![], anchors: vec![] };
    let d = vec3(rng.s(0.12), 1.0, rng.s(0.12)).normalize();
    rec(&mut rng, t, &mut s, Vec3::ZERO, d, t.trunk_r, t.fork, 0);
    s
}

fn rec(rng: &mut Rng, t: &Tree, s: &mut Skeleton, p0: Vec3, d0: Vec3, r: f32, len: f32, level: usize) {
    let segs = if level == 0 { 7 } else { 5 };
    let mut p = p0;
    let mut d = d0;
    let mut path = vec![p];
    let wander = if level == 0 { 0.05 } else { 0.16 };
    for _ in 0..segs {
        let top = smoothstep(0.62, 1.0, p.y / t.height);
        let lift = lerp(0.10, -0.16 * t.umbrella, top) + if level > 2 { 0.04 } else { 0.0 };
        d = (d + rng.unit() * wander + Vec3::Y * lift).normalize();
        d.y -= top * t.umbrella * 0.25 * d.y.max(0.0);
        d = d.normalize();
        p += d * (len / segs as f32);
        path.push(p);
    }
    let r1 = r * if level == 0 { 0.80 } else { 0.62 };
    if (1..=2).contains(&level) {
        for q in path.iter().skip(2) {
            s.anchors.push(*q);
        }
    }
    s.branches.push(Branch { path: path.clone(), r0: r, r1, level });
    if level >= t.levels {
        for k in 0..t.clusters {
            let f = 1.0 - k as f32 / t.clusters as f32 * 0.85;
            let i = (f * segs as f32).round() as usize;
            let off = if k == 0 { Vec3::ZERO } else { rng.in_ball() * t.cluster_r * 0.9 };
            s.tips.push((path[i.min(segs)] + off, d));
        }
        return;
    }
    let n = match level {
        0 => 4 + rng.n(2),
        1 => 3,
        _ => 2 + rng.n(2),
    };
    let off = rng.f() * TAU;
    let axis = perp(d);
    for c in 0..n {
        let az = off + c as f32 / n as f32 * TAU + rng.s(0.45);
        let tilt = if level == 0 { rng.r(0.55, 1.0) } else { rng.r(0.32, 0.82) };
        let ax = Quat::from_axis_angle(d, az) * axis;
        let mut cd = Quat::from_axis_angle(ax, tilt) * d;
        let radial = vec3(p.x, 0.0, p.z).normalize_or(vec3(az.cos(), 0.0, az.sin()));
        let reach = (vec3(p.x, 0.0, p.z).length() / t.spread).min(1.2);
        cd = (cd + radial * 0.42 * (1.0 - reach) + Vec3::Y * 0.10 * (1.0 - t.umbrella * 0.6)).normalize();
        let share = (1.0 / n as f32).powf(0.42);
        let cl = match level {
            0 => t.spread * rng.r(0.42, 0.52),
            _ => len * rng.r(0.62, 0.82),
        };
        // limbs leave from inside their parent, so the joint is hidden
        let start = if level > 0 && c > 0 && rng.chance(0.4) {
            path[segs - 1]
        } else {
            p - d * r1 * if level == 0 { 0.2 + 0.9 * (c % 3) as f32 } else { 0.6 }
        };
        let cr = r1 * share * rng.r(0.92, 1.08);
        rec(rng, t, s, start, cd, cr, cl, level + 1);
    }
}

pub fn tree(seed: u64, t: &Tree, sk: &Skeleton, q: usize) -> FMesh {
    let mut g = FMesh::default();
    let (mut lo, mut hi) = (1e9f32, 0.0f32);
    for (p, _) in &sk.tips {
        lo = lo.min(p.y);
        hi = hi.max(p.y);
    }
    let cen = Vec3::Y * lerp(lo, hi, 0.35);
    let rad = vec3(t.spread * 1.05, (hi - lo) * 0.72, t.spread * 1.05);
    let bend =
        |p: Vec3| (p.y.max(0.0) / t.height).powi(2) * 0.55 + (vec3(p.x, 0.0, p.z).length() / t.spread).powi(2) * 0.30;

    let max_level = q3(q, [t.levels, t.levels - 1, (t.levels - 2).max(2)]);
    let mut rng = Rng::new(seed ^ 0xBEEF);
    for b in &sk.branches {
        let ph = rng.f();
        if b.level > max_level {
            continue;
        }
        let sides = match (b.level, q) {
            (0, 0) => 26,
            (0, 1) => 14,
            (0, _) => 7,
            (1, 0) => 10,
            (1, _) => 6,
            (2, 0) => 7,
            (_, 0) => 4,
            _ => 3,
        };
        let v0 = g.v.len();
        let len: f32 = b.path.windows(2).map(|w| (w[1] - w[0]).length()).sum();
        let lv = b.level as f32;
        // the trunk closes in a dome inside the crotch of its limbs
        let dome = 1.3 * b.r1 / len;
        // rings crowd at the dome, and toward the ground, where the roots flare
        let path = if b.level == 0 && q < 2 {
            let n = b.path.len() - 1;
            [0.0f32, 0.025, 0.06, 0.10, 0.15, 0.21, 0.29, 0.39, 0.51, 0.64, 0.77]
                .into_iter()
                .chain([1.0, 0.7, 0.4, 0.18, 0.05, 0.0].map(|k| 1.0 - k * dome))
                .map(|u| {
                    let f = u * n as f32;
                    let i = (f as usize).min(n - 1);
                    b.path[i].lerp(b.path[i + 1], f - i as f32)
                })
                .collect()
        } else {
            b.path.clone()
        };
        let girth = |u: f32| {
            let r = lerp(b.r0, b.r1, u);
            match b.level {
                0 => {
                    r * (1.0 + 0.16 * smoothstep(0.70, 0.94, u))
                        * (1.0 - ((u - 1.0) / dome + 1.0).clamp(0.0, 0.999).powi(2)).sqrt()
                }
                1 => r * (1.0 + 0.85 * (-u * len / (b.r0 * 2.6)).exp()),
                _ => r * (1.0 + 0.45 * (-u * len / (b.r0 * 3.0)).exp()),
            }
        };
        g.stem(
            &path,
            girth,
            sides,
            |u, p| wind(bend(p), 0.0, ph, if b.level >= 3 { 0.12 * (lv - 2.0) * u } else { 0.0 }),
            |_| bark(b.r0, lerp(0.75, 0.60, (lv / 4.0).min(1.0))),
            len,
        );
        if b.level == 0 {
            for v in g.v[v0..].iter_mut().take_while(|_| t.buttress > 0.0) {
                let y = v.pos[1].max(0.0);
                let a = v.pos[2].atan2(v.pos[0]);
                let w = a * 5.0 + seed as f32 + 0.9 * (a * 2.0 + seed as f32).sin();
                let lobe = (0.5 + 0.5 * w.cos()).powf(1.8);
                let k = (-y * lerp(5.5, 1.9, lobe) / t.buttress.max(0.4)).exp() * t.buttress;
                let f = 1.0 + k * (0.10 + 2.5 * lobe) + 0.10 * lobe * (-y * 0.6).exp();
                v.pos[0] *= f;
                v.pos[2] *= f;
                v.tint[1] = u8n(lerp(0.40 + 0.4 * lobe, 0.8, (y / 1.2).min(1.0)));
            }
            round(&mut g.v[v0..], sides);
        }
    }

    let (keep, grow) = q3(q, [(1.0, 1.0), (0.5, 1.38), (0.19, 2.05)]);
    let mut rng = Rng::new(seed ^ 0x1EAF);
    for (tp, td) in &sk.tips {
        // the cluster's own numbers, then those of its leaves
        let ph = rng.f();
        let hue0 = rng.r(t.hue.0, t.hue.1);
        let o = (*tp - cen) / rad;
        let depth = o.length();
        let crown_n = (o / rad * t.spread).normalize_or(Vec3::Y);
        let b = bend(*tp);
        for (_, mut rng) in kept(t.leaves, keep, &mut rng) {
            let e = rng.in_ball();
            let e = vec3(e.x, e.y * 0.62, e.z);
            let lp = *tp + e * t.cluster_r;
            let out = (e + vec3(0.0, 0.25, 0.0)).normalize_or(Vec3::Y);
            let dir = (out * 0.75 + *td * 0.25 + rng.unit() * 0.55 - Vec3::Y * 0.28).normalize_or(Vec3::X);
            let up = (Vec3::Y * 0.9 + out * 0.35 + rng.unit() * 0.50).normalize_or(Vec3::Y);
            let len = t.leaf * rng.r(0.70, 1.25) * grow;
            let shell = smoothstep(0.35, 1.0, e.length());
            let ao = lerp(0.42, 1.0, smoothstep(0.45, 1.05, depth))
                * lerp(0.58, 1.0, shell)
                * lerp(0.80, 1.0, 0.5 + 0.5 * e.y);
            let soft = (crown_n * 0.45 + out * 0.55).normalize_or(Vec3::Y);
            g.leaf2(
                lp,
                dir,
                up,
                len,
                len * t.aspect,
                0.30,
                wind(b, 0.35, ph, 0.55),
                wind(b, 1.0, ph + rng.f() * 0.25, 0.60),
                tint((hue0 + rng.s(0.16)).clamp(0.0, 1.0), ao, t.mat, rng.f().powi(12)),
                Some((soft, 0.42)),
            );
        }
    }
    g
}

/// Light a tube anew after its rings of `sides` + 1 points were pushed about.
fn round(v: &mut [FVert], sides: usize) {
    let w = sides + 1;
    let p: Vec<Vec3> = v.iter().map(|v| v.pos.into()).collect();
    for (k, v) in v.iter_mut().enumerate() {
        let (row, j) = (k / w * w, k % w);
        let around = p[row + if j == sides { 1 } else { j + 1 }] - p[row + if j == 0 { sides - 1 } else { j - 1 }];
        let along = p[if k + w < p.len() { k + w } else { k }] - p[k.checked_sub(w).unwrap_or(k)];
        v.nrm = pack_n(around.cross(along).normalize_or(Vec3::Y), 0.0);
    }
}

/// Trees for the middle distance and beyond: solid lobes wrapped in small
/// leaves. A branched crown at that range would need far more triangles to
/// look as full.
#[derive(Clone, Copy)]
pub struct Crown {
    pub height: f32,
    /// Crown radius.
    pub spread: f32,
    /// Height of the lowest lobes.
    pub base: f32,
    pub lobes: usize,
    pub leaves: usize,
    pub leaf: f32,
    pub trunk_r: f32,
    pub hue: (f32, f32),
}

pub fn crown(seed: u64, c: &Crown, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let rise = c.height - c.base;
    let mut lobes: Vec<(Vec3, f32, f32)> = vec![];
    for k in 0..c.lobes {
        let f = (k as f32 + 0.5) / c.lobes as f32;
        let el = (1.0 - 1.15 * f).clamp(-0.15, 0.98).asin();
        let d = dir_ae(k as f32 * GOLDEN + rng.s(0.35), el);
        let r = c.spread * rng.r(0.27, 0.44);
        let p =
            vec3(d.x * (c.spread - r * 0.8), c.base + d.y.max(-0.05) * (rise - r * 0.7), d.z * (c.spread - r * 0.8));
        lobes.push((p + rng.unit() * c.spread * 0.07, r, rng.f()));
    }
    let mut g = FMesh::default();
    let bend =
        |p: Vec3| (p.y.max(0.0) / c.height).powi(2) * 0.5 + (vec3(p.x, 0.0, p.z).length() / c.spread).powi(2) * 0.2;

    // trunk and the limbs that carry the lobes
    let sides = q3(q, [9, 6, 4]);
    let fork = vec3(rng.s(0.3), c.base * 0.62, rng.s(0.3));
    let path = [Vec3::ZERO, fork * vec3(0.6, 0.45, 0.6), fork, vec3(fork.x, c.base + rise * 0.25, fork.z)];
    g.stem(
        &path,
        |u| c.trunk_r * lerp(1.25, 0.55, u),
        sides,
        |u, _| wind(0.3 * u * u, 0.0, 0.0, 0.0),
        |_| bark(c.trunk_r, 0.6),
        c.base * 1.3,
    );
    for (p, r, ph) in lobes.iter().skip(c.lobes / 3).step_by(q + 1) {
        let mid = fork.lerp(*p, 0.5) - Vec3::Y * r * 0.25;
        g.stem(
            &[fork, mid, *p],
            |u| c.trunk_r * lerp(0.42, 0.10, u),
            (sides / 2).max(3),
            |_, p| wind(bend(p), 0.0, *ph, 0.0),
            |_| bark(c.trunk_r * 0.42, 0.45),
            4.0,
        );
    }
    // how deep a point sits among the other lobes
    let buried = |p: Vec3, own: usize| {
        lobes
            .iter()
            .enumerate()
            .filter(|(k, _)| *k != own)
            .map(|(_, l)| 1.0 - smoothstep(0.72, 1.35, (p - l.0).length() / l.1))
            .fold(0.0f32, f32::max)
    };
    // dark hearts, so no sky shows through the middle
    for (p, r, ph) in &lobes {
        let hue = lerp(c.hue.0, c.hue.1, *ph) * 0.5;
        let first = g.v.len();
        g.ball(*p, r * 0.70, q3(q, [9, 7, 6]), wind(bend(*p), 0.0, *ph, 0.0), tint(hue, 0.20, m::CANOPY, 0.0));
        for v in &mut g.v[first..] {
            let d = (Vec3::from(v.pos) - *p)
                * (0.86
                    + 0.28
                        * crate::util::hash01(
                            (v.pos[0] * 40.0) as i32,
                            (v.pos[1] * 40.0 + v.pos[2] * 97.0) as i32,
                            seed as u32,
                        ));
            v.pos = (*p + d).into();
        }
    }
    let total: f32 = lobes.iter().map(|l| l.1 * l.1).sum();
    let (keep, grow) = q3(q, [(1.0, 1.0), (0.44, 1.42), (0.18, 2.15)]);
    let size = c.leaf * grow;
    let mut rng = Rng::new(seed ^ 0x1EAF);
    for (k, (p, r, ph)) in lobes.iter().enumerate() {
        let hue0 = lerp(c.hue.0, c.hue.1, *ph);
        for (_, mut rng) in kept((c.leaves as f32 * r * r / total) as usize, keep, &mut rng) {
            let mut d = rng.unit();
            if d.y < -0.35 {
                d.y = -d.y;
            }
            let lp = *p + d * vec3(1.0, 0.86, 1.0) * *r * rng.r(0.74, 1.10);
            let dig = buried(lp, k);
            if dig > 0.80 {
                continue;
            }
            let dir = (d * 0.55 + rng.unit() * 0.75 - Vec3::Y * 0.25).normalize_or(d);
            let up = (d * 0.75 + Vec3::Y * 0.55 + rng.unit() * 0.45).normalize_or(d);
            let whole = (lp - Vec3::Y * c.base).normalize_or(Vec3::Y);
            let soft = (d * 0.62 + whole * 0.38).normalize_or(d);
            let ao = lerp(0.50, 1.0, 0.5 + 0.5 * d.y) * (1.0 - 0.55 * dig);
            let len = size * rng.r(0.75, 1.3);
            let b = bend(lp);
            let w = ph + rng.f() * 0.2;
            g.leaf2(
                lp,
                dir,
                up,
                len,
                len * 0.64,
                0.28,
                wind(b, 0.3, w, 0.4),
                wind(b, 0.8, w, 0.5),
                tint((hue0 + rng.s(0.2)).clamp(0.0, 1.0), ao, m::CANOPY, rng.f().powi(14)),
                Some((soft, 0.55)),
            );
        }
    }
    g
}

//! Climbers and hangers: ivy curtains, wall creepers, bougainvillea, lianas.
use super::broad::flower;
use super::*;

/// A curtain of trailing vines spilling over an edge.
///
/// Local frame: the edge runs along +X at y = 0, the wall drops along -Y and
/// faces +Z. Roof growth sits at z < 0.
#[derive(Clone, Copy)]
pub struct Curtain {
    pub width: f32,
    pub drop: f32,
    pub strands: usize,
    pub step: f32,
    pub leaf: f32,
    pub mat: u8,
    /// How far strands belly out from the wall.
    pub belly: f32,
    pub hue: (f32, f32),
    pub flower: Option<(u8, f32, f32)>,
    /// Shortest strands, as a share of the full drop.
    pub min: f32,
}

pub fn curtain(seed: u64, p: &Curtain, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    let grow = q3(q, [1.0, 1.4, 1.95]);
    let hw = p.width * 0.5;
    for (i, mut rng) in kept(p.strands, 1.0, &mut rng) {
        let x0 = lerp(-hw, hw, (i as f32 + rng.f()) / p.strands as f32);
        // clumped lengths give the ragged hem real curtains have
        let nz = 0.5 + 0.5 * fbm2(x0 * 0.9 + seed as f32 * 3.7, 1.3, 0, 3, seed as u32) * 1.5;
        let edge = smoothstep(hw, hw * 0.55, x0.abs());
        let len = p.drop
            * (p.min + (1.0 - p.min) * (nz.clamp(0.0, 1.0)).powf(1.25))
            * lerp(0.45, 1.0, edge)
            * rng.r(0.72, 1.12);
        let roof = rng.r(0.05, 0.55);
        let phase = rng.f();
        let start = vec3(x0, 0.02 + rng.f() * 0.05, -roof);
        let zoff = rng.r(0.015, 0.075) + p.belly * rng.f() * 0.5;
        let drift = rng.s(0.10);
        let total = roof + len;
        let step = 0.10;
        let steps = (total / step).ceil() as usize;
        let place = |s: usize| {
            let along = s as f32 * step;
            if s == 0 {
                start
            } else if along < roof {
                vec3(x0 + drift * 0.2 * along, 0.03 + 0.05 * (along * 9.0 + phase * 6.0).sin().abs(), -roof + along)
            } else {
                let d = along - roof;
                let bulge = p.belly * (1.0 - (-d * 5.0).exp()) * (1.0 - 0.35 * d / p.drop);
                vec3(
                    x0 + drift * d + 0.035 * (d * 5.0 + phase * 20.0).sin(),
                    0.03 - d,
                    zoff + bulge + 0.02 * (d * 7.0 + phase * 9.0).cos(),
                )
            }
        };
        let path: Vec<Vec3> = (0..=steps).map(place).collect();
        let hang = |c: Vec3| wind(give(-c.y, p.drop, 1.3), 0.0, phase, 0.05);
        if q == 0 {
            let thin: Vec<Vec3> = path.iter().step_by(2).copied().collect();
            g.stem(&thin, |t| 0.0036 * (1.0 - 0.5 * t), 3, |_, c| hang(c), |_| tint(0.4, 0.45, m::STEM, 0.3), total);
        }
        let leaves = (total / p.step) as usize;
        for (k, mut rng) in kept(leaves, q3(q, [1.0, 0.5, 0.25]), &mut rng) {
            let along = (k as f32 + rng.f()) / leaves as f32 * total;
            let fi = (along / step).min(steps as f32 - 0.001);
            let i0 = fi as usize;
            let c = path[i0].lerp(path[i0 + 1], fi.fract());
            let tip = along / total;
            let on_roof = along < roof;
            let s = if rng.chance(0.5) { 1.0 } else { -1.0 };
            let sz = p.leaf * rng.r(0.65, 1.25) * lerp(1.0, 0.55, tip.powi(3)) * grow;
            let (d, up, depth) = if on_roof {
                (vec3(s * rng.r(0.4, 1.0), rng.r(0.0, 0.5), rng.r(-0.5, 0.7)), vec3(rng.s(0.4), 1.0, rng.s(0.4)), 1.0)
            } else {
                let lift = rng.r(0.15, 0.65);
                (
                    vec3(s * rng.r(0.25, 0.95), -rng.r(0.35, 1.0), lift),
                    vec3(rng.s(0.45), rng.r(0.35, 0.9), 1.0),
                    smoothstep(0.0, 0.14, c.z),
                )
            };
            let w = hang(c);
            let petiole = d.normalize() * (0.012 + 0.02 * rng.f());
            if let Some((mat, share, size)) = p.flower
                && (!on_roof || rng.chance(0.5))
                && rng.chance(share * lerp(0.35, 1.35, tip))
            {
                for _ in 0..q3(q, [3, 2, 1]) {
                    let o = rng.in_ball() * 0.05;
                    let dir = (vec3(s * 0.4, 0.1, 1.0) + rng.unit() * 0.8).normalize();
                    let w = Wind { flutter: 0.6, bob: 0.1, ..w };
                    flower(&mut g, c + petiole + o + Vec3::Z * 0.03, dir, size * grow, 3, mat, w, q, &mut rng);
                }
                continue;
            }
            let shape = if p.flower.is_some() { Shape::Oval } else { Shape::Heart };
            let l = Leaf {
                len: sz,
                width: sz * rng.r(0.72, 0.92),
                fold: rng.r(0.10, 0.38),
                droop: rng.r(0.05, 0.44),
                twist: rng.s(0.3),
                rows: q3(q, [3, 2, 2]),
                shape,
            };
            let ao = lerp(0.42, 1.0, depth * rng.r(0.6, 1.0));
            let hue = (rng.r(p.hue.0, p.hue.1) + tip.powi(3) * 0.35).clamp(0.0, 1.0);
            let end = Wind { flutter: 0.95, phase: phase + 0.3 * rng.f(), bob: 0.1, ..w };
            let soft = (Vec3::Z * 0.7 + Vec3::Y * 0.7, if on_roof { 0.0 } else { 0.12 });
            g.leaf(c + petiole, d, up, &l, w, end, tint(hue, ao, p.mat, rng.f().powi(9)), Some(soft));
        }
    }
    g
}

/// Creeper that hugs a wall. Local frame: wall in the XY plane facing +Z,
/// rooted at y = 0 and climbing to `h`.
pub fn creeper(seed: u64, w: f32, h: f32, count: usize, leaf: f32, mat: u8, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    let grow = q3(q, [1.0, 1.4, 2.0]);
    let mut spots = vec![];
    for _ in 0..count * 12 {
        let x = rng.s(w * 0.5);
        let y = rng.f() * h;
        let nz = fbm2(x * 1.15 + seed as f32, y * 0.75, 0, 4, seed as u32) * 0.9;
        // coverage thins with height and toward the sides
        let cover = 0.62 - 0.95 * (y / h).powf(1.5) - 0.9 * smoothstep(0.55, 1.0, (x / (w * 0.5)).abs());
        if nz + cover >= rng.f() * 0.22 {
            spots.push((x, y));
            if spots.len() == count {
                break;
            }
        }
    }
    for (i, mut rng) in kept(spots.len(), q3(q, [1.0, 0.5, 0.25]), &mut rng) {
        let (x, y) = spots[i];
        let depth = rng.f();
        let sz = leaf * rng.r(0.6, 1.25) * grow;
        let a = rng.s(1.1);
        let d = vec3(a.sin(), -a.cos() * rng.r(0.5, 1.0), rng.r(0.05, 0.40));
        let up = vec3(rng.s(0.3), rng.r(0.15, 0.6), 1.0);
        let l = Leaf {
            len: sz,
            width: sz * rng.r(0.78, 0.98),
            fold: rng.r(0.05, 0.3),
            droop: rng.r(0.0, 0.29),
            twist: rng.s(0.2),
            rows: q3(q, [3, 2, 2]),
            shape: Shape::Heart,
        };
        let tone = tint(rng.r(0.05, 0.85), lerp(0.45, 1.0, depth), mat, rng.f().powi(8));
        g.leaf(
            vec3(x, y, 0.012 + 0.055 * depth),
            d,
            up,
            &l,
            wind(0.0, 0.0, 0.0, 0.0),
            wind(0.02, 0.75, rng.f(), 0.0),
            tone,
            None,
        );
    }
    if q == 0 {
        for _ in 0..(w * 6.0) as usize {
            let mut p = vec3(rng.s(w * 0.42), 0.0, 0.010);
            let mut path = vec![p];
            let hh = h * rng.r(0.3, 0.9);
            while p.y < hh {
                p += vec3(rng.s(0.10), 0.14, 0.0);
                path.push(p);
            }
            let l = path.len() as f32 * 0.14;
            g.stem(&path, |t| 0.0075 * (1.0 - 0.7 * t), 4, |_, _| wind(0.0, 0.0, 0.0, 0.0), |_| bark(0.0075, 0.6), l);
        }
    }
    g
}

/// Big glossy climber leaves wrapped around a trunk of radius `r`.
pub fn trunk_climber(seed: u64, r: f32, h: f32, count: usize, leaf: f32, mat: u8, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    for (i, mut rng) in kept(count, q3(q, [1.0, 0.625, 0.375]), &mut rng) {
        let y = h * (i as f32 + rng.f()) / count as f32;
        let a = i as f32 * GOLDEN + rng.s(0.5) + (y * 1.3).sin();
        let out = vec3(a.cos(), 0.0, a.sin());
        let t = y / h;
        let sz = leaf * rng.r(0.6, 1.2) * lerp(1.15, 0.6, t) * q3(q, [1.0, 1.25, 1.6]);
        let d =
            (out * rng.r(0.45, 0.9) - Vec3::Y * rng.r(0.1, 0.9) + vec3(-out.z, 0.0, out.x) * rng.s(0.7)).normalize();
        let base = out * (r + 0.02) + Vec3::Y * y;
        let ph = rng.f();
        let hub = base + (out + Vec3::Y * 0.4) * rng.r(0.05, 0.16);
        if q < 2 {
            g.stem(
                &[base, hub],
                |_| 0.005,
                3,
                |t, _| wind(0.02 * t, 0.0, ph, 0.1 * t),
                |_| tint(0.6, 0.5, m::STEM, 0.0),
                0.1,
            );
        }
        let l = Leaf {
            len: sz,
            width: sz * 0.74,
            fold: 0.24,
            droop: rng.r(0.29, 0.79),
            twist: rng.s(0.2),
            rows: q3(q, [6, 4, 2]),
            shape: Shape::Heart,
        };
        g.leaf(
            hub,
            d,
            (out * 0.9 + Vec3::Y * 0.8).normalize(),
            &l,
            wind(0.02, 0.0, ph, 0.1),
            wind(0.05, 0.55, ph, 0.3),
            tint(rng.r(0.1, 0.9), rng.r(0.65, 1.0), mat, rng.f().powi(8)),
            None,
        );
    }
    g
}

/// Bare hanging roots and lianas, dropping from y = 0.
pub fn lianas(seed: u64, w: f32, drop: f32, count: usize, leafy: f32, q: usize) -> FMesh {
    let mut rng = Rng::new(seed);
    let mut g = FMesh::default();
    for (_, mut rng) in kept(count, 1.0, &mut rng) {
        let x = rng.s(w * 0.5);
        let z = rng.s(w * 0.3);
        let len = drop * rng.r(0.35, 1.0);
        let ph = rng.f();
        let k = (len / q3(q, [0.25, 0.35, 0.6])).ceil() as usize + 1;
        let amp = rng.r(0.02, 0.09);
        let path: Vec<Vec3> = (0..=k)
            .map(|i| {
                let t = i as f32 / k as f32;
                vec3(x + amp * (t * 7.0 + ph * 9.0).sin(), -len * t, z + amp * (t * 5.0 + ph * 4.0).cos())
            })
            .collect();
        let r = rng.r(0.004, 0.013);
        let hang = |c: Vec3| wind(give(-c.y, drop, 1.4), 0.0, ph, 0.0);
        g.stem(&path, |t| r * (1.0 - 0.5 * t), q3(q, [5, 3, 3]), |_, c| hang(c), |_| bark(r, 0.7), len);
        let n = (len / 0.07 * leafy) as usize;
        for (j, mut rng) in kept(n, q3(q, [1.0, 0.625, 0.3]), &mut rng) {
            let fi = ((j as f32 + rng.f()) / n as f32 * k as f32).min(k as f32 - 0.001);
            let c = path[fi as usize].lerp(path[fi as usize + 1], fi.fract());
            let a = j as f32 * GOLDEN;
            let sz = rng.r(0.05, 0.10) * q3(q, [1.0, 1.3, 1.9]);
            let l = Leaf { len: sz, width: sz * 0.6, fold: 0.2, droop: 0.19, twist: 0.0, rows: 2, shape: Shape::Oval };
            let w = hang(c);
            g.leaf(
                c,
                vec3(a.cos(), -0.5, a.sin()),
                vec3(a.cos(), 1.0, a.sin()),
                &l,
                w,
                Wind { flutter: 0.9, ..w },
                tint(rng.r(0.2, 0.9), 0.9, m::IVY, 0.0),
                None,
            );
        }
    }
    g
}

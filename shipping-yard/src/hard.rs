//! Hard-surface geometry: shipping containers, yard props, crane, skyline.
use crate::mesh::{HMesh, grid, sphere};
use crate::util::*;
use glam::{Vec3, vec3};
use std::f32::consts::TAU;

shared_ids!(
    /// Hard materials.
    hm, "MAT_",
    PANEL = 0, FRAME = 1, GALV = 2, RUBBER = 3, WOOD = 4, HOLE = 5, TERRACOTTA = 6, PLASTIC = 7,
    RUST = 9, BULB = 10, CABLE = 11, SOIL = 12, TOWER = 13, ROPE = 14, METAL = 15, PLATE = 16,
);
shared_ids!(
    /// Sub-part flags carried in `mat[1]`: container parts, then one each for
    /// tyres, rusty steel once painted yellow, and towers without windows.
    hf, "PART_",
    NONE = 0, SIDE = 1, DOOR_R = 2, DOOR_L = 3, ROOF = 4, HAZARD = 5, END = 6,
    TREAD = 1, YELLOW = 2, PLAIN = 1,
);

pub const W: f32 = 2.438;
pub const H: f32 = 2.591;
pub const L20: f32 = 6.058;
pub const L40: f32 = 12.192;
pub const DOOR_W: f32 = 1.128;
pub const DOOR_H: f32 = 2.262;
pub const DOOR_Y: f32 = 0.150;

const AXES: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];

/// Trapezoid-corrugated sheet. Ridges run along `v`; the profile advances
/// along `u`. The outer plane is at `o`, recesses go `depth` along `-n`.
fn corrugated(
    g: &mut HMesh,
    o: Vec3,
    u: Vec3,
    v: Vec3,
    n: Vec3,
    wu: f32,
    hv: f32,
    period: f32,
    depth: f32,
    rows: usize,
    mat: [u8; 4],
) {
    let count = (wu / period).round().max(1.0);
    let per = wu / count;
    // fraction of the period where each facet ends: outer, slope, inner, slope
    let marks = [(0.0, 0.0), (0.26, 0.0), (0.50, 1.0), (0.76, 1.0), (1.0, 0.0)];
    for c in 0..count as usize {
        for k in 0..4 {
            let (f0, d0) = marks[k];
            let (f1, d1) = marks[k + 1];
            let (u0, u1) = ((c as f32 + f0) * per, (c as f32 + f1) * per);
            let (a, b) = (o + u * u0 - n * (d0 * depth), o + u * u1 - n * (d1 * depth));
            let nn = (b - a).cross(v).normalize_or(n);
            let nn = if nn.dot(n) < 0.0 { -nn } else { nn };
            let base = g.v.len() as u32;
            for r in 0..=rows {
                let t = r as f32 / rows as f32 * hv;
                g.push(a + v * t, nn, 1.0 - d0, [u0, t], mat);
                g.push(b + v * t, nn, 1.0 - d1, [u1, t], mat);
            }
            grid(&mut g.i, base, rows, 1);
        }
    }
}

/// Flat oval, used for the slots in corner castings.
fn oval(g: &mut HMesh, c: Vec3, u: Vec3, v: Vec3, ru: f32, rv: f32) {
    let n = u.cross(v);
    let mat = [hm::HOLE, 0, 0, 0];
    let b = g.push(c, n, 0.0, [0.0, 0.0], mat);
    let k = 12;
    for i in 0..=k {
        let a = i as f32 / k as f32 * TAU;
        g.push(c + u * (a.cos() * ru) + v * (a.sin() * rv), n, 0.0, [0.0, 0.0], mat);
    }
    for i in 0..k {
        g.i.extend([b, b + 1 + i, b + 2 + i]);
    }
}

/// Container shell without doors. Length along X, door end at +X, origin at
/// the centre of the base.
pub fn container_body(len: f32, lod: usize) -> HMesh {
    let mut g = HMesh::default();
    let (hx, hz) = (len * 0.5, W * 0.5);
    let fr = [hm::FRAME, 0, 0, 0];
    let rows = [6, 1][lod.min(1)];
    // corner posts
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            let c = vec3(sx * (hx - 0.075), H * 0.5, sz * (hz - 0.045));
            g.boxed_faces(c, vec3(0.075, H * 0.5 - 0.10, 0.045), AXES, fr, 0b110011);
        }
    }
    // corner castings with their twist-lock slots
    for sx in [-1.0f32, 1.0] {
        for sy in [0.0f32, 1.0] {
            for sz in [-1.0f32, 1.0] {
                let h = vec3(0.089, 0.059, 0.081);
                let c = vec3(
                    sx * (hx - h.x + 0.004),
                    if sy > 0.5 { H - h.y + 0.004 } else { h.y },
                    sz * (hz - h.z + 0.004),
                );
                g.boxed(c, h, AXES, [hm::FRAME, 0, 120, 0]);
                if lod == 0 {
                    let e = 0.0015;
                    oval(&mut g, c + Vec3::X * sx * (h.x + e), Vec3::Z * -sx, Vec3::Y, 0.024, 0.038);
                    oval(&mut g, c + Vec3::Z * sz * (h.z + e), Vec3::X * sz, Vec3::Y, 0.036, 0.027);
                    if sy > 0.5 {
                        oval(&mut g, c + Vec3::Y * (h.y + e), Vec3::X, -Vec3::Z, 0.062, 0.031);
                    }
                }
            }
        }
    }
    let ix = hx - 0.15;
    for sz in [-1.0f32, 1.0] {
        // top and bottom side rails
        g.boxed_faces(vec3(0.0, H - 0.035, sz * (hz - 0.032)), vec3(hx - 0.17, 0.033, 0.030), AXES, fr, 0b111100);
        g.boxed_faces(vec3(0.0, 0.092, sz * (hz - 0.024)), vec3(hx - 0.17, 0.078, 0.022), AXES, fr, 0b111100);
        // fork pockets
        if len < 8.0 {
            for px in [-1.03f32, 1.03] {
                let z = sz * (hz - 0.0005);
                let (a, b) = (vec3(px - 0.18, 0.030, z), vec3(px + 0.18, 0.145, z));
                let q = if sz > 0.0 {
                    [a, vec3(b.x, a.y, z), b, vec3(a.x, b.y, z)]
                } else {
                    [vec3(b.x, a.y, z), a, vec3(a.x, b.y, z), b]
                };
                g.quad(q, [[0.0; 2]; 4], [0.0; 4], [hm::HOLE, 0, 0, 0]);
            }
        }
        // side wall
        let o = vec3(-ix * sz, 0.17, sz * (hz - 0.008));
        corrugated(
            &mut g,
            o,
            Vec3::X * sz,
            Vec3::Y,
            Vec3::Z * sz,
            ix * 2.0,
            H - 0.17 - 0.068,
            0.278,
            0.036,
            rows,
            [hm::PANEL, hf::SIDE, 0, 0],
        );
    }
    // blind end
    g.boxed_faces(vec3(-hx + 0.03, H - 0.055, 0.0), vec3(0.028, 0.055, hz - 0.16), AXES, fr, 0b001110);
    g.boxed_faces(vec3(-hx + 0.03, 0.090, 0.0), vec3(0.028, 0.080, hz - 0.16), AXES, fr, 0b001110);
    corrugated(
        &mut g,
        vec3(-hx + 0.008, 0.17, -hz + 0.09),
        Vec3::Z,
        Vec3::Y,
        -Vec3::X,
        W - 0.18,
        H - 0.17 - 0.11,
        0.25,
        0.045,
        rows,
        [hm::PANEL, hf::END, 0, 0],
    );
    // door header and sill
    g.boxed_faces(
        vec3(hx - 0.045, H - 0.075, 0.0),
        vec3(0.043, 0.073, hz - 0.155),
        AXES,
        [hm::FRAME, hf::HAZARD, 0, 0],
        0b001111,
    );
    g.boxed_faces(vec3(hx - 0.045, 0.075, 0.0), vec3(0.043, 0.075, hz - 0.155), AXES, fr, 0b001111);
    // roof, ribs across the width
    corrugated(
        &mut g,
        vec3(-hx + 0.10, H - 0.006, hz - 0.062),
        Vec3::X,
        -Vec3::Z,
        Vec3::Y,
        len - 0.20,
        W - 0.124,
        0.209,
        0.020,
        [4, 1][lod.min(1)],
        [hm::PANEL, hf::ROOF, 0, 0],
    );
    // floor
    g.boxed_faces(vec3(0.0, 0.135, 0.0), vec3(hx - 0.05, 0.014, hz - 0.05), AXES, [hm::WOOD, 0, 0, 0], 0b001100);
    if lod == 0 {
        // rain lip over the doors
        g.boxed(vec3(hx + 0.012, H - 0.018, 0.0), vec3(0.018, 0.006, hz - 0.17), AXES, fr);
    }
    g
}

/// One door leaf, hinge line on the Y axis, facing +Z. The left leaf extends to
/// +X; the right one, which carries the data panel, is its mirror toward -X.
pub fn door_leaf(right: bool, lod: usize) -> HMesh {
    let mut g = HMesh::default();
    let flag = if right { hf::DOOR_R } else { hf::DOOR_L };
    let mat = [hm::PANEL, flag, 0, 0];
    let (w, h) = (DOOR_W, DOOR_H);
    let edge = 0.062;
    let depth = 0.030;
    // skin: a flat border with stepped horizontal swages inside
    let mut y0 = 0.0;
    let bands = 5;
    let ph = (h - 2.0 * edge) / bands as f32;
    let row = |g: &mut HMesh, y0: f32, z0: f32, y1: f32, z1: f32| {
        let n = vec3(0.0, z0 - z1, y1 - y0).normalize_or(Vec3::Z);
        let (x0, x1) = (edge, w - edge);
        let b = g.v.len() as u32;
        let ao = |z: f32| 1.0 + z / depth * 0.95;
        g.push(vec3(x0, y0, z0), n, ao(z0), [x0, y0], mat);
        g.push(vec3(x1, y0, z0), n, ao(z0), [x1, y0], mat);
        g.push(vec3(x1, y1, z1), n, ao(z1), [x1, y1], mat);
        g.push(vec3(x0, y1, z1), n, ao(z1), [x0, y1], mat);
        g.i.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
        // close the ends of the swage
        if z0 < 0.0 || z1 < 0.0 {
            for (x, s) in [(x0, 1.0f32), (x1, -1.0)] {
                let nn = Vec3::X * s;
                let b = g.v.len() as u32;
                for (yy, zz) in [(y0, z0), (y0, 0.0), (y1, 0.0), (y1, z1)] {
                    g.push(vec3(x, yy, zz), nn, 0.3, [x, yy], mat);
                }
                g.i.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
            }
        }
    };
    row(&mut g, 0.0, 0.0, edge, 0.0);
    y0 += edge;
    for _ in 0..bands {
        let s = 0.030;
        let (a, b, c, d) = (y0 + ph * 0.16, y0 + ph * 0.16 + s, y0 + ph * 0.84 - s, y0 + ph * 0.84);
        row(&mut g, y0, 0.0, a, 0.0);
        row(&mut g, a, 0.0, b, -depth);
        row(&mut g, b, -depth, c, -depth);
        row(&mut g, c, -depth, d, 0.0);
        row(&mut g, d, 0.0, y0 + ph, 0.0);
        y0 += ph;
    }
    row(&mut g, y0, 0.0, h, 0.0);
    // side borders and the leaf thickness
    for (x0, x1) in [(0.0, edge), (w - edge, w)] {
        g.quad(
            [vec3(x0, 0.0, 0.0), vec3(x1, 0.0, 0.0), vec3(x1, h, 0.0), vec3(x0, h, 0.0)],
            [[x0, 0.0], [x1, 0.0], [x1, h], [x0, h]],
            [1.0; 4],
            mat,
        );
    }
    g.boxed_faces(
        vec3(w * 0.5, h * 0.5, -0.0285),
        vec3(w * 0.5, h * 0.5, 0.0285),
        AXES,
        [hm::PANEL, hf::NONE, 0, 0],
        0b101111,
    );
    let rub = [hm::RUBBER, 0, 0, 0];
    let e = 0.0025;
    g.boxed_faces(vec3(w - 0.004, h * 0.5, e), vec3(0.009, h * 0.5, 0.004), AXES, rub, 0b010011);
    g.boxed_faces(vec3(0.010, h * 0.5, e), vec3(0.007, h * 0.5, 0.003), AXES, rub, 0b010011);
    g.boxed_faces(vec3(w * 0.5, h - 0.006, e), vec3(w * 0.5, 0.007, 0.003), AXES, rub, 0b011100);
    g.boxed_faces(vec3(w * 0.5, 0.006, e), vec3(w * 0.5, 0.007, 0.003), AXES, rub, 0b011100);
    // locking gear
    let galv = [hm::GALV, 0, 0, 0];
    let fr = [hm::FRAME, 0, 0, 0];
    let bars = [0.295f32, 0.850];
    for (bi, &x) in bars.iter().enumerate() {
        let z = 0.044;
        let sides = [10, 4][lod.min(1)];
        g.tube(&[vec3(x, -0.075, z), vec3(x, h * 0.5, z), vec3(x, h + 0.075, z)], |_| 0.0172, sides, galv, false);
        for y in [-0.075f32, h + 0.075] {
            g.boxed(vec3(x, y, z - 0.006), vec3(0.030, 0.034, 0.030), AXES, galv);
            if lod == 0 {
                for s in [-1.0f32, 1.0] {
                    g.boxed(vec3(x + s * 0.052, y, z - 0.018), vec3(0.014, 0.046, 0.024), AXES, fr);
                }
            }
        }
        if lod == 0 {
            for y in [0.28f32, 0.80, 1.42, 1.96] {
                g.boxed(vec3(x, y, 0.024), vec3(0.052, 0.024, 0.024), AXES, fr);
                g.boxed(vec3(x, y, 0.056), vec3(0.028, 0.020, 0.010), AXES, galv);
            }
            // handle lies flat across the door with its keeper
            let hy = 0.985 + 0.10 * bi as f32;
            let s = if bi == 0 { 1.0 } else { -1.0 };
            g.boxed(vec3(x, hy, z), vec3(0.028, 0.030, 0.026), AXES, galv);
            g.boxed(vec3(x + s * 0.20, hy, z + 0.018), vec3(0.18, 0.016, 0.0055), AXES, galv);
            g.boxed(vec3(x + s * 0.335, hy, 0.034), vec3(0.038, 0.034, 0.028), AXES, fr);
        }
    }
    if lod == 0 {
        for y in [0.14f32, 0.74, 1.50, 2.10] {
            g.boxed(vec3(0.030, y, 0.012), vec3(0.055, 0.058, 0.012), AXES, fr);
            g.tube(&[vec3(-0.012, y - 0.062, 0.016), vec3(-0.012, y + 0.062, 0.016)], |_| 0.014, 7, galv, true);
        }
        if right {
            g.boxed(vec3(0.565, 0.703, -0.026), vec3(0.092, 0.115, 0.004), AXES, [hm::PLATE, 0, 0, 0]);
            g.boxed(vec3(0.565, 0.300, -0.028), vec3(0.055, 0.045, 0.002), AXES, [hm::PLATE, 0, 90, 0]);
        } else {
            g.boxed(vec3(0.585, 1.950, -0.028), vec3(0.070, 0.055, 0.002), AXES, [hm::PLATE, 0, 180, 0]);
            g.boxed(vec3(0.565, 0.720, -0.028), vec3(0.060, 0.045, 0.002), AXES, [hm::PLATE, 0, 90, 0]);
        }
    }
    if right {
        // mirror so the hinge stays at x = 0 and the leaf runs toward -X
        for v in &mut g.v {
            v.pos[0] = -v.pos[0];
            v.nrm[0] = -v.nrm[0];
        }
    }
    g
}

// ---------------------------------------------------------------- props

/// Tapered pot with a rolled rim and soil. `r` is the rim radius.
pub fn pot(r: f32, h: f32, mat: u8) -> HMesh {
    let mut g = HMesh::default();
    let mt = [mat, 0, 0, 0];
    let b = r * 0.70;
    let rim = h * 0.17;
    g.lathe(
        &[
            (0.0, 0.0),
            (b, 0.0),
            (r * 0.93, h - rim),
            (r * 1.02, h - rim),
            (r * 1.03, h - 0.008),
            (r, h),
            (r * 0.90, h),
            (r * 0.88, h - 0.045),
        ],
        22,
        mt,
    );
    g.lathe(&[(r * 0.88, h - 0.045), (r * 0.5, h - 0.030), (0.0, h - 0.022)], 14, [hm::SOIL, 0, 0, 0]);
    g
}

pub fn drum(rusty: bool, open: bool) -> HMesh {
    let mut g = HMesh::default();
    let mt = [if rusty { hm::RUST } else { hm::METAL }, 0, 0, 0];
    let (r, h) = (0.292, 0.880);
    let mut prof = vec![(0.0, 0.015), (r - 0.012, 0.015), (r + 0.004, 0.0), (r + 0.004, 0.018), (r, 0.022)];
    for y in [0.295, 0.585] {
        prof.extend([(r, y - 0.018), (r + 0.011, y - 0.006), (r + 0.011, y + 0.006), (r, y + 0.018)]);
    }
    prof.extend([(r, h - 0.022), (r + 0.004, h - 0.018), (r + 0.004, h), (r - 0.012, h)]);
    if open {
        prof.push((r - 0.012, h - 0.10));
        g.lathe(&prof, 26, mt);
        g.lathe(&[(r - 0.012, h - 0.10), (0.0, h - 0.07)], 16, [hm::SOIL, 0, 0, 0]);
    } else {
        prof.extend([(r - 0.012, h - 0.018), (0.0, h - 0.018)]);
        g.lathe(&prof, 26, mt);
        g.tube(&[vec3(0.17, h - 0.02, 0.0), vec3(0.17, h - 0.002, 0.0)], |_| 0.034, 10, [hm::GALV, 0, 0, 0], true);
    }
    g
}

pub fn pallet() -> HMesh {
    let mut g = HMesh::default();
    let mut rng = Rng::new(11);
    let wd = [hm::WOOD, 0, 0, 0];
    for i in 0..7 {
        let x = -0.55 + i as f32 * (1.10 / 6.0);
        let p = rng.r(0.0, 1.0);
        g.boxed(
            vec3(x + rng.s(0.006), 0.133 + rng.s(0.002), 0.0),
            vec3(0.047, 0.011, 0.50),
            AXES,
            [hm::WOOD, 0, (p * 255.0) as u8, 0],
        );
    }
    for z in [-0.45f32, 0.0, 0.45] {
        g.boxed(vec3(0.0, 0.066, z), vec3(0.60, 0.045, 0.045), AXES, wd);
        g.boxed(vec3(0.0, 0.011, z), vec3(0.60, 0.011, 0.055), AXES, wd);
    }
    g
}

pub fn crate_box(sx: f32, sy: f32, sz: f32) -> HMesh {
    let mut g = HMesh::default();
    let mut rng = Rng::new((sx * 1000.0) as u64);
    let t = 0.011;
    let n = (sy / 0.115).round().max(2.0) as usize;
    let ph = sy / n as f32;
    let tone = |rng: &mut Rng| [hm::WOOD, 0, (rng.f() * 255.0) as u8, 0];
    for i in 0..n {
        let y = (i as f32 + 0.5) * ph;
        for s in [-1.0f32, 1.0] {
            let m = tone(&mut rng);
            g.boxed(vec3(rng.s(0.003), y, s * (sz * 0.5 - t)), vec3(sx * 0.5, ph * 0.45, t), AXES, m);
            let m = tone(&mut rng);
            g.boxed(vec3(s * (sx * 0.5 - t), y, rng.s(0.003)), vec3(t, ph * 0.45, sz * 0.5 - t * 2.0), AXES, m);
        }
    }
    for a in [-1.0f32, 1.0] {
        for b in [-1.0f32, 1.0] {
            let m = tone(&mut rng);
            g.boxed(
                vec3(a * (sx * 0.5 - 0.04), sy * 0.5, b * (sz * 0.5 - 0.04)),
                vec3(0.024, sy * 0.5, 0.024),
                AXES,
                m,
            );
        }
    }
    g.boxed_faces(vec3(0.0, 0.015, 0.0), vec3(sx * 0.48, 0.012, sz * 0.48), AXES, [hm::WOOD, 0, 60, 0], 0b001100);
    g.boxed_faces(vec3(0.0, sy * 0.80, 0.0), vec3(sx * 0.46, 0.005, sz * 0.46), AXES, [hm::SOIL, 0, 0, 0], 0b000100);
    g
}

pub fn tyre() -> HMesh {
    let mut g = HMesh::default();
    let (rr, r) = (0.40, 0.125);
    let prof: Vec<(f32, f32)> = (0..=14)
        .map(|i| {
            let a = i as f32 / 14.0 * TAU * 0.80 + TAU * 0.60;
            let k = 1.0 + 0.10 * (a * 2.0).cos();
            (rr + r * 1.15 * a.cos() * k * 0.95, r + r * a.sin() * 0.96)
        })
        .collect();
    g.lathe(&prof, 30, [hm::RUBBER, hf::TREAD, 0, 0]);
    g
}

pub fn watering_can() -> HMesh {
    let mut g = HMesh::default();
    let mt = [hm::GALV, 0, 0, 0];
    g.lathe(
        &[
            (0.0, 0.0),
            (0.112, 0.0),
            (0.116, 0.010),
            (0.110, 0.016),
            (0.104, 0.170),
            (0.110, 0.176),
            (0.100, 0.185),
            (0.048, 0.215),
            (0.050, 0.222),
        ],
        22,
        mt,
    );
    g.tube(
        &[vec3(0.095, 0.045, 0.0), vec3(0.19, 0.115, 0.0), vec3(0.275, 0.235, 0.0)],
        |t| 0.020 - 0.007 * t,
        10,
        mt,
        false,
    );
    let d = vec3(0.7, 0.72, 0.0).normalize();
    g.tube(&[vec3(0.270, 0.230, 0.0), vec3(0.270, 0.230, 0.0) + d * 0.045], |t| 0.014 + 0.032 * t, 14, mt, true);
    let hp: Vec<Vec3> = (0..=10)
        .map(|i| {
            let a = lerp(-0.45, 2.55, i as f32 / 10.0);
            vec3(-0.075 - 0.085 * a.cos(), 0.155 + 0.105 * a.sin(), 0.0)
        })
        .collect();
    g.tube(&hp, |_| 0.0075, 8, mt, true);
    g
}

pub fn ladder(h: f32) -> HMesh {
    let mut g = HMesh::default();
    let mt = [hm::RUST, 0, 40, 0];
    for s in [-1.0f32, 1.0] {
        g.tube(&[vec3(s * 0.20, 0.0, 0.0), vec3(s * 0.20, h, 0.0)], |_| 0.016, 7, mt, true);
    }
    for i in 0..(h / 0.28) as usize {
        let y = 0.22 + i as f32 * 0.28;
        g.tube(&[vec3(-0.20, y, 0.0), vec3(0.20, y, 0.0)], |_| 0.011, 6, mt, false);
    }
    g
}

/// Wooden cable drum lying on its side or standing as a table.
pub fn spool() -> HMesh {
    let mut g = HMesh::default();
    let wd = [hm::WOOD, 0, 110, 0];
    for y in [0.0f32, 0.62] {
        g.lathe(&[(0.05, y), (0.52, y), (0.52, y + 0.055), (0.05, y + 0.055)], 28, wd);
    }
    g.lathe(&[(0.21, 0.055), (0.21, 0.62)], 20, [hm::WOOD, 0, 40, 0]);
    g
}

/// Slatted bench made from pallet wood.
pub fn bench() -> HMesh {
    let mut g = HMesh::default();
    let mut rng = Rng::new(5);
    for i in 0..5 {
        let z = -0.19 + i as f32 * 0.095;
        g.boxed(vec3(0.0, 0.44, z), vec3(0.78, 0.014, 0.040), AXES, [hm::WOOD, 0, (rng.f() * 255.0) as u8, 0]);
    }
    for i in 0..4 {
        let y = 0.58 + i as f32 * 0.105;
        g.boxed(
            vec3(0.0, y, -0.235 - 0.05 * i as f32),
            vec3(0.78, 0.042, 0.012),
            AXES,
            [hm::WOOD, 0, (rng.f() * 255.0) as u8, 0],
        );
    }
    for s in [-1.0f32, 1.0] {
        let wd = [hm::WOOD, 0, 30, 0];
        g.beam(vec3(s * 0.66, 0.0, 0.18), vec3(s * 0.66, 0.43, 0.18), 0.06, 0.06, wd);
        g.beam(vec3(s * 0.66, 0.0, -0.18), vec3(s * 0.66, 0.96, -0.42), 0.06, 0.06, wd);
        g.beam(vec3(s * 0.66, 0.40, -0.22), vec3(s * 0.66, 0.40, 0.22), 0.05, 0.06, wd);
    }
    g
}

/// Iron mooring bollard.
pub fn bollard() -> HMesh {
    let mut g = HMesh::default();
    g.lathe(
        &[
            (0.34, 0.0),
            (0.34, 0.05),
            (0.19, 0.10),
            (0.165, 0.36),
            (0.20, 0.44),
            (0.285, 0.50),
            (0.30, 0.56),
            (0.25, 0.63),
            (0.0, 0.66),
        ],
        26,
        [hm::RUST, 0, 20, 0],
    );
    let coil: Vec<Vec3> = (0..=70)
        .map(|i| {
            let t = i as f32 / 70.0;
            let a = t * TAU * 3.4;
            vec3(a.cos() * 0.205, 0.13 + t * 0.20, a.sin() * 0.205)
        })
        .collect();
    g.tube(&coil, |_| 0.026, 7, [hm::ROPE, 0, 0, 0], true);
    g
}

/// Lumpy planting bed used on container roofs and around trunks.
pub fn mound(seed: u64, r: f32, h: f32) -> HMesh {
    let mut g = HMesh::default();
    let (rings, seg) = (6usize, 22usize);
    let mat = [hm::SOIL, 0, 0, 0];
    let f = |a: f32, q: f32| -> Vec3 {
        let e = 1.0 + 0.28 * perlin2(a.cos() * 1.6 + 9.0, a.sin() * 1.6 + seed as f32, 0, 5);
        let rr = r * q * e;
        let y = h
            * (1.0 - q * q).max(0.0).powf(0.8)
            * (1.0 + 0.4 * perlin2(rr * a.cos() * 2.4, rr * a.sin() * 2.4 + seed as f32, 0, 9));
        vec3(rr * a.cos(), y - 0.01, rr * a.sin())
    };
    let b = g.v.len() as u32;
    for i in 0..=rings {
        let q = (i as f32 / rings as f32).max(0.01);
        for j in 0..=seg {
            let a = j as f32 / seg as f32 * TAU;
            let da = f(a + 0.05, q) - f(a - 0.05, q);
            let dq = f(a, (q + 0.05).min(1.0)) - f(a, (q - 0.05).max(0.0));
            let n = da.cross(dq).normalize_or(Vec3::Y);
            let p = f(a, q);
            g.push(p, if n.y < 0.0 { -n } else { n }, 1.0, [p.x, p.z], mat);
        }
    }
    grid(&mut g.i, b, rings, seg);
    g
}

/// Point `t` of the way along a line that hangs through by `sag` in the middle.
fn on_cable(a: Vec3, b: Vec3, sag: f32, t: f32) -> Vec3 {
    a.lerp(b, t) - Vec3::Y * (sag * 4.0 * t * (1.0 - t))
}

/// String of festoon bulbs along a hanging cable, in world space. Returns bulb centres.
pub fn festoon(g: &mut HMesh, a: Vec3, b: Vec3, sag: f32, spacing: f32) -> Vec<Vec3> {
    let span = (b - a).length();
    let n = (span / 0.35).ceil() as usize;
    let path: Vec<Vec3> = (0..=n).map(|i| on_cable(a, b, sag, i as f32 / n as f32)).collect();
    g.tube(&path, |_| 0.0055, 5, [hm::CABLE, 0, 0, 0], false);
    let k = (span / spacing).floor().max(1.0) as usize;
    let mut out = vec![];
    for i in 0..k {
        let t = (i as f32 + 0.5) / k as f32;
        let p = on_cable(a, b, sag, t);
        g.tube(&[p, p - Vec3::Y * 0.045, p - Vec3::Y * 0.085], |t| 0.008 + 0.008 * t, 7, [hm::CABLE, 0, 0, 0], true);
        let c = p - Vec3::Y * 0.122;
        let base = g.v.len() as u32;
        let (seg, rings) = (10, 6);
        for (n, _) in sphere(rings, seg) {
            g.push(c + n * vec3(0.036, 0.044, 0.036), n, 1.0, [0.0, 0.0], [hm::BULB, 0, 0, 0]);
        }
        grid(&mut g.i, base, rings, seg);
        out.push(c);
    }
    out
}

/// Plain hanging cable.
pub fn cable(g: &mut HMesh, a: Vec3, b: Vec3, sag: f32, r: f32, mat: u8) {
    let n = ((b - a).length() / 0.5).ceil().max(4.0) as usize;
    let path: Vec<Vec3> = (0..=n).map(|i| on_cable(a, b, sag, i as f32 / n as f32)).collect();
    g.tube(&path, |_| r, 5, [mat, 0, 0, 0], false);
}

fn lattice(g: &mut HMesh, a: Vec3, b: Vec3, w: f32, h: f32, bays: usize, t: f32, mat: [u8; 4]) {
    let d = (b - a).normalize();
    let s = perp(d);
    let u = s.cross(d);
    let cs = [s * w + u * h, s * w - u * h, s * -w - u * h, s * -w + u * h];
    for c in cs {
        g.beam(a + c * 0.5, b + c * 0.5, t, t, mat);
    }
    for i in 0..bays {
        let (p, q) = (a.lerp(b, i as f32 / bays as f32), a.lerp(b, (i + 1) as f32 / bays as f32));
        for k in 0..4 {
            let (c0, c1) = (cs[k] * 0.5, cs[(k + 1) % 4] * 0.5);
            if i % 2 == 0 {
                g.beam(p + c0, q + c1, t * 0.55, t * 0.55, mat);
            } else {
                g.beam(p + c1, q + c0, t * 0.55, t * 0.55, mat);
            }
        }
    }
}

/// Rail-mounted gantry crane straddling the stacks. Span along X.
pub fn gantry(span: f32, height: f32) -> HMesh {
    let mut g = HMesh::default();
    let mt = [hm::RUST, hf::YELLOW, 0, 0];
    let (hx, hz) = (span * 0.5, 4.2);
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            g.beam(vec3(sx * hx, 0.9, sz * hz), vec3(sx * (hx - 0.4), height, sz * (hz - 1.1)), 0.52, 0.62, mt);
            g.boxed(vec3(sx * hx, 0.55, sz * hz), vec3(0.42, 0.38, 1.25), AXES, mt);
            for k in [-0.8f32, 0.8] {
                g.tube(
                    &[vec3(sx * hx - 0.16, 0.30, sz * hz + k), vec3(sx * hx + 0.16, 0.30, sz * hz + k)],
                    |_| 0.30,
                    14,
                    [hm::RUST, 0, 0, 0],
                    true,
                );
            }
        }
        g.beam(vec3(sx * hx, 1.25, -hz), vec3(sx * hx, 1.25, hz), 0.42, 0.55, mt);
        g.beam(
            vec3(sx * (hx - 0.2), height * 0.62, -hz + 0.7),
            vec3(sx * (hx - 0.2), height * 0.62, hz - 0.7),
            0.30,
            0.38,
            mt,
        );
        g.beam(vec3(sx * hx, 1.4, -hz), vec3(sx * (hx - 0.2), height * 0.62, hz - 0.7), 0.16, 0.16, mt);
    }
    for sz in [-1.0f32, 1.0] {
        g.beam(vec3(-hx - 5.5, height + 0.5, sz * 2.4), vec3(hx + 5.5, height + 0.5, sz * 2.4), 0.55, 1.15, mt);
        // walkway rail
        for i in 0..=(span as usize + 10) / 2 {
            let x = -hx - 5.0 + i as f32 * 2.0;
            g.beam(vec3(x, height + 1.05, sz * 2.9), vec3(x, height + 2.05, sz * 2.9), 0.045, 0.045, mt);
        }
        for y in [1.55f32, 2.05] {
            g.beam(vec3(-hx - 5.0, height + y, sz * 2.9), vec3(hx + 5.0, height + y, sz * 2.9), 0.045, 0.045, mt);
        }
    }
    for x in [-hx - 5.2, -hx * 0.5, 0.0, hx * 0.5, hx + 5.2] {
        g.beam(vec3(x, height + 0.4, -2.4), vec3(x, height + 0.4, 2.4), 0.35, 0.45, mt);
    }
    // trolley, cab and a spreader still hanging on its ropes
    let tx = hx * 0.36;
    g.boxed(vec3(tx, height + 1.55, 0.0), vec3(1.5, 0.45, 2.5), AXES, mt);
    g.boxed(vec3(tx - 0.4, height + 2.3, 0.6), vec3(0.8, 0.5, 0.9), AXES, [hm::METAL, 0, 0, 0]);
    g.boxed(vec3(tx + 2.1, height - 1.0, 1.4), vec3(0.75, 0.95, 0.85), AXES, mt);
    let sy = height * 0.60;
    for a in [-1.0f32, 1.0] {
        for b in [-1.0f32, 1.0] {
            g.tube(
                &[vec3(tx + a * 0.8, height + 1.2, b * 0.9), vec3(tx + a * 0.9, sy, b * 0.8)],
                |_| 0.018,
                4,
                [hm::CABLE, 0, 0, 0],
                false,
            );
        }
    }
    g.boxed(vec3(tx, sy, 0.0), vec3(1.2, 0.20, 1.05), AXES, [hm::RUST, hf::YELLOW, 0, 0]);
    g.boxed(vec3(tx, sy - 0.28, 0.0), vec3(0.18, 0.12, 3.0), AXES, [hm::RUST, hf::YELLOW, 0, 0]);
    for s in [-1.0f32, 1.0] {
        g.boxed(vec3(tx, sy - 0.30, s * 2.95), vec3(1.2, 0.14, 0.14), AXES, [hm::RUST, hf::YELLOW, 0, 0]);
    }
    g
}

/// Distant city: towers, ship-to-shore cranes and a luffing crane, hazed by the
/// atmosphere. Built in world space around the yard.
pub fn skyline(seed: u64) -> HMesh {
    let mut g = HMesh::default();
    let mut rng = Rng::new(seed);
    let place = |az: f32, r: f32| vec3(az.sin() * r, 0.0, -az.cos() * r);
    for i in 0..46 {
        // denser toward the north-west, like a downtown across the harbour
        let az = if i < 26 { rng.r(-1.15, -0.10) } else { rng.r(-0.1, 1.6) };
        let r = rng.r(420.0, 900.0);
        let c = place(az, r);
        let k = rng.f();
        let h = if i < 26 { lerp(45.0, 215.0, k * k) } else { lerp(18.0, 80.0, k * k) };
        let (w, d) = (rng.r(11.0, 24.0), rng.r(11.0, 24.0));
        let mat = [hm::TOWER, 0, (rng.f() * 255.0) as u8, 0];
        let ang = rng.f() * 1.5;
        let bx = [vec3(ang.cos(), 0.0, ang.sin()), Vec3::Y, vec3(-ang.sin(), 0.0, ang.cos())];
        g.boxed(c + Vec3::Y * h * 0.5, vec3(w, h * 0.5, d), bx, mat);
        if h > 90.0 {
            g.boxed(c + Vec3::Y * (h + 7.0), vec3(w * 0.72, 8.0, d * 0.72), bx, mat);
            if rng.chance(0.6) {
                g.boxed(c + Vec3::Y * (h + 28.0), vec3(0.7, 16.0, 0.7), bx, [hm::TOWER, hf::PLAIN, 0, 0]);
            }
        }
    }
    let mt = [hm::TOWER, hf::PLAIN, 40, 0];
    // ship-to-shore cranes along the quay
    for (az, r, up) in [(0.34f32, 190.0f32, true), (0.50, 205.0, true), (0.67, 225.0, false), (-0.62, 240.0, true)] {
        let c = place(az, r);
        let f = vec3(-az.cos(), 0.0, -az.sin());
        let s = vec3(-f.z, 0.0, f.x);
        for a in [-1.0f32, 1.0] {
            for b in [-1.0f32, 1.0] {
                g.beam(c + f * a * 9.0 + s * b * 8.0, c + f * a * 8.0 + s * b * 6.5 + Vec3::Y * 38.0, 1.3, 1.3, mt);
            }
            g.beam(
                c + f * a * 9.0 - s * 8.0 + Vec3::Y * 13.0,
                c + f * a * 9.0 + s * 8.0 + Vec3::Y * 13.0,
                1.2,
                1.2,
                mt,
            );
        }
        let base = c + Vec3::Y * 39.0;
        g.beam(base - f * 18.0, base + f * 11.0, 2.6, 2.2, mt);
        let tip = if up { base + f * 11.0 + (f * 0.28 + Vec3::Y) * 44.0 } else { base + f * 58.0 };
        lattice(&mut g, base + f * 11.0, tip, 2.4, 2.0, 12, 0.35, mt);
        let mast = base + Vec3::Y * 23.0 - f * 2.0;
        for b in [-1.0f32, 1.0] {
            g.beam(base + f * 7.0 + s * b * 5.0, mast, 0.8, 0.8, mt);
            g.beam(base - f * 9.0 + s * b * 5.0, mast, 0.6, 0.6, mt);
        }
        g.beam(mast, base.lerp(tip, 0.75), 0.25, 0.25, mt);
        g.beam(mast, base - f * 17.0, 0.25, 0.25, mt);
    }
    // luffing tower crane over an unfinished block
    let c = place(-0.30, 470.0);
    lattice(&mut g, c, c + Vec3::Y * 170.0, 3.2, 3.2, 30, 0.5, mt);
    lattice(&mut g, c + Vec3::Y * 168.0, c + vec3(-34.0, 228.0, 0.0), 2.4, 2.4, 16, 0.4, mt);
    g.beam(c + Vec3::Y * 168.0, c + vec3(16.0, 172.0, 0.0), 3.0, 2.4, mt);
    g.beam(c + vec3(4.0, 186.0, 0.0), c + vec3(-32.0, 226.0, 0.0), 0.3, 0.3, mt);
    g
}

/// Buckled roofing sheet laid across the path. Length along X.
pub fn sheet(seed: u64, len: f32, wid: f32) -> HMesh {
    let mut g = HMesh::default();
    let (nx, nz) = ((len / 0.055) as usize, 9usize);
    let s = seed as f32 * 7.3;
    let y = |x: f32, z: f32| {
        let warp = perlin2(x * 1.3 + s, z * 1.1, 0, 3) * 1.6;
        let amp = 0.030 + 0.022 * perlin2(x * 0.9 + s, z * 0.8 + 4.0, 0, 7);
        let ends = smoothstep(0.0, 0.18, (len * 0.5 - x.abs()).min(wid * 0.5 - z.abs()) + 0.05);
        (amp * (1.0 + (x * TAU / 0.29 + warp).sin()) + 0.05 * perlin2(x * 0.7 + s, z * 0.9, 0, 11).max(0.0))
            * (0.35 + 0.65 * ends)
    };
    for i in 0..=nx {
        for j in 0..=nz {
            let (x, z) = ((i as f32 / nx as f32 - 0.5) * len, (j as f32 / nz as f32 - 0.5) * wid);
            let e = 0.01;
            let n = vec3(y(x - e, z) - y(x + e, z), 2.0 * e, y(x, z - e) - y(x, z + e)).normalize();
            let h = y(x, z);
            g.push(vec3(x, h, z), n, (0.55 + h * 7.0).clamp(0.0, 1.0), [x, z], [hm::METAL, 0, 0, 0]);
        }
    }
    let w = nz as u32 + 1;
    for i in 0..nx as u32 {
        for j in 0..nz as u32 {
            let a = i * w + j;
            g.i.extend([a, a + 1, a + w + 1, a, a + w + 1, a + w]);
        }
    }
    g
}

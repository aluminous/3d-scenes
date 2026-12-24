//! The pattern of fields, hedges and woods of the open country. The shaders have the same (`lattice.wgsl`, `land.wgsl`).

use crate::math::*;

/// Three numbers from 0 to just under 1 for a point of a lattice.
pub fn h3(x: i32, y: i32, z: i32, s: i32) -> V3 {
    let start = |v: i32, k: i32| {
        v.wrapping_add(8192).wrapping_add(s.wrapping_mul(k)).wrapping_mul(1664525).wrapping_add(1013904223) as u32
    };
    stir([start(x, 17), start(y, 59), start(z, 83)]).map(|v| f64::from(v >> 8) / 16777216.)
}

/// The mixing steps of the pcg3d hash.
pub fn stir([mut x, mut y, mut z]: [u32; 3]) -> [u32; 3] {
    x = x.wrapping_add(y.wrapping_mul(z));
    y = y.wrapping_add(z.wrapping_mul(x));
    z = z.wrapping_add(x.wrapping_mul(y));
    x ^= x >> 16;
    y ^= y >> 16;
    z ^= z >> 16;
    x = x.wrapping_add(y.wrapping_mul(z));
    y = y.wrapping_add(z.wrapping_mul(x));
    z = z.wrapping_add(x.wrapping_mul(y));
    [x, y, z]
}

/// A field: which one, which one lies across the nearest hedge, and how far that hedge is.
pub struct Field {
    pub id: [i32; 2],
    pub across: [i32; 2],
    pub edge: f64,
}

/// Size of a field.
const SF: [f64; 2] = [205., 118.];

fn warp(x: f64, z: f64) -> [f64; 2] {
    let mut a = 0.9362 * x + 0.3514 * z;
    let mut b = -0.3514 * x + 0.9362 * z;
    a += 46. * (b / 210. + 1.3).sin() + 22. * (b / 83. + a / 170.).sin();
    b += 34. * (a / 260. + 0.4).sin() + 15. * (a / 97. + 2.1).sin();
    a += 8. * (b / 21. + a / 47.).sin();
    b += 6. * (a / 23. + 1.7).sin();
    [a, b]
}

pub fn field(x: f64, z: f64) -> Field {
    let w = warp(x, z);
    let u = [w[0] / SF[0], w[1] / SF[1]];
    let b = u.map(f64::floor);
    let f = [u[0] - b[0], u[1] - b[1]];
    let b = b.map(|v| v as i32);
    // the middle of a neighbouring field, seen from here
    let middle = |i: i32, j: i32| {
        let q = h3(b[0] + i, b[1] + j, 0, 5);
        [f64::from(i) + 0.5 + (q[0] - 0.5) * 0.85 - f[0], f64::from(j) + 0.5 + (q[1] - 0.5) * 0.85 - f[1]]
    };
    let (mut m, mut o, mut r) = (1e9, [0, 0], [0., 0.]);
    for j in -1..2 {
        for i in -1..2 {
            let p = middle(i, j);
            let d = p[0] * p[0] + p[1] * p[1];
            if d < m {
                (m, o, r) = (d, [i, j], p);
            }
        }
    }
    let (mut edge, mut n) = (1e9, [0, 0]);
    for j in -1..2 {
        for i in -1..2 {
            if i == 0 && j == 0 {
                continue;
            }
            let at = [o[0] + i, o[1] + j];
            let p = middle(at[0], at[1]);
            let w = [p[0] - r[0], p[1] - r[1]];
            let d = 0.5 * ((p[0] + r[0]) * w[0] + (p[1] + r[1]) * w[1]) / hypot(w[0] / SF[0], w[1] / SF[1]);
            if d < edge {
                (edge, n) = (d, at);
            }
        }
    }
    Field { id: [b[0] + o[0], b[1] + o[1]], across: [b[0] + n[0], b[1] + n[1]], edge }
}

/// 1 inside a wood, 0 outside.
pub fn wood(x: f64, z: f64, f: &Field) -> f64 {
    let finer = |v: [f64; 2]| [v[0] * 2.03 + 17.1, v[1] * 2.03 + 9.7];
    let a = [x / 1500., z / 1500.];
    let b = finer(a);
    let c = finer(b);
    let mut n = noise(a[0], a[1], 61, 0) * 0.5333 + noise(b[0], b[1], 62, 0) * 0.2667 + noise(c[0], c[1], 63, 0) * 0.2;
    let r = hypot(x * x, z * z).sqrt();
    n += 0.05 * sstep(-400., 900., x);
    let copse = if h3(f.id[0], f.id[1], 1, 9)[0] <= 0.15 { sstep(3., 8., f.edge) } else { 0. };
    sstep(0.600, 0.615, n).max(copse) * sstep(500., 560., r + (n - 0.5) * 300.)
}

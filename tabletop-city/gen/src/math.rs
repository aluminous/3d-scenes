//! Maths, random numbers and polygons.
//!
//! Everything is computed in `f64` and in the same order as the original page, so that both build the same city.
//! Sines, powers and the like come from `libm`, which gives the same answer on every platform.

// The tools round them exactly as the original does.
#[cfg(feature = "tools")]
use crate::same_maths as lib;
#[cfg(not(feature = "tools"))]
use libm as lib;

pub type P2 = [f64; 2];
pub type P3 = [f64; 3];

pub const PI: f64 = std::f64::consts::PI;
pub const TAU: f64 = PI * 2.0;

pub fn sin(x: f64) -> f64 {
    lib::sin(x)
}
pub fn cos(x: f64) -> f64 {
    lib::cos(x)
}
pub fn tan(x: f64) -> f64 {
    libm::tan(x)
}
pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}
pub fn acos(x: f64) -> f64 {
    libm::acos(x)
}
pub fn exp(x: f64) -> f64 {
    libm::exp(x)
}
pub fn ln(x: f64) -> f64 {
    lib::log(x)
}
pub fn pow(x: f64, y: f64) -> f64 {
    lib::pow(x, y)
}

pub fn clamp(x: f64, a: f64, b: f64) -> f64 {
    if x < a {
        a
    } else if x > b {
        b
    } else {
        x
    }
}
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
/// Point between two points of a plan.
pub fn mix2(a: P2, b: P2, t: f64) -> P2 {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t)]
}
/// The point halfway between two others.
pub fn mid(a: P2, b: P2) -> P2 {
    [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
}
pub fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = clamp((x - a) / (b - a), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Length of a vector, rounded in the same way as by the browser's engine, for some choices hang on the last digit.
pub fn hypot(x: f64, y: f64) -> f64 {
    let m = x.abs().max(y.abs());
    if m == 0.0 {
        return 0.0;
    }
    let (a, b) = (x.abs() / m, y.abs() / m);
    (a * a + b * b).sqrt() * m
}
pub fn hypot3(x: f64, y: f64, z: f64) -> f64 {
    let m = x.abs().max(y.abs()).max(z.abs());
    if m == 0.0 {
        return 0.0;
    }
    let [a, b, c] = [x, y, z].map(|v| (v.abs() / m) * (v.abs() / m));
    let s = a + b;
    let lost = (s - a) - b;
    (s + (c - lost)).sqrt() * m
}
/// Distance between two points of a plan.
pub fn dist2(a: P2, b: P2) -> f64 {
    hypot(a[0] - b[0], a[1] - b[1])
}
/// Rounds half up, also below zero.
pub fn round(x: f64) -> f64 {
    (x + 0.5).floor()
}
/// -1, 0 or 1
pub fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        0.0
    }
}
/// Any number as a whole one of 32 bits: the fraction goes, and what does not fit wraps round.
pub fn to_i32(x: f64) -> i32 {
    if x.abs() < 2147483648.0 {
        x as i32
    } else {
        x.trunc().rem_euclid(4294967296.0) as u32 as i32
    }
}
/// The same for one byte.
pub fn to_u8(x: f64) -> u8 {
    to_i32(x) as u8
}

/// A 16-bit float for a texture; digits that do not fit are cut off.
pub fn to_half(x: f64) -> u16 {
    let f = (clamp(x, -65504.0, 65504.0) as f32).to_bits();
    let (sign, e, m) = ((f >> 16) as u16 & 0x8000, (f >> 23 & 0xff) as i32 - 127, f & 0x7f_ffff);
    let v = match e {
        ..-27 => 0,
        -27..-14 => (0x400 >> (-e - 14)) + (m >> (-e - 1)),
        _ => (((e + 15) as u32) << 10) + (m >> 13),
    };
    sign | v as u16
}

/// A stream of random numbers that depends only on its seed.
#[derive(Clone, Debug, Default)]
pub struct Rng {
    pub a: u32,
}

impl Rng {
    pub fn new(seed: f64) -> Self {
        let a = (seed * 2654435761.0).trunc().rem_euclid(4294967296.0) as u32;
        Self { a: if a == 0 { 1 } else { a } }
    }
    /// 0 to 1, without 1
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> f64 {
        #[cfg(feature = "tools")]
        crate::probe::draw();
        self.a = self.a.wrapping_add(0x6D2B79F5);
        let a = self.a;
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        (t ^ (t >> 14)) as f64 / 4294967296.0
    }
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
    /// A whole number from lo to hi, both included.
    pub fn int(&mut self, lo: i32, hi: i32) -> i32 {
        (lo as f64 + (hi - lo + 1) as f64 * self.next()).floor() as i32
    }
    pub fn pick<T: Copy>(&mut self, a: &[T]) -> T {
        a[(self.next() * a.len() as f64).floor() as usize]
    }
    pub fn chance(&mut self, p: f64) -> bool {
        self.next() < p
    }
    /// One of the choices, by weight.
    pub fn weighted<T: Copy>(&mut self, pairs: &[(T, f64)]) -> T {
        let mut s = 0.0;
        for p in pairs {
            s += p.1;
        }
        let mut x = self.next() * s;
        for p in pairs {
            x -= p.1;
            if x <= 0.0 {
                return p.0;
            }
        }
        pairs[0].0
    }
}

/// A random number that belongs to a place on a grid. Fractions are cut off.
pub fn hash2(x: f64, y: f64) -> f64 {
    hash2i(to_i32(x), to_i32(y))
}
pub fn hash2i(x: i32, y: i32) -> f64 {
    let mut h = (x as u32).wrapping_mul(374761393).wrapping_add((y as u32).wrapping_mul(668265263));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    (h ^ (h >> 16)) as f64 / 4294967296.0
}
/// Smooth noise from 0 to 1.
pub fn noise2(x: f64, y: f64) -> f64 {
    let (xf, yf) = (x.floor(), y.floor());
    let (mut u, mut v) = (x - xf, y - yf);
    u = u * u * (3.0 - 2.0 * u);
    v = v * v * (3.0 - 2.0 * v);
    let (i, j) = (to_i32(xf), to_i32(yf));
    lerp(lerp(hash2i(i, j), hash2i(i + 1, j), u), lerp(hash2i(i, j + 1), hash2i(i + 1, j + 1), u), v)
}

// ── Polygons are lists of [x, z] with positive signed area; the outward normal of edge a→b is (dz, -dx).

pub fn poly_area(p: &[P2]) -> f64 {
    let n = p.len();
    let mut s = 0.0;
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        s += a[0] * b[1] - b[0] * a[1];
    }
    s / 2.0
}
pub fn orient(mut p: Vec<P2>) -> Vec<P2> {
    if poly_area(&p) < 0.0 {
        p.reverse();
    }
    p
}
pub fn centroid(p: &[P2]) -> P2 {
    let n = p.len();
    let (mut x, mut z, mut s) = (0.0, 0.0, 0.0);
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        let c = a[0] * b[1] - b[0] * a[1];
        x += (a[0] + b[0]) * c;
        z += (a[1] + b[1]) * c;
        s += c;
    }
    [x / (3.0 * s), z / (3.0 * s)]
}
/// Keeps the side of the line through `at` where (q - at)·n <= 0.
pub fn clip_half(p: &[P2], at: P2, n: P2) -> Vec<P2> {
    let len = p.len();
    let mut out = Vec::with_capacity(len + 1);
    for i in 0..len {
        let (a, b) = (p[i], p[(i + 1) % len]);
        let da = (a[0] - at[0]) * n[0] + (a[1] - at[1]) * n[1];
        let db = (b[0] - at[0]) * n[0] + (b[1] - at[1]) * n[1];
        if da <= 0.0 {
            out.push(a);
        }
        if (da < 0.0 && db > 0.0) || (da > 0.0 && db < 0.0) {
            let t = da / (da - db);
            out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    }
    out
}
/// Drops corners that are followed by another one within `eps`; 0.4 where nothing else is said.
pub fn tidy(p: &[P2], eps: f64) -> Vec<P2> {
    let n = p.len();
    (0..n).filter(|&i| dist2(p[i], p[(i + 1) % n]) > eps).map(|i| p[i]).collect()
}
fn inset_by(p: &[P2], d: impl Fn(usize) -> f64) -> Vec<P2> {
    let n = p.len();
    let mut q = p.to_vec();
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        let (ex, ez) = (b[0] - a[0], b[1] - a[1]);
        let l = hypot(ex, ez);
        if l < 1e-3 {
            continue;
        }
        let (nx, nz, k) = (ez / l, -ex / l, d(i));
        q = clip_half(&q, [a[0] - nx * k, a[1] - nz * k], [nx, nz]);
        if q.len() < 3 {
            return Vec::new();
        }
    }
    tidy(&q, 0.4)
}
/// The polygon with every edge moved inwards; empty if nothing is left.
pub fn inset(p: &[P2], d: f64) -> Vec<P2> {
    inset_by(p, |_| d)
}
/// The same with one distance for each edge.
pub fn inset_each(p: &[P2], d: &[f64]) -> Vec<P2> {
    inset_by(p, |i| d[i])
}
/// Every corner moved outwards along its mitre; also works inwards on polygons that are not convex.
pub fn grow(p: &[P2], d: f64) -> Vec<P2> {
    let n = p.len();
    let normal = |s: P2, t: P2| {
        let l = or1(dist2(t, s));
        [(t[1] - s[1]) / l, -(t[0] - s[0]) / l]
    };
    (0..n)
        .map(|i| {
            let (a, q, b) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
            let (n1, n2) = (normal(a, q), normal(q, b));
            let c = n1[0] * n2[0] + n1[1] * n2[1];
            let k = d / (1.0 + c).max(0.35);
            [q[0] + (n1[0] + n2[0]) * k, q[1] + (n1[1] + n2[1]) * k]
        })
        .collect()
}
pub fn scale_poly(p: &[P2], s: f64) -> Vec<P2> {
    scale_about(p, s, centroid(p))
}
pub fn scale_about(p: &[P2], s: f64, c: P2) -> Vec<P2> {
    p.iter().map(|q| [c[0] + (q[0] - c[0]) * s, c[1] + (q[1] - c[1]) * s]).collect()
}
/// For convex polygons.
pub fn inside_poly(p: &[P2], x: f64, z: f64) -> bool {
    let n = p.len();
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        if (x - a[0]) * (b[1] - a[1]) - (z - a[1]) * (b[0] - a[0]) > 0.0 {
            return false;
        }
    }
    true
}
/// For any polygon.
pub fn inside_any(p: &[P2], x: f64, z: f64) -> bool {
    let mut c = false;
    let mut j = p.len().wrapping_sub(1);
    for i in 0..p.len() {
        let (a, b) = (p[i], p[j]);
        if (a[1] > z) != (b[1] > z) && x < (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]) + a[0] {
            c = !c;
        }
        j = i;
    }
    c
}

/// A rectangle on the plan: centre, direction, length along the direction and depth across it.
#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub c: P2,
    pub u: P2,
    pub w: f64,
    pub d: f64,
}

/// Rectangle round a polygon, along its longest edge.
pub fn obb(p: &[P2]) -> Rect {
    let n = p.len();
    let (mut best, mut ux, mut uz) = (0.0, 1.0, 0.0);
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        let l = dist2(b, a);
        if l > best {
            best = l;
            ux = (b[0] - a[0]) / l;
            uz = (b[1] - a[1]) / l;
        }
    }
    let (mut a0, mut a1, mut b0, mut b1) = (1e9f64, -1e9f64, 1e9f64, -1e9f64);
    for q in p {
        let (s, t) = (q[0] * ux + q[1] * uz, -q[0] * uz + q[1] * ux);
        a0 = a0.min(s);
        a1 = a1.max(s);
        b0 = b0.min(t);
        b1 = b1.max(t);
    }
    let (s, t) = ((a0 + a1) / 2.0, (b0 + b1) / 2.0);
    Rect { c: [s * ux - t * uz, s * uz + t * ux], u: [ux, uz], w: a1 - a0, d: b1 - b0 }
}
/// Corners of a rectangle: centre, direction, length, depth.
pub fn rect_poly(c: P2, u: P2, w: f64, d: f64) -> Vec<P2> {
    let (hx, hz, vx, vz) = (u[0] * w / 2.0, u[1] * w / 2.0, -u[1] * d / 2.0, u[0] * d / 2.0);
    vec![
        [c[0] - hx - vx, c[1] - hz - vz],
        [c[0] + hx - vx, c[1] + hz - vz],
        [c[0] + hx + vx, c[1] + hz + vz],
        [c[0] - hx + vx, c[1] - hz + vz],
    ]
}
/// A large rectangle that stays inside a convex polygon.
pub fn fit_rect(p: &[P2]) -> Rect {
    let (o, c) = (obb(p), centroid(p));
    let mut s = 1.0;
    for _ in 0..14 {
        if rect_poly(c, o.u, o.w * s, o.d * s).iter().all(|q| inside_poly(p, q[0], q[1])) {
            break;
        }
        s *= 0.93;
    }
    Rect { c, u: o.u, w: o.w * s, d: o.d * s }
}
/// Cuts a convex polygon into lots of roughly the given area.
pub fn subdivide(p: &[P2], area: f64, rng: &mut Rng) -> Vec<Vec<P2>> {
    fn cut(p: Vec<P2>, area: f64, rng: &mut Rng, out: &mut Vec<Vec<P2>>) {
        let a = poly_area(&p);
        if p.len() < 3 || a < 40.0 {
            return;
        }
        if a < area * rng.range(1.1, 1.9) {
            out.push(p);
            return;
        }
        let (o, t) = (obb(&p), rng.range(-0.1, 0.1));
        let (mut n, mut k) = (o.u, o.w);
        if o.d > o.w {
            n = [-o.u[1], o.u[0]];
            k = o.d;
        }
        let at = [o.c[0] + n[0] * k * t, o.c[1] + n[1] * k * t];
        cut(tidy(&clip_half(&p, at, n), 0.4), area, rng, out);
        cut(tidy(&clip_half(&p, at, [-n[0], -n[1]]), 0.4), area, rng, out);
    }
    let mut out = Vec::new();
    cut(p.to_vec(), area, rng, &mut out);
    out
}
pub fn ngon(c: P2, rx: f64, rz: f64, n: usize) -> Vec<P2> {
    ngon_turned(c, rx, rz, n, 0.0)
}
pub fn ngon_turned(c: P2, rx: f64, rz: f64, n: usize, rot: f64) -> Vec<P2> {
    (0..n)
        .map(|i| {
            let a = rot + i as f64 / n as f64 * TAU;
            [c[0] + cos(a) * rx, c[1] + sin(a) * rz]
        })
        .collect()
}
/// Direction from a to b.
pub fn unit(a: P2, b: P2) -> P2 {
    let (x, z) = (b[0] - a[0], b[1] - a[1]);
    let l = or1(hypot(x, z));
    [x / l, z / l]
}
/// The same direction with length 1.
pub fn unit3(v: P3) -> P3 {
    let l = or1(hypot3(v[0], v[1], v[2]));
    v.map(|c| c / l)
}
/// A vector at right angles to two others.
pub fn cross3(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
/// Numbers from a on, `step` apart, up to b.
pub fn every(a: f64, b: f64, step: f64) -> impl Iterator<Item = f64> {
    std::iter::successors(Some(a), move |x| Some(x + step)).take_while(move |&x| x < b)
}
/// A length to divide by: 1 in place of 0.
pub fn or1(l: f64) -> f64 {
    if l == 0.0 || l.is_nan() {
        1.0
    } else {
        l
    }
}

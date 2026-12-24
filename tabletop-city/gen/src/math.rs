//! Maths on numbers and points.
//!
//! Everything is computed in `f64`. Sines, powers and the like come from `libm`, which gives the same answer on every
//! platform, so that a seed makes the same city everywhere. Some choices hang on the last digit: even the order of a
//! sum matters.

/// A point or a direction on the plan: x runs east, z runs south.
pub type P2 = [f64; 2];
/// A point or a direction in space: x, height, z.
pub type P3 = [f64; 3];

pub const PI: f64 = std::f64::consts::PI;
pub const TAU: f64 = PI * 2.0;

pub fn sin(x: f64) -> f64 {
    libm::sin(x)
}
pub fn cos(x: f64) -> f64 {
    libm::cos(x)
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
pub fn pow(x: f64, y: f64) -> f64 {
    libm::pow(x, y)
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
/// Rises softly from 0 at a to 1 at b.
pub fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = clamp((x - a) / (b - a), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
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
/// A length to divide by: 1 in place of 0.
pub fn or1(l: f64) -> f64 {
    if l == 0.0 || l.is_nan() {
        1.0
    } else {
        l
    }
}
/// The lowest and the highest of some numbers.
pub fn lo_hi(v: impl IntoIterator<Item = f64>) -> (f64, f64) {
    v.into_iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(v), hi.max(v)))
}
/// Numbers from a on, `step` apart, as long as they lie below b.
pub fn every(a: f64, b: f64, step: f64) -> impl Iterator<Item = f64> {
    std::iter::successors(Some(a), move |x| Some(x + step)).take_while(move |&x| x < b)
}

/// A whole number of 32 bits: the fraction goes, and what does not fit wraps round.
pub fn to_i32(x: f64) -> i32 {
    x as i64 as i32
}
/// The same for one byte.
pub fn to_u8(x: f64) -> u8 {
    x as i64 as u8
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

/// Length of a vector. Other formulas for it differ in the last digit.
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
pub fn dist2(a: P2, b: P2) -> f64 {
    hypot(a[0] - b[0], a[1] - b[1])
}
pub fn dist3(a: P3, b: P3) -> f64 {
    hypot3(a[0] - b[0], a[1] - b[1], a[2] - b[2])
}
/// The point at share t of the way from a to b.
pub fn mix2(a: P2, b: P2, t: f64) -> P2 {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t)]
}
/// The point halfway between two others.
pub fn mid(a: P2, b: P2) -> P2 {
    [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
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
/// The way from a to b.
pub fn from_to(a: P3, b: P3) -> P3 {
    std::array::from_fn(|i| b[i] - a[i])
}
/// A point of the plan at a height.
pub fn up(p: P2, y: f64) -> P3 {
    [p[0], y, p[1]]
}
/// Where the line a→b comes closest to p: at which share of its way, and how far p lies from there along x and z.
pub fn closest(a: P2, b: P2, p: P2) -> (f64, P2) {
    let (e, v) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
    let t = clamp((v[0] * e[0] + v[1] * e[1]) / or1(e[0] * e[0] + e[1] * e[1]), 0.0, 1.0);
    (t, [v[0] - e[0] * t, v[1] - e[1] * t])
}

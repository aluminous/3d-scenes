//! Sine, cosine, logarithm and power, rounded in the same way as by the engine that runs the original.
//!
//! Its last digit is not always the one of `libm`. That alone can turn a choice between two equal things, such as the
//! longer side of a square, and move a few trees. So the tools compare with these functions, and whatever then differs
//! has another reason.
//!
//! After fdlibm: Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved. Developed at SunSoft, a Sun
//! Microsystems, Inc. business. Permission to use, copy, modify, and distribute this software is freely granted,
//! provided that this notice is preserved.

#![allow(clippy::excessive_precision)]

use std::f64::consts::{FRAC_2_PI, FRAC_PI_2, FRAC_PI_4, LN_2};

/// Sign, exponent and first digits of a number: the upper half of its bits.
fn high(x: f64) -> i32 {
    (x.to_bits() >> 32) as i32
}
fn from_high(h: i32) -> f64 {
    f64::from_bits((h as u32 as u64) << 32)
}
/// The number with another upper half.
fn with_high(x: f64, h: i32) -> f64 {
    f64::from_bits(from_high(h).to_bits() | x.to_bits() & 0xffff_ffff)
}
/// The number without the lower half of its bits: products of two of these are exact.
fn head(x: f64) -> f64 {
    from_high(high(x))
}
/// c[0] + c[1] x + c[2] x² + …
fn series<const N: usize>(x: f64, c: [f64; N]) -> f64 {
    c.into_iter().rev().reduce(|sum, c| c + x * sum).unwrap_or_default()
}

pub fn sin(x: f64) -> f64 {
    match reduce(x) {
        Some((n, rest, lost)) => turned(n, rest, lost),
        None => libm::sin(x),
    }
}
pub fn cos(x: f64) -> f64 {
    match reduce(x) {
        Some((n, rest, lost)) => turned(n + 1, rest, lost),
        None => libm::cos(x),
    }
}
/// The sine of a small angle after n quarter turns.
fn turned(n: i32, x: f64, lost: Option<f64>) -> f64 {
    let v = if n & 1 == 0 { small_sin(x, lost) } else { small_cos(x, lost.unwrap_or(0.0)) };
    if n & 2 == 0 {
        v
    } else {
        -v
    }
}
/// Takes all quarter turns away from an angle. Gives their number, the rest, and what that lost by rounding.
/// Nothing for enormous angles.
fn reduce(x: f64) -> Option<(i32, f64, Option<f64>)> {
    /// half pi, cut off ever later, each time with what is missing
    const HALF_PI: [[f64; 2]; 3] = [
        [1.57079632673412561417e+00, 6.07710050650619224932e-11],
        [6.07710050630396597660e-11, 2.02226624879595063154e-21],
        [2.02226624871116645580e-21, 8.47842766036889956997e-32],
    ];
    let (t, top) = (x.abs(), high(x.abs()));
    if top <= high(FRAC_PI_4) {
        return Some((0, x, None));
    }
    if t > 800_000.0 {
        return None;
    }
    let first = top < high(3.0 * FRAC_PI_4);
    let n = if first { 1.0 } else { (t * FRAC_2_PI + 0.5).floor() };
    let (mut a, mut b) = (t - n * HALF_PI[0][0], n * HALF_PI[0][1]);
    // Close to a multiple of half pi hardly anything remains, and more digits of pi are needed.
    let close = top == high(n * FRAC_PI_2);
    let shrunk = |rest: f64| (top >> 20) - (high(rest) >> 20 & 0x7ff);
    for (i, enough) in [(1, 16), (2, 49)] {
        let more = if first { close && i == 1 } else { (close || n >= 32.0) && shrunk(a - b) > enough };
        if !more {
            break;
        }
        let (before, part) = (a, n * HALF_PI[i][0]);
        a = before - part;
        b = n * HALF_PI[i][1] - ((before - a) - part);
    }
    let rest = a - b;
    let lost = (a - rest) - b;
    Some(if x < 0.0 { (-(n as i32), -rest, Some(-lost)) } else { (n as i32, rest, Some(lost)) })
}
fn small_sin(x: f64, lost: Option<f64>) -> f64 {
    const S1: f64 = -1.66666666666666324348e-01;
    const S: [f64; 5] = [
        8.33333333332248946124e-03,
        -1.98412698298579493134e-04,
        2.75573137070700676789e-06,
        -2.50507602534068634195e-08,
        1.58969099521155010221e-10,
    ];
    let z = x * x;
    let (v, r) = (z * x, series(z, S));
    match lost {
        None => x + v * (S1 + z * r),
        Some(y) => x - ((z * (0.5 * y - v * r) - y) - v * S1),
    }
}
fn small_cos(x: f64, lost: f64) -> f64 {
    const C: [f64; 6] = [
        4.16666666666666019037e-02,
        -1.38888888888741095749e-03,
        2.48015872894767294178e-05,
        -2.75573143513906633035e-07,
        2.08757232129817482790e-09,
        -1.13596475577881948265e-11,
    ];
    let z = x * x;
    let (r, top) = (z * series(z, C), high(x.abs()));
    if top < 0x3fd33333 {
        return 1.0 - (0.5 * z - (z * r - x * lost));
    }
    // about a quarter of x
    let q = if top > 0x3fe90000 { 0.28125 } else { from_high(top - 0x200000) };
    (1.0 - q) - ((0.5 * z - q) - (z * r - x * lost))
}

pub fn log(x: f64) -> f64 {
    const LN_2_HIGH: f64 = 6.93147180369123816490e-01;
    const LN_2_LOW: f64 = 1.90821492927058770002e-10;
    const EVEN: [f64; 4] =
        [6.666666666666735130e-01, 2.857142874366239149e-01, 1.818357216161805012e-01, 1.479819860511658591e-01];
    const ODD: [f64; 3] = [3.999999999940941908e-01, 2.222219843214978396e-01, 1.531383769920937332e-01];
    if !(f64::MIN_POSITIVE..f64::INFINITY).contains(&x) {
        return libm::log(x);
    }
    // x = 2^n (1 + f), with 1 + f between about 0.7 and 1.4
    let digits = high(x) & 0xfffff;
    let halve = (digits + 0x95f64) & 0x100000;
    let n = ((high(x) >> 20) - 1023 + (halve >> 20)) as f64;
    let f = with_high(x, digits | (halve ^ 0x3ff00000)) - 1.0;
    if (digits + 2) & 0xfffff < 3 {
        let r = f * f * (0.5 - 0.33333333333333333 * f);
        return if f == 0.0 {
            n * LN_2_HIGH + n * LN_2_LOW
        } else if n == 0.0 {
            f - r
        } else {
            n * LN_2_HIGH - ((r - n * LN_2_LOW) - f)
        };
    }
    let s = f / (2.0 + f);
    let z = s * s;
    let w = z * z;
    let r = z * series(w, EVEN) + w * series(w, ODD);
    let half = 0.5 * f * f;
    let far = (digits - 0x6147a) | (0x6b851 - digits) > 0;
    match (far, n == 0.0) {
        (true, true) => f - (half - s * (half + r)),
        (true, false) => n * LN_2_HIGH - ((half - (s * (half + r) + n * LN_2_LOW)) - f),
        (false, true) => f - s * (f - r),
        (false, false) => n * LN_2_HIGH - ((s * (f - r) - n * LN_2_LOW) - f),
    }
}

pub fn pow(x: f64, y: f64) -> f64 {
    let usual = x > f64::MIN_POSITIVE && x < f64::MAX && y.abs() < 1e6;
    if !usual || x == 1.0 || [0.0, 0.5, 1.0, -1.0, 2.0].contains(&y) {
        return libm::pow(x, y);
    }
    let (high_part, low_part) = log2(x);
    // y times that, again as a sum of a coarse and a fine number
    let y1 = head(y);
    let (low, high) = ((y - y1) * high_part + y * low_part, y1 * high_part);
    if (low + high).abs() > 1000.0 {
        return libm::pow(x, y);
    }
    exp2(high, low)
}
/// Logarithm to base 2 as a sum of a coarse and a fine number.
fn log2(x: f64) -> (f64, f64) {
    const L: [f64; 6] = [
        5.99999999999994648725e-01,
        4.28571428578550184252e-01,
        3.33333329818377432918e-01,
        2.72728123808534006489e-01,
        2.30660745775561754067e-01,
        2.06975017800338417784e-01,
    ];
    /// 2 / (3 ln 2), and the same as a sum
    const C: f64 = 9.61796693925975554329e-01;
    const C_HIGH: f64 = 9.61796700954437255859e-01;
    const C_LOW: f64 = -7.02846165095275826516e-09;
    // x = 2^n a, with a near `base`, whose logarithm is a sum too
    let digits = high(x) & 0xfffff;
    let (more, exponent, base, base_high, base_low) = match digits {
        ..=0x3988e => (0, 0x3ff00000, 1.0, 0.0, 0.0),
        0x3988f..0xbb67a => (0, 0x3ff00000, 1.5, 5.84962487220764160156e-01, 1.35003920212974897128e-08),
        _ => (1, 0x3fe00000, 1.0, 0.0, 0.0),
    };
    let (n, top) = (((high(x) >> 20) - 1023 + more) as f64, digits | exponent);
    let a = with_high(x, top);

    // s = (a - base) / (a + base)
    let (u, v) = (a - base, 1.0 / (a + base));
    let s = u * v;
    let s_high = head(s);
    let sum = from_high((top >> 1 | 0x20000000) + 0x80000 + if base > 1.0 { 0x40000 } else { 0 });
    let s_low = v * ((u - s_high * sum) - s_high * (a - (sum - base)));

    let s2 = s * s;
    let r = s2 * s2 * series(s2, L) + s_low * (s_high + s);
    let s2 = s_high * s_high;
    let t_high = head(3.0 + s2 + r);
    let t_low = r - ((t_high - 3.0) - s2);
    let (u, v) = (s_high * t_high, s_low * t_high + t_low * s);
    let p_high = head(u + v);
    let p_low = v - (p_high - u);
    let (z_high, z_low) = (C_HIGH * p_high, C_LOW * p_high + p_low * C + base_low);
    let coarse = head(((z_high + z_low) + base_high) + n);
    (coarse, z_low - (((coarse - n) - base_high) - z_high))
}
/// 2 to the power of a sum of a coarse and a fine number.
fn exp2(high_part: f64, low_part: f64) -> f64 {
    const LN_2_HIGH: f64 = 6.93147182464599609375e-01;
    const LN_2_LOW: f64 = -1.90465429995776804525e-09;
    const P: [f64; 5] = [
        1.66666666666666019037e-01,
        -2.77777777770155933842e-03,
        6.61375632143793436117e-05,
        -1.65339022054652515390e-06,
        4.13813679705723846039e-08,
    ];
    let z = low_part + high_part;
    let n = if high(z.abs()) > 0x3fe00000 { (z.abs() + 0.5).floor().copysign(z) } else { 0.0 };
    let high_part = high_part - n;
    let t = head(low_part + high_part);
    let (u, v) = (t * LN_2_HIGH, (low_part - (t - high_part)) * LN_2 + t * LN_2_LOW);
    let z = u + v;
    let w = v - (z - u);
    let t = z * z;
    let t = z - t * series(t, P);
    // The last bracket belongs behind the fraction. The engine has it below, and the same is wanted here.
    let r = z * t / ((t - 2.0) - (w + z * w));
    let v = 1.0 - (r - z);
    with_high(v, high(v) + ((n as i32) << 20))
}

//! Maths with the same result on every platform, so that a seed grows the same forest everywhere.
//! The standard library borrows sines and powers from the system, and systems differ in the last digit.
pub use libm::{acos, atan2, cos, exp, log, pow, sin, tan};

/// The length of a vector, digit for digit what `Math.hypot` says in V8. The forest was first grown in JavaScript, and
/// erosion turns a difference in the last digit into a different hillside.
pub fn hypot<const N: usize>(sides: [f64; N]) -> f64 {
    let longest = sides.iter().fold(0.0, |longest: f64, side| longest.max(side.abs()));
    if longest == 0.0 {
        return 0.0;
    }
    let (mut sum, mut lost) = (0.0, 0.0);
    for side in sides {
        let share = side / longest;
        let term = share * share - lost;
        let next = sum + term;
        lost = (next - sum) - term;
        sum = next;
    }
    f64::sqrt(sum) * longest
}

/// The nearest whole number, halves going up.
pub fn round(x: f64) -> f64 {
    let above = x.ceil();
    if above - 0.5 > x { above - 1.0 } else { above }
}

/// Half-precision bits of a number, digits beyond the tenth cut off.
pub fn half(x: f64) -> u16 {
    const LARGEST: f64 = 65504.0;
    let bits = (x.clamp(-LARGEST, LARGEST) as f32).to_bits();
    let sign = (bits >> 16) & 0x8000;
    let exponent = ((bits >> 23) & 0xff) as i32 - 127 + 15;
    let digits = bits & 0x7f_ffff;
    let size = match exponent {
        1.. => ((exponent as u32) << 10) | (digits >> 13),
        // too small for a normal number: the leading one becomes an ordinary digit
        -9..=0 => (digits | 0x80_0000) >> (14 - exponent),
        _ => 0,
    };
    (sign | size) as u16
}

/// The number behind half-precision bits.
pub fn from_half(bits: u16) -> f32 {
    let sign = u32::from(bits & 0x8000) << 16;
    let size = u32::from(bits & 0x7fff);
    let number = if size < 0x400 {
        size as f32 * 2f32.powi(-24) // so small that it has no leading one
    } else {
        f32::from_bits((size << 13) + ((127 - 15) << 23))
    };
    f32::from_bits(number.to_bits() | sign)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_match_javascript() {
        assert_eq!(hypot([3.0, 4.0]), 5.0);
        assert_eq!(hypot([0.0, 0.0, 0.0]), 0.0);
        // a plain square root ends in another digit here
        let (x, y) = (1.697_340_414_393_693_2, -3.251_861_012_540_757_7);
        assert_eq!(hypot([x, y]), 3.668_182_728_166_190_7);
        assert_ne!(f64::sqrt(x * x + y * y), hypot([x, y]));
    }

    #[test]
    fn halves_go_up() {
        assert_eq!([0.5, 1.4, 1.5, -0.5, -1.5, -1.6].map(round), [1.0, 1.0, 2.0, 0.0, -1.0, -2.0]);
    }

    #[test]
    fn half_precision() {
        assert_eq!([0.0, 1.0, -2.0, 0.1].map(half), [0, 0x3c00, 0xc000, 0x2e66]);
        assert_eq!([1e9, -1e9].map(half), [0x7bff, 0xfbff], "stops at the largest number");
        assert_eq!([2f64.powi(-14), 2f64.powi(-15), 2f64.powi(-24), 2f64.powi(-25)].map(half), [0x400, 0x200, 1, 0]);
        for x in [0.0, 1.0, -2.0, 0.25, 31.0, -143.0, 65504.0, 2f32.powi(-15), -(2f32.powi(-24))] {
            assert_eq!(from_half(half(f64::from(x))), x);
        }
    }
}

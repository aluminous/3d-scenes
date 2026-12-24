//! Whether sines, powers and the like have the same last digit on both sides.

use super::*;
use crate::prelude::*;

pub const CASES: &[Case] = &[("maths", maths)];

fn maths(_: &mut City, _: &mut Ctx, out: &mut Dump) {
    let mut r = Rng::new(5.0);
    let mut o = Vec::new();
    for _ in 0..40000 {
        let (a, b) = (r.next(), r.next());
        let (x, y) = ((a - 0.5) * 40.0, (b - 0.5) * 4000.0);
        o.extend([sin(x), cos(x), sin(y), cos(y), tan(x), atan2(x, y), acos(a * 2.0 - 1.0), exp(x)]);
        o.extend([ln(a), ln(b * 4000.0), pow(a * 9e4, 0.25), pow(a, b * 4.0), pow(b * 9.0, x), pow(b, 3.0)]);
        o.extend([hypot(x, y), hypot3(x, y, a)]);
    }
    // close to multiples of a quarter turn
    for i in -960..=960 {
        for e in [0.0, 1e-3, 1e-7, 1e-12, -1e-15] {
            let a = i as f64 * PI / 24.0 + e;
            o.extend([sin(a), cos(a), tan(a)]);
        }
    }
    // around powers of two
    for i in 1..200 {
        for e in [-1e-13, -1e-7, 0.0, 1e-9, 1e-6] {
            let a = i as f64 / 32.0 * (1.0 + e);
            o.extend([ln(a), pow(a, 1.3), pow(a, -2.4), pow(a, 3.0)]);
        }
    }
    out.put("case/maths/bits", bytemuck::cast_slice::<f64, i32>(&o));
}

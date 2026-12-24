//! The girth of people beneath their clothes.

use super::solid::{Girth, girth};
use super::who::Who;

/// From the seat to the neck.
const MAN: [Girth; 11] = [
    girth(0.70, 0.146, 0.094, 0.106, -0.004),
    girth(0.80, 0.150, 0.096, 0.110, -0.004),
    girth(0.88, 0.167, 0.106, 0.124, -0.006),
    girth(0.95, 0.168, 0.108, 0.116, -0.004),
    girth(1.03, 0.151, 0.106, 0.098, 0.),
    girth(1.12, 0.143, 0.106, 0.090, 0.),
    girth(1.22, 0.154, 0.116, 0.099, -0.006),
    girth(1.31, 0.164, 0.118, 0.106, -0.012),
    girth(1.39, 0.146, 0.096, 0.100, -0.018),
    girth(1.45, 0.080, 0.066, 0.076, -0.022),
    girth(1.50, 0.058, 0.054, 0.058, -0.020),
];

const WOMAN: [Girth; 12] = [
    girth(0.70, 0.152, 0.094, 0.110, -0.004),
    girth(0.80, 0.157, 0.096, 0.114, -0.004),
    girth(0.88, 0.176, 0.102, 0.130, -0.006),
    girth(0.95, 0.171, 0.102, 0.120, -0.004),
    girth(1.03, 0.142, 0.094, 0.096, 0.),
    girth(1.12, 0.122, 0.088, 0.082, 0.),
    girth(1.20, 0.131, 0.098, 0.086, -0.004),
    girth(1.27, 0.141, 0.112, 0.092, -0.008),
    girth(1.34, 0.141, 0.100, 0.094, -0.012),
    girth(1.41, 0.112, 0.075, 0.084, -0.018),
    girth(1.46, 0.064, 0.054, 0.062, -0.021),
    girth(1.50, 0.049, 0.046, 0.049, -0.020),
];

/// The girth of somebody's trunk with something on that is so many meters thick at each height.
pub fn trunk(who: &Who, thick: impl Fn(f64) -> f64) -> Vec<Girth> {
    let rows: &[Girth] = if who.woman { &WOMAN } else { &MAN };
    let dress = |r: &Girth| {
        let add = thick(r.y);
        let [side, front, back] = [r.side, r.front, r.back].map(|v| v * who.girth + add);
        Girth { side, front, back, ..*r }
    };
    rows.iter().map(dress).collect()
}

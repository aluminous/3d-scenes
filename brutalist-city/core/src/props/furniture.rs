//! Benches, chairs, tables and what else stands in cafes, squares and lobbies.

use super::finish::*;
use crate::kit::{Detail, Kit, Sheet, Uv, away_from, grid, towards};
use crate::math::{TAU, Vec3, lerp, smooth, v3};

/// Left and right, or in front and behind.
const BOTH: [f64; 2] = [1., -1.];

/// Two blocks of concrete with planks across.
pub fn bench(kit: &mut Kit) {
    for x in [-0.85, 0.85] {
        kit.slab([x - 0.13, 0., -0.24], [x + 0.13, 0.40, 0.24], CONCRETE);
    }
    for plank in 0..5 {
        let z = -0.27 + f64::from(plank) * 0.11;
        kit.slab([-1.15, 0.40, z], [1.15, 0.455, z + 0.092], WOOD);
    }
}

/// A cafe chair of bent steel and plywood.
pub fn chair(kit: &mut Kit) {
    const STEEL: f64 = 0.011;
    for s in BOTH {
        let front_leg_and_back = [
            [s * 0.19, 0., 0.20, STEEL],
            [s * 0.18, 0.44, 0.17, STEEL],
            [s * 0.18, 0.45, -0.17, STEEL],
            [s * 0.19, 0.82, -0.24, STEEL],
        ];
        kit.pipe(&front_leg_and_back, 5, BLACK_METAL);
        kit.pipe(&[[s * 0.18, 0.44, -0.14, STEEL], [s * 0.20, 0., -0.24, STEEL]], 5, BLACK_METAL);
    }
    kit.slab([-0.20, 0.445, -0.20], [0.20, 0.465, 0.20], PLY);
    // the back is bent round the sitter, and seen from both sides
    for (z, way) in [(-0.205, Vec3::Z), (-0.222, -Vec3::Z)] {
        let back = grid([(0.58, 0.), (0.80, 0.035)], [-0.21, 0., 0.21], |(y, lean), x: f64| {
            v3(x, y, z - lean - 0.02 * (1. - (x / 0.21).powi(2)))
        });
        kit.sheet(&back, PLY, towards(way));
    }
}

/// A round cafe table on one leg.
pub fn round_table(kit: &mut Kit) {
    kit.rings(&[[0., 0.24], [0.02, 0.24], [0.035, 0.03], [0.70, 0.025]], 14, 0., BLACK_METAL);
    kit.rings(&[[0.70, 0.02], [0.70, 0.38], [0.735, 0.38]], 18, 0.60, PALE_TOP);
    kit.disk(v3(0., 0.735, 0.), 0.38, 18, Vec3::Y, PALE_TOP);
}

pub fn parasol(kit: &mut Kit) {
    kit.pipe(&[[0., 0., 0., 0.025], [0., 2.55, 0., 0.022]], 6, CONCRETE);
    kit.rings(&[[0., 0.26], [0.07, 0.26], [0.08, 0.05]], 12, 0.04, CONCRETE);
    // the cloth from above, then its underside: a little lower and a little smaller
    for (seen_from, lower, scale) in [(1.2, 0., 1.), (5., 0.035, 0.985)] {
        let hem = 1.52 * scale;
        let rings = [(hem, 2.12), (hem, 2.24 - lower), (0.8 * scale, 2.46 - lower), (0.001, 2.62 - lower)];
        let cloth = grid(rings, 0..8, |(radius, y), rib| {
            let (sin, cos) = ((f64::from(rib) + 0.5) / 8. * TAU).sin_cos();
            v3(cos * radius, y, sin * radius)
        });
        let uv = |_, ring: usize, rib: usize| [rib as f64, ring as f64 / 3.];
        kit.sheet(&cloth, BRIGHT, Sheet { closed: true, uv: Uv::By(&uv), ..away_from(v3(0., seen_from, 0.)) });
    }
}

/// A molded lounge chair on a splayed steel foot.
pub fn shell(kit: &mut Kit, detail: Detail) {
    let rows = if detail == Detail::Fine { 9 } else { 5 };
    // From the front of the seat to the top of the back, and from one arm to the other. `out` moves the surface out of the
    // chair, `scale` widens it.
    let surface = |out: f64, scale: f64| {
        grid(0..rows, 0..7, move |i, j| {
            let (t, u) = (f64::from(i) / f64::from(rows - 1), f64::from(j) / 3. - 1.);
            let z = lerp(0.34, -0.30, smooth(0., 0.62, t)) - 0.16 * smooth(0.6, 1., t);
            let y = 0.40 + 0.07 * (1. - smooth(0., 0.3, t)) - 0.02 + 0.55 * smooth(0.45, 1., t).powf(1.2);
            let half = 0.34 * scale * (1. - 0.25 * t.powi(3));
            let arm = 0.20 * u.powi(4) * (1. - 0.6 * t);
            let hollow = 0.12 * u * u * smooth(0.4, 1., t);
            v3(u * half, y + arm + out * 0.6, z + hollow + out)
        })
    };
    kit.sheet(&surface(0., 1.), SHELL, towards(v3(0., 1., 0.6)));
    kit.sheet(&surface(-0.018, 1.02), SHELL, towards(v3(0., -1., -0.6)));
    kit.pipe(&[[0., 0.38, -0.02, 0.03], [0., 0.16, -0.02, 0.025]], 6, BLACK_METAL);
    for foot in 0..4 {
        let (sin, cos) = (f64::from(foot) / 4. * TAU + 0.78).sin_cos();
        kit.pipe(&[[0., 0.17, -0.02, 0.016], [cos * 0.30, 0.01, sin * 0.30 - 0.02, 0.012]], 4, BLACK_METAL);
    }
}

pub fn table(kit: &mut Kit) {
    kit.slab([-1.05, 0.70, -0.38], [1.05, 0.745, 0.38], WOOD);
    for x in [-0.95, 0.95] {
        for z in [-0.3, 0.3] {
            kit.pipe(&[[x, 0., z, 0.016], [x, 0.70, z, 0.016]], 5, BLACK_METAL);
        }
    }
    kit.slab([-0.98, 0.60, -0.31], [0.98, 0.64, -0.29], BLACK_METAL);
}

/// A low table: a thick slab on a dark foot.
pub fn slab_table(kit: &mut Kit) {
    kit.slab([-0.80, 0., -0.55], [0.80, 0.10, 0.55], BLACK_METAL);
    kit.slab([-1., 0.10, -0.75], [1., 0.42, 0.75], PALE_TOP);
}

/// For two, with thick arms.
pub fn sofa(kit: &mut Kit) {
    kit.slab([-1.0, 0.05, -0.38], [1.0, 0.20, 0.38], BLACK_METAL);
    for ([x0, x1], [arm0, arm1]) in [([-0.98, -0.02], [-1.16, -0.98]), ([0.02, 0.98], [0.98, 1.16])] {
        kit.slab([x0, 0.20, -0.30], [x1, 0.43, 0.40], UPHOLSTERY);
        kit.slab([x0, 0.36, -0.42], [x1, 0.82, -0.20], UPHOLSTERY);
        kit.slab([arm0, 0.12, -0.42], [arm1, 0.60, 0.40], UPHOLSTERY);
    }
}

/// A round pot for a plant, filled with soil.
pub fn pot(kit: &mut Kit) {
    kit.rings(&[[0., 0.30], [0.55, 0.40], [0.60, 0.41], [0.60, 0.36], [0.52, 0.35]], 16, 0.3, CONCRETE);
    kit.disk(v3(0., 0.54, 0.), 0.36, 14, Vec3::Y, DARK);
}

/// A square planter, filled with soil.
pub fn planter(kit: &mut Kit) {
    kit.open_slab([-0.46, 0., -0.46], [0.46, 0.56, 0.46], BLACK_METAL);
    kit.slab([-0.41, 0.55, -0.41], [0.41, 0.565, 0.41], DARK);
}

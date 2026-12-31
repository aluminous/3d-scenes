//! The course of the canyon. It winds through a tile 4096 m on a side that repeats for ever, so everything here repeats too.
use crate::{builder::Frame, math::*};

/// The side of the tile.
pub const P: f64 = 4096.0;
const W1: f64 = TAU / P;

/// Towers that rise from the river itself: how far along, and how far across as a part of the half width.
pub const ISLANDS: [P2; 3] = [[905.0, 0.34], [2330.0, -0.36], [3480.0, 0.3]];
/// The monumental stair takes the place of one block of the wall on the right.
pub const STAIR_Z: f64 = 3700.0;
pub const STAIR_W: f64 = 190.0;
pub const STAIR_SIDE: f64 = 1.0;
/// How far along the other landmarks are: the ring that the camera flies through,
pub const GATE_Z: f64 = 1480.0;
/// the aqueduct that has sprung a river,
pub const FALLS_Z: f64 = 2830.0;
/// the houses that were built downwards,
pub const HANGING_Z: f64 = 3180.0;
/// and the glazed vault over the slow line, from and to.
pub const TERMINUS_Z: P2 = [1960.0, 2160.0];
/// The middle of the vault.
pub const TERMINUS_MIDDLE: f64 = (TERMINUS_Z[0] + TERMINUS_Z[1]) / 2.0;

/// The shortest way from b to a, given that both repeat.
pub fn apart(a: f64, b: f64) -> f64 {
    let d = wrap(a - b, P);
    if d > P / 2.0 {
        d - P
    } else {
        d
    }
}
/// The middle of the canyon.
pub fn gx(z: f64) -> f64 {
    2048.0 + 175.0 * (W1 * z + 0.6).sin() + 78.0 * (2.0 * W1 * z + 2.1).sin() + 24.0 * (3.0 * W1 * z + 4.0).sin()
}
/// Which way it runs there: metres across per metre along.
pub fn dgx(z: f64) -> f64 {
    (gx(z + 2.0) - gx(z - 2.0)) / 4.0
}
/// Half its width.
pub fn gw(z: f64) -> f64 {
    let mut w = 158.0 + 30.0 * (2.0 * W1 * z + 1.0).sin() + 22.0 * (5.0 * W1 * z + 2.2).sin();
    for [i, _] in ISLANDS {
        w += 78.0 * (-(apart(z, i) / 250.0).powi(2)).exp();
    }
    w
}
/// The clear way the camera cruises along: nothing is built across it.
pub fn way_y(z: f64) -> f64 {
    318.0 + 74.0 * (2.0 * W1 * z + 0.4).sin() + 38.0 * (5.0 * W1 * z + 2.0).sin()
}
pub fn way_x(z: f64) -> f64 {
    let mut x = gx(z) + 42.0 * (3.0 * W1 * z + 1.3).sin();
    for [i, k] in ISLANDS {
        x -= k.signum() * 95.0 * (-(apart(z, i) / 210.0).powi(2)).exp();
    }
    x
}
/// The height of the third railway, which rises and falls.
pub fn high_line(z: f64) -> f64 {
    462.0 + 26.0 * (3.0 * W1 * z).sin()
}

/// A frame standing on one wall of the canyon (side -1 or 1, set so far back), looking across it.
pub fn wall(z: f64, side: f64, back: f64) -> Frame {
    let g = dgx(z);
    let q = hypot([1.0, g]);
    let (nx, nz) = (1.0 / q, -g / q);
    let x = gx(z) + side * (gw(z) + back) * q;
    Frame::new([x, 0.0, z], if side < 0.0 { nx.atan2(nz) } else { (-nx).atan2(-nz) })
}

/// How high the ground lies: rock in ledges, with the river cut through it.
pub fn ground(x: f64, z: f64) -> f64 {
    let course = gx(z) + 34.0 * (4.0 * W1 * z + 1.0).sin() + 14.0 * (9.0 * W1 * z).sin();
    let (a, wide) = ((x - course).abs(), gw(z) * hypot([1.0, dgx(z)]));
    let t = clamp((a - 44.0 - 12.0 * (7.0 * W1 * z).sin()) / (wide - 60.0), 0.0, 1.3);
    if t <= 0.0 {
        return -3.0;
    }
    let bumps = pnoise(x / 64.0, z / 64.0, 64, 2) * 24.0 + pnoise(x / 32.0, z / 32.0, 128, 4) * 11.0 - 16.0;
    let h = 104.0 * t.powf(0.72) * (0.72 + 0.56 * pnoise(x / 64.0, z / 64.0, 64, 1)) + bumps * smooth(0.0, 0.16, t);
    let ledge = 13.0;
    let q = (h / ledge).floor() * ledge;
    lerp(h, q + ledge * smooth(0.45, 0.95, (h - q) / ledge), 0.45) - 2.0
}

//! The gullies in the steep rim of the map. The GPU cuts them into all of the land at once (rim.wgsl in the crate that
//! draws). This works them out for single places, so that the camera and the plants stand on the ground that one sees.
use super::land::height_at;
use crate::maths::{cos, hypot, sin};
use crate::noise::smooth;
use std::f64::consts::TAU;

/// How much higher the land is here than `h` says.
pub(super) fn raised(h: &[f32], x: f64, z: f64) -> f64 {
    let out = smooth(550.0, 650.0, hypot([x, z]));
    if out == 0.0 {
        return 0.0;
    }
    const WIDE: f64 = 6.0;
    let rise = |dx, dz| (height_at(h, x + dx, z + dz) - height_at(h, x - dx, z - dz)) / (2.0 * WIDE);
    let mut slope = [rise(WIDE, 0.0), rise(0.0, WIDE)];
    let amount = out * smooth(0.85, 1.5, hypot(slope));
    if amount == 0.0 {
        return 0.0;
    }
    let mut raised = 0.0;
    let mut size = 110.0;
    for i in 0..4 {
        let steep = hypot(slope);
        let place = [x, z].map(|v| v / size + f64::from(i) * 17.0);
        let [up, along_x, along_z] = gullies(place, [slope[1] / steep, -slope[0] / steep]);
        let deep = 0.10 * amount * steep.min(2.0);
        raised += size * deep * up;
        slope = [slope[0] + deep * along_x, slope[1] + deep * along_z];
        size *= 0.5;
    }
    raised
}

/// See gullies.wgsl.
fn gullies(p: [f64; 2], across: [f64; 2]) -> [f64; 3] {
    const REACH: f64 = 1.15;
    let mut sum = [0.0; 3];
    let mut total = 0.0;
    for k in 0..9 {
        let cell = [p[0].floor() + f64::from(k % 3 - 1), p[1].floor() + f64::from(k / 3 - 1)];
        let shift = random(cell.map(|c| c + 7.3));
        let away = [0, 1].map(|i| p[i] - cell[i] - 0.5 - (shift[i] - 0.5) * 0.7);
        let near = (1.0 - (away[0] * away[0] + away[1] * away[1]) / (REACH * REACH)).max(0.0);
        let turn = (away[0] * across[0] + away[1] * across[1]) * TAU;
        let fall = -sin(turn) * TAU;
        for (sum, wave) in sum.iter_mut().zip([cos(turn), fall * across[0], fall * across[1]]) {
            *sum += near * near * wave;
        }
        total += near * near;
    }
    sum.map(|wave| wave / total)
}

/// The first two numbers of `hash32` in hash.wgsl, in the same precision as there.
fn random(place: [f64; 2]) -> [f64; 2] {
    let fract = |v: f32| v - v.floor();
    let [x, y] = place.map(|v| v as f32);
    let q = [x * 0.1031, y * 0.1030, x * 0.0973].map(fract);
    let mixed = q[0] * (q[1] + 33.33) + q[1] * (q[0] + 33.33) + q[2] * (q[2] + 33.33);
    let [a, b, c] = q.map(|v| v + mixed);
    [(a + b) * c, (a + c) * b].map(|v| fract(v).into())
}

//! Red lights that warn aircraft at night, on masts and on high roofs.

use super::*;

/// The lamp itself, 1.6 metres in size.
pub fn warning_lamp() -> Buf {
    const RED: Mat = plain([200.0, 60.0, 40.0]).flag(flag::RED);
    single(|b| b.lathe([0.0, 0.0], &[[0.05, -0.8], [0.8, -0.4], [0.8, 0.4], [0.05, 0.8]], 8, &RED))
}
/// Where they are. Each has a beat of its own; those of one roof are equally high and blink together.
pub fn warning_lights(city: &City) -> Vec<Placed> {
    let lamp = |p: &P3| {
        let beat = (p[1] * 0.618_034).fract() as f32;
        Placed { own: [beat, 0.0], ..Placed::along(*p, [1.0, 0.0, 0.0], 1.3, 0.0) }
    };
    city.beacons.iter().map(lamp).collect()
}

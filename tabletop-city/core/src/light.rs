//! The light of day, evening and night, for both looks.

use tabletop_gen::world::World;

use crate::math::*;

/// Of each pair, the first is for the paper look, the second for the realistic one.
pub type Pair = [P3; 2];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    /// direction toward the sun or the moon, 1 long
    pub sun: P3,
    /// how few clouds there are, and which part of the endless clouds hangs over the city
    pub cover: f64,
    pub offset: [f64; 2],
    /// 1 at night
    pub night: f64,
    /// share of the windows that are lit
    pub lit: f64,
    /// glow round the sun
    pub glow: f64,
    /// brightness from which things bloom
    pub threshold: f64,
    pub bloom: [f64; 2],
    pub exposure: [f64; 2],
    pub saturation: [f64; 2],
    pub sun_light: Pair,
    /// light from above and from below
    pub sky_light: Pair,
    pub ground_light: Pair,
    pub zenith: Pair,
    pub middle: Pair,
    pub horizon: Pair,
    pub cloud_sun: Pair,
    pub cloud_sky: Pair,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Hour {
    #[default]
    Day,
    Golden,
    Night,
    /// the time by the clock, 0 to 24
    At(f64),
}
impl Hour {
    /// The light of this hour in this place: some have a sun of their own.
    pub fn light_of(self, world: &World) -> Light {
        let suns = world.cx.facts.suns.unwrap_or([DAY.sun, GOLDEN.sun]);
        match self {
            Hour::Day => DAY.from(suns[0]),
            Hour::Golden => GOLDEN.from(suns[1]),
            Hour::Night => NIGHT.from(NIGHT.sun),
            Hour::At(time) => by_the_clock(time, suns),
        }
    }
}
/// The light changes little by little all day long. The suns are those of the day and of the evening.
fn by_the_clock(time: f64, [day, west]: [P3; 2]) -> Light {
    // it rises where it does not set, and in the middle of the day it stands high in the south
    let east = [-west[0], west[1], 0.25];
    let south = [0.0, 0.8, 0.6];
    let times = [
        (5.0, NIGHT.from(NIGHT.sun)),
        (6.0, DUSK.from(east)),
        (7.0, MORNING.from(east)),
        (9.0, DAY.from(mix3(normal(east), south, 0.4))),
        (12.5, DAY.from(south)),
        (15.5, DAY.from(day)),
        (17.5, GOLDEN.from(west)),
        (18.9, DUSK.from(west)),
        (20.0, NIGHT.from(NIGHT.sun)),
    ];
    let next = times.iter().position(|t| time < t.0).unwrap_or(0);
    if next == 0 {
        return times[0].1;
    }
    let ((t, a), (u, b)) = (times[next - 1], times[next]);
    let k = (time - t) / (u - t);
    // each has clouds that suit it
    let Light { cover, offset, .. } = if k < 0.5 { a } else { b };
    Light { cover, offset, ..a.toward(&b, k) }
}

const DAY: Light = Light {
    sun: [-0.62, 0.56, 0.56],
    cover: 0.485,
    offset: [1200.0, -4800.0],
    night: 0.0,
    lit: 0.0,
    glow: 0.55,
    threshold: 1.15,
    bloom: [0.07, 0.2],
    exposure: [1.02, 1.08],
    saturation: [1.14, 1.03],
    sun_light: [[1.50, 1.42, 1.29], [1.72, 1.53, 1.24]],
    sky_light: [[0.225, 0.335, 0.50], [0.36, 0.47, 0.66]],
    ground_light: [[0.13, 0.195, 0.29], [0.20, 0.20, 0.20]],
    zenith: [[0.012, 0.20, 0.52], [0.035, 0.17, 0.43]],
    middle: [[0.075, 0.42, 0.76], [0.20, 0.43, 0.70]],
    horizon: [[0.60, 0.74, 0.86], [0.62, 0.72, 0.80]],
    cloud_sun: [[1.62, 1.57, 1.48], [1.7, 1.58, 1.42]],
    cloud_sky: [[0.36, 0.46, 0.60], [0.36, 0.43, 0.53]],
};
const GOLDEN: Light = Light {
    sun: [-0.86, 0.33, -0.10],
    cover: 0.485,
    offset: [-3200.0, 9800.0],
    night: 0.0,
    lit: 0.22,
    glow: 1.5,
    threshold: 1.15,
    bloom: [0.3, 0.42],
    exposure: [1.12, 1.22],
    saturation: [1.08, 1.02],
    sun_light: [[2.5, 1.46, 0.80], [3.0, 1.62, 0.76]],
    sky_light: [[0.36, 0.37, 0.52], [0.34, 0.37, 0.54]],
    ground_light: [[0.30, 0.25, 0.28], [0.23, 0.19, 0.18]],
    zenith: [[0.05, 0.16, 0.40], [0.05, 0.14, 0.34]],
    middle: [[0.42, 0.44, 0.58], [0.46, 0.42, 0.50]],
    horizon: [[1.02, 0.66, 0.42], [1.10, 0.64, 0.36]],
    cloud_sun: [[1.6, 0.92, 0.55], [1.8, 0.95, 0.5]],
    cloud_sky: [[0.42, 0.38, 0.50], [0.38, 0.34, 0.46]],
};
/// The sun is still low, but the air is clear. Where it stands depends on the place, here and at dusk.
const MORNING: Light = Light {
    sun: [0.86, 0.33, 0.25],
    cover: 0.485,
    offset: [1200.0, -4800.0],
    night: 0.0,
    lit: 0.1,
    glow: 1.1,
    threshold: 1.15,
    bloom: [0.2, 0.32],
    exposure: [1.08, 1.16],
    saturation: [1.1, 1.03],
    sun_light: [[2.1, 1.5, 1.05], [2.5, 1.66, 1.05]],
    sky_light: [[0.30, 0.38, 0.54], [0.33, 0.41, 0.60]],
    ground_light: [[0.24, 0.24, 0.30], [0.21, 0.19, 0.19]],
    zenith: [[0.03, 0.18, 0.45], [0.045, 0.16, 0.39]],
    middle: [[0.26, 0.44, 0.66], [0.34, 0.44, 0.60]],
    horizon: [[0.86, 0.72, 0.64], [0.92, 0.72, 0.60]],
    cloud_sun: [[1.6, 1.2, 0.95], [1.75, 1.25, 0.98]],
    cloud_sky: [[0.40, 0.42, 0.55], [0.38, 0.39, 0.50]],
};
/// The sun has gone, or is not there yet: a last glow at the horizon, and the first lamps are lit.
const DUSK: Light = Light {
    sun: [-0.86, 0.33, -0.10],
    cover: 0.485,
    offset: [-3200.0, 9800.0],
    night: 0.75,
    lit: 0.75,
    glow: 1.3,
    threshold: 0.7,
    bloom: [0.5, 0.65],
    exposure: [1.2, 1.28],
    saturation: [1.1, 1.08],
    sun_light: [[0.42, 0.30, 0.34], [0.40, 0.27, 0.30]],
    sky_light: [[0.17, 0.22, 0.40], [0.13, 0.17, 0.33]],
    ground_light: [[0.12, 0.12, 0.18], [0.09, 0.085, 0.11]],
    zenith: [[0.02, 0.06, 0.20], [0.018, 0.05, 0.16]],
    middle: [[0.12, 0.17, 0.36], [0.12, 0.15, 0.30]],
    horizon: [[0.62, 0.36, 0.32], [0.66, 0.34, 0.27]],
    cloud_sun: [[0.75, 0.42, 0.38], [0.80, 0.42, 0.34]],
    cloud_sky: [[0.17, 0.18, 0.30], [0.15, 0.16, 0.27]],
};
const NIGHT: Light = Light {
    sun: [0.45, 0.62, 0.42],
    cover: 0.50,
    offset: [15200.0, 7800.0],
    night: 1.0,
    lit: 1.0,
    glow: 0.2,
    threshold: 0.42,
    bloom: [0.7, 0.85],
    exposure: [1.25, 1.3],
    saturation: [1.08, 1.1],
    sun_light: [[0.11, 0.155, 0.27], [0.075, 0.11, 0.20]],
    sky_light: [[0.05, 0.085, 0.19], [0.028, 0.048, 0.105]],
    ground_light: [[0.045, 0.055, 0.10], [0.030, 0.030, 0.045]],
    zenith: [[0.004, 0.014, 0.060], [0.003, 0.009, 0.032]],
    middle: [[0.012, 0.040, 0.125], [0.010, 0.026, 0.072]],
    horizon: [[0.055, 0.095, 0.20], [0.060, 0.064, 0.105]],
    cloud_sun: [[0.10, 0.14, 0.24], [0.06, 0.085, 0.15]],
    cloud_sky: [[0.045, 0.065, 0.13], [0.040, 0.042, 0.068]],
};

impl Light {
    /// This light from another direction.
    fn from(self, sun: P3) -> Self {
        Self { sun: normal(sun), ..self }
    }
    /// The light on the way from this one to another. The clouds are those of the other.
    pub fn toward(&self, to: &Light, k: f64) -> Light {
        let pair = |a: Pair, b: Pair| [mix3(a[0], b[0], k), mix3(a[1], b[1], k)];
        let two = |a: [f64; 2], b: [f64; 2]| [lerp(a[0], b[0], k), lerp(a[1], b[1], k)];
        Light {
            sun: normal(mix3(self.sun, to.sun, k)),
            cover: to.cover,
            offset: to.offset,
            night: lerp(self.night, to.night, k),
            lit: lerp(self.lit, to.lit, k),
            glow: lerp(self.glow, to.glow, k),
            threshold: lerp(self.threshold, to.threshold, k),
            bloom: two(self.bloom, to.bloom),
            exposure: two(self.exposure, to.exposure),
            saturation: two(self.saturation, to.saturation),
            sun_light: pair(self.sun_light, to.sun_light),
            sky_light: pair(self.sky_light, to.sky_light),
            ground_light: pair(self.ground_light, to.ground_light),
            zenith: pair(self.zenith, to.zenith),
            middle: pair(self.middle, to.middle),
            horizon: pair(self.horizon, to.horizon),
            cloud_sun: pair(self.cloud_sun, to.cloud_sun),
            cloud_sky: pair(self.cloud_sky, to.cloud_sky),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_day_goes_round_without_a_jump() {
        let suns = [DAY.sun, GOLDEN.sun];
        let all: Vec<Light> = (0..=1440).map(|m| by_the_clock(f64::from(m) / 60.0, suns)).collect();
        for pair in all.windows(2) {
            assert!(pair[1].sun[1] > 0.2 && length(sub(pair[0].sun, pair[1].sun)) < 0.05);
            assert!(
                (pair[0].night - pair[1].night).abs() < 0.02
                    && (pair[0].exposure[0] - pair[1].exposure[0]).abs() < 0.01
            );
        }
        assert!(all[0] == NIGHT.from(NIGHT.sun) && all[1440] == all[0]);
        assert!(all[1050] == GOLDEN.from(GOLDEN.sun));
    }
}

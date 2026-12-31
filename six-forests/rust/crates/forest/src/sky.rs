//! Where the light comes from at any moment: the paths of sun and moon, the colour they reach the forest with, and the
//! light from each side of the sky. The shaders draw the visible sky with the same single-scattering atmosphere.
use std::f64::consts::{PI, TAU};

use glam::{DVec3, Vec3Swizzles, dvec3};
use grow::noise::clamp01;

// The atmosphere, in kilometres and per kilometre.
pub const GROUND: f64 = 6360.0;
pub const TOP: f64 = 6460.0;
const RAYLEIGH: DVec3 = dvec3(5.802e-3, 13.558e-3, 33.1e-3);
const MIE: f64 = 3.996e-3;
const MIE_LOST: f64 = 4.44e-3; // scattered or absorbed
const OZONE: DVec3 = dvec3(0.65e-3, 1.881e-3, 0.085e-3);

/// Height of the eye above sea level.
const EYE: f64 = 0.05;

/// Sunlight and moonlight outside the atmosphere.
pub const SUN_E: DVec3 = dvec3(20.0, 19.4, 18.6);
pub const MOON_E: DVec3 = dvec3(0.030, 0.040, 0.062);
/// What the air gives off by itself.
const AIRGLOW: DVec3 = dvec3(0.0011, 0.0015, 0.0026);

/// The latitude, which is also how far the axis of the turning stars stands above the horizon.
pub const LATITUDE: f64 = 0.76;

/// Everything the light depends on for one moment.
#[derive(Clone, Debug)]
pub struct Light {
    /// Towards the sun and the moon.
    pub sun: DVec3,
    pub moon: DVec3,
    /// How far the sky has turned since noon, in radians.
    pub turn: f64,
    /// Towards whichever of the two lights the ground, kept a little above the horizon; and its colour.
    pub dir: DVec3,
    pub key: DVec3,
    /// Light from the six sides: +x, -x, +y, -y, +z, -z.
    pub amb: [DVec3; 6],
    /// Colour of the sun's disc.
    pub sun_disc: DVec3,
    /// Light on the clouds: direction and colour, and the colour on cirrus eight kilometres up.
    pub cloud_dir: DVec3,
    pub cloud_key: DVec3,
    pub cirrus: DVec3,
    /// 1 by day, 0 by night.
    pub day: f64,
    /// How clearly the stars show, and how far the eye has gone over to night vision.
    pub stars: f64,
    pub night_eye: f64,
    /// Expected brightness of the scene, and the brightness a print of it should average.
    pub meter: f64,
    pub key18: f64,
}

/// How much air, haze and ozone there is `h` kilometres up, compared with where each is thickest.
fn density(h: f64) -> DVec3 {
    dvec3((-h / 8.0).exp(), (-h / 1.2).exp(), (1.0 - (h - 25.0).abs() / 15.0).max(0.0))
}

/// Light lost on the way through so much air, haze and ozone.
fn extinction(depth: DVec3) -> DVec3 {
    RAYLEIGH * depth.x + DVec3::splat(MIE_LOST * depth.y) + OZONE * depth.z
}

/// Kilometres from height `y` to the edge of space, where `mu` is the cosine of the angle from straight up.
fn to_space(y: f64, mu: f64) -> f64 {
    let r = GROUND + y;
    let b = r * mu;
    -b + (b * b - r * r + TOP * TOP).max(0.0).sqrt()
}

/// Cuts a path into `n` steps that lengthen with distance: the middle and the length of each.
fn steps(n: u32, length: f64) -> impl Iterator<Item = (f64, f64)> {
    let edge = move |i: u32| (i as f64 / n as f64).powi(2) * length;
    (0..n).map(move |i| ((edge(i) + edge(i + 1)) / 2.0, edge(i + 1) - edge(i)))
}

/// Share of the light that reaches height `y` from a source at `mu`, the cosine of its angle from straight up.
pub fn transmittance(y: f64, mu: f64) -> DVec3 {
    if mu < -0.12 {
        return DVec3::ZERO;
    }
    let r = GROUND + y;
    let mut depth = DVec3::ZERO;
    for (t, dt) in steps(18, to_space(y, mu)) {
        let h = (r * r + t * t + 2.0 * r * t * mu).sqrt() - GROUND;
        if h < -2.0 {
            return DVec3::ZERO; // the earth is in the way
        }
        depth += density(h.max(0.0)) * dt;
    }
    (-extinction(depth)).exp()
}

/// Light the air scatters down from direction `d` when a source of strength `e` stands towards `l`. Its glow round the
/// sun is softer than in the visible sky, so that the light below changes smoothly.
fn radiance(d: DVec3, l: DVec3, e: DVec3) -> DVec3 {
    const G: f64 = 0.5;
    let c = d.dot(l);
    let air_phase = 0.0597 * (1.0 + c * c);
    let haze_phase = 0.1194 * (1.0 - G * G) * (1.0 + c * c) / ((2.0 + G * G) * (1.0 + G * G - 2.0 * G * c).powf(1.5));
    let (mut light, mut lost) = (DVec3::ZERO, DVec3::ZERO);
    for (t, dt) in steps(8, to_space(EYE, d.y.max(0.01)).min(400.0)) {
        let p = d * t + DVec3::Y * (GROUND + EYE);
        let r = p.length();
        let air = density(r - GROUND);
        lost += extinction(air) * dt;
        // the .08 stands in for light scattered more than once
        let scattered = RAYLEIGH * (air.x * (air_phase + 0.08)) + DVec3::splat(MIE * air.y * haze_phase);
        light += e * (-lost).exp() * transmittance(r - GROUND, p.dot(l) / r) * scattered * dt;
    }
    // ozone, and light bounced many times, keep a twilight sky blue rather than violet
    let twilight = clamp01((0.04 - l.y) / 0.09) * clamp01((d.y - 0.06) / 0.34);
    light * (DVec3::ONE + dvec3(-0.36, 0.04, 0.24) * twilight)
}

/// The afterglow by height above the horizon: orange, then yellow, teal and deep blue on the side of the sunset...
const GLOW_WEST: [(f64, DVec3); 6] = [
    (0.0, dvec3(3.0, 0.98, 0.16)),
    (0.11, dvec3(2.5, 1.05, 0.24)),
    (0.20, dvec3(1.45, 1.12, 0.56)),
    (0.33, dvec3(0.50, 0.86, 0.80)),
    (0.58, dvec3(0.17, 0.44, 0.80)),
    (1.0, dvec3(0.08, 0.21, 0.54)),
];
/// ...and on the side facing it.
const GLOW_EAST: [(f64, DVec3); 5] = [
    (0.0, dvec3(0.17, 0.30, 0.56)),
    (0.10, dvec3(0.30, 0.31, 0.50)),
    (0.20, dvec3(0.22, 0.31, 0.58)),
    (0.45, dvec3(0.12, 0.29, 0.64)),
    (1.0, dvec3(0.08, 0.21, 0.54)),
];

/// The colour a ramp of (height, colour) stops has at height `e`.
fn ramp(stops: &[(f64, DVec3)], e: f64) -> DVec3 {
    let above = stops.partition_point(|s| s.0 < e).clamp(1, stops.len() - 1);
    let (lo, hi) = (stops[above - 1], stops[above]);
    lo.1.lerp(hi.1, clamp01((e - lo.0) / (hi.0 - lo.0)))
}

/// Light that has bounced more than once keeps the sky glowing long after sunset. This is what it adds in direction
/// `d`.
fn afterglow(d: DVec3, sun: DVec3) -> DVec3 {
    if sun.y > 0.06 || sun.y < -0.37 {
        return DVec3::ZERO;
    }
    let strength = 0.062 * (sun.y * 14.0).exp() * clamp01((0.06 - sun.y) / 0.11) * clamp01((sun.y + 0.37) / 0.07);
    let height = d.y.max(0.0) * (1.0 - 1.2 * sun.y.min(0.0)); // it sinks as the sun does
    let (d, sun) = (d.xz(), sun.xz());
    let facing = d.dot(sun) / (d.length() * sun.length() + 1e-5);
    let west = (0.5 + 0.5 * facing).powf(2.5);
    ramp(&GLOW_EAST, height).lerp(ramp(&GLOW_WEST, height), west) * strength
}

/// Where the sun and the moon stand, and how far the sky has turned.
fn celestial(hour: f64) -> (DVec3, DVec3, f64) {
    let (sin_lat, cos_lat) = LATITUDE.sin_cos();
    let place = |turn: f64, declination: f64| {
        let (sd, cd) = declination.sin_cos();
        let (st, ct) = turn.sin_cos();
        dvec3(-cd * st, sin_lat * sd + cos_lat * cd * ct, sin_lat * cd * ct - cos_lat * sd).normalize()
    };
    let turn = (hour - 12.0) / 24.0 * TAU;
    (place(turn, 0.2), place(turn + PI * 0.94, 0.1), turn)
}

/// Directions spread evenly over the sky.
fn sky_directions() -> impl Iterator<Item = DVec3> {
    const N: u32 = 18;
    (0..N).map(|i| {
        let y = (i as f64 + 0.5) / N as f64;
        let r = (1.0 - y * y).sqrt();
        let (s, c) = (i as f64 * 2.39996).sin_cos();
        dvec3(c * r, y, s * r)
    })
}

/// Mean light of a clear sky as seen from each of the six sides, and over the whole of it.
fn clear_sky(sun: DVec3, moon: DVec3) -> ([DVec3; 6], DVec3) {
    let moonlit = moon.y > -0.1 && sun.y < 0.05;
    let (mut sides, mut weights) = ([DVec3::ZERO; 6], [0.0; 6]);
    let (mut sum, mut count) = (DVec3::ZERO, 0.0);
    for d in sky_directions() {
        let mut c = radiance(d, sun, SUN_E) * 1.25 + afterglow(d, sun) + AIRGLOW;
        if moonlit {
            c += radiance(d, moon, MOON_E);
        }
        sum += c;
        count += 1.0;
        for (i, facing) in [d.x, -d.x, d.y, -d.y, d.z, -d.z].into_iter().enumerate() {
            sides[i] += c * facing.max(0.0);
            weights[i] += facing.max(0.0);
        }
    }
    for (side, w) in sides.iter_mut().zip(weights) {
        *side /= f64::max(w, 1e-4);
    }
    (sides, sum / count)
}

const UP: usize = 2;
const DOWN: usize = 3;
const LEVEL: [usize; 4] = [0, 1, 4, 5];

/// Light from the six sides under a sky with so much cloud, including what the lit ground throws back.
fn ambient(sun: DVec3, moon: DVec3, sun_t: DVec3, key: DVec3, key_height: f64, cover: f64) -> [DVec3; 6] {
    let (mut amb, mean) = clear_sky(sun, moon);
    let grey =
        (dvec3(0.35, 0.35, 0.35) + sun_t * 0.65) * (sun.y.max(0.0) * 20.0 * 0.072) + mean.element_sum() / 3.0 * 0.55;
    let overcast = clamp01((cover - 0.1) / 0.75);
    for (i, side) in amb.iter_mut().enumerate() {
        let (cloud, open) = match i {
            UP => (1.2, 1.0),
            DOWN => (0.85, 0.0),
            _ => (0.85, 0.66), // half of what a wall sees is ground
        };
        *side = side.lerp(grey * dvec3(0.98, 1.0, 1.05) * cloud, overcast * 0.85) * open;
    }
    let bounced = (key * key_height * 0.32 * (1.0 - overcast * 0.6) + amb[UP]) * dvec3(0.13, 0.12, 0.07);
    amb[DOWN] = bounced * 1.5 + amb[UP] * 0.05;
    for i in LEVEL {
        amb[i] += bounced * 0.6;
    }
    amb
}

fn luminance(c: DVec3) -> f64 {
    c.dot(dvec3(0.2126, 0.7152, 0.0722))
}

/// The light at `hour` (0 to 24) when so much of the sky (0 to 1) is under cloud.
pub fn lighting(hour: f64, cover: f64) -> Light {
    let (sun, moon, turn) = celestial(hour);
    let sun_t = transmittance(EYE, sun.y);
    let moonlight =
        MOON_E * transmittance(EYE, moon.y) * clamp01((moon.y - 0.02) / 0.1) * clamp01((-0.045 - sun.y) / 0.11);

    let sun_leads = sun.y > -0.03;
    let mut dir = if sun_leads { sun } else { moon };
    if dir.y < 0.035 {
        dir = dvec3(dir.x, 0.035, dir.z).normalize(); // a level light would throw endless shadows
    }
    let bare = if sun_leads { SUN_E * sun_t * clamp01((sun.y + 0.015) / 0.05) } else { moonlight * 1.6 };
    let key = bare * (1.0 - 0.93 * clamp01((cover - 0.62) / 0.35));
    let amb = ambient(sun, moon, sun_t, key, dir.y, cover);

    // clouds stand higher, so they see the sun for longer than the ground does
    let (cloud_dir, cloud_key) = if sun.y > -0.045 {
        (sun, SUN_E * transmittance(1.2, sun.y) * clamp01((sun.y + 0.045) / 0.04))
    } else {
        (moon, moonlight * 1.6)
    };
    let cirrus = if sun.y > -0.10 {
        SUN_E * transmittance(8.5, sun.y) * clamp01((sun.y + 0.10) / 0.05) + moonlight
    } else {
        moonlight * 1.6
    };
    Light {
        sun,
        moon,
        turn,
        dir,
        key,
        amb,
        sun_disc: sun_t,
        cloud_dir,
        cloud_key,
        cirrus,
        day: clamp01((sun.y + 0.12) / 0.22),
        stars: clamp01((-0.035 - sun.y) / 0.22),
        night_eye: clamp01((-0.09 - sun.y) / 0.20),
        meter: luminance(amb[UP]) * 0.22 + luminance(key) * dir.y * 0.035 + 0.0004,
        key18: 0.185 - 0.143 * clamp01((0.01 - sun.y) / 0.28).powf(0.7),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With the clock running nothing may jump, least of all when the moon takes over from the sun.
    #[test]
    fn dawn_and_dusk_change_smoothly() {
        const STEP: f64 = 0.002; // four pictures at the usual pace
        for (from, cover) in [(3.5, 0.0), (3.5, 0.8), (17.0, 0.0), (17.0, 0.8)] {
            let mut last = lighting(from, cover);
            for i in 1..2000 {
                let hour = from + f64::from(i) * STEP;
                let now = lighting(hour, cover);
                let change = |a: DVec3, b: DVec3| (a - b).length() / now.meter;
                // sloping ground shows a change of direction as well as one of colour
                let key = change(now.key.x * now.dir, last.key.x * last.dir);
                let sides = now.amb.iter().zip(last.amb).map(|(a, b)| change(*a, b)).fold(0.0, f64::max);
                let exposure = (now.meter / last.meter - 1.0).abs();
                assert!(key < 2.5 && sides < 0.3 && exposure < 0.015, "{hour:.3} h: {key} {sides} {exposure}");
                last = now;
            }
        }
    }
}

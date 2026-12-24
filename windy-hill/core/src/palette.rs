//! The colours of the hours.

use crate::math::*;

/// What the light does at one hour: 0 noon, 1 night, 2 noon again.
#[derive(Clone, Copy)]
pub struct Palette {
    pub sun: V3,
    pub shade: V3,
    pub fog: V3,
    /// The sky from top to horizon.
    pub top: V3,
    pub mid: V3,
    pub hor: V3,
    /// The five tones of the clouds, light to dark.
    pub cloud: [V3; 5],
    pub ink: V3,
    pub air: V3,
    /// Where the light comes from.
    pub dir: V3,
    /// How much of the sun's disc is to be seen, and how far it is night.
    pub disc: f64,
    pub night: f64,
    /// How much mist there is.
    pub mist: f64,
}

const fn hex(c: u32) -> V3 {
    [(c >> 16 & 255) as f64 / 255., (c >> 8 & 255) as f64 / 255., (c & 255) as f64 / 255.]
}

#[rustfmt::skip]
const NOON: Palette =
    Palette { sun: [1.06, 1.04, 0.95], shade: [0.37, 0.50, 0.60], fog: hex(0x79b7d8), top: hex(0x0a4585), mid: hex(0x1f74b9), hor: hex(0x90cde6),
        cloud: [hex(0xfffdf0), hex(0xdcebf3), hex(0xa6cae4), hex(0x719fca), hex(0x4f86b8)], air: hex(0x2876a9), ink: hex(0x10243c), dir: [0.60, 0.66, 0.30], disc: 1., night: 0., mist: 0. };

/// The hours from noon to night are the original's. After them it dawns.
#[rustfmt::skip]
const HOURS: [(f64, Palette); 9] = [
    (0., NOON),
    (0.32, Palette { sun: [1.10, 1.0, 0.80], shade: [0.37, 0.46, 0.56], fog: hex(0xa3c3cf), top: hex(0x164f8d), mid: hex(0x3f86ba), hor: hex(0xd9dcc4),
        cloud: [hex(0xfff8dc), hex(0xf2e3cc), hex(0xb9c7d2), hex(0x7f9dbf), hex(0x5a80ac)], air: hex(0x4a8aa6), ink: hex(0x1a2740), dir: [-0.12, 0.60, -0.52], disc: 1., night: 0., mist: 0. }),
    (0.56, Palette { sun: [1.22, 0.88, 0.55], shade: [0.40, 0.37, 0.50], fog: hex(0xeab08c), top: hex(0x2f5c9a), mid: hex(0xc38d8b), hor: hex(0xffd392),
        cloud: [hex(0xfff1c6), hex(0xffca8e), hex(0xec9a80), hex(0xa87492), hex(0x6d6394)], air: hex(0xb3747c), ink: hex(0x2a2140), dir: [-0.05, 0.205, -0.97], disc: 1., night: 0., mist: 0.4 }),
    (0.76, Palette { sun: [0.74, 0.54, 0.62], shade: [0.27, 0.26, 0.44], fog: hex(0x9c6688), top: hex(0x17275a), mid: hex(0x66478a), hor: hex(0xf58d68),
        cloud: [hex(0xffb892), hex(0xd37d8d), hex(0x885a8e), hex(0x54407a), hex(0x373063)], air: hex(0x573d78), ink: hex(0x171433), dir: [-0.06, 0.17, -0.985], disc: 0.35, night: 0.22, mist: 1. }),
    (1., Palette { sun: [0.42, 0.56, 0.80], shade: [0.115, 0.175, 0.32], fog: hex(0x234269), top: hex(0x050c24), mid: hex(0x0d214a), hor: hex(0x2f5585),
        cloud: [hex(0xa4bddb), hex(0x6683ae), hex(0x3d5988), hex(0x28406f), hex(0x1a2d55)], air: hex(0x132c55), ink: hex(0x050a1c), dir: [0.52, 0.62, -0.42], disc: 0., night: 1., mist: 0.7 }),
    (1.22, Palette { sun: [0.46, 0.50, 0.68], shade: [0.20, 0.27, 0.43], fog: hex(0x6f86ae), top: hex(0x143468), mid: hex(0x5273ae), hor: hex(0xf2b5a4),
        cloud: [hex(0xf3c3b6), hex(0xb596b6), hex(0x7c80b2), hex(0x546a9e), hex(0x3b5286)], air: hex(0x4b6896), ink: hex(0x111b3a), dir: [0.57, 0.13, -0.81], disc: 0., night: 0.3, mist: 1. }),
    (1.42, Palette { sun: [1.18, 0.90, 0.70], shade: [0.35, 0.41, 0.57], fog: hex(0xe6c3bb), top: hex(0x2c69ab), mid: hex(0x93b7d6), hor: hex(0xffdcb4),
        cloud: [hex(0xfff3dd), hex(0xffd2bd), hex(0xd9aebf), hex(0x9c97c2), hex(0x7186b8)], air: hex(0x8f9cbc), ink: hex(0x22284c), dir: [0.57, 0.18, -0.80], disc: 1., night: 0., mist: 1.1 }),
    (1.68, Palette { sun: [1.13, 1.02, 0.86], shade: [0.37, 0.48, 0.58], fog: hex(0xa8cede), top: hex(0x165a9d), mid: hex(0x459aca), hor: hex(0xdcebdf),
        cloud: [hex(0xfffbee), hex(0xf0ebe6), hex(0xb6d2e6), hex(0x7da8d0), hex(0x588bbd)], air: hex(0x4793b6), ink: hex(0x162a4a), dir: [0.76, 0.50, -0.42], disc: 1., night: 0., mist: 0.2 }),
    (2., NOON),
];

/// From one hour to another the shorter way round the day.
pub fn hours_between(from: f64, to: f64) -> f64 {
    let hours = (to - from).rem_euclid(2.);
    if hours > 1. {
        hours - 2.
    } else {
        hours
    }
}

/// The colours at `t`: 0 noon, 1 night, 2 noon again.
pub fn palette(t: f64) -> Palette {
    let mut i = 0;
    while i < HOURS.len() - 2 && t > HOURS[i + 1].0 {
        i += 1;
    }
    let ((ta, a), (tb, b)) = (&HOURS[i], &HOURS[i + 1]);
    let k = sstep(0., 1., (t - ta) / (tb - ta));
    let m = |a: V3, b: V3| lerp3(a, b, k);
    Palette {
        sun: m(a.sun, b.sun),
        shade: m(a.shade, b.shade),
        fog: m(a.fog, b.fog),
        top: m(a.top, b.top),
        mid: m(a.mid, b.mid),
        hor: m(a.hor, b.hor),
        cloud: std::array::from_fn(|j| m(a.cloud[j], b.cloud[j])),
        ink: m(a.ink, b.ink),
        air: m(a.air, b.air),
        dir: norm(m(a.dir, b.dir)),
        disc: mix(a.disc, b.disc, k),
        night: mix(a.night, b.night, k),
        mist: mix(a.mist, b.mist, k),
    }
}

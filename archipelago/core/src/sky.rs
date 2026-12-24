//! Light through the day: colours keyed by hour, and where the sun and moon stand.
use std::f64::consts::PI;

type C = [f64; 3];
/// hour, then sRGB hex: light, lit cloud, cloud shade, cloud base, haze, zenith, horizon
const KEYS: [(f64, [u32; 7]); 12] = [
    (0.0, [0x9db8ff, 0x7088c4, 0x25356a, 0x121d42, 0x14224a, 0x050a1d, 0x1c3060]),
    (4.6, [0x9db8ff, 0x7088c4, 0x26366b, 0x131e44, 0x182650, 0x080e28, 0x28396c]),
    (5.6, [0xd89aa8, 0xb49ac4, 0x585892, 0x333a70, 0x5d5a8e, 0x232e64, 0xdc9a9c]),
    (6.5, [0xffb890, 0xffd3b6, 0x7d76ae, 0x474f8c, 0xa996b8, 0x4164a6, 0xffc9a6]),
    (7.8, [0xffe2bc, 0xfff0da, 0x7d8dc6, 0x43609f, 0x8fb3da, 0x2f6cb8, 0xe6e6e2]),
    (12.0, [0xfffaf0, 0xffffff, 0x8aa4da, 0x4a74b6, 0x86b9e4, 0x1f62b8, 0xc6e4f4]),
    (15.6, [0xfff0d0, 0xfff6e0, 0x7a8fcc, 0x3f62a6, 0x84aedc, 0x2660b2, 0xd6e2ea]),
    (17.0, [0xffcb84, 0xffe9ba, 0x6c76b4, 0x37498c, 0x93a4d6, 0x3259a4, 0xffdca6]),
    (17.8, [0xff9a60, 0xffbe86, 0x6d609f, 0x383b78, 0xa883a6, 0x34468c, 0xffa878]),
    (18.7, [0xd07a90, 0xa58cb8, 0x504c88, 0x2c3066, 0x5a5088, 0x1b2456, 0xdc7f86]),
    (20.0, [0x9db8ff, 0x7088c4, 0x26366b, 0x131e44, 0x182650, 0x080e28, 0x28396c]),
    (24.0, [0x9db8ff, 0x7088c4, 0x25356a, 0x121d42, 0x14224a, 0x050a1d, 0x1c3060]),
];

pub fn ss(a: f64, b: f64, x: f64) -> f64 {
    let x = ((x - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
fn norm(v: C) -> C {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    v.map(|x| x / l)
}
fn rgb(h: u32) -> C {
    [16, 8, 0].map(|s| ((h >> s & 255) as f64 / 255.0).powf(2.2))
}

pub struct Light {
    pub l: C, pub moon: C, pub sun: C, pub lit: C, pub shade: C, pub base: C, pub haze: C, pub zen: C, pub hor: C,
    pub glow: f64, pub night: f64, pub dark: f64,
}

pub fn light(h: f64) -> Light {
    let mut i = 0;
    while i < KEYS.len() - 2 && KEYS[i + 1].0 <= h { i += 1; }
    let f = (h - KEYS[i].0) / (KEYS[i + 1].0 - KEYS[i].0);
    let m = |k: usize| -> C {
        let (a, b) = (rgb(KEYS[i].1[k]), rgb(KEYS[i + 1].1[k]));
        [0, 1, 2].map(|j| a[j] + (b[j] - a[j]) * f)
    };
    let a = (h - 6.0) / 12.0 * PI;
    let sun = norm([a.cos(), a.sin() * 0.95 + 0.07, -0.38 - 0.22 * a.sin()]);
    let up = sun[1] > -0.015;
    let ma = (h + 6.0) / 12.0 * PI;
    let moon = norm([ma.cos(), 0.60 * ma.sin() + 0.06, -0.86]); // the moon keeps low, so its path lies on the water ahead
    let k = if up { ss(-0.015, 0.12, sun[1]) * (1.75 - 0.75 * ss(0.12, 0.55, sun[1])) } else { ss(0.02, 0.30, moon[1]) * 0.22 };
    Light {
        l: if up { sun } else { moon }, moon, sun: m(0).map(|v| v * k), lit: m(1), shade: m(2), base: m(3), haze: m(4), zen: m(5), hor: m(6),
        glow: if up { ss(-0.015, 0.1, sun[1]) } else { 0.75 * ss(0.02, 0.30, moon[1]) },
        night: ss(0.06, -0.12, sun[1]), dark: ss(-0.05, -0.34, sun[1]),
    }
}

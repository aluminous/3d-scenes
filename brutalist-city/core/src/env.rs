//! Sun, moon and weather: how strong every light is and which color it has, and how the picture is graded.

use crate::math::{PI, Vec3, lerp, smooth, v3};
use bytemuck::{Pod, Zeroable};

/// A kind of weather, or something between two of them while it changes.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Weather {
    /// How much of the sky has clouds, how gray and closed their cover is, and how dark they are.
    pub cover: f64,
    pub over: f64,
    pub dark: f64,
    /// How much of the light of sun or moon gets through.
    pub direct: f64,
    /// How milky the sky is.
    pub pale: f64,
    /// Exposure.
    pub bias: f64,
    /// How dense the fog is at the ground, over which height it thins out, and what is in the air at any height.
    pub fog: f64,
    pub fog_height: f64,
    pub haze: f64,
    /// How much light the fog catches.
    pub scatter: f64,
    /// Dust in the air.
    pub mie: f64,
    /// How wet the ground is.
    pub wet: f64,
    pub rain: f64,
    pub snow: f64,
    pub wind: f64,
    /// 1 when there is thunder and lightning.
    pub storm: f64,
}

#[rustfmt::skip]
impl Weather {
    pub const CLEAR: Self = Self {
        cover: 0.4, over: 0., dark: 0.15, direct: 1., pale: 0., bias: 1.,
        fog: 0.0011, fog_height: 20., haze: 0.0003, scatter: 1., mie: 1.1,
        wet: 0., rain: 0., snow: 0., wind: 0.5, storm: 0.,
    };
    pub const HAZE: Self = Self {
        cover: 0.1, over: 0.1, dark: 0.1, direct: 0.86, pale: 0., bias: 1.,
        fog: 0.0052, fog_height: 42., haze: 0.001, scatter: 1.25, mie: 4.,
        wet: 0., rain: 0., snow: 0., wind: 0.25, storm: 0.,
    };
    pub const OVERCAST: Self = Self {
        cover: 0.74, over: 0.72, dark: 0.08, direct: 0.16, pale: 0.75, bias: 1.,
        fog: 0.0016, fog_height: 40., haze: 0.00052, scatter: 0.8, mie: 2.,
        wet: 0., rain: 0., snow: 0., wind: 0.6, storm: 0.,
    };
    pub const RAIN: Self = Self {
        cover: 0.9, over: 0.85, dark: 0.5, direct: 0.04, pale: 0.3, bias: 0.94,
        fog: 0.0034, fog_height: 50., haze: 0.001, scatter: 0.8, mie: 2.,
        wet: 1., rain: 0.65, snow: 0., wind: 0.9, storm: 0.,
    };
    pub const STORM: Self = Self {
        cover: 0.97, over: 0.35, dark: 0.92, direct: 0.06, pale: 0., bias: 0.74,
        fog: 0.0026, fog_height: 60., haze: 0.0008, scatter: 0.8, mie: 2.,
        wet: 1., rain: 1., snow: 0., wind: 1.6, storm: 1.,
    };
    pub const MIST: Self = Self {
        cover: 0.12, over: 0.34, dark: 0.1, direct: 0.66, pale: 0.6, bias: 1.,
        fog: 0.0135, fog_height: 24., haze: 0.0022, scatter: 1.25, mie: 4.,
        wet: 0.2, rain: 0., snow: 0., wind: 0.15, storm: 0.,
    };
    pub const SNOW: Self = Self {
        cover: 0.2, over: 0.93, dark: 0.06, direct: 0.1, pale: 1., bias: 0.98,
        fog: 0.0042, fog_height: 60., haze: 0.0014, scatter: 0.8, mie: 2.,
        wet: 0.1, rain: 0., snow: 1., wind: 0.45, storm: 0.,
    };
}

impl Weather {
    /// Every kind with its name.
    pub const ALL: [(&'static str, Self); 7] = [
        ("Clear", Self::CLEAR),
        ("Haze", Self::HAZE),
        ("Overcast", Self::OVERCAST),
        ("Rain", Self::RAIN),
        ("Storm", Self::STORM),
        ("Mist", Self::MIST),
        ("Snow", Self::SNOW),
    ];

    /// Goes a part of the way to another kind of weather: nowhere at 0, all the way at 1.
    pub fn approach(&mut self, other: &Self, part: f64) {
        let now: &mut [f64; 16] = bytemuck::cast_mut(self);
        let then: &[f64; 16] = bytemuck::cast_ref(other);
        for (now, then) in now.iter_mut().zip(then) {
            *now += (then - *now) * part;
        }
    }
}

/// The light at one moment, and how the picture is graded. Colors are red, green and blue.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Env {
    /// The time of day in hours, 0 to 24.
    pub hour: f64,
    /// 0 by day, 1 at night.
    pub night: f64,

    /// Directions towards sun and moon, and towards the one of them that casts the shadows.
    pub sun: Vec3,
    pub moon: Vec3,
    pub light: Vec3,
    pub light_color: Vec3,
    /// Color of the sun above the clouds, and how much of its disc shows through them.
    pub sun_color: Vec3,
    pub disc: f64,
    /// Strength of the light that the air scatters, and its tint.
    pub sun_power: f64,
    pub sun_tint: Vec3,

    /// How much of the sky has clouds, and the color of the sides that the sun reaches and does not reach.
    pub cover: f64,
    pub cloud_sun: Vec3,
    pub cloud_shade: Vec3,
    /// Color of a closed cover of clouds.
    pub over: Vec3,
    /// How milky the blue of the sky is, by day and in this weather, and how cool the shade is while the sun is low.
    pub wash: f64,
    pub pale: f64,
    pub cool: f64,
    /// Color of the sky at night, and how well one sees the stars.
    pub night_color: Vec3,
    pub stars: f64,

    /// The ground, seen from far above.
    pub ground: Vec3,
    /// Strength of the light from the sky.
    pub ambient: Vec3,
    pub fog_tint: Vec3,
    /// How much light the fog catches.
    pub scatter: f64,

    /// Street lamps, 0 to 1.
    pub lamp: f64,
    /// Share of windows with somebody at home, and how bright these are.
    pub lit: f64,
    pub window_glow: f64,
    /// Light in the shops, of signs and panels, and of the lamps inside the halls.
    pub shop: f64,
    pub glow: f64,
    pub lamp_indoors: Vec3,

    /// Grading: tints of dark and bright parts, saturation, contrast, exposure, and light that spills over.
    pub shadow_tint: Vec3,
    pub light_tint: Vec3,
    pub saturation: f64,
    pub contrast: f64,
    pub bias: f64,
    pub bloom: f64,
}

/// The light at `hour`, 0 to 24, in this weather.
pub fn environment(hour: f64, w: &Weather) -> Env {
    let sun = in_the_sky(hour, 12.);
    let moon = in_the_sky((hour + 11.2) % 24., -4.);
    let p = Phase::new(sun);
    let window_glow = window_glow(&p, w);

    let sun_color = sun_color(sun, &p, w);
    let moon_color = moon_color(moon, &p, w);
    // the moon takes over while neither of them has any light
    let (up, up_color) = if p.height < -1.2 { (moon, moon_color) } else { (sun, sun_color) };
    let light = not_too_low(up);
    let light_color = up_color * w.direct;

    let zenith = zenith(&p);
    let town = town(&p);
    let over = closed_clouds(zenith, town, w);
    // clear evening air keeps the shade cool and lets the lamps be the warm thing; haze keeps its orange
    let cool = p.colored() * (1. - p.night * 0.5) * (1. - smooth(1.3, 3.4, w.mie) * 0.8);

    Env {
        hour,
        night: p.night,

        sun,
        moon,
        light,
        light_color,
        sun_color,
        disc: (1. - w.over) * smooth(-1.2, 0., p.height),
        sun_power: SUN,
        sun_tint: Vec3::ONE.lerp(v3(1.06, 1., 0.93), p.gold * 0.8),

        cover: w.cover * lerp(1., 0.5, cool * (1. - w.over)),
        cloud_sun: lit_clouds(high_sun(sun, &p), cool, w) + moon_color * 5.,
        cloud_shade: lean(shade(zenith, town, w), v3(0.84, 1.02, 1.2), cool * 0.8),
        over,
        wash: wash(&p, w),
        pale: w.pale,
        cool,
        night_color: night_color(town, &p),
        stars: p.night * (1. - w.over) * 0.5,

        ground: lean(
            ground(light, light_color, zenith.lerp(over, w.over)) + town * 0.25,
            v3(1.05, 1., 0.92),
            cool * 0.6,
        ),
        ambient: ambient(&p, cool),
        fog_tint: fog_tint(&p, w),
        scatter: w.scatter * lerp(1., 1.15, p.gold),

        lamp: street_lamps(&p, w),
        lit: windows_lit(hour, w),
        window_glow,
        shop: shops(hour),
        glow: lerp(lerp(1.7, 1.2, p.colored()), 0.42, p.night),
        lamp_indoors: v3(1., 0.68, 0.40) * lerp(window_glow * (1. + 0.6 * p.night), 0.62, p.dusk) * 1.05,

        shadow_tint: shadow_tint(&p),
        light_tint: light_tint(&p),
        saturation: lerp(lerp(1.05, 1.12, p.gold), 1.05, p.night) - w.over * 0.04,
        contrast: 0.15 + 0.10 * p.gold,
        bias: exposure(&p, w),
        bloom: lerp(0.045, 0.085, p.night.max(p.gold * 0.8).max(w.over * 0.5)),
    }
}

/// How bright the sun is outside the air.
const SUN: f64 = 20.;

/// Which part of the day it is. All of it follows from the height of the sun.
struct Phase {
    /// Of the sun over the horizon, in degrees.
    height: f64,
    night: f64,
    /// The golden hour, while the sun is low, and the blue one just before sunrise and after sunset.
    gold: f64,
    dusk: f64,
}

impl Phase {
    fn new(sun: Vec3) -> Self {
        let height = sun.y.asin().to_degrees();
        Self {
            height,
            night: 1. - smooth(-11., -3., height),
            gold: smooth(-5., 1., height) * (1. - smooth(9., 26., height)),
            dusk: smooth(-12., -4., height) * (1. - smooth(-1.5, 3., height)),
        }
    }

    /// The golden or the blue hour, whichever it is more of.
    fn colored(&self) -> f64 {
        self.gold.max(self.dusk)
    }
}

/// Where something stands that goes round with the sky, `declination` degrees north of the equator. The city lies at 40
/// degrees north, and the avenue runs west, so that the sun goes down in the road.
fn in_the_sky(hour: f64, declination: f64) -> Vec3 {
    let turn = ((hour - 12.2) * 15.).to_radians();
    let latitude = 40f64.to_radians();
    let d = declination.to_radians();
    let up = latitude.sin() * d.sin() + latitude.cos() * d.cos() * turn.cos();
    let south = latitude.sin() * d.cos() * turn.cos() - latitude.cos() * d.sin();
    let west = d.cos() * turn.sin();
    let avenue = 24f64.to_radians();
    v3(south * avenue.cos() + west * avenue.sin(), up, -south * avenue.sin() + west * avenue.cos())
}

/// What is left of white light after its way through the air. `up` is the sine of its height.
fn through_the_air(up: f64, mie: f64) -> Vec3 {
    const GROUND: f64 = 6360.; // kilometers from the middle of the earth
    const SPACE: f64 = 6460.;
    const STEPS: i32 = 40;
    let (eye, flat) = (GROUND + 0.15, (1. - up * up).sqrt());
    let b = eye * up;
    let length = -b + (b * b - (eye * eye - SPACE * SPACE)).sqrt();
    let (mut air, mut dust, mut ozone, mut from) = (0., 0., 0., 0.);
    for i in 0..STEPS {
        // short steps down here, where the air is dense
        let to = length * (f64::from(i + 1) / f64::from(STEPS)).powi(2);
        let (step, middle) = (to - from, (from + to) / 2.);
        from = to;
        let height = ((flat * middle).hypot(eye + up * middle) - GROUND).max(0.);
        air += (-height / 8.).exp() * step;
        dust += (-height / 1.2).exp() * mie * step;
        ozone += (1. - (height - 25.).abs() / 15.).max(0.) * step;
    }
    let left = |scattered: f64, absorbed: f64| (-(scattered * air + 4.44e-3 * dust + absorbed * ozone)).exp();
    v3(left(5.802e-3, 0.65e-3), left(13.558e-3, 1.881e-3), left(33.1e-3, 0.085e-3))
}

fn sun_color(sun: Vec3, p: &Phase, w: &Weather) -> Vec3 {
    let white = through_the_air(sun.y.max(0.012), w.mie.min(2.2)) * SUN * smooth(-1.2, 1.6, p.height);
    // the low sun is a little more orange than it should be
    white * v3(lerp(1., 1.35, p.gold), 1., lerp(1., 0.8, p.gold))
}

fn moon_color(moon: Vec3, p: &Phase, w: &Weather) -> Vec3 {
    v3(0.055, 0.075, 0.115) * p.night * smooth(0., 0.15, moon.y) * (1. - w.over * 0.7)
}

/// The sun up at the clouds, which have it longer than the street.
fn high_sun(sun: Vec3, p: &Phase) -> Vec3 {
    through_the_air((sun.y + 0.05).max(0.03), 0.4) * SUN * smooth(-5., 2., p.height)
}

/// Shadows would get endlessly long.
fn not_too_low(light: Vec3) -> Vec3 {
    v3(light.x, light.y.max(0.045), light.z).normalize()
}

/// The clear sky overhead.
fn zenith(p: &Phase) -> Vec3 {
    v3(0.0035, 0.0045, 0.009)
        .lerp(v3(0.13, 0.185, 0.33), smooth(-10., -1., p.height))
        .lerp(v3(0.62, 0.98, 1.62), smooth(0., 24., p.height))
}

/// What the lamps of the town send up at night.
fn town(p: &Phase) -> Vec3 {
    v3(0.05, 0.032, 0.02) * p.night
}

fn gray(c: Vec3) -> f64 {
    (c.x + c.y + c.z) / 3.
}

/// The side of the clouds that the sun reaches.
fn lit_clouds(high_sun: Vec3, cool: f64, w: &Weather) -> Vec3 {
    lean(high_sun, v3(1.16, 0.99, 0.66), cool * 0.8) * v3(1., 0.97, 0.95) * lerp(1., 0.35, w.over)
}

/// The side of the clouds that the sun does not reach.
fn shade(zenith: Vec3, town: Vec3, w: &Weather) -> Vec3 {
    let even = v3(0.97, 1., 1.05) * gray(zenith);
    (zenith * 0.95).lerp(even, 0.35 + 0.5 * w.over) + town * (0.4 + w.cover)
}

fn closed_clouds(zenith: Vec3, town: Vec3, w: &Weather) -> Vec3 {
    v3(0.95, 1., 1.045) * gray(zenith) * lerp(1.5, 0.85, w.dark) + town * 0.8
}

/// How milky the blue of the sky is: more so in haze, less while the sun is low.
fn wash(p: &Phase, w: &Weather) -> f64 {
    let high = 0.36 + 0.34 * smooth(2.4, 4., w.mie) * (1. - w.over);
    lerp(high, 0.12, p.gold) * (1. - p.night) * (1. - p.dusk * 0.6)
}

fn night_color(town: Vec3, p: &Phase) -> Vec3 {
    let dark = v3(0.0075, 0.0105, 0.021) + town * v3(0.16, 0.14, 0.1);
    dark * lerp(0.15, 1., p.night) * smooth(2., -8., p.height)
}

/// What the ground throws back up.
fn ground(light: Vec3, light_color: Vec3, sky: Vec3) -> Vec3 {
    (light_color * light.y.max(0.) * 0.4 / PI + sky * 0.55) * 0.16
}

/// Leans towards another hue without getting brighter.
fn lean(c: Vec3, hue: Vec3, part: f64) -> Vec3 {
    let brightness = c.dot(v3(0.2126, 0.7152, 0.0722));
    c.lerp(hue * brightness, part)
}

fn ambient(p: &Phase, cool: f64) -> Vec3 {
    let hue = Vec3::ONE.lerp(v3(0.92, 1.01, 1.08), p.colored() * (1. - p.night * 0.6));
    hue * 1.52 * lerp(1., 0.70, p.colored()) * lerp(1., 0.8, p.night) * lerp(1., 0.56, cool)
}

fn fog_tint(p: &Phase, w: &Weather) -> Vec3 {
    let day = 1. - p.night;
    let hue = Vec3::ONE.lerp(v3(1.05, 0.97, 0.95), p.gold);
    hue * (1. + 0.7 * smooth(0.005, 0.012, w.fog) * day + 0.3 * w.snow * day)
}

/// They are on at night, and by day when dark clouds or fog make them necessary.
fn street_lamps(p: &Phase, w: &Weather) -> f64 {
    let fog = if w.fog > 0.01 { 0.6 } else { 0. };
    (1. - smooth(-2.5, 5., p.height) + w.dark * 0.5 * w.over + fog).min(1.)
}

/// The share of windows with somebody at home: most in the evening, few at three in the morning.
fn windows_lit(hour: f64, w: &Weather) -> f64 {
    let by_hour = if hour < 12. {
        let awake = (1. - smooth(0.5, 2., hour)) + smooth(5., 6.5, hour) + smooth(5., 6., hour);
        (1. - smooth(6., 8., hour)) * lerp(0.06, 0.30, awake.min(1.))
    } else {
        // by midnight as many are up as just after it
        smooth(16., 18.6, hour) * lerp(0.48, 0.30, smooth(23., 24., hour))
    };
    (0.13 + 0.12 * w.over + by_hour).min(0.8)
}

/// Light in the shops, which are open all day. Something is left on at night.
fn shops(hour: f64) -> f64 {
    (smooth(6.4, 7.6, hour) * (1. - smooth(21.6, 23., hour)) * 0.94).max(0.22)
}

/// A window with a lamp behind it has to stand out against the day, and must not dazzle at night.
fn window_glow(p: &Phase, w: &Weather) -> f64 {
    let day = lerp(2., 0.72, p.gold * smooth(8., 0., p.height));
    lerp(lerp(day, 0.40, p.dusk), 0.17, p.night) * lerp(1., 0.6, w.over * (1. - p.night))
}

/// The dark parts of the picture get bluer towards the night.
fn shadow_tint(p: &Phase) -> Vec3 {
    v3(0.97, 1., 1.02)
        .lerp(v3(0.92, 0.99, 1.07), p.gold)
        .lerp(v3(0.86, 0.99, 1.11), p.dusk)
        .lerp(v3(0.9, 0.97, 1.1), p.night)
}

/// The bright parts stay warm.
fn light_tint(p: &Phase) -> Vec3 {
    v3(1.03, 1., 0.965).lerp(v3(1.06, 1., 0.92), p.gold).lerp(v3(1.03, 1., 0.95), p.night.max(p.dusk))
}

fn exposure(p: &Phase, w: &Weather) -> f64 {
    let day = lerp(1.06 + 0.2 * w.over, 1.08, p.gold);
    w.bias * lerp(day, 1.02 + 0.3 * w.over, p.night) * lerp(1., 0.95 + 0.2 * w.over, p.dusk)
}

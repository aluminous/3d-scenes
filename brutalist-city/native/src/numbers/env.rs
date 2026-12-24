//! Light and grading for every kind of weather, all day long, and while one kind changes into another. Everything is a
//! thousand times as large, so that small differences in small numbers count as well.

use super::Out;
use brutalist_city::env::{Env, Weather, environment};

fn weather(w: &Weather) -> [f64; 16] {
    bytemuck::cast(*w)
}

fn light(e: &Env) -> Vec<f64> {
    let mut all = Vec::new();
    all.push(e.night);
    for c in [e.sun, e.moon, e.light, e.light_color, e.sun_color] {
        all.extend(c.to_array());
    }
    all.extend([e.disc, e.sun_power]);
    all.extend(e.sun_tint.to_array());
    all.push(e.cover);
    for c in [e.cloud_sun, e.cloud_shade, e.over] {
        all.extend(c.to_array());
    }
    all.extend([e.wash, e.pale, e.cool]);
    all.extend(e.night_color.to_array());
    all.push(e.stars);
    for c in [e.ground, e.ambient, e.fog_tint] {
        all.extend(c.to_array());
    }
    all.extend([e.scatter, e.lamp, e.lit, e.window_glow, e.shop, e.glow]);
    for c in [e.lamp_indoors, e.shadow_tint, e.light_tint] {
        all.extend(c.to_array());
    }
    all.extend([e.saturation, e.contrast, e.bias, e.bloom]);
    all
}

pub fn numbers(out: &mut Out) {
    for (name, w) in &Weather::ALL {
        let mut all = weather(w).to_vec();
        for i in 0..480 {
            all.extend(light(&environment(f64::from(i) / 20., w)));
        }
        out.floats(name, all.iter().map(|v| v * 1000.));
    }
    let (mut w, mut all) = (Weather::CLEAR, Vec::new());
    for i in 0..600 {
        w.approach(&Weather::ALL[i / 10 % 7].1, 1. - f64::exp(-0.7 / 5.));
        all.extend(weather(&w));
        all.extend(light(&environment(i as f64 * 0.37 % 24., &w)));
    }
    out.floats("changing", all.iter().map(|v| v * 1000.));
}

// Cumulus clouds, traced once for each light: x goes round the horizon, y from the horizon up.

struct Weather {
    sun: vec3f,
    cover: f32,
    offset: vec2f,
}
@group(0) @binding(0) var<uniform> weather: Weather;
@group(0) @binding(1) var noise: texture_3d<f32>;
@group(0) @binding(2) var noise_sampler: sampler;

// Heights between which the clouds float.
const BASE = 950.;
const TOP = 3000.;

fn rise(a: f32, b: f32, x: f32) -> f32 {
    let t = saturate((x - a) / (b - a));
    return t * t * (3. - 2. * t);
}
fn billow(p: vec3f) -> vec4f {
    return textureSampleLevel(noise, noise_sampler, p, 0.);
}
// How much of the sky is clouded over this spot, r metres away.
fn cover(q: vec2f, r: f32) -> f32 {
    let c = billow(vec3f(q / 14000., .37)).r * .55 + billow(vec3f(q / 5200. + .4, .71)).r * .45;
    let far = rise(8000., 24000., r);
    let near = 1. - rise(3500., 8000., r);
    return rise(weather.cover + .035 * far + .10 * near, weather.cover + .22 + .035 * far + .06 * near, c);
}
// A dome for each cloud, then three sizes of billow on top. Below 0 where there is no cloud far and wide.
fn density(p: vec3f, fine: bool) -> f32 {
    let h = (p.y - BASE) / (TOP - BASE);
    if h < 0. || h > 1. {
        return 0.;
    }
    let q = p.xz + weather.offset;
    let s = cover(q, length(p.xz));
    if s < .01 {
        return -1.;
    }
    let o = vec3f(q.x, p.y, q.y);
    var d = s * 1.02 - h * .92 - .20 + (billow(o / 4300.).g - .42) * .95 + (billow(o / 1500.).g - .42) * .42;
    if fine {
        d += (billow(o / 520.).g - .42) * .20 + (billow(o / 210.).b - .4) * .08;
    }
    d -= (1. - rise(.0, .22, s)) * .8;
    return saturate(d * 4.2) * rise(0., .05, h);
}
fn scatter(c: f32, g: f32) -> f32 {
    return (1. - g * g) / pow(1. + g * g - 2. * g * c, 1.5) * .0796;
}

struct Flat {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
}
@vertex
fn vs(@builtin(vertex_index) i: u32) -> Flat {
    let uv = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.;
    return Flat(vec4f(uv * 2. - 1., 0., 1.) * vec4f(1., -1., 1., 1.), uv);
}
@fragment
fn fs(at: Flat) -> @location(0) vec4f {
    let turn = at.uv.x * 6.2831853;
    let up = at.uv.y * at.uv.y * 1.5708;
    let d = vec3f(sin(turn) * cos(up), sin(up), -cos(turn) * cos(up));
    let slope = max(d.y, .012);
    let start = BASE / slope;
    let end = min(TOP / slope, start + 17000.);
    if start > 60000. {
        return vec4f(0., 0., 1., 0.);
    }
    let jitter = fract(sin(dot(floor(at.clip.xy), vec2f(12.9898, 78.233))) * 43758.5453);
    let cs = dot(d, weather.sun);
    let phase = mix(scatter(cs, .55), scatter(cs, -.18), .5) * 3.2 + .28;
    var through = 1.;
    var sun = 0.;
    var above = 0.;
    var dist = 0.;
    var weight = 0.;
    var t = start + jitter * max(34., start * .0082);
    for (var i = 0; i < 230; i++) {
        if t > end || through < .015 {
            break;
        }
        let dt = max(34., t * .0082);
        let p = d * t;
        let here = density(p, true);
        if here < .002 {
            t += dt * select(1., 2.2, here < 0.);
            continue;
        }
        // what lies between here and the sun
        var thick = 0.;
        var st = 38.;
        var q = p;
        for (var k = 0; k < 6; k++) {
            q += weather.sun * st;
            thick += max(density(q, k < 3), 0.) * st;
            st *= 1.6;
        }
        let sc = .021;
        let light = max(exp(-thick * sc), .42 * exp(-thick * sc * .20)) * (1. - .45 * exp(-here * 6.));
        let h = (p.y - BASE) / (TOP - BASE);
        let a = 1. - exp(-here * sc * dt);
        sun += through * a * light * phase * 1.75;
        above += through * a * mix(.50, 1.05, rise(0., .42, h));
        dist += through * a * t;
        weight += through * a;
        through *= 1. - a;
        t += dt;
    }
    dist = select(60000., dist / weight, weight > 0.);
    let fade = 1. - rise(34000., 60000., dist);
    return vec4f(sun, above, exp(-dist / 30000.), (1. - through) * mix(.55, 1., fade) * rise(0., .014, d.y));
}

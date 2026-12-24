// The sky: a gradient with a glow round the sun, and the baked clouds.

@group(1) @binding(0) var sky_sampler: sampler;
@group(1) @binding(1) var clouds_old: texture_2d<f32>;
@group(1) @binding(2) var clouds_new: texture_2d<f32>;

fn sky_uv(d: vec3f, drift: f32) -> vec2f {
    let up = asin(saturate(d.y)) / 1.5708;
    return vec2f(fract(atan2(d.x, -d.z) / 6.2831853 + drift), sqrt(saturate(up)));
}
fn sky_gradient(d: vec3f, look: f32) -> vec3f {
    let h = max(d.y, 0.);
    let horizon = mix(frame.horizon[0].rgb, frame.horizon[1].rgb, look);
    let middle = mix(frame.middle[0].rgb, frame.middle[1].rgb, look);
    let zenith = mix(frame.zenith[0].rgb, frame.zenith[1].rgb, look);
    let c = mix(mix(horizon, middle, 1. - exp(-h * 9.)), zenith, rise(.04, .62, h));
    let s = max(dot(d, frame.sun), 0.);
    let sun = mix(frame.sun_light[0].rgb, frame.sun_light[1].rgb, look);
    return c + sun * frame.glow * (pow(s, 7.) * .13 + pow(s, 60.) * .25) * (1. - frame.night * .8);
}
fn cloud(uv: vec2f) -> vec4f {
    let c = textureSampleLevel(clouds_new, sky_sampler, uv, 0.);
    if frame.cloud_mix >= 1. {
        return c;
    }
    return mix(textureSampleLevel(clouds_old, sky_sampler, uv, 0.), c, frame.cloud_mix);
}
// Sunlight, skylight, how clear the air in between is, and how dense the cloud is in this direction.
fn clouds_at(d: vec3f, drift: f32) -> vec4f {
    let uv = sky_uv(d, drift);
    let e = .8 / vec2f(textureDimensions(clouds_new));
    let sum = cloud(uv) + cloud(uv + e * vec2f(1., .4)) + cloud(uv + e * vec2f(-1., -.4))
        + cloud(uv + e * vec2f(-.4, 1.)) + cloud(uv + e * vec2f(.4, -1.));
    return sum * .2;
}
fn sky(d: vec3f, look: f32, drift: f32) -> vec3f {
    let k = clouds_at(d, drift);
    let sun = mix(frame.cloud_sun[0].rgb, frame.cloud_sun[1].rgb, look);
    let above = mix(frame.cloud_sky[0].rgb, frame.cloud_sky[1].rgb, look);
    let horizon = mix(frame.horizon[0].rgb, frame.horizon[1].rgb, look);
    let lit = mix(horizon * k.a, sun * k.r + above * k.g, mix(.35, 1., k.b));
    return sky_gradient(d, look) * (1. - k.a) + lit;
}

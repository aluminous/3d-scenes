// After the scene: smaller copies of pictures, glow, tone curve, dither.

struct Finish {
    fade: f32,   // how much still shows of the cube that was there before
    number: u32, // of the picture, for the dither
}
@group(0) @binding(0) var clamped: sampler;
@group(0) @binding(1) var picture: texture_2d<f32>;
@group(1) @binding(0) var glow: texture_2d<f32>;
@group(1) @binding(1) var old: texture_2d<f32>;
@group(1) @binding(2) var<uniform> how: Finish;
@group(1) @binding(1) var second: texture_2d<f32>;

fn look(uv: vec2f) -> vec3f {
    return textureSampleLevel(picture, clamped, uv, 0.0).rgb;
}

/// The next smaller copy.
@fragment
fn halve(in: Screen) -> @location(0) vec4f {
    return textureSampleLevel(picture, clamped, in.uv, 0.0);
}

struct Two {
    @location(0) first: vec4f,
    @location(1) second: vec4f,
}
@fragment
fn halve_two(in: Screen) -> Two {
    return Two(textureSampleLevel(picture, clamped, in.uv, 0.0), textureSampleLevel(second, clamped, in.uv, 0.0));
}

/// A softer copy of half the size.
fn soften(uv: vec2f) -> vec3f {
    let e = 1.0 / vec2f(textureDimensions(picture));
    return 0.25 * (look(uv - e) + look(uv + e * vec2f(1.0, -1.0)) + look(uv + e * vec2f(-1.0, 1.0)) + look(uv + e));
}
@fragment
fn glow_first(in: Screen) -> @location(0) vec4f { // only what is brighter than white glows
    let c = soften(in.uv);
    return vec4f(c * smoothstep(1.1, 2.3, max(c.r, max(c.g, c.b))), 1.0);
}
@fragment
fn glow_down(in: Screen) -> @location(0) vec4f {
    return vec4f(soften(in.uv), 1.0);
}
@fragment
fn glow_up(in: Screen) -> @location(0) vec4f {
    let e = 1.0 / vec2f(textureDimensions(picture));
    var c = vec3f(0.0);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            c += look(in.uv + e * vec2f(f32(x), f32(y))) * f32((2 - abs(x)) * (2 - abs(y)));
        }
    }
    return vec4f(c / 16.0, 1.0);
}

/// Keeps colours as they are and only rolls off the highlights (Khronos PBR Neutral).
fn curve(colour: vec3f) -> vec3f {
    let x = min(colour.r, min(colour.g, colour.b));
    let c = colour - select(0.04, x - 6.25 * x * x, x < 0.08);
    let peak = max(c.r, max(c.g, c.b));
    let start = 0.76;
    if peak < start {
        return c;
    }
    let d = 1.0 - start;
    let top = 1.0 - d * d / (peak + d - start);
    return mix(c * top / peak, vec3f(top), 1.0 - 1.0 / (0.15 * (peak - top) + 1.0));
}
@fragment
fn finish(in: Screen) -> @location(0) vec4f {
    let light = max(look(in.uv) + textureSampleLevel(glow, clamped, in.uv, 0.0).rgb * 0.10, vec3f(0.0));
    let by = above(light);
    var c = curve(light / by);
    c = select(c * 12.92, 1.055 * pow(max(c, vec3f(1e-5)), vec3f(1.0 / 2.4)) - 0.055, c >= vec3f(0.0031308));
    c = brighter(c, by);
    if how.fade > 0.0 {
        c = mix(c, textureSampleLevel(old, clamped, in.uv, 0.0).rgb, how.fade);
    }
    let u = vec3u(vec2u(in.at.xy), how.number) * vec3u(1597334677u, 3812015801u, 2798796415u);
    var h = (u.x ^ u.y ^ u.z) * 1597334677u;
    h ^= h >> 16u;
    let n = f32(h & 0xffffu) / 65535.0 + f32((h * 2246822519u) >> 16u) / 65535.0;
    return vec4f(c + (n - 1.0) / 255.0, 1.0);
}

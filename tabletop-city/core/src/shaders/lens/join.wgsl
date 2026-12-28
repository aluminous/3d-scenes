// After MetalFX, where that takes the place of GSR 2: it gives back the colours of all pixels that are shown, but not alpha, how
// blurred each will be. That goes on from picture to picture here.
@group(0) @binding(2) var whole: texture_2d<f32>;
@group(0) @binding(3) var colour: texture_2d<f32>;
@group(0) @binding(4) var ways: texture_2d<f32>;
@group(0) @binding(5) var history: texture_2d<f32>;

@fragment
fn fs(p: Flat) -> @location(0) vec4f {
    let c = max(textureLoad(whole, vec2i(p.at.xy), 0).rgb, vec3f(0.));
    let at = saturate(p.uv - lens.shift * .5);
    let now = read(colour, at).a;
    let found = read(ways, at);
    let before = p.uv - found.xy;
    if lens.fresh > 0u || found.w > .5 || any(before < vec2f(0.)) || any(before > vec2f(1.)) {
        return vec4f(c, now);
    }
    // what is remembered stays among what is around here now
    let e = pixel(colour);
    let a = vec4f(read(colour, at + vec2f(e.x, 0.)).a, read(colour, at - vec2f(e.x, 0.)).a, read(colour, at + vec2f(0., e.y)).a, read(colour, at - vec2f(0., e.y)).a);
    let low = min(now, min(min(a.x, a.y), min(a.z, a.w)));
    let high = max(now, max(max(a.x, a.y), max(a.z, a.w)));
    return vec4f(c, mix(clamp(read(history, before).a, low, high), now, .15));
}

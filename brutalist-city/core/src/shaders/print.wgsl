// The finished picture as the screen wants it: sharpened a little, exposed, colored and pressed into 0 to 1,
// or beyond that on a screen that can be brighter than white.

/// Fits any brightness into 0 to 1 the way film does.
fn film(c: vec3f) -> vec3f {
    let a = mat3x3f(0.59719, 0.07600, 0.02840, 0.35458, 0.90834, 0.13383, 0.04823, 0.01566, 0.83777) * c;
    let b = (a * (a + 0.0245786) - 0.000090537) / (a * (0.983729 * a + 0.4329510) + 0.238081);
    return mat3x3f(1.60475, -0.10208, -0.00327, -0.53108, 1.10813, -0.07276, -0.07367, -0.00605, 1.07602) * b;
}

/// What the picture shows `x` and `y` pixels away from there.
fn look(at: vec2f, x: i32, y: i32) -> vec3f {
    let size = textureDimensions(picture);
    // mostly it has as many pixels as the screen, and there is nothing between them to work out
    if all(abs(fract(at) - 0.5) < vec2f(0.01)) {
        return textureLoad(picture, clamp(vec2i(at) + vec2i(x, y), vec2i(0), vec2i(size) - 1), 0).rgb;
    }
    return textureSampleLevel(picture, clamped, (at + vec2f(vec2i(x, y))) / vec2f(size), 0.0).rgb;
}

fn sharp(uv: vec2f) -> vec3f {
    let at = uv * vec2f(textureDimensions(picture));
    let c = look(at, 0, 0);
    let n = look(at, 0, 1);
    let s = look(at, 0, -1);
    let w = look(at, -1, 0);
    let o = look(at, 1, 0);
    let least = min(c, min(min(n, s), min(w, o)));
    let most = max(c, max(max(n, s), max(w, o)));
    return clamp(c + (c * 4.0 - n - s - w - o) * 0.17, least * 0.9, most * 1.06);
}

/// The only pass that writes the top row first, as screens want it.
@fragment
fn print(in: Full) -> @location(0) vec4f {
    let uv = vec2f(in.uv.x, 1.0 - in.uv.y);
    let rain = textureSampleLevel(rain_layer, clamped, uv, 0.0);
    var c = sharp(uv) * (1.0 - rain.a) + rain.rgb;
    c = mix(c, textureSampleLevel(bloom, clamped, uv, 0.0).rgb, frame.bloom);
    c *= textureLoad(measured, vec2i(0), 0).g;
    let off = uv - 0.5;
    c *= 1.0 - 0.62 * dot(off, off) * 1.15;

    c = mix(c * frame.shadow_tint, c * frame.light_tint, ease(0.03, 0.75, luminance(c)));
    c = mix(vec3f(luminance(c)), c, frame.saturation);
    let by = above(c);
    c = pow(saturate(film(c * 1.28 / by)), vec3f(1.0 / 2.2));
    c = mix(c, c * c * (3.0 - 2.0 * c), frame.contrast);

    // a little grain hides the steps between shades
    let at = vec2f(in.pixel.x, uv.y / in.uv.y * in.pixel.y);
    let time = wrap(frame.time, 100.0);
    let grain = rand2(at + fract(time) * 771.0) + rand2(at * 1.3 + fract(time * 1.7) * 331.0) - 1.0;
    return vec4f(brighter(c + grain * 0.021 * (1.0 - 0.6 * luminance(c)), by), 1.0);
}

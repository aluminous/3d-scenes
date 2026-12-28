// The finished picture: sharp and blurred parts, bloom, darker corners, exposure and colour.
@group(0) @binding(2) var sharp: texture_2d<f32>;
@group(0) @binding(3) var blurred: texture_2d<f32>;
@group(0) @binding(4) var bloom: texture_2d<f32>;
@group(0) @binding(5) var wide_bloom: texture_2d<f32>;

// Brings bright colours into range and leaves the others as they are.
fn neutral(bright: vec3f) -> vec3f {
    let x = min(bright.r, min(bright.g, bright.b));
    let c = bright - select(.04, x - 6.25 * x * x, x < .08);
    let p = max(c.r, max(c.g, c.b));
    let s = .72;
    if p < s {
        return c;
    }
    let d = 1. - s;
    let n = 1. - d * d / (p + d - s);
    return mix(c * n / p, vec3f(n), 1. - 1. / (.15 * (p - n) + 1.));
}
@fragment
fn fs(p: Flat) -> @location(0) vec4f {
    let a = read(sharp, p.uv);
    if lens.map > 0u {
        return vec4f(a.rgb, 1.);
    }
    let b = read(blurred, p.uv);
    var c = mix(a.rgb, b.rgb, rise(.45, 1.5, max(b.a, abs(a.a) * .5)));
    c += (read(bloom, p.uv).rgb * .55 + read(wide_bloom, p.uv).rgb * .45) * lens.bloom;
    let q = p.uv - .5;
    c *= 1. - dot(q, q) * .42;
    c *= lens.exposure;
    let grey = dot(c, vec3f(.2126, .7152, .0722));
    c = max(mix(vec3f(grey), c, lens.saturation), vec3f(0.));
    let by = above(c * 2.); // little here is brighter than white, so it begins right there
    c = pow(max(neutral(c / by), vec3f(0.)), vec3f(1. / 2.2));
    c = brighter(mix(c, c * c * (3. - 2. * c), .16), by);
    // count rows from the bottom, as in the other pictures
    let pixel = vec2f(p.at.x, f32(textureDimensions(sharp).y) - p.at.y);
    return vec4f(c + (dither(pixel) - .5) / 255. * 1.5, 1.);
}

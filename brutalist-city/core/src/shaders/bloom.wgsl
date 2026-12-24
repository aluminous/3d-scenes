// The glow around bright things: the picture made smaller six times, and added up again. Then how bright it is on the whole.

@fragment
fn shrink_first(in: Full) -> @location(0) vec4f {
    return vec4f(shrink(in.uv, 0.5), 1.0);
}

@fragment
fn shrink_more(in: Full) -> @location(0) vec4f {
    return vec4f(shrink(in.uv, 0.0), 1.0);
}

/// `calm`: how much less very bright pixels count, so that single ones don't flicker.
fn shrink(uv: vec2f, calm: f32) -> vec3f {
    let texel = 1.0 / vec2f(textureDimensions(picture));
    var sum = vec3f(0.0);
    var weight = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let at = uv + vec2f(f32(x), f32(y)) * texel * 1.5;
            let c = min(textureSampleLevel(picture, clamped, at, 0.0).rgb, vec3f(120.0));
            let k = f32((2 - abs(x)) * (2 - abs(y))) / (1.0 + luminance(c) * calm);
            sum += c * k;
            weight += k;
        }
    }
    return sum / weight;
}

@fragment
fn grow(in: Full) -> @location(0) vec4f {
    let texel = 1.0 / vec2f(textureDimensions(picture));
    var sum = vec3f(0.0);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let c = textureSampleLevel(picture, clamped, in.uv + vec2f(f32(x), f32(y)) * texel, 0.0).rgb;
            sum += c * f32((2 - abs(x)) * (2 - abs(y)));
        }
    }
    return vec4f(sum / 16.0 * 0.9, 1.0);
}

/// How bright the picture is, the middle counting most. It follows what one sees slowly, as eyes do. Then how much light to let
/// in.
@fragment
fn measure(in: Full) -> @location(0) vec4f {
    var sum = 0.0;
    var weight = 0.0;
    for (var y = 0; y < 8; y++) {
        for (var x = 0; x < 12; x++) {
            let uv = (vec2f(f32(x), f32(y)) + 0.5) / vec2f(12.0, 8.0);
            let k = 1.0 - 0.55 * length(uv - 0.5);
            sum += log(max(1e-4, luminance(textureSampleLevel(picture, clamped, uv, 0.0).rgb))) * k;
            weight += k;
        }
    }
    let now = exp(sum / weight);
    var before = textureLoad(exposure, vec2i(0), 0).r;
    if !(before > 0.0) || before > 1e4 {
        before = now;
    }
    let bright = mix(before, now, frame.adapt);
    return vec4f(bright, 0.19 / pow(max(bright, 0.0012), 0.80) * frame.bias, 0.0, 1.0);
}

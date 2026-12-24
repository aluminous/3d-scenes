// Blends each frame with those before it, so that edges get smooth and noise goes away.

/// Colors are compared with bright ones pressed together, as one brightness and two hues.
fn press(color: vec3f) -> vec3f {
    let c = color / (1.0 + luminance(color));
    return vec3f(dot(c, vec3f(0.25, 0.5, 0.25)), dot(c, vec3f(0.5, 0.0, -0.5)), dot(c, vec3f(-0.25, 0.5, -0.25)));
}

fn unpress(y: vec3f) -> vec3f {
    let c = vec3f(y.x + y.y - y.z, y.x + y.z, y.x - y.y - y.z);
    return c / max(1e-4, 1.0 - luminance(c));
}

fn past(x: f32, y: f32) -> vec4f {
    return vec4f(textureSampleLevel(history, clamped, vec2f(x, y), 0.0).rgb, 1.0);
}

/// The picture of the frame before between its pixels: a cubic curve out of five looks, which keeps it sharp.
fn past_color(uv: vec2f) -> vec3f {
    let s = uv * frame.size;
    let c = floor(s - 0.5) + 0.5;
    let f = s - c;
    let w0 = f * (-0.5 + f * (1.0 - 0.5 * f));
    let w1 = 1.0 + f * f * (-2.5 + 1.5 * f);
    let w2 = f * (0.5 + f * (2.0 - 1.5 * f));
    let w3 = f * f * (-0.5 + 0.5 * f);
    let w = w1 + w2;
    let a = (c - 1.0) / frame.size;
    let b = (c + w2 / w) / frame.size;
    let d = (c + 2.0) / frame.size;
    let sum = past(b.x, a.y) * w.x * w0.y + past(a.x, b.y) * w0.x * w.y + past(b.x, b.y) * w.x * w.y
        + past(d.x, b.y) * w3.x * w.y + past(b.x, d.y) * w.x * w3.y;
    return max(sum.rgb / sum.a, vec3f(0.0));
}

@fragment
fn paint_steady(in: Full) -> @location(0) vec4f {
    let here = vec2i(in.pixel.xy);
    let last = vec2i(frame.size) - 1;
    var mean = vec3f(0.0);
    var squares = vec3f(0.0);
    var now = vec3f(0.0);
    var weight = 0.0;
    var nearest_depth = 1.0;
    var toward = vec2i(0);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let q = clamp(here + vec2i(x, y), vec2i(0), last);
            let c = press(min(textureLoad(picture, q, 0).rgb, vec3f(400.0)));
            mean += c;
            squares += c * c;
            let e = vec2f(f32(x), f32(y)) - frame.jitter;
            let w = exp(-dot(e, e) * 2.2);
            now += c * w;
            weight += w;
            let depth = textureLoad(depth_map, q, 0);
            if depth < nearest_depth {
                nearest_depth = depth;
                toward = vec2i(x, y);
            }
        }
    }
    now /= weight;
    mean /= 9.0;
    let deviation = sqrt(max(squares / 9.0 - mean * mean, vec3f(0.0)));

    // where the nearest thing among the neighbors was a frame ago
    let uv = (vec2f(here + toward) + 0.5) / frame.size;
    var p: vec3f;
    if nearest_depth >= 1.0 {
        p = normalize(position_at(uv, 1.0)) * 1e5;
    } else {
        p = position_at(uv, nearest_depth) + frame.camera_step;
    }
    let c = frame.last_view * vec4f(p, 1.0);
    var before = c.xy / c.w * 0.5 + 0.5 - vec2f(toward) / frame.size;
    var seen = c.w >= 0.0;
    let motion = textureLoad(paint_motion, clamp(here + toward, vec2i(0), last), 0).rg;
    if dot(motion, motion) > 0.0 {
        before = in.uv - motion;
        seen = true;
    }
    if frame.restart > 0.5 || !seen || any(before < vec2f(0.0)) || any(before > vec2f(1.0)) {
        return vec4f(unpress(now), 1.0);
    }

    // a color that is far from all neighbors belongs to something that is not there any more: pull it back to them
    let half_size = deviation * 1.35 + 1e-4;
    let off = press(past_color(before)) - mean;
    let over = abs(off / half_size);
    let past_now = mean + off / max(1.0, max(over.x, max(over.y, over.z)));
    let speed = length((before - in.uv) * frame.size);
    return vec4f(unpress(mix(past_now, now, mix(0.065, 0.13, saturate(speed / 30.0)))), 1.0);
}

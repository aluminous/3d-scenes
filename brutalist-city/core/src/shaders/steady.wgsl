// Blends each frame with those before it, so that edges get smooth and noise goes away. The finished picture may have more
// pixels than are drawn: these lie a little elsewhere in every frame, and fill it up over time. How much is known of each pixel
// is kept along with its color: below zero where something moves by itself, and with SKY added where there is only sky.

/// How much is remembered at most, counted in pixels that were drawn right there.
const MEMORY = 21.0;
const SKY = 32.0;

/// Colors are compared with bright ones pressed together, as one brightness and two hues.
fn press(color: vec3f) -> vec3f {
    let c = color / (1.0 + luminance(color));
    return vec3f(dot(c, vec3f(0.25, 0.5, 0.25)), dot(c, vec3f(0.5, 0.0, -0.5)), dot(c, vec3f(-0.25, 0.5, -0.25)));
}

fn unpress(y: vec3f) -> vec3f {
    let c = vec3f(y.x + y.y - y.z, y.x + y.z, y.x - y.y - y.z);
    return c / max(1e-4, 1.0 - luminance(c));
}

/// The nine pixels around one.
fn neighbor(i: i32) -> vec2i {
    return vec2i(i % 3, i / 3) - 1;
}

/// How much three pixels in a row count, the middle one of which is `d` away.
fn three(d: f32, narrow: f32) -> vec3f {
    let e = d + vec3f(-1.0, 0.0, 1.0);
    return exp(-e * e * narrow);
}

@fragment
fn paint_steady(in: Full) -> @location(0) vec4f {
    let at = in.uv * frame.size;
    let here = vec2i(at);
    let inside = at - vec2f(here) - 0.5;
    let last = vec2i(frame.size) - 1;

    // whatever is in front takes its edges along
    var depth = 1.0;
    var toward = vec2i(0);
    for (var i = 0; i < 9; i++) {
        let there = textureLoad(depth_map, clamp(here + neighbor(i), vec2i(0), last), 0);
        if there < depth {
            depth = there;
            toward = neighbor(i);
        }
    }

    // where that was a frame ago
    let uv = (vec2f(here + toward) + 0.5) / frame.size;
    var p: vec3f;
    if depth >= 1.0 {
        p = normalize(position_at(uv, 1.0)) * 1e5;
    } else {
        p = position_at(uv, depth) + frame.camera_step;
    }
    let c = frame.last_view * vec4f(p, 1.0);
    var before = c.xy / c.w * 0.5 + 0.5 - (uv + frame.jitter / frame.size) + in.uv;
    var seen = c.w >= 0.0;
    var mark = 1.0;
    let size = vec2f(textureDimensions(history));
    let motion = textureLoad(paint_motion, clamp(here + toward, vec2i(0), last), 0).rg;
    let moves = dot(motion, motion) > 0.0;
    if moves {
        mark = select(1.0, -1.0, length((in.uv - motion - before) * size) > 1.5);
        before = in.uv - motion;
        seen = true;
    }
    seen = seen && frame.restart < 0.5 && all(before >= vec2f(0.0)) && all(before < vec2f(1.0));
    var known = 0.0;
    var was_sky = false;
    if seen {
        known = textureLoad(history, vec2i(before * size), 0).a;
        was_sky = known >= SKY;
        // something stood here that has moved on, and what was behind it is not known
        seen = moves || known > 0.0;
        known = select(0.0, abs(known) - select(0.0, SKY, was_sky), seen);
    }
    let sky = select(0.0, SKY, depth >= 1.0);

    // each pixel drawn counts for what is close to it. As long as little is known, those farther away help out
    var mean = vec3f(0.0);
    var squares = vec3f(0.0);
    var near = vec4f(0.0);
    var around = vec4f(0.0);
    let d = frame.jitter - inside;
    let narrow = 2.2 / (frame.fine * frame.fine);
    let near_x = three(d.x, narrow);
    let near_y = three(d.y, narrow);
    let around_x = three(d.x, 2.2);
    let around_y = three(d.y, 2.2);
    for (var y = 0; y < 3; y++) {
        for (var x = 0; x < 3; x++) {
            let there = clamp(here + vec2i(x, y) - 1, vec2i(0), last);
            let color = press(min(textureLoad(picture, there, 0).rgb, vec3f(400.0)));
            mean += color;
            squares += color * color;
            near += vec4f(color, 1.0) * near_x[x] * near_y[y];
            around += vec4f(color, 1.0) * around_x[x] * around_y[y];
        }
    }
    let sum = near + around * 0.2 / (1.0 + known * 4.0);
    let now = sum.rgb / sum.a;
    if !seen {
        return vec4f(unpress(now), near.a * mark + sky);
    }

    // a color that is far from all neighbors belongs to something that is not there any more: pull it back to them. In the sky,
    // clouds are only grainy
    mean /= 9.0;
    let far = select(1.35, 2.7, was_sky && sky > 0.0);
    let half_size = sqrt(max(squares / 9.0 - mean * mean, vec3f(0.0))) * far + 1e-4;
    let off = press(past_color(before)) - mean;
    let over = abs(off / half_size);
    let past_now = mean + off / max(1.0, max(over.x, max(over.y, over.z)));
    let speed = length((before - in.uv) * size);
    known = min(known, MEMORY * mix(1.0, 0.5, saturate(speed / 30.0)));
    return vec4f(unpress(mix(past_now, now, near.a / (known + near.a))), (known + near.a) * mark + sky);
}

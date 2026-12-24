// Fog and shafts of light, at half size, and how they are laid over the picture.

const FOG_REACH = 820.0;    // beyond that it is worked out in one piece

@fragment
fn paint_fog(in: Full) -> @location(0) vec4f {
    let pixel = vec2i(in.pixel.xy) * 2;
    let depth = textureLoad(depth_map, pixel, 0);
    let p = position_at((vec2f(pixel) + 0.5) / frame.size, depth);
    let away = select(length(p), 6000.0, depth >= 1.0);
    let v = p / length(p);
    let reach = min(away, FOG_REACH);
    let start = spread(in.pixel.xy, 0.618034);
    let straight = dot(v, frame.light);
    let phase = forward_scatter(straight, 0.76) * 0.62 + forward_scatter(straight, 0.25) * 0.38;
    let haze = sky_color(normalize(vec3f(v.x, max(v.y, 0.0) * 0.6 + 0.035, v.z))) * frame.fog_tint;
    let gray = mix(frame.cloud_shade, vec3f(luminance(frame.cloud_shade)), 0.25) * 0.62 + haze * 0.1;
    let shafts = max(frame.light_color.r, frame.light_color.b) > 1e-4;

    var light = vec3f(0.0);
    var through = 1.0;
    var begin = 0.0;
    for (var i = 0; i < 14; i++) {
        let a = f32(i + 1) / 14.0;
        let end = reach * a * a;
        let stride = end - begin;
        let s = begin + stride * start;
        begin = end;
        let q = v * s;
        let y = q.y + frame.camera.y;
        let uneven = 0.55 + 0.9 * cloud_texture((q.xz + frame.camera.xz) / 256.0 + vec2f(frame.time * 0.004, y * 0.006)).r;
        var density = fog_density(y) * mix(uneven, 1.0, ease(300.0, 700.0, s));
        if s < 330.0 && city_height(q.xz) > y + 1.0 {
            density *= 0.22; // hardly any inside buildings
        }
        let taken = 1.0 - exp(-density * stride);
        var lit = 0.0;
        if shafts {
            lit = quick_light(q);
        }
        let open = mix(0.42, 1.0, saturate(y / 60.0 + s / 900.0));
        light += through * taken * (mix(gray, haze, ease(20.0, 620.0, s)) * open + frame.light_color * frame.fog.w * phase * lit
            + frame.flash * vec3f(0.6, 0.7, 1.0) * 0.5);
        through *= 1.0 - taken;
    }
    if away > reach {
        let taken = 1.0 - exp(-fog_depth(frame.camera.y + v.y * reach, v.y, away - reach));
        light += through * taken * (haze + frame.light_color * frame.fog.w * phase * 0.75);
        through *= 1.0 - taken;
    }
    return vec4f(light, through);
}

/// Lays the fog over the picture, and adds the lamps. Of the four nearest pixels of fog those count that are about as far away.
@fragment
fn lay_fog(in: Full) -> @location(0) vec4f {
    let here = vec2i(in.pixel.xy);
    let depth = textureLoad(depth_map, here, 0);
    let away = meters(depth);
    let q = in.pixel.xy * 0.5 - 0.5;
    let base = vec2i(floor(q));
    let f = fract(q);
    let last = vec2i(textureDimensions(fog_layer)) - 1;
    var sum = vec4f(0.0);
    var weight = 0.0;
    for (var i = 0; i < 4; i++) {
        let k = vec2i(i & 1, i >> 1u);
        let at = clamp(base + k, vec2i(0), last);
        let there = meters(textureLoad(depth_map, at * 2, 0));
        var share = select(1.0 - f.x, f.x, k.x == 1) * select(1.0 - f.y, f.y, k.y == 1) + 0.02;
        share *= 1.0 / (1e-3 + abs(there - away) / away);
        sum += textureLoad(fog_layer, at, 0) * share;
        weight += share;
    }
    let fog = sum / weight;
    var c = textureLoad(picture, here, 0).rgb * fog.a + fog.rgb;
    if frame.lamps > 0.0 {
        c += lamps_at(here, depth);
    }
    return vec4f(c, 1.0);
}

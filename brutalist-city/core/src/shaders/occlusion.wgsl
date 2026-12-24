// How dark the corners are: at half size, from the depth of the neighbors, then smoothed.

@fragment
fn paint_occlusion(in: Full) -> @location(0) vec4f {
    let pixel = vec2i(in.pixel.xy) * 2;
    let depth = textureLoad(depth_map, pixel, 0);
    if depth >= 1.0 {
        return vec4f(1.0);
    }
    let uv = (vec2f(pixel) + 0.5) / frame.size;
    let p = position_at(uv, depth);
    let n = unfold(textureLoad(paint_shape, pixel, 0).xy);
    let away = meters(depth);
    let turn = spread(in.pixel.xy, 0.618034);
    let reach = clamp(away * 0.09, 0.9, 5.0);
    let on_screen = min(reach / away * frame.zoom * 0.5, 0.16);
    let shape = vec2f(frame.size.y / frame.size.x, 1.0) * on_screen * 1.2;

    var hidden = 0.0;
    for (var i = 0; i < 10; i++) {
        let a = (f32(i) + turn) * 2.39996 + turn * 6.28;
        let r = (f32(i) + 0.3 + turn * 0.7) / 10.0;
        let there = uv + vec2f(cos(a), sin(a)) * r * r * shape;
        let v = position_at(there, textureSampleLevel(depth_map, nearest, there, 0)) - p;
        let square = dot(v, v);
        hidden += max(0.0, dot(v, n) - 0.012 * away * 0.12 - 0.015) / (square + 0.04)
            * ease(reach * reach * 2.0, reach * reach * 0.2, square) * min(1.0, sqrt(square) * 1.6 + 0.35);
    }
    return vec4f(pow(saturate(1.0 - hidden * 0.34), 1.25), away, 0.0, 1.0);
}

/// The average of 4 by 4 pixels, of those that are about as far away.
@fragment
fn smooth_occlusion(in: Full) -> @location(0) vec4f {
    let here = vec2i(in.pixel.xy);
    let last = vec2i(textureDimensions(picture)) - 1;
    let middle = textureLoad(picture, here, 0).rg;
    var sum = 0.0;
    var weight = 0.0;
    for (var y = -2; y < 2; y++) {
        for (var x = -2; x < 2; x++) {
            let q = textureLoad(picture, clamp(here + vec2i(x, y), vec2i(0), last), 0).rg;
            let k = exp(-abs(q.g - middle.g) / (0.02 * middle.g + 0.05));
            sum += q.r * k;
            weight += k;
        }
    }
    return vec4f(sum / max(weight, 1e-3), middle.g, 0.0, 1.0);
}

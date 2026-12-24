// The clouds that one sees, at half size. Nothing is worked out where a building hides them.

@fragment
fn paint_clouds(in: Full) -> @location(0) vec4f {
    let pixel = vec2i(in.pixel.xy) * 2;
    let last = vec2i(frame.size) - 1;
    var farthest = 0.0;
    for (var i = 0; i < 9; i++) {
        let q = clamp(pixel + vec2i(i % 3 - 1, i / 3 - 1) * 2, vec2i(0), last);
        farthest = max(farthest, textureLoad(depth_map, q, 0));
    }
    if farthest < 1.0 {
        return vec4f(0.0, 0.0, 0.0, 1.0);
    }
    return clouds(normalize(position_at(in.uv, 1.0)), i32(frame.cloud_steps), spread(in.pixel.xy, 0.618034));
}

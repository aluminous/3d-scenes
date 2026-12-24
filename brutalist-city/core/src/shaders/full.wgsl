// One triangle that covers the whole picture.

struct Full {
    @builtin(position) pixel: vec4f,
    @location(0) uv: vec2f,     // 0 to 1, from the left and from the first row, which is the bottom of the picture
}

@vertex
fn full(@builtin(vertex_index) i: u32) -> Full {
    let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return Full(vec4f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), uv);
}

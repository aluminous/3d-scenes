// For passes that cover a whole picture. Row 0 is the lowest.

struct Flat {
    @builtin(position) at: vec4f,
    @location(0) uv: vec2f,
}
@vertex
fn vs(@builtin(vertex_index) i: u32) -> Flat {
    let uv = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.;
    return Flat(vec4f(uv * 2. - 1., 0., 1.) * vec4f(1., -1., 1., 1.), uv);
}

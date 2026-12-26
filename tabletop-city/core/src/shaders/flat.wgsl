// For passes that cover a whole picture. Row 0 is the lowest.

struct Flat {
    @builtin(position) at: vec4f,
    @location(0) uv: vec2f,
}
// The corners of a triangle that covers all of it, `deep` into the picture.
fn flat_corner(i: u32, deep: f32) -> Flat {
    let uv = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.;
    return Flat(vec4f(uv * 2. - 1., deep, 1.) * vec4f(1., -1., 1., 1.), uv);
}
@vertex
fn vs(@builtin(vertex_index) i: u32) -> Flat {
    return flat_corner(i, 0.);
}

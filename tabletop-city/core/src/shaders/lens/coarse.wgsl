// A quarter-sized picture for large blurs. What is itself blurred counts most: sharp things do not spill over.
@group(0) @binding(2) var colour: texture_2d<f32>;

@fragment
fn fs(p: Flat) -> @location(0) vec4f {
    let e = pixel(colour);
    let a = read(colour, p.uv + e * vec2f(-.5, -.5));
    let b = read(colour, p.uv + e * vec2f(.5, -.5));
    let c = read(colour, p.uv + e * vec2f(-.5, .5));
    let d = read(colour, p.uv + e * vec2f(.5, .5));
    let w = abs(vec4f(a.a, b.a, c.a, d.a)) + .05;
    return (a * w.x + b * w.y + c * w.z + d * w.w) / dot(w, vec4f(1.));
}

// A smaller picture, without letting single bright pixels take over.
@group(0) @binding(2) var colour: texture_2d<f32>;

@fragment
fn fs(p: Flat) -> @location(0) vec4f {
    let e = pixel(colour);
    let a = read(colour, p.uv + e * vec2f(-.5, -.5));
    let b = read(colour, p.uv + e * vec2f(.5, -.5));
    let c = read(colour, p.uv + e * vec2f(-.5, .5));
    let d = read(colour, p.uv + e * vec2f(.5, .5));
    let grey = vec3f(.3);
    let w = 1. / (1. + vec4f(dot(a.rgb, grey), dot(b.rgb, grey), dot(c.rgb, grey), dot(d.rgb, grey)));
    let sum = a.rgb * w.x + b.rgb * w.y + c.rgb * w.z + d.rgb * w.w;
    return vec4f(sum / dot(w, vec4f(1.)), (a.a + b.a + c.a + d.a) * .25);
}

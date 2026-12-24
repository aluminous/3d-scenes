// Smooths the occlusion, but not across edges.
@group(0) @binding(2) var occlusion: texture_2d<f32>;

@fragment
fn fs(p: Flat) -> @location(0) vec4f {
    let e = pixel(occlusion);
    let c = read(occlusion, p.uv).rg;
    var sum = 0.;
    var weight = 0.;
    for (var y = -2; y <= 1; y++) {
        for (var x = -2; x <= 1; x++) {
            let q = read(occlusion, p.uv + (vec2f(f32(x), f32(y)) + .5) * e).rg;
            let k = 1. / (1e-3 + abs(q.g - c.g) / max(c.g, 1e-4) * 60. + .02);
            sum += q.r * k;
            weight += k;
        }
    }
    return vec4f(sum / weight, c.g, 0., 1.);
}

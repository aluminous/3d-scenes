// Hides the pattern of sampling inside large blurs.
@group(0) @binding(2) var colour: texture_2d<f32>;

@fragment
fn fs(p: Flat) -> @location(0) vec4f {
    let c = read(colour, p.uv);
    let e = pixel(colour) * clamp(c.a * .45, 0., 1.6);
    var sum = c.rgb * 4.;
    var weight = 4.;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            if x == 0 && y == 0 {
                continue;
            }
            let q = read(colour, p.uv + vec2f(f32(x), f32(y)) * e);
            let w = select(1., 2., x == 0 || y == 0) * step(c.a * .4, q.a);
            sum += q.rgb * w;
            weight += w;
        }
    }
    return vec4f(sum / weight, c.a);
}

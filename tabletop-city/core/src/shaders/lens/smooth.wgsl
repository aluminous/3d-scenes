// Hides the pattern of sampling inside large blurs: over nine places this far apart the noise that turned the samples
// cancels out.
@group(0) @binding(2) var colour: texture_2d<f32>;

@fragment
fn fs(p: Flat) -> @location(0) vec4f {
    let c = read(colour, p.uv);
    let e = pixel(colour) * min(c.a * .39, 1.33);
    var sum = c.rgb;
    var weight = 1.;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            if x == 0 && y == 0 {
                continue;
            }
            let q = read(colour, p.uv + vec2f(f32(x), f32(y)) * e);
            // what is sharp does not spill over
            let w = step(c.a * .4, q.a);
            sum += q.rgb * w;
            weight += w;
        }
    }
    return vec4f(sum / weight, c.a);
}

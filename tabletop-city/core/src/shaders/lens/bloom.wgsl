// Keeps only what is bright, then spreads it sideways and up.
@group(0) @binding(2) var colour: texture_2d<f32>;

@fragment
fn fs(p: Flat) -> @location(0) vec4f {
    let e = pixel(colour);
    var sum = vec3f(0.);
    for (var y = 0; y < 2; y++) {
        for (var x = 0; x < 2; x++) {
            let c = read(colour, p.uv + (vec2f(f32(x), f32(y)) * 2. - 1.) * e).rgb;
            let l = max(c.r, max(c.g, c.b));
            sum += c * rise(lens.threshold, lens.threshold * 2.2, l) / (1. + l * .12);
        }
    }
    return vec4f(sum * .25, 1.);
}

fn spread(uv: vec2f, way: vec2f) -> vec4f {
    let e = pixel(colour) * way;
    var sum = vec3f(0.);
    var weight = 0.;
    for (var i = -7; i <= 7; i++) {
        let k = exp(-f32(i * i) / 18.);
        sum += read(colour, uv + e * f32(i)).rgb * k;
        weight += k;
    }
    return vec4f(sum / weight, 1.);
}
@fragment
fn fs_sideways(p: Flat) -> @location(0) vec4f {
    return spread(p.uv, vec2f(1., 0.));
}
@fragment
fn fs_up(p: Flat) -> @location(0) vec4f {
    return spread(p.uv, vec2f(0., 1.));
}

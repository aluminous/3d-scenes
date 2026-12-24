// How much of the light from all around reaches each spot, from what stands next to it in the picture.
@group(0) @binding(2) var distances: texture_2d<f32>;

fn place(uv: vec2f) -> vec3f {
    return seen(uv, distance_in(distances, uv));
}
@fragment
fn fs(at: Flat) -> @location(0) vec4f {
    let e = pixel(distances);
    let uv = (floor(at.uv / e + .25) + .5) * e;
    let z = distance_in(distances, uv);
    if z >= lens.sky {
        return vec4f(1.);
    }
    let p = seen(uv, z);
    let left = place(uv - vec2f(e.x, 0.));
    let right = place(uv + vec2f(e.x, 0.));
    let below = place(uv - vec2f(0., e.y));
    let above = place(uv + vec2f(0., e.y));
    // the nearer neighbour lies on the same surface
    let dx = select(right - p, p - left, abs(left.z - p.z) < abs(right.z - p.z));
    let dy = select(above - p, p - below, abs(below.z - p.z) < abs(above.z - p.z));
    let n = normalize(cross(dx, dy));
    let r = lens.reach;
    let wide = min(r / z / lens.spread.y * .5, .12);
    let turn = dither(at.at.xy) * 6.283;
    var hidden = 0.;
    for (var i = 0; i < 14; i++) {
        let f = (f32(i) + .6) / 14.;
        let a = turn + f * 6.283 * 3.;
        let q = uv + vec2f(cos(a) * e.x / e.y, sin(a)) * wide * f;
        let s = place((floor(q / e) + .5) * e) - p;
        let d = dot(s, s);
        let over = max(dot(s, n) - .006 * r - z * .0006, 0.);
        let w = max(r * r - d, 0.) / (r * r);
        hidden += w * w * over / (sqrt(d) + .05 * r);
    }
    return vec4f(saturate(1. - hidden / 14. * 3.4), z / lens.far, 0., 1.);
}

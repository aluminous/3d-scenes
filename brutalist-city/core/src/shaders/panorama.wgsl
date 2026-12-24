// Everything around in one small picture, for reflections and for the light from the sky.

@fragment
fn paint_panorama(in: Full) -> @location(0) vec4f {
    let d = around_direction(in.uv);
    var c: vec3f;
    if d.y < 0.0 {
        c = mix(sky_color(vec3f(d.x, 0.02, d.z)) * 0.35, frame.ground, ease(0.0, -0.12, d.y));
    } else {
        let k = clouds(d, 7, 0.5);
        c = sky_color(d) * k.a + k.rgb;
    }
    return vec4f(min(c, vec3f(60.0)), 1.0);
}

/// For every direction, the light on a surface that faces it.
@fragment
fn paint_irradiance(in: Full) -> @location(0) vec4f {
    let n = around_direction(in.uv);
    let t = normalize(select(cross(n, vec3f(1.0, 0.0, 0.0)), cross(n, vec3f(0.0, 1.0, 0.0)), abs(n.y) < 0.9));
    let b = cross(n, t);
    var sum = vec3f(0.0);
    for (var i = 0; i < 96; i++) {
        let u = (f32(i) + 0.5) / 96.0;
        let a = f32(i) * 2.39996323;
        let r = sqrt(u);
        sum += panorama_color(t * cos(a) * r + b * sin(a) * r + n * sqrt(1.0 - u), 3.5);
    }
    return vec4f(sum / 96.0, 1.0);
}

// Follows a ray through the city itself.

/// Light that comes to p from this direction, relative to that of the sun.
fn light_along(p: vec3f, way: vec3f) -> f32 {
    let met = first_met(p, way, 200.0, STREETS);
    if met.away < 0.0 {
        return 0.0;
    }
    let q = p + way * met.away;
    var light = thrown_before(q, met.normal);
    let facing = dot(met.normal, frame.light);
    if facing > 0.0 {
        light += facing / PI * quick_light(q + met.normal * 0.15);
    }
    let color = unpack4x8unorm(sides[met.side].color).rgb;
    return light * luminance(color * color);
}

// Pictures of everything around: the panorama and the light it gives.

/// Where a direction lies in such a picture.
fn around_uv(d: vec3f) -> vec2f {
    return vec2f(atan2(d.x, d.z) / TAU + 0.5, asin(clamp(d.y, -1.0, 1.0)) / PI + 0.5);
}

/// The direction of a place in it.
fn around_direction(uv: vec2f) -> vec3f {
    let height = (uv.y - 0.5) * PI;
    let turn = (uv.x - 0.5) * TAU;
    return vec3f(sin(turn) * cos(height), sin(height), cos(turn) * cos(height));
}

/// What one sees that way. `blur`: which of the smaller versions to take.
fn panorama_color(d: vec3f, blur: f32) -> vec3f {
    return textureSampleLevel(panorama, around, around_uv(d), blur).rgb;
}

/// The light from all sides on a surface that faces this way.
fn sky_light(n: vec3f) -> vec3f {
    let c = textureSampleLevel(irradiance, around, around_uv(n), 0.0).rgb;
    return mix(c, luminance(c) * vec3f(0.92, 1.01, 1.15), frame.cool);
}

/// A guess at the facade that a reflected ray meets outside of the picture: concrete that faces it.
fn facade_color(r: vec3f) -> vec3f {
    let facing = normalize(vec3f(-r.x, 0.12, -r.z));
    return sky_light(facing) * 0.2 + frame.light_color * max(0.0, dot(facing, frame.light)) * 0.035;
}

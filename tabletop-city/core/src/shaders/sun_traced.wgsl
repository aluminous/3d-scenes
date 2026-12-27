// Shadows of the sun and the moon as rays have found them.

// 1 in the sun, 0 in the shadow of something.
fn sunlight(p: vec3f, n: vec3f, leafy: bool) -> f32 {
    if !leafy {
        let known = found_in(found_sun, vec4f(0., 1., 0., 0.), n);
        if fits {
            return known.r;
        }
    }
    // only the maps know how leaves shade each other, and what is very thin
    return shadow(p, n);
}

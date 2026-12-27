// Shadows of the sun and the moon out of the maps of shadows. See sun_traced.wgsl for graphics cards that can do better.

// 1 in the sun, 0 in the shadow of something.
fn sunlight(p: vec3f, n: vec3f, leafy: bool) -> f32 {
    return shadow(p, n);
}

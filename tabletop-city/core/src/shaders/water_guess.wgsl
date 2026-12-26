// Water mirrors the sky. What stands behind it is left to the lens, which looks for it in the finished picture. See
// water_traced.wgsl for graphics cards that can do better.

// `c`: what the water looks like by itself. `strength`: how strongly it mirrors, the alpha of the result.
fn water_mirrors(c: vec3f, look: f32, strength: f32) -> vec4f {
    return vec4f(c, strength);
}

// What glass mirrors, guessed from how high the buildings around are. See glass_traced.wgsl for graphics cards that can do
// better.

fn glass_mirrors(p: vec3f, r: vec3f) -> vec3f {
    return city_mirrored(p, r);
}

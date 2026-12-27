// What glass mirrors, as rays have found it.

fn glass_mirrors(p: vec3f, r: vec3f) -> vec3f {
    let known = found_in(found_mirrors, vec4f(0., 0., 0., 1.), flat_normal);
    if !fits {
        return city_mirrored(p, r);
    }
    if known.a < 0. {
        // glass that faces down sees the sky at the horizon
        return mirrored(normalize(vec3f(r.x, max(r.y, .02), r.z)), rough * .6) * 1.25;
    }
    // one ray says little about a whole city behind the mirror, but the neighbours have looked there, too
    var sum = known.rgb * 2.;
    var weight = 2.;
    for (var i = 0; i < 4; i++) {
        let k = vec2f(f32(i == 0) - f32(i == 1), f32(i == 2) - f32(i == 3));
        let there = textureLoad(found_mirrors, vec2i(pixel + k), 0);
        if abs(there.a - away - dot(slope, k)) < .06 + away * .004 {
            sum += there.rgb;
            weight += 1.;
        }
    }
    return sum / weight;
}

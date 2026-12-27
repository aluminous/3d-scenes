// The average of what neighbours on the same surface have found.

struct Smooth {
    // light from all sides, and how far away the place is
    @location(0) light: vec4f,
    // how much of the sun is seen past all that stands far away, and past the rest: 0 or 1, or .5 near the edge of a shadow, where
    // that has to be found out for every single pixel
    @location(1) sun: vec2f,
}

@fragment
fn fs(p: Flat) -> Smooth {
    let at = vec2i(p.at.xy);
    let last = vec2i(textureDimensions(light_map)) - 1;
    if textureLoad(depth_map, at * 2, 0) >= 1. {
        return Smooth(vec4f(0., 0., 0., 6e4), vec2f(1.));
    }
    let z = distance_at(at * 2);
    let here = place_at(at * 2, z);
    let n = unfold(textureLoad(shape_map, at * 2, 0).xy);
    let near = .03 + z * .002;
    var light = vec3f(0.);
    var sun = 0.;
    var weight = 0.;
    // the least and the most of the sun that is seen from the nearest neighbours, how many they are, and whether there is a
    // shadow at all
    var least = 1.;
    var most = 0.;
    var neighbours = 0;
    var shade = false;
    for (var y = -2; y <= 2; y++) {
        for (var x = -2; x <= 2; x++) {
            let there = clamp(at + vec2i(x, y), vec2i(0), last);
            let known = textureLoad(known_map, there, 0);
            let q = place_at(there * 2, known.r);
            let faces = saturate(dot(unfold(textureLoad(shape_map, there * 2, 0).xy), n));
            let k = exp(-abs(dot(q - here, n)) / near) * pow(faces, 8.) + 1e-5;
            light += textureLoad(light_map, there, 0).rgb * k;
            sun += known.b * k;
            weight += k;
            if k > .1 {
                shade |= known.a < .98;
                if abs(x) < 2 && abs(y) < 2 {
                    neighbours++;
                    least = min(least, known.a);
                    most = max(most, known.a);
                }
            }
        }
    }
    var near_sun = step(.5, most);
    if (least < .98 && most > .02) || (shade && neighbours < 5 && z * frame.grain < COARSE) {
        near_sun = .5;
    }
    return Smooth(vec4f(light / weight, z), vec2f(sun / weight, near_sun));
}

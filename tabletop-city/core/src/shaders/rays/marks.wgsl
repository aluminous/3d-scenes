// Takes over what is known of the sun, and marks the pixels from which more rays have to go out. That needs no rays, and pixels
// that are not marked cost the passes after this one nothing at all.

struct Marked {
    // how much of the sun or the moon is seen, and how far away the place is
    @location(0) sun: vec2f,
    @builtin(frag_depth) mark: f32,
}

@fragment
fn fs(p: Flat) -> Marked {
    let at = vec2i(p.at.xy);
    let shape = textureLoad(shape_map, at, 0);
    if textureLoad(depth_map, at, 0) >= 1. {
        return Marked(vec2f(1., 6e4), 0.);
    }
    let z = distance_at(at);
    let mirror = shape.z < 2. || shape.z == WET;
    let mark = select(0., MIRROR_MARK, mirror);
    if !SEEK_SUN || shape.z == GREEN {
        return Marked(vec2f(1., 6e4), mark);
    }
    let n = unfold(shape.xy);
    if dot(n, frame.sun) < -.02 {
        return Marked(vec2f(0., z), mark);
    }
    let known = known_sun(p.at.xy, place_at(at, z), n, z);
    if known.r < 0. || (known.r > .01 && known.g == .5) {
        return Marked(vec2f(1., z), select(SUN_MARK, BOTH_MARK, mirror));
    }
    return Marked(vec2f(known.r * known.g, z), mark);
}

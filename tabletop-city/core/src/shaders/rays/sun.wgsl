// How much of the sun or the moon is seen from pixels near the edges of shadows, if these are thrown by something near or by
// something that moves.

// The place on the surface through `here` that is seen in this part of the picture.
fn on_surface(at: vec2f, here: vec3f, n: vec3f, z: f32) -> vec3f {
    let uv = at / vec2f(textureDimensions(depth_map));
    let way = (round.to_world * vec4f((uv * 2. - 1. + round.shift) * round.spread, -1., 0.)).xyz;
    let off = dot(here - frame.eye, n) / min(dot(way, n), -1e-3) - z;
    let most = z * frame.grain * 8.;
    return frame.eye + way * (z + clamp(off, -most, most));
}

// How much is seen, and how far away the place is.
@fragment
fn fs(p: Flat) -> @location(0) vec2f {
    let at = vec2i(p.at.xy);
    let shape = textureLoad(shape_map, at, 0);
    let z = distance_at(at);
    let n = unfold(shape.xy);
    let here = place_at(at, z);
    let look = look_at(here);
    let stands = CITY | ground_of(look);
    let known = known_sun(p.at.xy, here, n, z);
    let far = select(soft_from(z, look), FURTHEST, known.r < 0.);
    var seen = 0.;
    for (var i = 0; i < 8; i++) {
        // from the four quarters of the pixel, each to another quarter of the sun
        let turn = f32(i) * .25 + select(.165, .04, i < 4);
        let part = vec2f(cos(turn * 6.2831853), sin(turn * 6.2831853)) * select(.32, .62, i < 4);
        let start = off_surface(on_surface(p.at.xy + part, here, n, z), n, z);
        let way = way_to_sun(vec2f(turn, select(.2, .75, i < 4)), wide_sun(look));
        let hidden = is_blocked(start, way, 0., far, stands) || is_crossed(start, way, movers_by(shape));
        seen += select(1., 0., hidden);
        if i == 3 && (seen == 0. || seen == 4. || z * frame.grain > COARSE) {
            seen *= 2.;
            break;
        }
    }
    return vec2f(seen * .125 * select(known.r, 1., known.r < 0.), z);
}

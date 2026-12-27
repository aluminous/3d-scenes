// What stands in the light of the lamps. One ray has to do for all lamps that shine on a pixel: it goes to one of them, to a bright
// one more often than to a dim one, and in every frame to another. Over some frames that adds up to all their shadows.
//
// `one`: the number of the lamp that the ray goes to, how bright all lamps are together that have been seen so far, and a chance
// from 0 to 1, evenly.

fn begin_pick(pixel: vec2i) -> vec3f {
    return vec3f(0.0, 0.0, spread(vec2f(pixel), 0.618034));
}

/// Takes this lamp instead of the one before, as often as its share of the light is.
fn pick(one: vec3f, number: u32, light: vec3f) -> vec3f {
    let bright = luminance(light);
    if bright <= 0.0 {
        return one;
    }
    let sum = one.y + bright;
    let share = bright / sum;
    if one.z < share {
        return vec3f(f32(number), sum, one.z / share);
    }
    return vec3f(one.x, sum, (one.z - share) / (1.0 - share));
}

/// 1 if the light of that lamp gets to p, on a surface that faces n, else 0.
fn light_gets_there(one: vec3f, pixel: vec2i, p: vec3f, n: vec3f) -> f32 {
    if one.y <= 1e-5 {
        return 1.0;
    }
    let number = u32(one.x) * 2u;
    let kind = lamps[number + 1u].w;
    let source = source_of(lamps[number], kind, ahead_of(kind));
    // no lamp is a point, so the farther off something is that stands in its light, the softer the shadow
    let radius = select(select(0.16, 0.7, kind == 1.0), 0.10, kind > HEADLIGHTS);
    let at = vec2f(pixel);
    let height = spread(at + vec2f(11.0, 47.0), 0.5698403) * 2.0 - 1.0;
    let angle = TAU * spread(at.yx + vec2f(37.0, 17.0), 0.7548777);
    let aside = vec3f(vec2f(cos(angle), sin(angle)) * sqrt(1.0 - height * height), height).xzy * radius;
    let start = p + n * off_surface(length(p));
    let way = source.xyz + aside - start;
    let far = length(way);
    // whatever holds the lamp does not hide it
    let most = far - min(1.1, far * 0.4);
    return select(1.0, 0.0, is_blocked(start, way / far, most, NEARBY));
}

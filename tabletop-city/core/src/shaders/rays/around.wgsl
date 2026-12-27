// Light from all sides: from one pixel in four rays go out and look at what is there, the sky, sunny walls, lit windows. One
// more finds out whether the sun shines there. A few rays say little, so what they find is added to what earlier pictures have
// found at the same place.

struct Found {
    // light from all sides, and which way the surface faces
    @location(0) light: vec4f,
    // how far away the place lies; how many pictures have added to this; how much of the sun is seen past all that stands far
    // away; and past what is near or moves
    @location(1) known: vec4f,
}

const RAYS = 2;
// How much of what comes back from white card counts. All of it would leave nothing of the relief of a model.
const CARD_SHARE = .72;
// Rays look no further than that, in metres, and for all that moves no further than this.
const FARTHEST = 1500.;
const NEARBY = 25.;

// What the picture before has found at p on a surface that faces along n; a count of 0 if nothing.
fn found_before(p: vec3f, n: vec3f) -> Found {
    let nothing = Found(vec4f(0.), vec4f(0.));
    if round.memory < 1. {
        return nothing;
    }
    let c = round.before * vec4f(p, 1.);
    let q = c.xy / c.w * vec2f(.5, -.5) + .5;
    if c.w <= 0. || any(q < vec2f(0.)) || any(q > vec2f(1.)) {
        return nothing;
    }
    let at = (q * vec2f(textureDimensions(depth_map)) - .5) * .5;
    let base = vec2i(floor(at));
    let f = fract(at);
    let last = vec2i(textureDimensions(light_map)) - 1;
    var sum = nothing;
    var weight = 0.;
    for (var i = 0; i < 4; i++) {
        let k = vec2i(i & 1, i >> 1u);
        let there = clamp(base + k, vec2i(0), last);
        let light = textureLoad(light_map, there, 0);
        let known = textureLoad(known_map, there, 0);
        // c.w is how far away p was then. Around a corner things may be quite different
        let share = select(1. - f.x, f.x, k.x == 1) * select(1. - f.y, f.y, k.y == 1)
            * step(abs(known.r - c.w), c.w * .012 + .06) * step(.85, dot(unsqueeze(light.a), n));
        sum.light += light * share;
        sum.known += known * share;
        weight += share;
    }
    if weight < .05 {
        return nothing;
    }
    return Found(sum.light / weight, sum.known / weight);
}

@fragment
fn fs(p: Flat) -> Found {
    let at = vec2i(p.at.xy) * 2;
    if textureLoad(depth_map, at, 0) >= 1. {
        return Found(vec4f(0.), vec4f(6e4, 0., 0., 0.));
    }
    let z = distance_at(at);
    let here = place_at(at, z);
    let shape = textureLoad(shape_map, at, 0);
    let n = unfold(shape.xy);
    let look = look_at(here);
    let ground = ground_of(look);
    let before = found_before(here, n);
    let count = min(before.known.g, round.memory);
    let part = 1. / (count + 1.);
    var known = vec4f(z, count + 1., 0., 0.);
    let start = off_surface(here, n, z);
    if SEEK_SUN && dot(n, frame.sun) > -.02 && shape.z != GREEN {
        let way = way_to_sun(picks(p.at.xy, round.number), wide_sun(look));
        let far = min(soft_from(z, look), FURTHEST);
        let hidden = is_blocked(start, way, 0., far, CITY | ground) || is_crossed(start, way, movers_by(shape));
        known.b = mix(before.known.b, select(1., 0., is_blocked(start, way, far, FURTHEST, CITY | ground)), part);
        known.a = mix(before.known.a, select(1., 0., hidden), part);
    }
    if !SEEK_LIGHT || shape.z == WET {
        return Found(vec4f(0., 0., 0., squeeze(n)), known);
    }
    let moves = select(THINGS | FOLK, THINGS, shape.z == ALIVE);
    var now = vec3f(0.);
    for (var i = 0; i < RAYS; i++) {
        let way = direction_around(n, picks(p.at.xy, round.number * f32(RAYS) + f32(i)));
        let met = first_met(start, way, FARTHEST, CITY | ground | WATER, NEARBY, moves);
        if met.away < 0. {
            now += sky_from(way, look);
        } else {
            now += min(light_from(met, start + way * met.away, look, 1e3, false), vec3f(6.)) * mix(CARD_SHARE, 1., look);
        }
    }
    return Found(vec4f(mix(before.light.rgb, now / f32(RAYS), part), squeeze(n)), known);
}

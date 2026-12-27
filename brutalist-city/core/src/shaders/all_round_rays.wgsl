// Light from all sides: rays go out from every other pixel and look at what is there, the sky, sunny walls, lit windows. A few of
// them say little, so what they find is added to what earlier frames have found at the same place, and neighbors are averaged.

@group(1) @binding(29) var around_before: texture_2d<f32>;  // what `paint_around` found in the frame before
@group(1) @binding(30) var known_before: texture_2d<f32>;   // and how much that is worth

struct Around {
    @location(0) light: vec4f,      // from all sides, then how open the place is: dark corners have less
    @location(1) known: vec2f,      // meters from the camera, and how many frames have added to it
}

const RAYS = 2;
/// How many frames are remembered at most.
const FRAMES = 30.0;
/// Rays do not look any farther than that, in meters.
const FARTHEST = 260.0;
/// Whatever is closer than that makes a corner dark.
const CORNER = 1.6;

/// Light of the sky from there, as in `sky_light`.
fn sky_from(way: vec3f) -> vec3f {
    let c = panorama_color(way, 3.0);
    return mix(c, luminance(c) * vec3f(0.92, 1.01, 1.15), frame.cool) * frame.ambient;
}

/// What earlier frames have found at p: light and openness, then how many there were.
fn found_before(p: vec3f, uv: vec2f, motion: vec2f, light: ptr<function, vec4f>) -> f32 {
    if frame.restart > 0.5 {
        return 0.0;
    }
    let moves = dot(motion, motion) > 0.0;
    let there = p + frame.camera_step;
    let c = frame.last_view * vec4f(there, 1.0);
    var before = c.xy / max(c.w, 1e-3) * 0.5 + 0.5;
    if moves {
        before = uv - motion;
    }
    if c.w < 0.0 || any(before < vec2f(0.0)) || any(before > vec2f(1.0)) {
        return 0.0;
    }
    let size = vec2f(textureDimensions(around_before));
    let q = before * size - 0.5;
    let base = vec2i(floor(q));
    let f = fract(q);
    let away = length(there);
    let near = select(0.03, 0.12, moves);
    var sum = vec4f(0.0);
    var count = 0.0;
    var weight = 0.0;
    for (var i = 0; i < 4; i++) {
        let k = vec2i(i & 1, i >> 1u);
        let at = clamp(base + k, vec2i(0), vec2i(size) - 1);
        let known = textureLoad(known_before, at, 0).rg;
        let share = (select(1.0 - f.x, f.x, k.x == 1) * select(1.0 - f.y, f.y, k.y == 1) + 1e-3)
            * step(abs(known.r - away), away * near + 0.05);
        sum += textureLoad(around_before, at, 0) * share;
        count += known.g * share;
        weight += share;
    }
    if weight < 0.02 {
        return 0.0;
    }
    *light = sum / weight;
    return count / weight;
}

@fragment
fn paint_around(in: Full) -> Around {
    let pixel = vec2i(in.pixel.xy) * 2;
    let depth = textureLoad(depth_map, pixel, 0);
    if depth >= 1.0 {
        return Around(vec4f(0.0, 0.0, 0.0, 1.0), vec2f(1e4, 0.0));
    }
    let uv = (vec2f(pixel) + 0.5) / frame.size;
    let p = position_at(uv, depth);
    let away = length(p);
    let shape = textureLoad(paint_shape, pixel, 0);
    let n = unfold(shape.xy);
    let indoors = shape.w > 4.5 && shape.w < 6.0;
    let is_leaf = shape.w > 2.5 && shape.w < 3.5;

    // leaves stand too close to one another to begin a ray between them
    let sorts = select(NEARBY, STREETS, is_leaf);
    let start = p + n * off_surface(away) * select(1.0, 3.0, is_leaf);
    let first = vec2f(spread(in.pixel.xy, 0.7548777), spread(in.pixel.yx + vec2f(37.0, 17.0), 0.5698403));
    var now = vec4f(0.0);
    for (var i = 0; i < RAYS; i++) {
        let way = direction_around(n, vec2f(fract(first.x + f32(i) * 0.5), (first.y + f32(i)) / f32(RAYS)));
        let met = first_met(start, way, select(FARTHEST, CORNER, indoors), sorts);
        if met.away < 0.0 {
            now += vec4f(sky_from(way), 1.0);
        } else if indoors {
            now += vec4f(0.0, 0.0, 0.0, saturate(met.away / CORNER));
        } else {
            now += vec4f(min(light_from(met, start, way, first.x, false), vec3f(6.0)), saturate(met.away / CORNER));
        }
    }
    now /= f32(RAYS);

    var before = now;
    let count = min(found_before(p, uv, textureLoad(paint_motion, pixel, 0).rg, &before), FRAMES);
    return Around(mix(before, now, 1.0 / (count + 1.0)), vec2f(away, count + 1.0));
}

/// The average of the neighbors that lie on the same surface.
@fragment
fn smooth_around(in: Full) -> @location(0) vec4f {
    let here = vec2i(in.pixel.xy);
    let last = vec2i(textureDimensions(picture)) - 1;
    let depth = textureLoad(depth_map, here * 2, 0);
    if depth >= 1.0 {
        return vec4f(0.0, 0.0, 0.0, 1.0);
    }
    let p = position_at((vec2f(here * 2) + 0.5) / frame.size, depth);
    let n = unfold(textureLoad(paint_shape, here * 2, 0).xy);
    let near = 0.02 + 0.004 * length(p);
    var sum = vec4f(0.0);
    var weight = 0.0;
    for (var y = -2; y <= 2; y++) {
        for (var x = -2; x <= 2; x++) {
            let at = clamp(here + vec2i(x, y), vec2i(0), last);
            let q = position_at((vec2f(at * 2) + 0.5) / frame.size, textureLoad(depth_map, at * 2, 0));
            let faces = saturate(dot(unfold(textureLoad(paint_shape, at * 2, 0).xy), n));
            let k = exp(-abs(dot(q - p, n)) / near) * pow(faces, 6.0) + 1e-5;
            sum += textureLoad(picture, at, 0) * k;
            weight += k;
        }
    }
    return sum / weight;
}

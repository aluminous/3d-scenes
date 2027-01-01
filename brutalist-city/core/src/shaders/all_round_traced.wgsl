// Light that comes from all sides, as rays have found it: see all_round_rays.wgsl. It is known for every other pixel only, so each
// one looks at the four nearest of these and takes those that lie on the same surface.

/// Whether rays have found out what gets there.
const LOOKS_AROUND = true;
/// Whether they have done so for good.
const LOOKS_UP_BAKED = false;

/// Light from all sides, then how dark corners are.
fn found_around(here: vec2i, uv: vec2f, s: Spot, m: Surface) -> vec4f {
    let q = (vec2f(here) + 0.5) * 0.5 - 0.5;
    let base = vec2i(floor(q));
    let f = fract(q);
    let last = vec2i(textureDimensions(occlusion)) - 1;
    var sum = vec4f(0.0);
    var weight = 0.0;
    for (var i = 0; i < 4; i++) {
        let k = vec2i(i & 1, i >> 1u);
        let at = clamp(base + k, vec2i(0), last);
        let depth = textureLoad(depth_map, at * 2, 0);
        let p = position_at((vec2f(at * 2) + 0.5) / frame.size, depth);
        let n = unfold(textureLoad(paint_shape, at * 2, 0).xy);
        var share = select(1.0 - f.x, f.x, k.x == 1) * select(1.0 - f.y, f.y, k.y == 1) + 0.01;
        share *= exp(-abs(dot(p - s.p, s.plane)) / (0.03 + 0.004 * s.away)) * (0.02 + pow(saturate(dot(n, m.normal)), 4.0)) + 1e-5;
        sum += textureLoad(occlusion, at, 0) * share;
        weight += share;
    }
    return sum / weight;
}

/// Dark corners. Rays find all that are part of the model, but no joints and reveals that are only painted on.
fn all_corners(modeled: f32, found: f32, m: Surface) -> f32 {
    return select(mix(1.0, modeled, 0.45), modeled * found, m.indoors);
}

fn light_all_round(m: Surface, s: Spot) -> vec3f {
    if m.indoors {
        return sky_light(vec3f(0.0, 1.0, 0.0)) * frame.ambient * m.sky_indoors;
    }
    return s.around * select(1.0, 1.35, m.kind == LEAF); // leaves pass light on to one another
}

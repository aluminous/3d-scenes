// Light that comes from all sides, out of what is easily known: how high the houses around stand, and how deep the neighbors of a
// pixel lie. For cards that can do better see all_round_traced.wgsl.

/// Whether rays have found out what gets there.
const LOOKS_AROUND = false;
/// Whether they have done so for good.
const LOOKS_UP_BAKED = false;

/// How dark corners are there. The rest is not known.
fn found_around(here: vec2i, uv: vec2f, s: Spot, m: Surface) -> vec4f {
    return vec4f(vec3f(0.0), textureSampleLevel(occlusion, clamped, uv, 0.0).r);
}

/// Dark corners: those of the model and those that have been found.
fn all_corners(modeled: f32, found: f32, m: Surface) -> f32 {
    return modeled * found;
}

/// Light from the sky, and what the street throws back.
fn light_all_round(m: Surface, s: Spot) -> vec3f {
    if m.indoors {
        return sky_light(vec3f(0.0, 1.0, 0.0)) * frame.ambient * m.sky_indoors;
    }
    let down = saturate(0.5 - 0.5 * m.normal.y);
    var sky = sky_light(m.normal) * frame.ambient * mix(s.sky, mix(0.45, 1.0, s.open), down * 0.6);
    if m.kind == LEAF {
        sky *= 1.5; // leaves pass light on to one another
    }
    return sky + frame.light_color * thrown_back(s.p, m.normal, s.sky) * vec3f(1.05, 0.98, 0.88);
}

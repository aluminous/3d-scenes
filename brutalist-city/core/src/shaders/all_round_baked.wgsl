// Light from all sides, as rays have found it for good: see render/baked.rs. Whatever moves or is small has no such light and is
// lit as in all_round_guess.wgsl.

const LOOKS_AROUND = false;
const LOOKS_UP_BAKED = true;

fn found_around(here: vec2i, uv: vec2f, s: Spot, m: Surface) -> vec4f {
    return vec4f(vec3f(0.0), textureSampleLevel(occlusion, clamped, uv, 0.0).r);
}

/// Dark corners. Rays have found those of the city, but no joints that are only painted on, and nobody who stands there.
fn all_corners(modeled: f32, found: f32, m: Surface) -> f32 {
    return select(modeled * found, mix(1.0, m.pores, 0.45) * mix(1.0, found, 0.5), m.baked);
}

fn light_all_round(m: Surface, s: Spot) -> vec3f {
    if m.indoors {
        return sky_light(vec3f(0.0, 1.0, 0.0)) * frame.ambient * m.sky_indoors;
    }
    if m.baked {
        // the light of the sky comes from the side that a surface faces. Below a ceiling it comes from above by way of the ground
        let mostly = normalize(m.normal + vec3f(0.0, 0.2 + 2.0 * saturate(-m.normal.y), 0.0));
        let open_ground = 0.65 + 0.35 * mostly.y;
        // the less of it is left, the more often concrete has thrown it back
        let tint = mix(vec3f(1.08, 0.99, 0.86), vec3f(1.0), m.from_sky);
        let share = share_of_thrown();
        let thrown = vec3f(1.05, 0.98, 0.88) * frame.light_color * 0.25 + vec3f(1.78, 0.84, 0.31) * share.y;
        return sky_light(mostly) * frame.ambient * tint * m.from_sky / open_ground + thrown * m.thrown;
    }
    let down = saturate(0.5 - 0.5 * m.normal.y);
    var sky = sky_light(m.normal) * frame.ambient * mix(s.sky, mix(0.45, 1.0, s.open), down * 0.6);
    if m.kind == LEAF {
        sky *= 1.5; // leaves pass light on to one another
    }
    return sky + frame.light_color * thrown_back(s.p, m.normal, s.sky) * vec3f(1.05, 0.98, 0.88);
}

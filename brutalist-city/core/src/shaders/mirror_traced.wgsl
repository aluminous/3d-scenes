// What things mirror, found by tracing a ray. Where the picture shows what it has met, that is copied from there with all its
// detail. The rest is painted in plain colors: see met.wgsl.

/// Whether the camera sees this point, which faces n: where the frame before has it, then how much to trust that.
fn seen_before(p: vec3f, n: vec3f) -> vec3f {
    let now = frame.view * vec4f(p, 1.0);
    if now.w < 0.1 || frame.restart > 0.5 || dot(p, n) > 0.0 {
        return vec3f(0.0);
    }
    let here = on_screen(now);
    if any(here < vec2f(0.0)) || any(here > vec2f(1.0)) || abs(now.w - seen_at(here)) > 0.10 + now.w * 0.012 {
        return vec3f(0.0);
    }
    let c = frame.last_view * vec4f(p + frame.camera_step, 1.0);
    let uv = c.xy / max(c.w, 1e-3) * 0.5 + 0.5;
    let edge = min(uv, 1.0 - uv);
    return vec3f(uv, ease(0.0, 0.06, edge.x) * ease(0.0, 0.06, edge.y));
}

/// What is reflected towards r.
fn reflected(s: Spot, m: Surface, r: vec3f) -> vec3f {
    let start = s.p + m.normal * off_surface(s.away) * 2.0;
    var met = first_met(start, r, 1500.0, EVERYTHING);
    if met.within && met.away < 0.5 {
        // the thing itself, whose shape rays know in less detail
        let gone = met.away + 0.02;
        met = first_met(start + r * gone, r, 1500.0, EVERYTHING);
        met.away += select(gone, 0.0, met.away < 0.0);
    }

    var c: vec3f;
    var away = 900.0;
    var share = 0.0;
    var seen = vec3f(0.0);
    if met.away < 0.0 {
        c = panorama_color(vec3f(r.x, max(r.y, 0.02), r.z), m.roughness * 6.0);
    } else {
        away = met.away;
        let p = start + r * away;
        let before = seen_before(p, met.normal);
        share = before.z;
        if share > 0.0 {
            seen = without_specks(textureSampleLevel(history, clamped, before.xy, 0.0).rgb, m);
        }
        if share < 1.0 {
            c = without_specks(light_from(met, start, r, s.turn, true), m);
        }
    }
    if share < 1.0 && !m.indoors {
        let fog = mix(frame.cloud_shade * 0.62, sky_color(normalize(vec3f(r.x, 0.06, r.z))) * frame.fog_tint, 0.5);
        c = mix(c, fog, 1.0 - exp(-fog_depth(s.world.y, max(r.y, 0.01), away) * 0.8));
    }
    return mix(c, seen, share);
}

// Four shadow maps, each covering a larger part of the street more coarsely.

struct Shade {
    map: i32,       // the first map that holds the point, or 4 if none does
    at: vec3f,      // where in it, and how deep
}

fn shadow_map_of(p: vec3f, margin: f32) -> Shade {
    var at = vec3f(0.0);
    for (var i = 0; i < 4; i++) {
        at = (frame.shadow_views[i] * vec4f(p, 1.0)).xyz;
        let off = abs(at.xy - 0.5);
        if max(off.x, off.y) < 0.5 - margin && at.z < 1.0 {
            return Shade(i, at);
        }
    }
    return Shade(4, at);
}

fn shadow_tap(uv: vec2f, map: i32, depth: f32) -> f32 {
    return textureSampleCompareLevel(shadow_maps, in_light, uv, map, depth);
}

/// 1 in the light, 0 in the shadow. One look is enough for a point in the air.
fn quick_light(p: vec3f) -> f32 {
    let s = shadow_map_of(p, 0.008);
    if s.map > 3 {
        return 1.0;
    }
    return shadow_tap(s.at.xy, s.map, s.at.z);
}

/// The same for a surface that faces n, with a soft edge: seven looks in a small spiral. `turn` differs from pixel to pixel.
fn soft_light(p: vec3f, n: vec3f, turn: f32) -> f32 {
    let s = shadow_map_of(p, 0.016 + 0.04 * turn);
    if s.map > 3 {
        return 1.0;
    }
    let at = (frame.shadow_views[s.map] * vec4f(p + n * frame.shadow_texel[s.map] * 1.6, 1.0)).xyz;
    let texel = 1.0 / f32(textureDimensions(shadow_maps).x);
    let radius = select(select(1.5, 2.0, s.map == 1), 2.8, s.map == 0) * texel;
    var sum = 0.0;
    for (var i = 0; i < 7; i++) {
        let a = (f32(i) + turn) * 2.39996;
        let r = sqrt((f32(i) + 0.5) / 7.0) * radius;
        sum += shadow_tap(at.xy + vec2f(cos(a), sin(a)) * r, s.map, at.z);
    }
    return sum / 7.0;
}

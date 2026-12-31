// Four shadow maps, each covering a larger part of the street more coarsely.

struct Shade {
    map: i32,       // the first map that holds the point, or SHADOW_MAPS if none does
    at: vec3f,      // where in it, and how deep
}

/// The sun is no point: seen from here its disc reaches this far to every side, in radians.
const SUN_RADIUS = 0.00465;

fn shadow_map_of(p: vec3f, margin: f32) -> Shade {
    var at = vec3f(0.0);
    for (var i = 0; i < i32(SHADOW_MAPS); i++) {
        at = (frame.shadow_views[i] * vec4f(p, 1.0)).xyz;
        let off = abs(at.xy - 0.5);
        if max(off.x, off.y) < 0.5 - margin && at.z < 1.0 {
            return Shade(i, at);
        }
    }
    return Shade(i32(SHADOW_MAPS), at);
}

fn shadow_tap(uv: vec2f, map: i32, depth: f32) -> f32 {
    return textureSampleCompareLevel(shadow_maps, in_light, uv, map, depth);
}

/// 1 in the light, 0 in the shadow. One look is enough for a point in the air.
fn quick_light(p: vec3f) -> f32 {
    let s = shadow_map_of(p, 0.008);
    if s.map >= i32(SHADOW_MAPS) {
        return 1.0;
    }
    return shadow_tap(s.at.xy, s.map, s.at.z);
}

/// One of n places that fill a disc evenly.
fn on_disc(i: i32, n: f32, turn: f32) -> vec2f {
    let a = (f32(i) + turn) * 2.39996;
    return vec2f(cos(a), sin(a)) * sqrt((f32(i) + 0.5) / n);
}

/// The same for a surface that faces n, with a soft edge: the farther off something is that casts a shadow, the softer. `plane`
/// is the way the surface faces without bumps and roundings, `turn` differs from pixel to pixel.
fn soft_light(p: vec3f, n: vec3f, plane: vec3f, turn: f32) -> f32 {
    let s = shadow_map_of(p, 0.016 + 0.04 * turn);
    if s.map >= i32(SHADOW_MAPS) {
        return 1.0;
    }
    let texel = frame.shadow_texel[s.map];
    let across = texel * f32(textureDimensions(shadow_maps).x);     // meters
    let deep = across + 860.0;                                      // see Placed::matrix in render/shadows.rs
    let to_map = frame.shadow_views[s.map];
    let at = (to_map * vec4f(p + n * texel * 1.6, 1.0)).xyz;
    // the surface itself gets deeper towards one side, or else it would cast a shadow on itself
    let slope = (to_map * vec4f(plane, 0.0)).xy * across / max(dot(plane, frame.light), 0.05);
    let sinks = slope * min(1.0, 4.0 / max(length(slope), 1e-4));

    // How far off is it? Something d meters away hides a part of the sun if it is less than d times the radius of the sun aside
    let least = texel * select(select(1.5, 2.0, s.map == 1), 2.8, s.map == 0);
    let most = max(least, 0.55);
    var far = 0.0;
    var count = 0.0;
    for (var i = 0; i < 8; i++) {
        let place = on_disc(i, 8.0, turn);
        let aside = place * length(place) * most;
        let seen = textureSampleLevel(shadow_maps, nearest, at.xy + aside / across, s.map, 0);
        let d = (at.z - seen) * deep + dot(sinks, aside);
        let matters = f32(d > 0.0 && length(aside) <= d * SUN_RADIUS + least);
        far += d * matters;
        count += matters;
    }
    if count == 8.0 {
        return 0.0;
    }

    let radius = clamp(far / max(count, 1.0) * SUN_RADIUS, least, most);
    var sum = 0.0;
    for (var i = 0; i < 8; i++) {
        let aside = on_disc(i, 8.0, turn) * radius;
        sum += shadow_tap(at.xy + aside / across, s.map, at.z + dot(sinks, aside) / deep);
    }
    return sum / 8.0;
}

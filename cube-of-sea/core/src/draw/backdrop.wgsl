// The backdrop: a seamless studio sweep, with the block's shadow on the floor.

/// How far a ray misses the block, as light: from 0 to 1. Seen from above, the part of the ray that is no higher and no lower
/// than the block passes a square.
fn box_shadow(ro: vec3f, rd: vec3f, half: vec3f) -> f32 {
    let a = ro.xz + rd.xz * max((-half.y - ro.y) / rd.y, 0.0);
    let b = ro.xz + rd.xz * (half.y - ro.y) / rd.y;
    let mid = 0.5 * (a + b);
    let along = normalize(rd.xz + 1e-5);
    let off = abs(mid) - 0.5 * abs(b - a) - half.xz;
    let aside = abs(mid.x * along.y - mid.y * along.x) - dot(half.xz, abs(along.yx));
    return ramp(-1.0, 1.0, max(max(off.x, off.y), aside));
}

@fragment
fn backdrop(in: Screen) -> @location(0) vec4f {
    let far = frame.back * vec4f(in.uv.x * 2.0 - 1.0, 1.0 - in.uv.y * 2.0, 1.0, 1.0);
    let rd = normalize(far.xyz / far.w - frame.eye);
    let t = length((in.uv - vec2f(0.86, 0.12)) * vec2f(min(frame.aspect, 1.6) * 0.8, 1.0));
    var c = mix(mix(frame.back_light, frame.back_mid, ramp(0.0, 0.75, t)), frame.back_dark, ramp(0.5, 1.65, t));
    let down = -dot(rd, frame.up);
    if down > 0.0 {
        let d = (dot(frame.eye, frame.up) - frame.floor_at) / down;
        let g = frame.eye + rd * d - vec3f(0.0, frame.base * 0.5, 0.0); // seen from the middle of the block
        // A few sun directions give the shadow a soft edge that widens with distance
        var shadow = 0.0;
        for (var i = 0; i < 6; i++) {
            let a = f32(i) * 1.0472;
            shadow += (1.0 - box_shadow(g, normalize(frame.sun + 0.13 * vec3f(cos(a), 0.0, sin(a))), vec3f(HALF, -frame.base * 0.5, HALF))) / 6.0;
        }
        let e = max(abs(g.xz) - HALF, vec2f(0.0));
        let contact = exp(-dot(e, e) * 0.16) * 0.55;
        c *= mix(vec3f(1.0), frame.shadow_tint, saturate(max(shadow * 0.86, contact)) * exp(-0.012 * max(d - 40.0, 0.0)));
    }
    return vec4f(c, 1.0);
}

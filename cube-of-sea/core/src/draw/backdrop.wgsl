// The backdrop: a seamless studio sweep, with the block's shadow on the floor.

/// How far a ray misses the block, as light: from 0 to 1.
fn box_shadow(ro: vec3f, rd: vec3f, half: vec3f) -> f32 {
    let m = 1.0 / rd;
    let n = m * ro;
    let a = abs(m) * half;
    let enter = -n - a;
    let leave = -n + a;
    let t0 = max(max(enter.x, enter.y), enter.z);
    let t1 = min(min(leave.x, leave.y), leave.z);
    if t1 < 0.0 {
        return 1.0;
    }
    return ramp(-1.0, 1.0, 0.55 * max(t0 - t1, -3.0));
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

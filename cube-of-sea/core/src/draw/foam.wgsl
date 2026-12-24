// Foam that lingers. It is worked out from the map of the picture before.

@group(2) @binding(1) var flow: texture_2d<f32>; // coarse currents

@fragment
fn foam(in: Screen) -> @location(0) vec4f {
    let x = (in.uv - 0.5) * SIDE;
    let dt = frame.dt;
    let s = textureSampleLevel(surf, clamped, in.uv, 0.0);
    let drift = textureSampleLevel(flow, clamped, in.uv, 0.0).xy + frame.drift;
    let before = textureSampleLevel(foam_map, clamped, in.uv - drift * dt / SIDE, 0.0);
    let n = noise(x * 0.21 + frame.froth, 0.0).b;

    let breaking = ramp(frame.break_at, frame.break_at - 0.32, s.w);
    var foam = before.r * exp(-dt * 0.42) - dt * 0.045 + breaking * dt * 4.5;
    var air = before.g * exp(-dt * 0.5) + breaking * dt * 2.0;

    // Along the shore the surf leaves a band that thins out as the water pulls back
    let depth = s.x - land(x);
    let covered = step(-0.02, depth);
    foam = max(foam, ramp(1.0, 0.1, depth / mix(0.03, 0.26, ramp(0.36, 0.68, n))) * covered * (0.30 + 0.95 * n));
    foam = max(foam, ramp(0.9, 0.1, depth) * covered * 0.8 * ramp(0.42, 0.8, n));
    air = max(air, ramp(0.4, 0.0, depth) * 0.12 * n);

    // Water churned up behind the propellers: mostly air, with torn patches of foam on top
    let q = (frame.to_boat * vec4f(x.x, s.x, x.y, 1.0)).xyz;
    foam += ramp(0.13, 0.0, boat_distance(q)) * dt * frame.hull_foam * (0.4 + 1.2 * n);
    let w = (q.xz - vec2f(-1.72, 0.0)) / 0.30;
    let wash = exp(-dot(w, w)) * ramp(-1.25, -1.5, q.x) * frame.wash * dt;
    foam += wash * 3.4 * ramp(0.36, 0.72, noise(x * 0.62 + frame.churn, 0.0).b);
    air += wash * 9.0;

    for (var i = 0u; i < frame.splash_count; i++) {
        let k = frame.splashes[i];
        let r = (x - k.xy) / k.z;
        let g = exp(-dot(r, r)) * k.w;
        foam += g * 1.1 * ramp(0.28, 0.75, noise(x * 0.5 + f32(i) * 0.17, 0.0).b);
        air += g * 0.8;
    }
    let wet = max(before.b - dt * 0.16, ramp(-0.03, 0.02, depth));
    return vec4f(clamp(foam, 0.0, 1.1), saturate(air), wet, 0.0);
}

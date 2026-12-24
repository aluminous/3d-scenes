// Caustics: bend sunlight at every point of the surface, see where it lands on the seabed and how much it was squeezed on
// the way. Stored where the ray would have entered flat water, so any point under water can look up its light by going
// back along the average sun ray.

struct Ray {
    @builtin(position) at: vec4f,
    @location(0) start: vec2f,
    @location(1) light: f32,
}

@vertex
fn caustic_mesh(@builtin(vertex_index) i: u32) -> Ray {
    let row = frame.grid + 1;
    let uv = vec2f(f32(i % row), f32(i / row)) / f32(frame.grid);
    let x = (uv - 0.5) * SIDE;
    let s = textureSampleLevel(surf, clamped, uv, 0.0);
    let p = vec3f(x.x, s.x, x.y);
    let r = refract(-frame.sun, normalize(vec3f(-s.y, 1.0, -s.z)), 1.0 / INDEX);
    let ground = land(x);
    let down = max(-r.y, 0.3);
    var t = max(p.y - max(ground, frame.focus), 0.0) / down;
    for (var k = 0; k < 4; k++) {
        let below = textureSampleLevel(terrain, clamped, saturate(on_map(p.xz + r.xz * t)), 0.0).x;
        t = mix(t, max(p.y - max(below, frame.focus), 0.0) / down, 0.7);
    }
    let hit = p + r * t;
    let to = hit.xz - frame.ray.xz * (hit.y / frame.ray.y);
    var light = ramp(0.0, 0.04, s.x - ground) * boat_shade(p);
    if (frame.things & 2) != 0 {
        light *= cast_at(p + frame.sun * 0.05, 0.004);
    }
    // The coast can stand in the way of a low sun
    for (var k = 1; k <= 5; k++) {
        let c = p + frame.sun * (0.16 * f32(k));
        light *= ramp(0.06, -0.02, land(c.xz) - c.y);
    }
    return Ray(vec4f(to.x / HALF, -to.y / HALF, 0.0, 1.0), x, light);
}

@fragment
fn caustic_light(in: Ray) -> @location(0) vec4f {
    let a = dpdx(in.start);
    let b = dpdy(in.start);
    return vec4f(in.light * min(abs(a.x * b.y - a.y * b.x) / (frame.texel * frame.texel), 26.0));
}

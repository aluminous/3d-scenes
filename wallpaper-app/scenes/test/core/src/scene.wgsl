struct Uniforms { size: vec2f, time: f32, hour: f32, tilt: vec2f, page: f32, hue: f32, down: vec4f, finger: vec4f, moved: vec4f }
@group(0) @binding(0) var<uniform> u: Uniforms;

@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}

@fragment fn fs(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let aspect = u.size.y / u.size.x;
    let uv = at.xy / u.size;                                    // 0 to 1 from the top left
    let p = vec2f(uv.x - 0.5, (0.5 - uv.y) * aspect);           // centered, y up, one unit wide
    let day = clamp(0.5 - 0.75 * cos(u.hour * 0.2617994), 0.0, 1.0);
    var c = mix(mix(vec3f(0.03, 0.05, 0.14), vec3f(0.10, 0.10, 0.28), uv.y), mix(vec3f(0.25, 0.55, 0.88), vec3f(0.85, 0.92, 0.96), uv.y), day);

    // a far and a near layer of dots, for tilt, page and a moved view
    for (var k = 1; k <= 2; k++) {
        let depth = f32(k);
        let q = (p / u.moved.z - u.moved.xy + vec2f(u.tilt.x - (u.page - 0.5) * 1.6, -u.tilt.y) * 0.12 * depth) * (14.0 - 4.0 * depth);
        let d = length(fract(q) - 0.5);
        c = mix(c, vec3f(1.0), smoothstep(0.03 * depth + 0.03, 0.03 * depth, d) * 0.25 * depth);
    }

    // water that stays level: it lies along gravity
    let g = u.down.xy / max(length(u.down.xy), 0.25);
    let along = dot(p, vec2f(-g.y, g.x));
    let depth = dot(p, g) - 0.12 - 0.012 * sin(along * 18.0 + u.time * 2.0) - 0.008 * sin(along * 31.0 - u.time * 3.1);
    let water = mix(vec3f(0.05, 0.45, 0.60), vec3f(0.75, 0.30, 0.45), u.hue) * (0.35 + 0.65 * day);
    c = mix(c, water + 0.25 * exp(-abs(depth) * 60.0), smoothstep(0.0, 0.004, depth) * 0.85);

    // the finger
    let f = p - vec2f(u.finger.x - 0.5, (0.5 - u.finger.y) * aspect);
    c += vec3f(1.0, 0.75, 0.35) * smoothstep(0.02, 0.0, abs(length(f) - 0.12)) * u.finger.z;
    return vec4f(c, 1.0);
}

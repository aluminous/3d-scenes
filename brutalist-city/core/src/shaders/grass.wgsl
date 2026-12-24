// Blades of grass. They have the color of the lawn that they stand on, darker at the foot and lighter at the tip.

/// See `Tuft` in grass_list.wgsl.
struct Tuft {
    @location(0) foot_tall: vec4f,
    @location(1) color: vec4f,
    @location(2) up: vec4f,
    @location(3) wide_seed: vec2f,
}

struct Blade {
    @builtin(position) clip: vec4f,
    @location(0) color: vec3f,
    @location(1) normal: vec3f,
    @location(2) along: f32,        // 0 at the foot, 1 at the tip
}

@vertex
fn blade_of_grass(tuft: Tuft, @builtin(vertex_index) vertex: u32) -> Blade {
    const ALONG = array<f32, 5>(0.0, 0.0, 0.55, 0.55, 1.0);
    const SIDE = array<f32, 5>(-1.0, 1.0, -0.8, 0.8, 0.0);
    let blade = f32(vertex / 5u);
    let along = ALONG[vertex % 5u];
    let up = normalize(tuft.up.xyz);
    let own = rand22(vec2f(blade + 5.0, tuft.wide_seed.y * 613.0));
    let more = rand22(vec2f(blade + 31.0, tuft.wide_seed.y * 367.0));

    // around the middle of the tuft, on the slope
    let turn = own.x * TAU;
    let out = vec2f(cos(turn), sin(turn)) * sqrt(own.y) * 0.12;
    var p = tuft.foot_tall.xyz + vec3f(out.x, -dot(up.xz, out) / up.y, out.y);
    let tall = tuft.foot_tall.w * (0.6 + 0.7 * more.x);

    // it bends over, most of them outwards, and sways a little
    let way = turn + (more.y - 0.5) * 3.0;
    let gust = sin(frame.time * 1.9 + dot(p.xz + frame.camera.xz, vec2f(0.9, 0.6)) + own.x * 2.0);
    let bend = vec2f(cos(way), sin(way)) * (0.25 + 0.6 * own.y) + vec2f(0.10, 0.06) * frame.wind * (0.6 + gust);
    p += (up * (1.0 - 0.25 * along * length(bend)) + vec3f(bend.x, 0.0, bend.y) * along) * along * tall;

    // and shows some of its broad side
    let look = normalize(p.xz + vec2f(1e-4, 0.0));
    let twist = (more.x - 0.5) * 2.2;
    let across = vec2f(-look.y, look.x) * cos(twist) + look * sin(twist);
    p += vec3f(across.x, 0.0, across.y) * SIDE[vertex % 5u] * tuft.wide_seed.x;

    let lawn = tuft.color.rgb * tuft.color.rgb;
    let light = mix(0.8, 1.75, along) * (0.75 + 0.5 * more.y);
    let color = lawn * light * mix(vec3f(1.0), vec3f(1.12, 1.04, 0.9), along * own.x);
    let normal = up + vec3f(look.x, 0.0, look.y) * -0.25 + vec3f(bend.x, 0.0, bend.y) * 0.5 * along;
    return Blade(view * vec4f(p, 1.0), color, normal, along);
}

@fragment
fn paint_grass(blade: Blade) -> Paint {
    let pores = mix(0.7, 1.0, blade.along);
    return Paint(
        vec4f(sqrt(saturate(blade.color)), pores),
        vec4f(fold(normalize(blade.normal)), 0.95, LEAF),
        vec4f(0.0, 0.0, 0.0, pores),
    );
}

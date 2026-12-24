// What the lamps of moving vehicles do to the road at night: white light ahead, a red glow behind. It is added to what
// is there already. No corners go in: they are made up from their numbers, twelve for each vehicle.

struct Beam {
    @builtin(position) clip: vec4f,
    @location(0) spot: vec3f,
    // metres from the bumper, and to the side
    @location(1) at: vec2f,
    // 0 ahead, 1 behind, 2 behind while it brakes
    @location(2) @interpolate(flat) rear: f32,
}
// Half the length of each kind of vehicle.
fn half(kind: u32) -> f32 {
    switch kind {
        case 1: { return 3.2; }
        case 2: { return 6.6; }
        case 3: { return 5.; }
        default: { return 2.7; }
    }
}
// How far the light reaches, and how far to either side.
const AHEAD = vec2f(19., 4.4);
const BEHIND = vec2f(3.6, 2.4);

@vertex
fn vs_beam(@builtin(vertex_index) i: u32, car: Thing) -> Beam {
    let rear = i % 12u > 5u;
    // two triangles
    let k = i % 6u;
    let corner = vec2f(f32(k == 1u || k > 3u), select(-1., 1., k == 2u || k == 3u || k == 5u));
    let at = corner * select(AHEAD, BEHIND, rear);
    let from_middle = half(i / 12u) + at.x;
    let spot = thing(car, vec3f(select(from_middle, -from_middle, rear), .14, at.y), 0u);
    let brakes = bit(floor(car.state.w + .5), 1.);
    return Beam(to_clip * vec4f(spot, 1.), spot, at, select(0., 1. + brakes, rear));
}

@fragment
fn fs(b: Beam) -> @location(0) vec4f {
    let road = mix(vec3f(.70), vec3f(.36), look_at(b.spot));
    var light: vec3f;
    if b.rear > 0. {
        let q = b.at / BEHIND * 1.7;
        light = vec3f(1., .07, .04) * .22 * b.rear * exp(-dot(q, q)) * rise(1., .6, length(b.at / BEHIND));
    } else {
        // two lamps, each with its own widening cone
        let wide = .55 + b.at.x * .13;
        let left = (b.at.y - .85) / wide;
        let right = (b.at.y + .85) / wide;
        let cones = (exp(-left * left) + exp(-right * right)) * rise(AHEAD.y, AHEAD.y * .6, abs(b.at.y));
        light = vec3f(1., .86, .62) * .85 * cones * rise(0., 3., b.at.x) * exp(-b.at.x * .13) * rise(AHEAD.x, 9., b.at.x);
    }
    return vec4f(light * road * frame.night * (1. - thickness(b.spot)), 0.);
}

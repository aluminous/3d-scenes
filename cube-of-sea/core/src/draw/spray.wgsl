// Spray: drops stretched along their path, and soft puffs of mist.

struct Drop {
    @builtin(position) at: vec4f,
    @location(0) on: vec2f,
    @location(1) @interpolate(flat, either) alpha: f32,
    @location(2) @interpolate(flat, either) soft: u32,
    @location(3) @interpolate(flat, either) side: vec3f,
    @location(4) @interpolate(flat, either) along: vec3f,
    @location(5) @interpolate(flat, either) toward: vec3f,
}

/// place: position and size. speed: velocity and opacity, which is above 1 for a drop
@vertex
fn spray_mesh(@builtin(vertex_index) i: u32, @location(0) place: vec4f, @location(1) speed: vec4f) -> Drop {
    let c = vec2f(f32(i & 1), f32(i >> 1)) * 2.0 - 1.0;
    let p = place.xyz + speed.xyz * frame.ahead;
    let v = normalize(frame.eye - p);
    let soft = speed.w <= 1.0;
    let fast = length(speed.xyz);
    var along = select(speed.xyz / fast, vec3f(0.0, 1.0, 0.0), soft || fast < 0.05);
    along = normalize(along - v * dot(along, v) + vec3f(1e-4, 0.0, 0.0));
    let side = cross(along, v);
    let r = max(place.w, 0.00055 * distance(frame.eye, p)); // never thinner than about a pixel
    let corner = p + side * c.x * r + along * c.y * (r + select(fast * 0.010, 0.0, soft));
    return Drop(frame.view * vec4f(corner, 1.0), c, min(speed.w, 1.0) * min(1.0, place.w / r), u32(soft), side, along, v);
}

@fragment
fn spray(in: Drop) -> @location(0) vec4f {
    let near = ramp(0.45, 0.18, length(vec2f(dpdx(in.on.x), dpdy(in.on.x)))); // from 2 to 5 pixels in radius
    let d = dot(in.on, in.on);
    if d > 1.0 {
        discard;
    }
    let c = frame.sunlight * 0.42 + frame.sky_up * 0.75;
    if in.soft == 1 {
        return vec4f(c, 1.0) * (1.0 - d) * (1.0 - d) * in.alpha;
    }
    // Far off a drop is a white speck. Close by it is clear, with a bright rim, a spark of sun on top and the sunlight
    // that it gathers on the far side
    let up = sqrt(max(1.0 - d, 0.0));
    let n = in.side * in.on.x + in.along * in.on.y + in.toward * up;
    let spark = 3.0 * pow(max(dot(n, normalize(in.toward + frame.sun)), 0.0), 40.0) + 0.7 * pow(max(0.2 - dot(n, frame.sun), 0.0), 2.0);
    let a = ramp(1.0, mix(0.45, 0.8, near), d);
    let clear = a * (0.20 + 0.65 * ramp(0.1, 0.8, 1.0 - up));
    let glass = vec4f(frame.sky_up * 1.25 * clear + frame.sunlight * spark * a, saturate(clear + spark * a));
    return mix(vec4f(c, 1.0) * a * 0.92, glass, near) * in.alpha;
}

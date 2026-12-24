// Rain and snow close to the camera: slips of light in a box that moves along. Laid over the picture at the very end, so that
// blending the frames never smears them.

struct Drop {
    @builtin(position) pixel: vec4f,
    @location(0) at: vec2f,     // on the slip, -1 to 1
    @location(1) shown: f32,
    @location(2) p: vec3f,
}

const RAIN_BOX = vec3f(32.0, 22.0, 32.0);

@vertex
fn rain_drop(@builtin(vertex_index) vertex: u32) -> Drop {
    let k = vertex % 6u;
    let corner = vec2f(f32(k == 1u || k == 2u || k == 4u), f32(k == 2u || k == 4u || k == 5u));
    let i = f32(vertex / 6u);
    let s = vec3f(rand1(i * 0.731 + 1.0), rand1(i * 0.377 + 7.0), rand1(i * 0.913 + 3.0));
    let flakes = frame.snowing > 0.5;
    let time = wrap(frame.time, 4000.0);
    let speed = select(15.0 + s.x * 6.0, 1.3 + s.y * 0.8, flakes);
    let fall = vec3f(frame.rain_wind.x, -speed, frame.rain_wind.y);
    var p = s * RAIN_BOX * 7.3 + vec3f(frame.rain_shift.x, -speed * time, frame.rain_shift.y);
    if flakes {
        p += vec3f(sin(time * 0.9 + i), 0.0, cos(time * 0.7 + i * 1.7)) * 0.5;
    }
    p -= frame.camera;
    p = p - RAIN_BOX * floor(p / RAIN_BOX) - RAIN_BOX * 0.5;

    let seen_fall = normalize(fall - frame.velocity * select(0.35, 0.12, flakes));
    let v = normalize(p);
    let across = normalize(cross(seen_fall, v));
    let size = length(p);
    if flakes {
        let width = 0.022 + 0.02 * s.x;
        p += normalize(cross(v, across)) * (corner.y - 0.5) * 0.035 * 1.2 + across * (corner.x - 0.5) * width * 2.0;
    } else {
        let width = 0.003 + 0.0008 * size;
        p += seen_fall * (corner.y - 0.5) * (0.55 + s.z * 0.6) + across * (corner.x - 0.5) * width * 2.0;
    }
    let shown = ease(17.0, 9.0, length(p)) * ease(0.5, 1.6, length(p));
    return Drop(frame.view * vec4f(p, 1.0), corner * 2.0 - 1.0, shown, p);
}

@fragment
fn paint_drop(in: Drop) -> @location(0) vec4f {
    // in.pixel.w is 1 / distance
    if 1.0 / in.pixel.w > seen_at(in.pixel.xy / frame.size) || city_height(in.p.xz) > in.p.y + frame.camera.y + 0.5 {
        discard;
    }
    var a = (1.0 - abs(in.at.x)) * ease(1.0, 0.2, abs(in.at.y)) * 0.15;
    if frame.snowing > 0.5 {
        a = ease(1.0, 0.2, length(in.at)) * 0.9;
    }
    return vec4f(frame.rain_color * a * in.shown, a * in.shown * 0.4);
}

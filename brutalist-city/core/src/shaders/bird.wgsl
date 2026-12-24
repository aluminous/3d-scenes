// A flock of birds that circles over the street, two triangles to each.

struct Bird {
    @invariant @builtin(position) pixel: vec4f,
}

@vertex
fn bird_wing(@builtin(vertex_index) vertex: u32) -> Bird {
    let i = f32(vertex / 6u);
    let k = vertex % 6u;
    let time = frame.time;
    let a = time * (0.16 + 0.05 * rand1(i + 3.0)) + i * 0.21 + rand1(i) * 1.4;
    let r = 26.0 + 22.0 * rand1(i + 9.0);
    let middle = vec3f(cos(a) * r, sin(time * 0.3 + i) * 3.0 + rand1(i + 5.0) * 12.0, sin(a) * r * 1.3);
    let ahead = normalize(vec3f(-sin(a), 0.0, cos(a) * 1.3));
    let right = normalize(cross(ahead, vec3f(0.0, 1.0, 0.0)));
    let flap = sin(time * (7.0 + 3.0 * rand1(i + 1.0)) + i * 2.0) * ease(-0.3, 0.4, sin(time * 0.5 + i));
    var p = ahead * 0.34;
    if k % 3u == 1u {
        p = -ahead * 0.26;
    } else if k % 3u == 2u {
        p = right * select(-0.85, 0.85, k < 3u) - ahead * 0.18 + vec3f(0.0, flap * 0.5 + 0.08, 0.0);
    }
    return Bird(frame.view * vec4f(p * 0.75 + middle + frame.birds, 1.0));
}

@fragment
fn paint_bird() -> Paint {
    return Paint(vec4f(0.1, 0.1, 0.11, 1.0), vec4f(0.0, 0.0, 0.9, PLAIN), vec4f(0.0, 0.0, 0.0, 1.0));
}

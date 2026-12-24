// Finds the tufts of grass that can be seen. One may grow in every cell of a grid on the ground, always the same one. Far away
// only some of them are drawn, with wider blades, so that the lawn looks as dense as close by.

struct Tuft {
    foot: vec3f,    // from the camera
    tall: f32,      // meters
    color: u32,     // of the lawn there, square roots
    up: u32,        // which way the lawn faces
    wide: f32,      // half a blade at its foot, in meters
    seed: f32,
}

/// What the graphics card needs to know to draw them.
struct Call {
    corners: u32,
    tufts: atomic<u32>,
    first_corner: u32,
    first_vertex: i32,
    first_tuft: u32,
}

const CELL = 0.125;
const MOST = 16384u;
const SEEN = 22.0;          // as in grass.rs

@group(1) @binding(0) var lawn_color: texture_2d<f32>;  // see lawn_map.wgsl
@group(1) @binding(1) var lawn_height: texture_2d<f32>;
@group(1) @binding(30) var<storage, read_write> tufts: array<Tuft>;
@group(1) @binding(31) var<storage, read_write> call: Call;
@group(1) @binding(32) var<uniform> squares: array<vec4f, 576>; // corner of each, then the number of its first cell

fn height_at(place: vec2f) -> f32 {
    return textureSampleLevel(lawn_height, clamped, place, 0.0).r;
}

@compute @workgroup_size(16, 16)
fn list_tufts(@builtin(workgroup_id) number: vec3u, @builtin(local_invocation_id) id: vec3u) {
    let square = squares[number.x];
    let cell = square.zw + vec2f(id.xy);
    let own = rand22(cell);
    let more = rand22(cell.yx + 71.0);
    let at = square.xy + (vec2f(id.xy) + own) * CELL;

    let away = length(vec3f(at.x, frame.map.w, at.y));
    let share = min(1.0, pow(3.0 / away, 1.3)) * frame.lawns.w;
    // it grows out of the ground when it gets its turn
    let grown = ease(0.0, 0.3, 1.0 - more.x / max(share, 1e-4)) * ease(SEEN, SEEN * 0.6, away) * (1.0 - 0.7 * frame.snow);
    if grown < 0.05 {
        return;
    }
    let place = (at - frame.lawns.xy) / frame.lawns.z + 0.5;
    let color = textureSampleLevel(lawn_color, clamped, place, 0.0);
    if color.a < 0.7 {
        return;
    }
    let foot = vec3f(at.x, height_at(place) - frame.map.w, at.y);
    let clip = frame.steady_view * vec4f(foot, 1.0);
    if clip.w < 0.2 || any(abs(clip.xy) > vec2f(clip.w + 0.25)) {
        return;
    }

    let next = atomicAdd(&call.tufts, 1u);
    if next >= MOST {
        atomicSub(&call.tufts, 1u);
        return;
    }
    const STEP = 0.25;
    let side = vec2f(STEP / frame.lawns.z, 0.0);
    let slope = vec2f(height_at(place - side) - height_at(place + side), height_at(place - side.yx) - height_at(place + side.yx));
    let up = normalize(vec3f(slope.x, 2.0 * STEP, slope.y));
    let lush = 0.65 + 0.7 * noise(cell / 14.0).x;
    let tall = (0.05 + 0.045 * more.y) * lush * grown;
    tufts[next] = Tuft(foot, tall, pack4x8unorm(vec4f(color.rgb, 1.0)), pack4x8snorm(vec4f(up, 0.0)), 0.0032 / share, own.x);
}

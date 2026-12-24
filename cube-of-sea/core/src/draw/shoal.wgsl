// A shoal of small fish. They stream round the middle of the block, one behind the other and side by side, and part
// wherever something bigger comes through. They live here: every frame moves them on, right where they are drawn from.

/// One of them, as swimmer() in things.wgsl reads it.
struct Fish {
    nose: vec4f, // and where the tail is in its stroke
    neck: vec4f, // and how far the tail swings
    hip: vec4f,  // and how fast it swims, which matters only here
    tail: vec4f, // and how it is painted
    back: vec4f, // which way that faces, and how long the fish is
}
struct Moment {
    phases: vec4f, // of the swings that make up the path, as angles
    rates: vec4f,  // and radians a second
    threats: array<vec4f, 16>, // where something big is, and from how far away it is felt
    span: f32,  // seconds to move on
    size: f32,  // of a fish
    floor: f32, // the lowest that they go
}
@group(0) @binding(0) var<uniform> now: Moment;
@group(0) @binding(1) var<storage, read_write> shoal: array<Fish>;

const LONG = 11.0; // seconds from the first to the last
const WIDE = 0.95;

/// Where the head of the shoal was so many seconds ago.
fn path(ago: f32) -> vec3f {
    let a = now.phases - now.rates * ago;
    return vec3f(0.3 + 2.5 * sin(a.x) + 0.5 * sin(a.y), -3.0 + 0.7 * sin(a.z), 0.3 + 2.5 * cos(a.x) + 0.5 * sin(a.w));
}
/// The place of a fish in the shoal: spot is how far back, and how far out and to which side.
fn place(spot: vec3f, ago: f32) -> vec3f {
    let t = LONG * spot.x + ago;
    let p = path(t);
    let way = normalize(path(t - 0.2) - p);
    let side = normalize(vec3f(-way.z, 0.0, way.x));
    let a = 6.2832 * spot.z + 0.5 * LONG * spot.x + now.phases.x - now.rates.x * ago; // the shoal also turns around its path
    let r = WIDE * sqrt(4.0 * spot.x * (1.0 - spot.x) * spot.y);
    return p + r * (cos(a) * side + 0.6 * sin(a) * cross(side, way));
}

/// The same three numbers for the same fish every time.
fn random(i: u32) -> vec3f {
    let h = (i + 1) * vec3u(1597334673, 3812015801, 2798796415);
    return vec3f(((h ^ (h >> vec3u(15))) * 2246822519) >> vec3u(16)) / 65535.0;
}

@compute @workgroup_size(64)
fn swim(@builtin(global_invocation_id) id: vec3u) {
    let i = f32(id.x);
    let dice = random(id.x); // for whatever tells them apart
    let spot = fract(i * vec3f(0.8191725, 0.6710436, 0.5497005) + 0.09 * dice); // spread evenly, but in no order that shows
    let here = place(spot, 0.0);
    let flow = 10.0 * (place(spot, -0.1) - here);
    let goal = here + 0.11 * sin(vec3f(5.0, 3.0, 4.0) * now.phases.xyz + 6.2832 * dice);
    let size = now.size * (0.8 + 0.4 * dice.x);
    let link = size / 3.0;

    let old = shoal[id.x];
    if !(dot(old.back.xyz, old.back.xyz) > 0.5 && all(abs(old.nose.xyz) < vec3f(12.0))) { // a new one
        let way = normalize(flow);
        shoal[id.x] = Fish(vec4f(goal, 6.2832 * dice.y), vec4f(goal - way * link, 0.0), vec4f(goal - 2.0 * way * link, length(flow)), vec4f(goal - 3.0 * way * link, 8.0), vec4f(0.0, 1.0, 0.0, size));
        return;
    }

    // Where to?
    let p = old.nose.xyz;
    var want = flow + 1.5 * (goal - p);
    want *= min(1.0, 1.5 / max(length(want), 0.01));
    var fear = 0.0;
    for (var k = 0; k < 16; k++) {
        let off = p - now.threats[k].xyz;
        let l = max(length(off), 0.01);
        let near = saturate(1.0 - l / max(now.threats[k].w, 0.01));
        want += off / l * near * 5.0;
        fear = max(fear, near);
    }
    want += 6.0 * (clamp(p, vec3f(-4.75, now.floor, -4.75), vec3f(4.75, -0.6, 4.75)) - p);
    let v = normalize(p - old.neck.xyz) * old.hip.w;
    let next = mix(v, want, 1.0 - exp(-now.span * (2.5 + 9.0 * fear)));
    let speed = length(next);

    // The rest of the body follows its nose, like a rope
    let nose = p + next * now.span;
    let body = normalize(nose - old.neck.xyz);
    let neck = nose - link * body;
    let hip = neck + link * normalize(old.hip.xyz - neck);
    let tail = hip + link * normalize(old.tail.xyz - hip);
    // It leans into its turns
    let lean = vec3f(0.0, 1.0, 0.0) + 0.12 * (next - v) / max(now.span, 0.004);
    let back = mix(old.back.xyz - body * dot(old.back.xyz, body), lean - body * dot(lean, body), 1.0 - exp(-6.0 * now.span));
    let stroke = old.nose.w + now.span * (9.0 + 25.0 * speed);

    shoal[id.x].nose = vec4f(nose, stroke - 6.2832 * floor(stroke / 6.2832));
    shoal[id.x].neck = vec4f(neck, size * min(0.05 + 0.05 * speed, 0.12));
    shoal[id.x].hip = vec4f(hip, speed);
    shoal[id.x].tail = vec4f(tail, 8.0);
    shoal[id.x].back = vec4f(normalize(back), size);
}

// What lies around in the maze (`things.rs`), and the shadows it throws on the tiles. `toys.wgsl` draws it.

struct Thing {
    // where its middle is, and how large it is
    at: vec4f,
    // how it is turned
    turn: vec4f,
    // half of its size: to the side, up and ahead. w: what its shadow looks like: 0 round, 1 with a hole, 2 a box, 3 none
    size: vec4f,
    // its colours. w: 1 for steel, 0 for plastic
    skins: array<vec4f, 4>,
}
// `count`: how many there are, and how many of them throw shadows
struct Things { count: vec4f, all: array<Thing, THINGS> }
@group(0) @binding(14) var<uniform> things: Things;

fn turned(v: vec3f, q: vec4f) -> vec3f {
    let t = 2.0 * cross(q.xyz, v);
    return v + q.w * t + cross(q.xyz, t);
}

// How far a place is from the edge of a thing, seen from above; less than 0 within it. `way`: from its middle.
fn beside(which: i32, way: vec2f) -> f32 {
    let size = things.all[which].size;
    if (size.w < 0.5) { return length(way) - 0.5 * (size.x + size.z); }
    if (size.w < 1.5) { return abs(length(way) - size.x * 0.73) - size.x * 0.27; }
    let q = things.all[which].turn;
    let cos_ = q.w * q.w - q.y * q.y;
    let sin_ = 2.0 * q.y * q.w;
    let own = abs(vec2f(cos_ * way.x - sin_ * way.y, sin_ * way.x + cos_ * way.y)) / max(q.w * q.w + q.y * q.y, 1e-6);
    let off = own - size.xz;
    return length(max(off, vec2f(0.0))) + min(max(off.x, off.y), 0.0);
}
// How much of the light from all around still gets to `p` where things are above it.
fn under_things(p: vec3f) -> f32 {
    var left = 1.0;
    for (var i = 0; i < i32(things.count.y); i++) {
        let way = p - things.all[i].at.xyz;
        let size = things.all[i].size;
        let gap = max(-way.y - size.y, 0.0);
        let reach = max(size.x, size.z) + 1.0 + gap;
        if (size.w > 2.5 || way.y > size.y || gap > 14.0 || dot(way.xz, way.xz) > reach * reach) { continue; }
        // the higher it is, the softer and fainter
        let soft = 0.3 + 0.8 * gap;
        let narrow = min(size.x, size.z);
        left *= 1.0 - 0.75 * (1.0 - smoothstep(-soft, soft, beside(i, way.xz))) * narrow / (narrow + gap);
    }
    return left;
}
// How much of the sun they leave for `p`.
fn past_things(p: vec3f) -> f32 {
    var left = 1.0;
    for (var i = 0; i < i32(things.count.y); i++) {
        let at = things.all[i].at.xyz;
        let far = (at.y - p.y) / max(view.sun.y, 0.05);
        if (things.all[i].size.w > 2.5 || far < 0.0) { continue; }
        left *= smoothstep(-0.12, 0.12 + 0.02 * far, beside(i, (p + view.sun.xyz * far - at).xz));
    }
    return left;
}

// Takes the last grain out of the light on a sheet of tiles, without letting it run over the sheet's edge, and puts what comes by way
// of the water to it. `counts.w` of the job: how far apart the places are where light has been measured, in 256ths of a tile.

struct Job { corner: vec4f, known: vec4f, sun: vec4f, sun_under: vec4f, sunlight: vec4f, counts: vec4u }

@group(0) @binding(0) var<storage, read> samples: array<vec4u>;
@group(0) @binding(1) var<uniform> job: Job;
@group(0) @binding(2) var raw: texture_2d<f32>;
@group(0) @binding(3) var shimmer: texture_2d<f32>;
@group(0) @binding(4) var once: texture_storage_2d<rgba16float, write>;
@group(0) @binding(5) var light: texture_storage_2d_array<rgba16float, write>;
@group(0) @binding(6) var way_a: texture_2d<f32>;
@group(0) @binding(7) var way_b: texture_2d<f32>;
@group(0) @binding(8) var path: texture_storage_2d_array<rgba16float, write>;

// What is around a pixel, as far as it belongs to the same sheet.
fn around(at: vec2i, beside: u32) -> vec4f {
    let has = vec4f(f32(beside & 1u), f32((beside >> 1u) & 1u), f32((beside >> 2u) & 1u), f32((beside >> 3u) & 1u));
    // Along an edge only what lies along it counts: the sheet beyond does the same, and so both have the same light there.
    let both = vec2f(has.x * has.y, has.z * has.w);
    var sum = vec4f(0.0);
    var any_ = vec4f(0.0);
    for (var k = 0; k < 9; k++) {
        let o = vec2i(k % 3, k / 3) - 1;
        let there = select(select(1.0, has.x, o.x < 0), has.y, o.x > 0) * select(select(1.0, has.z, o.y < 0), has.w, o.y > 0);
        if (there == 0.0) { continue; }
        let l = textureLoad(raw, at + o, 0);
        let w = select(0.5 * both.x, 1.0, o.x == 0) * select(0.5 * both.y, 1.0, o.y == 0);
        sum += vec4f(l.xyz * l.w, l.w) * w;
        any_ += vec4f(l.xyz * l.w, l.w);
    }
    if (sum.w > 0.0) { return vec4f(sum.xyz / sum.w, 1.0); }
    if (any_.w > 0.0) { return vec4f(any_.xyz / any_.w, 1.0); }
    return vec4f(0.0);
}

@compute @workgroup_size(64)
fn smooth_out(@builtin(global_invocation_id) id: vec3u) {
    let i = job.counts.x + id.x;
    if (i >= job.counts.y) { return; }
    let s = samples[i];
    let at = vec2i(vec2u((s.y >> 16u) & 255u, s.y >> 24u));
    textureStore(once, at, around(at, s.z >> 24u));
}

// For either of the two nets of light: 1, or less where the place it is taken from jumps between a pixel and those beside it, as it
// belongs to different lights there. In between it would be squeezed together to a bundle of lines.
fn steady(at: vec2i, beside: u32) -> vec2f {
    let a = textureLoad(way_a, at, 0).xy;
    let b = textureLoad(way_b, at, 0).xy;
    var jump = vec2f(0.0);
    for (var k = 0u; k < 4u; k++) {
        if (((beside >> k) & 1u) == 0u) { continue; }
        let step = i32(k & 1u) * 2 - 1;
        let there = at + select(vec2i(step, 0), vec2i(0, step), k > 1u);
        jump = max(jump, vec2f(distance(a, textureLoad(way_a, there, 0).xy), distance(b, textureLoad(way_b, there, 0).xy)));
    }
    let spacing = f32(job.counts.w) / 256.0;
    return 1.0 - smoothstep(vec2f(3.0), vec2f(5.0), jump / spacing);
}

@compute @workgroup_size(64)
fn finish(@builtin(global_invocation_id) id: vec3u) {
    let i = job.counts.x + id.x;
    if (i >= job.counts.y) { return; }
    let s = samples[i];
    let at = vec2i(vec2u((s.y >> 16u) & 255u, s.y >> 24u));
    let still = around(at, s.z >> 24u).xyz;
    let moves = textureLoad(shimmer, at, 0);
    let whole = still + moves.xyz;
    let bright = vec3f(0.3, 0.6, 0.1);
    let a = textureLoad(way_a, at, 0);
    let b = textureLoad(way_b, at, 0);
    let by = vec2f(1.0 - b.w, b.w) * steady(at, s.z >> 24u);
    let nets = by.x + by.y;
    let layer = i32(job.corner.w);
    textureStore(light, at, layer, vec4f(whole, moves.w * nets * dot(moves.xyz, bright) / max(dot(whole, bright), 1e-6)));
    textureStore(path, at, layer * 2, a);
    textureStore(path, at, layer * 2 + 1, vec4f(b.xyz, by.y / max(nets, 1e-6)));
}

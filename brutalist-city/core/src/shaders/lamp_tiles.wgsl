// Finds out which lamps matter to which tile of the picture.

@group(1) @binding(22) var<storage, read_write> found_lamps: array<u32>;

var<workgroup> farthest: atomic<u32>;
var<workgroup> found: array<atomic<u32>, LAMP_WORDS>;

/// One side of the pyramid that begins at the camera and ends with the tile. It faces inward.
fn side(a: vec3f, b: vec3f, middle: vec3f) -> vec3f {
    let n = normalize(cross(a, b));
    return select(-n, n, dot(n, middle) > 0.0);
}

/// 64 share the work of a tile.
@compute @workgroup_size(8, 8)
fn find_lamps(
    @builtin(workgroup_id) tile: vec3u,
    @builtin(num_workgroups) tiles: vec3u,
    @builtin(local_invocation_id) part: vec3u,
    @builtin(local_invocation_index) me: u32,
) {
    let corner = vec2i(tile.xy) * LAMP_TILE + vec2i(part.xy) * 4;
    let last = vec2i(frame.size) - 1;
    var depth = 0.0;
    for (var i = 0; i < 16; i++) {
        depth = max(depth, textureLoad(depth_map, min(corner + vec2i(i & 3, i >> 2u), last), 0));
    }
    atomicMax(&farthest, bitcast<u32>(depth)); // from 0 to 1 numbers are in the same order as their bits
    workgroupBarrier();

    let end = meters(bitcast<f32>(atomicLoad(&farthest)));
    let low = vec2f(tile.xy) * f32(LAMP_TILE) / frame.size;
    let high = vec2f(tile.xy + 1u) * f32(LAMP_TILE) / frame.size;
    let a = position_at(low, 1.0);
    let b = position_at(vec2f(high.x, low.y), 1.0);
    let c = position_at(high, 1.0);
    let d = position_at(vec2f(low.x, high.y), 1.0);
    let sides = mat4x3f(side(a, b, c + d), side(b, c, d + a), side(c, d, a + b), side(d, a, b + c));
    for (var i = me; i < u32(frame.lamps); i += 64u) {
        let lamp = lamps[i * 2u];
        let reach = lamp.w * select(1.0, 1.25, lamps[i * 2u + 1u].w > HEADLIGHTS);
        let away = (frame.steady_view * vec4f(lamp.xyz, 1.0)).w;
        if away > -reach && away < end + reach && all(lamp.xyz * sides > vec4f(-reach)) {
            atomicOr(&found[i / 32u], 1u << (i % 32u));
        }
    }
    workgroupBarrier();
    if me < LAMP_WORDS {
        found_lamps[(tile.y * tiles.x + tile.x) * LAMP_WORDS + me] = atomicLoad(&found[me]);
    }
}

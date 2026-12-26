// Fills the tiles of hidden.wgsl from the depth that has been drawn so far. Everyone works alone: nothing is shared within a group.

@group(1) @binding(30) var<storage, read_write> farthest: array<f32>;

/// One small tile each.
@compute @workgroup_size(8, 8)
fn find_farthest(@builtin(global_invocation_id) tile: vec3u) {
    if any(tile.xy >= tiles(SMALL)) {
        return;
    }
    let last = vec2u(frame.size) - 1u;
    var depth = 0.0;
    for (var i = 0u; i < SMALL * SMALL; i++) {
        depth = max(depth, textureLoad(depth_map, min(tile.xy * SMALL + vec2u(i % SMALL, i / SMALL), last), 0));
    }
    farthest[number_of_tile(tile.xy, SMALL)] = depth;
}

/// One large tile each, from its 16 small ones.
@compute @workgroup_size(8, 8)
fn gather_farthest(@builtin(global_invocation_id) tile: vec3u) {
    if any(tile.xy >= tiles(LARGE)) {
        return;
    }
    let last = tiles(SMALL) - 1u;
    var depth = 0.0;
    for (var i = 0u; i < 16u; i++) {
        depth = max(depth, farthest[number_of_tile(min(tile.xy * 4u + vec2u(i % 4u, i / 4u), last), SMALL)]);
    }
    farthest[number_of_tile(tile.xy, LARGE)] = depth;
}

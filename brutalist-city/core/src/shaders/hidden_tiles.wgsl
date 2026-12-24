// Fills the tiles of hidden.wgsl from the depth that has been drawn so far.

@group(1) @binding(30) var<storage, read_write> farthest: array<f32>;

var<workgroup> parts: array<atomic<u32>, 16>;

/// 64 share the work of a large tile, which has 16 small ones.
@compute @workgroup_size(8, 8)
fn find_farthest(
    @builtin(workgroup_id) tile: vec3u,
    @builtin(local_invocation_id) at: vec3u,
    @builtin(local_invocation_index) me: u32,
) {
    let corner = tile.xy * LARGE + at.xy * 4u;
    let last = vec2u(frame.size) - 1u;
    var depth = 0.0;
    for (var i = 0u; i < 16u; i++) {
        depth = max(depth, textureLoad(depth_map, min(corner + vec2u(i & 3u, i >> 2u), last), 0));
    }
    atomicMax(&parts[at.y / 2u * 4u + at.x / 2u], bitcast<u32>(depth)); // from 0 to 1 numbers are in the same order as their bits
    workgroupBarrier();

    let small = tile.xy * 4u + vec2u(me & 3u, me >> 2u);
    if me < 16u && all(small < tiles(SMALL)) {
        farthest[number_of_tile(small, SMALL)] = bitcast<f32>(atomicLoad(&parts[me]));
    }
    if me == 0u {
        var most = 0u;
        for (var i = 0u; i < 16u; i++) {
            most = max(most, atomicLoad(&parts[i]));
        }
        farthest[number_of_tile(tile.xy, LARGE)] = bitcast<f32>(most);
    }
}

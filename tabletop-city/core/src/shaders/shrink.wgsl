// The next smaller version of a picture, or of a stack of them. FORMAT is put in by `Gpu::shrink`.

@group(0) @binding(0) var from_level: texture_2d_array<f32>;
@group(0) @binding(1) var to_level: texture_storage_2d_array<FORMAT, write>;

@compute @workgroup_size(8, 8, 1)
fn cs(@builtin(global_invocation_id) id: vec3u) {
    if any(id.xy >= textureDimensions(to_level)) {
        return;
    }
    let last = textureDimensions(from_level) - 1u;
    let a = min(id.xy * 2u, last);
    let b = min(id.xy * 2u + 1u, last);
    let sum = textureLoad(from_level, a, id.z, 0) + textureLoad(from_level, vec2u(b.x, a.y), id.z, 0)
        + textureLoad(from_level, vec2u(a.x, b.y), id.z, 0) + textureLoad(from_level, b, id.z, 0);
    textureStore(to_level, id.xy, id.z, sum * .25);
}

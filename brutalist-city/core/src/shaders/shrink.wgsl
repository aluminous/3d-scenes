// The next smaller version of a texture: each texel is the average of four.

@group(0) @binding(0) var larger: texture_2d<f32>;
@group(0) @binding(1) var between: sampler;

@fragment
fn shrink(in: Sheet) -> @location(0) vec4f {
    return textureSampleLevel(larger, between, in.uv, 0.0);
}

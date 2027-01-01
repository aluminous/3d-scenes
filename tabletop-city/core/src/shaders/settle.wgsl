// Smooths what rays have just found, each tile by itself, and puts it where it is looked up: see baked.rs.

struct Tile {
    at: u32,
    size: u32,
    place: array<f32, 3>,
    across: array<f32, 3>,
    up: array<f32, 3>,
}
@group(0) @binding(0) var fresh: texture_2d<f32>;
@group(0) @binding(1) var<storage, read> tiles: array<Tile>;

struct Texel {
    @builtin(position) clip: vec4f,
    // texels in two corners of the tile
    @location(0) @interpolate(flat) first: vec2i,
    @location(1) @interpolate(flat) last: vec2i,
}
@vertex
fn vs_tile(@builtin(vertex_index) i: u32, @builtin(instance_index) number: u32) -> Texel {
    let at = vec2f(f32(tiles[number].at & 0xffffu), f32(tiles[number].at >> 16u));
    let size = vec2f(f32(tiles[number].size & 0x7fffu), f32(tiles[number].size >> 16u));
    let k = vec2f(f32(i == 1u || i == 2u || i == 4u), f32(i == 2u || i == 4u || i == 5u));
    let p = (at + k * size) / vec2f(textureDimensions(fresh));
    return Texel(vec4f(p.x * 2. - 1., 1. - p.y * 2., .5, 1.), vec2i(at), vec2i(at + size) - 1);
}

// Square roots of the light, and whether anything is known. Few windows are lit, so that not every texel has found its share of
// them: those are smoothed the most.
@fragment
fn fs(t: Texel) -> @location(0) vec4f {
    let here = vec2i(t.clip.xy);
    var sum = vec3f(0.);
    var weights = vec3f(0.);
    for (var y = -3; y <= 3; y++) {
        for (var x = -3; x <= 3; x++) {
            let at = here + vec2i(x, y);
            if any(at < t.first) || any(at > t.last) {
                continue;
            }
            let light = textureLoad(fresh, at, 0);
            let weight = exp(-f32(x * x + y * y) * vec3f(1.1, .4, .16)) * light.a;
            sum += light.rgb * weight;
            weights += weight;
        }
    }
    if weights.r < .01 {
        return vec4f(0.);
    }
    return vec4f(sqrt(saturate(sum / weights)), 1.);
}

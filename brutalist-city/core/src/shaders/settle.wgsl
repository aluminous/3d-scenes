// Smooths what rays have just found for a stretch, each face by itself, and puts it where it is looked up: see render/baked.rs.

struct Tile {
    at: u32,    // its first texel, and how many there are across and up: two numbers of 16 bits each
    size: u32,
    face: u32,
}

@group(0) @binding(0) var fresh: texture_2d<f32>;
@group(0) @binding(1) var<storage, read> tiles: array<Tile>;

struct Texel {
    @builtin(position) clip: vec4f,
    @location(0) @interpolate(flat, either) first: vec2i,   // texels at two corners of the tile
    @location(1) @interpolate(flat, either) last: vec2i,
}

@vertex
fn tile(@builtin(vertex_index) vertex: u32, @builtin(instance_index) number: u32) -> Texel {
    let tile = tiles[number];
    let at = vec2f(f32(tile.at & 0xffffu), f32(tile.at >> 16u));
    let size = vec2f(f32(tile.size & 0xffffu), f32(tile.size >> 16u));
    let k = array(vec2f(0.0, 0.0), vec2f(1.0, 0.0), vec2f(1.0, 1.0), vec2f(0.0, 0.0), vec2f(1.0, 1.0), vec2f(0.0, 1.0))[vertex];
    let p = (at + k * size) / vec2f(textureDimensions(fresh));
    return Texel(vec4f(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.5, 1.0), vec2i(at), vec2i(at + size) - 1);
}

/// Square roots of the light of the sky, of what the sun shines on, four times as bright, and of windows. There are few windows,
/// so that not every texel has found its share of them: those are smoothed the most.
@fragment
fn settle(t: Texel) -> @location(0) vec4f {
    let here = vec2i(t.clip.xy);
    var sum = vec3f(0.0);
    var weights = vec3f(0.0);
    for (var y = -3; y <= 3; y++) {
        for (var x = -3; x <= 3; x++) {
            let at = here + vec2i(x, y);
            if any(at < t.first) || any(at > t.last) {
                continue;
            }
            let weight = exp(-f32(x * x + y * y) * vec3f(1.1, 0.4, 0.16));
            sum += weight * textureLoad(fresh, at, 0).rgb;
            weights += weight;
        }
    }
    return vec4f(sqrt(saturate(sum / weights)), 1.0);
}

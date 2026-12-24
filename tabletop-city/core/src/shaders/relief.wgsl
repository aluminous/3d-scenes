// The relief of a layer from its heights: slope across and up, height, and how open it lies to the light.

@group(0) @binding(0) var finish: texture_2d_array<f32>;
@group(0) @binding(1) var tiled: sampler;

struct Tile {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
    @location(1) @interpolate(flat) layer: u32,
}
@vertex
fn vs(@builtin(vertex_index) i: u32, @builtin(instance_index) layer: u32) -> Tile {
    let uv = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.;
    return Tile(vec4f(uv * 2. - 1., 0., 1.) * vec4f(1., -1., 1., 1.), uv, layer);
}
@fragment
fn fs(tile: Tile) -> @location(0) vec4f {
    let at = tile.uv;
    let layer = tile.layer;
    let e = 1. / f32(textureDimensions(finish).x);
    let h = textureSampleLevel(finish, tiled, at, layer, 0.).a;
    let right = textureSampleLevel(finish, tiled, at + vec2f(e, 0.), layer, 0.).a;
    let left = textureSampleLevel(finish, tiled, at - vec2f(e, 0.), layer, 0.).a;
    let above = textureSampleLevel(finish, tiled, at + vec2f(0., e), layer, 0.).a;
    let below = textureSampleLevel(finish, tiled, at - vec2f(0., e), layer, 0.).a;
    let slope = clamp(vec2f(right - left, above - below) * -1.3, vec2f(-1.), vec2f(1.));
    var hidden = 0.;
    for (var i = 0; i < 24; i++) {
        let a = f32(i) * 2.4;
        let r = .004 + .0019 * f32(i);
        let there = textureSampleLevel(finish, tiled, at + r * vec2f(cos(a), sin(a)), layer, 0.).a;
        hidden += saturate((there - h) * 1.6);
    }
    return vec4f(slope * .5 + .5, h, 1. - hidden / 24. * .9);
}

// What surfaces need to know of a corner where light has been baked, see baked.rs: also where that lies.

struct Point {
    @builtin(position) clip: vec4f,
    @location(0) spot: vec3f,
    @location(1) normal: vec3f,
    // walls: bays and floors, streets: metres
    @location(2) uv: vec2f,
    // texture layer, number of the building or half the width of a street (-1 for people and dogs), kind of surface, flag
    @location(3) @interpolate(flat) mat: vec4f,
    @location(4) col: vec4f,
    // where in the picture of baked light: from 0 to 1, its pages one below the other. Or, if the third is 1, where in the map of
    // open country
    @location(5) tile: vec3f,
}
const NO_TILE = vec3f(1., 1., 0.);
fn point(p: vec3f, n: vec3f, uv: vec2f, mat: vec4f, col: vec4f) -> Point {
    return Point(to_clip * vec4f(p, 1.), p, n, uv, mat, col, NO_TILE);
}

@vertex
fn vs_still(c: Corner) -> Point {
    return point(c.pos, c.nor.xyz, c.uv, vec4f(c.mat), c.col);
}
// Streets and houses.
@vertex
fn vs_tiled(c: Corner, @location(10) tile: vec2f) -> Point {
    var p = point(c.pos, c.nor.xyz, c.uv, vec4f(c.mat), c.col);
    p.tile = vec3f(tile, 0.);
    return p;
}
@vertex
fn vs_country(c: Corner) -> Point {
    var p = point(c.pos, c.nor.xyz, c.uv, vec4f(c.mat), c.col);
    p.tile = vec3f((c.pos.xz - known.country.xy) * known.country.zw, 1.);
    return p;
}

struct Known {
    // corner of the map of open country, 1 / its size
    country: vec4f,
    // texels of a page, how many pages there are, and how far all this already counts
    page: vec2f,
    pages: f32,
    share: f32,
}
@group(2) @binding(0) var<uniform> known: Known;
@group(2) @binding(1) var baked_light: texture_2d_array<f32>;

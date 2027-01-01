// What surfaces need to know of a corner. See point_baked.wgsl for where light has been baked.

struct Point {
    @builtin(position) clip: vec4f,
    @location(0) spot: vec3f,
    @location(1) normal: vec3f,
    // walls: bays and floors, streets: metres
    @location(2) uv: vec2f,
    // texture layer, number of the building or half the width of a street (-1 for people and dogs), kind of surface, flag
    @location(3) @interpolate(flat) mat: vec4f,
    @location(4) col: vec4f,
}
fn point(p: vec3f, n: vec3f, uv: vec2f, mat: vec4f, col: vec4f) -> Point {
    return Point(to_clip * vec4f(p, 1.), p, n, uv, mat, col);
}

@vertex
fn vs_still(c: Corner) -> Point {
    return point(c.pos, c.nor.xyz, c.uv, vec4f(c.mat), c.col);
}

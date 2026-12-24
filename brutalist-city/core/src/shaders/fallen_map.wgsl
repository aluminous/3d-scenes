// How many petals and leaves lie where, as a map of the city from above.

struct Below {
    @builtin(position) pixel: vec4f,
    @location(0) at: vec2f,     // from the trunk, 1 where nothing lies any more
    @location(1) @interpolate(flat, either) cherry: f32,
}

@vertex
fn below_tree(tree: Tree, @builtin(vertex_index) vertex: u32) -> Below {
    let at = corner_of(vertex);
    let reach = crown_of(tree).x * select(1.3, 2.0, tree.shape.w > 0.5) * f32(loses_any(tree));
    // most of it has gone a little with the wind
    let place = (tree.place.xz + vec2f(0.4, 0.2) + at * reach - frame.map.xy) / frame.map.z * 2.0;
    return Below(vec4f(place.x, -place.y, 0.5, 1.0), at, tree.shape.w);
}

@fragment
fn paint_fallen(in: Below) -> @location(0) vec4f {
    let much = ease(1.0, 0.2, length(in.at));
    return vec4f(much * in.cherry, much * (1.0 - in.cherry), 0.0, 0.0);
}

// Everything that throws shadows, as the sun sees it.

@vertex
fn vs_still(@location(0) pos: vec3f) -> @builtin(position) vec4f {
    return to_clip * vec4f(pos, 1.);
}
@vertex
fn vs_placed(@location(0) pos: vec3f, at: Placed) -> @builtin(position) vec4f {
    return to_clip * vec4f(placed(at, pos), 1.);
}
@vertex
fn vs_tree(@location(0) pos: vec3f, @location(5) number: u32) -> @builtin(position) vec4f {
    return to_clip * vec4f(placed(tree(number), pos), 1.);
}
@vertex
fn vs_leaf(c: Leaf, at: Placed) -> @builtin(position) vec4f {
    return to_clip * vec4f(leaf(c, at), 1.);
}
@vertex
fn vs_thing(c: Corner, at: Thing) -> @builtin(position) vec4f {
    return to_clip * vec4f(thing(at, c.pos, c.mat.w), 1.);
}
@vertex
fn vs_figure(c: Corner, at: Figure) -> @builtin(position) vec4f {
    var normal: vec3f;
    return to_clip * vec4f(figure(c, at, &normal), 1.);
}

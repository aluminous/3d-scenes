// Paints how far everything that moves by itself has come since the picture before: x, y and z in metres. If GONE is set, it paints
// where all that was then, which can be seen again now: alpha is 1 there.

struct Moved {
    @builtin(position) clip: vec4f,
    @location(0) @interpolate(flat) step: vec3f,
}
fn seen_at(p: vec3f, step: vec3f) -> vec4f {
    return to_clip * vec4f(select(p, p - step, GONE), 1.);
}

@vertex
fn vs_placed(c: Corner, at: Placed, @location(9) step: vec3f) -> Moved {
    return Moved(seen_at(placed(at, c.pos), step), step);
}
@vertex
fn vs_thing(c: Corner, at: Thing, @location(9) step: vec3f) -> Moved {
    return Moved(seen_at(thing(at, c.pos, c.mat.w), step), step);
}
@vertex
fn vs_figure(c: Corner, at: Figure, @location(9) step: vec3f) -> Moved {
    var normal: vec3f;
    return Moved(seen_at(figure(c, at, &normal), step), step);
}

@fragment
fn fs(m: Moved) -> @location(0) vec4f {
    if GONE {
        return vec4f(0., 0., 0., 1.);
    }
    return vec4f(m.step, 0.);
}

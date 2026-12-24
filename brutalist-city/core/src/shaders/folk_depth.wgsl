// The shadows of people. Only their outline matters, so there is nothing to paint.

@vertex
fn folk_depth_vertex(c: Corner) -> @builtin(position) vec4f {
    return view * vec4f(place_folk(c, moment_now(c)).position, 1.0);
}

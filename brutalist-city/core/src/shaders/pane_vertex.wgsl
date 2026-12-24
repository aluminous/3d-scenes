// The corners of clear panes, which are drawn once everything behind them has been lit. What they look like is in pane.wgsl.

struct PaneCorner {
    @builtin(position) pixel: vec4f,
    @location(0) p: vec3f,          // relative to the camera
    @location(1) normal: vec3f,
    @location(2) uv: vec2f,
    @location(3) @interpolate(flat, either) light: vec4f,   // indoors from sky (-1 outdoors) and lamps, share shown, distance
    @location(4) @interpolate(flat, either) about: vec3f,   // part, seed, lights
}

@vertex
fn pane_vertex(c: Corner) -> PaneCorner {
    let at = place_thing(c);
    return PaneCorner(
        view * vec4f(at.position, 1.0),
        at.position,
        at.normal,
        c.uv_size.xy,
        vec4f(c.light.xyz, length(c.place.xyz)),
        vec3f(f32(c.what.y), c.shape.y, c.extra.w),
    );
}

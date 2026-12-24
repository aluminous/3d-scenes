// The corners of clear panes, which are drawn once everything behind them has been lit. What they look like is in pane.wgsl.

struct PaneCorner {
    @builtin(position) pixel: vec4f,
    @location(0) p: vec3f,          // relative to the camera
    @location(1) normal: vec3f,
    @location(2) @interpolate(flat, either) shown: f32,     // which share of its pixels, the others if negative
    @location(3) @interpolate(flat, either) outdoors: f32,  // 1, or 0 under a roof
}

@vertex
fn pane_vertex(c: Corner) -> PaneCorner {
    let at = place_thing(c);
    return PaneCorner(
        view * vec4f(at.position, 1.0),
        at.position,
        at.normal,
        c.light.z,
        select(0.0, 1.0, c.light.x < 0.0),
    );
}

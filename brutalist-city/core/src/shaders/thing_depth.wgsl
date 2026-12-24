// The shadows of things. Leaves throw the shadow of their outline, not that of the card they are painted on.

struct ThingDepth {
    @builtin(position) pixel: vec4f,
    @location(0) uv: vec2f,
    @location(1) @interpolate(flat, either) sheet: i32,     // of leaves to cut it out of, or below 0 for a solid face
}

@vertex
fn thing_depth_vertex(c: Corner) -> ThingDepth {
    let place = view * vec4f(place_thing(c).position, 1.0);
    if c.what.x != M_LEAF || c.uv_size.z < 0.0 {
        return ThingDepth(place, vec2f(0.0), -1);
    }
    let sheet = i32(wrap(c.uv_size.z, 16.0) + 0.5);
    return ThingDepth(place, mirrored(c.uv_size.xy, sheet, c.what.y), sheet);
}

@fragment
fn thing_depth_paint(in: ThingDepth) {
    // solid faces have to read, too, as every pixel must pass here. All of theirs read the same texel, which costs next to
    // nothing
    let covered = textureSample(leaves, cut_out, in.uv, max(in.sheet, 0)).a;
    if in.sheet >= 0 && covered < 0.45 {
        discard;
    }
}

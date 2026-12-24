// The lawns around the camera from above, as a map for the grass on them: see grass.rs.

struct LawnMap {
    @location(0) color: vec4f,  // square root of the color, then 1 on a lawn
    @location(1) height: f32,   // above the street
}

@fragment
fn map_lawn(corner: Corner) -> LawnMap {
    let p = place_at(corner);
    if corner.kinds.x != M_LAWN {
        return LawnMap(vec4f(0.0), p.world.y);
    }
    return LawnMap(vec4f(sqrt(saturate(lawn(p).color)), 1.0), p.world.y);
}

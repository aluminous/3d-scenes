// Looks up the light that was found for a face: see render/baked.rs.

@group(1) @binding(15) var baked: texture_2d_array<f32>;    // square roots of what comes from the sky, sunny places and windows

/// The same as `city_vertex`, along with the place of the face in there. `layer`: which one, then how much of it already counts.
@vertex
fn city_vertex_baked(built: Built, @location(7) layer: f32, @location(8) place: vec2f) -> Corner {
    var corner = corner_of(built);
    corner.baked = vec3f(place, select(layer, -1.0, place.x > 0.99999));
    return corner;
}

/// The light that was found for this place on the face: square roots of that of the sky, and of sunny places and lit windows. Below 0 if
/// nothing was found yet.
fn baked_light(corner: Corner) -> vec2f {
    let layer = floor(corner.baked.z + 0.001);
    if layer < 0.0 || dither(corner.clip.xy, wrap(frame.number, 8.0)) >= (corner.baked.z - layer) * 1.02 {
        return vec2f(-1.0);
    }
    let found = textureSampleLevel(baked, clamped, corner.baked.xy, i32(layer), 0.0).rgb;
    let share = share_of_thrown();
    return vec2f(found.r, sqrt(dot(found.gb * found.gb, share) / (share.x + share.y)));
}

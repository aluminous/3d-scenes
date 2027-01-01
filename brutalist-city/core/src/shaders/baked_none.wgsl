// For cards or settings without baked light, in place of baked_find.wgsl.

/// The light that was found for this place on the face, or below 0.
fn baked_light(corner: Corner) -> vec2f {
    return vec2f(-1.0);
}

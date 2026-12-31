// The city from above, as a map of heights.

/// How high the city reaches at a place relative to the camera, in meters above the street.
fn city_height(p: vec2f) -> f32 {
    let uv = (p - frame.map.xy) / frame.map.z + 0.5;
    if any(uv < vec2f(0.0)) || any(uv > vec2f(1.0)) {
        return -20.0;
    }
    return HEIGHTS_TOP - textureSampleLevel(height_map, nearest, uv, 0) * HEIGHTS_DEEP;
}

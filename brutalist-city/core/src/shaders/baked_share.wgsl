// What comes back from sunny places and what windows shed goes through the pictures as one number: this is how it is put together.

/// How bright the light is that sunny places throw back, for every part of it that they do, and that of lit windows.
fn share_of_thrown() -> vec2f {
    return vec2f(luminance(frame.light_color) * 0.25, frame.window_glow) + 1e-5;
}

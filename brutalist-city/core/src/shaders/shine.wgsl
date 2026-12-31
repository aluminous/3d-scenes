// What a ray sees of a window.

/// A window, as if everything in the room behind it ran together.
fn window_shine(uv: vec2f, size: vec2f, number: f32, pane: u32, inside: bool) -> vec3f {
    let seed = number / 256.0;
    let has_shop = pane >= PANE_SHOP;
    let width = size.x / max(1.0, floor(size.x / select(4.4, 7.0, has_shop) + 0.5));
    let level = select(0.0, floor(uv.y / 3.2), size.y > 4.5);
    let window = floor(uv.x / width) + level * 5.0;
    let on = lamp_on(seed, window, pane);
    if on <= 0.0 {
        return vec3f(0.0);
    }
    var room = room_seed(seed, window);
    var strength = 1.35;
    if pane == PANE_RED {
        room = fract(room * 1.7);
        strength = mix(1.5, 1.0, frame.lamp);
    } else if has_shop {
        strength = 1.45;
    }
    let shine = lamp_color(pane, rand1(room * 91.0)) * on * 0.42 * (0.7 + 0.6 * rand1(room * 37.0));
    return shine / (1.0 + luminance(shine) * 0.85) * frame.window_glow * strength * select(1.0, 0.66, inside);
}

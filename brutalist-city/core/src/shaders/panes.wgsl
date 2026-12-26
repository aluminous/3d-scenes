// Who is behind the windows, and which of their lamps are on. Whatever a window sheds its light on asks here too, and so does
// a ray that has met one.

// Kinds of windows by who is behind them, `pane` in builder.rs.
const PANE_FLAT = 0u;
const PANE_RED = 1u;            // flats with burnt red ceilings
const PANE_OFFICE = 2u;
const PANE_DARK = 3u;           // nobody is ever in
const PANE_SHOP = 4u;
const PANE_CAFE = 5u;

fn room_seed(seed: f32, number: f32) -> f32 {
    return rand2(vec2f(number * 7.13 + seed * 311.0 + 3.0));
}

fn room_habit(seed: f32, number: f32) -> f32 {
    return rand2(vec2f(number * 3.1 + seed * 97.0 + 9.0));
}

/// Is anybody in? 1 if the lamp in a room is on, and between 0 and 1 in a shop. Whatever a window sheds its light on can ask too.
fn lamp_on(seed: f32, number: f32, pane: u32) -> f32 {
    var s = room_seed(seed, number);
    var share = frame.lit;
    switch pane {
        case PANE_FLAT: {}
        case PANE_RED: {
            s = fract(s * 1.7);
            share = frame.lit * 1.25 + 0.5;
        }
        case PANE_OFFICE: {
            share = frame.lit * 1.1;
        }
        case PANE_DARK: {
            return 0.0;
        }
        default: {
            return frame.shop;
        }
    }
    return step(rand1(s * 57.3 + room_habit(seed, number)), share);
}

/// The color of the lamps, by the kind of window: amber at home, burnt red, a few cold tubes in the offices.
fn lamp_color(pane: u32, pick: f32) -> vec3f {
    switch pane {
        case PANE_FLAT: { return mix(vec3f(1.0, 0.265, 0.045), vec3f(1.0, 0.42, 0.125), pick); }
        case PANE_RED: { return vec3f(1.0, 0.105, 0.024); }
        case PANE_OFFICE: { return mix(vec3f(1.0, 0.42, 0.135), vec3f(1.0, 0.80, 0.60), step(0.90, pick)); }
        default: { return mix(vec3f(1.0, 0.44, 0.14), vec3f(1.0, 0.58, 0.26), pick); }
    }
}

// ---- windows that are only painted on

/// How the windows of a facade are set out.
struct Facade {
    cell: vec2f,        // meters from one window to the next
    low: vec2f,         // where the window begins and ends in its cell, 0 to 1
    high: vec2f,
}

fn facade(pick: f32) -> Facade {
    switch i32(pick * 5.0) {
        case 0: { return Facade(vec2f(3.6, 3.5), vec2f(0.22, 0.26), vec2f(0.78, 0.78)); }
        case 1: { return Facade(vec2f(2.5, 3.6), vec2f(0.3, 0.06), vec2f(0.72, 0.94)); }        // upright slits
        case 2: { return Facade(vec2f(8.0, 3.6), vec2f(0.02, 0.42), vec2f(0.98, 0.88)); }       // bands
        case 3: { return Facade(vec2f(5.2, 3.4), vec2f(0.12, 0.3), vec2f(0.9, 0.86)); }
        default: { return Facade(vec2f(4.1, 7.2), vec2f(0.2, 0.1), vec2f(0.8, 0.92)); }         // two floors high
    }
}

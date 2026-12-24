// What the fragment shaders of things and of people share.

/// What a pixel shows, as it builds up.
struct Surface {
    color: vec3f,
    glow: vec3f,        // light it gives off
    normal: vec3f,
    roughness: f32,
    kind: f32,          // how it is lit: see PLAIN and what follows in common.wgsl
    pores: f32,         // 1 is a closed surface, gaps between leaves and threads have less
}

/// How much of a pixel lies on a line of this half width, `away` from its middle. Lines too fine for a pixel fade instead of
/// breaking up.
fn line(away: f32, half_width: f32, pixel: f32) -> f32 {
    return (1.0 - ease(half_width - pixel * 0.5, half_width + pixel, abs(away))) * min(1.0, half_width * 2.4 / pixel);
}

/// Whether to leave out a pixel of something that dissolves. `shown` is the share of pixels to show. Below 0 it stands for all
/// the others, so that a coarse mesh fills exactly the gaps of the finer one that it takes over from.
fn dissolved(pixel: vec2f, shown: f32) -> bool {
    if shown >= 1.0 {
        return false;
    }
    let threshold = dither(pixel, wrap(frame.number, 8.0));
    if shown > 0.0 {
        return threshold >= shown;
    }
    return threshold < -shown;
}

/// Indoors lamps shine from all sides, a little more from above, and the sky lights a thing only as far as it gets in.
fn light_indoors(s: ptr<function, Surface>, sky: f32, lamps: f32) {
    if sky < 0.0 {
        return;
    }
    let up = (*s).normal.y;
    (*s).glow += (*s).color * lamps * frame.lamp_indoors * (0.55 + 0.45 * saturate(up * 0.7 + 0.5));
    if (*s).kind == PLAIN || (*s).kind == LEAF {
        (*s).kind = INDOORS + min(0.97, sky * (0.7 + 0.3 * up));
    }
}

/// Writes it all down. `before`: where on the screen this point was a frame ago, still to be divided by z.
fn paint(s: Surface, open: f32, pixel: vec2f, before: vec3f) -> MovingPaint {
    let now = (pixel + frame.jitter) / frame.size;
    return MovingPaint(
        vec4f(sqrt(saturate(s.color)), saturate(open)),
        vec4f(fold(s.normal), s.roughness, s.kind),
        vec4f(s.glow, saturate(s.pores)),
        now - (before.xy / before.z * 0.5 + 0.5),
    );
}

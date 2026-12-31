// Looks at the picture of the frame before, for steady.wgsl and gsr2.wgsl.

/// How far the curve between the pixels of the frame before swings out. 0.5 would be the smoothest one through all of them; a
/// little more makes up for what gets lost from frame to frame.
const SWING = 0.65;

fn past(x: f32, y: f32) -> vec4f {
    return vec4f(textureSampleLevel(history, clamped, vec2f(x, y), 0.0).rgb, 1.0);
}

/// The picture of the frame before between its pixels: a cubic curve out of five looks, which keeps it sharp.
fn past_color(uv: vec2f) -> vec3f {
    let size = vec2f(textureDimensions(history));
    let s = uv * size;
    let c = floor(s - 0.5) + 0.5;
    let f = s - c;
    let w0 = SWING * f * (f * (2.0 - f) - 1.0);
    let w1 = 1.0 + f * f * (SWING - 3.0 + (2.0 - SWING) * f);
    let w2 = f * (SWING + f * (3.0 - 2.0 * SWING + (SWING - 2.0) * f));
    let w3 = SWING * f * f * (f - 1.0);
    let w = w1 + w2;
    let a = (c - 1.0) / size;
    let b = (c + w2 / w) / size;
    let d = (c + 2.0) / size;
    let sum = past(b.x, a.y) * w.x * w0.y + past(a.x, b.y) * w0.x * w.y + past(b.x, b.y) * w.x * w.y
        + past(d.x, b.y) * w3.x * w.y + past(b.x, d.y) * w.x * w3.y;
    return max(sum.rgb / sum.a, vec3f(0.0));
}

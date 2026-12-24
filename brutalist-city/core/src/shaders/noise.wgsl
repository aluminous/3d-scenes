// The source of everything larger than half a meter: random values in world space, so that no pattern is ever seen twice.

/// Four soft noises at once. Their cells measure 1 by 1.
fn noise(p: vec2f) -> vec4f {
    let cell = floor(p);
    let f = p - cell;
    let t = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    return textureSampleLevel(white_noise, repeating, (cell + t + 0.5) / 512.0, 0.0);
}

/// Four random values that belong to a cell, whose numbers have to be whole.
fn random(cell: vec2f) -> vec4f {
    return textureLoad(white_noise, vec2i(cell) & vec2i(511), 0);
}

/// How much of a detail of this size to show when a pixel covers `pixel` meters: it fades before it can shimmer, and is gone once
/// a pixel is 0.8 times as large.
fn detail(size: f32, pixel: f32) -> f32 {
    return saturate(1.6 - 2.0 * pixel / size);
}

/// `noise`, fading to its average as a pixel grows towards the size of a cell.
fn fading_noise(p: vec2f, size: f32, pixel: f32) -> vec4f {
    let shown = detail(size, pixel);
    if shown <= 0.0 {
        return vec4f(0.5);
    }
    return mix(vec4f(0.5), noise(p), shown);
}

/// Soft noise that comes round after n cells along y.
fn looping_noise(p: vec2f, n: f32) -> vec4f {
    let cell = floor(p);
    let f = p - cell;
    let t = f * f * (3.0 - 2.0 * f);
    let x = (cell.x + t.x + 0.5) / 512.0;
    let a = textureSampleLevel(white_noise, repeating, vec2f(x, (wrap(cell.y, n) + 0.5) / 512.0), 0.0);
    let b = textureSampleLevel(white_noise, repeating, vec2f(x, (wrap(cell.y + 1.0, n) + 0.5) / 512.0), 0.0);
    return mix(a, b, t.y);
}

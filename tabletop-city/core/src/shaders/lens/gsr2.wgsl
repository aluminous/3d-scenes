// Puts the picture together out of this one and those before it, the way Qualcomm's Snapdragon Game Super Resolution 2 does,
// which is made for the graphics chips of phones: fewer pixels are drawn than are shown, in every picture at other spots.
//
// This and ways.wgsl are written after sgsr2_convert and sgsr2_upscale, the fragment shaders of its version with two passes, in
// https://github.com/SnapdragonStudios/snapdragon-gsr. The numbers are theirs. What is different here:
// - Colours are compared as bright as the screen shows them.
// - A sharpened colour stays among those around it. Theirs may go .075 beyond, which at night is more than there is light.
// - Where nothing is known of the pictures before, this one is smoothed, not sharpened. That is also so where something that
//   moves by itself has just been, or cars would draw trails behind them.
// - The picture before is looked up by a sharper curve.
// - Of what does not fit in with the colours around it, more than half lasts as long as little moves: poles of lamps are thinner
//   than a pixel, and most pictures miss them. Theirs keeps less than a third, and only while the camera stands still.
// - On a slanted surface distances may differ more, see ways.wgsl.
// - Alpha, how blurred a pixel will be, goes the same way as the colours.
//
// The brutalist city has a twin, brutalist-city/core/src/shaders/gsr2.wgsl. What helps one may help the other.
//
// Copyright (c) 2024, Qualcomm Innovation Center, Inc. All rights reserved.
// SPDX-License-Identifier: BSD-3-Clause, see gsr2-license.txt
@group(0) @binding(2) var colour: texture_2d<f32>;
@group(0) @binding(3) var ways: texture_2d<f32>;
@group(0) @binding(4) var history: texture_2d<f32>;

fn grey(c: vec3f) -> f32 {
    return dot(c, vec3f(.2126, .7152, .0722));
}
// Colours as the screen will show them, none brighter than 1, and the way back.
fn press(c: vec4f) -> vec4f {
    let shown = c.rgb * lens.exposure;
    return vec4f(shown / (1. + grey(shown)), c.a);
}
fn unpress(c: vec4f) -> vec4f {
    let shown = max(c.rgb, vec3f(0.));
    return vec4f(shown / (max(1e-4, 1. - grey(shown)) * lens.exposure), c.a);
}
fn drawn(at: vec2i) -> vec4f {
    return press(textureLoad(colour, clamp(at, vec2i(0), vec2i(textureDimensions(colour)) - 1), 0));
}
// How much pixels count, given the squares of how far away they are: a curve much like Lanczos', which ends at 1.
fn curve(far: vec4f) -> vec4f {
    let y = saturate(far) - 1.;
    return (.75 * y + y * y) * y * y;
}

// What the picture before showed at a place between its pixels, by the curve of Catmull and Rom. Smooth look-ups would blur the
// picture a little more every time, as long as the camera moves.
fn remembered(uv: vec2f) -> vec4f {
    let size = vec2f(textureDimensions(history));
    let at = uv * size;
    let middle = floor(at - .5) + .5;
    let f = at - middle;
    // how much the first and the last of four pixels in a row count, and the two in the middle together
    let first = f * (-.5 + f * (1. - .5 * f));
    let last = f * f * (-.5 + .5 * f);
    let both = 1. - first - last;
    let third = f * (.5 + f * (2. - 1.5 * f));
    let a = (middle - 1.) / size;
    let b = (middle + third / both) / size;
    let c = (middle + 2.) / size;
    // the corners count for next to nothing
    let k = vec4f(both.x * first.y, first.x * both.y, last.x * both.y, both.x * last.y);
    let k_b = both.x * both.y;
    let sum = read(history, b) * k_b + read(history, vec2f(b.x, a.y)) * k.x + read(history, vec2f(a.x, b.y)) * k.y
        + read(history, vec2f(c.x, b.y)) * k.z + read(history, vec2f(b.x, c.y)) * k.w;
    return max(sum / (k_b + dot(k, vec4f(1.))), vec4f(vec3f(0.), -1e3));
}

@fragment
fn fs(p: Flat) -> @location(0) vec4f {
    let size = vec2f(textureDimensions(colour));
    let shown = vec2f(textureDimensions(history));
    let ratio = shown / size;
    let at = saturate(p.uv - lens.shift * .5);
    let found = read(ways, at);
    let way = found.xy;
    // their picture goes from -1 to 1, so these are twice as many pixels
    let moved = length(way * shown) * 2.;
    let fast = saturate(moved * .05);
    let jumps = found.z;

    // the pixel that was drawn next to this place, and the four beside it
    let here = vec2i(at * size);
    let c = drawn(here);
    let w = drawn(here + vec2i(-1, 0));
    let e = drawn(here + vec2i(1, 0));
    let s = drawn(here + vec2i(0, -1));
    let n = drawn(here + vec2i(0, 1));
    let off = vec2f(here) + .5 + (lens.shift * .5 - p.uv) * size;
    let beside = vec4f(off.x - 1., off.x + 1., off.y - 1., off.y + 1.);
    let far = beside * beside + (off * off).yyxx;
    let far_c = dot(off, off);

    // what the picture shows here now
    let narrow = .5 * mix(ratio.x, max(1., .3 + .3 * ratio.x), .25 * jumps);
    let k = curve(far * narrow * narrow);
    let k_c = curve(vec4f(far_c * narrow * narrow)).x;
    let sum = k_c + dot(k, vec4f(1.));
    let sharp = (c * k_c + mat4x4f(w, e, s, n) * k) / select(sum, 1e-6, abs(sum) < 1e-6);
    let lowest = min(c, min(min(w, e), min(s, n)));
    let highest = max(c, max(max(w, e), max(s, n)));
    let now = clamp(sharp, lowest, highest);
    let counts = sum / 3.;

    // which colours there are around
    let steep = mix(-2., -3., saturate(moved * .02));
    let b = exp(far * steep);
    let b_c = exp(far_c * steep);
    let total = b_c + dot(b, vec4f(1.));
    let mean = (c * b_c + mat4x4f(w, e, s, n) * b) / total;
    let squares = (c * c * b_c + mat4x4f(w * w, e * e, s * s, n * n) * b) / total;
    let before = p.uv - way;
    if lens.fresh > 0u || found.w > .5 || any(before < vec2f(0.)) || any(before > vec2f(1.)) {
        return unpress(mean);
    }

    // what was there a picture ago lasts if it fits in with these, and longer where the distance is even and little moves
    let past = press(remembered(before));
    var lasts = 1. - jumps;
    lasts = min(lasts, mix(lasts, counts * 10., saturate(moved * 10.)));
    lasts = min(lasts, mix(lasts, counts, fast));
    let area = ratio.x * ratio.y;
    let room = mix(min(20., area * area * area), 1., fast);
    let half_size = sqrt(abs(squares - mean * mean)) * room;
    let low = max(lowest, mean - half_size);
    let high = min(highest, mean + half_size);
    // some of it lasts anyway while little moves, or fine lines would flicker and thin poles would vanish
    let still = .6 * (1. - fast);
    let fits = select(still, 1., all(past.rgb >= low.rgb) && all(past.rgb <= high.rgb));
    let kept = vec4f(mix(clamp(past.rgb, low.rgb, high.rgb), past.rgb, fits), clamp(past.a, lowest.a, highest.a));
    lasts = mix(min(lasts, .1), lasts, fits);
    return unpress(mix(kept, now, saturate(counts / max(1.192e-7, lasts + counts))));
}

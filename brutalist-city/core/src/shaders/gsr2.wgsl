// Puts the finished picture together the way Qualcomm's Snapdragon Game Super Resolution 2 does, which is made for the graphics
// chips of phones. It can take the place of steady.wgsl: less work for each pixel, but no memory of how well each one is known.
//
// Written after sgsr2_convert and sgsr2_upscale, the two fragment shaders of its version with two passes, in
// https://github.com/SnapdragonStudios/snapdragon-gsr. All numbers are theirs. What is different here:
// - Colors are compared as bright as the screen shows them. Theirs have been through that already, or are left as they are.
// - A sharpened color stays among those around it. Theirs may go 0.075 beyond, which at night is more than there is light: in
//   motion that left a pattern of dots everywhere.
// - What moves by itself takes the pixels along its edges with it.
// - Where nothing is known of the frames before, this one is smoothed, not sharpened. That is also so where something that moves
//   by itself has just been, or people and cars would leave trails.
// - The frame before is looked up by a sharper curve, the one of steady.wgsl.
//
// The tabletop city has a twin, tabletop-city/core/src/shaders/lens/gsr2.wgsl. What helps one may help the other.
//
// Copyright (c) 2024, Qualcomm Innovation Center, Inc. All rights reserved.
// SPDX-License-Identifier: BSD-3-Clause, see gsr2-license.txt

/// What the first pass has found.
@group(1) @binding(31) var ways: texture_2d<f32>;

/// The nearer one of two pixels: how far aside each is, then its depth.
fn nearer(a: vec3f, b: vec3f) -> vec3f {
    return select(a, b, b.z < a.z);
}

fn least(v: vec4f) -> f32 {
    return min(min(v.x, v.y), min(v.z, v.w));
}

/// First pass, for each pixel drawn: how far everything has come across the picture since the frame before; from 0 to 1 how much
/// the depth jumps there; and 1 where something moves by itself.
@fragment
fn find_ways(in: Full) -> @location(0) vec4f {
    // four times four depths in four looks. Of each, w and z are in its lower row, x and y in the upper one
    let texel = 1.0 / frame.size;
    let corner = in.uv - 0.5 * texel;
    let a = textureGather(depth_map, nearest, corner);
    let b = textureGather(depth_map, nearest, corner + vec2f(2.0, 0.0) * texel);
    let c = textureGather(depth_map, nearest, corner + vec2f(0.0, 2.0) * texel);
    let d = textureGather(depth_map, nearest, corner + vec2f(2.0, 2.0) * texel);

    // whatever is in front takes its edges along: the nearest of the nine around this one, which is a.y
    var near = nearer(vec3f(0.0, 0.0, a.y), vec3f(-1.0, 0.0, a.x));
    near = nearer(near, vec3f(-1.0, -1.0, a.w));
    near = nearer(near, vec3f(0.0, -1.0, a.z));
    near = nearer(near, vec3f(1.0, -1.0, b.w));
    near = nearer(near, vec3f(1.0, 0.0, b.x));
    near = nearer(near, vec3f(-1.0, 1.0, c.w));
    near = nearer(near, vec3f(0.0, 1.0, c.z));
    near = nearer(near, vec3f(1.0, 1.0, d.w));
    let uv = in.uv + near.xy * texel;
    let there = clamp(vec2i(uv * frame.size), vec2i(0), vec2i(frame.size) - 1);
    var way = textureLoad(paint_motion, there, 0).rg;
    let own = dot(way, way) > 0.0;
    var by_camera = vec2f(0.0);
    if own || frame.calm < 1.0 {
        var p: vec3f;
        if near.z >= 1.0 {
            p = normalize(position_at(uv, 1.0)) * 1e5;
        } else {
            p = position_at(uv, near.z) + frame.camera_step;
        }
        let before = frame.last_view * vec4f(p, 1.0);
        // what was behind the camera is as good as far outside of the picture
        by_camera = select(vec2f(9.0), uv + frame.jitter / frame.size - before.xy / before.w * 0.5 - 0.5, before.w > 0.0);
    }
    way = select(by_camera, way, own);
    // leaves in the wind don't count
    let moves = own && length((way - by_camera) * frame.size) > 1.5 * frame.fine;

    // the depth in the middle against that in all four corners. On one surface they are not farther apart than this
    var jumps = 0.0;
    let middle = min(min(a.y, b.x), min(c.z, d.w));
    if middle < 1.0 - 1e-5 {
        let across = frame.size.x / (frame.size.y * frame.zoom);
        let apart = 1.37e-5 * across * length(frame.size) * (1.0 - middle);
        let corners = abs(vec4f(least(a), least(b), least(c), least(d)) - middle);
        jumps = saturate(1.0 - dot(saturate(apart / (corners + 1.19e-7)), vec4f(0.25)));
    }
    return vec4f(way, jumps, select(0.0, 1.0, moves));
}

/// `open`: how much light the picture lets in.
fn press(color: vec3f, open: f32) -> vec3f {
    let c = color * open;
    return c / (1.0 + luminance(c));
}

fn unpress(color: vec3f, open: f32) -> vec3f {
    let c = max(color, vec3f(0.0));
    return c / (max(1e-4, 1.0 - luminance(c)) * open);
}

fn drawn(pixel: vec2i, open: f32) -> vec3f {
    let there = clamp(pixel, vec2i(0), vec2i(frame.size) - 1);
    return press(min(textureLoad(picture, there, 0).rgb, vec3f(400.0)), open);
}

/// How much pixels count, given the squares of how far away they are: a curve much like Lanczos', which ends at 1.
fn curve(far: vec4f) -> vec4f {
    let y = saturate(far) - 1.0;
    return (0.75 * y + y * y) * y * y;
}

/// Second pass, for each pixel of the finished picture. Alpha is 1 where something moves by itself.
@fragment
fn paint_gsr2(in: Full) -> @location(0) vec4f {
    let size = vec2f(textureDimensions(history));
    let ratio = size / frame.size;
    let at = saturate(in.uv - frame.jitter / frame.size);
    let found = textureSampleLevel(ways, clamped, at, 0.0);
    let way = found.xy;
    let jumps = found.z;
    // their picture goes from -1 to 1, so these are twice as many pixels
    let moved = length(way * size) * 2.0;
    // before the first frame nothing is known of that
    let light = textureLoad(exposure, vec2i(0), 0).g;
    let open = select(1.0, light, light > 0.0);

    // the pixel that was drawn next to this place, and the four beside it
    let here = vec2i(at * frame.size);
    let c = drawn(here, open);
    let w = drawn(here + vec2i(-1, 0), open);
    let e = drawn(here + vec2i(1, 0), open);
    let s = drawn(here + vec2i(0, -1), open);
    let n = drawn(here + vec2i(0, 1), open);
    let off = vec2f(here) + 0.5 + frame.jitter - in.uv * frame.size;
    let beside = vec4f(off.x - 1.0, off.x + 1.0, off.y - 1.0, off.y + 1.0);
    let far = beside * beside + (off * off).yyxx;
    let far_c = dot(off, off);

    // what the picture shows here now
    let narrow = 0.5 * mix(ratio.x, max(1.0, 0.3 + 0.3 * ratio.x), 0.25 * jumps);
    let k = curve(far * narrow * narrow);
    let k_c = curve(vec4f(far_c * narrow * narrow)).x;
    let sum = k_c + dot(k, vec4f(1.0));
    let sharp = (c * k_c + mat4x3f(w, e, s, n) * k) / select(sum, 1e-6, abs(sum) < 1e-6);
    let lowest = min(c, min(min(w, e), min(s, n)));
    let highest = max(c, max(max(w, e), max(s, n)));
    let now = clamp(sharp, lowest, highest);
    let counts = sum / 3.0;

    // which colors there are around
    let steep = mix(-2.0, -3.0, saturate(moved * 0.02));
    let b = exp(far * steep);
    let b_c = exp(far_c * steep);
    let all_b = b_c + dot(b, vec4f(1.0));
    let mean = (c * b_c + mat4x3f(w, e, s, n) * b) / all_b;
    let squares = (c * c * b_c + mat4x3f(w * w, e * e, s * s, n * n) * b) / all_b;
    let before = in.uv - way;
    // where something has moved on, what was behind it is not known
    let moves = found.w > 0.5;
    let left = !moves && textureSampleLevel(history, clamped, before, 0.0).a > 0.5;
    let mark = select(0.0, 1.0, moves);
    if frame.restart > 0.5 || left || any(before < vec2f(0.0)) || any(before > vec2f(1.0)) {
        return vec4f(unpress(mean, open), mark);
    }

    // what was there a frame ago lasts if it fits in with these, and longer where the depth is even and little moves
    let past = press(past_color(before), open);
    var lasts = 1.0 - jumps;
    lasts = min(lasts, mix(lasts, counts * 10.0, saturate(moved * 10.0)));
    lasts = min(lasts, mix(lasts, counts, saturate(moved * 0.05)));
    let area = ratio.x * ratio.y;
    let room = mix(min(20.0, area * area * area), 1.0, max(jumps, saturate(moved * 0.05)));
    let half_size = sqrt(abs(squares - mean * mean)) * room;
    let low = max(lowest, mean - half_size);
    let high = min(highest, mean + half_size);
    // once the camera has stood still for a while, a little of it lasts anyway, or fine lines would flicker
    let still = select(0.0, 0.3, frame.calm > 5.0 && dot(way, way) == 0.0);
    let fits = select(still, 1.0, all(past >= low) && all(past <= high));
    let kept = mix(clamp(past, low, high), past, fits);
    lasts = mix(min(lasts, 0.1), lasts, fits);
    return vec4f(unpress(mix(kept, now, saturate(counts / max(1.192e-7, lasts + counts))), open), mark);
}

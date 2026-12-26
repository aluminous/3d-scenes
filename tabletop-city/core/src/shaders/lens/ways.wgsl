// How far everything has come across the picture since the one before, and where one thing ends and the next begins. This is the
// first of the two passes of GSR 2. The second one is gsr2.wgsl, which says where they are from and what is different.
//
// Copyright (c) 2024, Qualcomm Innovation Center, Inc. All rights reserved.
// SPDX-License-Identifier: BSD-3-Clause, see gsr2-license.txt
@group(0) @binding(2) var distances: texture_2d<f32>;
// how far what moves by itself has come, in metres; alpha is 1 where it has gone away
@group(0) @binding(3) var moves: texture_2d<f32>;
@group(0) @binding(4) var nearest: sampler;

// The nearer one of two pixels: how far aside each is, then how far away.
fn nearer(a: vec3f, b: vec3f) -> vec3f {
    return select(a, b, b.z < a.z);
}
fn least(v: vec4f) -> f32 {
    return min(min(v.x, v.y), min(v.z, v.w));
}

// The way as a part of the picture; from 0 to 1 how much the distance jumps; and whether something that moves has hidden this.
@fragment
fn fs(p: Flat) -> @location(0) vec4f {
    // four times four distances in four looks. Of each, w and z are in its lower row, x and y in the upper one
    let e = pixel(distances);
    let corner = p.uv - .5 * e;
    let a = textureGather(0, distances, nearest, corner);
    let b = textureGather(0, distances, nearest, corner + vec2f(2., 0.) * e);
    let c = textureGather(0, distances, nearest, corner + vec2f(0., 2.) * e);
    let d = textureGather(0, distances, nearest, corner + vec2f(2., 2.) * e);

    // whatever is in front takes its edges along: the nearest of the nine around this one, which is a.y
    var near = nearer(vec3f(0., 0., a.y), vec3f(-1., 0., a.x));
    near = nearer(near, vec3f(-1., -1., a.w));
    near = nearer(near, vec3f(0., -1., a.z));
    near = nearer(near, vec3f(1., -1., b.w));
    near = nearer(near, vec3f(1., 0., b.x));
    near = nearer(near, vec3f(-1., 1., c.w));
    near = nearer(near, vec3f(0., 1., c.z));
    near = nearer(near, vec3f(1., 1., d.w));
    let last = vec2i(textureDimensions(distances)) - 1;
    let own = textureLoad(moves, clamp(vec2i(p.at.xy + near.xy), vec2i(0), last), 0).xyz;
    var way = vec2f(0.);
    if lens.calm == 0u || any(own != vec3f(0.)) {
        let uv = p.uv + near.xy * e;
        let before = lens.before * vec4f(seen(uv, near.z) - (vec4f(own, 0.) * lens.to_world).xyz, 1.);
        // what was behind the camera is as good as far outside of the picture
        way = select(vec2f(9.), uv + lens.shift * .5 - before.xy / before.w * vec2f(.5, -.5) - .5, before.w > 0.);
    }

    // the middle against all four corners. On one surface they are not further apart than this
    let middle = min(min(a.y, b.x), min(c.z, d.w));
    var jumps = 0.;
    if middle < lens.sky {
        let apart = 1.37e-5 * lens.spread.x * length(vec2f(textureDimensions(distances)));
        // on a slanted surface one corner is as much further away as the other one is nearer
        let corners = middle / vec4f(least(a), least(b), least(c), least(d));
        let bent = abs((corners.xy + corners.wz) * .5 - 1.);
        jumps = saturate(1. - dot(saturate(apart / (bent + 1.19e-7)), vec2f(.5)));
    }
    let gone = textureGather(3, moves, nearest, corner) + textureGather(3, moves, nearest, corner + e);
    return vec4f(way, jumps, step(.5, dot(gone, vec4f(1.))));
}

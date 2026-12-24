// The outside of the block: the surface of the water, the ground where that is higher, and the cut faces with the water above
// the ground. Its mesh is about as fine as the pixels, and what it looks like takes most of the time of a picture to work out.
// So it is drawn twice. At first only to find out what is in the middle of each pixel, which water() and block() then work
// out once for every pixel. The second time, with smooth edges, it takes its colours from there.

// Sides: 1 the surface, 2..5 the cut faces +x -x +z -z of the water. The same and 6, the underside, of the ground
const GROUND = 8u;

struct Side {
    @builtin(position) at: vec4f,
    @location(0) p: vec3f,
    @location(1) @interpolate(flat, either) side: u32,
}

struct Corner {
    uv: vec2f, // on the top or the underside, or along a cut face and up
    side: u32,
}
/// The mesh of the block: its top as a grid, then the four cut faces as strips, and its underside.
fn corner(i: u32) -> Corner {
    let row = frame.shell + 1;
    let n = f32(frame.shell);
    if i < row * row {
        return Corner(vec2f(f32(i % row), f32(i / row)) / n, 1);
    }
    let k = i - row * row;
    if k >= 8 * row {
        return Corner(vec2f(f32(k & 1), f32((k >> 1) & 1)), 6);
    }
    return Corner(vec2f(f32(k % (2 * row) / 2) / n, f32(k & 1)), 2 + k / (2 * row));
}
/// Which way a cut face looks, or the underside.
fn outward(side: u32) -> vec3f {
    switch side {
        case 2: { return vec3f(1.0, 0.0, 0.0); }
        case 3: { return vec3f(-1.0, 0.0, 0.0); }
        case 4: { return vec3f(0.0, 0.0, 1.0); }
        case 5: { return vec3f(0.0, 0.0, -1.0); }
        default: { return vec3f(0.0, -1.0, 0.0); }
    }
}
/// Where a corner of a cut face is, seen from above.
fn on_face(c: Corner) -> vec2f {
    let out = outward(c.side).xz;
    return (out + abs(out.yx) * (c.uv.x * 2.0 - 1.0)) * HALF;
}
/// Places a corner, or leaves out a whole face that looks away.
fn place(p: vec3f, side: u32, kind: u32) -> Side {
    let away = side > 1 && dot(frame.eye - p, outward(side)) < 0.0;
    return Side(select(frame.view * vec4f(p, 1.0), vec4f(2.0, 2.0, 2.0, 1.0), away), p, side + kind);
}

@vertex
fn water_mesh(@builtin(vertex_index) i: u32) -> Side {
    let c = corner(i);
    if c.side == 1 {
        let x = (c.uv - 0.5) * SIDE;
        return place(vec3f(x.x, level(x), x.y), 1, 0);
    }
    let x = on_face(c);
    let low = land(x);
    return place(vec3f(x.x, mix(low, max(level(x), low), c.uv.y), x.y), c.side, 0);
}
@vertex
fn block_mesh(@builtin(vertex_index) i: u32) -> Side {
    let c = corner(i);
    if c.side == 1 || c.side == 6 {
        let x = (c.uv - 0.5) * SIDE;
        return place(vec3f(x.x, select(frame.base, land(x), c.side == 1), x.y), c.side, GROUND);
    }
    let x = on_face(c);
    return place(vec3f(x.x, mix(frame.base, land(x), c.uv.y), x.y), c.side, GROUND);
}

@fragment
fn side(in: Side) -> @location(0) u32 {
    if in.side == 1 && (land(in.p.xz) > in.p.y + 0.04 || boat_distance((frame.to_boat * vec4f(in.p, 1.0)).xyz) < -0.03) {
        discard; // under the coast, or inside the yacht
    }
    return in.side;
}

@group(2) @binding(0) var sides: texture_2d<u32>;
@group(2) @binding(1) var depths: texture_depth_2d;
@group(2) @binding(1) var worked: texture_2d<f32>; // the colours, and which side they are of

/// What is in the middle of a pixel.
struct Spot {
    side: u32,
    p: vec3f,
    far: f32, // from the eye, straight ahead
}
fn spot(in: Screen) -> Spot {
    let at = vec2i(in.at.xy);
    let p = frame.back * vec4f(in.uv.x * 2.0 - 1.0, 1.0 - in.uv.y * 2.0, textureLoad(depths, at, 0), 1.0);
    return Spot(textureLoad(sides, at, 0).r, p.xyz / p.w, 1.0 / p.w);
}
/// How far it is from a spot to what the next pixels show, to the right and below, on a plane that faces n. v: to the eye
fn steps(s: Spot, n: vec3f, v: vec3f) -> mat2x3f {
    let k = v / max(dot(n, v), 0.03);
    return mat2x3f(frame.apart[0] - k * dot(frame.apart[0], n), frame.apart[1] - k * dot(frame.apart[1], n)) * s.far;
}

/// The colour that was worked out for a place on the map of them, if it is one of this side.
fn worked_out(at: vec2i, side: u32) -> vec4f {
    let c = textureLoad(worked, at, 0);
    return select(vec4f(0.0), vec4f(c.rgb, 1.0), c.a == f32(side));
}
fn sharply(f: f32) -> vec4f { // the weights of the four texels around a place, after Catmull and Rom
    let f2 = f * f;
    let f3 = f2 * f;
    return vec4f(-f + 2.0 * f2 - f3, 2.0 - 5.0 * f2 + 3.0 * f3, f + 4.0 * f2 - 3.0 * f3, f3 - f2) * 0.5;
}
@fragment
fn shown(in: Side) -> @location(0) vec4f {
    let at = in.at.xy * frame.share - 0.5;
    let first = floor(at);
    let f = at - first;
    let i = vec2i(first);
    if all(f == vec2f(0.0)) {
        let c = worked_out(i, in.side);
        if c.a > 0.0 {
            return c;
        }
    }
    let wx = sharply(f.x);
    let wy = sharply(f.y);
    var sum = vec4f(0.0);
    var near = vec4f(0.0);
    for (var k = 0; k < 16; k++) {
        let c = worked_out(i + vec2i(k & 3, k >> 2) - 1, in.side);
        sum += c * wx[k & 3] * wy[k >> 2];
        near += c;
    }
    if sum.a > 0.5 {
        return vec4f(max(sum.rgb, vec3f(0.0)) / sum.a, 1.0);
    }
    if near.a == 0.0 { // not even close by
        discard;
    }
    return near / near.a;
}

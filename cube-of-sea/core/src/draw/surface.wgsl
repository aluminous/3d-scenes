// Everything about the surface of the water goes into one map over the block. Waves also carry water sideways, which is what
// sharpens their crests. That shift is undone here, so the rest of the scene sees a plain height field with sharp crests.

@group(1) @binding(0) var long: texture_2d<f32>;       // height, shift x, shift z and height of the sea alone: of the long waves
@group(1) @binding(1) var short: texture_2d<f32>;      // and of the short ones, which repeat
@group(1) @binding(2) var long_shift: texture_2d<f32>; // the shift again, for a sampler
@group(1) @binding(3) var short_shift: texture_2d<f32>;

override LONG = 1.0;  // texels to the unit on the map of the long waves
override SHORT = 1.0; // and on that of the short ones
override PAD = 0.0;   // texels around the block on the map of the long waves

struct Spline {
    v: vec4f,
    dx: vec4f,
    dz: vec4f,
}
fn weights(f: f32) -> vec4f {
    let f2 = f * f;
    let f3 = f2 * f;
    return vec4f(1.0 - 3.0 * f + 3.0 * f2 - f3, 4.0 - 6.0 * f2 + 3.0 * f3, 1.0 + 3.0 * f + 3.0 * f2 - 3.0 * f3, f3) / 6.0;
}
fn slopes(f: f32) -> vec4f {
    let f2 = f * f;
    return vec4f(-1.0 + 2.0 * f - f2, -4.0 * f + 3.0 * f2, 1.0 + 2.0 * f - 3.0 * f2, f2) * 0.5;
}
/// One texel of the long waves, which end at the edge of the map, or of the short ones, which repeat.
fn texel(of_short: bool, q: vec2i) -> vec4f {
    if of_short {
        return textureLoad(short, q & (vec2i(textureDimensions(short)) - 1), 0);
    }
    return textureLoad(long, clamp(q, vec2i(0), vec2i(textureDimensions(long)) - 1), 0);
}
fn spline(of_short: bool, p: vec2f) -> Spline {
    let b = floor(p);
    let i = vec2i(b) - 1;
    let wx = weights(p.x - b.x);
    let dx = slopes(p.x - b.x);
    let wz = weights(p.y - b.y);
    let dz = slopes(p.y - b.y);
    var v = vec4f(0.0);
    var along_x = vec4f(0.0);
    var along_z = vec4f(0.0);
    for (var r = 0; r < 4; r++) {
        let k = mat4x4f(texel(of_short, i + vec2i(0, r)), texel(of_short, i + vec2i(1, r)), texel(of_short, i + vec2i(2, r)), texel(of_short, i + vec2i(3, r)));
        let row = k * wx;
        v += row * wz[r];
        along_x += k * dx * wz[r];
        along_z += row * dz[r];
    }
    return Spline(v, along_x, along_z);
}
fn shift_at(u: vec2f, fine: f32) -> vec2f {
    let on_long = ((u + HALF) * LONG + PAD + 0.5) / vec2f(textureDimensions(long));
    let on_short = (u * SHORT + 0.5) / vec2f(textureDimensions(short));
    return textureSampleLevel(long_shift, clamped, on_long, 0.0).xy + fine * textureSampleLevel(short_shift, tiled, on_short, 0.0).xy;
}

struct Surface {
    @location(0) surf: vec4f,  // height, slope x, slope z, squeeze (1 flat, 0 folding over)
    @location(1) shift: vec4f, // sideways shift of the water that ended up here
}
@fragment
fn surface(in: Screen) -> Surface {
    let x = (in.uv - 0.5) * SIDE;
    let deep = ramp(0.0, -1.3, land(x));
    // Gusts roughen the water in slow patches
    let gust = noise(x * 0.045 + frame.gust, 0.0).b;
    let fine = frame.fine * mix(0.45, 1.0, deep) * mix(0.45, 1.45, ramp(0.32, 0.68, gust));
    var u = x;
    for (var i = 0; i < 3; i++) {
        u = mix(u, x - frame.chop * shift_at(u, fine), 0.92);
    }
    let a = spline(false, (u + HALF) * LONG + PAD);
    let b = spline(true, u * SHORT);
    let ax = a.dx * LONG;
    let az = a.dz * LONG;
    let bx = b.dx * SHORT * fine;
    let bz = b.dz * SHORT * fine;
    let calm = 0.62 * (1.0 - deep); // the sea loses its height over the shelf
    let h = a.v.x - calm * a.v.w + fine * b.v.x;
    var s = vec2f(ax.x - calm * ax.w + bx.x, az.x - calm * az.w + bz.x);
    let jx = 1.0 + frame.chop * (ax.y + bx.y);
    let jz = 1.0 + frame.chop * (az.z + bz.z);
    let jc = frame.chop * (az.y + bz.y);
    let det = jx * jz - jc * jc;
    s = vec2f(jz * s.x - jc * s.y, jx * s.y - jc * s.x) / max(det, 0.16);
    s *= min(1.0, 2.2 / max(length(s), 1e-4));
    return Surface(vec4f(h, s, det), vec4f(x - u, 0.0, 0.0));
}

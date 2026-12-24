// Wave synthesis: a separable sum over modes, first along x, then along z. Then everything about the surface goes into
// one map over the block. See ocean.rs for what the coefficients mean.

override MODES: i32 = 128; // of the tank, per axis
override FIRST: f32 = 0.0; // position of the first texel
override STEP: f32 = 1.0;  // distance between texels
override TILE: f32 = 1.0;  // size of the tile that a band of the sea repeats with

const PAD = 8.0;           // texels around the block on the map of the long waves

@group(1) @binding(0) var tank: texture_2d<f32>; // or the map of the long waves
@group(1) @binding(1) var sea: texture_2d<f32>;  // or that of the short ones

fn times(a: vec2f, b: vec2f) -> vec2f {
    return vec2f(a.x * b.x - a.y * b.y, a.x * b.y + a.y * b.x);
}

@fragment
fn tank_x(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let p = vec2i(at.xy);
    let k1 = PI / SIDE;
    let x = k1 * (FIRST + STEP * f32(p.x));
    let r = vec2f(cos(x), sin(x));
    var e = vec2f(1.0, 0.0);
    var s = vec3f(0.0);
    for (var m = 0; m < MODES; m++) {
        let f = textureLoad(tank, vec2i(m, p.y), 0).xy;
        s += vec3f(f.x * e.x, -f32(m) * k1 * f.y * e.y, f.y * e.x);
        e = times(e, r);
    }
    return vec4f(s, 0.0);
}

fn sea_sum(at: vec2i, stride: vec2i, a: f32) -> vec4f {
    let r = vec2f(cos(a), sin(a));
    var e = vec2f(cos(32.0 * a), -sin(32.0 * a));
    var s = vec4f(0.0);
    for (var i = 0; i < 64; i++) {
        let f = textureLoad(sea, at + stride * i, 0);
        s += vec4f(times(f.xy, e), times(f.zw, e));
        e = times(e, r);
    }
    return s;
}
@fragment
fn sea_x(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let p = vec2i(at.xy);
    return sea_sum(vec2i(0, p.y), vec2i(1, 0), 2.0 * PI / TILE * (FIRST + STEP * f32(p.x)));
}
@fragment
fn sea_z(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let p = vec2i(at.xy);
    return sea_sum(vec2i(p.x, 0), vec2i(0, 1), 2.0 * PI / TILE * (FIRST + STEP * f32(p.y)));
}

/// Height, shift x, shift z, height of the sea alone.
@fragment
fn long_z(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let p = vec2i(at.xy);
    let k1 = PI / SIDE;
    let z = FIRST + STEP * f32(p.y);
    let r = vec2f(cos(k1 * z), sin(k1 * z));
    var e = vec2f(1.0, 0.0);
    var s = vec3f(0.0);
    for (var n = 0; n < MODES; n++) {
        let f = textureLoad(tank, vec2i(p.x, n), 0).xyz;
        s += vec3f(f.x * e.x, f.y * e.x, -f32(n) * k1 * f.z * e.y);
        e = times(e, r);
    }
    return vec4f(s, 0.0) + sea_sum(vec2i(p.x, 0), vec2i(0, 1), 2.0 * PI / TILE * (z - HALF));
}

// Waves also carry water sideways, which is what sharpens their crests. The shift is undone here, so the rest of the
// scene sees a plain height field with sharp crests.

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
fn texel(short: bool, q: vec2i) -> vec4f {
    if short {
        return textureLoad(sea, q & (vec2i(textureDimensions(sea)) - 1), 0);
    }
    return textureLoad(tank, clamp(q, vec2i(0), vec2i(textureDimensions(tank)) - 1), 0);
}
fn spline(short: bool, p: vec2f) -> Spline {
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
        let k = mat4x4f(texel(short, i + vec2i(0, r)), texel(short, i + vec2i(1, r)), texel(short, i + vec2i(2, r)), texel(short, i + vec2i(3, r)));
        let row = k * wx;
        v += row * wz[r];
        along_x += k * dx * wz[r];
        along_z += row * dz[r];
    }
    return Spline(v, along_x, along_z);
}
fn shift_at(short: bool, p: vec2f) -> vec2f {
    let b = floor(p);
    let f = p - b;
    let i = vec2i(b);
    return mix(mix(texel(short, i).yz, texel(short, i + vec2i(1, 0)).yz, f.x), mix(texel(short, i + vec2i(0, 1)).yz, texel(short, i + vec2i(1, 1)).yz, f.x), f.y);
}

override LONG: f32 = 1.0; // texels to the unit on the map of the long waves
override SHORT: f32 = 1.0;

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
        let d = shift_at(false, (u + HALF) * LONG + PAD) + fine * shift_at(true, u * SHORT);
        u = mix(u, x - frame.chop * d, 0.92);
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

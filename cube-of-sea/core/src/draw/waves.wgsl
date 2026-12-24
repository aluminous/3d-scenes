// Wave synthesis: a sum over modes, first along x, then along z. Four texels next to each other are worked out at a time, so
// that every coefficient has to be looked up only once for all of them. See ocean.rs for what the coefficients mean.

override MODES = 128; // of the tank, per axis
override REACH = 31;  // waves of the sea per axis, to either side

/// Four complex numbers, one for each texel: all their real parts and then all their imaginary ones.
alias Four = mat2x4f;

/// Where four texels are, as angles. They come from the processor, as the sines of some chips are too rough to be
/// multiplied up over so many waves.
struct Place {
    tank: Four,  // from one mode to the next
    sea: Four,   // and from one wave of the sea to the next
    first: Four, // the first of those waves
}

@group(0) @binding(0) var tank: texture_2d<f32>; // the coefficients, or what the first sum has made of them
@group(0) @binding(1) var sea: texture_2d<f32>;
@group(0) @binding(2) var<storage, read> places: array<Place>;
@group(0) @binding(3) var map: texture_storage_2d<rgba32float, write>;     // in the end: height, shift x, shift z, height of the sea alone
@group(0) @binding(4) var carried: texture_storage_2d<rgba16float, write>; // the shift again, so that a sampler can blend it

const K = 3.14159265 / 10.0; // wavenumber of the first mode

fn times(a: Four, b: Four) -> Four {
    return Four(a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]);
}

// The sums hold what belongs to the first part of all four texels, then to the second, and so on

@compute @workgroup_size(8, 8)
fn tank_x(@builtin(global_invocation_id) at: vec3u) {
    let r = places[at.x].tank;
    var e = Four(vec4f(1.0), vec4f(0.0));
    var s = mat4x4f();
    for (var m = 0; m < MODES; m++) {
        let f = textureLoad(tank, vec2i(m, i32(at.y)), 0);
        s[0] += f.x * e[0];
        s[1] -= f32(m) * K * f.y * e[1];
        s[2] += f.y * e[0];
        e = times(e, r);
    }
    let texels = transpose(s);
    for (var i = 0u; i < 4; i++) {
        textureStore(map, vec2u(4 * at.x + i, at.y), texels[i]);
    }
}

fn sea_sum(middle: vec2i, stride: vec2i, four: u32) -> mat4x4f {
    let r = places[four].sea;
    var e = places[four].first;
    var s = mat4x4f();
    for (var i = -REACH; i <= REACH; i++) {
        let f = textureLoad(sea, middle + stride * i, 0);
        s[0] += f.x * e[0] - f.y * e[1];
        s[1] += f.x * e[1] + f.y * e[0];
        s[2] += f.z * e[0] - f.w * e[1];
        s[3] += f.z * e[1] + f.w * e[0];
        e = times(e, r);
    }
    return s;
}
@compute @workgroup_size(8, 8)
fn sea_x(@builtin(global_invocation_id) at: vec3u) {
    let texels = transpose(sea_sum(vec2i(32, 32 - REACH + i32(at.y)), vec2i(1, 0), at.x));
    for (var i = 0u; i < 4; i++) {
        textureStore(map, vec2u(4 * at.x + i, at.y), texels[i]);
    }
}

fn keep(at: vec3u, s: mat4x4f) {
    let texels = transpose(s);
    for (var i = 0u; i < 4; i++) {
        let place = vec2u(at.x, 4 * at.y + i);
        textureStore(map, place, texels[i]);
        textureStore(carried, place, texels[i].yzzz);
    }
}
@compute @workgroup_size(8, 8)
fn long_z(@builtin(global_invocation_id) at: vec3u) {
    let r = places[at.y].tank;
    var e = Four(vec4f(1.0), vec4f(0.0));
    var s = sea_sum(vec2i(i32(at.x), REACH), vec2i(0, 1), at.y);
    for (var n = 0; n < MODES; n++) {
        let f = textureLoad(tank, vec2i(i32(at.x), n), 0);
        s[0] += f.x * e[0];
        s[1] += f.y * e[0];
        s[2] -= f32(n) * K * f.z * e[1];
        e = times(e, r);
    }
    keep(at, s);
}
@compute @workgroup_size(8, 8)
fn short_z(@builtin(global_invocation_id) at: vec3u) {
    keep(at, sea_sum(vec2i(i32(at.x), REACH), vec2i(0, 1), at.y));
}

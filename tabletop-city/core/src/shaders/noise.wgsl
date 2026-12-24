// A block of noise that repeats in all directions: billows on a grid, then round lumps of three sizes.

@group(0) @binding(0) var out: texture_storage_3d<rgba16float, write>;

fn random(p: vec3f) -> vec3f {
    let q = vec3f(
        dot(p, vec3f(127.1, 311.7, 74.7)),
        dot(p, vec3f(269.5, 183.3, 246.1)),
        dot(p, vec3f(113.5, 271.9, 124.6)),
    );
    return fract(sin(q) * 43758.5453);
}
fn rest(p: vec3f, y: f32) -> vec3f {
    return p - y * floor(p / y);
}
fn gradient_noise(p: vec3f, period: f32) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * f * (f * (f * 6. - 15.) + 10.);
    var r = 0.;
    for (var k = 0u; k < 8u; k++) {
        let o = vec3f(f32(k & 1u), f32((k >> 1u) & 1u), f32((k >> 2u) & 1u));
        let g = random(rest(i + o, period)) * 2. - 1.;
        let w = mix(1. - u, u, o);
        r += w.x * w.y * w.z * dot(g, f - o);
    }
    return r;
}
// 1 at scattered points, less further away from them.
fn lumps(p: vec3f, period: f32) -> f32 {
    let i = floor(p);
    let f = fract(p);
    var d = 1.;
    for (var x = -1; x <= 1; x++) {
        for (var y = -1; y <= 1; y++) {
            for (var z = -1; z <= 1; z++) {
                let o = vec3f(f32(x), f32(y), f32(z));
                let q = o + random(rest(i + o, period) + 17.) - f;
                d = min(d, dot(q, q));
            }
        }
    }
    return 1. - sqrt(d);
}

@compute @workgroup_size(4, 4, 4)
fn cs(@builtin(global_invocation_id) id: vec3u) {
    let p = (vec3f(id) + .5) / vec3f(textureDimensions(out));
    var billow = 0.;
    var share = .5;
    var period = 4.;
    for (var i = 0; i < 4; i++) {
        billow += share * gradient_noise(p * period, period);
        period *= 2.;
        share *= .5;
    }
    billow = saturate(billow * .9 + .5);
    let a = lumps(p * 4., 4.);
    let b = lumps(p * 8., 8.);
    let c = lumps(p * 16., 16.);
    let all = a * .625 + b * .25 + c * .125;
    let mixed = saturate((billow - (all - 1.) * .55) / 1.55);
    textureStore(out, id, vec4f(mixed, a * .6 + b * .4, b * .6 + c * .4, billow));
}

// The last steps: the glow around what is bright, how much light the eye lets in, and from light to the colours of the screen.

struct Post {
    // pixels of the picture, and of the screen
    size: vec4f,
    // how much of a new measurement counts, how bright all is wanted, seconds for the grain, how strong the glow is
    how: vec4f,
    // how much is still to be seen of the picture before; how bright all is: 0 is black; and how wet the eyes are: 1 just after a
    // splash, 0 a little later
    more: vec4f,
}
@group(0) @binding(0) var<uniform> post_: Post;
@group(0) @binding(1) var picture: texture_2d<f32>;
@group(0) @binding(2) var glow: texture_2d<f32>;
@group(0) @binding(3) var measured: texture_2d<f32>;
@group(0) @binding(4) var smooth_: sampler;
// the picture before, with its glow, and how bright it was
@group(1) @binding(0) var old_picture: texture_2d<f32>;
@group(1) @binding(1) var old_glow: texture_2d<f32>;
@group(1) @binding(2) var old_measured: texture_2d<f32>;

struct Whole { @builtin(position) clip: vec4f, @location(0) uv: vec2f }
@vertex
fn whole(@builtin(vertex_index) i: u32) -> Whole {
    let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return Whole(vec4f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), uv);
}

// The whole picture on a small one that always has the same size, however large the finished one is: so nothing gets brighter when
// that changes.
@fragment
fn shrink(in: Whole) -> @location(0) vec4f {
    let step_ = vec2f(fwidth(in.uv.x), fwidth(in.uv.y));
    var sum = vec4f(0.0);
    for (var k = 0; k < 36; k++) {
        let o = (vec2f(f32(k % 6), f32(k / 6)) + 0.5) / 6.0 - 0.5;
        let c = unsqueeze(textureSampleLevel(picture, smooth_, in.uv + o * step_, 0.0).xyz);
        // single very bright pixels would make the glow flicker
        sum += vec4f(c, 1.0) / (1.0 + bright(c) * 0.25);
    }
    return vec4f(sum.xyz / sum.w, 1.0);
}
@fragment
fn halve(in: Whole) -> @location(0) vec4f {
    let p = 1.0 / vec2f(textureDimensions(picture));
    var c = textureSampleLevel(picture, smooth_, in.uv, 0.0).xyz * 0.25;
    for (var k = 0; k < 4; k++) {
        let s = vec2f(f32(k & 1), f32(k >> 1u)) * 2.0 - 1.0;
        c += textureSampleLevel(picture, smooth_, in.uv + s * p, 0.0).xyz * 0.125;
        let e = select(vec2f(s.x, 0.0), vec2f(0.0, s.x), k > 1) * 2.0;
        c += textureSampleLevel(picture, smooth_, in.uv + e * p, 0.0).xyz * 0.0625;
    }
    return vec4f(c, 1.0);
}
@fragment
fn grow(in: Whole) -> @location(0) vec4f {
    let p = 1.0 / vec2f(textureDimensions(picture));
    var c = vec3f(0.0);
    for (var k = 0; k < 9; k++) {
        let o = vec2i(k % 3, k / 3) - 1;
        c += textureSampleLevel(picture, smooth_, in.uv + vec2f(o) * p, 0.0).xyz * f32((2 - abs(o.x)) * (2 - abs(o.y))) / 16.0;
    }
    return vec4f(c, 1.0);
}

// How bright it is, as the eye sees it: the mean of the logarithms. Mixed into what it was before.
@fragment
fn measure(in: Whole) -> @location(0) vec4f {
    let size = vec2i(textureDimensions(picture));
    var sum = vec2f(0.0);
    for (var i = 0; i < min(size.x * size.y, 1024); i++) {
        let at = vec2i(i % size.x, i / size.x);
        let off = (vec2f(at) + 0.5) / vec2f(size) - 0.5;
        let w = 1.0 - 1.2 * dot(off, off);
        sum += vec2f(log2(max(bright(textureLoad(picture, at, 0).xyz), 0.0004)), 1.0) * w;
    }
    let share = post_.how.x;
    return vec4f(sum.x / sum.y * share, 0.0, 0.0, share);
}
// The eye gets used to the dark, but not all the way: dark rooms stay darker than others.
fn exposure(measured_: f32) -> f32 { return post_.how.y * exp2(-0.62 * (measured_ + 0.7)); }

// From light to what a screen shows: some contrast in the middle, and from there a long way up to white, so that nets of light can
// still be seen where the sun shines on them.
fn film(x: vec3f) -> vec3f {
    let v = 0.198 * pow(max(x, vec3f(1e-6)) / 0.18, vec3f(1.25));
    return min(v * (1.0 + v / 81.0) / (1.0 + v), vec3f(1.0));
}
fn srgb(c: vec3f) -> vec3f {
    return select(1.055 * pow(max(c, vec3f(0.0031308)), vec3f(1.0 / 2.4)) - 0.055, 12.92 * c, c < vec3f(0.0031308));
}

// Water that runs down in front of the eyes: how high it stands at a point.
fn film_of_water(p: vec2f) -> f32 {
    let run = vec2f(p.x * 6.0, p.y * 2.2 + 5.0 * post_.more.z);
    return noise(run) + 0.5 * noise(run * 2.7 + 3.0);
}
// How much foam there is. It tears, and sinks.
fn foam(p: vec2f) -> f32 {
    let gone = 1.0 - post_.more.z;
    let q = p + vec2f(0.0, -0.5 * gone * gone);
    let f = 0.55 * noise(q * 4.0) + 0.3 * noise(q * 11.0 + 5.0) + 0.15 * noise(q * 34.0 + 9.0);
    let least = -0.3 + 2.4 * gone + 0.25 * (0.5 - p.y);
    return smoothstep(least, least + 0.3, f);
}

@fragment
fn post(in: Whole) -> @location(0) vec4f {
    var uv = in.uv;
    var white = 0.0;
    if (post_.more.z > 0.0) {
        let p = vec2f(uv.x * post_.size.x * post_.size.w, uv.y);
        let e = 0.01;
        let h = film_of_water(p);
        uv += vec2f(film_of_water(p + vec2f(e, 0.0)) - h, film_of_water(p + vec2f(0.0, e)) - h) / e * 0.022 * post_.more.z;
        white = foam(p);
    }
    var c = unsqueeze(textureSampleLevel(picture, smooth_, uv, 0.0).xyz);
    let around = textureSampleLevel(glow, smooth_, uv, 0.0).xyz / 6.0;
    c = mix(c, around, post_.how.w);
    // foam is as bright as all that is around
    c = mix(c, (around + bright(around)) * vec3f(0.62, 0.68, 0.68), white * 0.92);
    c *= exposure(textureLoad(measured, vec2i(0), 0).x);
    let before = post_.more.x;
    if (before > 0.0) {
        var old = unsqueeze(textureSampleLevel(old_picture, smooth_, in.uv, 0.0).xyz);
        old = mix(old, textureSampleLevel(old_glow, smooth_, in.uv, 0.0).xyz / 6.0, post_.how.w);
        c = mix(c, old * exposure(textureLoad(old_measured, vec2i(0), 0).x), before);
    }
    c *= post_.more.y;
    let off = in.uv - 0.5;
    c *= 1.0 - 0.45 * dot(off, off);
    let by = above(c);
    c /= by;
    // a colour of its own for each channel, but some of it stays as it was: so water keeps its hue where it is bright
    let y = max(bright(c), 1e-5);
    c = mix(film(c), c / y * film(vec3f(y)), 0.4);
    c = srgb(saturate(c));
    let grain = hash(in.clip.xy + post_.how.z * 61.0) + hash(in.clip.yx + post_.how.z * 47.0 + 11.0) - 1.0;
    return vec4f(brighter(c, by) + grain * 0.0065, 1.0);
}

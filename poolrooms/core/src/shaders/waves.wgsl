// Small waves on the water, and the net of light they make. All pools share one square of water, `NET` tiles wide, that repeats.
// A wave is a lens: where the surface bulges, light comes together under it. So a sheet of light, cut into small triangles, is laid
// on the water, every corner is moved to where the light that passes there ends up, and each triangle is as bright as it has become
// smaller. Where the sheet folds over itself, the light adds up. That is done for lenses of eight strengths, which stand for how
// deep the floor or how far the ceiling is.

struct Waves {
    // across and along, where it is in its course, and how steep it is; as many for each of four sizes, the largest first
    all: array<vec4f, 4u * WAVES>,
    // for each strength of a lens: how much each size of wave counts
    lens: array<vec4f, 8>,
    // how strong the lenses are
    strength: array<vec4f, 2>,
    // how many squares wide the sheet is, pixels of the picture, and how far the sheet reaches over it on each side, as a share of it
    more: vec4f,
}
@group(0) @binding(0) var<uniform> waves: Waves;
@group(1) @binding(0) var coarse_: texture_2d<f32>;
@group(1) @binding(1) var fine_: texture_2d<f32>;

struct Whole { @builtin(position) clip: vec4f, @location(0) uv: vec2f }
@vertex
fn whole(@builtin(vertex_index) i: u32) -> Whole {
    let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return Whole(vec4f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), uv);
}

struct Slopes { @location(0) coarse_: vec4f, @location(1) fine_: vec4f }
@fragment
fn slopes(in: Whole) -> Slopes {
    let p = in.uv * NET;
    var out: Slopes;
    for (var i = 0u; i < WAVES; i++) {
        let a = waves.all[i];
        let b = waves.all[i + WAVES];
        let c = waves.all[i + 2u * WAVES];
        let d = waves.all[i + 3u * WAVES];
        let s = cos(vec4f(dot(a.xy, p) + a.z, dot(b.xy, p) + b.z, dot(c.xy, p) + c.z, dot(d.xy, p) + d.z));
        out.coarse_ += vec4f(normalize(a.xy) * (s.x * a.w), normalize(b.xy) * (s.y * b.w));
        out.fine_ += vec4f(normalize(c.xy) * (s.z * c.w), normalize(d.xy) * (s.w * d.w));
    }
    return out;
}

struct Drape { @builtin(position) clip: vec4f, @location(0) from_: vec2f, @location(1) @interpolate(flat) which: u32 }
@vertex
fn drape(@builtin(vertex_index) i: u32, @builtin(instance_index) which: u32) -> Drape {
    let across = u32(waves.more.x) + 1u;
    // a little wider than the square, so that light comes in from all sides
    let wide = 1.0 + 2.0 * waves.more.z;
    let from_ = (vec2f(f32(i % across), f32(i / across)) / waves.more.x * wide - waves.more.z) * NET;
    let size = vec2i(textureDimensions(coarse_));
    let g = from_ / NET * vec2f(size) - 0.5;
    let base = vec2i(floor(g));
    let f = fract(g);
    var a = vec4f(0.0);
    var b = vec4f(0.0);
    let mask = size - 1;
    let w = vec4f((1.0 - f.x) * (1.0 - f.y), f.x * (1.0 - f.y), (1.0 - f.x) * f.y, f.x * f.y);
    a = textureLoad(coarse_, base & mask, 0) * w.x + textureLoad(coarse_, (base + vec2i(1, 0)) & mask, 0) * w.y
        + textureLoad(coarse_, (base + vec2i(0, 1)) & mask, 0) * w.z + textureLoad(coarse_, (base + vec2i(1, 1)) & mask, 0) * w.w;
    b = textureLoad(fine_, base & mask, 0) * w.x + textureLoad(fine_, (base + vec2i(1, 0)) & mask, 0) * w.y
        + textureLoad(fine_, (base + vec2i(0, 1)) & mask, 0) * w.z + textureLoad(fine_, (base + vec2i(1, 1)) & mask, 0) * w.w;
    let share = waves.lens[which];
    let slope = a.xy * share.x + a.zw * share.y + b.xy * share.z + b.zw * share.w;
    let to = from_ + slope * waves.strength[which >> 2u][which & 3u];
    let uv = to / NET;
    return Drape(vec4f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), from_, which);
}
@fragment
fn gleam(in: Drape) -> @location(0) vec4f {
    let a = dpdx(in.from_);
    let b = dpdy(in.from_);
    let pixel = NET / waves.more.y;
    let light = min(abs(a.x * b.y - a.y * b.x) / (pixel * pixel), 60.0);
    let k = in.which & 3u;
    return vec4f(select(0.0, light, k == 0u), select(0.0, light, k == 1u), select(0.0, light, k == 2u), select(0.0, light, k == 3u));
}

// The same at half the size.
@group(0) @binding(0) var first: texture_2d<f32>;
@group(0) @binding(1) var second: texture_2d<f32>;
struct Both { @location(0) first: vec4f, @location(1) second: vec4f }
@fragment
fn halve(in: Whole) -> Both {
    let at = vec2i(in.clip.xy) * 2;
    var out: Both;
    for (var k = 0; k < 4; k++) {
        let o = at + vec2i(k & 1, k >> 1u);
        out.first += textureLoad(first, o, 0) * 0.25;
        out.second += textureLoad(second, o, 0) * 0.25;
    }
    return out;
}

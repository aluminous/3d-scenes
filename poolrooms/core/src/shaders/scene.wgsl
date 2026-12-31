// Everything one sees: tiles, lights and water. The same surfaces are drawn up to three times: what is under water into a picture of
// its own, what stands above it upside down into another one, for the reflections, and then all of it as it is.

struct View {
    clip: mat4x4f,
    // w: how wide a pixel is one tile away
    eye: vec4f,
    // which way it looks. w: 0 for the picture itself, 1 for the mirrored one, 2 for the one under water
    ahead: vec4f,
    // the sun as in `bake.wgsl`, and the way into its shadow map
    sun: vec4f,
    sun_under: vec4f,
    sunlight: vec4f,
    shade: mat4x4f,
    // width and height in pixels, and one divided by them
    size: vec4f,
    // how high the waves are; how thick the air is, for each tile; how much light the eye lets in
    ways: vec4f,
}
// of each chunk: where it is (x, z), the layer of its light, and a number of its own
struct Places { all: array<vec4f, 64> }

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var<uniform> tables: Tables;
@group(0) @binding(2) var<uniform> places: Places;
@group(0) @binding(3) var light_: texture_2d_array<f32>;
@group(0) @binding(4) var path_: texture_2d_array<f32>;
@group(0) @binding(5) var net_a: texture_2d<f32>;
@group(0) @binding(6) var net_b: texture_2d<f32>;
@group(0) @binding(7) var coarse_: texture_2d<f32>;
@group(0) @binding(8) var fine_: texture_2d<f32>;
@group(0) @binding(9) var shade_: texture_depth_2d;
@group(0) @binding(10) var smooth_: sampler;
@group(0) @binding(11) var again: sampler;
@group(0) @binding(12) var compare_: sampler_comparison;

const DENSE = 1.333;
const NEAR = 0.4;

// ---- water ----

// Where light passes the surface on its way from high above it, `flat_` away, to something deep under it. See `bake.wgsl`.
fn bend(high: f32, deep: f32, flat_: f32) -> f32 {
    var x = flat_ * high / (high + deep * 0.75);
    for (var k = 0; k < 4; k++) {
        let t = x / high;
        let sin2 = t * t / (1.0 + t * t);
        let under = 1.0 / sqrt(DENSE * DENSE - sin2);
        let miss = x + deep * sqrt(sin2) * under - flat_;
        let c = 1.0 - sin2;
        let slope = 1.0 + deep / high * DENSE * DENSE * under * under * under * c * sqrt(c);
        x = clamp(x - miss / slope, 0.0, flat_);
    }
    return x;
}
// Where the eye sees something that is under water, if the water is still. As far behind the surface as it is.
fn seems(p: vec3f) -> vec3f {
    let high = view.eye.y;
    if (p.y >= 0.0 || high <= 0.01) { return p; }
    let way = p.xz - view.eye.xz;
    let long = length(way);
    let x = bend(high, -p.y, long);
    let q = vec3f(view.eye.x + way.x * x / max(long, 1e-4), 0.0, view.eye.z + way.y * x / max(long, 1e-4));
    return q + normalize(q - view.eye.xyz) * distance(p, q);
}
// The net of light that waves throw. `q`: where the light passes the water. `lens`: how strong a lens they are, see `waves.rs`.
// `blur`: how far the light of one source is spread there. 1 on average.
fn water_light(q: vec2f, lens: f32, blur: f32) -> f32 {
    let k = log2(max(lens, 1e-3) / 0.2) / log2(2.2);
    let at = vec4f(clamp(k, 0.0, 7.0));
    let a = max(1.0 - abs(at - vec4f(0.0, 1.0, 2.0, 3.0)), vec4f(0.0));
    let b = max(1.0 - abs(at - vec4f(4.0, 5.0, 6.0, 7.0)), vec4f(0.0));
    let pixels = f32(textureDimensions(net_a).x) / 32.0;
    let level = log2(max(blur * pixels, 1.0));
    let uv = q / 32.0;
    let net = dot(textureSampleLevel(net_a, again, uv, level), a) + dot(textureSampleLevel(net_b, again, uv, level), b);
    return mix(1.0, net, smoothstep(-2.5, 0.0, k) * saturate(1.4 - level * 0.14));
}

// ---- sun ----

fn sunny(p: vec3f) -> f32 {
    let at = view.shade * vec4f(p, 1.0);
    let uv = at.xy * vec2f(0.5, -0.5) + 0.5;
    if (any(abs(at.xy) > vec2f(0.995))) { return 0.0; }
    let texel = 1.0 / vec2f(textureDimensions(shade_));
    var sum = 0.0;
    for (var k = 0; k < 4; k++) {
        let o = vec2f(f32(k & 1), f32(k >> 1u)) - 0.5;
        sum += textureSampleCompareLevel(shade_, compare_, uv + o * texel * 1.6, at.z);
    }
    return sum * 0.25;
}

// ---- tiles ----

struct Corner {
    @location(0) at: vec4i,
    @location(1) up: vec4f,
    @location(2) along: vec4f,
    @location(3) tile: vec2i,
    @location(4) light: vec2u,
    @location(5) marks: vec4u,
}
struct Surface {
    @builtin(position) clip: vec4f,
    @location(0) at: vec3f,
    @location(1) up: vec3f,
    @location(2) along: vec3f,
    @location(3) tile: vec2f,
    @location(4) light: vec2f,
    @location(5) @interpolate(flat) marks: vec4u,
    // the layer of its light, a number for the chunk, and for lights how wide and high they are
    @location(6) @interpolate(flat) more: vec4f,
}
@vertex
fn surface(in: Corner, @builtin(instance_index) which: u32) -> Surface {
    let place = places.all[which];
    var out: Surface;
    out.at = vec3f(in.at.xyz) / 256.0 + vec3f(place.x, 0.0, place.y);
    out.up = in.up.xyz;
    out.along = in.along.xyz;
    out.tile = vec2f(in.tile) / 128.0;
    out.light = vec2f(in.light) / 128.0;
    out.marks = in.marks;
    out.more = vec4f(place.z, place.w, in.up.w * 127.0, in.along.w * 127.0);
    var seen = out.at;
    if (view.ahead.w == 1.0) { seen.y = -seen.y; }
    if (view.ahead.w == 2.0) { seen = seems(seen); }
    out.clip = view.clip * vec4f(seen, 1.0);
    return out;
}

// How much of a pixel `w` wide joints cover that lie at every whole number and are `g` wide.
fn joints(x: vec2f, w: vec2f, g: vec2f) -> vec2f {
    let a = x + g * 0.5 - w * 0.5;
    let b = a + w;
    return (floor(b) * g + min(fract(b), g) - floor(a) * g - min(fract(a), g)) / w;
}

struct Tile {
    // which one it is, a number between 0 and 1 of its own for each of three things, and how much of the pixel is joint
    own: vec3f,
    joint: f32,
    // how far it leans because of its rounded edge
    lean: vec2f,
    // how clearly single tiles can be seen
    clear: f32,
}
fn tile_at(p: vec2f, wide: vec2f, plan: vec4f, seed: f32) -> Tile {
    var out: Tile;
    let size = plan.xy;
    var q = p / size;
    let row = floor(q.y);
    q.x += plan.z / size.x * (row - 2.0 * floor(row * 0.5));
    let w = max(wide / size, vec2f(1e-4));
    let g = plan.w / size;
    let j = joints(q, w, g);
    out.joint = 1.0 - (1.0 - j.x) * (1.0 - j.y);
    out.own = hash3(floor(q) + seed * vec2f(157.0, 311.0));
    out.clear = saturate(1.6 - max(w.x, w.y) * 2.2);
    // the glaze runs down towards the edges
    let to = (fract(q) - 0.5) * size;
    let edge = size * 0.5 - plan.w * 0.5 - abs(to);
    let round_ = 0.06;
    let near = saturate(1.0 - edge / round_);
    out.lean = sign(to) * near * near * 0.55 * saturate(1.0 - max(wide.x, wide.y) / 0.05);
    return out;
}

fn haze(c: vec3f, far: f32) -> vec3f {
    return c;
}
// A little noise hides the steps between the shades that ten bits can tell apart.
fn finish(c: vec3f, a: f32, at: vec2f) -> vec4f { return vec4f(squeeze(c) + (hash(at) - 0.5) / 1023.0, a); }

@fragment
fn tiles(in: Surface) -> @location(0) vec4f {
    let to_eye = view.eye.xyz - in.at;
    let far = length(to_eye);
    let wide = fwidth(in.tile);
    let up = normalize(in.up);
    if ((in.marks.w & 128u) != 0u) { return finish(glowing(in, wide), 1.0, in.clip.xy); }

    let plan = tables.layouts[in.marks.y];
    var colour = tables.colours[in.marks.x];
    // bands of another colour
    let row = in.at.y - up.y * 0.01;
    if ((in.marks.w & 1u) != 0u && abs(up.y) < 0.5 && row > -1.0 && row < 1.0) { colour = tables.colours[in.marks.z]; }
    if ((in.marks.w & 2u) != 0u && abs(up.y) < 0.5) {
        let storey = row - select(0.0, 24.0, row > 24.0);
        if (storey > 8.0 && storey < 9.0) { colour = tables.colours[in.marks.z]; }
    }
    let t = tile_at(in.tile, wide, plan, in.more.y + dot(up, vec3f(3.0, 5.0, 7.0)));
    var base = colour.xyz * (1.0 + (t.own.x - 0.5) * 0.10 * t.clear);
    let plain_ = plan.w == 0.0;
    if (!plain_) { base = mix(base, mix(vec3f(0.42, 0.41, 0.38), colour.xyz, 0.15), t.joint); }

    // the light that lies on it, and what of it comes by way of the water
    let uv = in.light / f32(textureDimensions(light_).x);
    let layer = i32(in.more.x);
    let l = textureSampleLevel(light_, smooth_, uv, layer, 0.0);
    let way = textureSampleLevel(path_, smooth_, uv, layer, 0.0);
    let pixel = far * view.eye.w / max(abs(dot(up, to_eye / far)), 0.15);
    var light = l.xyz;
    if (l.w > 0.002) {
        light *= 1.0 + l.w * (water_light(in.at.xz + way.xy, way.z, max(way.w * 0.25, pixel)) - 1.0);
    }
    if (view.sunlight.w > 0.0) {
        if (in.at.y >= 0.0) {
            let c = dot(up, view.sun.xyz);
            if (c > 0.0) { light += view.sunlight.xyz * (c * sunny(in.at + up * 0.05)); }
        } else {
            let c = dot(up, view.sun_under.xyz);
            if (c > 0.0) {
                let long = -in.at.y / view.sun_under.y;
                let q = in.at + view.sun_under.xyz * long;
                let s = sunny(vec3f(q.x, 0.03, q.z));
                if (s > 0.0) {
                    let net = water_light(q.xz, 0.25 * long, max(0.02 + long * 0.012, pixel));
                    light += view.sunlight.xyz * exp(-ABSORB * long) * (0.97 * c * view.sun.y / view.sun_under.y * s * net);
                }
            }
        }
    }
    var c = base * light;
    if (in.at.y < 0.0) {
        // the way through the water to the eye
        let long = distance(in.at, seen_through(in.at));
        let away = exp(-ABSORB * long);
        c = c * away + light * (1.0 - away) * vec3f(0.02, 0.10, 0.11);
    }
    return finish(haze(c, far), 1.0, in.clip.xy);
}
// Where the eye looks through the surface to see something under it.
fn seen_through(p: vec3f) -> vec3f {
    let way = p.xz - view.eye.xz;
    let long = max(length(way), 1e-4);
    let x = bend(max(view.eye.y, 0.01), -p.y, long);
    return vec3f(view.eye.x + way.x * x / long, 0.0, view.eye.z + way.y * x / long);
}

// Lights: panels of frosted glass, windows with bars, the sky.
fn glowing(in: Surface, wide: vec2f) -> vec3f {
    let glow = tables.glows[in.marks.x];
    let size = in.more.zw;
    let kind = i32(glow.w);
    // bars at every eighth tile, and a frame around all of it
    let bars = joints(in.tile / 8.0, max(wide / 8.0, vec2f(1e-4)), vec2f(0.045));
    let rim = min(min(in.light.x, size.x - in.light.x), min(in.light.y, size.y - in.light.y));
    let frame = 1.0 - smoothstep(0.30, 0.30 + max(wide.x, wide.y), rim);
    let dark = max(1.0 - (1.0 - bars.x) * (1.0 - bars.y), frame);
    var c = glow.xyz;
    if (kind == 0) {
        // a tube or the day behind frosted glass: a little brighter in the middle of every pane
        let p = abs(fract(in.tile / 8.0) - 0.5) * 2.0;
        c *= 1.08 - 0.16 * dot(p * p, vec2f(0.5));
    }
    return mix(c, c * 0.10 + 0.06, dark);
}

// ---- the surface of the water ----

@group(1) @binding(0) var mirror: texture_2d<f32>;
@group(1) @binding(1) var mirror_depth: texture_depth_2d;
@group(1) @binding(2) var under: texture_2d<f32>;
@group(1) @binding(3) var under_depth: texture_depth_2d;

struct Water {
    @builtin(position) clip: vec4f,
    @location(0) at: vec3f,
}
@vertex
fn pool(@location(0) at: vec2f, @builtin(instance_index) which: u32) -> Water {
    let p = vec3f(at.x, 0.0, at.y) + vec3f(places.all[which].x, 0.0, places.all[which].y);
    return Water(view.clip * vec4f(p, 1.0), p);
}

fn slope_at(p: vec2f, pixel: f32) -> vec2f {
    let uv = p / 32.0;
    // waves smaller than a pixel do not count
    let seen = saturate(1.3 - pixel * vec4f(0.10, 0.28, 0.6, 1.2));
    let a = textureSampleLevel(coarse_, again, uv, 0.0);
    let b = textureSampleLevel(fine_, again, uv, 0.0);
    return a.xy * seen.x + a.zw * seen.y + b.xy * seen.z + b.zw * seen.w;
}
fn on_screen(p: vec3f) -> vec2f {
    let c = view.clip * vec4f(p, 1.0);
    return c.xy / c.w * vec2f(0.5, -0.5) + 0.5;
}
// How far away something is along the line of sight `v`, from its depth.
fn far_away(depth: f32, v: vec3f) -> f32 { return NEAR / max(depth, 1e-6) / dot(v, view.ahead.xyz); }

@fragment
fn water(in: Water) -> @location(0) vec4f {
    let p = in.at;
    let v = normalize(p - view.eye.xyz);
    let far = distance(p, view.eye.xyz);
    let pixel = far * view.eye.w / max(-v.y, 0.04);
    let slope = slope_at(p.xz, pixel);
    let n = normalize(vec3f(-slope.x, 1.0, -slope.y));
    let uv = in.clip.xy * view.size.zw;

    // what is mirrored: first how far away it is if the water is still, then where the wave sends the eye instead
    let there = vec2f(textureDimensions(mirror_depth));
    let still = far_away(textureLoad(mirror_depth, vec2i(uv * there), 0), v) - far;
    var r = reflect(v, n);
    r.y = max(r.y, 0.015);
    let q = p + r * clamp(still, 0.0, 200.0);
    let above = unsqueeze(textureSampleLevel(mirror, smooth_, on_screen(vec3f(q.x, -q.y, q.z)), 0.0).xyz);

    // and what lies under it
    let deep = far_away(textureLoad(under_depth, vec2i(uv * vec2f(textureDimensions(under_depth))), 0), v) - far;
    let w = refract(v, n, 1.0 / DENSE);
    let bottom = p + w * clamp(deep, 0.0, 100.0);
    var below = textureSampleLevel(under, smooth_, on_screen(seems(vec3f(bottom.x, min(bottom.y, -0.01), bottom.z))), 0.0);
    if (below.w < 0.9) { below = textureSampleLevel(under, smooth_, uv, 0.0); }

    let share = fresnel(max(dot(-v, n), 0.0));
    var c = mix(unsqueeze(below.xyz), above, share);
    return finish(c, 1.0, in.clip.xy);
}

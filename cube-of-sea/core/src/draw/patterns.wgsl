// Tiling patterns, drawn once at the start.

const PI = 3.14159265;

fn hash(p: vec2i, n: i32, seed: u32) -> u32 {
    let q = (vec2u(((p % n) + n) % n) + seed * 131u) * vec2u(1597334673u, 3812015801u);
    let h = (q.x ^ q.y) * 1597334673u;
    return (h ^ (h >> 15u)) * 2246822519u;
}
fn dice(p: vec2i, n: i32, seed: u32) -> vec2f {
    let h = hash(p, n, seed);
    return vec2f(f32(h & 0xffffu), f32(h >> 16u)) / 65535.0;
}
fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let t = saturate((x - a) / (b - a));
    return t * t * (3.0 - 2.0 * t);
}
/// Distance to the nearest and the second nearest of the points strewn over n x n cells.
fn cells(uv: vec2f, n: i32, seed: u32) -> vec2f {
    let p = uv * f32(n);
    let i = vec2i(floor(p));
    let f = p - vec2f(i);
    var near = vec2f(8.0);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let r = vec2f(f32(x), f32(y)) + 0.08 + 0.84 * dice(i + vec2i(x, y), n, seed) - f;
            let d = dot(r, r);
            if d < near.x {
                near = vec2f(d, near.x);
            } else if d < near.y {
                near.y = d;
            }
        }
    }
    return sqrt(near);
}
fn slope(i: vec2i, f: vec2f, n: i32, seed: u32) -> f32 {
    let t = dice(i, n, seed).x * 2.0 * PI;
    return dot(vec2f(cos(t), sin(t)), f);
}
fn perlin(uv: vec2f, n: i32, seed: u32) -> f32 {
    let p = uv * f32(n);
    let i = vec2i(floor(p));
    let f = p - vec2f(i);
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    return mix(mix(slope(i, f, n, seed), slope(i + vec2i(1, 0), f - vec2f(1.0, 0.0), n, seed), u.x),
               mix(slope(i + vec2i(0, 1), f - vec2f(0.0, 1.0), n, seed), slope(i + vec2i(1, 1), f - vec2f(1.0, 1.0), n, seed), u.x), u.y);
}

struct Screen {
    @builtin(position) at: vec4f,
    @location(0) uv: vec2f,
}
@vertex
fn screen(@builtin(vertex_index) i: u32) -> Screen {
    let uv = vec2f(f32((i << 1) & 2), f32(i & 2));
    return Screen(vec4f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 1.0, 1.0), uv);
}

/// r: foam lace, g: fine bubbles, b: soft clouds, a: fine grain
@fragment
fn noise(in: Screen) -> @location(0) vec4f {
    let uv = in.uv;
    let w = uv + 0.018 * vec2f(perlin(uv, 6, 3u), perlin(uv, 6, 4u));
    let c1 = cells(w, 8, 11u);
    let c2 = cells(w, 19, 12u);
    let c3 = cells(uv, 43, 13u);
    let web = min(min((c1.y - c1.x) * 1.35, 0.22 + (c2.y - c2.x) * 1.1), 0.5 + (c3.y - c3.x));
    let bubbles = 0.6 * ramp(0.55, 0.1, cells(uv, 70, 21u).x) + 0.4 * ramp(0.5, 0.1, cells(uv, 118, 22u).x);
    var cloud = 0.0;
    var a = 0.5;
    for (var i = 0u; i < 5; i++) {
        cloud += a * perlin(uv, 4 << i, 31u + i);
        a *= 0.55;
    }
    var grain = 0.0;
    a = 0.5;
    for (var i = 0u; i < 4; i++) {
        grain += a * perlin(uv, 24 << i, 41u + i);
        a *= 0.75;
    }
    return vec4f(saturate(web), bubbles, 0.5 + cloud * 0.9, 0.5 + grain * 0.75);
}

// Sand, seen from above. r: how light each grain is, g and b: slope of its surface, a: height of small wind ripples.
// Every size of grain has its share, so that it looks like sand from near and from far.

/// Height and lightness of the nearest grain, and which way it slopes.
fn grains(uv: vec2f, n: i32, seed: u32) -> vec4f {
    let p = uv * f32(n);
    let i = vec2i(floor(p));
    let f = p - vec2f(i);
    var towards = vec2f(0.0);
    var best = 8.0;
    var at = i;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let c = i + vec2i(x, y);
            let r = vec2f(f32(x), f32(y)) + 0.1 + 0.8 * dice(c, n, seed) - f;
            let d = dot(r, r);
            if d < best {
                best = d;
                towards = r;
                at = c;
            }
        }
    }
    let light = dice(at, n, seed + 7u).x;
    let shown = select(select(1.2 * (light - 0.5), 1.3, light > 0.93), -1.7, light < 0.07); // a few dark minerals and bits of white shell
    return vec4f(max(1.0 - best * 1.6, 0.0), shown, -towards);
}
/// The same trick as for the seabed (see sand.rs), with waves that repeat with the tile.
fn wind_ripples(uv: vec2f) -> f32 {
    let at = uv + 0.012 * vec2f(perlin(uv, 5, 91u), perlin(uv, 5, 92u));
    var s = vec2f(0.0);
    for (var i = 0; i < 20; i++) {
        let r = dice(vec2i(i, 3), 64, 93u);
        let q = dice(vec2i(i, 5), 64, 94u);
        let turn = -1.35 + 0.42 * (r.x + r.y - 1.0);
        let k = 15.0 * (1.0 + 0.16 * (q.x - 0.5));
        let a = 2.0 * PI * (dot(round(k * vec2f(cos(turn), sin(turn))), at) + q.y);
        s += vec2f(cos(a), sin(a));
    }
    let f = atan2(s.y, s.x);
    return 0.5 + 0.5 * min(length(s) / 2.0, 1.0) * (0.6 - 1.2 * pow(abs(sin(0.5 * (f + 0.4 * sin(f)))), 1.2));
}
@fragment
fn sand(in: Screen) -> @location(0) vec4f {
    var light = 0.0;
    var tilt = vec2f(0.0);
    for (var k = 0u; k < 4; k++) {
        let g = grains(in.uv + 0.21 * f32(k), 56 << k, 71u + k); // 0.03 units down to 0.004
        light += g.y * (0.20 + 0.05 * f32(k)) * (0.6 + 0.4 * g.x);
        tilt += g.zw * (0.26 + 0.08 * f32(k));
    }
    light += 0.12 * perlin(in.uv, 5, 81u) + 0.04 * perlin(in.uv, 17, 82u);
    return vec4f(saturate(vec3f(0.5 + 0.5 * light, 0.5 + 0.5 * tilt)), wind_ripples(in.uv));
}

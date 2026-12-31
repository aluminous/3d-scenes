// Works out the light in the rooms, once for every part of the maze that comes near.
// First light spreads from place to place in the air (`spread`), a few rounds of it, so that it goes around corners. Then it is
// measured on every surface (`gather`). What comes there through the water or off it is kept apart (`glint`), together with where the
// light of the two brightest lamps or windows has passed the water: only this part shimmers when there are waves. A little smoothing (`smooth_out`) takes away the last grain.

struct Job {
    // of the chunk; w: the layer its light goes to, or how much a round of `spread` counts against those before it
    corner: vec4f,
    // from where to where the maze is known: x, z, x, z
    known: vec4f,
    // where the sun stands, seen from the air and from under water, and its light. w of the light: whether there is one
    sun: vec4f,
    sun_under: vec4f,
    sunlight: vec4f,
    // the first one to work out, the one after the last, rays for each, which round this is
    counts: vec4u,
    // how many flat lights there are, the lamps after them, and w: where the chunk's part of the probes begins
    lights: vec4u,
    // how the rays of this round are turned
    turn_x: vec4f,
    turn_y: vec4f,
    turn_z: vec4f,
}
// `at`: its middle, w: half its area or, for a lamp, its radius. `u`, `v`: half of either side
struct Light { at: vec4f, u: vec4f, v: vec4f, up: vec4f, glow: vec4f }
struct Lights { all: array<Light, 84> }

@group(0) @binding(0) var<storage, read> world: array<vec4u>;
@group(0) @binding(1) var<storage, read_write> probes: array<u32>;
@group(0) @binding(2) var<storage, read> samples: array<vec4u>;
@group(0) @binding(3) var<uniform> job: Job;
@group(0) @binding(4) var<uniform> lights: Lights;
@group(0) @binding(5) var<uniform> tables: Tables;
@group(1) @binding(0) var raw: texture_storage_2d<rgba16float, write>;
@group(1) @binding(1) var shimmer: texture_storage_2d<rgba16float, write>;
@group(1) @binding(2) var way_a: texture_storage_2d<rgba16float, write>;
@group(1) @binding(3) var way_b: texture_storage_2d<rgba16float, write>;

const GOLDEN = 0.61803398875;
const BRIGHT = vec3f(0.3, 0.6, 0.1);
const REACH = 220.0;
const DENSE = 1.333;

fn reach(o: vec3f, d: vec3f) -> f32 {
    let safe = select(d.xz, vec2f(1e-6), abs(d.xz) < vec2f(1e-6));
    let ends = (select(job.known.xy, job.known.zw, safe > vec2f(0.0)) - o.xz) / safe;
    return max(min(REACH, min(ends.x, ends.y) - 0.01), 0.0);
}
fn clear_way(a: vec3f, b: vec3f) -> bool {
    let long = distance(a, b);
    let d = (b - a) / max(long, 1e-4);
    return trace(a, d, min(long - 0.05, reach(a, d))).y == MISSED;
}
// Whether water stands there.
fn wet(p: vec2f) -> bool {
    return (world[column(vec2i(floor(p)))].x >> 31u) == 0u && (world[column(vec2i(floor(p)))].y & 1u) == 0u;
}

// Whether the sun gets to `p`, somewhere above the water.
fn sunny(p: vec3f) -> bool {
    let hit = trace(p, job.sun.xyz, reach(p, job.sun.xyz));
    if (hit.y == MISSED) { return false; }
    let q = p + job.sun.xyz * hit.x - normal_of(hit.y) * 0.5;
    let g = glow_at(vec2i(floor(q.xz)), hit.z);
    if (g < 0) { return false; }
    return tables.glows[g].w == 2.0;
}
// Its light on a surface that looks along `n`.
fn sun_on(p: vec3f, n: vec3f) -> vec3f {
    if (job.sunlight.w == 0.0) { return vec3f(0.0); }
    if (p.y >= 0.0) {
        let c = dot(n, job.sun.xyz);
        if (c <= 0.0 || !sunny(p)) { return vec3f(0.0); }
        return job.sunlight.xyz * c;
    }
    let c = dot(n, job.sun_under.xyz);
    if (c <= 0.0) { return vec3f(0.0); }
    let long = -p.y / job.sun_under.y;
    let q = p + job.sun_under.xyz * long;
    if (!wet(q.xz) || !clear_way(p, q) || !sunny(q + vec3f(0.0, 0.02, 0.0))) { return vec3f(0.0); }
    return job.sunlight.xyz * 0.97 * c * job.sun.y / job.sun_under.y * exp(-ABSORB * long);
}

// The light that comes to `o` from the direction `d`. `chance`, from 0 to 1, decides whether water lets it through. `all_of_it`: also
// what comes straight from a light.
fn look(o0: vec3f, d0: vec3f, chance: f32, all_of_it: bool) -> vec3f {
    var o = o0;
    var d = d0;
    var tint = vec3f(1.0);
    var hit = trace(o, d, reach(o, d));
    var p = o + d * hit.x;
    if (o.y * p.y < 0.0) {
        let s = o - d * (o.y / d.y);
        let c = abs(d.y);
        if (o.y > 0.0) {
            if (chance < fresnel(c)) {
                d.y = -d.y;
            } else {
                d = vec3f(d.x / DENSE, 0.0, d.z / DENSE);
                d.y = -sqrt(1.0 - dot(d, d));
                tint = vec3f(1.0 / (DENSE * DENSE));
            }
        } else {
            tint = exp(-ABSORB * distance(s, o));
            let wide = DENSE * DENSE * (1.0 - c * c);
            if (wide > 0.985) {
                d.y = -d.y;
            } else {
                d = vec3f(d.x * DENSE, 0.0, d.z * DENSE);
                d.y = sqrt(max(1.0 - dot(d, d), 1e-4));
                tint *= DENSE * DENSE * (1.0 - fresnel(d.y));
            }
        }
        o = vec3f(s.x, 0.002 * sign(d.y), s.z);
        hit = trace(o, d, reach(o, d));
        p = o + d * hit.x;
    }
    if (hit.y == MISSED) { return vec3f(0.0); }
    if (o.y < 0.0) { tint *= exp(-ABSORB * hit.x); }
    let n = normal_of(hit.y);
    let q = p - n * 0.5;
    let g = glow_at(vec2i(floor(q.xz)), hit.z);
    if (g >= 0) { return select(vec3f(0.0), tables.glows[g].xyz * tint, all_of_it); }
    let front = p + n * 0.5;
    var part = 1u;
    if (hit.y == 2.0) { part = 0u; }
    if (hit.y == 3.0) { part = 2u; }
    if (p.y < 0.0) { part = 3u; }
    let bounce = tables.bounce[paint_at(vec2i(floor(front.xz)), front.y) * 4u + part].xyz;
    return bounce * tint * (light_at(p + n * 2.0, hit.y) + sun_on(p + n * 0.02, n));
}

// Light from a lamp that comes straight, on something that looks along `n`; or for n = 0 the light itself.
fn lamp_on(i: u32, p: vec3f, n: vec3f) -> vec4f {
    let l = lights.all[i];
    let way = l.at.xyz - p;
    let far = max(dot(way, way), 0.6);
    let d = normalize(way);
    let leaves = -dot(d, l.up.xyz);
    if (leaves <= 0.0 || (dot(n, n) > 0.0 && dot(n, d) <= 0.0)) { return vec4f(0.0); }
    var light = l.glow.xyz * l.at.w * l.at.w * leaves / far;
    if (max(light.x, max(light.y, light.z)) < 0.0006) { return vec4f(0.0); }
    let to = l.at.xyz + l.up.xyz * 0.05;
    if (!clear_way(p, to)) { return vec4f(0.0); }
    let deep = select(0.0, 1.0, p.y < 0.0) + select(0.0, 1.0, l.at.y < 0.0);
    let sunk = select(-min(p.y, l.at.y) / max(abs(p.y - l.at.y), 1e-3), 1.0, deep == 2.0) * step(0.5, deep);
    light *= exp(-ABSORB * sqrt(far) * sunk);
    return vec4f(light, 1.0);
}

@compute @workgroup_size(64)
fn spread(@builtin(global_invocation_id) id: vec3u) {
    let i = job.counts.x + id.x;
    if (i >= job.counts.y) { return; }
    // where it is: 4 bits for x and z, 5 for y, and 3 for the corner of it that is not solid
    let entry = samples[i >> 2u][i & 3u];
    let cell = vec3f(f32(entry & 15u), f32((entry >> 8u) & 31u), f32((entry >> 4u) & 15u));
    let side = vec3f(f32((entry >> 13u) & 1u), f32((entry >> 14u) & 1u), f32((entry >> 15u) & 1u)) - 0.5;
    let p = job.corner.xyz + cell * 4.0 - vec3f(0.0, f32(LOWEST), 0.0) + side;
    var plus = mat3x3f(vec3f(0.0), vec3f(0.0), vec3f(0.0));
    var minus = plus;
    let rays = job.counts.z;
    let turn = mat3x3f(job.turn_x.xyz, job.turn_y.xyz, job.turn_z.xyz);
    for (var j = 0u; j < rays; j++) {
        let y = 1.0 - 2.0 * (f32(j) + 0.5) / f32(rays);
        let r = sqrt(max(1.0 - y * y, 0.0));
        let a = 6.2831853 * fract(f32(j) * GOLDEN);
        let d = turn * vec3f(r * cos(a), y, r * sin(a));
        let l = look(p, d, fract(f32(j) * 0.754877666 + f32(i) * 0.569840291), true);
        let up = max(d, vec3f(0.0));
        let down = max(-d, vec3f(0.0));
        plus += mat3x3f(l * up.x, l * up.y, l * up.z);
        minus += mat3x3f(l * down.x, l * down.y, l * down.z);
    }
    plus *= 4.0 / f32(rays);
    minus *= 4.0 / f32(rays);
    for (var k = job.lights.x; k < job.lights.y; k++) {
        let l = lamp_on(k, p, vec3f(0.0)).xyz;
        let d = normalize(lights.all[k].at.xyz - p);
        let up = max(d, vec3f(0.0));
        let down = max(-d, vec3f(0.0));
        plus += mat3x3f(l * up.x, l * up.y, l * up.z);
        minus += mat3x3f(l * down.x, l * down.y, l * down.z);
    }
    let to = ((entry & 0x1fffu) | job.lights.w) * 6u;
    let share = job.corner.w;
    probes[to] = blend(probes[to], plus[0], share);
    probes[to + 1u] = blend(probes[to + 1u], minus[0], share);
    probes[to + 2u] = blend(probes[to + 2u], plus[1], share);
    probes[to + 3u] = blend(probes[to + 3u], minus[1], share);
    probes[to + 4u] = blend(probes[to + 4u], plus[2], share);
    probes[to + 5u] = blend(probes[to + 5u], minus[2], share);
}
fn blend(old: u32, new_: vec3f, share: f32) -> u32 {
    return pack_light(mix(unpack_light(old), new_, share));
}

// What the edge of something flat adds to how much of the view it takes, for whoever is in the middle and looks along `n`. `a`, `b`:
// where it begins and ends. This is the formula of Lambert, with angles worked out as in "Real-Time Polygonal-Light Shading".
fn edge(a: vec3f, b: vec3f, n: vec3f) -> f32 {
    let from_ = normalize(a);
    let to = normalize(b);
    let x = dot(from_, to);
    let y = abs(x);
    let v = (0.8543985 + (0.4965155 + 0.0145206 * y) * y) / (3.4175940 + (4.1616724 + y) * y);
    let angle = select(0.5 * inverseSqrt(max(1.0 - x * x, 1e-7)) - v, v, x > 0.0);
    return dot(cross(from_, to), n) * angle;
}
// How much of what comes to `p` from all sides comes from a flat light, if nothing is in between. `n`: where the surface there looks.
fn share_of(l: Light, p: vec3f, n: vec3f) -> f32 {
    let c = l.at.xyz - p;
    if (dot(c, l.up.xyz) >= 0.0) { return 0.0; }
    var a = c - l.u.xyz - l.v.xyz;
    var high = dot(a, n);
    var sum = 0.0;
    // where its edge goes below what can be seen from there, and where it comes up again
    var sinks = vec3f(0.0);
    var rises = vec3f(0.0);
    for (var k = 0; k < 4; k++) {
        let b = c + select(-l.u.xyz, l.u.xyz, k < 2) + select(-l.v.xyz, l.v.xyz, k == 1 || k == 2);
        let to = dot(b, n);
        if (high > 0.0 || to > 0.0) {
            let cut = a + (b - a) * clamp(high / (high - to + 1e-7), 0.0, 1.0);
            if (high <= 0.0) { rises = cut; }
            if (to <= 0.0) { sinks = cut; }
            sum += edge(select(cut, a, high > 0.0), select(cut, b, to > 0.0), n);
        }
        a = b;
        high = to;
    }
    if (any(sinks != vec3f(0.0)) && any(rises != vec3f(0.0))) { sum += edge(sinks, rises, n); }
    return abs(sum);
}
// The light that comes straight from flat lights on the same side of the water. How much would come is known; rays, about so many of
// them, only find out how much of each light is hidden.
// One loop goes through all rays to all lights: a loop for the rays in one for the lights, with what a ray does in a third, is more than
// the driver of an Adreno 830 has been seen to take.
fn straight(p: vec3f, n: vec3f, turn: f32, rays: f32) -> vec3f {
    var all_ = 0.0;
    for (var k = 0u; k < job.lights.x; k++) {
        if (lights.all[k].at.y * p.y > 0.0) { all_ += share_of(lights.all[k], p, n) * dot(lights.all[k].glow.xyz, BRIGHT); }
    }
    var sum = vec3f(0.0);
    // the light it is about, what would come from there, and how many rays are left for it
    var k = 0u;
    var light = vec3f(0.0);
    var left = 0;
    var seen = 0.0;
    var could = 0.0;
    for (var i = 0; i < 2200; i++) {
        if (left == 0) {
            if (could > 0.0) { sum += light * (seen / could); }
            if (k == job.lights.x) { break; }
            let l = lights.all[k];
            k++;
            seen = 0.0;
            could = 0.0;
            if (l.at.y * p.y <= 0.0) { continue; }
            light = l.glow.xyz * share_of(l, p, n);
            let bright = dot(light, BRIGHT);
            if (bright < max(1e-4, 5e-4 * all_)) { continue; }
            left = i32(clamp(rays * bright / all_, 2.0, 24.0));
            light *= exp(-ABSORB * select(0.0, distance(p, l.at.xyz), p.y < 0.0));
        }
        left--;
        let l = lights.all[k - 1u];
        let place = fract(vec2f(0.754877666, 0.569840291) * f32(left) + vec2f(turn, turn * 7.13)) * 2.0 - 1.0;
        let to = l.at.xyz + l.up.xyz * 0.05 + (l.u.xyz * place.x + l.v.xyz * place.y) * 0.99;
        let way = to - p;
        let far = max(dot(way, way), 0.01);
        let worth = max(dot(way, n), 0.0) * max(-dot(way, l.up.xyz), 0.0) / (far * far);
        if (worth <= 0.0) { continue; }
        could += worth;
        if (clear_way(p, to)) { seen += worth; }
    }
    return sum;
}

// One of the places where light is measured: see `mesh.rs`.
fn sample_at(s: vec4u) -> vec3f {
    return vec3f(f32(s.x & 0xffffu), f32(s.x >> 16u), f32(s.y & 0xffffu)) / 256.0 - 64.0 + job.corner.xyz;
}
fn sample_up(s: vec4u) -> vec3f { return normalize(unpack4x8snorm(s.z).xyz); }
// Away from the surface until it is in the air: what is bent is known to rays only roughly. At its foot the air is to one side.
fn off(p: vec3f, n: vec3f) -> vec4f {
    for (var k = 0; k < 5; k++) {
        let q = p + n * (0.03 + 0.35 * f32(k));
        if (!is_solid(q)) { return vec4f(q, 1.0); }
    }
    let u = across(n);
    let v = cross(n, u);
    for (var k = 0; k < 16; k++) {
        let a = 0.7853982 * f32(k);
        let q = p + n * 0.3 + (u * cos(a) + v * sin(a)) * select(0.6, 1.3, k > 7);
        if (!is_solid(q)) { return vec4f(q, 1.0); }
    }
    return vec4f(p, 0.0);
}
fn across(n: vec3f) -> vec3f {
    return normalize(select(cross(n, vec3f(0.0, 1.0, 0.0)), vec3f(1.0, 0.0, 0.0), abs(n.y) > 0.9));
}

@compute @workgroup_size(64)
fn gather(@builtin(global_invocation_id) id: vec3u) {
    let i = job.counts.x + id.x;
    if (i >= job.counts.y) { return; }
    let s = samples[i];
    let n = sample_up(s);
    let pixel = vec2i(vec2u((s.y >> 16u) & 255u, s.y >> 24u));
    let start = off(sample_at(s), n);
    if (start.w == 0.0) {
        textureStore(raw, pixel, vec4f(0.0));
        return;
    }
    let u = across(n);
    let v = cross(n, u);
    let turn = f32(s.w & 0xffffu) / 65536.0;
    let rays = job.counts.z;
    var sum = vec3f(0.0);
    for (var j = 0u; j < rays; j++) {
        let far = (f32(j) + 0.5) / f32(rays);
        let r = sqrt(far);
        let a = 6.2831853 * fract(f32(j) * GOLDEN + turn);
        let d = u * (r * cos(a)) + v * (r * sin(a)) + n * sqrt(1.0 - far);
        sum += look(start.xyz, d, fract(f32(j) * 0.754877666 + turn), false);
    }
    sum = sum / f32(rays) + straight(start.xyz, n, turn, f32(rays) * 0.25);
    for (var k = job.lights.x; k < job.lights.y; k++) {
        // through the water its light is a matter for `glint`
        if (lights.all[k].at.y * start.y > 0.0) {
            let way = normalize(lights.all[k].at.xyz - start.xyz);
            sum += lamp_on(k, start.xyz, n).xyz * max(dot(way, n), 0.0);
        }
    }
    textureStore(raw, pixel, vec4f(sum, 1.0));
}

// Where light that goes from `a`, in the air, to `b`, under water, passes the surface: how far from `a`, as seen from above. `flat_`:
// how far they are apart. Tangents grow with the way, so a few steps of Newton's find it.
fn bend(high: f32, deep: f32, flat_: f32) -> f32 {
    var x = flat_ * high / (high + deep * 0.75);
    for (var k = 0; k < 4; k++) {
        let t = x / high;
        let sin2 = t * t / (1.0 + t * t);
        let under = 1.0 / sqrt(DENSE * DENSE - sin2);
        let miss = x + deep * sqrt(sin2) * under - flat_;
        let slope = 1.0 + deep / high * DENSE * DENSE * under * under * under * pow(1.0 - sin2, 1.5);
        x = clamp(x - miss / slope, 0.0, flat_);
    }
    return x;
}

// A guess at how much light comes from `l` to `p` by way of the water, if nothing is in between.
fn worth(k: u32, p: vec3f, n: vec3f) -> f32 {
    let l = lights.all[k];
    let lamp = k >= job.lights.x;
    let same = p.y * l.at.y > 0.0;
    // under water, only what comes at a flat angle is thrown back
    let to = select(l.at.xyz, vec3f(l.at.x, -l.at.y, l.at.z), same);
    let up = select(l.up.xyz, vec3f(l.up.x, -l.up.y, l.up.z), same);
    let way = to - p;
    let far = max(dot(way, way), 1.0);
    let d = way / sqrt(far);
    let size = select(4.0 * length(l.u.xyz) * length(l.v.xyz) / 3.14159, l.at.w * l.at.w, lamp);
    let leaves = max(-dot(d, up), 0.0);
    let comes = max(dot(d, n) * 0.9 + 0.1, 0.0);
    let bright = max(l.glow.x, max(l.glow.y, l.glow.z));
    return bright * size * leaves * comes / (far + size) * select(1.0, 0.06, same && p.y > 0.0);
}

// What comes from one light to `p` by way of the water.
struct Glint {
    // its colour; w: how bright it would be if nothing stood in between
    light: vec4f,
    // where it passes the water, seen from `p` (x, z), how strong a lens the waves are there, and how far apart the places are
    way: vec4f,
}
const NO_GLINT = Glint(vec4f(0.0), vec4f(0.0));

// `lit`: what arrives there. `all`: how bright it could be; `way`, `apart`: the sums of the places, and of their squares.
fn glint_of(lit: vec3f, all: f32, way: vec3f, apart: f32) -> Glint {
    if (all <= 0.0) { return NO_GLINT; }
    let mean = way / all;
    return Glint(vec4f(lit, all), vec4f(mean, sqrt(max(apart / all - dot(mean.xy, mean.xy), 0.0))));
}

fn by_water(k: u32, p: vec3f, n: vec3f) -> Glint {
    let l = lights.all[k];
    let lamp = k >= job.lights.x;
    let size = select(4.0 * length(l.u.xyz) * length(l.v.xyz) / 3.14159, l.at.w * l.at.w, lamp) / 16.0;
    var lit = vec3f(0.0);
    var all_ = 0.0;
    var way = vec3f(0.0);
    var apart = 0.0;
    for (var j = 0u; j < 16u; j++) {
        let place = (vec2f(f32(j & 3u), f32(j >> 2u)) + 0.5) / 2.0 - 1.0;
        let from_ = l.at.xyz + l.up.xyz * 0.03 + l.u.xyz * place.x + l.v.xyz * place.y;
        let same = p.y * from_.y > 0.0;
        var q = vec3f(0.0);
        let a = abs(from_.y);
        let b = abs(p.y);
        if (same) {
            q = mix(p, vec3f(from_.x, -from_.y, from_.z), b / (a + b));
        } else {
            let flat_ = from_.xz - p.xz;
            let long = length(flat_);
            var x = 0.0;
            if (p.y < 0.0) { x = long - bend(a, b, long); } else { x = bend(b, a, long); }
            q = vec3f(p.x, 0.0, p.z) + vec3f(flat_.x, 0.0, flat_.y) * (x / max(long, 1e-4));
        }
        q.y = 0.0;
        let la = distance(from_, q);
        let lb = distance(p, q);
        let leaves = dot(normalize(q - from_), l.up.xyz);
        let comes = dot(normalize(q - p), n);
        if (leaves <= 0.0 || comes <= 0.0) { continue; }
        let c = b / max(lb, 1e-4);
        // how much the water lets through or throws back, how far away the light seems, and how strong a lens a wave is
        var share = 0.0;
        var far = 0.0;
        var lens = 0.0;
        if (same) {
            share = select(fresnel(c), step(0.0, DENSE * DENSE * (1.0 - c * c) - 1.0), p.y < 0.0);
            far = la + lb;
            lens = 2.0 * la * lb / far;
        } else if (p.y < 0.0) {
            share = 1.0 - fresnel(a / la);
            far = la + lb / DENSE;
            lens = 0.25 * la * lb / (la + 0.75 * lb);
        } else {
            share = 1.0 - fresnel(c);
            far = la + lb * DENSE;
            lens = 0.333 * la * lb / (la + DENSE * lb);
        }
        let wet_way = select(0.0, la, from_.y < 0.0) + select(0.0, lb, p.y < 0.0);
        let light = l.glow.xyz * exp(-ABSORB * wet_way) * (share * size * leaves * comes / (far * far + size * 4.0));
        let bright = dot(light, BRIGHT) + 1e-9;
        all_ += bright;
        way += vec3f(q.xz - p.xz, lens) * bright;
        apart += dot(q.xz - p.xz, q.xz - p.xz) * bright;
        if (!wet(q.xz)) { continue; }
        let side = vec3f(0.0, 0.01, 0.0);
        if (!clear_way(p, q + side * sign(p.y)) || !clear_way(q + side * sign(from_.y), from_)) { continue; }
        lit += light;
    }
    return glint_of(lit, all_, way, apart);
}
// The sun, off the water. Below it, it is drawn with every frame.
fn sun_by_water(p: vec3f, n: vec3f) -> Glint {
    let back = vec3f(job.sun.x, -job.sun.y, job.sun.z);
    let comes = dot(back, n);
    if (job.sunlight.w == 0.0 || p.y <= 0.0 || comes <= 0.0) { return NO_GLINT; }
    let u = across(n);
    let v = cross(n, u);
    let light = job.sunlight.xyz * (fresnel(job.sun.y) * comes / 9.0);
    var lit = vec3f(0.0);
    for (var j = 0; j < 9; j++) {
        let o = p + u * (f32(j % 3) - 1.0) * 0.33 + v * (f32(j / 3) - 1.0) * 0.33;
        let q = o + back * (o.y / job.sun.y);
        if (o.y <= 0.0 || !wet(q.xz) || !sunny(vec3f(q.x, 0.01, q.z)) || !clear_way(o, vec3f(q.x, 0.01, q.z))) { continue; }
        lit += light;
    }
    let long = p.y / job.sun.y;
    return Glint(vec4f(lit, 9.0 * dot(light, BRIGHT)), vec4f(back.xz * long, 2.0 * long, 0.0));
}

fn largest(v: vec4f) -> i32 {
    let most = max(max(v.x, v.y), max(v.z, v.w));
    if (v.x == most) { return 0; }
    if (v.y == most) { return 1; }
    if (v.z == most) { return 2; }
    return 3;
}
fn pick(i: i32, a: vec4f, b: vec4f, c: vec4f, d: vec4f) -> vec4f {
    return select(select(a, b, i == 1), select(c, d, i == 3), i > 1);
}

@compute @workgroup_size(64)
fn glint(@builtin(global_invocation_id) id: vec3u) {
    let i = job.counts.x + id.x;
    if (i >= job.counts.y) { return; }
    let s = samples[i];
    let n = sample_up(s);
    let pixel = vec2i(vec2u((s.y >> 16u) & 255u, s.y >> 24u));
    let start = off(sample_at(s), n);
    let p = start.xyz;
    if (start.w == 0.0) {
        textureStore(shimmer, pixel, vec4f(0.0));
        textureStore(way_a, pixel, vec4f(0.0));
        textureStore(way_b, pixel, vec4f(0.0));
        return;
    }
    // the three lights that matter most
    var best = vec3f(0.0);
    var which = vec3u(0u);
    for (var k = 0u; k < job.lights.y; k++) {
        let w = worth(k, p, n);
        if (w > best.x) {
            best = vec3f(w, best.xy);
            which = vec3u(k, which.xy);
        } else if (w > best.y) {
            best = vec3f(best.x, w, best.y);
            which = vec3u(which.x, k, which.y);
        } else if (w > best.z) {
            best.z = w;
            which.z = k;
        }
    }
    var a = NO_GLINT;
    var b = NO_GLINT;
    var c = NO_GLINT;
    if (best.x > 1e-4) { a = by_water(which.x, p, n); }
    if (best.y > 1e-4) { b = by_water(which.y, p, n); }
    if (best.z > 1e-4) { c = by_water(which.z, p, n); }
    let d = sun_by_water(p, n);

    // Two of them get a net of their own. The third brightest is taken off both, so that nothing jumps where it takes the place of one.
    let could = vec4f(a.light.w, b.light.w, c.light.w, d.light.w);
    let does = vec4f(dot(a.light.xyz, BRIGHT), dot(b.light.xyz, BRIGHT), dot(c.light.xyz, BRIGHT), dot(d.light.xyz, BRIGHT));
    let rank = does + could * 1e-3;
    let first = largest(rank);
    let left = select(rank, vec4f(-1.0), vec4i(0, 1, 2, 3) == vec4i(first));
    let second = largest(left);
    let rest = max(largest_of(select(left, vec4f(-1.0), vec4i(0, 1, 2, 3) == vec4i(second))), 0.0);
    let numbers = vec4f(vec3f(which), 1000.0);
    var one = vec4f(pick(first, a.way, b.way, c.way, d.way));
    var two = vec4f(pick(second, a.way, b.way, c.way, d.way));
    var by = max(vec2f(one_of(rank, first), one_of(rank, second)) - rest, vec2f(1e-9));
    // always in the same order, whichever of them is the brighter one here
    if (one_of(numbers, first) > one_of(numbers, second)) {
        let other = one;
        one = two;
        two = other;
        by = by.yx;
    }
    let share = by.y / (by.x + by.y);
    textureStore(way_a, pixel, vec4f(one.xyz, mix(one.w, two.w, share)));
    textureStore(way_b, pixel, vec4f(two.xyz, share));
    let sum = dot(rank, vec4f(1.0));
    textureStore(shimmer, pixel, vec4f(a.light.xyz + b.light.xyz + c.light.xyz + d.light.xyz, saturate((by.x + by.y) / max(sum, 1e-9))));
}
fn largest_of(v: vec4f) -> f32 { return max(max(v.x, v.y), max(v.z, v.w)); }
fn one_of(v: vec4f, i: i32) -> f32 { return dot(v, select(vec4f(0.0), vec4f(1.0), vec4i(0, 1, 2, 3) == vec4i(i))); }

// Works out the light in the rooms, once for every part of the maze that comes near.
// First light spreads from place to place in the air (`spread`), a few rounds of it, so that it goes around corners. Then it is
// measured on every surface (`gather`). What comes there through the water or off it is kept apart (`glint`), together with where it
// has passed the water: only this part shimmers when there are waves. A little smoothing (`smooth_out`) takes away the last grain.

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
struct Lights { all: array<Light, 56> }

@group(0) @binding(0) var<storage, read> world: array<vec4u>;
@group(0) @binding(1) var<storage, read_write> probes: array<u32>;
@group(0) @binding(2) var<storage, read> samples: array<vec4u>;
@group(0) @binding(3) var<uniform> job: Job;
@group(0) @binding(4) var<uniform> lights: Lights;
@group(0) @binding(5) var<uniform> tables: Tables;
@group(1) @binding(0) var raw: texture_storage_2d<rgba16float, write>;
@group(1) @binding(1) var shimmer: texture_storage_2d<rgba16float, write>;
@group(1) @binding(2) var path: texture_storage_2d_array<rgba16float, write>;

const GOLDEN = 0.61803398875;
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

// The light that comes to `o` from the direction `d`. `chance`, from 0 to 1, decides whether water lets it through. `all`: also what
// comes straight from a light through or off the water.
fn look(o0: vec3f, d0: vec3f, chance: f32, all_of_it: bool) -> vec3f {
    var o = o0;
    var d = d0;
    var tint = vec3f(1.0);
    var hit = trace(o, d, reach(o, d));
    var p = o + d * hit.x;
    var crossed = false;
    if (o.y * p.y < 0.0) {
        crossed = true;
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
    if (g >= 0) {
        if (crossed && !all_of_it) { return vec3f(0.0); }
        return tables.glows[g].xyz * tint;
    }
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

// One of the places where light is measured: see `mesh.rs`.
fn sample_at(s: vec4u) -> vec3f {
    return vec3f(f32(s.x & 0xffffu), f32(s.x >> 16u), f32(s.y & 0xffffu)) / 256.0 - 64.0 + job.corner.xyz;
}
fn sample_up(s: vec4u) -> vec3f { return normalize(unpack4x8snorm(s.z).xyz); }
// Away from the surface until it is in the air: what is bent is known to rays only roughly.
fn off(p: vec3f, n: vec3f) -> vec4f {
    for (var k = 0; k < 5; k++) {
        let q = p + n * (0.03 + 0.35 * f32(k));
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
    sum /= f32(rays);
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

@compute @workgroup_size(64)
fn glint(@builtin(global_invocation_id) id: vec3u) {
    let i = job.counts.x + id.x;
    if (i >= job.counts.y) { return; }
    let s = samples[i];
    let n = sample_up(s);
    let pixel = vec2i(vec2u((s.y >> 16u) & 255u, s.y >> 24u));
    let start = off(sample_at(s), n);
    let p = start.xyz;
    var sum = vec3f(0.0);
    var seen = 0.0;
    // where it passes the water: twice the place, then how strong a lens the waves are; and the squares of the places
    var way = vec3f(0.0);
    var spread_ = 0.0;
    if (start.w > 0.0) {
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
        for (var j = 0u; j < 48u; j++) {
            let r = j / 16u;
            let k = select(select(which.x, which.y, r == 1u), which.z, r == 2u);
            if (select(select(best.x, best.y, r == 1u), best.z, r == 2u) < 1e-4) { continue; }
            let l = lights.all[k];
            let lamp = k >= job.lights.x;
            let cell = vec2f(f32(j & 3u), f32((j >> 2u) & 3u));
            let place = (cell + 0.5) / 2.0 - 1.0;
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
            let size = select(4.0 * length(l.u.xyz) * length(l.v.xyz) / 3.14159, l.at.w * l.at.w, lamp) / 16.0;
            let wet_way = select(0.0, la, from_.y < 0.0) + select(0.0, lb, p.y < 0.0);
            let light = l.glow.xyz * exp(-ABSORB * wet_way) * (share * size * leaves * comes / (far * far + size * 4.0));
            let bright = dot(light, vec3f(0.3, 0.6, 0.1)) + 1e-9;
            seen += bright;
            way += vec3f(q.xz - p.xz, lens) * bright;
            spread_ += dot(q.xz - p.xz, q.xz - p.xz) * bright;
            if (!wet(q.xz)) { continue; }
            let side = vec3f(0.0, 0.01, 0.0);
            if (!clear_way(p, q + side * sign(p.y)) || !clear_way(q + side * sign(from_.y), from_)) { continue; }
            sum += light;
        }
        // the sun, off the water. Below it, it is drawn with every frame
        if (job.sunlight.w > 0.0 && p.y > 0.0) {
            let back = vec3f(job.sun.x, -job.sun.y, job.sun.z);
            let comes = dot(back, n);
            if (comes > 0.0) {
                let u = across(n);
                let v = cross(n, u);
                let share = fresnel(job.sun.y) * comes / 9.0;
                for (var j = 0; j < 9; j++) {
                    let o = p + u * (f32(j % 3) - 1.0) * 0.33 + v * (f32(j / 3) - 1.0) * 0.33;
                    let long = o.y / job.sun.y;
                    let q = o + back * long;
                    let light = job.sunlight.xyz * share;
                    if (o.y <= 0.0 || !wet(q.xz) || !sunny(vec3f(q.x, 0.01, q.z)) || !clear_way(o, vec3f(q.x, 0.01, q.z))) { continue; }
                    sum += light;
                    let bright = dot(light, vec3f(0.3, 0.6, 0.1)) * 4.0;
                    seen += bright;
                    way += vec3f(q.xz - o.xz, 2.0 * long) * bright;
                    spread_ += dot(q.xz - o.xz, q.xz - o.xz) * bright;
                }
            }
        }
    }
    if (seen > 0.0) {
        way /= seen;
        spread_ = sqrt(max(spread_ / seen - dot(way.xy, way.xy), 0.0));
    }
    textureStore(shimmer, pixel, vec4f(sum, 1.0));
    textureStore(path, pixel, i32(job.corner.w), vec4f(way, spread_));
}

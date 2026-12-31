// Fills the tiles of baked light, see render/baked.rs: from every texel of a face rays go out to all sides, and on from what
// they meet. All of it is found relative to the light that falls on open ground, so that it holds while that changes.

struct Job {
    offset: vec3f,      // to where the stretch begins, in the scene
    lit: f32,           // whether there is a sun or a moon
    light: vec3f,       // direction towards it
    round: f32,         // how often rays have gone out before, for others this time
    size: vec2f,        // texels of the picture
}

struct Tile {
    at: u32,            // its first texel, and how many there are across and up: two numbers of 16 bits each
    size: u32,
    face: u32,
}

@group(1) @binding(30) var<uniform> job: Job;
@group(1) @binding(31) var<storage, read> tiles: array<Tile>;
@group(1) @binding(32) var<storage, read> corners: array<u32>;  // `Vertex` in builder.rs, ten numbers each

/// How many rays go out from a texel in each round, and how far.
const RAYS = 32;
const FARTHEST = 320.0;

struct Texel {
    @builtin(position) clip: vec4f,
    @location(0) at: vec2f,     // across and up the tile, in texels
    @location(1) @interpolate(flat, either) size: vec2f,
    @location(2) @interpolate(flat, either) a: vec3f,       // the corners of the face
    @location(3) @interpolate(flat, either) b: vec3f,
    @location(4) @interpolate(flat, either) c: vec3f,
    @location(5) @interpolate(flat, either) d: vec3f,
    @location(6) @interpolate(flat, either) facing: vec4u,  // and which way each faces
}

fn halves(word: u32) -> vec2f {
    return vec2f(f32(word & 0xffffu), f32(word >> 16u));
}

fn corner_at(i: u32) -> vec3f {
    return bitcast<vec3f>(vec3u(corners[i * 10u], corners[i * 10u + 1u], corners[i * 10u + 2u])) + job.offset;
}

@vertex
fn tile(@builtin(vertex_index) vertex: u32, @builtin(instance_index) number: u32) -> Texel {
    let tile = tiles[number];
    let size = halves(tile.size);
    let k = array(vec2f(0.0, 0.0), vec2f(1.0, 0.0), vec2f(1.0, 1.0), vec2f(0.0, 0.0), vec2f(1.0, 1.0), vec2f(0.0, 1.0))[vertex];
    let p = (halves(tile.at) + k * size) / job.size;
    let i = tile.face * 4u;
    var t: Texel;
    t.clip = vec4f(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.5, 1.0);
    t.at = k * size;
    t.size = size;
    t.a = corner_at(i);
    t.b = corner_at(i + 1u);
    t.c = corner_at(i + 2u);
    t.d = corner_at(i + 3u);
    t.facing = vec4u(corners[i * 10u + 3u], corners[i * 10u + 13u], corners[i * 10u + 23u], corners[i * 10u + 33u]);
    return t;
}

fn direction_of(word: u32) -> vec3f {
    return unpack4x8snorm(word).xyz;
}

/// How bright the sky is that way, compared with itself: below the horizon there is only haze and ground.
fn sky_towards(way: vec3f) -> f32 {
    return select(0.3, 1.0, way.y > 0.0);
}

fn brightness_of(met: Met) -> f32 {
    let side = sides[met.side].color;
    let color = unpack4x8unorm(select(side, members[met.member].paint, (side & 0xffffffu) == 0xffffffu)).rgb;
    return luminance(color * color);
}

/// How much of the sun's light a surface throws back, before its own color counts.
fn sun_on(p: vec3f, n: vec3f) -> f32 {
    let slant = dot(n, job.light);
    if job.lit < 0.5 || slant <= 0.0 || is_blocked(p, job.light, 600.0, STREETS | THINGS | TOWERS) {
        return 0.0;
    }
    return slant / PI;
}

/// What a lit window sheds, without how bright all of them are just now.
fn shine_of(met: Met) -> f32 {
    let side = sides[met.side];
    if side.color >> 24u != M_GLASS || met.within {
        return 0.0;
    }
    let size = vec2f(vec2u(side.size & 0xffffu, side.size >> 16u)) / 64.0;
    let flags = (side.about >> 8u) & 0xffu;
    let uv = mix(side.uv.xy, side.uv.zw, met.at);
    let shine = window_shine(uv, size, f32(side.about & 0xffu), flags & 7u, (flags & FLAG_INSIDE) != 0u);
    return luminance(shine) / max(frame.window_glow, 1e-3);
}

/// Whether a place lies inside of something, where faces run into one another: most of what one sees from there is the back of
/// walls.
fn is_buried(p: vec3f, n: vec3f) -> bool {
    var backs = 0;
    for (var i = 0; i < 5; i++) {
        let met = first_met(p, direction_around(n, vec2f(f32(i) * 0.4 + 0.1, 0.3 + f32(i & 1) * 0.4)), 60.0, STREETS);
        backs += i32(met.away >= 0.0 && met.within);
    }
    return backs >= 2;
}

/// The light of the sky, of what the sun shines on, four times as bright, and of windows. See settle.wgsl for what comes next.
@fragment
fn find_light(t: Texel) -> @location(0) vec4f {
    // the outermost texels lie on the edges of the face
    let k = clamp((t.at - 0.5) / (t.size - 1.0), vec2f(0.0), vec2f(1.0));
    let across = max(length(t.b - t.a), 0.01);
    let up = max(length(t.d - t.a), 0.01);
    let n = normalize(mix(mix(direction_of(t.facing.x), direction_of(t.facing.y), k.x),
        mix(direction_of(t.facing.w), direction_of(t.facing.z), k.x), k.y));
    var plane = normalize(cross(t.c - t.a, t.d - t.b) + n * 1e-5);
    plane *= select(-1.0, 1.0, dot(plane, n) > 0.0);

    // a little away from the edges, and farther if something else stands there
    var p = vec3f(0.0);
    for (var i = 0; i < 6; i++) {
        let least = select(min(vec2f(0.5), (0.04 + 0.25 * f32(i * i)) / vec2f(across, up)), vec2f(0.5), i == 5);
        let q = clamp(k, least, 1.0 - least);
        p = mix(mix(t.a, t.b, q.x), mix(t.d, t.c, q.x), q.y) + plane * 0.03;
        if !is_buried(p, plane) {
            break;
        }
    }

    var sky = 0.0;
    var thrown = 0.0;
    var shine = 0.0;
    var count = 0.0;
    let turn = fract(rand2(t.clip.xy) + job.round * 0.6180340);
    for (var i = 0; i < RAYS; i++) {
        let pick = fract(vec2f(f32(i) * 0.7548777 + turn, (f32(i) + 0.5) / f32(RAYS)));
        let way = direction_around(n, pick);
        if dot(way, plane) <= 0.0 {
            continue;
        }
        let met = first_met(p, way, FARTHEST, STREETS | THINGS | TOWERS);
        if met.away >= 0.0 && met.within {
            continue; // the back of a wall, seen from where nobody can be, says nothing
        }
        count += 1.0;
        if met.away < 0.0 {
            sky += sky_towards(way);
            continue;
        }
        shine += shine_of(met);
        // and on from there, every other time
        let there = p + way * met.away + met.normal * 0.03;
        let color = brightness_of(met);
        thrown += color * sun_on(there, met.normal);
        if (i & 1) == 1 {
            continue;
        }
        let on = direction_around(met.normal, fract(vec2f(f32(i) * 0.6180340 + turn, f32(i) * 0.4142136 + turn * 7.0)));
        let next = first_met(there, on, FARTHEST, STREETS | TOWERS);
        if next.away < 0.0 {
            sky += 2.0 * color * sky_towards(on);
        } else if !next.within {
            let both = 2.0 * color * brightness_of(next);
            thrown += both * sun_on(there + on * next.away + next.normal * 0.03, next.normal);
            sky += both * 0.25;
            shine += 2.0 * color * shine_of(next);
        }
    }
    let share = 1.0 / max(count, 1.0);
    return vec4f(vec3f(sky, thrown * 4.0, shine) * share, 1.0);
}

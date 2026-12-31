// What is solid and what glows, as rays see it, and the light in the rooms. `lists.rs` writes this.
// A place is counted in tiles from the corner of the window of 512 x 512 tiles that is there; which one that is does not matter, as
// the lists begin again after so many.

const COLUMNS = 262144u;   // then what is in them,
const EXTRAS = COLUMNS;
const COARSE = 393216u;    // then the same as the columns, but for 8 x 8 of them at a time
const LOWEST = 32;         // tiles below the water
const NOTHING = 0xffffffffu;

fn column(at: vec2i) -> u32 {
    let a = vec2u(at);
    return ((a.y & 448u) << 9u) | ((a.x & 448u) << 6u) | ((a.y & 63u) << 6u) | (a.x & 63u);
}
fn coarse(at: vec2i) -> u32 {
    let a = vec2u(at);
    return COARSE + (((a.y & 448u) << 3u) | (a.x & 448u) | (a.y & 56u) | ((a.x >> 3u) & 7u));
}

// The bits below `n`, which is 0 to 32.
fn below(n: vec4i) -> vec4u {
    return select((vec4u(1u) << vec4u(n & vec4i(31))) - vec4u(1u), vec4u(NOTHING), n == vec4i(32));
}
// The bits from `a` to `b`, both of them included.
fn span(a: i32, b: i32) -> vec4u {
    let word = vec4i(0, 32, 64, 96);
    let from_ = clamp(vec4i(a) - word, vec4i(0), vec4i(32));
    let to = clamp(vec4i(b + 1) - word, vec4i(0), vec4i(32));
    return below(to) & ~below(from_);
}
fn lowest(m: vec4u) -> i32 {
    if (m.x != 0u) { return i32(firstTrailingBit(m.x)); }
    if (m.y != 0u) { return 32 + i32(firstTrailingBit(m.y)); }
    if (m.z != 0u) { return 64 + i32(firstTrailingBit(m.z)); }
    return 96 + i32(firstTrailingBit(m.w));
}
fn highest(m: vec4u) -> i32 {
    if (m.w != 0u) { return 96 + i32(firstLeadingBit(m.w)); }
    if (m.z != 0u) { return 64 + i32(firstLeadingBit(m.z)); }
    if (m.y != 0u) { return 32 + i32(firstLeadingBit(m.y)); }
    return i32(firstLeadingBit(m.x));
}
fn row(y: f32) -> i32 { return clamp(i32(floor(y)) + LOWEST, 0, 127); }

fn is_solid(at: vec3f) -> bool {
    let bits = world[column(vec2i(floor(at.xz)))];
    return any((bits & span(row(at.y), row(at.y))) != vec4u(0u));
}

const MISSED = 6.0;

// Follows a ray until it meets something solid, but no farther than `far`. Returns how far that is, the face it meets, 0 to 5 for
// one that looks along +x -x +y -y +z -z, and the height of the tile, counted from the lowest.
// It goes from column to column and never asks where it is by its length alone: that is not exact enough for rays along an axis.
fn trace(o: vec3f, d: vec3f, far: f32) -> vec3f {
    let safe = select(d, vec3f(1e-7), abs(d) < vec3f(1e-7));
    let over = 1.0 / safe;
    let forward = safe.xz > vec2f(0.0);
    let ahead = select(vec2i(0), vec2i(1), forward);
    let next = select(vec2i(-1), vec2i(1), forward);
    let faces = select(vec2f(0.0, 4.0), vec2f(1.0, 5.0), forward);
    var t = 0.0;
    var face = 2.0;
    var cell = vec2i(floor(o.xz + d.xz * 0.0007));
    var full = vec2i(0x7fffffff);
    for (var i = 0; i < 320; i++) {
        let y0 = o.y + d.y * t;
        let block = cell >> vec2u(3u);
        if (any(block != full)) {
            let ends = (vec2f((block + ahead) * 8) - o.xz) * over.xz;
            let end = max(min(ends.x, ends.y), t);
            let y1 = o.y + d.y * min(end, far);
            if (all((world[coarse(cell)] & span(row(min(y0, y1)), row(max(y0, y1)))) == vec4u(0u))) {
                if (end >= far) { break; }
                t = end;
                let sideways = ends.x < ends.y;
                face = select(faces.y, faces.x, sideways);
                // it leaves the block at one of its sides, somewhere along it
                let along = clamp(vec2i(floor(o.xz + d.xz * t)), block * 8, block * 8 + 7);
                let out = block * 8 + select(vec2i(-1), vec2i(8), forward);
                cell = select(vec2i(along.x, out.y), vec2i(out.x, along.y), sideways);
                continue;
            }
            full = block;
        }
        let ends = (vec2f(cell + ahead) - o.xz) * over.xz;
        let end = max(min(ends.x, ends.y), t);
        let y1 = o.y + d.y * min(end, far);
        let hit = world[column(cell)] & span(row(min(y0, y1)), row(max(y0, y1)));
        if (any(hit != vec4u(0u))) {
            let up = d.y > 0.0;
            var y = 0;
            if (up) { y = lowest(hit); } else { y = highest(hit); }
            if (y == row(y0)) { return vec3f(t, face, f32(y)); }
            let level = f32(y - LOWEST) + select(1.0, 0.0, up);
            return vec3f((level - o.y) * over.y, select(2.0, 3.0, up), f32(y));
        }
        if (end >= far) { break; }
        t = end;
        let sideways = ends.x < ends.y;
        face = select(faces.y, faces.x, sideways);
        cell += select(vec2i(0, next.y), vec2i(next.x, 0), sideways);
    }
    return vec3f(far, MISSED, 0.0);
}
fn normal_of(face: f32) -> vec3f {
    let f = i32(face);
    let side = 1.0 - 2.0 * f32(f & 1);
    let axis = f >> 1u;
    return vec3f(select(0.0, side, axis == 0), select(0.0, side, axis == 1), select(0.0, side, axis == 2));
}

// What glows at a tile that a ray has met: which light it is, or -1.
fn glow_at(at: vec2i, y: f32) -> i32 {
    let i = column(at);
    let four = world[EXTRAS + (i >> 1u)];
    let two = select(four.xy, four.zw, (i & 1u) == 1u);
    for (var k = 0; k < 2; k++) {
        let one = select(two.x, two.y, k == 1);
        if ((one & 255u) != 0u && y >= f32((one >> 8u) & 255u) && y < f32((one >> 16u) & 255u)) { return i32(one & 255u) - 1; }
    }
    return -1;
}
// The paint of the room there: `y` in tiles from the water.
fn paint_at(at: vec2i, y: f32) -> u32 {
    let i = column(at);
    let four = world[EXTRAS + (i >> 1u)];
    let two = select(four.xy, four.zw, (i & 1u) == 1u);
    return select(two.x, two.y, y >= 22.0) >> 24u;
}

// Colours packed into 32 bits: nine for each, and five for how bright all of them are.
fn pack_light(c: vec3f) -> u32 {
    let v = clamp(c, vec3f(0.0), vec3f(65000.0));
    let most = max(max(v.x, v.y), max(v.z, 1e-6));
    let e = clamp(i32(floor(log2(most))) + 16, 0, 31);
    let scale = exp2(f32(24 - e));
    let m = min(vec3u(floor(v * scale + 0.5)), vec3u(511u));
    return m.x | (m.y << 9u) | (m.z << 18u) | (u32(e) << 27u);
}
fn unpack_light(v: u32) -> vec3f {
    return vec3f(f32(v & 511u), f32((v >> 9u) & 511u), f32((v >> 18u) & 511u)) * exp2(f32(v >> 27u) - 24.0);
}

// Light is known at places 4 tiles apart, on six sides of each. NOTHING for those within a wall.
fn probe(at: vec3i) -> u32 {
    let a = vec2u(at.xz);
    let slot = (((a.y >> 4u) & 7u) << 3u) | ((a.x >> 4u) & 7u);
    return ((slot << 13u) | (u32(clamp(at.y, 0, 31)) << 8u) | ((a.y & 15u) << 4u) | (a.x & 15u)) * 6u;
}
// The light that falls on something at `p` that looks along `face`. `p` should lie two tiles in front of it: then none of the places
// around it is behind a wall.
fn light_at(p: vec3f, face: f32) -> vec3f {
    let g = (p + vec3f(0.0, f32(LOWEST), 0.0)) / 4.0;
    let base = vec3i(floor(g));
    let f = fract(g);
    let side = u32(face);
    var sum = vec4f(0.0);
    for (var k = 0; k < 8; k++) {
        let c = vec3i(k & 1, (k >> 1u) & 1, k >> 2u);
        let packed = probes[probe(base + c) + side];
        let w = select(1.0 - f.x, f.x, c.x == 1) * select(1.0 - f.y, f.y, c.y == 1) * select(1.0 - f.z, f.z, c.z == 1) + 1e-4;
        if (packed != NOTHING) { sum += vec4f(unpack_light(packed), 1.0) * w; }
    }
    return sum.xyz / max(sum.w, 1e-3);
}

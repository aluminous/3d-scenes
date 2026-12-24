// Noise that comes round, for textures. `period`: after how many cells it does. `seed`: another one for each number.

fn scramble(p: vec2u) -> u32 {
    let q = 1103515245u * ((p >> vec2u(1u)) ^ p.yx);
    return 1103515245u * (q.x ^ (q.y >> 3u));
}

fn wrap_cell(i: vec2i, period: vec2i) -> vec2i {
    return ((i % period) + period) % period;
}

fn cell_value(i: vec2i, period: vec2i, seed: i32) -> f32 {
    let c = wrap_cell(i, period);
    return f32(scramble(vec2u(vec2i(c.x + seed * 157, c.y + seed * 211 + 3))) & 0xffffu) / 65535.0;
}

fn cell_slope(i: vec2i, period: vec2i, seed: i32) -> vec2f {
    let c = wrap_cell(i, period);
    let a = f32(scramble(vec2u(vec2i(c.x + seed * 131, c.y + seed * 317 + 7))) & 0xffffu) / 65535.0 * 6.2831853;
    return vec2f(cos(a), sin(a));
}

/// Soft hills and valleys around 0.
fn hills(p: vec2f, period: vec2i, seed: i32) -> f32 {
    let i = vec2i(floor(p));
    let f = fract(p);
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let a = dot(cell_slope(i, period, seed), f);
    let b = dot(cell_slope(i + vec2i(1, 0), period, seed), f - vec2f(1.0, 0.0));
    let c = dot(cell_slope(i + vec2i(0, 1), period, seed), f - vec2f(0.0, 1.0));
    let d = dot(cell_slope(i + vec2i(1, 1), period, seed), f - vec2f(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

/// Hills with smaller hills on them.
fn rough_hills(uv: vec2f, period: i32, octaves: i32, seed: i32) -> f32 {
    var cells = period;
    var height = 0.5;
    var sum = 0.0;
    for (var i = 0; i < octaves; i++) {
        sum += height * hills(uv * f32(cells), vec2i(cells), seed + i);
        cells *= 2;
        height *= 0.5;
    }
    return sum;
}

/// Points strewn about, one to a cell. Distance to the nearest, to the next, and a value that belongs to the nearest.
fn scatter(p: vec2f, period: vec2i, seed: i32) -> vec3f {
    let i = vec2i(floor(p));
    let f = fract(p);
    var first = 9.0;
    var second = 9.0;
    var id = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let q = vec2i(x, y);
            let o = vec2f(q) + vec2f(cell_value(i + q, period, seed), cell_value(i + q, period, seed + 9)) - f;
            let d = dot(o, o);
            if d < first {
                second = first;
                first = d;
                id = cell_value(i + q, period, seed + 5);
            } else if d < second {
                second = d;
            }
        }
    }
    return vec3f(sqrt(first), sqrt(second), id);
}

struct Sheet {
    @builtin(position) pixel: vec4f,
    @location(0) uv: vec2f,
    @location(1) @interpolate(flat, either) layer: i32,
}

/// Covers one layer of a texture. The number of the instance says which.
@vertex
fn sheet(@builtin(vertex_index) i: u32, @builtin(instance_index) layer: u32) -> Sheet {
    let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return Sheet(vec4f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), uv, i32(layer));
}

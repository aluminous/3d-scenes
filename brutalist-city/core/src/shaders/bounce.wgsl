// Fills the grid of bounce_grid.wgsl: rays go out from each point and find out what the sun shines on there.

/// Points at the same place along the avenue.
struct Slice {
    at: f32,        // where that is, relative to the camera
    layer: u32,     // in the grid
    keep: f32,      // how much stays of what was found before, 0 to 1
    turn: f32,      // the rays go out in other directions for each number
}

@group(1) @binding(30) var<storage, read_write> points: array<vec4f>;
@group(1) @binding(31) var<uniform> slices: array<Slice, 64>;
@group(1) @binding(32) var grid: texture_storage_3d<rgba16float, write>;
@group(1) @binding(33) var<storage, read> before: array<vec4f>; // `points` as they were when all this began

const RAYS = 32;
/// How much light concrete throws back, and the ground.
const WALLS = 0.42;
const PAVING = 0.30;

/// Whether something is there. The map of heights knows no space below a bridge.
fn filled(p: vec3f) -> bool {
    return city_height(p.xz) > p.y + frame.camera.y;
}

/// A point inside a building stands for the nearest place outside. w is 0 if there is none.
fn free_place(p: vec3f) -> vec4f {
    if !filled(p) {
        return vec4f(p, 1.0);
    }
    let to_street = select(1.0, -1.0, p.x > street_at(p.z));
    for (var i = 1; i <= 4; i++) {
        let r = f32(i) * 2.4;
        for (var k = 0; k < 4; k++) {
            let way = select(vec2f(0.0, f32(k) - 2.0), vec2f(to_street * (1.0 - f32(k)), 0.0), (k & 1) == 0);
            let q = p + vec3f(way.x, 0.0, way.y) * r;
            if !filled(q) {
                return vec4f(q, 1.0);
            }
        }
    }
    return vec4f(p, 0.0);
}

/// What a surface at p gets that others have thrown back before.
fn thrown_before(p: vec3f, n: vec3f) -> f32 {
    let at = place_in_grid(p + n * 3.0);
    if any(at.yz < vec2f(0.0)) || any(at.yz >= vec2f(1.0)) {
        return 0.0;
    }
    let point = before[number_of_point(vec3u(vec3f(fract(at.x), at.yz) * POINTS))];
    return max(dot(point.xyz, n) + point.w, 0.0);
}

fn number_of_point(at: vec3u) -> u32 {
    return (at.x * u32(POINTS.y) + at.y) * u32(POINTS.z) + at.z;
}

/// Light that comes to p from this direction, relative to that of the sun.
fn light_along(p: vec3f, way: vec3f) -> f32 {
    var start = 0.0;
    var end = 0.6;
    for (var i = 0; !filled(p + way * end); i++) {
        if i == 13 || p.y + frame.camera.y + way.y * end > 160.0 {
            return 0.0;
        }
        start = end;
        end = end * 1.3 + 0.5;
    }
    for (var i = 0; i < 4; i++) {
        let middle = (start + end) * 0.5;
        if filled(p + way * middle) {
            end = middle;
        } else {
            start = middle;
        }
    }

    let q = p + way * start;
    let x = vec2f(1.2, 0.0);
    let slope = vec2f(city_height(q.xz - x.xy) - city_height(q.xz + x.xy), city_height(q.xz - x.yx) - city_height(q.xz + x.yx));
    let n = normalize(vec3f(slope.x, 2.4, slope.y));
    var light = thrown_before(q, n);
    let facing = dot(n, frame.light);
    if facing > 0.0 {
        light += facing / PI * quick_light(q + n * 0.4);
    }
    return light * select(WALLS, PAVING, n.y > 0.8 && q.y + frame.camera.y < 2.0);
}

@compute @workgroup_size(4, 8)
fn throw_back(@builtin(global_invocation_id) id: vec3u) {
    let slice = slices[id.z];
    let at = (vec2f(id.xy) + 0.5) * POINTS_APART + GRID_FROM;
    let place = free_place(vec3f(at.y + street_at(slice.at), at.x - frame.camera.y, slice.at));

    // the usual light where one cannot know better
    let away = normalize(frame.light.xz + 1e-4) * -0.5;
    var found = vec4f(away.x, 0.0, away.y, 0.85) * max(frame.light.y, 0.06) * 0.06;
    if place.w > 0.0 {
        found = vec4f(0.0);
        for (var i = 0; i < RAYS; i++) {
            let y = 1.0 - (f32(i) + fract(slice.turn * 0.618 + 0.5)) * 2.0 / f32(RAYS);
            let angle = (f32(i) + slice.turn * 0.755) * 2.39996;
            let way = vec3f(vec2f(cos(angle), sin(angle)) * sqrt(1.0 - y * y), y).xzy;
            found += vec4f(way * 2.0, 1.0) * light_along(place.xyz, way);
        }
        found /= f32(RAYS);
    }
    let number = number_of_point(vec3u(slice.layer, id.xy));
    found = mix(found, points[number], slice.keep);
    points[number] = found;
    textureStore(grid, vec3u(slice.layer, id.xy), found);
}

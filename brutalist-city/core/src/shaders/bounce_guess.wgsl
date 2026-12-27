// Follows a ray through the map of heights, which knows no space below a bridge and no colors.

/// How much light concrete throws back, and the ground.
const WALLS = 0.42;
const PAVING = 0.30;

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

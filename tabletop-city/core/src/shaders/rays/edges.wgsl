// What is known of the sun in a pixel from the four nearest of those that have looked for it: how much of it is seen past all that
// stands far away, and past the rest, as in smooth.wgsl. Less than 0 if none of them lies on the same surface.
fn known_sun(at: vec2f, here: vec3f, n: vec3f, z: f32) -> vec2f {
    let last = vec2i(textureDimensions(light_map)) - 1;
    let q = at * .5 - .25;
    let base = floor(q);
    let f = q - base;
    let near = .05 + z * .003;
    var sum = 0.;
    var weight = 0.;
    var least = 1.;
    var most = 0.;
    for (var i = 0; i < 4; i++) {
        let k = vec2f(f32(i & 1), f32(i >> 1u));
        let there = clamp(vec2i(base + k), vec2i(0), last);
        let far = textureLoad(light_map, there, 0).a;
        let off = abs(dot(place_at(there * 2, far) - here, n));
        let faces = dot(unfold(textureLoad(shape_map, there * 2, 0).xy), n);
        if off < near && faces > .9 {
            let known = textureLoad(known_map, there, 0).rg;
            let share = select(1. - f.x, f.x, k.x > .5) * select(1. - f.y, f.y, k.y > .5) + .001;
            sum += known.r * share;
            weight += share;
            least = min(least, known.g);
            most = max(most, known.g);
        }
    }
    if weight == 0. {
        return vec2f(-1.);
    }
    return vec2f(sum / weight, select(least, .5, least != most));
}

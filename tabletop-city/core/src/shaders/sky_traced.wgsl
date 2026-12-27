// Light from all sides as rays have found it. It is known for one pixel in four, so each one looks at the four nearest of
// these and takes those that lie on the same surface.

// Rays find the glow of lit streets by themselves.
const STREETS_GLOW = 0.;

var<private> found: vec3f;

fn look_round(open: f32, leafy: bool) {
    let q = pixel * .5 - .25;
    let base = floor(q);
    let f = q - base;
    let last = vec2i(textureDimensions(found_light)) - 1;
    // leaves stick out of the crown for which the light is known
    let near = select(.05 + away * .002, 1.2 + away * .01, leafy);
    var sum = vec3f(0.);
    var weight = 0.;
    for (var i = 0; i < 4; i++) {
        let k = vec2f(f32(i & 1), f32(i >> 1u));
        let at = clamp(vec2i(base + k), vec2i(0), last);
        let light = textureLoad(found_light, at, 0);
        let expected = away + dot(slope, (base + k) * 2. + .5 - pixel);
        var share = (select(1. - f.x, f.x, k.x > .5) * select(1. - f.y, f.y, k.y > .5) + .01)
            * exp(-abs(light.a - expected) / near);
        if !leafy {
            share *= .02 + pow(saturate(dot(unfold(textureLoad(found_shapes, at * 2, 0).xy), flat_normal)), 4.);
        }
        sum += light.rgb * share;
        weight += share;
    }
    // something so thin that none of the four has seen it: as other graphics cards would have it
    let above = flat_normal.y * .5 + .5;
    let guess = mix(mix(frame.ground_light[0].rgb, frame.sky_light[0].rgb, above),
        mix(frame.ground_light[1].rgb, frame.sky_light[1].rgb, above), look) * open;
    let known = saturate(weight * 60.);
    found = mix(guess, sum / max(weight, 1e-9), known);
}

// Rays know nothing of the relief that is only painted on: slopes of it get as much more or less as they would under an open
// sky.
fn on_relief(light_above: f32, i: i32) -> f32 {
    let above = select(frame.sky_light[0].rgb, frame.sky_light[1].rgb, i == 1);
    let below = select(frame.ground_light[0].rgb, frame.ground_light[1].rgb, i == 1);
    let grey = vec3f(.3, .5, .2);
    return dot(mix(below, above, light_above), grey) / dot(mix(below, above, flat_normal.y * .5 + .5), grey);
}
// Down in the streets the eye gets used to the shade, as in sky_guess.wgsl.
fn light_on_card(light_above: f32, open: f32) -> vec3f {
    return found * mix(1., open_sky, .9) * on_relief(light_above, 0) * (1. + .3 * frame.close);
}
fn light_on_stone(light_above: f32, open: f32) -> vec3f {
    return found * open_sky * on_relief(light_above, 1) * (1. + .4 * frame.close);
}

// Light from all sides, guessed from how high the buildings around are. See sky_traced.wgsl for graphics cards that can do
// better.

// How much of the glow of lit streets has to be made up.
const STREETS_GLOW = 1.;

// To be called before the others, with what `openness` says.
fn look_round(open: f32, leafy: bool) {}

// On card, together with what sunny places throw back.
fn light_on_card(light_above: f32, open: f32) -> vec3f {
    let around = mix(frame.ground_light[0].rgb, frame.sky_light[0].rgb, light_above) * open * mix(1., open_sky, .9)
        * (1. + .3 * frame.close);
    return around + frame.sun_light[0].rgb * .085 * (1. - .6 * light_above) * open;
}
// The same in the realistic look.
fn light_on_stone(light_above: f32, open: f32) -> vec3f {
    let around = mix(frame.ground_light[1].rgb, frame.sky_light[1].rgb, light_above) * open * open_sky;
    let grey = vec3f(1.05, 1., .93) * dot(around, vec3f(.3, .45, .25));
    return mix(around, grey, .45 * frame.close) * (1. + .4 * frame.close)
        + frame.sun_light[1].rgb * vec3f(.075, .066, .055) * (1. - .7 * light_above) * open;
}

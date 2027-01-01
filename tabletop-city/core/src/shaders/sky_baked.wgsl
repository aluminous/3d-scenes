// Light from all sides as it has been baked, see baked.rs: which share of the sky's light comes here, straight or thrown back,
// what sunny places throw back, and what windows and lamps do. Whatever has no tile has to guess.

// How much of the glow of lit streets has to be made up: as much as has to be guessed.
var<private> streets_glow: f32;

var<private> tile: vec3f;
// how much is known here, and what it is
var<private> sure: f32;
var<private> from_sky: f32;
var<private> thrown: f32;
var<private> lamplight: f32;

fn begin_sky(p: Point) {
    tile = p.tile;
}
fn look_round(open: f32, leafy: bool) {
    var at = tile.xy;
    sure = known.share;
    if tile.z > .5 {
        // towards the edge of the map it counts less and less
        let edge = min(min(at.x, 1. - at.x), min(at.y, 1. - at.y));
        sure *= rise(0., .12, edge);
        at = (at * (COUNTRY - 1.) + .5) / vec2f(known.page.x, known.page.y * known.pages);
    } else if at.x > .9999 {
        sure = 0.;
    }
    streets_glow = 1.;
    if sure <= 0. {
        return;
    }
    let down = at.y * known.pages;
    let page = floor(down);
    let it = textureSampleLevel(baked_light, smooth_edge, vec2f(at.x, down - page), i32(page), 0.);
    sure *= it.a;
    let light = it.rgb * it.rgb;
    from_sky = light.r;
    thrown = light.g * .5;
    lamplight = light.b;
    streets_glow = 1. - sure;
}

fn found_on(light_above: f32, i: i32) -> vec3f {
    let sky = select(frame.sky_light[0].rgb, frame.sky_light[1].rgb, i == 1);
    // card is a little blue
    let sun = select(frame.sun_light[0].rgb * vec3f(.95, 1., 1.06), frame.sun_light[1].rgb * vec3f(1.07, 1., .88), i == 1);
    return sky * from_sky * on_relief(light_above, i) + sun * thrown + shining(WARM, f32(i)) * lamplight * frame.night;
}
fn light_on_card(light_above: f32, open: f32) -> vec3f {
    let guess = guess_on_card(light_above, open);
    if sure <= 0. {
        return guess;
    }
    return mix(guess, found_on(light_above, 0) * mix(1., open_sky, .9) * (1. + .3 * frame.close), sure);
}
fn light_on_stone(light_above: f32, open: f32) -> vec3f {
    let guess = guess_on_stone(light_above, open);
    if sure <= 0. {
        return guess;
    }
    return mix(guess, found_on(light_above, 1) * open_sky * (1. + .4 * frame.close), sure);
}

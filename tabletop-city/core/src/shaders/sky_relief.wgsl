// Rays know nothing of the relief that is only painted on: slopes of it get as much more or less as they would under an open
// sky.
fn on_relief(light_above: f32, i: i32) -> f32 {
    let above = select(frame.sky_light[0].rgb, frame.sky_light[1].rgb, i == 1);
    let below = select(frame.ground_light[0].rgb, frame.ground_light[1].rgb, i == 1);
    let grey = vec3f(.3, .5, .2);
    return dot(mix(below, above, light_above), grey) / dot(mix(below, above, flat_normal.y * .5 + .5), grey);
}

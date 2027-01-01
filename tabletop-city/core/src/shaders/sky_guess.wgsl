// Light from all sides, guessed: see sky_open.wgsl. See sky_traced.wgsl and sky_baked.wgsl for graphics cards that can do better.

// How much of the glow of lit streets has to be made up.
const streets_glow = 1.;

fn begin_sky(p: Point) {}
// To be called before the others, with what `openness` says.
fn look_round(open: f32, leafy: bool) {}

fn light_on_card(light_above: f32, open: f32) -> vec3f {
    return guess_on_card(light_above, open);
}
fn light_on_stone(light_above: f32, open: f32) -> vec3f {
    return guess_on_stone(light_above, open);
}

// Water mirrors what rays have found behind it. The lens has nothing left to do: a small alpha only tells it that this is
// water.

// `c`: what the water looks like by itself. `strength`: how strongly it mirrors.
fn water_mirrors(c: vec3f, look: f32, strength: f32) -> vec4f {
    // As in resolve.wgsl, water shows more of a house than it truly would, or one would hardly notice. Of what is brighter than
    // walls in the sun, snow for example, that would be too much. Lamps are welcome to be bright.
    let sunny = (frame.sun_light[1].r + frame.sky_light[1].r) * .3;
    let most = mix(9., sunny, look) + frame.lit * 2.;
    // between waves a single ray easily misses what is thin, so the neighbours have a say, too
    var sum = vec3f(0.);
    var things = 0.;
    var all = 0.;
    for (var i = 0; i < 5; i++) {
        let k = vec2f(f32(i == 1) - f32(i == 2), f32(i == 3) - f32(i == 4));
        let there = textureLoad(found_mirrors, vec2i(pixel + k), 0);
        if abs(abs(there.a) - away - dot(slope, k)) < .06 + away * .004 {
            all += 1.;
            if there.a > 0. {
                let bright = max(there.r, max(there.g, max(there.b, 1e-4)));
                sum += there.rgb * (1. - .75 * max(1. - most / bright, 0.));
                things += 1.;
            }
        }
    }
    if things == 0. {
        return vec4f(c, .02);
    }
    return vec4f(mix(c, sum / things, clamp(strength * 1.5 + .16, 0., .85) * things / all), .02);
}

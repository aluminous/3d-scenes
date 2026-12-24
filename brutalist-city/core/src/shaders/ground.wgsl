// Ground that is not paved: lawns, trampled earth, gravel, water. And bark, which grows from it.

/// Patches of a meter or so: three sizes on grids turned different ways, so that none of them shows.
fn patchwork(at: vec2f, salt: f32, pixel: f32) -> vec4f {
    let large = fading_noise(at.yx / 2.0 + salt, 2.0, pixel) - 0.5;
    let middle = fading_noise(mat2x2f(0.6, -0.8, 0.8, 0.6) * at / 1.2 + salt, 1.2, pixel) - 0.5;
    let small = fading_noise(mat2x2f(0.8, -0.6, 0.6, 0.8) * at / 0.6 + salt, 0.6, pixel) - 0.5;
    return large * 0.62 + middle * 0.50 + small * 0.34 + 0.5;
}

/// People keep to a line that wanders along each side of the street. 1 in the middle of it.
fn trodden(at: vec2f) -> f32 {
    let side = select(9.0, 5.0, at.x < 0.0);
    let wander = 7.0 * looping_noise(vec2f(side, at.y / 24.0), 128.0).x + (noise(vec2f(at.y / 3.0, side)).x - 0.5) * 0.7;
    let used = ease(0.25, 0.4, looping_noise(vec2f(side + 10.0, at.y / 24.0), 128.0).x);
    return bump(abs(at.x) - 10.0 - wander, 0.55) * used;
}

/// The fields for everything that grows.
fn green_fields(p: Place, at: vec2f) -> Fields {
    let small = patchwork(at, 7.0, p.pixel);
    let middle = noise(at / 6.0 + (small.xy - 0.5) * 0.25 + 61.0);
    let wide = looping_noise(at / 24.0 + (middle.xy - 0.5) * 0.28 + 9.0, 128.0);
    let places = shuffle(p.at, wide, middle, small, 6.0);
    return Fields(wide, middle, small, dirt_at(p, places, 0.2, 0.4), places);
}

/// Blades of grass, fading to their average before they can shimmer.
fn blades(p: Place, f: Fields) -> vec4f {
    let average = vec4f(0.5, 0.5, 0.337, 0.244);
    if p.pixel >= 0.16 {
        return average;
    }
    return mix(shuffled(turf, 1.5, p, f.shuffle), average, ease(0.06, 0.16, p.pixel));
}

/// Mown grass, in the stripes that the mower leaves.
fn lawn(p: Place) -> Surface {
    let at = p.uv;
    let f = green_fields(p, at);
    let grass = blades(p, f);
    let soft = 0.06 + p.pixel;
    let stripe = ease(-soft, soft, sin(at.x * 2.618 + 0.3 * (f.middle.x - 0.5))) * 2.0 - 1.0;
    let mown = step(p.seed, 150.0);

    let lush = saturate(f.small.w * 0.55 + f.middle.w * 0.45 + (f.dirt.cloud - 0.5) * 0.5);
    var s = plain_surface(mix(vec3f(0.092, 0.150, 0.034), vec3f(0.170, 0.235, 0.062), lush));
    s.color *= 1.0 + 0.13 * stripe * mown * detail(1.2, p.pixel);
    let dry = ease(0.55, 0.85, f.wide.y * 0.5 + f.small.y * 0.5);
    s.color = mix(s.color, vec3f(0.180, 0.175, 0.070), dry * 0.55);
    s.color *= 0.42 + 1.72 * grass.b;
    if p.pixel < 0.05 { // dandelions and daisies
        let h = random(floor(at / 0.21) + 91.0);
        let away = length((fract(at / 0.21) - 0.2 - 0.6 * h.xy) * 0.21);
        let flower = (1.0 - ease(0.013, 0.013 + p.pixel, away)) * step(0.90, h.z + 0.10 * f.middle.y) * detail(0.06, p.pixel);
        s.color = mix(s.color, select(vec3f(0.72, 0.72, 0.68), vec3f(0.68, 0.52, 0.06), h.w < 0.3), flower);
    }
    s.slope = (grass.xy - 0.5) * 1.1;
    s.pores = 0.55 + 1.25 * grass.b;
    s.roughness = 0.95;
    s.kind = LEAF;
    return s;
}

/// What is steep in it are trunks and roots.
fn soil(p: Place) -> Surface {
    if abs(p.normal.y) < 0.8 {
        return bark(p);
    }
    return earth(p);
}

/// Trampled ground at the margin: mud, stones, moss, last year's grass.
fn earth(p: Place) -> Surface {
    let f = green_fields(p, p.at);
    let grass = blades(p, f);
    var stones = vec4f(0.5, 0.5, 0.5, 0.0);
    if p.pixel < 0.16 {
        stones = shuffled(stone, 1.2, p, f.shuffle);
    }
    let clods = fading_noise(p.at / 0.3, 0.3, p.pixel);
    let cloud = f.dirt.cloud - 0.5;
    let path = trodden(p.at);

    let mud = mix(vec3f(0.082, 0.063, 0.045), vec3f(0.125, 0.100, 0.074), saturate(f.small.z * 0.9 + cloud + 0.3 * path));
    var s = plain_surface(mud * (0.55 + 0.5 * f.dirt.dashes + 0.4 * f.dirt.cloud));
    var stony = ease(0.05, 0.35, (f.middle.y - 0.52) * 1.6 + (f.small.y - 0.5) * 0.9 + cloud * 0.5);
    stony *= detail(0.14, p.pixel) * (1.0 - 0.7 * path);
    s.color = mix(s.color, mix(vec3f(0.10, 0.097, 0.09), vec3f(0.30, 0.285, 0.26), stones.b), stony * stones.a * 0.9);
    s.slope = (stones.xy - 0.5) * 2.4 * stony + (clods.xy - 0.5) * 0.35;

    var growth = (f.wide.x - 0.5) * 1.2 + (f.middle.x - 0.5) * 1.1 + (f.small.x - 0.5) * 1.1 + cloud * 0.7;
    growth += (clods.x - 0.5) * 0.25 + (grass.b - 0.337) * 0.7 - 1.1 * path;
    let cover = ease(-0.10, 0.22, growth) * (1.0 - 0.6 * stony);
    let dead = saturate(grass.a * 0.8 + (f.middle.z - 0.55) * 1.1 + (f.small.y - 0.5) * 0.5);
    let color = mix(mix(vec3f(0.060, 0.073, 0.030), vec3f(0.098, 0.102, 0.044), f.small.w), vec3f(0.225, 0.186, 0.100), dead);
    s.color = mix(s.color, color * (0.16 + 2.5 * grass.b), cover);
    s.slope = mix(s.slope, (grass.xy - 0.5) * 1.7, cover);
    s.pores = mix(0.9, 0.35 + 1.6 * grass.b, cover);
    s.roughness = 0.95;
    s.kind = GROUND;
    return s;
}

/// Pebbles on flat roofs, with moss between them.
fn gravel(p: Place) -> Surface {
    let small = patchwork(p.at, 3.0, p.pixel);
    let middle = noise(mat2x2f(0.91, -0.42, 0.42, 0.91) * p.at / 4.3 + (small.xy - 0.5) * 0.28 + 23.0);
    let wide = noise(p.at / 19.0);
    let places = shuffle(p.at, wide, middle, small, 2.0);
    let dirt = dirt_at(p, places, 0.2, 0.4);
    var stones = vec4f(0.5, 0.5, 0.5, 1.0);
    if p.pixel < 0.4 {
        stones = mix(shuffled(stone, 1.9, p, places), vec4f(0.5, 0.5, 0.5, 0.88), ease(0.2, 0.4, p.pixel));
    }

    let light = stones.b * stones.b * 1.15;
    var s = plain_surface(mix(vec3f(0.15, 0.146, 0.138), vec3f(0.45, 0.437, 0.41), light) * (0.72 + 0.5 * middle.x));
    s.color *= mix(vec3f(1.0), vec3f(1.05, 0.86, 0.70), small.y * 0.5);
    s.slope = (stones.xy - 0.5) * 2.9 * detail(0.13, p.pixel);
    s.pores = mix(1.0, 0.45 + 0.55 * stones.a, detail(0.13, p.pixel));

    let damp = (wide.x - 0.5) * 1.3 + (middle.w - 0.5) * 0.8 + (small.z - 0.5) * 0.8;
    let mossy = ease(0.06, 0.66, damp + (dirt.cloud - 0.5) * 1.1 + (stones.a - 0.5) * 0.25);
    s.color = mix(s.color, mix(vec3f(0.050, 0.060, 0.026), vec3f(0.125, 0.125, 0.060), dirt.cloud), mossy * 0.66);
    s.slope *= 1.0 - 0.6 * mossy;
    let stained = (wide.z - 0.5) * 1.2 + (middle.z - 0.5) * 0.8 + (small.w - 0.5) * 0.5 + (dirt.cloud - 0.5) * 0.9;
    s.color *= 1.0 - 0.34 * ease(-0.1, 0.7, stained);
    s.roughness = 0.94;
    return s;
}

/// Furrowed bark, a little green in places.
fn bark(p: Place) -> Surface {
    let at = p.at * vec2f(1.6, 0.5) + p.seed * 0.13;
    let rough = textureSampleGrad(grunge, grain, at, p.at_dx * 1.6, p.at_dy * 0.5);
    let n = noise(vec2f(p.at.x / 0.05, p.at.y / 0.35) + p.seed);
    let ridge = ease(0.25, 0.7, rough.g * 0.6 + n.x * 0.5);
    let color = mix(vec3f(0.105, 0.088, 0.070), vec3f(0.11, 0.12, 0.075), n.z * rough.r * 1.3);
    var s = plain_surface(mix(vec3f(0.028, 0.022, 0.018), color, ridge));
    s.slope.x = (n.y - 0.5) * 1.4;
    s.pores = 0.55 + 0.45 * ridge;
    s.roughness = 0.95;
    return s;
}

/// Only its color: waves and reflections come with the light. In a pool it is stirred up where the water from the bowl falls in,
/// and in the bowl by the jet. There, `uv` counts meters from a point far off the middle, see cap() in builder.rs.
fn water(p: Place) -> Surface {
    var s = plain_surface(vec3f(0.030, 0.062, 0.054));
    let out = length(p.uv - 50.0);
    let bowl = p.world.y > 1.3;
    s.pores = 1.0 - 0.5 * select(ease(1.9, 0.8, out) * step(out, 3.0), 0.8, bowl) * (1.0 - frame.snow);
    s.roughness = 0.03;
    s.kind = WATER;
    return s;
}

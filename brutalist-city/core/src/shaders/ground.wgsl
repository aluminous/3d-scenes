// Ground that is not paved: lawns, beds, the iron grilles around trees, gravel, water.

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

/// In beds and round the trees on the pavement.
fn soil(p: Place) -> Surface {
    if has(p, FLAG_GRILLE) {
        return grille(p);
    }
    return planted(p);
}

/// The iron grille over the roots of a street tree. Its slots run in squares round the hole that the trunk stands in.
fn grille(p: Place) -> Surface {
    let at = p.uv - 0.5 * p.size;
    let out = max(abs(at.x), abs(at.y));
    let along = select(at.x, at.y, abs(at.x) > abs(at.y));
    let from_hole = length(at) - 0.30;
    let soft = 0.5 * p.pixel + 0.001;

    var slots = line(abs(fract(out / 0.07) - 0.5) * 0.07, 0.015, p.pixel);
    slots *= 1.0 - line(abs(fract(along / 0.24) - 0.5) * 0.24, 0.016, p.pixel);
    slots *= 1.0 - line(abs(abs(at.x) - abs(at.y)) * 0.71, 0.022, p.pixel); // ribs to the corners
    slots *= ease(-soft, soft, from_hole - 0.045) * ease(-soft, soft, 0.835 - out);
    let hole = 1.0 - ease(-soft, soft, from_hole);

    let ground = planted(p);
    var s = metal(p);
    s.color = s.color * 1.1 + 0.020; // shoes keep it bright
    s.color = mix(mix(s.color, ground.color * 0.3, slots), ground.color, hole);
    s.slope = ground.slope * hole;
    s.pores = mix(mix(1.0, 0.4, slots), ground.pores, hole);
    s.roughness = mix(s.roughness, 0.95, max(slots, hole));
    return s;
}

/// Small leaves in sheets of `size` meters side by side, each turned its own way.
fn strewn(p: Place, size: f32, salt: f32) -> vec4f {
    let at = p.at / size + salt;
    let h = random(floor(at) + salt * 40.0);
    let turn = select(vec2f(1.0), vec2f(-1.0), h.xy > vec2f(0.5)) / size;
    let uv = (fract(at) - 0.5) * turn * size + 0.5;
    if h.z > 0.5 {
        return textureSampleGrad(leaves, cut_out, uv.yx, 1, (p.at_dx * turn).yx, (p.at_dy * turn).yx);
    }
    return textureSampleGrad(leaves, cut_out, uv, 1, p.at_dx * turn, p.at_dy * turn);
}

/// Crumbs of soil and bark, and low creepers that have covered most of it, along the rim before all.
fn planted(p: Place) -> Surface {
    let f = green_fields(p, p.at);
    var crumbs = vec4f(0.5, 0.5, 0.5, 0.75);
    if p.pixel < 0.06 {
        crumbs = mix(shuffled(stone, 0.5, p, f.shuffle), crumbs, ease(0.02, 0.06, p.pixel));
    }
    let brown = mix(vec3f(0.050, 0.036, 0.026), vec3f(0.140, 0.098, 0.065), saturate(crumbs.b + (f.small.y - 0.5) * 1.2));
    var s = plain_surface(brown * mix(0.35, 1.0, crumbs.a));
    s.slope = (crumbs.xy - 0.5) * 2.4;
    s.pores = 0.4 + 0.6 * crumbs.a;
    s.roughness = 0.95;
    s.kind = GROUND;

    let rim = min(p.uv, p.size - p.uv);
    let clods = fading_noise(p.at / 0.15, 0.15, p.pixel);
    let cover = saturate(0.76 + (f.small.x - 0.5) * 2.0 + (clods.x - 0.5) * 0.6 + 0.3 * ease(0.35, 0.0, min(rim.x, rim.y)));
    for (var i = 0; i < 2; i++) { // the lower leaves, then those on top
        let leaf = strewn(p, select(0.32, 0.375, i == 1), f32(i) * 0.5);
        let share = min(1.0, cover * 1.25);
        // from afar single leaves run together. Then as much of the soil is covered as before, but evenly
        let there = mix(ease(0.40, 0.60, leaf.a * share), 0.3 * share, ease(0.008, 0.05, p.pixel));
        let light = saturate(leaf.r + 0.4 * (f.small.z - 0.5));
        let green = mix(vec3f(0.032, 0.070, 0.020), vec3f(0.125, 0.190, 0.048), light) * select(0.55, 1.0, i == 1);
        s.color = mix(s.color, green, there);
        s.slope = mix(s.slope, vec2f(leaf.b - 0.5, light - 0.5) * 0.9, there);
        s.pores = mix(s.pores, select(0.55, 0.75, i == 1) + 0.25 * light, there);
        s.roughness = mix(s.roughness, 0.6, there);
        if there > 0.5 {
            s.kind = LEAF;
        }
    }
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

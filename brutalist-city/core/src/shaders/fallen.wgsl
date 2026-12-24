// Petals and yellow leaves on the ground below the trees that they have fallen from.

/// How much of a pixel one of them covers, and a random value that belongs to it.
struct Speck {
    much: f32,
    own: f32,
}

/// One lies in some of the cells of a grid. `size`: half its length and half its width; `lobes`: how far the points of a leaf
/// stick out.
fn speck_at(at: vec2f, cell: f32, size: vec2f, lobes: f32, dense: f32, pixel: f32) -> Speck {
    let id = floor(at / cell);
    let h = random(id);
    if h.w >= dense {
        return Speck(0.0, 0.0);
    }
    let off = at - (id + 0.5) * cell - (h.xy - 0.5) * (cell - 2.0 * size.x);
    let turn = h.z * TAU;
    let q = vec2f(off.x * cos(turn) + off.y * sin(turn), off.y * cos(turn) - off.x * sin(turn)) / size;
    let edge = 1.0 - lobes * (0.5 + 0.5 * cos(5.0 * atan2(q.y, q.x)));
    let away = (length(q) - edge) * size.y;
    return Speck(1.0 - ease(-0.6 * pixel, 0.6 * pixel + 0.0005, away), fract(h.z * 7.0));
}

/// Lays them on whatever is there already.
fn fallen_on(s: ptr<function, Surface>, p: Place, much: f32) {
    let below = textureSampleLevel(fallen, clamped, (p.ray.xz - frame.map.xy) / frame.map.z + 0.5, 0.0).rg * much;
    if below.x + below.y < 0.01 {
        return;
    }
    var at = p.world.xz;
    if (*s).kind == WATER {
        at += frame.time * vec2f(0.013, 0.04);
    }
    // feet and gusts have pushed them together
    let heaps = noise(at / 1.5).x * 0.5 + noise(at / 0.375).y * 0.5;
    let dense = below * vec2f(0.25 + ease(0.32, 0.64, heaps), 0.1 + 0.7 * ease(0.40, 0.75, heaps));

    // farther away one sees little heaps of them, and in the end only their color
    let shown = vec2f(detail(0.04, p.pixel), detail(0.12, p.pixel));
    let small = fading_noise(at / 0.09375, 0.09375, p.pixel).z * 0.6 + fading_noise(at.yx / 0.1875, 0.1875, p.pixel).w * 0.4;
    var petals = dense.x * mix(0.5, 1.1 * ease(0.25, 0.75, small), 0.8);
    var pale = 0.5;
    if dense.x > 0.0 && shown.x > 0.0 {
        let a = speck_at(at, 0.0234375, vec2f(0.0095, 0.0075), 0.0, dense.x, p.pixel);
        let b = speck_at(at + vec2f(0.011, 0.015), 0.0234375, vec2f(0.0095, 0.0075), 0.0, dense.x * 0.9, p.pixel);
        petals = mix(petals, max(a.much, b.much), shown.x);
        pale = mix(pale, select(b.own, a.own, a.much > b.much), shown.x);
    }
    var leaves = dense.y * 0.28;
    var brown = 0.5;
    if dense.y > 0.0 && shown.y > 0.0 {
        let c = speck_at(at, 0.1875, vec2f(0.052, 0.046), 0.45, dense.y, p.pixel);
        leaves = mix(leaves, c.much, shown.y);
        brown = mix(brown, c.own, shown.y);
    }

    (*s).color = mix((*s).color, mix(vec3f(0.80, 0.40, 0.49), vec3f(0.92, 0.70, 0.75), pale), petals);
    (*s).color = mix((*s).color, mix(vec3f(0.44, 0.31, 0.05), vec3f(0.22, 0.12, 0.04), brown), leaves);
    let covered = max(petals, leaves);
    (*s).slope *= 1.0 - 0.7 * covered;
    (*s).pores = mix((*s).pores, 1.0, covered);
    (*s).roughness = mix((*s).roughness, 0.7, covered);
}

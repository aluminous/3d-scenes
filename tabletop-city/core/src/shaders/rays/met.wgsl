// What comes back along a ray from whatever it has met. Colours are those of city.wgsl, land.wgsl, tree.wgsl and water.wgsl,
// but without their finer patterns.

// What something looks like: how much of the light it throws back, and light of its own.
struct Coat {
    colour: vec3f,
    glow: vec3f,
}

// The four bytes of a number, lowest first. Not with unpack4xU8: if one of its bytes says which layer or entry to read, as the
// first one does here, the compiler for the Adreno 830 leaves the bytes above on it (brutalist-city/PROGRESS.md).
fn bytes_of(word: u32) -> vec4i {
    return vec4i((vec4u(word) >> vec4u(0u, 8u, 16u, 24u)) & vec4u(0xffu));
}

// Light from the sky in this direction.
fn sky_from(way: vec3f, look: f32) -> vec3f {
    let above = mix(frame.sky_light[0].rgb, frame.sky_light[1].rgb, look);
    let below = mix(frame.ground_light[0].rgb, frame.ground_light[1].rgb, look);
    return mix(below, above, rise(-.08, .02, way.y));
}

// The sun, looked up in the maps of shadows. They say nothing of what lies past their far end, see `sunlit` in around.wgsl.
fn quick_shadow(p: vec3f, n: vec3f) -> f32 {
    let a = (frame.near_shade * vec4f(p + n * frame.shade_step.x * 1.6, 1.)).xyz;
    if max(abs(a.x - .5), abs(a.y - .5)) < .49 && a.z < 1. {
        return textureSampleCompareLevel(near_map, shade_sampler, a.xy, a.z);
    }
    let b = (frame.far_shade * vec4f(p + n * frame.shade_step.y * 1.6, 1.)).xyz;
    if max(abs(b.x - .5), abs(b.y - .5)) < .49 && b.z < 1. {
        return textureSampleCompareLevel(far_map, shade_sampler, b.xy, b.z);
    }
    return 1.;
}

// Glows of windows and lamps come out this strong, see `paper` and `realistic`.
fn shining(colour: vec3f, look: f32) -> vec3f {
    return mix(mix(vec3f(1., .60, .30), colour, .35) * .8, colour * 1.15, look);
}

fn tree_coat(met: Met, p: vec3f, look: f32) -> Coat {
    let at = &trees[met.tree];
    let random = at[6].x;
    let kind = at[6].y;
    if p.y - at[3].y < 2.2 * at[2].y {
        return Coat(mix(vec3f(.7), vec3f(.16, .11, .07), look), vec3f(0.));
    }
    return Coat(leaves_of(random, kind, look), vec3f(0.));
}
// Crowns from afar.
fn leaves_of(random: f32, kind: f32, look: f32) -> vec3f {
    var photo = mix(vec3f(.065, .125, .035), vec3f(.135, .175, .05), random);
    photo = mix(photo, vec3f(.035, .085, .045), min(kind, 1.));
    if kind > 1.5 {
        photo = mix(vec3f(.10, .175, .04), vec3f(.19, .23, .06), random) * .85;
    }
    photo = mix(photo, vec3f(.30, .16, .05), step(.95, fract(random * 7.3)) * max(0., 1. - kind)) * 1.15;
    return mix(mix(vec3f(.90, .895, .88), vec3f(.80, .74, .64), .55 * step(.78, fract(random * 13.7))), photo, look);
}

// Open country, all its patterns run together.
fn country_of(col: vec4f, p: vec3f, look: f32) -> vec3f {
    let woods = rise(.28, .55, col.r);
    let fields = rise(.35, .6, col.g * step(col.r, .5));
    var photo = mix(vec3f(.155, .178, .061), vec3f(.24, .22, .07), fields);
    photo = mix(photo, mix(vec3f(.052, .092, .030), vec3f(.030, .064, .034), frame.relief.z) * 1.1, woods);
    photo = mix(photo, vec3f(.80, .835, .885), rise(frame.relief.y - 50., frame.relief.y + 60., p.y));
    let sheet = mix(vec3f(.90, .905, .90), vec3f(.80, .84, .86), woods * .42);
    return mix(sheet, photo, look);
}

// What has been met looks like this. `wide`: how many metres one pixel sees of it. `lamps`: whether single lamps show.
fn coat_of(met: Met, p: vec3f, look: f32, wide: f32, lamps: bool) -> Coat {
    if met.sort == TREE {
        return tree_coat(met, p, look);
    }
    let paint = unpack4x8unorm(met.paint);
    if met.sort == LEAF {
        return Coat(leaves_of(paint.r, paint.g * 2., look), vec3f(0.));
    }
    let it = finishes[met.corners.x];
    let mat = bytes_of(it.mat);
    var col = unpack4x8unorm(it.col);
    if met.sort == POND {
        // it mirrors, too
        let deep = mix(vec3f(.002, .285, .66) * .8, vec3f(.010, .052, .066) * 1.5, look);
        return Coat(deep + mix(.02, .1, look), vec3f(0.));
    }
    if met.sort == SOMEBODY || (met.sort == THING && mat.y > 0) {
        col = vec4f(paint.rgb, col.a);
    }
    let tint = col.rgb * col.rgb;
    let layer = mat.x;
    let kind = mat.z;
    let flag = mat.w;
    if kind == KIND_LAND || kind == KIND_CARD {
        return Coat(country_of(col, p, look), vec3f(0.));
    }
    let uv = vec2f(it.u, it.v) * met.at.x + vec2f(finishes[met.corners.y].u, finishes[met.corners.y].v) * met.at.y
        + vec2f(finishes[met.corners.z].u, finishes[met.corners.z].v) * met.at.z;
    var card = plain_card(tint, col.a, layer < LAYERS);
    var photo = tint;
    var glow = vec3f(0.);
    // a tile of the maps is about 17 m wide
    let level = log2(max(wide, .01) * f32(textureDimensions(colour_map).x) / 17.);
    if kind > KIND_NONE && kind <= KIND_GROUND {
        // streets and paths
        let own = select(LAYER_ASPHALT, layer, layer < LAYERS);
        let t = textureSampleLevel(colour_map, maps, p.xz * .06, own, level).rgb;
        photo = tint * (t * t) * 1.75;
        if kind == KIND_PATH {
            photo = tint * .62;
        } else if kind == KIND_PITCH || kind == KIND_HELIPAD {
            photo = tint * .5;
        }
        if kind <= KIND_HIGHWAY || kind == KIND_CROSS {
            // the light of lamps on the road is painted there
            let q = vec2f(abs(uv.x) - select(f32(mat.y) - 1.2, 9.5, kind == KIND_HIGHWAY), rest(uv.y, 26.) - 13.);
            glow = shining(WARM, look) * exp(-dot(q, q) / 46.) * .44 * frame.night;
        }
    } else if layer < LAYERS {
        // walls, roofs and pavements
        let a = textureSampleLevel(colour_map, maps, uv * .25, layer, level);
        let f = textureSampleLevel(finish_map, maps, uv * .25, layer, level);
        let c = a.rgb * a.rgb;
        photo = c * mix(vec3f(1.), tint * 1.12, a.a);
        card = mix(card * (.955 + .1 * f.a), vec3f(.266, .366, .496), f.b * select(.84, .5, layer <= LAYER_GLASSDARK));
        if layer == LAYER_GRASS {
            card = vec3f(dot(card, vec3f(.333)));
        }
        if layer > LAYER_SHOP {
            card *= .93 + .16 * dot(c, vec3f(.33));
        } else if f.b > .02 {
            // glass mirrors the sky, and at night there is light behind it
            photo += frame.sky_light[1].rgb / max(frame.sky_light[1].b, 1e-3) * f.b * .16;
            if frame.lit > 0. {
                let cell = floor(uv);
                let seed = f32(mat.y);
                let light = room_light(cell, layer, seed, hash(cell.yx + seed * 1.7 + 9.), rise(1.4, 4.4, wide));
                glow = shining(light.rgb, look) * light.a * f.b;
            }
        }
    } else {
        // all that is plainly coloured, and lamps
        if kind == KIND_GLASSPANE {
            card = mix(card, vec3f(.62, .74, .86), .7);
            photo = photo * .4 + .1;
        }
        if flag > 19 || met.sort == SOMEBODY {
            card = mix(card, blue(max(flag, 20 + (mat.y & 3))), .8);
        } else if flag == FLAG_BLUE {
            card = tint * 1.05;
        } else if flag == FLAG_WARM {
            glow = shining(WARM, look) * frame.lit;
        } else if lamps && flag == FLAG_COLOUR {
            glow = shining(tint * 1.6, look) * frame.night * 1.7;
        } else if lamps && flag == FLAG_HEAD {
            glow = shining(tint, look) * frame.night * 2.6;
        }
    }
    return Coat(mix(card, photo, look), glow);
}

// The light that comes back from what a ray has met at p. `wide` and `lamps` as above.
fn light_from(met: Met, p: vec3f, look: f32, wide: f32, lamps: bool) -> vec3f {
    let coat = coat_of(met, p, look, wide, lamps);
    let n = met.normal;
    let sun_light = mix(frame.sun_light[0].rgb, frame.sun_light[1].rgb, look);
    let above = n.y * .5 + .5;
    let open = openness(p, n);
    var light = (mix(mix(frame.ground_light[0].rgb, frame.sky_light[0].rgb, above),
        mix(frame.ground_light[1].rgb, frame.sky_light[1].rgb, above), look) + sun_light * .08 * (1. - .6 * above)) * open;
    let slant = dot(n, frame.sun);
    if slant > 0. {
        light += sun_light * slant * quick_shadow(p, n) * cloud_shadow(p);
    }
    if frame.night > 0. {
        // the lamps of the street
        let around = heights_at(p.xz);
        let up = max(p.y - around.b, 0.);
        let pool = textureSampleLevel(lamp_map, smooth_edge, (p.xz + vec2f(0., 250.)) / 3840. + .5, 0.).r;
        let high = max(up - 1.5, 0.) / 5.5;
        light += (vec3f(1., .52, .2) * exp(-up / 10.) * rise(1., 9., around.g)
            + vec3f(1., .64, .32) * pool * exp(-high * high) * (.42 + .58 * max(n.y, 0.)) * 1.9)
            * frame.night * mix(.34, .62, look);
    }
    return coat.colour * light + coat.glow;
}

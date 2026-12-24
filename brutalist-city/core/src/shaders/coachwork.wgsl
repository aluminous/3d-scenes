// Painted sheet metal: the bodies of cars, vans, lorries, buses and boats, with every gap, grille and letter that is on them.
// What stands out from it, such as wheels, lamps and glass, is in vehicle.wgsl.

/// The colors that cars come in. They are drawn by lot: `pick` may be any number.
fn car_color(pick: f32) -> vec3f {
    switch i32(fract(pick * 7.31) * 13.0) {
        case 0: { return vec3f(0.60, 0.575, 0.50); }        // cream
        case 1: { return vec3f(0.58, 0.27, 0.030); }        // orange
        case 2: { return vec3f(0.50, 0.060, 0.022); }       // red
        case 3: { return vec3f(0.022, 0.165, 0.175); }      // petrol
        case 4: { return vec3f(0.115, 0.150, 0.040); }      // olive
        case 5: { return vec3f(0.150, 0.290, 0.420); }      // light blue
        case 6: { return vec3f(0.40, 0.41, 0.42); }         // silver
        case 7: { return vec3f(0.018, 0.048, 0.150); }      // navy blue
        case 8: { return vec3f(0.170, 0.016, 0.022); }      // wine red
        case 9: { return vec3f(0.58, 0.48, 0.29); }         // sand
        case 10: { return vec3f(0.022, 0.023, 0.026); }     // black
        case 11: { return vec3f(0.66, 0.66, 0.63); }        // white
        default: { return vec3f(0.60, 0.42, 0.055); }       // mustard
    }
}

// ---- lettering

/// How much of a pixel one of the 32 shop names covers. `at` runs from 0 to 1 across and up its box, and `dx` and `dy` tell how
/// much that changes to the next pixel sideways and up.
fn word(number: f32, at: vec2f, dx: vec2f, dy: vec2f) -> f32 {
    if any(at < vec2f(0.0)) || any(at > vec2f(1.0)) {
        return 0.0;
    }
    let column = wrap(number, 2.0);
    let row = floor(number * 0.5);
    let scale = vec2f(0.5, -0.0625);
    let uv = vec2f((column + at.x) * 0.5, (row + 1.0 - at.y) / 16.0);
    return textureSampleGrad(words, cut_out, uv, dx * scale, dy * scale).r;
}

/// The same for a single character: from 0 the letters A to Z, from 26 the figures.
fn glyph(number: f32, at: vec2f, dx: vec2f, dy: vec2f) -> f32 {
    if any(at < vec2f(0.03)) || any(at > vec2f(0.97)) {
        return 0.0;
    }
    let scale = vec2f(1.0 / 37.0, -1.0);
    let uv = vec2f((number + at.x) / 37.0, 1.0 - at.y);
    return textureSampleGrad(glyphs, cut_out, uv, dx * scale, dy * scale).r;
}

/// The name of the shop that a vehicle drives for, in letters that fill `size` meters. `at`: meters to the right of the middle of
/// the name, and above its foot.
fn shop_name(p: Spot, at: vec2f, size: vec2f) -> f32 {
    let number = wrap(floor(p.seed * 911.0), 32.0);
    let in_box = vec2f(0.5 + at.x / size.x, at.y / size.y);
    return word(number, in_box, p.uv_dx / size.x, p.uv_dy * vec2f(1.0, 1.0 / size.y));
}

/// Paint for letters that stands out from the ground: cream on a dark one, and on a pale one the color of the car itself if that
/// is dark enough, else black.
fn letter_color(ground: vec3f, seed: f32) -> vec3f {
    if luminance(ground) <= 0.25 {
        return vec3f(0.68, 0.65, 0.56);
    }
    let car = car_color(seed);
    return mix(car, vec3f(0.02), step(0.25, luminance(car)));
}

/// Two out of three have a name on them.
fn is_named(seed: f32) -> bool {
    return fract(seed * 7.7) >= 0.35;
}

/// The box of a lorry is cream, or painted in another color than the cab.
fn box_color(seed: f32) -> vec3f {
    if fract(seed * 3.7) < 0.6 {
        return vec3f(0.62, 0.60, 0.54);
    }
    return car_color(seed + 0.37);
}

// ---- cars

/// The side of a car. In `size` are the places along it of the two nearest gaps beside a door.
fn flank(s: ptr<function, Surface>, p: Spot) {
    let door = min(abs(p.uv.x - p.size.x), abs(p.uv.x - p.size.y));
    let sill = p.uv.y - 0.285;
    (*s).color *= 1.0 - 0.82 * line(door, 0.0032, p.pixel) * step(0.0, sill);
    (*s).color *= 1.0 - 0.7 * line(sill, 0.003, p.pixel);
    if p.model.x < 0.0 {
        let filler = abs(vec2f(p.model.z + 1.55, p.model.y - 0.74));
        (*s).color *= 1.0 - 0.6 * line(max(filler.x, filler.y) - 0.075, 0.0025, p.pixel);
    }
}

/// The hood and the trunk lid. `size.x` is where along the car the gap beside the window lies, and the sign of `size.y` tells on
/// which side of it the lid is. On the other side a row of slots lets air in.
fn lid(s: ptr<function, Surface>, p: Spot) {
    let gap = p.uv.x - p.size.x;
    let on_lid = gap * p.size.y;
    if on_lid < 0.0 {
        let slots = 0.35 + 0.65 * step(0.45, fract(p.uv.y / 0.024));
        let clear = saturate(0.02 / p.pixel * 1.2 - 0.3);
        (*s).color *= mix(0.72, slots, clear * step(abs(p.uv.y), 0.50));
        (*s).roughness = 0.3;
    }
    let at_side = line(abs(p.uv.y) - 0.615, 0.0034, p.pixel) * step(0.0, on_lid);
    (*s).color *= 1.0 - 0.80 * line(gap, 0.0034, p.pixel) - 0.75 * at_side;
}

/// The front edge of the hood, or if `size.x` is below 0 the trunk lid from behind. `size.y` is how high the waist of the car is.
fn nose_or_tail(s: ptr<function, Surface>, p: Spot) {
    let up = p.uv.y - p.size.y;
    let aside = abs(p.uv.x);
    let across = step(aside, 0.60);
    if p.size.x > 0.0 {
        (*s).color *= 1.0 - 0.75 * line(up + 0.040, 0.0032, p.pixel) * across;
    } else {
        let below = line(up + 0.250, 0.0032, p.pixel) * across;
        let at_side = line(aside - 0.60, 0.0032, p.pixel) * step(-0.250, up);
        (*s).color *= 1.0 - 0.75 * below - 0.7 * at_side;
    }
}

/// The grille, `size.x` meters wide: bright bars across if `size.y` is 1, upright ones if 2, and a black mesh if 3.
fn grille(s: ptr<function, Surface>, p: Spot) {
    let at = p.uv * vec2f(p.size.x, 0.15);
    let bright = p.size.y < 2.5;
    var bar: f32;
    if p.size.y < 1.5 {
        bar = step(0.60, fract(at.y / 0.021));
    } else if bright {
        bar = step(0.62, fract(at.x / 0.020));
    } else {
        let cell = step(vec2f(0.72), fract(at / 0.026));
        bar = max(cell.x, cell.y);
    }
    let clear = saturate(0.012 / p.pixel - 0.25);
    (*s).color = mix(vec3f(0.012), select(vec3f(0.045), vec3f(0.50, 0.51, 0.52), bright), mix(0.36, bar, clear));
    (*s).roughness = 0.28;
    (*s).kind = select(PLAIN, CHROME, bright && bar * clear > 0.5);
}

/// A number plate, `size` meters large: two letters, three figures and a letter, in a thin black frame.
fn number_plate(s: ptr<function, Surface>, p: Spot) {
    let along = p.uv.x * 8.4 - 0.2;
    let i = floor(along);
    var letter = 0.0;
    if i >= 0.0 && i <= 7.0 && i != 2.0 && i != 6.0 {
        let pick = rand1(i * 3.1 + p.seed * 911.0);
        let number = select(floor(pick * 26.0), 26.0 + floor(pick * 10.0), i > 2.5 && i < 5.5);
        let scale = vec2f(8.4, 1.39);
        letter = glyph(number, vec2f(fract(along), (p.uv.y - 0.14) / 0.72), p.uv_dx * scale, p.uv_dy * scale);
    }
    let off_edge = abs(p.uv - 0.5) * p.size - (p.size * 0.5 - 0.008);
    let border = line(max(off_edge.x, off_edge.y), 0.0016, p.pixel * p.size.x);
    (*s).color = mix(vec3f(0.66, 0.65, 0.60), vec3f(0.018), max(letter, border));
    (*s).roughness = 0.4;
    (*s).kind = PLAIN;
}

/// Pillars and frames around the windows, with the gap of a door at `size.x`. `size.y` 5 marks the doors at the back of vans and
/// lorries.
fn window_frame(s: ptr<function, Surface>, p: Spot) {
    if p.size.y <= 4.5 || p.size.y >= 5.5 {
        (*s).color *= 1.0 - 0.8 * line(p.uv.x - p.size.x, 0.0032, p.pixel);
    } else if p.model.z > -2.9 {
        let middle = line(p.uv.x, 0.004, p.pixel);
        let at_side = line(abs(p.uv.x) - 0.80, 0.003, p.pixel);
        (*s).color *= 1.0 - 0.8 * middle - 0.5 * at_side;
    } else {
        lorry_doors(s, p);
    }
}

// ---- vans and lorries

/// The two doors at the back of a lorry: the name of the shop, a frame of bare metal, bars that lock them, handles and hinges.
fn lorry_doors(s: ptr<function, Surface>, p: Spot) {
    let at = p.model.xy;
    let aside = abs(at.x);
    let blur = p.pixel;
    var color = box_color(p.seed);
    if is_named(p.seed) {
        let name = shop_name(p, vec2f(-at.x, at.y - 2.42), vec2f(1.6, 0.26));
        color = mix(color, letter_color(color, p.seed), 0.9 * name);
    }
    let off_doors = max(aside - 0.985, max(at.y - 2.86, 0.945 - at.y));
    color = mix(color, vec3f(0.36, 0.365, 0.37), ease(-blur, blur, off_doors));
    color *= 1.0 - 0.7 * line(at.x, 0.0045, p.pixel) - 0.6 * line(off_doors, 0.0035, p.pixel);

    let clear = saturate(0.02 / p.pixel - 0.2);
    let off_bar = abs(aside - 0.36);
    let bar = ease(0.013 + blur, 0.013 - blur, off_bar) * clear;
    let handle = ease(blur, -blur, max(abs(aside - 0.27) - 0.10, abs(at.y - 1.36) - 0.014)) * clear;
    let off_hinge = abs(abs(abs(at.y - 1.9) - 0.52) - 0.26); // the nearest of four
    let hinge = ease(blur, -blur, max(abs(aside - 0.95) - 0.055, off_hinge - 0.022)) * clear;
    color *= 1.0 - 0.35 * ease(0.045, 0.013, off_bar) * clear;
    (*s).color = mix(color, vec3f(0.46, 0.47, 0.48), max(bar, max(handle, hinge)));
    let bulge = vec3f((aside - 0.36) * sign(at.x) * 45.0 * bar, -(at.y - 1.36) * 40.0 * handle, 0.0);
    (*s).normal = normalize((*s).normal + bulge);
    (*s).roughness = mix(0.42, 0.28, max(bar, handle));
    (*s).kind = PLAIN;
}

/// The side of a van, or if `size.y` is 4 or less that of the box of a lorry, with the name of the shop.
fn van_side(s: ptr<function, Surface>, p: Spot) {
    let to_right = -sign(p.model.x); // of somebody who looks at this side
    if p.size.y > 4.0 {
        let color = car_color(p.seed);
        if is_named(p.seed) {
            let name = shop_name(p, vec2f(to_right * (p.model.z + 0.78), p.model.y - 1.42), vec2f(2.1, 0.30));
            (*s).color = mix(color, letter_color(color, p.seed), name);
        }
        let door = line(p.model.z - 0.72, 0.0032, p.pixel);
        let rail = line(p.model.y - 1.16, 0.003, p.pixel) * step(p.model.z, 0.7);
        (*s).color *= 1.0 - 0.8 * door - 0.5 * rail;
    } else {
        let color = box_color(p.seed);
        let letters = letter_color(color, p.seed);
        let name = shop_name(p, vec2f(to_right * (p.model.z + 0.97), p.model.y - 1.72), vec2f(3.4, 0.50));
        let stripe = step(1.42, p.model.y) * step(p.model.y, 1.50);
        (*s).color = mix(mix(color, letters, name), letters, stripe);
        (*s).color *= 1.0 - 0.35 * line(abs(p.model.z + 0.97) - 2.04, 0.012, p.pixel);
    }
    (*s).roughness = 0.16;
}

// ---- buses

/// Most buses are red, some of them petrol.
fn bus_color(seed: f32) -> vec3f {
    return select(vec3f(0.030, 0.150, 0.140), vec3f(0.50, 0.030, 0.020), seed < 0.82);
}

/// The body of a bus: two cream bands and between the decks an advertisement for a shop.
fn bus_side(s: ptr<function, Surface>, p: Spot) {
    let y = p.model.y;
    var color = bus_color(p.seed);
    if (y > 2.30 && y < 2.40) || (y > 2.86 && y < 2.96) {
        color = vec3f(0.66, 0.62, 0.52);
    }
    color *= 1.0 - 0.6 * line(p.uv.y - 1.28, 0.004, p.pixel);
    if abs(p.model.x) > 1.2 {
        let name = shop_name(p, vec2f(-sign(p.model.x) * (p.model.z - 0.2), y - 2.46), vec2f(3.2, 0.34));
        color = mix(color, vec3f(0.70, 0.66, 0.55), name);
    }
    (*s).color = color;
}

/// The lit blind over the windscreen of a bus: a number and where it goes. `size` is how large it is, in meters.
fn destination(s: ptr<function, Surface>, p: Spot) {
    let at = p.uv * p.size;
    let i = floor(at.x / 0.13);
    var letter: f32;
    if i < 2.0 {
        let figure = 26.0 + floor(rand1(floor(p.seed * 97.0) + i * 7.0) * 9.99);
        let in_box = vec2f(fract(at.x / 0.13), (at.y - 0.05) / 0.22);
        letter = glyph(figure, in_box, p.uv_dx * p.size.x / 0.13, p.uv_dy * vec2f(1.0, p.size.y / 0.22));
    } else {
        let in_box = vec2f((at.x - 0.30) / 1.12, (at.y - 0.03) / 0.26);
        let dx = p.uv_dx * vec2f(p.size.x / 1.12, 1.0);
        letter = word(wrap(floor(p.seed * 613.0), 32.0), in_box, dx, p.uv_dy * vec2f(1.0, p.size.y / 0.26));
    }
    (*s).color = mix(vec3f(0.012), vec3f(0.74, 0.72, 0.60), letter);
    (*s).glow = vec3f(1.0, 0.86, 0.56) * letter * 1.6 * frame.lamp;
    (*s).roughness = 0.3;
    (*s).kind = PLAIN;
}

// ---- boats

/// The hull: tarred near the water, painted above.
fn hull(s: ptr<function, Surface>, p: Spot, dirt: f32) {
    (*s).color = mix(vec3f(0.018, 0.040, 0.060), car_color(p.seed + 0.21), step(0.34, p.model.y));
    (*s).color *= 0.85 + 0.3 * dirt;
    (*s).roughness = 0.3;
}

/// The cabin of a boat, with panels lined out in a second color.
fn boat_cabin(s: ptr<function, Surface>, p: Spot) {
    (*s).color = car_color(p.seed + 0.47);
    let panel = abs(vec2f(wrap(p.uv.x + 3.2, 1.6) - 0.8, p.uv.y - 0.72));
    let on_line = abs(panel.x - 0.72) < 0.02 || abs(panel.y - 0.30) < 0.02;
    if on_line && p.model.z < 3.59 && p.model.z > -4.29 {
        (*s).color = car_color(p.seed + 0.77);
    }
    (*s).roughness = 0.25;
}

// ---- altogether

/// How much of the dirt on the road a part catches. Some things never go near it.
fn dirt_caught(p: Spot) -> f32 {
    switch p.part {
        case 4u, 10u, 12u, 13u, 14u, 15u: { return 0.0; }
        case 5u: { return 0.5; }
        case 6u: { return select(1.0, 0.4, p.size.y > 6.5); }
        case 11u: { return 1.2; }
        default: { return 1.0; }
    }
}

/// What the road throws up lies over everything as a dull film, thicker towards the ground. Some cars get washed more often.
fn road_dirt(s: ptr<function, Surface>, p: Spot, dirt: vec4f) {
    var film = 0.42 * ease(0.62, 0.20, p.model.y) * (0.45 + dirt.r) + 0.05 * dirt.g;
    film *= dirt_caught(p) * (0.4 + 0.9 * fract(p.seed * 23.0));
    (*s).color = mix((*s).color, vec3f(0.150, 0.135, 0.112), saturate(film));
    (*s).roughness = mix((*s).roughness, 0.55, saturate(film * 1.5));
}

/// Anything painted that drives or floats.
fn coachwork(s: ptr<function, Surface>, p: Spot) {
    (*s).kind = ENAMEL;
    (*s).roughness = 0.08;
    (*s).color = car_color(p.seed);
    let dirt = textureSampleLevel(grunge, grain, p.uv * 0.35 + p.seed, 2.0);
    switch p.part {
        case 0u: { flank(s, p); }
        case 1u: { lid(s, p); }
        case 2u: { nose_or_tail(s, p); }
        case 4u: { grille(s, p); }
        case 5u: { number_plate(s, p); }
        case 6u: { window_frame(s, p); }
        case 7u: { // the roof, which some have in cream
            if fract(p.seed * 5.3) > 0.76 {
                (*s).color = vec3f(0.62, 0.60, 0.55);
            }
        }
        case 8u: { bus_side(s, p); }
        case 9u: { // the roof of a bus, cream on top
            (*s).color = select(bus_color(p.seed), vec3f(0.60, 0.585, 0.54), p.model.y > 4.2);
        }
        case 10u: { destination(s, p); }
        case 11u: { van_side(s, p); }
        case 12u: { (*s).roughness = 0.16; } // the frame of a bicycle
        case 13u: { hull(s, p, dirt.r); }
        case 14u: { boat_cabin(s, p); }
        case 15u: { // gray canvas
            (*s).color = vec3f(0.42, 0.40, 0.35);
            (*s).roughness = 0.6;
            (*s).kind = PLAIN;
        }
        default: {} // the rims around the wheels
    }
    road_dirt(s, p, dirt);
}

// What is fixed to walls and ceilings: metal, wood and painted panels, posters and lettering, and everything that gives light.

// ---- metal, wood and panels

/// Dark painted metal with rust coming through.
fn metal(p: Place) -> Surface {
    let n = noise(p.at / 0.35 + p.seed);
    let dirt = textureSampleGrad(grunge, grain, p.at / 1.2, p.at_dx / 1.2, p.at_dy / 1.2);
    let rust = ease(0.52, 0.72, n.x * 0.6 + dirt.r * 0.5) * detail(0.3, p.pixel);
    var s = plain_surface(mix(vec3f(0.030, 0.031, 0.034), vec3f(0.115, 0.055, 0.028) * (0.6 + 0.8 * dirt.r), rust * 0.7));
    s.roughness = mix(0.42, 0.85, rust);
    return s;
}

/// Boards of 0.14 m that lie flat.
fn wooden_boards(p: Place) -> Surface {
    let row = p.at.y / 0.14;
    let from_edge = (0.5 - abs(fract(row) - 0.5)) * 0.14;
    let n = noise(vec2f(p.at.x / 0.9 + floor(row) * 7.0 + p.seed, p.at.y / 0.012));
    var s = plain_surface(vec3f(0.265, 0.140, 0.062) * (0.68 + 0.62 * n.x));
    s.color *= 1.0 - 0.6 * line(from_edge, 0.004, p.footprint.y);
    s.roughness = 0.5;
    return s;
}

/// Seeds from here on stand for boards the color of copper, everything below for painted panels.
const SEED_OF_BOARDS = 200.0;

fn lining(p: Place) -> Surface {
    if p.seed < SEED_OF_BOARDS {
        return painted_panels(p);
    }
    let size = vec2f(1.35, 2.7);
    let i = floor(p.uv / size);
    let at = p.uv - i * size;
    let h = random(i * vec2f(3.0, 5.0) + p.seed);
    let fibers = noise(vec2f(p.uv.x / 0.02 + h.x * 70.0, p.uv.y / 1.1 + h.y * 9.0));
    let broad = noise(p.uv / 1.7 + p.seed);
    var s = plain_surface(mix(vec3f(0.420, 0.190, 0.085), vec3f(0.560, 0.310, 0.150), h.z));
    s.color *= (0.74 + 0.36 * fibers.x) * (0.86 + 0.28 * broad.x);
    let edge = min(at, size - at);
    s.color *= 1.0 - 0.7 * line(min(edge.x, edge.y), 0.008, p.pixel);
    s.roughness = 0.34;
    return s;
}

/// Panels 1.2 m wide, in one of the printer's inks.
fn painted_panels(p: Place) -> Surface {
    let dirt = textureSampleGrad(grunge, grain, p.at / 3.0, p.at_dx / 3.0, p.at_dy / 3.0);
    var s = plain_surface(ink(fract(p.seed * 0.0731)) * (0.86 + 0.28 * dirt.r));
    let x = wrap(p.uv.x, 1.2);
    s.color *= 1.0 - 0.55 * line(min(x, 1.2 - x), 0.005, p.pixel);
    s.color *= 1.0 - 0.12 * ease(0.5, 0.8, dirt.g);
    s.roughness = 0.48;
    return s;
}

// ---- posters and lettering. On all of these `p.uv` runs from 0 to 1

/// A poster behind glass in a dark frame.
fn framed_poster(p: Place) -> Surface {
    let edge = min(p.uv, 1.0 - p.uv) * p.size;
    var s = plain_surface(vec3f(0.022));
    if min(edge.x, edge.y) >= 0.035 {
        s.color = poster(p.uv, p.seed, p.pixel / min(p.size.x, p.size.y));
    }
    s.roughness = 0.35;
    return s;
}

/// A name over a shop: bright letters on a dark board, or dark ones on a board that is lit from behind.
/// The seed says which word of the texture, 0 to 31, plus 32 times the style, 0 to 7.
fn lettering(p: Place) -> Surface {
    let word = wrap(p.seed, 32.0);
    let style = floor(p.seed / 32.0);
    let place = vec2f(wrap(word, 2.0) + p.uv.x, (floor(word * 0.5) + 1.0 - p.uv.y) / 8.0) * 0.5;
    let scale = vec2f(0.5, -1.0 / 16.0);
    let letters = textureSampleGrad(words, cut_out, place, p.uv_dx * scale, p.uv_dy * scale).r;

    var board: vec3f;
    var print: vec3f;
    if style < 2.0 {
        board = vec3f(0.030, 0.032, 0.036);
    } else if style < 4.0 {
        board = ink(style * 0.143 + 0.02);
    } else if style < 6.0 {
        board = vec3f(0.56, 0.53, 0.46);
    } else {
        board = vec3f(0.24, 0.115, 0.045);
    }
    if style < 4.0 {
        print = vec3f(0.80, 0.74, 0.60);
    } else if style < 6.0 {
        print = ink(fract(p.seed * 0.137)) * 0.22;
    } else {
        print = vec3f(0.86, 0.74, 0.50);
    }
    var s = plain_surface(mix(board, print, letters));
    let board_is_lit = style >= 4.0 && style < 6.0;
    let bright = select(letters * 1.9, (1.0 - letters) * 0.42, board_is_lit);
    let tint = mix(vec3f(1.0, 0.62, 0.30), vec3f(1.0, 0.80, 0.56), step(3.0, style));
    s.glow = tint * bright * (0.25 + frame.lamp) * frame.window_glow * max(frame.shop, 0.35);
    s.roughness = 0.5;
    return s;
}

/// The number of a building, two figures sprayed onto the concrete through a stencil. Most of the paint has come off again.
fn stenciled_number(p: Place) -> Surface {
    var wall = p;
    wall.uv = p.uv * p.size;
    wall.uv_dx = p.uv_dx * p.size;
    wall.uv_dy = p.uv_dy * p.size;
    wall.size = vec2f(-40.0); // no joints
    var s = concrete(M_BOARD, wall);

    let number = wrap(p.seed, 89.0) + 10.0;
    let tens = floor(number / 10.0 + 0.05); // a card may divide 20 by 10 and get a little less than 2
    let figure = select(number - tens * 10.0, tens, p.uv.x < 0.5);
    let place = vec2f(fract(p.uv.x * 2.0) * 0.1 + figure * 0.1, 1.0 - p.uv.y);
    let scale = vec2f(0.2, -1.0);
    let sprayed = textureSampleGrad(digits, cut_out, place, p.uv_dx * scale, p.uv_dy * scale).r;
    let dirt = textureSampleGrad(grunge, grain, p.at / 3.0 + 0.4, p.at_dx / 3.0, p.at_dy / 3.0);
    let left = ease(0.30, 0.46, dirt.r + 0.25 * (dirt.g - 0.5)) * (1.0 - 0.8 * ease(0.3, 0.7, dirt.b));
    var color = vec3f(0.05);
    let pick = wrap(p.seed, 4.0);
    if pick < 2.0 {
        color = vec3f(0.55, 0.07, 0.03);
    } else if pick < 3.0 {
        color = vec3f(0.72, 0.72, 0.68);
    }
    s.color = mix(s.color, color * (0.65 + 0.6 * dirt.r), sprayed * left * 0.88);
    return s;
}

// ---- lamps

/// Slats with light behind them, amber, floor above floor.
fn glowing_slats(p: Place) -> Surface {
    let count = max(3.0, floor(p.size.x / 0.46));
    let x = p.uv.x / p.size.x * count;
    let slat = floor(x);
    let level = floor(p.uv.y / 2.9);
    let h = random(vec2f(slat * 5.0 + p.seed, p.seed * 3.0));
    let group = random(vec2f(floor(slat / 4.0) * 3.0 + p.seed, level * 7.0 + p.seed));

    let from_edge = (0.5 - abs(fract(x) - 0.5)) * p.size.x / count;
    let on_slat = ease(0.02, 0.05 + p.pixel, from_edge);
    let on_level = ease(0.04, 0.10 + p.pixel, abs(fract(p.uv.y / 2.9) - 0.5) * 2.9);
    var bright = (0.62 + 0.45 * h.x) * (0.70 + 0.45 * group.x) * (1.12 - 0.38 * p.uv.y / p.size.y);
    bright *= 0.8 + 0.4 * noise(p.uv / vec2f(2.3, 3.1) + p.seed).x;
    let tint = mix(vec3f(1.0, 0.30, 0.055), vec3f(1.0, 0.60, 0.23), saturate(bright * 1.15 - 0.25 + 0.3 * (group.y - 0.5)));

    var s = plain_surface(mix(vec3f(0.09, 0.06, 0.045), tint * 0.25, on_slat));
    s.glow = tint * bright * mix(0.16, 1.0, on_slat) * mix(0.25, 1.0, on_level) * frame.glow * 1.05;
    s.roughness = 0.5;
    return s;
}

/// The glass of a lamp: orange, warm or cold white, by its seed.
fn lamp_glass(p: Place) -> Surface {
    var tint = vec3f(0.72, 0.88, 1.0);
    if p.seed < 90.0 {
        tint = vec3f(1.0, 0.52, 0.18);
    } else if p.seed < 166.0 {
        tint = vec3f(1.0, 0.7, 0.42);
    }
    var s = plain_surface(vec3f(0.5));
    s.glow = tint * 26.0 * frame.lamp;
    return s;
}

/// A lamp set into the ceiling of a hall.
fn downlight(p: Place) -> Surface {
    let edge = min(p.uv, 1.0 - p.uv);
    var s = plain_surface(vec3f(0.6));
    s.glow = frame.lamp_indoors * (1.2 + 9.0 * ease(0.10, 0.16, min(edge.x, edge.y)));
    return s;
}

/// Red lights on the roofs, which swell and fade so that nobody flies into the towers.
fn beacon(p: Place) -> Surface {
    let pulse = ease(0.55, 0.9, sin(frame.time * 2.2 + p.seed * 0.16));
    var s = plain_surface(vec3f(0.2, 0.01, 0.01));
    s.glow = vec3f(1.0, 0.03, 0.015) * (1.0 + 44.0 * pulse) * frame.lamp;
    return s;
}

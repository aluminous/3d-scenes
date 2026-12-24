// Trousers, skirts and shoes.

// How trousers are cut.
const PRESSED = 1u;
const JEANS = 2u;
const LOOSE = 3u;
const SKIRT = 4u;

// Shoes.
const LEATHER_SHOE = 1u;
const TRAINER = 2u;
const BOOT = 3u;

/// Jeans: slanted threads, worn pale on the thighs and at the knees, yellow stitches. `outward`: meters from the middle of the
/// leg, below 0 on its inner side.
fn jeans(c: ptr<function, Cloth>, p: Spot, who: Person, outward: f32) {
    let x = p.model.x;
    let y = p.model.y;
    let z = p.model.z;
    var denim = vec3f(0.23, 0.32, 0.44);
    if who.legs < 0.40 {
        denim = vec3f(0.026, 0.042, 0.092);
    } else if who.legs < 0.72 {
        denim = vec3f(0.075, 0.130, 0.235);
    } else if who.legs < 0.88 {
        denim = vec3f(0.018, 0.019, 0.022);
    }
    if p.in_front && who.legs <= 0.72 {
        let worn = 0.55 * bump(y - 0.62, 0.16) * exp(-outward * outward / 0.0011) + 0.35 * bump(y - 0.50, 0.05);
        denim *= 1.0 + 1.1 * worn;
    }
    let shown = fine(0.004, p.pixel);
    let threads = own_noise(vec2f(x - z, y * 0.25) * 260.0, p).x;
    let twill = fract(((x + z) * 0.8 + y) / 0.0021);
    denim *= 0.74 + 0.52 * threads * shown + 0.26 * (1.0 - shown);
    denim *= 0.92 + 0.16 * twill * fine(0.0021, p.pixel);

    (*c).seam += 0.6 * line(z + 0.004, 0.0009, p.pixel) * step(0.02, abs(outward));
    var stitches = line(z + 0.012, 0.0005, p.pixel) * step(0.0, outward);
    stitches += line(y - 0.066, 0.0006, p.pixel) * step(y, 0.09);
    if !p.in_front { // the two pockets at the back
        let beside = abs(p.aside - 0.082);
        let slope = 0.1 * abs(p.aside - 0.08);
        stitches += line(max(max(beside - 0.055, 0.822 - y), y - 0.945 - slope), 0.0007, p.pixel);
        (*c).seam += 0.7 * line(max(max(beside - 0.057, 0.820 - y), y - 0.947 - slope), 0.0008, p.pixel);
    }
    (*c).color = mix(denim, vec3f(0.40, 0.235, 0.075), 0.7 * stitches);
    (*c).height += 0.0012 * p.large.y;
}

/// Trousers with a sharp crease. Below a jacket three out of four are of the same cloth.
fn pressed_trousers(c: ptr<function, Cloth>, p: Spot, who: Person, outward: f32) {
    let y = p.model.y;
    if p.tag == JACKET && rand1(p.seed * 97.0 + 9.0) < 0.74 {
        (*c).color = suiting(suit_cloth(who.top), vec2f(atan2(outward, p.model.z) * 0.07, y), p, who);
    }
    (*c).color *= 0.93 + 0.14 * own_noise(p.model.xy * 240.0, p).x * fine(0.004, p.pixel);
    if y <= 0.80 {
        (*c).seam += 0.35 * line(outward, 0.0011, p.pixel);
        (*c).height += 0.0020 * (1.0 - ease(0.0, 0.006, abs(outward)));
    }
    if p.in_front && y >= 0.83 { // the pockets
        (*c).seam += 0.6 * line(p.aside - 0.150 + 0.25 * max(0.0, y - 0.86), 0.0010, p.pixel);
    }
}

/// Wide trousers of linen or corduroy.
fn loose_trousers(c: ptr<function, Cloth>, p: Spot, who: Person) {
    var color = (*c).color;
    if who.legs < 0.3 {
        color = vec3f(0.52, 0.47, 0.38);
    } else if who.legs < 0.5 {
        color = vec3f(0.30, 0.115, 0.045);
    } else if who.legs < 0.7 {
        color = vec3f(0.035, 0.060, 0.105);
    }
    let pattern = select(NO_PATTERN, PINSTRIPE, who.pattern < 0.15);
    (*c).color = patterned(color, color * 0.4, vec2f(p.model.x + p.model.z, p.model.y), pattern, p);
    (*c).height += 0.0030 * p.large.x;
}

/// A skirt in pleats, plain or in tartan, and with a jacket often of the same cloth.
fn skirt(c: ptr<function, Cloth>, p: Spot, who: Person) {
    let y = p.model.y;
    if p.tag == JACKET {
        (*c).color = suit_cloth(who.top);
        if who.pattern >= 0.5 {
            (*c).color = patterned((*c).color * 1.3, vec3f(0.45, 0.33, 0.15), p.cloth, TARTAN, p);
        }
    } else {
        let pattern = select(NO_PATTERN, TARTAN, who.pattern < 0.4);
        (*c).color = patterned(yarn(who.legs), vec3f(0.60), p.cloth, pattern, p);
    }
    (*c).height += 0.0022 * sin(atan2(p.model.x, p.model.z) * 26.0) * ease(0.95, 0.7, y) * fine(0.02, p.pixel);
    (*c).seam += 0.7 * line(y - 0.548, 0.0008, p.pixel);
}

/// Legs crease behind the knee and where they break over the shoe, and hang in long folds between. Returns how high all these
/// are, in meters.
fn leg_folds(p: Spot, outward: f32) -> f32 {
    let y = p.model.y;
    let long = own_noise(vec2f((p.model.x - p.model.z) * 17.0, y * 2.6), p).y;
    let height = 0.0032 * long * fine(0.06, p.pixel);
    if p.tag == JACKET && p.style == LOOSE {
        return height;
    }
    let bunched = bump(y - 0.49, 0.055) + 0.8 * bump(y - 0.115, 0.045) + 0.5 * bump(y - 0.80, 0.05);
    let creases = own_noise(vec2f(outward * 10.0, y * 30.0 + outward * 8.0), p).x;
    return height + 0.0030 * creases * bunched * fine(0.034, p.pixel);
}

/// Trousers and skirts. The tag is the cut of what is worn above. Returns how far the cloth stands out, in meters.
fn legwear(s: ptr<function, Surface>, p: Spot, who: Person) -> f32 {
    let outward = p.aside - mix(0.104, 0.094, saturate((p.model.y - 0.07) / 0.83));
    var c = Cloth(trouser_cloth(who.legs), 0.0, 0.0);
    switch p.style {
        case PRESSED: {
            pressed_trousers(&c, p, who, outward);
            (*s).roughness = 0.84;
        }
        case JEANS: {
            jeans(&c, p, who, outward);
            (*s).roughness = 0.92;
        }
        case LOOSE: { loose_trousers(&c, p, who); }
        default: { skirt(&c, p, who); }
    }
    if p.in_front && p.model.y >= 0.80 {
        c.seam += 0.5 * line(p.model.x, 0.0011, p.pixel);
    }
    c.height += leg_folds(p, outward);
    let seam = saturate(c.seam);
    (*s).color = c.color * (0.955 + 0.09 * p.small.x) * (1.0 - 0.60 * seam);
    return c.height - 0.0010 * seam;
}

// ---- shoes

/// Leather shoes with laces, a cap over the toes and a dark sole.
fn leather_shoe(s: ptr<function, Surface>, p: Spot, who: Person, from_middle: f32) -> f32 {
    let y = p.model.y;
    let z = p.model.z;
    var color = vec3f(0.055, 0.028, 0.018);
    if who.legs < 0.45 {
        color = vec3f(0.022, 0.017, 0.015);
    } else if who.legs < 0.80 {
        color = vec3f(0.115, 0.050, 0.022);
    }
    (*s).roughness = 0.30;
    if y < 0.019 {
        color = vec3f(0.028, 0.020, 0.016);
        (*s).roughness = 0.7;
    }
    color *= 1.0 - 0.7 * line(y - 0.0195, 0.0010, p.pixel);
    var height = 0.0;
    if z > 0.0 && z < 0.075 && y > 0.045 {
        let lace = line(wrap(z, 0.0135) - 0.0067, 0.0017, p.pixel) * inside(abs(from_middle) - 0.012, p.pixel);
        color = mix(color, vec3f(0.015), lace);
        height = 0.0015 * lace;
    }
    let cap = z - 0.112 - 0.5 * from_middle * from_middle / 0.04;
    (*s).color = color * (1.0 - 0.55 * line(cap, 0.0009, p.pixel) * step(0.02, y));
    return height;
}

/// Trainers with a thick pale sole, one or two stripes on the side, and laces.
fn trainer(s: ptr<function, Surface>, p: Spot, who: Person, from_middle: f32) -> f32 {
    let y = p.model.y;
    let z = p.model.z;
    let aside = abs(from_middle);
    var color = yarn(who.legs * 3.0);
    if who.legs < 0.42 {
        color = vec3f(0.60, 0.59, 0.56);
    } else if who.legs < 0.60 {
        color = vec3f(0.035, 0.036, 0.040);
    }
    if y < 0.031 {
        color = vec3f(0.62, 0.61, 0.575) * (1.0 - 0.5 * line(y - 0.012, 0.0008, p.pixel));
    }
    color *= 1.0 - 0.5 * line(y - 0.0315, 0.0010, p.pixel);
    if aside > 0.018 && y > 0.034 && z > -0.03 && z < 0.07 {
        let slanted = z - 0.55 * (y - 0.055);
        var stripes = line(slanted - 0.02, 0.0052, p.pixel);
        if who.pattern >= 0.3 {
            stripes += line(slanted - 0.045, 0.0052, p.pixel);
        }
        let striped = select(vec3f(0.62, 0.61, 0.58), yarn(who.pattern * 5.0), who.legs < 0.42);
        color = mix(color, striped, saturate(stripes));
    }
    var height = 0.0;
    if z > 0.005 && z < 0.088 && y > 0.05 {
        let lace = line(wrap(z, 0.0125) - 0.0062, 0.0022, p.pixel) * inside(aside - 0.015, p.pixel);
        color = mix(color, vec3f(0.64, 0.63, 0.60), lace);
        height = 0.0020 * lace;
    }
    (*s).color = mix(color, vec3f(0.60, 0.59, 0.56), step(0.150, z) * step(y, 0.045) * 0.7); // the rubber over the toes
    (*s).roughness = 0.62;
    return height;
}

/// Boots with elastic at the ankle.
fn boot(s: ptr<function, Surface>, p: Spot, who: Person) -> f32 {
    let y = p.model.y;
    let shaft = step(0.09, y);
    (*s).color = select(vec3f(0.135, 0.062, 0.026), vec3f(0.028, 0.021, 0.018), who.legs < 0.5);
    (*s).roughness = 0.30;
    if y < 0.021 {
        (*s).color = vec3f(0.022);
        (*s).roughness = 0.75;
    }
    (*s).color *= 1.0 - 0.6 * line(y - 0.0215, 0.0011, p.pixel);
    (*s).color *= 1.0 - 0.5 * line(p.model.z + 0.012, 0.0009, p.pixel) * shaft * (1.0 - 0.5 * p.small.x);
    return 0.0020 * p.large.x * shaft;
}

/// Shoes. Returns how far laces and wrinkles stand out, in meters.
fn shoes(s: ptr<function, Surface>, p: Spot, who: Person) -> f32 {
    let from_middle = p.aside - 0.107 - 0.006 * saturate(p.model.z / 0.15);
    var height = 0.0;
    switch p.style {
        case LEATHER_SHOE: { height = leather_shoe(s, p, who, from_middle); }
        case TRAINER: { height = trainer(s, p, who, from_middle); }
        case BOOT: { height = boot(s, p, who); }
        default: { // flat ones that show the foot
            (*s).color = select(yarn(who.legs * 2.3), vec3f(0.024, 0.022, 0.022), who.legs < 0.5);
            if p.model.y < 0.011 {
                (*s).color = vec3f(0.12, 0.085, 0.055);
            }
            (*s).roughness = 0.42;
        }
    }
    (*s).color *= 0.86 + 0.28 * p.small.x;
    return height;
}

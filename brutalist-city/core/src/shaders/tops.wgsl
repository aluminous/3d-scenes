// What people wear on the upper body: jackets, coats, dresses, sweaters, shirts, and what shows between their lapels.

// How it is cut.
const JACKET = 1u;
const COAT = 2u;
const HOOD = 3u;
const TEE = 4u;
const SHIRT = 5u;
const DRESS = 6u;
const KNIT = 7u;
const QUILTED = 8u;
const TRENCH = 9u;

// Tags of its parts: a sweater with a high neck shows below it, or the part is the collar itself.
const WITH_ROLL_NECK = 1u;
const COLLAR = 2u;

struct Cut {
    hem: f32,       // meters above the ground
    cuff: f32,      // meters down the arm
    soft: f32,      // how deep its folds get
    waist: f32,     // the height at which it is gathered
    hangs: bool,    // in long folds from there on down
}

fn cut_of(style: u32) -> Cut {
    switch style {
        case JACKET: { return Cut(0.775, 0.537, 0.62, 0.94, false); }
        case COAT: { return Cut(0.50, 0.537, 0.55, 1.05, true); }
        case HOOD: { return Cut(0.865, 0.537, 0.85, 0.94, false); }
        case TEE: { return Cut(0.86, 0.165, 1.0, 0.94, false); }
        case SHIRT: { return Cut(0.875, 0.54, 1.0, 0.94, false); }
        case DRESS: { return Cut(0.56, 0.10, 1.0, 1.05, true); }
        case KNIT: { return Cut(0.885, 0.537, 0.85, 0.94, false); }
        case QUILTED: { return Cut(0.84, 0.537, 0.55, 0.94, false); }
        default: { return Cut(0.52, 0.537, 0.55, 1.05, true); }
    }
}

/// Jackets and coats with lapels.
fn is_tailored(style: u32) -> bool {
    return style == JACKET || style == COAT || style == TRENCH;
}

/// The second color of a garment, for whatever is printed on it.
fn second_color(who: Person) -> vec3f {
    return yarn(who.top * 3.7 + 0.31);
}

/// A shape printed on the chest or sewn on: `away` meters from its edge, below 0 inside.
fn lay_on(c: ptr<function, Cloth>, color: vec3f, away: f32, p: Spot) {
    (*c).color = mix((*c).color, color, inside(away, p.pixel));
}

// ---- the cloth

/// Rough wool, whose threads stand out.
fn coat_wool(p: Spot, who: Person) -> vec3f {
    let shown = fine(0.005, p.pixel);
    let threads = own_noise(p.cloth * 190.0, p).x;
    return coat_cloth(who.top) * (0.84 + 0.32 * threads * shown + 0.16 * (1.0 - shown));
}

/// A T-shirt: striped, white or in a color, and most of these with a disc, two bars or a square on the chest.
fn tee_cloth(p: Spot, who: Person) -> vec3f {
    if who.pattern < 0.28 {
        let stripes = select(yarn(who.top), vec3f(0.025, 0.038, 0.080), who.top < 0.6);
        return patterned(vec3f(0.66, 0.65, 0.61), stripes, p.cloth, BRETON_STRIPES, p);
    }
    var c = Cloth(select(yarn(who.top), vec3f(0.66, 0.655, 0.63), who.pattern < 0.60), 0.0, 0.0);
    if who.pattern > 0.42 && !p.on_sleeve && p.in_front {
        let first = yarn(who.top + 0.17);
        let second = yarn(who.top + 0.53);
        let at = vec2f(p.model.x, p.model.y - 1.235);
        if who.pattern < 0.62 {
            c.color = mix(c.color, first, inside(length(at) - 0.062, p.pixel) * 0.92);
        } else if who.pattern < 0.8 {
            lay_on(&c, first, max(abs(at.x) - 0.085, abs(at.y) - 0.012), p);
            lay_on(&c, second, max(abs(at.x) - 0.085, abs(at.y + 0.030) - 0.012), p);
        } else {
            lay_on(&c, first, max(abs(at.x) - 0.060, abs(at.y) - 0.060), p);
            lay_on(&c, second, max(length(at) - 0.050, -at.y), p); // half a disc in it
        }
    }
    return c.color;
}

/// A shirt, white, blue or in a pale color, with one pattern or another on two out of three.
fn shirting(p: Spot, who: Person) -> vec3f {
    var ground = yarn(who.top) * 0.8 + 0.10;
    if who.pattern < 0.30 {
        ground = vec3f(0.64, 0.63, 0.60);
    } else if who.pattern < 0.45 {
        ground = vec3f(0.40, 0.50, 0.62);
    }
    var pattern = NO_PATTERN;
    if who.top < 0.22 {
        pattern = GINGHAM;
    } else if who.top < 0.40 {
        pattern = BRETON_STRIPES;
    } else if who.top < 0.55 {
        pattern = TARTAN;
    } else if who.top < 0.66 {
        pattern = BLOSSOMS;
    }
    let other = select(second_color(who), vec3f(0.18, 0.28, 0.42), who.pattern < 0.3);
    return patterned(ground, other, p.cloth, pattern, p);
}

fn dress_cloth(p: Spot, who: Person) -> vec3f {
    var pattern = NO_PATTERN;
    if who.pattern < 0.34 {
        pattern = BLOSSOMS;
    } else if who.pattern < 0.60 {
        pattern = DOTS;
    } else if who.pattern < 0.72 {
        pattern = BRETON_STRIPES;
    }
    let other = select(second_color(who), vec3f(0.66, 0.63, 0.55), who.top < 0.5);
    return patterned(yarn(who.top), other, p.cloth, pattern, p);
}

/// Rows of stitches. Some sweaters have a pale pattern around the shoulders, others broad stripes.
fn knitwear(p: Spot, who: Person) -> Cloth {
    let across = p.cloth.x / 0.0062;
    let up = p.cloth.y / 0.0052 + abs(fract(across) - 0.5) * 1.1;
    let stitch = abs(fract(up) - 0.5) * 2.0;
    let shown = fine(0.0062, p.pixel);
    var c = Cloth(yarn(who.top) * (1.0 - 0.26 * (1.0 - stitch) * shown), 0.0, 0.0011 * stitch * shown);
    if who.pattern > 0.80 {
        let stripe = ease(-0.1, 0.1, sin(p.cloth.y * TAU / 0.13));
        c.color = mix(c.color, second_color(who), stripe);
    } else if who.pattern < 0.32 && select(p.model.y > 1.18, p.down_sleeve < 0.13, p.on_sleeve) {
        let y = select(p.model.y, 1.402 - p.down_sleeve * 0.9, p.on_sleeve);
        let tooth = abs(fract(p.cloth.x / 0.030) - 0.5) * 0.9;
        let zigzag = step(tooth, abs(fract((y - 1.20) / 0.052) - 0.5));
        let clear = fine(0.012, p.pixel);
        c.color = mix(c.color, vec3f(0.66, 0.63, 0.55), step(1.225, y) * (zigzag * 0.85 * clear + 0.28 * (1.0 - clear)));
    }
    return c;
}

fn cloth_of_top(p: Spot, who: Person) -> Cloth {
    switch p.style {
        case JACKET: {
            let color = suiting(suit_cloth(who.top), p.cloth, p, who);
            return Cloth(color, 0.0, 0.00022 * p.small.z * fine(0.01, p.pixel));
        }
        case COAT: { return Cloth(coat_wool(p, who), 0.0, 0.0); }
        case HOOD: { // some with a bar across the chest
            var c = Cloth(yarn(who.top), 0.0, 0.0);
            if who.pattern > 0.62 && !p.on_sleeve && p.in_front {
                let bar = max(abs(p.model.x) - 0.082, abs(p.model.y - 1.255) - 0.017);
                c.color = mix(c.color, second_color(who), inside(bar, p.pixel) * 0.9);
            }
            return c;
        }
        case TEE: { return Cloth(tee_cloth(p, who), 0.0, 0.0); }
        case SHIRT: { return Cloth(shirting(p, who), 0.0, 0.0); }
        case DRESS: { return Cloth(dress_cloth(p, who), 0.0, 0.0); }
        case KNIT: { return knitwear(p, who); }
        case QUILTED: { return Cloth(coat_cloth(who.top), 0.0, 0.0); }
        default: { return Cloth(mix(vec3f(0.44, 0.335, 0.20), vec3f(0.27, 0.235, 0.165), who.pattern), 0.0, 0.0); }
    }
}

// ---- how it is made up

/// Hems and cuffs: a broad ribbed band on hoods, sweaters and quilted jackets, the cloth turned in and sewn down on all others.
fn hem_and_cuffs(c: ptr<function, Cloth>, p: Spot, cut: Cut) {
    let to_edge = select(p.model.y - cut.hem, cut.cuff - p.down_sleeve, p.on_sleeve);
    if p.style == HOOD || p.style == KNIT || p.style == QUILTED {
        if to_edge < 0.055 {
            let rib = 0.5 + 0.5 * sin(p.cloth.x * TAU / select(0.0085, 0.012, p.style == QUILTED));
            let shown = fine(0.0085, p.pixel);
            (*c).height += 0.0013 * rib * shown;
            (*c).color *= 0.80 + 0.20 * rib * shown + 0.08 * (1.0 - shown);
        }
        (*c).seam += line(to_edge - 0.055, 0.0011, p.pixel);
    } else {
        (*c).seam += 0.45 * line(to_edge - 0.022, 0.0007, p.pixel) + 0.8 * line(to_edge, 0.0015, p.pixel);
    }
}

/// How far the two halves of a jacket or a coat are apart at this height, to either side of the middle. Below 0 they overlap.
fn opening(p: Spot) -> f32 {
    let y = p.model.y;
    var wide = (y - 1.215) * 0.34;
    if p.style == JACKET {
        wide = (y - 1.105) * 0.245;
    } else if p.style == COAT {
        wide = (y - 1.235) * 0.40;
    }
    return min(wide, 0.0625 + (y - 1.36) * 0.05);
}

/// The lapels: a turned edge that begins at the button and is notched below the collar. Between them shows what is worn below.
fn lapels(c: ptr<function, Cloth>, p: Spot, who: Person) {
    let y = p.model.y;
    if !p.in_front || y >= 1.50 || p.tag == COLLAR {
        return;
    }
    let open = opening(p);
    if open <= 0.0 {
        return;
    }
    let width = select(0.066, 0.052, p.style == JACKET) * ease(-0.005, 0.16, open + 0.02) + 0.004;
    let notch = 1.0 - 0.30 * ease(1.383, 1.390, y) * ease(1.416, 1.409, y);
    let past_edge = p.aside - (open + width * notch);
    if p.aside >= open {
        (*c).height += 0.0060 * inside(past_edge, p.pixel) * ease(0.0, 0.02, open);
    }
    (*c).seam += 0.75 * line(past_edge, 0.0012, p.pixel);
    if p.aside <= open {
        if p.tag == WITH_ROLL_NECK {
            let ribbing = 0.80 + 0.2 * sin(p.aside * 900.0) * fine(0.007, p.pixel);
            (*c).color = roll_neck_yarn(who.pattern) * ribbing;
            (*c).seam = 0.0;
        } else {
            shirt_front(c, p, who);
        }
        (*c).height -= 0.0050;
        (*c).color *= 1.0 - 0.45 * ease(0.016, 0.0, open - p.aside); // in the shadow of the lapel
    }
}

/// The shirt between the lapels, with a tie, or with its buttons.
fn shirt_front(c: ptr<function, Cloth>, p: Spot, who: Person) {
    let y = p.model.y;
    let suited = p.style == JACKET;
    (*c).color = select(yarn(who.pattern * 7.0), shirt_cloth(who.pattern), suited || who.pattern < 0.5);
    if suited && who.legs < 0.62 {
        let past_tie = p.aside - (mix(0.0085, 0.034, ease(1.43, 1.13, y)) + 0.006 * ease(1.428, 1.440, y));
        let here = inside(past_tie, p.pixel);
        (*c).color = mix((*c).color, tie_cloth(p, who), here);
        (*c).height += 0.0045 * here;
        (*c).seam = 0.5 * line(past_tie, 0.0012, p.pixel);
    } else {
        let past_button = length(vec2f(p.model.x, wrap(y, 0.085) - 0.04)) - 0.0052;
        (*c).color = mix((*c).color, vec3f(0.75), inside(past_button, p.pixel) * 0.6);
        (*c).seam = 0.5 * line(p.aside, 0.0008, p.pixel);
    }
}

/// Ties are never pale. Some have slanted stripes, some dots.
fn tie_cloth(p: Spot, who: Person) -> vec3f {
    var ground = yarn(who.legs * 5.3);
    if luminance(ground) > 0.36 {
        ground = vec3f(0.030, 0.040, 0.085);
    }
    let pattern = select(select(NO_PATTERN, DOTS, who.legs < 0.36), BRETON_STRIPES, who.legs < 0.2);
    return patterned(ground, vec3f(0.60, 0.52, 0.32), p.model.xy * mat2x2f(0.8, 0.6, -0.6, 0.8), pattern, p);
}

/// Down the front, beginning `height` meters above the ground, one half lies over the other. `x`: meters to the edge of the upper
/// one.
fn overlap(c: ptr<function, Cloth>, p: Spot, height: f32, x: f32) {
    if p.in_front && p.model.y < height && p.tag != COLLAR {
        (*c).seam += 0.85 * line(x, 0.0010, p.pixel);
        (*c).height += 0.0016 * ease(0.002, -0.002, x) * ease(0.0, 0.05, height - p.model.y);
    }
}

fn button(c: ptr<function, Cloth>, color: vec3f, thick: f32, away: f32, p: Spot) {
    let here = inside(away, p.pixel);
    (*c).color = mix((*c).color, color, here);
    (*c).height += thick * here;
}

/// Pockets at the hips under slanted flaps.
fn hip_pockets(c: ptr<function, Cloth>, p: Spot) {
    let tilt = select(0.55, 0.10, p.style == JACKET);
    let x = p.aside - 0.118;
    let y = p.model.y - select(0.90, 0.905, p.style == JACKET) + tilt * x;
    let past_flap = max(abs(x) - 0.062, abs(y + 0.026) - 0.026);
    (*c).seam += 0.8 * inside(abs(x) - 0.062, p.pixel) * line(y, 0.0013, p.pixel);
    (*c).seam += 0.45 * inside(past_flap, p.pixel) * line(past_flap, 0.0010, p.pixel);
}

/// The pocket on the chest of a jacket, and a handkerchief in some of them.
fn breast_pocket(c: ptr<function, Cloth>, p: Spot, who: Person) {
    if p.model.x <= 0.0 {
        return;
    }
    let x = p.model.x - 0.098;
    let y = p.model.y - 1.275 - 0.12 * x;
    (*c).seam += 0.7 * inside(abs(x) - 0.045, p.pixel) * line(y, 0.0013, p.pixel);
    if who.pattern > 0.7 {
        lay_on(c, vec3f(0.66, 0.60, 0.52), max(abs(x) - 0.032, abs(y - 0.007) - 0.008), p);
    }
}

/// The seam down the back of a jacket or a coat, and the slit it ends in.
fn back_seam(c: ptr<function, Cloth>, p: Spot) {
    if !p.in_front {
        let x = p.model.x;
        (*c).seam += 0.6 * line(x, 0.0008, p.pixel) + 0.9 * step(p.model.y, 0.95) * line(x, 0.0016, p.pixel);
    }
}

fn jacket(c: ptr<function, Cloth>, p: Spot, who: Person) {
    lapels(c, p, who);
    overlap(c, p, 1.105, p.model.x - (0.013 + 0.055 * ease(0.95, 0.78, p.model.y)));
    if p.in_front {
        for (var i = 0; i < 2; i++) {
            let away = length(p.model.xy - vec2f(0.0, 1.085 - 0.105 * f32(i))) - 0.0085;
            button(c, (*c).color * 0.35 + 0.02, 0.0018, away, p);
        }
        hip_pockets(c, p);
        breast_pocket(c, p, who);
    }
    back_seam(c, p);
}

/// Coats have two rows of buttons, and all trench coats and some others a belt with a buckle.
fn coat(c: ptr<function, Cloth>, p: Spot, who: Person) {
    lapels(c, p, who);
    overlap(c, p, 1.235, p.model.x - 0.069);
    if p.in_front {
        for (var i = 0; i < 3; i++) {
            let away = length(vec2f(p.aside - 0.058, p.model.y - (1.175 - 0.125 * f32(i)))) - 0.0125;
            button(c, vec3f(0.055, 0.035, 0.022), 0.0025, away, p);
        }
        hip_pockets(c, p);
    }
    if p.style == TRENCH || who.legs < 0.35 {
        let y = p.model.y - 1.045;
        lay_on(c, (*c).color * 0.78, abs(y) - 0.020, p);
        (*c).seam += 0.8 * line(abs(y) - 0.020, 0.0011, p.pixel);
        if p.in_front {
            let past_buckle = max(abs(p.model.x + 0.03) - 0.022, abs(y) - 0.026);
            (*c).color = mix((*c).color, vec3f(0.085, 0.055, 0.035), line(past_buckle, 0.0035, p.pixel));
        }
    }
    back_seam(c, p);
}

/// Buttons down the front between two rows of stitches, and on most shirts a pocket on the chest.
fn shirt_details(c: ptr<function, Cloth>, p: Spot, who: Person) {
    overlap(c, p, 1.47, p.model.x);
    if !p.in_front {
        return;
    }
    let x = p.model.x;
    let away = length(vec2f(x, wrap(p.model.y + 0.01, 0.085) - 0.04)) - 0.0050;
    (*c).color = mix((*c).color, vec3f(0.62), inside(away, p.pixel) * 0.7);
    (*c).seam += 0.4 * (line(x - 0.016, 0.0006, p.pixel) + line(x + 0.016, 0.0006, p.pixel));
    if x > 0.0 && who.pattern < 0.6 {
        let at = vec2f(abs(x - 0.085), p.model.y - 1.255);
        let past_pocket = max(max(at.x - 0.050, abs(at.y) - 0.058), at.x * 0.45 - at.y - 0.066);
        (*c).seam += 0.55 * line(past_pocket, 0.0008, p.pixel);
    }
}

/// The pouch on the belly of a hooded sweater, and the two ends of its cord.
fn pouch_and_cord(c: ptr<function, Cloth>, p: Spot) {
    if !p.in_front {
        return;
    }
    let y = p.model.y;
    let past_pouch = max(y - 1.085, max(0.905 - y, p.aside - 0.150 + 0.55 * max(0.0, y - 0.985)));
    (*c).seam += 0.7 * line(past_pouch, 0.0011, p.pixel);
    (*c).height += 0.0016 * inside(past_pouch, p.pixel);
    let hanging = inside(max(1.32 - y, y - 1.445), p.pixel);
    let cord = hanging * line(p.aside - 0.026 - 0.02 * sin(y * 20.0), 0.0026, p.pixel);
    (*c).seam += 0.9 * cord;
    (*c).color = mix((*c).color, vec3f(0.68, 0.66, 0.62), cord);
}

/// A thin belt, of leather or of cloth, or just a seam at the waist.
fn dress_belt(c: ptr<function, Cloth>, p: Spot, who: Person) {
    let y = p.model.y - 1.055;
    if who.legs < 0.5 {
        lay_on(c, select(second_color(who), vec3f(0.10, 0.055, 0.030), who.legs < 0.25), abs(y) - 0.013, p);
        (*c).seam += 0.7 * line(abs(y) - 0.013, 0.0010, p.pixel);
    } else {
        (*c).seam += 0.6 * line(y, 0.0010, p.pixel);
    }
}

/// The zip of a quilted jacket, whose seams are soft.
fn zip(c: ptr<function, Cloth>, p: Spot) {
    (*c).seam *= 0.4;
    if p.in_front {
        let here = line(p.model.x, 0.0045, p.pixel);
        (*c).color = mix((*c).color, vec3f(0.06), here * 0.75);
        (*c).height -= 0.004 * here;
    }
}

/// Three buttons at the end of the sleeve of a jacket or a coat.
fn sleeve_buttons(c: ptr<function, Cloth>, p: Spot) {
    if p.model.z > -0.02 {
        return;
    }
    for (var i = 0; i < 3; i++) {
        let away = length(vec2f(p.model.z + 0.055, p.down_sleeve - 0.505 + 0.017 * f32(i))) - 0.0055;
        lay_on(c, (*c).color * 0.35 + 0.02, away, p);
    }
}

// ---- altogether

/// Cloth is pulled from the armpits towards the waist, gathers there, bunches in the crook of an arm and falls straight below a
/// belt. Returns the height of all these folds, in meters.
fn folds(p: Spot, cut: Cut) -> f32 {
    let wide = fine(0.06, p.pixel);
    let narrow = fine(0.034, p.pixel);
    let x = p.model.x;
    let y = p.model.y;
    let z = p.model.z;
    if p.on_sleeve {
        let across = p.cloth.x;
        let down = p.down_sleeve;
        let bunched = 0.22 + bump(down - 0.29, 0.07) + 0.55 * bump(down - cut.cuff + 0.05, 0.05);
        let creases = own_noise(vec2f(across * 8.0, down * 27.0 + across * 11.0), p).x * bunched;
        let long = own_noise(vec2f(across * 13.0, down * 5.0), p).y;
        return cut.soft * (0.0034 * creases * narrow + 0.0030 * long * wide);
    }
    var hanging = 0.0;
    if cut.hangs {
        hanging = ease(cut.waist, cut.waist - 0.30, y);
    }
    let slanted = vec2f((p.aside + (y - 1.2) * 0.62) * 19.0, (y - p.aside * 0.62) * 4.5 + step(0.0, x) * 9.0);
    let pulled = own_noise(slanted, p).x * ease(0.0, 0.055, p.aside);
    let gathered = own_noise(vec2f((x - z) * 9.0, y * 24.0), p).y * bump(y - cut.waist - 0.015, 0.06);
    var height = 0.0062 * pulled * wide + 0.0030 * gathered * narrow + 0.0020 * p.large.x;
    height *= cut.soft * (1.0 - hanging);
    if hanging > 0.0 {
        let is_dress = p.style == DRESS;
        let count = select(7.0, 13.0, is_dress);
        let bend = own_noise(vec2f(x * 7.0 + z * 3.0, y * 2.6), p).x;
        let wave = 0.5 + 0.5 * sin(atan2(x, z) * count + 4.5 * bend);
        height += hanging * select(0.0036, 0.0068, is_dress) * wave * wide;
    }
    return height;
}

/// Whatever covers the upper body and the arms. Returns how far it stands out, in meters.
fn top(s: ptr<function, Surface>, p: Spot, who: Person) -> f32 {
    let cut = cut_of(p.style);
    var c = cloth_of_top(p, who);
    hem_and_cuffs(&c, p, cut);
    c.seam += 0.45 * line(p.past_shoulder, 0.0008, p.pixel); // where the sleeve is set in
    if p.on_sleeve {
        if is_tailored(p.style) {
            sleeve_buttons(&c, p);
        }
    } else {
        switch p.style {
            case JACKET: { jacket(&c, p, who); }
            case COAT, TRENCH: { coat(&c, p, who); }
            case HOOD: { pouch_and_cord(&c, p); }
            case SHIRT: { shirt_details(&c, p, who); }
            case DRESS: { dress_belt(&c, p, who); }
            case QUILTED: {
                overlap(&c, p, 1.47, p.model.x);
                zip(&c, p);
            }
            default: {}
        }
    }
    c.height += folds(p, cut);
    var roughness = 0.90;
    if p.style == JACKET {
        roughness = 0.80;
    } else if p.style == QUILTED {
        roughness = 0.42;
        c.color *= 0.94 + 0.12 * p.small.y;
    }
    let seam = saturate(c.seam);
    (*s).color = c.color * (0.955 + 0.09 * p.small.x) * (1.0 - 0.62 * seam);
    (*s).roughness = roughness;
    return c.height - 0.0012 * seam;
}

// Colors of yarn and cloth, and the patterns woven into it or printed on it.

/// A piece of clothing as it builds up.
struct Cloth {
    color: vec3f,
    seam: f32,      // how dark it is in seams, along hems and under edges
    height: f32,    // meters that it stands out, for folds and seams
}

/// Eleven colors for knitwear and whatever else comes in many. `pick` may be any number.
fn yarn(pick: f32) -> vec3f {
    switch i32(fract(pick) * 10.99) {
        case 0: { return vec3f(0.38, 0.115, 0.035); }       // rust
        case 1: { return vec3f(0.60, 0.55, 0.45); }         // oatmeal
        case 2: { return vec3f(0.50, 0.295, 0.050); }       // mustard
        case 3: { return vec3f(0.040, 0.105, 0.055); }      // bottle green
        case 4: { return vec3f(0.25, 0.39, 0.54); }         // sky blue
        case 5: { return vec3f(0.16, 0.022, 0.036); }       // wine red
        case 6: { return vec3f(0.37, 0.28, 0.45); }         // lilac
        case 7: { return vec3f(0.68, 0.67, 0.63); }         // off-white
        case 8: { return vec3f(0.58, 0.20, 0.13); }         // coral
        case 9: { return vec3f(0.026, 0.040, 0.085); }      // navy blue
        default: { return vec3f(0.10, 0.20, 0.22); }        // petrol
    }
}

/// Eight colors for suits and caps, for picks from 0 to 1.
fn suit_cloth(pick: f32) -> vec3f {
    switch i32(pick * 7.99) {
        case 0: { return vec3f(0.034, 0.036, 0.042); }      // charcoal
        case 1: { return vec3f(0.020, 0.028, 0.058); }      // navy blue
        case 2: { return vec3f(0.125, 0.127, 0.130); }      // gray
        case 3: { return vec3f(0.110, 0.070, 0.042); }      // brown
        case 4: { return vec3f(0.062, 0.066, 0.036); }      // olive
        case 5: { return vec3f(0.38, 0.31, 0.205); }        // beige
        case 6: { return vec3f(0.026, 0.060, 0.064); }      // petrol
        default: { return vec3f(0.20, 0.165, 0.125); }      // taupe
    }
}

/// Nine colors for coats and quilted jackets.
fn coat_cloth(pick: f32) -> vec3f {
    switch i32(pick * 8.99) {
        case 0: { return vec3f(0.42, 0.265, 0.125); }       // camel
        case 1: { return vec3f(0.52, 0.30, 0.042); }        // ocher
        case 2: { return vec3f(0.40, 0.045, 0.025); }       // red
        case 3: { return vec3f(0.022, 0.150, 0.160); }      // petrol
        case 4: { return vec3f(0.60, 0.54, 0.43); }         // cream
        case 5: { return vec3f(0.022, 0.033, 0.075); }      // navy blue
        case 6: { return vec3f(0.030, 0.165, 0.090); }      // green
        case 7: { return vec3f(0.56, 0.25, 0.235); }        // salmon
        default: { return vec3f(0.21, 0.21, 0.22); }        // gray
    }
}

/// Seven colors for trousers.
fn trouser_cloth(pick: f32) -> vec3f {
    switch i32(pick * 6.99) {
        case 0: { return vec3f(0.040, 0.041, 0.046); }      // charcoal
        case 1: { return vec3f(0.021, 0.028, 0.050); }      // navy blue
        case 2: { return vec3f(0.31, 0.24, 0.145); }        // khaki
        case 3: { return vec3f(0.088, 0.092, 0.052); }      // olive
        case 4: { return vec3f(0.105, 0.064, 0.038); }      // brown
        case 5: { return vec3f(0.44, 0.40, 0.33); }         // stone
        default: { return vec3f(0.018, 0.018, 0.020); }     // black
    }
}

/// The cloth of shirts: white, light blue, cream or pink.
fn shirt_cloth(pick: f32) -> vec3f {
    if pick < 0.55 {
        return vec3f(0.66, 0.655, 0.63);
    }
    if pick < 0.75 {
        return vec3f(0.42, 0.52, 0.64);
    }
    if pick < 0.9 {
        return vec3f(0.60, 0.55, 0.44);
    }
    return vec3f(0.55, 0.36, 0.33);
}

/// The sweater with a high neck that some wear under a jacket: black, cream or in a color.
fn roll_neck_yarn(pick: f32) -> vec3f {
    if pick < 0.4 {
        return vec3f(0.030, 0.030, 0.034);
    }
    if pick < 0.7 {
        return vec3f(0.60, 0.56, 0.47);
    }
    return yarn(pick * 3.0);
}

// ---- patterns

const NO_PATTERN = 0u;
const BRETON_STRIPES = 1u;
const WINDOWPANE = 2u;
const GINGHAM = 3u;
const DOTS = 4u;
const BLOSSOMS = 5u;
const PINSTRIPE = 6u;
const TARTAN = 7u;

/// Cloth of one color with a pattern in another. `at`: meters across and along it.
fn patterned(ground: vec3f, other: vec3f, at: vec2f, pattern: u32, p: Spot) -> vec3f {
    let pixel = p.pixel;
    switch pattern {
        case BRETON_STRIPES: {
            let shown = fine(0.02, pixel);
            let stripe = ease(-0.12, 0.12, sin(at.y * TAU / 0.052) - 0.35);
            return mix(ground, other, 0.5 * (1.0 - shown) * 0.5 + shown * stripe);
        }
        case WINDOWPANE: { // a wide grid of thin lines
            let grid = abs(fract(at / 0.058) - 0.5) * 0.058 - 0.029;
            return mix(ground, other, 0.55 * max(line(grid.x, 0.0011, pixel), line(grid.y, 0.0011, pixel)));
        }
        case GINGHAM: { // checks: stripes in both directions that add up
            let stripes = step(vec2f(0.5), fract(at / 0.024));
            return mix(ground, other, mix(0.45, (stripes.x + stripes.y) * 0.5, fine(0.012, pixel)) * 0.8);
        }
        case DOTS: { // every second row stands in the gaps of the one before
            let row = floor(at.y / 0.036);
            let cell = fract(at / 0.036 + vec2f(0.5 * wrap(row, 2.0), 0.0)) - 0.5;
            return mix(ground, other, inside(length(cell) * 0.036 - 0.0062, pixel));
        }
        case BLOSSOMS: {
            let shown = fine(0.02, pixel);
            let petals = ease(0.60, 0.66, own_noise(at / 0.030, p).x);
            let hearts = ease(0.62, 0.68, own_noise(at / 0.055 + 7.0, p).y);
            let printed = mix(ground, other, petals * 0.9 * shown + 0.25 * (1.0 - shown));
            return mix(printed, vec3f(0.62, 0.50, 0.20), hearts * 0.5 * shown);
        }
        case PINSTRIPE: {
            return mix(ground, vec3f(0.45), 0.22 * line((fract(at.x / 0.019) - 0.5) * 0.019, 0.0005, pixel));
        }
        case TARTAN: { // broad bands in both directions, and a yellow thread between them
            let cell = abs(fract(at / 0.095) - 0.5);
            let bands = step(0.32, cell.x) + step(0.32, cell.y);
            let thread = (cell - 0.12) * 0.095;
            let threads = max(line(thread.x, 0.0010, pixel), line(thread.y, 0.0010, pixel));
            return mix(mix(ground, other, bands * 0.36), vec3f(0.55, 0.42, 0.12), 0.6 * threads);
        }
        default: { return ground; }
    }
}

/// The cloth of a suit. Some have a pinstripe, some a windowpane check.
fn suiting(color: vec3f, at: vec2f, p: Spot, who: Person) -> vec3f {
    let pattern = select(select(NO_PATTERN, WINDOWPANE, who.pattern < 0.32), PINSTRIPE, who.pattern < 0.18);
    return patterned(color, color * 2.4 + 0.05, at, pattern, p);
}

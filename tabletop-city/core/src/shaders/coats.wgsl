// What is known of materials wherever they are seen: in the picture itself or, on graphics cards that can trace rays, in a
// mirror.

const WARM = vec3f(1., .62, .30);

// Layers of the texture maps.
const SHOP = 12;
const PAVERS = 17;
const ASPHALT = 18;
const GRASS = 19;

// Kinds of surface.
const STREET = 1;
const AVENUE = 2;
const HIGHWAY = 3;
const RAIL = 4;
const CROSSING = 5;
const PATH = 6;
const PITCH = 7;
const HELIPAD = 8;
const SOLAR = 10;
const METAL = 11;
const PANE = 13;
const SOIL = 14;
const CARD = 15;

// Card of this tone, before any pattern. What is dark keeps some of its tint.
fn plain_card(tint: vec3f, tone: f32, textured: bool) -> vec3f {
    var card = vec3f(tone * tone * .95);
    if tone < .62 {
        card = select(card * vec3f(.86, .95, 1.08), tint * .32 + vec3f(.42, .34, .25), textured);
    }
    return card * mix(vec3f(1.), tint / max(max(tint.r, tint.g), max(tint.b, .05)), .07);
}
// Blues of people's clothes in the paper look.
fn blue(flag: i32) -> vec3f {
    switch flag {
        case 20: { return vec3f(.035, .24, .66); }
        case 21: { return vec3f(.06, .38, .80); }
        case 22: { return vec3f(.30, .60, .88); }
        case 23: { return vec3f(.05, .15, .34); }
        case 24: { return vec3f(.40, .52, .68); }
        default: { return vec3f(.33, .43, .57); }
    }
}

// Whether there is light in a room. After so many seconds that may have changed, for each room at its own time. The
// clock starts again after 80 such evenings.
const EVENING = 125.;
fn lit(room: vec2f, share: f32) -> f32 {
    if frame.lit <= 0. {
        return 0.;
    }
    let evening = floor(frame.time / EVENING + hash(room + 5.1)) % 80.;
    return step(hash(room + evening * vec2f(17.3, 9.1)), share * frame.lit);
}
// The light behind a window: its colour and how strong it is. `cell`: which window. `other`: a number of its own. `blend`:
// 1 where so many of them are seen at once that they blend into one.
fn room_light(cell: vec2f, layer: i32, seed: f32, other: f32, blend: f32) -> vec4f {
    // some houses are busier than others
    let busy = .35 + 1.1 * hash(vec2f(seed, 4.));
    let share = select(.30, .9, layer == SHOP) * busy;
    var on = lit(cell + seed * 5.3 + 2., share);
    if layer < 3 {
        // whole floors of offices
        on = max(on * .8, lit(vec2f(cell.y, seed), .13 * busy));
    }
    on = mix(on, share * frame.lit * .95, blend);
    let own = mix(other, .5, blend);
    var colour = mix(vec3f(1., .56, .24), vec3f(.86, .92, 1.), step(.8, own) * .8);
    if layer == SHOP {
        colour = mix(colour, vec3f(1., .75, .45), .5);
    }
    return vec4f(colour, on * (.35 + .95 * own));
}

// A surface as its material describes it, and the light on it. Every surface knows both looks; which of them shows
// is up to `look`.

@group(1) @binding(12) var maps: sampler;
@group(1) @binding(13) var colour_map: texture_2d_array<f32>;
@group(1) @binding(14) var finish_map: texture_2d_array<f32>;
@group(1) @binding(15) var relief_map: texture_2d_array<f32>;
@group(1) @binding(16) var lamp_map: texture_2d<f32>;

const WARM = vec3f(1., .62, .30);
const ASPHALT = 18;
const PAVERS = 17;

var<private> spot: vec3f;
var<private> to_eye: vec3f;
var<private> dist: f32;
var<private> look: f32;
// of the shape itself, and with the relief of its material
var<private> flat_normal: vec3f;
var<private> normal: vec3f;
// colour as a photograph, and as card
var<private> photo: vec3f;
var<private> card: vec3f;
var<private> rough: f32;
var<private> shine: f32;
var<private> glass: f32;
// how much light from the sky and how much from the sun gets past the material's own relief
var<private> open_sky: f32;
var<private> open_sun: f32;
// light of its own
var<private> glow: f32;
var<private> glow_colour: vec3f;
// how crooked panes of glass sit
var<private> crooked: vec3f;

fn begin(p: Point) {
    spot = p.spot;
    look = look_at(spot);
    to_eye = frame.eye - spot;
    dist = length(to_eye);
    to_eye /= dist;
    flat_normal = normalize(p.normal);
    normal = flat_normal;
    rough = .8;
    shine = 0.;
    glass = 0.;
    open_sky = 1.;
    open_sun = 1.;
    glow = 0.;
    glow_colour = WARM;
    crooked = vec3f(0.);
    // before any pattern: the tint alone, and card of the same tone
    let tint = p.col.rgb * p.col.rgb;
    let tone = p.col.a;
    photo = tint;
    card = vec3f(tone * tone * .95);
    if tone < .62 {
        card = select(card * vec3f(.86, .95, 1.08), tint * .32 + vec3f(.42, .34, .25), p.mat.x < 32.);
    }
    card *= mix(vec3f(1.), tint / max(max(tint.r, tint.g), max(tint.b, .05)), .07);
}

// What glass mirrors: walks over the height map until it meets a building, or else shows the sky.
fn city_mirrored(p: vec3f, r: vec3f) -> vec3f {
    let q = normalize(vec3f(r.x, r.y * .16 + .10, r.z));
    let above = mirrored(normalize(vec3f(r.x, abs(r.y) * .45 + .05 + p.y * .0011, r.z)), rough * .6) * 1.25;
    var t = 14.;
    var h = p;
    var hit = false;
    for (var i = 0; i < 9; i++) {
        h = p + q * t;
        if heights_at(h.xz).r > h.y {
            hit = true;
            break;
        }
        t *= 1.42;
    }
    if !hit {
        return above;
    }
    let s = hash(floor(h.xz / 34.));
    let light = frame.sky_light[1].rgb * 1.1 + frame.sun_light[1].rgb * .32 * step(.4, s);
    var c = mix(vec3f(.46, .42, .37), vec3f(.26, .32, .38), s) * (.55 + .8 * s) * light;
    c *= rise(.3, .5, abs(fract(h.y / 4.4) - .5) * 1.4) * .5 + .5;
    let window = hash(floor(vec2f(h.y / 4.4, dot(h.xz, vec2f(.23)))));
    c += vec3f(1., .62, .3) * frame.lit * .5 * step(.72, window);
    return mix(c, above, rise(40., 330., t) * .55 + .12);
}

fn paper(vis: f32, light_above: f32, open: f32, streets: vec3f, lamp: bool) -> vec3f {
    var a = card;
    if dist < 420. {
        // the grain of the card
        a *= 1. + (noise(spot * .43).g - .5) * rise(420., 60., dist) * .05;
    }
    let d = max(dot(normalize(mix(flat_normal, normal, .85)), frame.sun), 0.);
    let around = mix(frame.ground_light[0].rgb, frame.sky_light[0].rgb, light_above) * open * mix(1., open_sky, .9)
        * (1. + .3 * frame.close);
    let bounce = frame.sun_light[0].rgb * .085 * (1. - .6 * light_above) * open;
    let through = select(mix(vec3f(1., .60, .30), glow_colour, .35), glow_colour, lamp);
    return a * (frame.sun_light[0].rgb * d * vis + around + bounce + streets * .34 * open_sky)
        + through * glow * .8 + a * through * frame.night * .05 * (1. - glass);
}

fn realistic(vis: f32, light_above: f32, open: f32, streets: vec3f, tint: vec3f, leafy: bool, pale: bool) -> vec3f {
    let sun = frame.sun_light[1].rgb;
    let half = normalize(to_eye + frame.sun);
    let metal = mix(vec3f(.04), mix(vec3f(.55), tint, .3), shine * (1. - glass));
    let base = mix(metal, select(vec3f(.09), vec3f(.10) + tint * .42, pale), glass);
    var around = mix(frame.ground_light[1].rgb, frame.sky_light[1].rgb, light_above) * open * open_sky;
    let grey = vec3f(1.05, 1., .93) * dot(around, vec3f(.3, .45, .25));
    around = mix(around, grey, .45 * frame.close) * (1. + .4 * frame.close);
    let bounce = sun * vec3f(.075, .066, .055) * (1. - .7 * light_above) * open;
    let facing = max(dot(normal, to_eye), .02);
    let mirror = base + (1. - base) * fifth(1. - facing) * (1. - rough) * .85;
    let highlight = gleam(max(dot(normal, half), 0.), max(rough, .13)) * .25;
    var direct = max(dot(normal, frame.sun), 0.);
    if leafy {
        direct = mix(direct, max(dot(normal, frame.sun) * .5 + .5, 0.), .35);
        let behind = pow(max(dot(-to_eye, frame.sun), 0.), 3.) * .35;
        around += sun * behind * vis * .4;
    }
    var c = photo * (1. - shine * .5 * (1. - glass)) * (sun * direct * vis + around + bounce + streets * .62)
        + sun * min(highlight, 9.) * mirror * direct * vis;
    if shine > .05 {
        let r = reflect(-to_eye, normalize(mix(flat_normal, normal, .35) + crooked));
        var e: vec3f;
        if glass > .3 && dist < 2200. {
            e = city_mirrored(spot, r);
        } else {
            e = mirrored(normalize(vec3f(r.x, abs(r.y) * .6 + .05, r.z)), max(rough, .25));
        }
        c += e * mirror * mix(1., open, .5) * rise(0., .35, shine);
    } else {
        c += mirrored(vec3f(normal.x, abs(normal.y), normal.z), .9) * mirror * .25 * open;
    }
    return c + glow_colour * glow * 1.15;
}

// The light on the surface as a whole. `lamps`: how much of the street lamps' light it takes. `lamp`: it is one itself,
// and card shows its colour. `leafy`: light comes through. `pale`: glass that mirrors in its own tint.
fn finished(tint: vec3f, lamps: f32, lamp: bool, leafy: bool, pale: bool) -> vec4f {
    if frame.map > 0u {
        return vec4f(material(), 0.);
    }
    let open = mix(openness(spot, flat_normal), 1., frame.close * .5);
    // what turns away from the sun lies in the shade anyway
    var vis = open_sun * rise(-.02, .12, dot(flat_normal, frame.sun));
    if vis > 0. {
        vis *= shadow(spot, flat_normal) * cloud_shadow(spot);
    }
    let light_above = normal.y * .5 + .5;
    var streets = vec3f(0.);
    if frame.night > 0. {
        // lit streets shine up the walls
        let around = heights_at(spot.xz);
        let up = max(spot.y - around.b, 0.);
        streets = vec3f(1., .52, .2) * frame.night * exp(-up / 10.) * rise(1., 9., around.g);
        if dist < 640. && lamps > 0. {
            let pool = textureSampleLevel(lamp_map, smooth_edge, (spot.xz + vec2f(0., 250.)) / 3840. + .5, 0.).r;
            let above = max(up - 1.5, 0.) / 5.5;
            streets += vec3f(1., .64, .32) * frame.night * rise(640., 380., dist) * pool * exp(-above * above)
                * (.42 + .58 * max(normal.y, 0.)) * lamps;
        }
    }
    var c = vec3f(0.);
    if look < .999 {
        c += paper(vis, light_above, open, streets, lamp) * (1. - look);
    }
    if look > .001 {
        c += realistic(vis, light_above, open, streets, tint, leafy, pale) * look;
    }
    c += rim * mix(vec3f(.25, .62, 1.), vec3f(1., .86, .6), frame.look_in) * 1.4;
    return vec4f(min(haze(c, spot, to_eye, look), vec3f(14.)), 0.);
}
// The material itself instead of the finished picture.
fn material() -> vec3f {
    switch frame.map {
        case 1u: { return sqrt(mix(card, photo, look)); }
        case 2u: { return normal * .5 + .5; }
        default: {
            let blue = mix(vec3f(.05, .45, .85), vec3f(.92, .98, 1.), rise(.4, 1., shine * (1. - rough * .6)));
            return mix(vec3f(.02, .04, .10), blue, rise(0., .5, shine)) + .14 * (1. - rough)
                + .06 * max(flat_normal.y, 0.);
        }
    }
}

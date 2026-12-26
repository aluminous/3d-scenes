// The lamps of the street and of cars. The picture is cut into tiles, and each knows which of them matter to it.

/// Kinds from 4 up are the headlights of a car. The part behind the point says which way it drives.
const HEADLIGHTS = 3.5;
/// These shine downward.
const DOWNLIGHT = 2.5;

/// Pixels across a tile.
const TILE = 32;
/// A tile has a bit for every lamp, in so many numbers.
const WORDS = 13u;

/// Two for each lamp. First its place, or of a car the middle of what its headlights light, and how far from there the light goes.
/// Then its color with its strength, and its kind.
@group(1) @binding(20) var<storage, read> lamps: array<vec4f>;

// An Adreno 830 made this light blue and violet while lamps and pixels went from function to function as structs. So they are plain
// vectors, here and wherever lamps are used.

/// Which way a car drives, by the kind of its lamp. 0 for the lamps of the street.
fn ahead_of(kind: f32) -> vec2f {
    if kind <= HEADLIGHTS {
        return vec2f(0.0);
    }
    let a = (kind - 4.0) * 6.3466518;
    return vec2f(sin(a), cos(a));
}

/// Where the light of a lamp comes from, and how far it goes.
fn source_of(lamp: vec4f, kind: f32, ahead: vec2f) -> vec4f {
    if kind <= HEADLIGHTS {
        return lamp;
    }
    // the lamps of a car stand behind the middle of what they light
    return vec4f(lamp.xyz - vec3f(ahead.x, 0.0, ahead.y) * 7.6, 17.5);
}

/// How brightly a lamp shines on a surface that faces n. `l`: the direction towards it, `d`: how far away it is.
fn beam_on(kind: f32, range: f32, ahead: vec2f, l: vec3f, d: f32, n: vec3f) -> f32 {
    let square = d * d;
    let fade = 1.0 - square * square / (range * range * range * range);
    var facing = saturate(dot(n, l));
    var beam = 1.0;
    if kind > HEADLIGHTS {
        beam = ease(0.70, 0.97, -dot(l.xz, ahead)) * (0.05 + 0.95 * ease(-0.03, 0.035, l.y)) * ease(0.6, 5.5, d);
        facing = mix(facing * 0.26, facing * 0.5 + 0.20, ease(0.5, 0.9, n.y));
    } else if kind > DOWNLIGHT {
        beam = ease(0.02, 0.55, l.y) * 1.1 + 0.03;
    }
    return facing * fade * fade * beam / (square + 0.6);
}

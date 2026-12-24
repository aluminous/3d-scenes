// Small functions that every shader shares.

const PI = 3.14159265;
const TAU = 6.2831853;

/// What a pixel shows. The lighting treats each of these in its own way. Numbers from INDOORS up to 6 are surfaces inside a
/// building, and the part behind the point says how much light from the sky gets there.
const PLAIN = 0.0;
const GLASS = 1.0;
const WATER = 2.0;
const LEAF = 3.0;
const GROUND = 4.0;
const INDOORS = 5.0;
const ENAMEL = 7.0;
const CHROME = 8.0;

/// From 0 at `a` to 1 at `b`, starting and ending softly. `a` may be the larger one, and then it runs down.
fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = saturate((x - a) / (b - a));
    return t * t * (3.0 - 2.0 * t);
}

/// What is left of x after taking n away as often as possible. Never negative.
fn wrap(x: f32, n: f32) -> f32 {
    return x - n * floor(x / n);
}

fn luminance(c: vec3f) -> f32 {
    return dot(c, vec3f(0.2126, 0.7152, 0.0722));
}

/// A random value from 0 to 1 that belongs to a number.
fn rand1(x: f32) -> f32 {
    var p = fract(x * 0.1031);
    p *= p + 33.33;
    p *= p + p;
    return fract(p);
}

/// A random value that belongs to a pair of numbers.
fn rand2(p: vec2f) -> f32 {
    var q = fract(p.xyx * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

/// Two random values that belong to a pair of numbers.
fn rand22(p: vec2f) -> vec2f {
    var q = fract(p.xyx * vec3f(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yzx + 33.33);
    return fract((q.xx + q.yz) * q.zy);
}

/// An even pattern of thresholds for dissolving things, another one for each number in `turn`.
fn dither(pixel: vec2f, turn: f32) -> f32 {
    let p = pixel + 5.588238 * turn;
    return fract(52.9829189 * fract(dot(p, vec2f(0.06711056, 0.00583715))));
}

/// A direction folded into two numbers, and back.
fn fold(n: vec3f) -> vec2f {
    let q = n / (abs(n.x) + abs(n.y) + abs(n.z));
    if q.y < 0.0 {
        return (1.0 - abs(q.zx)) * select(vec2f(-1.0), vec2f(1.0), q.xz >= vec2f(0.0));
    }
    return q.xz;
}

fn unfold(e: vec2f) -> vec3f {
    var n = vec3f(e.x, 1.0 - abs(e.x) - abs(e.y), e.y);
    if n.y < 0.0 {
        let side = (1.0 - abs(n.zx)) * select(vec2f(-1.0), vec2f(1.0), n.xz >= vec2f(0.0));
        n = vec3f(side.x, n.y, side.y);
    }
    return normalize(n);
}

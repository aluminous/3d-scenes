// What all shaders share. Lengths are in tiles of 15 cm.

// `finish.rs`. The last: for each paint how much light four parts of a room send back: floor, wall, ceiling and pool
struct Tables {
    colours: array<vec4f, COLOURS>,
    layouts: array<vec4f, LAYOUTS>,
    glows: array<vec4f, GLOWS>,
    bounce: array<vec4f, BOUNCES>,
}
// of each chunk: where it is (x, z), the layer of its light, and a number of its own with, behind the point, how far that light has
// taken the place of a rougher one
struct Places { all: array<vec4f, PLACES> }

// How much of the light water takes away with every tile.
const ABSORB = vec3f(0.066, 0.0112, 0.0085);

// How much light water throws back that comes with this slope: 1 from straight above, 0 along it.
fn fresnel(c: f32) -> f32 {
    let a = clamp(1.0 - c, 0.0, 1.0);
    let b = a * a;
    return 0.02 + 0.98 * b * b * a;
}

// Colours on their way to the finished picture: ten bits are enough for all of them once they are squeezed like this.
fn squeeze(c: vec3f) -> vec3f { return sqrt(max(c, vec3f(0.0)) / (1.0 + max(c, vec3f(0.0)))); }
fn unsqueeze(c: vec3f) -> vec3f {
    let v = min(c * c, vec3f(0.998));
    return v / (1.0 - v);
}
fn bright(c: vec3f) -> f32 { return dot(c, vec3f(0.27, 0.62, 0.11)); }

// Chance, always the same for the same place.
fn hash(p: vec2f) -> f32 {
    var q = fract(vec3f(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn hash3(p: vec2f) -> vec3f {
    var q = fract(vec3f(p.xyx) * vec3f(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yxz + 33.33);
    return fract((q.xxy + q.yzz) * q.zyx);
}
// Soft hills from 0 to 1, about one for every two steps.
fn noise(p: vec2f) -> f32 {
    let i = floor(p);
    let f = p - i;
    let s = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2f(1.0, 0.0)), s.x), mix(hash(i + vec2f(0.0, 1.0)), hash(i + 1.0), s.x), s.y);
}

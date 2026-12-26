// What is noted of every pixel before rays go out from there: which way the surface faces, and which way it does as a mirror,
// or else what it is.

// Directions as two numbers from -1 to 1: the faces of an octahedron, folded flat.
fn fold(n: vec3f) -> vec2f {
    let p = n.xz / (abs(n.x) + abs(n.y) + abs(n.z));
    return select((1. - abs(p.yx)) * select(vec2f(-1.), vec2f(1.), p >= vec2f(0.)), p, n.y >= 0.);
}
fn unfold(p: vec2f) -> vec3f {
    let y = 1. - abs(p.x) - abs(p.y);
    let out = max(-y, 0.);
    let q = p - select(vec2f(-out), vec2f(out), p >= vec2f(0.));
    return normalize(vec3f(q.x, y, q.y));
}
// The same as a single number, a few degrees off at most.
fn squeeze(n: vec3f) -> f32 {
    let p = floor(fold(n) * 15. + 15.5);
    return p.x * 31. + p.y;
}
fn unsqueeze(number: f32) -> vec3f {
    let x = floor(number / 31.);
    return unfold((vec2f(x, number - x * 31.) - 15.) / 15.);
}

// What it is if it is no glass: anything, the crown of a tree, a person or a dog, water.
const ANYTHING = 4.;
const GREEN = 5.;
const ALIVE = 6.;
const WET = 7.;

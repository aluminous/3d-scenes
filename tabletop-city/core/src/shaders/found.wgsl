// What rays have found out about every pixel before the city itself is painted, see finder.rs. The numbers belong to whatever
// covers the middle of a pixel. Where that is something else than what is being painted, one of the neighbours may know more.

// light from all sides for one pixel in four, and how far away that is
@group(2) @binding(0) var found_light: texture_2d<f32>;
// what every pixel shows, see rays/pixel.wgsl
@group(2) @binding(1) var found_shapes: texture_2d<f32>;
// how much of the sun is seen, and how far away the place is
@group(2) @binding(2) var found_sun: texture_2d<f32>;
// what is mirrored, and how far away the mirror is: less than 0 if it shows nothing but sky
@group(2) @binding(3) var found_mirrors: texture_2d<f32>;

// What the map knows about this surface, which faces along n. `far` picks the number that says how far away things are. `fits`
// tells whether there is anything.
var<private> fits: bool;
fn found_in(map: texture_2d<f32>, far: vec4f, n: vec3f) -> vec4f {
    var best = vec4f(0.);
    var least = 1.;
    for (var i = 0; i < 5; i++) {
        let k = vec2f(f32(i == 1) - f32(i == 2), f32(i == 3) - f32(i == 4));
        let at = vec2i(pixel + k);
        let there = textureLoad(map, at, 0);
        let gap = abs(abs(dot(there, far)) - away - dot(slope, k)) / (.06 + away * .004);
        // the two sides of an edge are equally far away, but only one of them may lie in the sun
        let turned = 1. - dot(unfold(textureLoad(found_shapes, at, 0).xy), n);
        let off = gap + turned * 4.;
        if off < least {
            best = there;
            least = off;
        }
        if i == 0 && off < .5 {
            break;
        }
    }
    fits = least < 1.;
    return best;
}

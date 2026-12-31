// Notes for every pixel what it shows: see pixel.wgsl.

// Panes sit less crooked than where nobody can tell what they mirror.
const CROOKED = .006;

@fragment
fn fs(p: Point) -> @location(0) vec4f {
    return shape_of(p);
}
// While one look gives way to the other, as in land.wgsl.
@fragment
fn fs_split(p: Point) -> @location(0) vec4f {
    let stacked = i32(p.mat.z + .5) == KIND_CARD;
    if stacked == (look_at(p.spot) > .5) {
        discard;
    }
    return shape_of(p);
}
@fragment
fn fs_tree(p: Point) -> @location(0) vec4f {
    return vec4f(fold(normalize(p.normal)), GREEN, 0.);
}
@fragment
fn fs_water(p: Point) -> @location(0) vec4f {
    return vec4f(fold(normalize(p.normal)), WET, 0.);
}

fn shape_of(p: Point) -> vec4f {
    let n = normalize(p.normal);
    let gx = dpdx(p.uv * .25) * frame.fine;
    let gy = dpdy(p.uv * .25) * frame.fine;
    let shape = vec4f(fold(n), select(ANYTHING, ALIVE, p.mat.y < 0.), 0.);
    let layer = i32(p.mat.x + .5);
    let kind = i32(p.mat.z + .5);
    if look_at(p.spot) < .001 || distance(p.spot, frame.eye) > 2200. {
        // card mirrors nothing, and far away it does not matter: see surface.wgsl
        return shape;
    }
    if kind == KIND_GLASSPANE {
        return vec4f(fold(n), fold(n));
    }
    if layer >= LAYER_PAVERS || (kind > KIND_NONE && kind <= KIND_GROUND) {
        return shape;
    }
    // blurred, because the relief of a wall moves its windows a little
    if textureSampleGrad(finish_map, maps, p.uv * .25, layer, gx * 3., gy * 3.).b < .08 {
        return shape;
    }
    // the same as in city.wgsl
    let across = normalize(cross(vec3f(0., 1., 0.), n) + vec3f(1e-6, 0., 0.));
    let up = cross(n, across);
    let cell = floor(p.uv);
    let one = hash(cell + p.mat.y * 3.1);
    let other = hash(cell.yx + p.mat.y * 1.7 + 9.);
    let size = max(length(gx), length(gy)) * 4.;
    return vec4f(fold(n), fold(normalize(n + (across * (one - .5) + up * (other - .5)) * CROOKED * rise(1., .3, size))));
}

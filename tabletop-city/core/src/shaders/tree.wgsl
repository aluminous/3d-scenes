// Crowns, trunks and leaves. `col` holds a number that differs from tree to tree, and the kind of tree.

fn foliage(p: Point, own: f32) {
    let random = p.col.r;
    let kind = p.col.g;
    let near = rise(1300., 200., dist);
    var tufts = vec3f(0.);
    if near > 0. || look > .001 {
        let q = (spot * .62 + random * 40.) / 9.;
        tufts = vec3f(noise(q).g, noise(q + .33).g, noise(q + .66).g) - .5;
        normal = normalize(normal + tufts * 2.1 * near);
    }
    photo = mix(vec3f(.065, .125, .035), vec3f(.135, .175, .05), random);
    photo = mix(photo, vec3f(.035, .085, .045), min(kind, 1.));
    if kind > 1.5 {
        // palms
        photo = mix(vec3f(.10, .175, .04), vec3f(.19, .23, .06), random) * (.55 + .6 * p.uv.x);
    }
    // a few have turned red
    photo = mix(photo, vec3f(.30, .16, .05), step(.95, fract(random * 7.3)) * max(0., 1. - kind));
    photo *= .75 + .8 * (tufts.x + .5);
    photo *= .66 + .68 * own;
    card = mix(vec3f(.90, .895, .88), vec3f(.80, .74, .64), .55 * step(.78, fract(random * 13.7)));
    card *= .92 + .22 * tufts.y * near;
    card *= .955 + .09 * own;
    rough = .9;
}

@fragment
fn fs(p: Point) -> @location(0) vec4f {
    begin(p);
    if p.uv.y > .5 {
        photo = vec3f(.16, .11, .07);
        card = vec3f(.7);
        rough = .9;
    } else {
        foliage(p, .5);
    }
    open_sky = mix(.42, 1., p.uv.x);
    return finished(p.col.rgb * p.col.rgb, 1.9, false, true, false);
}
@fragment
fn fs_leaf(p: Point) -> @location(0) vec4f {
    begin(p);
    foliage(p, p.uv.y);
    open_sky = mix(mix(.68, .42, look), 1., p.uv.x);
    return finished(p.col.rgb * p.col.rgb, 1.9, false, true, false);
}

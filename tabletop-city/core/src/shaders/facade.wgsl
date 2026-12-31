// Paints the material maps, one layer after the other: walls first, then roofs and ground. A tile holds four by four
// bays and floors, or as many metres as the surface that uses it says.

struct Tile {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
    @location(1) @interpolate(flat) layer: u32,
}
@vertex
fn vs(@builtin(vertex_index) i: u32, @builtin(instance_index) layer: u32) -> Tile {
    let uv = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.;
    return Tile(vec4f(uv * 2. - 1., 0., 1.) * vec4f(1., -1., 1., 1.), uv, layer);
}

struct Maps {
    // colour, and how much of the building's own tint shows
    @location(0) colour: vec4f,
    // roughness, reflectivity, glass, height
    @location(1) finish: vec4f,
}

// What has been painted at this pixel so far.
var<private> colour: vec3f;
var<private> height: f32;
var<private> rough: f32;
var<private> shine: f32;
var<private> glass: f32;
var<private> tinted: f32;

fn random(at: vec2f) -> f32 {
    var p = fract(at * vec2f(.1031, .1030));
    p += vec2f(dot(p, p.yx + 33.33));
    return fract((p.x + p.y) * p.y * 41.7);
}
fn rest(p: vec2f, y: vec2f) -> vec2f {
    return p - y * floor(p / y);
}
fn noise(p: vec2f, period: f32) -> f32 {
    let i = floor(p);
    var f = fract(p);
    f = f * f * (3. - 2. * f);
    let j = rest(i, vec2f(period));
    let k = rest(i + 1., vec2f(period));
    let low = mix(random(j), random(vec2f(k.x, j.y)), f.x);
    return mix(low, mix(random(vec2f(j.x, k.y)), random(k), f.x), f.y);
}
fn clouded(at: vec2f, repeat: f32) -> f32 {
    var p = at;
    var period = repeat;
    var a = 0.;
    var w = .5;
    for (var i = 0; i < 4; i++) {
        a += w * noise(p, period);
        p *= 2.;
        period *= 2.;
        w *= .5;
    }
    return a;
}

// Half the width of a soft edge.
const E = .006;
// 1 inside, 0 outside; h is half the size.
fn pane(p: vec2f, c: vec2f, h: vec2f, soft: f32) -> f32 {
    let d = abs(p - c) - h;
    return 1. - smoothstep(-soft, soft, max(d.x, d.y));
}
fn band(x: f32, a: f32, b: f32, soft: f32) -> f32 {
    return smoothstep(a - soft, a + soft, x) * (1. - smoothstep(b - soft, b + soft, x));
}
fn window(k: f32, depth: f32, c: vec3f) {
    height = mix(height, depth, k);
    colour = mix(colour, c, k);
    rough = mix(rough, .07, k);
    glass = max(glass, k);
    tinted *= 1. - k;
    shine = mix(shine, .55, k);
}
fn trim(k: f32, h: f32, c: vec3f, own: f32) {
    height = mix(height, h, k);
    colour = mix(colour, c, k);
    glass *= 1. - k;
    rough = mix(rough, .6, k);
    shine *= 1. - k;
    tinted = mix(tinted, own, k);
}

const PANE = vec3f(.055, .075, .09);
const DARK_FRAME = vec3f(.16, .17, .18);
const WHITE_FRAME = vec3f(.78);

fn curtain_wall(p: vec2f) {
    colour = vec3f(.62);
    window(1., .5, PANE * 1.5);
    let sill = band(p.y, .02, .24, E);
    colour = mix(colour, vec3f(.20), sill);
    tinted = mix(.55, .8, sill);
    rough = mix(.06, .16, sill);
    glass = mix(1., .35, sill);
    shine = mix(.8, .5, sill);
    let bars = 1. - band(fract(p.x * 2.), .035, .965, .012);
    trim(bars, .95, vec3f(.55), .25);
    trim(1. - band(p.y, .02, .985, E), 1., vec3f(.55), .25);
    trim(band(p.y, .235, .262, E), .85, vec3f(.5), .25);
    shine = max(shine, .35 * bars);
}
fn dark_wall(p: vec2f) {
    window(1., .35, PANE);
    tinted = .45;
    shine = .7;
    let sill = band(p.y, 0., .16, E);
    colour = mix(colour, vec3f(.1), sill);
    glass = mix(1., .3, sill);
    trim(1. - band(fract(p.x * 2.), .07, .93, .012), 1., vec3f(.5), .7);
    trim(band(p.y, .15, .18, E), .6, vec3f(.4), .5);
}
fn ribbons(p: vec2f) {
    let w = band(p.y, .3, .84, E);
    window(w, .18, PANE);
    trim(w * (1. - band(fract(p.x * 3.), .035, .965, .015)), .42, DARK_FRAME, 0.);
    trim(band(p.y, .26, .305, E) + band(p.y, .84, .875, E), 1., vec3f(.86), .9);
    height -= .06 * (1. - band(p.x, .008, .992, .004)) * (1. - w);
}
fn piers(p: vec2f) {
    let bay = band(p.x, .17, .83, E);
    height = mix(1., .42, bay);
    colour *= mix(1., .82, bay);
    let w = band(p.x, .21, .79, E) * band(p.y, .3, .9, E);
    window(w, .14, PANE);
    trim(w * (1. - band(fract((p.x - .21) / .58 * 2.), .04, .96, .015)), .28, DARK_FRAME, 0.);
    height += .16 * bay * (1. - w) * band(p.y, .05, .22, E) * band(fract(p.x * 6.), .2, .8, .05);
    height -= .22 * (1. - bay) * band(abs(fract(p.x + .5) - .5), 0., .035, .008);
}
fn brick(u: vec2f, p: vec2f) {
    var b = vec2f(u.x * 8., u.y * 18.);
    b.x += .5 * rest(floor(b), vec2f(2.)).y;
    let q = fract(b);
    let stone = band(q.x, .05, .95, .03) * band(q.y, .1, .9, .06);
    let shade = random(rest(floor(b), vec2f(32., 72.)) + 3.);
    colour = mix(vec3f(.92), vec3f(.66 + .34 * shade), stone);
    tinted = mix(.35, 1., stone);
    height = mix(.66, .78, stone);
    rough = .9;
    let c = vec2f(.5, .54);
    let w = pane(p, c, vec2f(.225, .285), E);
    trim(pane(p, vec2f(.5, .86), vec2f(.28, .038), E), .92, vec3f(.9), .25);
    trim(pane(p, vec2f(.5, .228), vec2f(.275, .026), E), 1., vec3f(.9), .25);
    window(w, .22, PANE);
    trim(w * (1. - pane(p, c, vec2f(.195, .258), E)), .4, WHITE_FRAME, 0.);
    trim(w * max(pane(p, c, vec2f(.2, .014), E), pane(p, c, vec2f(.01, .26), E)), .36, WHITE_FRAME, 0.);
}
fn deep_grid(p: vec2f) {
    let c = vec2f(.5);
    let w = pane(p, c, vec2f(.39, .385), E);
    height = 1.;
    window(w, 0., PANE);
    let bars = max(pane(p, c, vec2f(.012, .4), E), pane(p, vec2f(.5, .3), vec2f(.4, .012), E));
    trim(w * bars, .12, DARK_FRAME, 0.);
    trim(pane(p, vec2f(.5, .19), vec2f(.39, .075), E), .3, vec3f(.62), .8);
}
fn masonry(u: vec2f, p: vec2f) {
    height = .72 - .05 * (1. - band(fract(u.y * 8.), .06, .94, .03));
    let q = vec2f(fract(p.x * 2.), p.y);
    let c = vec2f(.5, .54);
    let w = pane(q, c, vec2f(.25, .29), .01);
    trim(pane(q, vec2f(.5, .55), vec2f(.34, .355), .01), .9, vec3f(.88), .8);
    window(w, .2, PANE);
    let bars = max(pane(q, vec2f(.5, .6), vec2f(.25, .014), .01), pane(q, c, vec2f(.016, .29), .01));
    trim(w * bars, .32, WHITE_FRAME, 0.);
    trim(band(p.y, 0., .055, E), 1., vec3f(.9), .85);
}
fn balconies(p: vec2f) {
    height = .62;
    let w = pane(p, vec2f(.36, .46), vec2f(.27, .38), E);
    window(w, .22, PANE);
    trim(w * (1. - band(fract((p.x - .09) / .54 * 2.), .05, .95, .015)), .36, WHITE_FRAME, 0.);
    window(pane(p, vec2f(.82, .58), vec2f(.09, .2), E), .25, PANE);
    trim(band(p.y, 0., .05, E), .95, vec3f(.9), .6);
}
fn panels(p: vec2f, chance: f32) {
    let joint = 1. - band(p.x, .012, .988, .005) * band(p.y, .012, .988, .005);
    height = .8 - .2 * joint;
    colour *= 1. - .25 * joint;
    colour *= .93 + .1 * chance;
    let d = abs(p - vec2f(.5, .54)) - .2;
    let r = length(max(d, vec2f(0.))) - .055;
    trim(1. - smoothstep(-E, E, r - .035), .95, vec3f(.82), .7);
    window(1. - smoothstep(-E, E, r), .25, PANE);
}
fn arches(u: vec2f, p: vec2f) {
    height = .74 - .07 * (1. - band(fract(u.y * 6.), .05, .95, .025));
    trim(1. - band(p.x, .1, .9, E), .98, vec3f(.86), .9);
    let q = p - vec2f(.5, .56);
    let r = select(abs(q.x), length(q), q.y > 0.);
    trim((1. - smoothstep(.285 - E, .285 + E, r)) * step(.14 - .56, q.y), .9, vec3f(.88), .85);
    let w = (1. - smoothstep(.215 - E, .215 + E, r)) * smoothstep(-.4, -.39, q.y);
    window(w, .12, PANE);
    let bars = max(pane(q, vec2f(0.), vec2f(.012, .5), E), pane(q, vec2f(0.), vec2f(.3, .012), E));
    trim(w * bars, .26, WHITE_FRAME, 0.);
    trim(band(p.y, .93, 1.1, E) + band(p.y, -.1, .04, E), 1., vec3f(.92), .85);
}
fn stucco(p: vec2f, layer: f32, n: f32) {
    colour = vec3f(.84 + .22 * (n - .5));
    height = .72;
    let c = vec2f(.5, .53);
    let w = pane(p, c, vec2f(.13, .27), E);
    trim(pane(p, c, vec2f(.17, .31), E), .82, vec3f(.9), .3);
    window(w, .3, PANE);
    let bars = max(pane(p, c, vec2f(.009, .3), E), pane(p, vec2f(.5, .6), vec2f(.13, .009), E));
    trim(w * bars, .38, WHITE_FRAME, 0.);
    let half = vec2f(.068, .275);
    let shutters = max(pane(p, vec2f(.265, .53), half, E), pane(p, vec2f(.735, .53), half, E));
    let paint = mix(vec3f(.12, .24, .22), vec3f(.26, .20, .15), step(.5, random(vec2f(3., layer))));
    trim(shutters, .92 - .12 * fract(p.y * 24.), paint, 0.);
    trim(pane(p, vec2f(.5, .225), vec2f(.2, .022), E), 1., vec3f(.9), .4);
}
fn louvers(p: vec2f) {
    let l = fract(p.y * 10.);
    height = .3 + .65 * l;
    colour = vec3f(.7 + .12 * l);
    rough = .45;
    shine = .45;
    trim(1. - band(p.x, .03, .97, E), 1., vec3f(.72), .8);
}
fn shops(p: vec2f, cell: vec2f, chance: f32) {
    window(pane(p, vec2f(.5, .36), vec2f(.42, .29), E), .1, PANE * 1.6);
    let bars = pane(p, vec2f(.5, .36), vec2f(.01, .3), E) + pane(p, vec2f(.5, .5), vec2f(.42, .008), E);
    trim(bars, .3, DARK_FRAME, 0.);
    let which = rest(vec2f(cell.x + 2. * cell.y), vec2f(4.)).x;
    var paint = vec3f(.07, .22, .15);
    if which < .5 {
        paint = vec3f(.44, .10, .07);
    } else if which < 1.5 {
        paint = vec3f(.06, .15, .27);
    } else if which < 2.5 {
        paint = vec3f(.62, .54, .38);
    }
    trim(band(p.y, .7, .86, E) * band(p.x, .06, .94, E), .95, paint, 0.);
    let awning = band(p.y, .62, .7, E) * step(.35, chance);
    trim(awning, 1., mix(vec3f(.85), paint * 1.3, step(.5, fract(p.x * 7.))), 0.);
    trim(band(p.y, .88, 1.1, E), 1., vec3f(.85), .8);
    height -= .06 * (1. - glass) * (1. - band(p.x, .02, .98, E));
}
fn gravel(u: vec2f, grain: f32, fine: f32) {
    colour = vec3f(.66 + .5 * (clouded(u * 6., 24.) - .5) + .35 * (grain - .5));
    let joint = 1. - band(fract(u.x * .5), .006, .994, .003) * band(fract(u.y * .5), .006, .994, .003);
    colour *= 1. - .3 * joint;
    colour *= 1. - .35 * smoothstep(.56, .7, clouded(u * 1.5 + 3., 6.));
    height = .5 + .16 * fine + .2 * joint;
    // puddles
    rough = mix(.95, .35, smoothstep(.6, .72, clouded(u * 2. + 1., 8.)));
}
fn roof_tiles(u: vec2f) {
    let b = vec2f(u.x * 8., u.y * 7.);
    let q = fract(b);
    let shade = random(rest(floor(b), vec2f(32., 28.)) + 11.);
    let across = abs(q.x - .5) * 2.;
    let curve = sqrt(max(0., 1. - across * across));
    colour = vec3f(.62 + .5 * shade) * (.72 + .28 * curve);
    height = .3 + .45 * curve + .25 * (1. - q.y);
    rough = .75;
}
fn standing_seams(u: vec2f, p: vec2f) {
    height = .4 + .55 * (1. - band(fract(u.x * 3.), .07, .93, .02));
    colour = vec3f(.8 + .25 * (clouded(vec2f(u.x * 3., u.y) * 2., 24.) - .5));
    rough = .38;
    shine = .6;
    colour *= 1. - .2 * (1. - band(p.y, .01, .99, .005));
}
fn stone(p: vec2f) {
    let joint = 1. - band(p.x, .01, .99, .005) * band(p.y, .012, .988, .006);
    height = .8 - .16 * joint;
    colour *= 1. - .2 * joint;
}
fn pavers(u: vec2f, n: f32) {
    var b = u * 3.;
    b.x += .5 * rest(floor(b), vec2f(2.)).y;
    let q = fract(b);
    let joint = 1. - band(q.x, .03, .97, .02) * band(q.y, .03, .97, .02);
    let shade = random(rest(floor(b), vec2f(12.)));
    colour = vec3f(.74 + .24 * (shade - .5) + .16 * (n - .5)) * (1. - .22 * joint);
    height = .7 - .25 * joint;
}

@fragment
fn fs(tile: Tile) -> Maps {
    let u = tile.uv * 4.;
    let cell = floor(u);
    let p = fract(u);
    let layer = f32(tile.layer);
    let n = clouded(u * 8., 32.);
    let fine = noise(u * 64., 256.);
    let chance = random(cell + layer * 7.);
    let grain = random(floor(tile.clip.xy));

    colour = vec3f(.80 + .16 * (n - .5) + .08 * (fine - .5));
    height = .8;
    rough = .82;
    shine = 0.;
    glass = 0.;
    tinted = 1.;
    // rain streaks
    colour *= 1. - .16 * smoothstep(.55, .9, clouded(vec2f(u.x * 14., u.y), 4.));

    switch tile.layer {
        case LAYER_GLASS: { curtain_wall(p); }
        case LAYER_GLASSDARK: { dark_wall(p); }
        case LAYER_RIBBON: { ribbons(p); }
        case LAYER_PIERS: { piers(p); }
        case LAYER_BRICK: { brick(u, p); }
        case LAYER_GRID: { deep_grid(p); }
        case LAYER_MASONRY: { masonry(u, p); }
        case LAYER_BALCONY: { balconies(p); }
        case LAYER_PANEL: { panels(p, chance); }
        case LAYER_ARCH: { arches(u, p); }
        case LAYER_STUCCO: { stucco(p, layer, n); }
        case LAYER_LOUVER: { louvers(p); }
        case LAYER_SHOP: { shops(p, cell, chance); }
        case LAYER_GRAVEL: { gravel(u, grain, fine); }
        case LAYER_TILES: { roof_tiles(u); }
        case LAYER_SEAM: { standing_seams(u, p); }
        case LAYER_STONE: { stone(p); }
        case LAYER_PAVERS: { pavers(u, n); }
        case LAYER_ASPHALT: {
            // asphalt
            colour = vec3f(.62 + .55 * (clouded(u * 5., 20.) - .5) + .3 * (grain - .5));
            height = .5 + .12 * fine;
            rough = .88 - .2 * n;
        }
        default: {
            // grass
            let blades = clouded(u * 16., 64.);
            colour = vec3f(.62, .66, .55) * (.62 + .5 * blades + .45 * clouded(u * 2., 8.));
            height = .3 + .6 * blades;
            rough = .95;
        }
    }
    return Maps(vec4f(sqrt(saturate(colour)), tinted), vec4f(rough, shine, glass, saturate(height)));
}

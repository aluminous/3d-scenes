// Open country: the smooth ground of the realistic look, and the same relief as stacked card.

const CARD = 15;

@fragment
fn fs(p: Point) -> @location(0) vec4f {
    begin(p);
    return land(p, i32(p.mat.z + .5) == CARD);
}
// While a new look spreads, both grounds are there: inside the circle one shows, outside the other. Kept apart because
// all that may be discarded is hidden later, and so costs more.
@fragment
fn fs_split(p: Point) -> @location(0) vec4f {
    begin(p);
    let stacked = i32(p.mat.z + .5) == CARD;
    if stacked == (look > .5) {
        discard;
    }
    return land(p, stacked);
}

fn land(p: Point, stacked: bool) -> vec4f {
    let tint = p.col.rgb * p.col.rgb;
    let steep = 1. - flat_normal.y;
    let woods = p.col.r;
    let shore = shore_at(spot.xz);

    // fields lie in rows that are shifted against each other
    var at = mat2x2f(.93, .37, -.37, .93) * spot.xz / vec2f(210., 126.);
    at.x += floor(at.y) * .37;
    let f = fract(at);
    let crop = hash(floor(at) + 3.);
    let row = select(f.x * 210., f.y * 126., crop > .5);
    let fields = p.col.g * step(woods, .5);

    let rough_shore = shore.x + (noise(vec3f(spot.xz / 41., .71)).g - .5) * 18.;
    let beach = rise(50., 32., rough_shore) * rise(.35, .7, shore.y) * rise(.16, .07, steep) * rise(6., 1., spot.y);
    if stacked {
        sheets(woods, crop, row, fields, beach);
    } else {
        country(steep, woods, f, crop, row, fields, beach, shore);
    }
    return finished(tint, 1.9, false, false, false);
}

fn sheets(woods: f32, crop: f32, row: f32, fields: f32, beach: f32) {
    let sheet = floor(spot.y / frame.relief.x + .5);
    card = vec3f(.90, .905, .90) * (.955 + .05 * hash(vec2f(sheet, 3.7)));
    card *= 1. - .05 * (noise(vec3f(spot.xz / 260., .47)).g - .5);
    let furrow = rise(.35, .65, fract(row / 11.));
    let sown = mix(vec3f(.93, .955, .98), vec3f(.985), step(.4, crop));
    card = mix(card, card * sown * (.97 + .03 * furrow), fields * .9);
    card = mix(card, vec3f(.90, .87, .80), beach * .6);
    card = mix(card, vec3f(.80, .84, .86), rise(.3, .75, woods) * .42);
    if flat_normal.y < .5 {
        card = vec3f(.955);
    }
}

fn country(steep: f32, woods: f32, f: vec2f, crop: f32, row: f32, fields: f32, beach: f32, shore: vec2f) {
    let y = spot.y;
    let n1 = noise(vec3f(spot.xz / 1700., .13)).rgb;
    let n2 = noise(vec3f(spot.xz / 260., .47)).rgb;
    let n3 = noise(vec3f(spot.xz / 41., .71)).rgb;
    let n4 = mix(vec3f(.5), noise(vec3f(spot.xz / 9., .9)).rgb, rise(900., 200., dist));

    let meadow = mix(vec3f(.105, .150, .042), vec3f(.205, .205, .080), rise(.35, .68, n1.r + (n2.r - .5) * .5));
    photo = meadow * (.72 + .32 * n3.g + .26 * n4.g);
    rough = .92;

    var sown = vec3f(.42, .35, .055);
    if crop < .28 {
        sown = vec3f(.34, .285, .115);
    } else if crop < .52 {
        sown = vec3f(.115, .175, .045);
    } else if crop < .72 {
        sown = vec3f(.175, .215, .065);
    } else if crop < .88 {
        sown = vec3f(.20, .145, .092);
    }
    sown *= .86 + .28 * rise(.3, .7, fract(row / 7.)) * rise(2600., 700., dist) + .1 * n3.g;
    let hedge = max(1. - rise(.006, .016, min(f.x, 1. - f.x)), 1. - rise(.01, .028, min(f.y, 1. - f.y)));
    sown = mix(sown, vec3f(.055, .085, .028), hedge * .85);
    photo = mix(photo, sown, rise(.35, .6, fields));

    let wood = rise(.28, .55, woods + (n3.r - .5) * .35);
    let leaves = mix(vec3f(.052, .092, .030), vec3f(.030, .064, .034), frame.relief.z);
    photo = mix(photo, leaves * (.45 + 1.15 * n3.g * (.6 + .8 * n4.g)), wood);
    normal = normalize(normal + vec3f(n3.r - .5, 0., n4.b - .5) * 1.5 * wood * rise(3200., 900., dist));
    open_sky = mix(1., .55 + .8 * n3.g, wood);

    // bare rock on steep slopes, in beds with cracks
    let bare = rise(.20 + frame.relief.w, .34 + frame.relief.w, steep + (n2.g - .5) * .16 + (n3.g - .5) * .10);
    let chips = noise(vec3f(spot.x / 70., y / 34., spot.z / 70.)).rgb;
    let bed = y / 17. + (n2.r - .5) * 6. + (chips.r - .5) * 1.5;
    let near = rise(2600., 900., dist);
    let seam = mix(1., .58 + .42 * rise(0., .17, fract(bed)), near);
    let cracks = noise(vec3f(spot.x / 27., y / 190., spot.z / 27.)).g;
    let crack = mix(1., .66 + .46 * rise(.36, .60, cracks), near);
    let grey = rise(.24, .76, chips.g * .62 + hash(vec2f(floor(bed), 5.)) * .38);
    var rock = mix(vec3f(.150, .138, .126), vec3f(.405, .375, .335), grey) * (.75 + .5 * n4.g) * seam * crack;
    rock = mix(rock, vec3f(.30, .235, .165), shore.y * rise(40., 5., y) * .5);
    photo = mix(photo, rock, bare);
    normal = normalize(normal + (chips - .5) * vec3f(1., .5, 1.) * bare * 1.1);

    let sand = mix(vec3f(.60, .505, .345), vec3f(.33, .265, .175), rise(9., 3., shore.x));
    photo = mix(photo, sand * (.9 + .2 * n4.g), beach);
    let high = y + (n2.r - .5) * 300. + (n3.g - .5) * 60. - rise(.26, .55, steep) * 260.;
    let snow = rise(frame.relief.y - 50., frame.relief.y + 60., high);
    photo = mix(photo, vec3f(.80, .835, .885), snow);
    rough = mix(rough, .55, snow);
    open_sky = mix(open_sky, 1., snow);
}

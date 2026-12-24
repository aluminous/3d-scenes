// Concrete as it comes out of its mold: boards, ridges, joints, the holes of the ties, and places where the mix went wrong.
// What the weather makes of it is in stains.wgsl.

/// A face of concrete, before looking closer.
struct Face {
    kind: u32,          // M_CAST to M_SOFFIT
    wall: bool,
    top: bool,          // faces the sky
    soffit: bool,       // boards seen from below
    indoors: bool,
    worn: f32,          // 0 to 1
    age: f32,           // 0.1 to 0.72
    shift: f32,         // moves the noise, so that no two buildings share it
}

fn face_at(kind: u32, p: Place) -> Face {
    let worn = fract(p.tone * 13.7);
    let upward = p.normal.y;
    let age = 0.10 + 0.62 * worn * worn;
    return Face(kind, abs(upward) < 0.6, upward >= 0.6, kind == M_SOFFIT, has(p, FLAG_INSIDE), worn, age, p.tone * 97.0);
}

/// A piece of wall between two joints.
struct Panel {
    id: vec2f,          // which one, where a pattern of panels runs on
    at: vec2f,          // meters from its lower left corner
    size: vec2f,
    edge: vec2f,        // meters to the nearest joint at the side, and to the nearest one above or below; 9 for none
    joint: f32,         // half the width of a joint
    key: vec2f,         // where its random values are found
    a: vec4f,           // eight of them
    b: vec4f,
    shown: f32,         // panels too small to be told apart fade into each other
}

fn panel_at(p: Place, face: Face) -> Panel {
    var at = p.uv;
    var size = p.size;
    var id = vec2f(0.0);
    if size.x < 0.0 {
        size = -size;
        id.y = floor(at.y / size.y);
        if has(p, FLAG_STAGGER) && wrap(id.y, 2.0) > 0.5 {
            at.x += size.x * 0.5;
        }
        id.x = floor(at.x / size.x);
        at -= id * size;
    }
    var edge = min(at, size - at);
    if has(p, FLAG_SOLID_SIDES) {
        edge.x = 9.0;
    }
    if has(p, FLAG_SOLID_LEVELS) {
        edge.y = 9.0;
    }
    let joint = select(mix(0.007, 0.017, fract(p.tone * 17.3)), 0.006, face.soffit);
    let key = id * vec2f(61.0, 37.0) + vec2f(p.seed * 3.0, p.seed * 11.0);
    let shown = detail(min(size.x, size.y), p.pixel);
    return Panel(id, at, size, edge, joint, key, random(key), random(key + vec2f(131.0, 73.0)), shown);
}

/// On walls the two wide fields are drawn out downward, the way water runs.
fn concrete_fields(p: Place, face: Face) -> Fields {
    let small = fading_noise(mat2x2f(0.8, -0.6, 0.6, 0.8) * p.at / 1.7 + face.shift * 0.7, 1.7, p.pixel);
    var middle: vec4f;
    var wide: vec4f;
    if face.wall {
        let bend = vec2f(0.30, 0.11);
        middle = noise(p.at / vec2f(3.7, 13.0) + (small.xy - 0.5) * bend + face.shift);
        wide = noise(p.at / vec2f(13.0, 43.0) + (middle.xy - 0.5) * bend + face.shift * 0.3);
    } else {
        middle = noise(mat2x2f(0.97, 0.24, -0.24, 0.97) * p.at / 5.3 + (small.xy - 0.5) * 0.28 + face.shift);
        wide = noise(mat2x2f(0.91, -0.42, 0.42, 0.91) * p.at / 19.0 + (middle.xy - 0.5) * 0.28 + face.shift * 0.3);
    }
    let places = shuffle(p.at, wide, middle, small, 3.0);
    return Fields(wide, middle, small, dirt_at(p, places, 0.25, 0.5), places);
}

/// Every building was mixed from other sand and cement: gray to yellowish, some of them reddish, a few dark.
fn concrete_mix(tone: f32) -> vec3f {
    let sand = fract(tone * 7.31);
    let dark = fract(tone * 3.7);
    let gray = mix(vec3f(0.555, 0.560, 0.545), vec3f(0.600, 0.545, 0.465), sand);
    let tinted = mix(gray, vec3f(0.560, 0.475, 0.400), step(0.42, sand) * step(sand, 0.60));
    return mix(tinted, vec3f(0.375, 0.372, 0.370), ease(0.86, 0.90, dark));
}

/// Concrete of every kind.
fn concrete(kind: u32, p: Place) -> Surface {
    let face = face_at(kind, p);
    let panel = panel_at(p, face);
    let f = concrete_fields(p, face);

    // no two panels have quite the same color
    var color = concrete_mix(p.tone);
    if face.soffit && !face.indoors {
        color = vec3f(0.375, 0.270, 0.195);
    }
    color *= 1.0 + (panel.a.x - 0.5) * 0.20 * panel.shown;
    color *= 1.0 + (panel.a.z - 0.5) * vec3f(0.08, 0.0, -0.09) * panel.shown;
    color *= (0.90 + 0.20 * f.wide.x) * (0.91 + 0.18 * f.middle.x) * (0.93 + 0.14 * f.small.x);
    var s = plain_surface(color);

    if kind == M_CAST || kind == M_RIB {
        if p.pixel < 0.5 {
            smooth_face(&s, p, f);
        }
    } else if p.pixel < 0.33 {
        boards(&s, p, face, panel);
    }
    if kind == M_RIB {
        ridges(&s, p, f);
    }
    var above_stop = 1e3;
    if face.wall && !face.soffit && kind != M_RIB && panel.b.y < 0.34 && panel.size.y > 2.0 && panel.size.x > 1.6 {
        above_stop = stop_in_the_pour(&s, p, panel, f);
    }
    var bare = 0.0;
    if p.pixel < 0.12 && !face.soffit {
        bare = bare_stones(&s, p, face, panel, f);
    }
    joints(&s, p, panel, f);
    var trail = 0.0;
    if face.wall && kind < M_RIB && p.pixel < 0.072 && panel.size.x > 1.7 && panel.size.y > 1.7 {
        trail = tie_holes(&s, p, panel, f);
    }
    var soot = 0.0;
    if !face.indoors {
        soot = weather(&s, p, face, panel, f, above_stop, trail);
    }
    s.color *= 1.0 - 0.35 * ease(0.3, 0.9, f.dirt.spots) * detail(0.06, p.pixel) * step(f.small.y, 0.55);
    s.roughness = mix(0.90, 0.80, soot) - 0.05 * f.dirt.cloud + 0.06 * bare - select(0.0, 0.10, face.indoors);
    return s;
}

/// What smooth formwork leaves: sand, a trace of grain, pores.
fn smooth_face(s: ptr<function, Surface>, p: Place, f: Fields) {
    let sand = shuffled(cast_face, 3.0, p, f.shuffle);
    (*s).slope += (sand.xy - 0.5) * 1.1;
    (*s).color *= 0.44 + 1.05 * sand.b;
    (*s).pores *= 1.0 - 0.55 * sand.a;
}

// ---- boards

/// One board of the formwork, among others side by side.
struct Board {
    k: f32,             // counts them from the left
    left: f32,          // where it begins and ends, in boards of average width
    right: f32,
}

/// Where the board number k begins. No two are equally wide.
fn board_edge(k: f32, count: f32, key: f32) -> f32 {
    if k < 0.5 || k > count - 0.5 {
        return k;
    }
    return k + (rand1(k * 1.37 + key) - 0.5) * 0.38;
}

fn board_at(x: f32, count: f32, key: f32) -> Board {
    let k = clamp(floor(x), 0.0, count - 1.0);
    let left = board_edge(k, count, key);
    let right = board_edge(k + 1.0, count, key);
    if x < left && k > 0.5 {
        return Board(k - 1.0, board_edge(k - 1.0, count, key), left);
    }
    if x >= right && k < count - 1.5 {
        return Board(k + 1.0, right, board_edge(k + 2.0, count, key));
    }
    return Board(k, left, right);
}

/// The print of the boards, laid one at a time: each is another plank in another place, and stood out more or less than the next.
/// In here x runs across the boards and y along them.
fn boards(s: ptr<function, Surface>, p: Place, face: Face, panel: Panel) {
    let upright = face.kind == M_BOARD;
    let at = select(panel.at.yx, panel.at, upright);
    let size = select(panel.size.yx, panel.size, upright);
    let dx = select(p.uv_dx.yx, p.uv_dx, upright);
    let dy = select(p.uv_dy.yx, p.uv_dy, upright);
    let pixel = vec2f(length(vec2f(dx.x, dy.x)), length(vec2f(dx.y, dy.y))) + 1e-5;
    let usual_width = select(mix(0.10, 0.155, panel.b.x), 0.165, face.soffit);
    let relief = select(1.0, 1.2, face.soffit);

    let key = floor(panel.a.x * 199.0) + p.seed + panel.id.x * 5.0;
    let count = max(1.0, floor(size.x / usual_width + 0.5));
    let average = size.x / count;
    let x = at.x / average;
    let board = board_at(x, count, key);
    let k = board.k;
    let width = (board.right - board.left) * average;
    let across = (x - board.left) / (board.right - board.left);
    let from_left = (x - board.left) * average;
    let from_right = (board.right - x) * average;
    let from_edge = min(from_left, from_right);

    // a row is made of several, one after the other
    let place = vec2f(floor(key), floor(key * 1.7) + 7.0);
    let row = random(place + vec2f(k * 3.0, k));
    let long = select(3.4, size.y * 2.0, size.y < 4.2);
    let y = at.y + row.w * long;
    let j = floor(y / long);
    let from_end = min(y - j * long, (j + 1.0) * long - y);
    let plank = random(place + vec2f(k * 3.0 + j * 31.0, k + j * 7.0 + 91.0));

    let turned = vec2f(select(1.0, -1.0, fract(plank.x * 9.0) < 0.5), select(1.0, -1.0, fract(plank.x * 23.0) < 0.5));
    let on_plank = vec2f(select(across, 1.0 - across, turned.x < 0.0), at.y * turned.y / 3.0 + plank.z * 7.0);
    let scale = turned / vec2f(width, 3.0) * 0.75;
    let wood = textureSampleGrad(planks, along_plank, on_plank, i32(plank.x * 15.99), dx * scale, dy * scale);

    var slope = (wood.xy - 0.5) * 1.2 * turned * relief;
    let ledge = max(pixel.x, 0.007);
    if from_edge < ledge {
        // up or down to the board beside it
        let to_left = from_left < from_right;
        let beside = random(place + select(vec2f(3.0, 1.0), vec2f(-3.0, -1.0), to_left) + vec2f(k * 3.0, k)).y;
        let height = select(beside - row.y, row.y - beside, to_left) * 0.0075;
        slope.x += height / ledge * (1.0 - ease(ledge * 0.4, ledge, from_edge)) * relief;
    }
    (*s).slope += select(slope.yx, slope, upright);

    // between some of them the slurry ran out and left a dark line
    let gap = max(line(from_edge, 0.0045, pixel.x), line(from_end, 0.002, pixel.y) * 0.6);
    let leaked = plank.z * plank.z;
    (*s).pores *= (1.0 - 0.45 * gap * (0.15 + leaked)) * (1.0 - 0.6 * wood.a);
    var shade = (0.40 + 1.2 * wood.b) * (1.0 + (plank.y - 0.5) * 0.36 * detail(width, pixel.x));
    shade *= 1.0 - gap * (0.10 + 0.55 * leaked);
    (*s).color *= mix(1.0, shade, detail(0.42, p.pixel));
}

// ---- ridges, joints and holes

/// Upright ridges, hammered back until the stones show.
fn ridges(s: ptr<function, Surface>, p: Place, f: Fields) {
    let pitch = mix(0.095, 0.175, fract(p.tone * 5.9));
    let x = p.uv.x / pitch;
    let i = floor(x);
    let across = x - i;
    let shown = detail(pitch, p.footprint.x);
    let r = fading_noise(vec2f(i * 7.31 + p.seed, p.at.y / 0.13 + i * 3.7), 0.13, p.footprint.y);
    let ragged = (f.dirt.cloud - 0.5) * 0.35;
    let broken = ease(0.52, 0.80, r.x * 0.7 + f.dirt.cloud * 0.45);
    let begins = ease(0.06, 0.26, across + (r.z - 0.5) * 0.20 + ragged);
    let ends = ease(0.76, 0.96, across + (r.w - 0.5) * 0.20 - ragged);
    let ridge = begins - ends;

    let flanks = step(across, 0.26) * step(0.05, across) - step(0.74, across) * step(across, 0.95);
    (*s).slope.x += flanks * 1.15 * (0.7 + 0.3 * r.y) * (1.0 - 0.6 * broken) * shown;
    if p.pixel < 0.05 {
        let at = (p.at + vec2f(0.0, i * 0.37)) / 0.55 + rand22(vec2f(i, p.seed));
        let stones = textureSampleGrad(stone, grain, at, p.at_dx / 0.55, p.at_dy / 0.55);
        (*s).slope += (stones.xy - 0.5) * 3.2 * ridge * 0.45 * detail(0.05, p.pixel);
        (*s).color *= mix(1.0, 0.72 + 0.56 * stones.b, ridge * 0.75);
    }
    let shade = mix(0.46, 1.0 - 0.24 * broken + 0.14 * (r.z - 0.5), ridge);
    (*s).color *= mix(0.74, shade, shown);
    (*s).pores *= mix(0.75, mix(0.35, 1.0, ridge), shown);
}

/// The ragged line where the work stopped for the day. What was poured before has a slightly different color.
/// Returns how many meters above that line a point lies.
fn stop_in_the_pour(s: ptr<function, Surface>, p: Place, panel: Panel, f: Fields) -> f32 {
    let height = (0.22 + 0.55 * panel.b.z) * panel.size.y;
    let above = panel.at.y - height - (f.small.y - 0.5) * 0.30 - (f.dirt.cloud - 0.5) * 0.07;
    let soft = p.footprint.y + 0.02;
    (*s).color *= 1.0 + (panel.b.w - 0.5) * 0.24 * ease(soft, -soft, above) * panel.shown;
    (*s).color *= 1.0 - 0.55 * line(abs(above), 0.007, p.footprint.y);
    return above;
}

/// Bare stones, at the foot of a wall where the mix did not settle, and where a corner broke off. Returns how much of them shows.
fn bare_stones(s: ptr<function, Surface>, p: Place, face: Face, panel: Panel, f: Fields) -> f32 {
    let cloud = f.dirt.cloud - 0.5;
    var bare = 0.0;
    if panel.b.w < 0.10 && face.wall && !face.indoors {
        bare = ease(0.0, 0.07, f.small.z * 0.75 + cloud * 0.85 - 0.42 - panel.at.y * 0.24);
    }
    let edge = min(panel.edge.x, panel.edge.y);
    let bite = bite_at(p, face, f, edge);
    let depth = bite - (edge - panel.joint) + cloud * 0.02;
    let bitten = step(0.002, bite);
    let broken = ease(-0.002, 0.004 + p.pixel * 0.6, depth) * bitten * step(panel.joint * 0.4, edge);
    let rim = ease(-0.012 - p.pixel, 0.0, depth) * (1.0 - broken) * bitten;
    bare = max(bare, broken);
    if bare > 0.01 {
        let stones = textureSampleGrad(stone, grain, p.at / 0.62 + f.shuffle.first, p.at_dx / 0.62, p.at_dy / 0.62);
        let color = mix(vec3f(0.62, 0.58, 0.52), vec3f(1.04, 1.0, 0.93), stones.b) * (0.62 + 0.5 * stones.a);
        (*s).color = mix((*s).color, concrete_mix(p.tone) * color, bare * 0.9);
        (*s).slope = mix((*s).slope, (stones.xy - 0.5) * 2.4 * detail(0.05, p.pixel), bare);
        (*s).pores *= 1.0 - 0.35 * bare * (1.0 - stones.a);
    } else {
        bare = 0.0;
    }
    (*s).color *= 1.0 - 0.3 * rim;
    return bare;
}

/// How many meters of the edge are broken off next to this point; 0 where that would not reach it anyway.
fn bite_at(p: Place, face: Face, f: Fields, edge: f32) -> f32 {
    let brittle = f.small.y * 0.5 - 0.80;
    if (brittle + 0.65) * 0.30 < edge - 0.04 - p.pixel {
        return 0.0;
    }
    return max(0.0, noise(p.at / 0.16 + face.shift).x * 0.65 + brittle) * 0.30;
}

/// Dark joints between the panels, whose edges are a little rounded.
fn joints(s: ptr<function, Surface>, p: Place, panel: Panel, f: Fields) {
    let ragged = panel.edge + (f.dirt.cloud - 0.5) * 0.012;
    let joint = max(line(ragged.x, panel.joint, p.footprint.x), line(ragged.y, panel.joint, p.footprint.y));
    (*s).color *= 1.0 - 0.80 * joint;
    (*s).pores *= 1.0 - 0.6 * joint;
    let end = panel.joint + 0.018 + p.footprint;
    let bevel = 1.0 - vec2f(ease(panel.joint, end.x, panel.edge.x), ease(panel.joint, end.y, panel.edge.y));
    (*s).slope -= side_of(panel.at, panel.size) * bevel * saturate(0.05 / p.footprint) * 0.5;
}

/// Holes of the ties that held the formwork together, some of them filled. Returns how much rust runs down from an open one.
fn tie_holes(s: ptr<function, Surface>, p: Place, panel: Panel, f: Fields) -> f32 {
    let spacing = vec2f(1.2, 1.1);
    let q = panel.at - panel.size * 0.5 + spacing * 0.5;
    let i = floor(q / spacing);
    let from_middle = q - (i + 0.5) * spacing;
    if max(abs(from_middle.x), from_middle.y) > 0.1 + p.pixel {
        return 0.0;
    }
    let r = random(panel.key + i * vec2f(7.0, 3.0) + vec2f(17.0, 5.0));
    let o = from_middle - (r.xy - 0.5) * 0.03;
    let away = length(o);
    let radius = 0.026 + 0.006 * r.z;
    let shown = detail(0.09, p.pixel);
    let hole = (1.0 - ease(radius - p.pixel * 0.4, radius + p.pixel * 0.6, away)) * shown;
    let filled = r.w < 0.42;
    (*s).color *= mix(1.0, select(0.13, 1.02 + 0.35 * r.z, filled), hole);
    (*s).pores *= 1.0 - select(0.7, 0.15, filled) * hole;
    let ring = 1.0 - ease(0.0, 0.009 + p.pixel, abs(away - radius - 0.004));
    (*s).color *= 1.0 - 0.35 * shown * ring * min(1.0, 0.01 / p.pixel);
    if filled || r.y <= 0.80 {
        return 0.0;
    }
    let beside = abs(o.x + (f.dirt.dashes - 0.5) * 0.03) + max(0.0, o.y) * 3.0;
    let trail = 1.0 - ease(0.0, 0.035 + 0.03 * r.x, beside);
    return shown * trail * ease(-(0.35 + 0.6 * r.x), -0.02, o.y) * step(o.y, 0.01);
}

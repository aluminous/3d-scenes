// Trees, bushes, grass and flowers: leaves cut out of the nine sheets of bake_leaves.wgsl, and the bark they hang on.

// The sheets. A plant takes its colors from the sheet it is made of.
const PLANE_LEAVES = 0;
const BIRCH_LEAVES = 1;     // and any other small ones
const NEEDLES = 2;
const FERN = 3;
const BLOSSOM = 4;
const IVY = 5;
const PLUMES = 6;
const BLADE = 7;
const FLOWERS = 8;

/// The dark and the light green of a plant.
struct Greens {
    dark: vec3f,
    light: vec3f,
}

fn greens(plant: i32) -> Greens {
    switch plant {
        case BIRCH_LEAVES: { return Greens(vec3f(0.070, 0.125, 0.026), vec3f(0.190, 0.255, 0.060)); }
        case NEEDLES: { return Greens(vec3f(0.020, 0.052, 0.028), vec3f(0.075, 0.125, 0.062)); }
        case FERN: { return Greens(vec3f(0.035, 0.105, 0.022), vec3f(0.130, 0.240, 0.055)); }
        case IVY: { return Greens(vec3f(0.030, 0.078, 0.022), vec3f(0.110, 0.180, 0.048)); }
        case PLUMES: { return Greens(vec3f(0.080, 0.120, 0.034), vec3f(0.270, 0.280, 0.105)); }
        case BLADE: { return Greens(vec3f(0.024, 0.068, 0.022), vec3f(0.100, 0.175, 0.052)); }
        case FLOWERS: { return Greens(vec3f(0.045, 0.100, 0.022), vec3f(0.130, 0.200, 0.050)); }
        default: { return Greens(vec3f(0.060, 0.115, 0.022), vec3f(0.145, 0.215, 0.045)); }
    }
}

/// Every second twig shows its sheet in the mirror. Fern, ivy, grass and flowers stay as they are.
fn mirrored(uv: vec2f, sheet: i32, part: u32) -> vec2f {
    if (sheet <= NEEDLES || sheet == BLOSSOM) && (part & 1u) == 1u {
        return vec2f(1.0 - uv.x, uv.y);
    }
    return uv;
}

/// From which value on the cut-out counts as a leaf. In the smaller versions of a sheet its leaves melt together, and this keeps
/// the share of covered pixels the same at every size.
fn leaf_begins(sheet: i32, pixel: f32) -> f32 {
    let halvings = log2(max(1.0, pixel * 1.41 * 512.0));
    if sheet == NEEDLES || sheet == FERN {
        return mix(0.5, 0.6, saturate(halvings * 0.5));
    }
    return 0.5 - 0.02 * max(0.0, halvings - 3.0);
}

/// Petals in one of six colors, yellow at the heart.
fn petals(light: f32, pick: f32) -> vec3f {
    var color: vec3f;
    switch i32(pick * 6.0) {
        case 0: { color = vec3f(0.72, 0.08, 0.03); }    // red
        case 1: { color = vec3f(0.82, 0.46, 0.03); }    // orange
        case 2: { color = vec3f(0.72, 0.70, 0.64); }    // white
        case 3: { color = vec3f(0.30, 0.10, 0.42); }    // violet
        case 4: { color = vec3f(0.70, 0.20, 0.32); }    // pink
        default: { color = vec3f(0.80, 0.62, 0.06); }   // yellow
    }
    color *= 0.45 + 0.75 * light;
    return mix(vec3f(0.30, 0.20, 0.03), color, ease(0.20, 0.32, light));
}

/// Whatever a sheet shows besides leaves: petals, plumes, or fine brown twigs.
fn blossom_color(plant: i32, light: f32, tree: f32, twig: f32, seed: f32) -> vec3f {
    switch plant {
        case BLOSSOM: { return mix(vec3f(0.70, 0.30, 0.40), vec3f(0.90, 0.72, 0.75), light * 0.75 + 0.25 * tree); }
        case PLUMES: { return mix(vec3f(0.38, 0.27, 0.17), vec3f(0.60, 0.49, 0.34), light); }
        case FLOWERS: { return petals(light, fract(seed * 3.7 + floor(twig * 2.99) * 0.21)); }
        default: { return vec3f(0.05, 0.03, 0.02); }
    }
}

/// How the light changes from one clump of leaves to the next, on the twigs and on whole boughs: two numbers around 0.
fn clumps(p: Spot) -> vec2f {
    let spot = p.uv + rand22(vec2f(f32(p.part), 7.0)) * 9.0;
    let twigs = fading_noise(spot / 0.11, 0.11, p.pixel) * 0.65 + fading_noise(spot.yx / 0.05, 0.05, p.pixel) * 0.35;
    let across = p.world.xz + p.world.y * vec2f(0.62, -0.71);
    let boughs = fading_noise(across / 0.45, 0.45, p.distance * 2.0 / (frame.zoom * frame.size.y));
    return twigs.xy - 0.5 + (boughs.xy - 0.5) * 0.7;
}

/// Deep inside a bush or a hedge: more leaves in the shade of those in front, two layers of them on the dark.
fn inner_leaves(s: ptr<function, Surface>, p: Spot) {
    let first = p.uv / 0.34 + 0.21;
    let second = p.uv.yx / 0.29;
    let front = textureSampleGrad(leaves, cut_out, fract(first), BIRCH_LEAVES, p.uv_dx / 0.34, p.uv_dy / 0.34);
    let back = textureSampleGrad(leaves, cut_out, fract(second), BIRCH_LEAVES, p.uv_dx.yx / 0.29, p.uv_dy.yx / 0.29);
    let far = ease(0.008, 0.05, p.pixel); // from there on single leaves run together
    var color = vec3f(0.020, 0.036, 0.011);
    color = mix(color, vec3f(0.036, 0.070, 0.016) * (0.5 + back.r), mix(ease(0.35, 0.65, back.a), 0.3, far));
    color = mix(color, vec3f(0.056, 0.105, 0.022) * (0.5 + front.r), mix(ease(0.35, 0.65, front.a), 0.3, far));
    (*s).color = color;
    (*s).roughness = 0.8;
    let sideways = normalize(cross(vec3f(0.02, 1.0, 0.03), (*s).normal));
    (*s).normal = normalize((*s).normal + sideways * (front.b - 0.5) * front.a);
}

/// Leaves. `size.x` is the sheet they are cut out of. Below 0 a face is the dark inside of a bush. From 16 up a tree is so far
/// away that it is made of large pictures of smaller leaves; then the plant whose colors it keeps is in there too.
fn foliage(s: ptr<function, Surface>, p: Spot) {
    (*s).kind = LEAF;
    if p.size.x < 0.0 {
        inner_leaves(s, p);
        return;
    }
    let sheet = i32(wrap(p.size.x, 16.0) + 0.5);
    let plant = select(sheet, i32(p.size.x / 16.0 + 0.01) - 1, p.size.x > 15.5);
    let leaf = textureSampleGrad(leaves, cut_out, mirrored(p.uv, sheet, p.part), sheet, p.uv_dx, p.uv_dy);
    if leaf.a < leaf_begins(sheet, p.pixel) {
        discard;
        return;
    }
    // From afar the leaves of a sheet melt into one color, but one still sees clumps of them, some in the light and some not
    let far = ease(1.0, 4.0, log2(max(1.0, p.pixel * 512.0))) * select(1.0, 0.5, sheet == BLOSSOM);
    var clump = vec2f(0.0);
    if far > 0.0 {
        clump = clumps(p) * far;
    }
    let light = saturate(leaf.r + clump.x * 1.5);
    let petal = leaf.g;

    // no two trees have the same green, nor two twigs of one, and here and there a plane tree has turned yellow
    let tree = rand1(p.seed * 17.3 + 3.0);
    let twig = rand1(f32(p.part) * 0.713 + p.seed * 9.0);
    let patches = noise(p.world.xz / 3.0 + p.world.y / 5.0);
    var green = greens(plant);
    if plant == PLANE_LEAVES && tree > 0.90 {
        green = Greens(vec3f(0.150, 0.130, 0.022), vec3f(0.42, 0.31, 0.050));
    }
    green.dark *= mix(vec3f(0.80, 0.90, 0.95), vec3f(1.18, 1.06, 0.85), tree);
    green.light *= mix(vec3f(0.80, 0.92, 1.05), vec3f(1.20, 1.05, 0.80), tree);
    var color = mix(green.dark, green.light, saturate(light * 0.75 + 0.30 * twig + 0.25 * (patches.x - 0.5)));
    color *= (0.78 + 0.44 * patches.y) * (1.0 + 1.2 * clump.x);
    color = mix(color, vec3f(0.075, 0.058, 0.038), 1.0 - ease(0.07, 0.17, leaf.r + petal)); // the darkest parts are wood
    if petal > 0.02 {
        color = mix(color, blossom_color(plant, light, tree, twig, p.seed), ease(0.30, 0.62, petal));
    }
    (*s).color = color;
    (*s).roughness = 0.62;
    (*s).pores *= mix(0.65, 1.0, light);

    // each half of a leaf leans its own way, and the light ones look up
    let sideways = normalize(cross(vec3f(0.02, 1.0, 0.03), (*s).normal));
    let lean = leaf.b - 0.5 + clump.y * 1.6;
    (*s).normal = normalize((*s).normal + sideways * lean * 1.1 + vec3f(0.0, (light - 0.5) * 0.5, 0.0));
}

// ---- bark

/// Large flakes have come off a plane tree and show pale young bark below.
fn plane_bark(coarse: vec4f, fine: vec4f) -> vec3f {
    let young = mix(vec3f(0.30, 0.285, 0.215), vec3f(0.205, 0.215, 0.130), fine.y);
    return mix(vec3f(0.155, 0.140, 0.105), young, ease(0.46, 0.54, coarse.x * 0.6 + fine.x * 0.4));
}

/// White with short black dashes across, and dark at the foot.
fn birch_bark(p: Spot, coarse: vec4f) -> vec3f {
    let height = p.model.y;
    let dashes = noise(vec2f(p.uv.x / 0.09 + p.seed * 9.0, p.uv.y / 0.017)).x;
    let black = ease(0.62, 0.72, dashes * 0.6 + coarse.x * 0.4) * (0.5 + 0.5 * ease(0.9, 0.0, height * 0.3));
    let foot = 0.55 * ease(1.2, 0.0, height) * coarse.y;
    return mix(vec3f(0.60, 0.585, 0.55), vec3f(0.040, 0.036, 0.034), black + foot);
}

/// Dark furrows between plates that are gray below and red higher up.
fn pine_bark(p: Spot, coarse: vec4f, strokes: f32) -> vec3f {
    let plates = mix(vec3f(0.150, 0.120, 0.095), vec3f(0.33, 0.155, 0.070), ease(3.0, 8.0, p.model.y));
    return mix(vec3f(0.050, 0.038, 0.030), plates, ease(0.35, 0.65, strokes * 0.5 + coarse.x * 0.5));
}

/// The stem and the boughs of a tree. The part says of which sort it is: 0 a plane, 1 a birch, 2 a pine, 3 any other.
fn bark(s: ptr<function, Surface>, p: Spot) {
    let coarse = noise(p.uv / vec2f(0.11, 0.17) + p.seed * 31.0);
    let fine = noise(p.uv / vec2f(0.035, 0.055) + coarse.xy * 1.5);
    if p.part == 0u {
        (*s).color = plane_bark(coarse, fine);
    } else if p.part == 1u {
        (*s).color = birch_bark(p, coarse);
    } else {
        let strokes = textureSampleLevel(grunge, grain, p.uv * vec2f(1.6, 0.5) + p.seed, saturate(p.pixel * 200.0) * 5.0).g;
        if p.part == 2u {
            (*s).color = pine_bark(p, coarse, strokes);
        } else {
            let ridges = ease(0.3, 0.7, strokes * 0.5 + fine.x * 0.5);
            (*s).color = mix(vec3f(0.055, 0.043, 0.034), vec3f(0.135, 0.110, 0.088), ridges);
        }
    }
    (*s).roughness = 0.9;
    (*s).pores = 0.8 + 0.2 * fine.x;
    let sideways = normalize(cross(vec3f(0.0, 1.0, 0.0), (*s).normal) + 1e-4);
    (*s).normal = normalize((*s).normal + (sideways * (fine.z - 0.5) + vec3f(0.0, fine.w - 0.5, 0.0)) * 0.6);
}

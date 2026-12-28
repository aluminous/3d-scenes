// People as rays meet them. The trees that rays look through know nothing of bones, so everybody nearby is posed in every frame:
// where their triangles are goes into one list, and what each of these looks like into another.

/// Up to 64 triangles of somebody, or of something they carry.
struct Part {
    somebody: u32,          // their number in the list of instances
    triangles: u32,         // how many
    first_index: u32,       // of its mesh
    first_corner: u32,
    to: u32,                // the number of its first triangle among those of all people
}

@group(1) @binding(40) var<storage, read> parts: array<Part>;
@group(1) @binding(41) var<storage, read> net_corners: array<u32>;      // ten for each, see body::Vertex
@group(1) @binding(42) var<storage, read> net_triangles: array<u32>;
@group(1) @binding(43) var<storage, read> instances: array<vec4f>;      // five for each
@group(1) @binding(44) var<storage, read_write> posed_places: array<f32>;   // nine for each triangle
@group(1) @binding(45) var<storage, read_write> posed_sides: array<Side>;

/// The same corner that the vertex shader gets.
fn corner_of(number: u32, somebody: u32) -> Corner {
    let at = number * 10u;
    let it = somebody * 5u;
    var c: Corner;
    c.position = bitcast<vec3f>(vec3u(net_corners[at], net_corners[at + 1u], net_corners[at + 2u]));
    c.normal = unpack4x8snorm(net_corners[at + 3u]);
    c.uv_size = bitcast<vec4f>(vec4u(net_corners[at + 4u], net_corners[at + 5u], net_corners[at + 6u], net_corners[at + 7u]));
    c.what = unpack4xU8(net_corners[at + 8u]);
    c.more = unpack4xU8(net_corners[at + 9u]);
    c.place = instances[it];
    c.shape = instances[it + 1u];
    c.light = instances[it + 2u];
    c.moved = instances[it + 3u];
    c.extra = instances[it + 4u];
    return c;
}

/// Whether all of this is below 4, and a number at all. Asked of the bits, as compilers may take for granted that there is no
/// infinity.
fn is_small(v: vec3f) -> bool {
    return all((bitcast<vec3u>(v) & vec3u(0x7fffffffu)) < vec3u(bitcast<u32>(4.0)));
}

/// Where a corner is. On an Adreno 830 some come out infinitely far away, and a tree with these in it is met by every ray. They go
/// to where they would be if their owner stood still. MENDED: from the program.
fn place_for_rays(c: Corner, moment: Moment) -> Placed {
    let at = place_folk(c, moment);
    if !MENDED || is_small(at.position - c.place.xyz) {
        return at;
    }
    let still = sized_and_turned(Placed(c.position, c.normal.xyz), c, 0.0);
    return Placed(still.position + c.place.xyz, still.normal);
}

/// The color of a part of a figure: the same choice as in `folk_paint`.
fn color_of_part(part: u32, p: Spot, who: Person) -> vec3f {
    var s = Surface(vec3f(0.4), vec3f(0.0), vec3f(0.0, 1.0, 0.0), 0.85, PLAIN, 1.0);
    switch part {
        case SKIN: { skin(&s, p, who); }
        case HAIR: { _ = hair(&s, p, who); }
        case TOP: { _ = top(&s, p, who); }
        case LEGS: { _ = legwear(&s, p, who); }
        case SHOES: { _ = shoes(&s, p, who); }
        case BAG: { _ = bag(&s, p, who); }
        case EXTRA: { _ = extra(&s, p, who); }
        case WORN_BELOW: { _ = worn_below(&s, p, who); }
        default: { hard_thing(&s, p, who); }
    }
    return s.color;
}

/// Where both bones of a corner would take it, a share of each. As `posed`, in other words.
fn posed_in_a_loop(c: Corner, at: Moment) -> Placed {
    let bones = array<u32, 2>(c.more.x, c.more.y);
    let share = f32(select(0u, c.more.z, c.more.z > 1u)) / 255.0;
    var shares = array<f32, 2>(1.0 - share, share);
    var sum = Placed(vec3f(0.0), vec3f(0.0));
    for (var k = 0u; k < 2u; k++) {
        if shares[k] > 0.0 {
            let one = carried(c, bones[k], at);
            sum.position += one.position * shares[k];
            sum.normal += one.normal * shares[k];
        }
    }
    return sum;
}

fn posed_by_both(c: Corner, at: Moment) -> Placed {
    let first = carried(c, c.more.x, at);
    let second = carried(c, c.more.y, at);
    let share = f32(c.more.z) / 255.0;
    return Placed(first.position * (1.0 - share) + second.position * share, first.normal * (1.0 - share) + second.normal * share);
}

/// The number of a corner of a triangle.
fn number_of(part: Part, i: u32, k: u32) -> u32 {
    return part.first_corner + net_triangles[part.first_index + i * 3u + k];
}

fn put_place(to: u32, k: u32, place: vec3f) {
    let at = to * 9u + k * 3u;
    posed_places[at] = place.x;
    posed_places[at + 1u] = place.y;
    posed_places[at + 2u] = place.z;
}

/// Writes down what a triangle looks like in its middle, as the fragment shader would see it. `ray`: from the camera to there.
/// `facing`: which way it faces, and how open to the sky it is.
fn paint_side(part: Part, i: u32, ray: vec3f, facing: vec4f) {
    // the first corner says what is the same all over it
    var middle: Folk;
    middle.ray = ray;
    for (var k = 0u; k < 3u; k++) {
        let c = corner_of(number_of(part, i, k), part.somebody);
        middle.model += c.position / 3.0;
        middle.uv += vec3f(c.uv_size.xy, f32(c.what.z) / 2550.0 - 0.05) / 3.0;
        if k == 0u {
            middle.what = vec3u(c.what.y, c.what.w, u32(c.uv_size.z + 0.5));
            middle.light = c.light.xyz;
            middle.about = vec4f(c.shape.y, c.shape.x, moment_now(c).clock, c.extra.w);
        }
    }

    let p = spot_at(middle, vec3f(0.06, 0.0, 0.0), vec3f(0.0, 0.06, 0.0));
    let color = sqrt(saturate(color_of_part(middle.what.x, p, person_with(p.seed))));
    let inside = select(0u, SIDE_INSIDE, middle.light.x >= 0.0);
    let light = sqrt(saturate(vec2f(middle.light.x, middle.light.y / SIDE_LAMPS)));
    var side: Side;
    side.facing = pack4x8snorm(vec4f(normalize(facing.xyz + 1e-5), facing.w));
    side.color = pack4x8unorm(vec4f(color, 0.0)) | (37u << 24u); // `M::Body` in builder.rs
    side.about = pack4x8unorm(vec4f(0.0, 0.0, light)) | (inside << 8u);
    posed_sides[part.to + i] = side;
}

/// All at once.
@compute @workgroup_size(64)
fn pose_for_rays(@builtin(workgroup_id) job: vec3u, @builtin(local_invocation_index) i: u32) {
    let part = parts[job.x];
    if i >= part.triangles {
        return;
    }
    var facing = vec4f(0.0);
    var ray = vec3f(0.0);
    for (var k = 0u; k < 3u; k++) {
        let c = corner_of(number_of(part, i, k), part.somebody);
        let at = place_for_rays(c, moment_now(c));
        put_place(part.to + i, k, at.position);
        facing += vec4f(at.normal, c.normal.w) / 3.0;
        ray += at.position / 3.0;
    }
    paint_side(part, i, ray, facing);
}

/// The first of two steps: puts one corner of each triangle where it belongs. `job.y` says which. Until the second step its normal
/// is kept where the look of the triangle will be.
@compute @workgroup_size(64)
fn place_corners(@builtin(workgroup_id) job: vec3u, @builtin(local_invocation_index) i: u32) {
    let part = parts[job.x];
    if i >= part.triangles {
        return;
    }
    let to = part.to + i;
    let c = corner_of(number_of(part, i, job.y), part.somebody);
    let at = place_for_rays(c, moment_now(c));
    put_place(to, job.y, at.position);
    let normal = pack4x8snorm(vec4f(at.normal, c.normal.w));
    switch job.y {
        case 0u: { posed_sides[to].facing = normal; }
        case 1u: { posed_sides[to].color = normal; }
        default: { posed_sides[to].about = normal; }
    }
}

/// The second: the triangle gets its color.
@compute @workgroup_size(64)
fn paint_placed(@builtin(workgroup_id) job: vec3u, @builtin(local_invocation_index) i: u32) {
    let part = parts[job.x];
    if i >= part.triangles {
        return;
    }
    let to = part.to + i;
    let kept = vec3u(posed_sides[to].facing, posed_sides[to].color, posed_sides[to].about);
    let facing = (unpack4x8snorm(kept.x) + unpack4x8snorm(kept.y) + unpack4x8snorm(kept.z)) / 3.0;
    var ray = vec3f(0.0);
    for (var k = 0u; k < 3u; k++) {
        let at = to * 9u + k * 3u;
        ray += vec3f(posed_places[at], posed_places[at + 1u], posed_places[at + 2u]) / 3.0;
    }
    paint_side(part, i, ray, facing);
}

// What rays meet: the city itself with everything in it, where other shaders have to guess from the picture and from the map of
// heights. Only for graphics cards whose shaders can trace rays. What there is to meet is put together in render/rays.rs.

/// Something in the scene: a stretch of the city, a copy of a thing, or everybody nearby.
struct Member {
    first: u32,     // the number of its first face
    leaves: u32,    // and of the first one of its leaves, or EVERYBODY for people
    paint: u32,     // square root of the color of those parts that come in many, then which of its lights are on
    light: u32,     // indoors from the sky, below 0 outdoors, and from lamps
}

/// People are made of triangles, everything else of faces with four corners, which are two triangles each.
const EVERYBODY = 0xffffffffu;

@group(1) @binding(24) var scene: acceleration_structure;
@group(1) @binding(25) var<storage, read> sides: array<Side>;
@group(1) @binding(26) var<storage, read> members: array<Member>;
@group(1) @binding(27) var sheets: texture_2d_array<f32>;   // `leaves` of surface.wgsl

// What a ray looks for, `sort` in render/rays.rs.
const STREETS = 1u;
const THINGS = 2u;
const PEOPLE = 4u;
const TOWERS = 8u;              // on the skyline
const NEARBY = 7u;
const EVERYTHING = 15u;

/// Where a ray has ended.
struct Met {
    away: f32,          // how far that is, or -1 if there is nothing
    side: u32,          // which face it has met there, and what that belongs to
    member: u32,
    at: vec2f,          // where on the face, 0 to 1 across and up
    normal: vec3f,      // which way that faces. Always towards where the ray has come from
    within: bool,       // but then the ray has met it from inside
}

/// Where on a face something lies that is known from one of its two triangles: see `quads` in render/mod.rs.
fn place_on_face(triangle: u32, corners: vec2f) -> vec2f {
    return select(vec2f(corners.y, 1.0 - corners.x), vec2f(1.0 - corners.x, 1.0 - corners.x - corners.y), (triangle & 1u) == 0u);
}

/// Leaves are cut out of sheets. Is there one, or only air?
fn is_leaf(side: Side, at: vec2f) -> bool {
    let sheet = side.about & 0xffu;
    if sheet > 8u {
        return true; // the dark inside of a bush
    }
    return textureSampleLevel(sheets, clamped, mix(side.uv.xy, side.uv.zw, at), sheet, 2.0).a > 0.46;
}

/// The first thing that a ray meets. `sorts`: what it looks for. `way` has to be one long.
fn first_met(start: vec3f, way: vec3f, most: f32, sorts: u32) -> Met {
    var query: ray_query;
    rayQueryInitialize(&query, scene, RayDesc(RAY_FLAG_NONE, sorts, 0.0, most, start, way));
    while rayQueryProceed(&query) {
        let leaf = rayQueryGetCandidateIntersection(&query);
        let side = sides[members[leaf.instance_index].leaves + (leaf.primitive_index >> 1u)];
        if is_leaf(side, place_on_face(leaf.primitive_index, leaf.barycentrics)) {
            rayQueryConfirmIntersection(&query);
        }
    }

    let hit = rayQueryGetCommittedIntersection(&query);
    var met: Met;
    met.away = -1.0;
    if hit.kind == RAY_QUERY_INTERSECTION_NONE {
        return met;
    }
    let member = members[hit.instance_index];
    met.away = hit.t;
    met.member = hit.instance_index;
    if member.leaves == EVERYBODY {
        met.side = hit.primitive_index;
    } else {
        met.side = select(member.first, member.leaves, hit.geometry_index > 0u) + (hit.primitive_index >> 1u);
        met.at = place_on_face(hit.primitive_index, hit.barycentrics);
    }
    let facing = normalize(hit.object_to_world * vec4f(unpack4x8snorm(sides[met.side].facing).xyz, 0.0));
    met.within = dot(facing, way) > 0.0;
    met.normal = select(facing, -facing, met.within);
    return met;
}

/// Whether anything stands in the way.
fn is_blocked(start: vec3f, way: vec3f, most: f32, sorts: u32) -> bool {
    var query: ray_query;
    rayQueryInitialize(&query, scene, RayDesc(RAY_FLAG_TERMINATE_ON_FIRST_HIT, sorts, 0.0, most, start, way));
    while rayQueryProceed(&query) {
        let leaf = rayQueryGetCandidateIntersection(&query);
        let side = sides[members[leaf.instance_index].leaves + (leaf.primitive_index >> 1u)];
        if is_leaf(side, place_on_face(leaf.primitive_index, leaf.barycentrics)) {
            rayQueryConfirmIntersection(&query);
        }
    }
    return rayQueryGetCommittedIntersection(&query).kind != RAY_QUERY_INTERSECTION_NONE;
}

/// How far off a surface a ray has to begin so that it does not meet that same surface: depth gets coarser with distance.
fn off_surface(away: f32) -> f32 {
    return 0.02 + away * 0.0006;
}

/// One of the directions around n, the more often the straighter it leaves the surface. `pick`: two values from 0 to 1.
fn direction_around(n: vec3f, pick: vec2f) -> vec3f {
    let t = normalize(select(cross(n, vec3f(1.0, 0.0, 0.0)), cross(n, vec3f(0.0, 1.0, 0.0)), abs(n.y) < 0.9));
    let angle = TAU * pick.x;
    let out = sqrt(pick.y);
    return normalize((t * cos(angle) + cross(n, t) * sin(angle)) * out + n * sqrt(1.0 - pick.y));
}

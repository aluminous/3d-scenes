// What rays meet: the city itself, where other shaders have to guess from maps of heights and shadows. Only for graphics
// cards whose shaders can trace rays. What there is to meet is put together in rays.rs.

// A square of the city, or something that moves.
struct Member {
    // where its triangles begin in `indices`, and the corner from which those count
    first: u32,
    base: u32,
    // the square root of the colour of those parts that come in many
    paint: u32,
    // what it is: see below
    sort: u32,
}
// All that is known of a corner besides its place, `Finish` in shapes.rs.
struct Finish {
    normal: u32,
    u: f32,
    v: f32,
    mat: u32,
    col: u32,
}
@group(2) @binding(0) var still: acceleration_structure;
@group(2) @binding(1) var moving: acceleration_structure;
@group(2) @binding(2) var<storage, read> indices: array<u32>;
@group(2) @binding(3) var<storage, read> finishes: array<Finish>;
// the squares come first in the scene that stands still. After them come the trees, about which `trees` knows enough
@group(2) @binding(4) var<storage, read> squares: array<Member>;
@group(2) @binding(5) var<storage, read> movers: array<Member>;

// What a ray looks for, as in rays.rs. Of all that stands still: houses, streets and trees; the ground of the paper look; that
// of the realistic one; water.
const CITY = 1u;
const SHEETS = 2u;
const SLOPES = 4u;
const WATER = 8u;
// Of all that moves: vehicles and things in the street; people and dogs; the leaves of trees nearby.
const THINGS = 1u;
const FOLK = 2u;
const LEAVES = 4u;

// Sorts of members.
const SQUARE = 0u;
const POND = 1u;
const THING = 2u;
const SOMEBODY = 3u;
const LEAF = 4u;
const TREE = 5u;

// Where a ray has ended.
struct Met {
    // how far that is, or -1 if there is nothing
    away: f32,
    // what it has met there, and of a tree its number
    sort: u32,
    tree: u32,
    paint: u32,
    // the corners of the triangle, and where between them
    corners: vec3u,
    at: vec3f,
    // which way it faces, always towards where the ray has come from
    normal: vec3f,
}

// The ground of this look.
fn ground_of(look: f32) -> u32 {
    return select(SHEETS, SLOPES, look > .5);
}

// The first thing that a ray meets. `stands` and `moves`: what it looks for; `near`: how far for what moves.
fn first_met(start: vec3f, way: vec3f, most: f32, stands: u32, near: f32, moves: u32) -> Met {
    var query: ray_query;
    rayQueryInitialize(&query, still, RayDesc(RAY_FLAG_FORCE_OPAQUE, stands, 0., most, start, way));
    while rayQueryProceed(&query) {}
    var hit = rayQueryGetCommittedIntersection(&query);
    let stood = hit.kind != RAY_QUERY_INTERSECTION_NONE;
    var end = near;
    if stood {
        end = min(near, hit.t);
    }
    var others: ray_query;
    rayQueryInitialize(&others, moving, RayDesc(RAY_FLAG_FORCE_OPAQUE, moves, 0., end, start, way));
    while rayQueryProceed(&others) {}
    let other = rayQueryGetCommittedIntersection(&others);
    let moved = other.kind != RAY_QUERY_INTERSECTION_NONE;

    var met: Met;
    met.away = -1.;
    if !stood && !moved {
        return met;
    }
    var it: Member;
    if moved {
        hit = other;
        it = movers[hit.instance_index];
    } else if hit.instance_index < arrayLength(&squares) {
        it = squares[hit.instance_index];
    } else {
        it.sort = TREE;
    }
    met.away = hit.t;
    met.sort = it.sort;
    met.paint = it.paint;
    met.at = vec3f(1. - hit.barycentrics.x - hit.barycentrics.y, hit.barycentrics);
    if it.sort == TREE {
        met.tree = hit.instance_index - arrayLength(&squares);
        // crowns are round enough
        let at = &trees[met.tree];
        let middle = vec3f(at[1].y, at[3].y + 5.6 * at[2].y, at[5].y);
        met.normal = normalize(start + way * hit.t - middle);
    } else if it.sort == LEAF {
        met.normal = vec3f(0., 1., 0.);
    } else {
        let first = it.first + hit.primitive_index * 3u;
        met.corners = vec3u(indices[first], indices[first + 1u], indices[first + 2u]) + it.base;
        let n = unpack4x8snorm(finishes[met.corners.x].normal).xyz * met.at.x
            + unpack4x8snorm(finishes[met.corners.y].normal).xyz * met.at.y
            + unpack4x8snorm(finishes[met.corners.z].normal).xyz * met.at.z;
        met.normal = normalize(hit.object_to_world * vec4f(n, 0.));
    }
    met.normal *= select(1., -1., dot(met.normal, way) > 0.);
    return met;
}

// Whether anything that stands still is in the way, at least and at most so far away.
fn is_blocked(start: vec3f, way: vec3f, least: f32, most: f32, stands: u32) -> bool {
    var query: ray_query;
    let flags = RAY_FLAG_FORCE_OPAQUE | RAY_FLAG_TERMINATE_ON_FIRST_HIT;
    rayQueryInitialize(&query, still, RayDesc(flags, stands, least, most, start, way));
    while rayQueryProceed(&query) {}
    return rayQueryGetCommittedIntersection(&query).kind != RAY_QUERY_INTERSECTION_NONE;
}
// The same for all that moves.
fn is_crossed(start: vec3f, way: vec3f, moves: u32) -> bool {
    var query: ray_query;
    let flags = RAY_FLAG_FORCE_OPAQUE | RAY_FLAG_TERMINATE_ON_FIRST_HIT;
    rayQueryInitialize(&query, moving, RayDesc(flags, moves, 0., FURTHEST, start, way));
    while rayQueryProceed(&query) {}
    return rayQueryGetCommittedIntersection(&query).kind != RAY_QUERY_INTERSECTION_NONE;
}
// Nothing throws a shadow further than that.
const FURTHEST = 3000.;

// Where a ray has to begin so that it does not meet the surface at p from which it comes: a little way off, and then towards the
// eye, because nothing can stand there. `dist`: how far away p is seen.
fn off_surface(p: vec3f, n: vec3f, dist: f32) -> vec3f {
    let wide = dist * frame.grain;
    return p + n * (.015 + wide * .4) + normalize(frame.eye - p) * wide * 1.6;
}
// Two numbers from 0 to 1 for a pixel. Neighbours differ as much as they can, and so do numbers that follow each other.
fn picks(p: vec2f, number: f32) -> vec2f {
    let a = fract(52.9829189 * fract(dot(p, vec2f(.06711056, .00583715))));
    let b = fract(52.9829189 * fract(dot(p.yx + vec2f(47., 17.), vec2f(.06711056, .00583715))));
    return fract(vec2f(a, b) + number * vec2f(.7548777, .5698403));
}
// One of the directions around n, the more often the straighter it leaves the surface.
fn direction_around(n: vec3f, pick: vec2f) -> vec3f {
    let t = normalize(select(cross(n, vec3f(1., 0., 0.)), cross(n, vec3f(0., 1., 0.)), abs(n.y) < .9));
    let angle = 6.2831853 * pick.x;
    return normalize((t * cos(angle) + cross(n, t) * sin(angle)) * sqrt(pick.y) + n * sqrt(1. - pick.y));
}

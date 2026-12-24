// Lists the pieces of the city that can be seen. There is a call to draw them for each shader that paints a part of a stretch,
// with a list of their corners. Pieces stay in order: where two faces lie in the same place, it is always the same one that
// shows.

/// A box around some of the faces of a stretch, and whether they were seen in the frame before.
struct Piece {
    low: vec3f,
    seen: u32,
    high: vec3f,
}

/// All faces of a stretch that the same shader paints, `Part` in render/hidden.rs.
struct Part {
    offset: vec3f,          // from the camera to the stretch
    pieces: u32,            // how many it has
    first_piece: u32,       // where they are among all pieces
    first_corner: u32,      // where its list is among all lists
    first_face: u32,        // in the stretch
    faces: u32,             // how many it has
}

/// What the graphics card needs to know for a call.
struct Call {
    corners: u32,
    instances: u32,
    first_corner: u32,
    first_vertex: i32,
    first_instance: u32,
}

const PIECE = 32u;          // faces in a piece; the last one of a part can have fewer
const MOST_PIECES = 1024u;  // of a stretch
const SHARERS = 64u;

@group(1) @binding(30) var<storage, read> farthest: array<f32>;
@group(1) @binding(31) var<uniform> parts: array<Part, 256>;
@group(1) @binding(32) var<storage, read_write> pieces: array<Piece>;
@group(1) @binding(33) var<storage, read_write> corners: array<u32>;
@group(1) @binding(34) var<storage, read_write> calls: array<Call>;

var<workgroup> wanted: array<bool, MOST_PIECES>;

/// Whether any part of a box can be seen. With `look` it must not be hidden, either.
fn in_view(low: vec3f, high: vec3f, look: bool) -> bool {
    var least = vec3f(1e9);
    var most = vec3f(-1e9);
    var beyond = vec4<bool>(true);
    var close = false;
    for (var i = 0u; i < 8u; i++) {
        let p = frame.view * vec4f(select(low, high, (vec3u(i) & vec3u(1u, 2u, 4u)) != vec3u(0u)), 1.0);
        beyond &= vec4f(p.xy, -p.xy) > vec4f(p.w);
        close |= p.z <= 0.0;
        let at = vec3f(on_screen(p) * frame.size, p.z / p.w);
        least = min(least, at);
        most = max(most, at);
    }
    if any(beyond) {
        return false;
    }
    if !look || close {
        return true;
    }
    let size = select(SMALL, LARGE, any(most.xy - least.xy > vec2f(f32(LARGE))));
    let start = vec2u(clamp(least.xy - 0.5, vec2f(0.0), frame.size - 1.0)) / size;
    let end = vec2u(clamp(most.xy + 0.5, vec2f(0.0), frame.size - 1.0)) / size;
    for (var y = start.y; y <= end.y; y++) {
        for (var x = start.x; x <= end.x; x++) {
            // what is just as far away may be the piece itself
            if least.z <= farthest[number_of_tile(vec2u(x, y), size)] + 5e-7 {
                return true;
            }
        }
    }
    return false;
}

/// Writes the call for a part and the list for it. 64 share the work.
fn write_call(number: u32, me: u32) {
    const QUAD = array<u32, 6>(2u, 0u, 1u, 3u, 0u, 2u);
    let s = parts[number];
    var count = 0u;
    for (var i = 0u; i < s.pieces; i++) {
        if !wanted[i] {
            continue;
        }
        let first = i * PIECE;
        let more = min(PIECE, s.faces - first) * 6u;
        if i % SHARERS == me {
            for (var k = 0u; k < more; k++) {
                corners[s.first_corner + count + k] = (s.first_face + first + k / 6u) * 4u + QUAD[k % 6u];
            }
        }
        count += more;
    }
    if me == 0u {
        calls[number] = Call(count, 1u, s.first_corner, 0, 0u);
    }
}

/// Those that were seen in the frame before. Most of them still are, so they hide most of the others.
@compute @workgroup_size(64)
fn list_known(@builtin(workgroup_id) part: vec3u, @builtin(local_invocation_index) me: u32) {
    let s = parts[part.x];
    for (var i = me; i < s.pieces; i += SHARERS) {
        let piece = pieces[s.first_piece + i];
        wanted[i] = piece.seen != 0u && in_view(piece.low + s.offset, piece.high + s.offset, false);
    }
    workgroupBarrier();
    write_call(part.x, me);
}

/// All that can be seen, once the tiles know what those hide.
@compute @workgroup_size(64)
fn list_seen(@builtin(workgroup_id) part: vec3u, @builtin(local_invocation_index) me: u32) {
    let s = parts[part.x];
    for (var i = me; i < s.pieces; i += SHARERS) {
        let piece = pieces[s.first_piece + i];
        let seen = in_view(piece.low + s.offset, piece.high + s.offset, true);
        wanted[i] = seen;
        pieces[s.first_piece + i].seen = u32(seen);
    }
    workgroupBarrier();
    write_call(part.x, me);
}

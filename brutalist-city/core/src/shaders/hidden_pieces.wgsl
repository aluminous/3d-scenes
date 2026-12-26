// Lists the pieces of the city that can be seen. There is a call to draw them for each shader that paints a part of a stretch,
// with a list of their corners. Pieces stay in order: where two faces lie in the same place, it is always the same one that
// shows.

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
/// Two for each piece: the least corner of the box around its faces and whether it was seen in the frame before, then the greatest
/// corner. Read and written whole, as a struct with a number behind a vector may be what a driver got wrong.
@group(1) @binding(32) var<storage, read_write> pieces: array<vec4u>;
@group(1) @binding(33) var<storage, read_write> corners: array<u32>;
@group(1) @binding(34) var<storage, read_write> calls: array<Call>;

/// 1 for those that go on the list. Not bool: packed bools shared by many are rare, and on an Adreno 830 the lists came out empty.
var<workgroup> wanted: array<u32, MOST_PIECES>;

/// Whether any part of a box can be seen. With `look` it must not be hidden, either.
fn in_view(low: vec3f, high: vec3f, look: bool) -> bool {
    var least = vec3f(1e9);
    var most = vec3f(-1e9);
    var inside = vec4f(-1e9); // how far the best corner is inside of each side of the picture
    var nearest = 1e9;
    for (var i = 0u; i < 8u; i++) {
        let p = frame.view * vec4f(select(low, high, (vec3u(i) & vec3u(1u, 2u, 4u)) != vec3u(0u)), 1.0);
        inside = max(inside, vec4f(p.w) - vec4f(p.xy, -p.xy));
        nearest = min(nearest, p.z);
        let at = vec3f(on_screen(p) * frame.size, p.z / p.w);
        least = min(least, at);
        most = max(most, at);
    }
    if any(inside < vec4f(0.0)) {
        return false;
    }
    if !look || nearest <= 0.0 {
        return true;
    }
    let size = select(SMALL, LARGE, any(most.xy - least.xy > vec2f(f32(LARGE))));
    let start = vec2u(clamp(least.xy - 0.5, vec2f(0.0), frame.size - 1.0)) / size;
    let end = vec2u(clamp(most.xy + 0.5, vec2f(0.0), frame.size - 1.0)) / size;
    let front = least.z - 5e-7; // what is just as far away may be the piece itself
    var depth = 0.0;
    for (var y = start.y; y <= end.y && depth < front; y++) {
        for (var x = start.x; x <= end.x && depth < front; x++) {
            depth = max(depth, farthest[number_of_tile(vec2u(x, y), size)]);
        }
    }
    return front <= depth;
}

/// Writes the call for a part and the list for it. 64 share the work.
fn write_call(number: u32, me: u32) {
    let s = parts[number];
    var count = 0u;
    for (var i = 0u; i < s.pieces; i++) {
        if wanted[i] != 0u {
            let first = i * PIECE;
            let more = min(PIECE, s.faces - first) * 6u;
            if i % SHARERS == me {
                for (var k = 0u; k < more; k++) {
                    // the corners of a face are 2 0 1 3 0 2, here from the right
                    let corner = (0x203102u >> (k % 6u * 4u)) & 3u;
                    corners[s.first_corner + count + k] = (s.first_face + first + k / 6u) * 4u + corner;
                }
            }
            count += more;
        }
    }
    if me == 0u {
        calls[number] = Call(count, 1u, s.first_corner, 0, 0u);
    }
}

/// The same for Way::Ranges in render/hidden.rs: everything from the first piece that is wanted to the last, without a list.
fn write_range(number: u32, me: u32) {
    if me != 0u {
        return;
    }
    let s = parts[number];
    var first = s.pieces;
    var end = 0u;
    for (var i = 0u; i < s.pieces; i++) {
        if wanted[i] != 0u {
            first = min(first, i);
            end = i + 1u;
        }
    }
    let start = min(first * PIECE, s.faces);
    let count = max(min(end * PIECE, s.faces), start) - start;
    calls[number] = Call(count * 6u, 1u, (s.first_face + start) * 6u, 0, 0u);
}

override RANGES = false;

fn write(number: u32, me: u32) {
    if RANGES {
        write_range(number, me);
    } else {
        write_call(number, me);
    }
}

/// Those that were seen in the frame before. Most of them still are, so they hide most of the others.
@compute @workgroup_size(64)
fn list_known(@builtin(workgroup_id) part: vec3u, @builtin(local_invocation_index) me: u32) {
    let s = parts[part.x];
    for (var i = me; i < s.pieces; i += SHARERS) {
        let at = (s.first_piece + i) * 2u;
        let low = pieces[at];
        let high = bitcast<vec3f>(pieces[at + 1u].xyz);
        let visible = in_view(bitcast<vec3f>(low.xyz) + s.offset, high + s.offset, false);
        wanted[i] = min(low.w, 1u) * u32(visible);
    }
    workgroupBarrier();
    write(part.x, me);
}

/// All that can be seen, once the tiles know what those hide.
@compute @workgroup_size(64)
fn list_seen(@builtin(workgroup_id) part: vec3u, @builtin(local_invocation_index) me: u32) {
    let s = parts[part.x];
    for (var i = me; i < s.pieces; i += SHARERS) {
        let at = (s.first_piece + i) * 2u;
        let low = pieces[at];
        let high = bitcast<vec3f>(pieces[at + 1u].xyz);
        let seen = u32(in_view(bitcast<vec3f>(low.xyz) + s.offset, high + s.offset, true));
        wanted[i] = seen;
        pieces[at] = vec4u(low.xyz, seen);
    }
    workgroupBarrier();
    write(part.x, me);
}

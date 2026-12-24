// Picks the trees that can be seen, and decides how finely each is drawn. Their numbers go on lists, one for each
// kind and shape, and the graphics card draws those lists without asking anybody.

struct Ask {
    // of what is to be seen: inside, n.p + d is not negative
    sides: array<vec4f, 6>,
    eye: vec3f,
    // trees nearer than `fine` show their finest shape; those whose size is less than this part of their distance,
    // the simplest one
    fine: f32,
    // where each kind of tree begins, and their number
    starts: vec4u,
    small: f32,
}
struct Draw {
    indices: u32,
    trees: atomic<u32>,
    first_index: u32,
    base: i32,
    first_tree: u32,
}
@group(0) @binding(0) var<uniform> ask: Ask;
// a ball round each tree
@group(0) @binding(1) var<storage, read> balls: array<vec4f>;
@group(0) @binding(2) var<storage, read_write> lists: array<u32>;
@group(0) @binding(3) var<storage, read_write> draws: array<Draw, 9>;

@compute @workgroup_size(64)
fn cs(@builtin(global_invocation_id) id: vec3u) {
    let i = id.x;
    if i >= ask.starts.w {
        return;
    }
    let ball = balls[i];
    for (var k = 0; k < 6; k++) {
        if dot(ask.sides[k], vec4f(ball.xyz, 1.)) < -ball.w {
            return;
        }
    }
    let away = distance(ball.xyz, ask.eye);
    var shape = 1u;
    if away < ask.fine {
        shape = 2u;
    } else if ball.w < away * ask.small {
        shape = 0u;
    }
    let kind = u32(i >= ask.starts.y) + u32(i >= ask.starts.z);
    let start = ask.starts[kind];
    let most = ask.starts[kind + 1u] - start;
    let place = atomicAdd(&draws[kind * 3u + shape].trees, 1u);
    lists[start * 3u + shape * most + place] = i;
}

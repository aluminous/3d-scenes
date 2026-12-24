struct VertexOutput {
    @builtin(position) gl_Position: vec4<f32>,
}

var<private> gl_Position: vec4<f32>;
var<private> gl_VertexIndex_1: u32;

fn main_1() {
    let _e2 = gl_VertexIndex_1;
    let _e6 = gl_VertexIndex_1;
    let _e17 = ((vec2<f32>(f32((i32(_e2) & 1i)), f32((i32(_e6) >> 1u))) * 4f) - vec2(1f));
    gl_Position = vec4<f32>(_e17.x, _e17.y, 0f, 1f);
    return;
}

fn main_2() {
    main_1();
    let _e2 = gl_Position;
    gl_Position.y = -(_e2.y);
    let _e6 = gl_Position;
    let _e8 = gl_Position;
    gl_Position.z = ((_e6.z + _e8.w) * 0.5f);
    return;
}

@vertex
fn main(@builtin(vertex_index) gl_VertexIndex: u32) -> VertexOutput {
    gl_VertexIndex_1 = gl_VertexIndex;
    main_2();
    let _e3 = gl_Position;
    return VertexOutput(_e3);
}

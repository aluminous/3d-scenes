struct VertexOutput {
    @location(0) vPC: vec2<f32>,
    @location(1) vW: f32,
    @builtin(position) gl_Position: vec4<f32>,
}

const CB: f32 = 1.25f;
const CT: f32 = 4.75f;
const SHR: f32 = 24f;
const ZN: f32 = 0.2f;
const ZF: f32 = 95f;
const ZA: f32 = 1.0042193f;
const ZB: f32 = -0.40084386f;
const MG: vec3<f32> = vec3<f32>(0.7071f, -0.169f, -0.6866f);
const MC: vec3<f32> = vec3<f32>(-0.5432f, 0.481f, -0.688f);

var<private> PS: f32 = 1f;
var<private> vPC: vec2<f32>;
var<private> aT_1: vec4<f32>;
var<private> vW: f32;
var<private> gl_Position: vec4<f32>;
var<private> gl_VertexIndex_1: u32;

fn main_1() {
    var k: f32;
    var local: f32;
    var local_1: f32;
    var local_2: f32;
    var local_3: f32;

    let _e3 = aT_1;
    k = floor(_e3.w);
    let _e7 = k;
    if (_e7 > 5.5f) {
        local_1 = 0.75f;
    } else {
        let _e11 = k;
        if (_e11 > 4.5f) {
            local = 0.8f;
        } else {
            local = 0.6f;
        }
        let _e17 = local;
        local_1 = _e17;
    }
    let _e19 = local_1;
    vW = _e19;
    let _e21 = aT_1;
    let _e30 = (((_e21.xy / vec2(56f)) * 2f) - vec2(1f));
    gl_Position = vec4<f32>(_e30.x, _e30.y, 0f, 1f);
    let _e36 = k;
    if (_e36 > 5.5f) {
        local_3 = 7f;
    } else {
        let _e40 = k;
        if (_e40 > 4.5f) {
            local_2 = 15f;
        } else {
            local_2 = 9f;
        }
        let _e46 = local_2;
        local_3 = _e46;
    }
    let _e48 = local_3;
    PS = _e48;
    return;
}

fn main_2() {
    var c: i32;
    var local_4: f32;
    var local_5: f32;
    var q: vec2<f32>;

    main_1();
    let _e4 = gl_VertexIndex_1;
    c = i32(_e4);
    let _e7 = c;
    let _e10 = c;
    let _e14 = c;
    if (((_e7 == 1i) || (_e10 == 2i)) || (_e14 == 4i)) {
        local_4 = 1f;
    } else {
        local_4 = -1f;
    }
    let _e21 = local_4;
    let _e22 = c;
    let _e25 = c;
    let _e29 = c;
    if (((_e22 == 2i) || (_e25 == 4i)) || (_e29 == 5i)) {
        local_5 = 1f;
    } else {
        local_5 = -1f;
    }
    let _e36 = local_5;
    q = vec2<f32>(_e21, _e36);
    let _e39 = q;
    vPC = ((_e39 * 0.5f) + vec2(0.5f));
    let _e45 = gl_Position;
    let _e48 = gl_Position;
    if any((abs(_e45.xy) > vec2(_e48.w))) {
        q = vec2(0f);
    }
    let _e55 = gl_Position;
    let _e57 = q;
    let _e58 = PS;
    let _e65 = gl_Position;
    let _e68 = (_e55.xy + (((_e57 * max(_e58, 1f)) / vec2(2048f)) * _e65.w));
    gl_Position.x = _e68.x;
    gl_Position.y = _e68.y;
    let _e74 = gl_Position;
    gl_Position.y = -(_e74.y);
    let _e78 = gl_Position;
    let _e80 = gl_Position;
    gl_Position.z = ((_e78.z + _e80.w) * 0.5f);
    return;
}

@vertex
fn main(@location(0) aT: vec4<f32>, @builtin(vertex_index) gl_VertexIndex: u32) -> VertexOutput {
    aT_1 = aT;
    gl_VertexIndex_1 = gl_VertexIndex;
    main_2();
    let _e5 = vPC;
    let _e7 = vW;
    let _e9 = gl_Position;
    return VertexOutput(_e5, _e7, _e9);
}

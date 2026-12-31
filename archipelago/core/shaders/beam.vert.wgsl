struct GlobalsB {
    uSq: array<vec4<f32>, 5>,
    uSr: array<vec4<f32>, 5>,
    uSl: array<vec4<f32>, 5>,
    uMa: vec4<f32>,
    uMb: vec4<f32>,
    uLh: array<vec4<f32>, 8>,
    uB: vec4<f32>,
    uK: array<vec4<f32>, 6>,
    uKd: array<vec4<f32>, 6>,
    uCam: vec3<f32>,
    uZ: f32,
    uR: vec3<f32>,
    uN: i32,
    uU: vec3<f32>,
    uS: i32,
    uF: vec3<f32>,
    uT: f32,
    uL: vec3<f32>,
    uCover: f32,
    uSunD: vec3<f32>,
    uNight: f32,
    uSun: vec3<f32>,
    uFrame: f32,
    uLit: vec3<f32>,
    uGlow: f32,
    uShade: vec3<f32>,
    uLamp: f32,
    uBase: vec3<f32>,
    uLate: f32,
    uHaze: vec3<f32>,
    uSquall: f32,
    uZen: vec3<f32>,
    uFlash: f32,
    uHor: vec3<f32>,
    uSid: f32,
    uMoon: vec3<f32>,
    uDark: f32,
    pCam: vec3<f32>,
    uLy: i32,
    pR: vec3<f32>,
    uReset: f32,
    pU: vec3<f32>,
    uKeep: f32,
    pF: vec3<f32>,
    uBrush: f32,
    uTan: vec2<f32>,
    uRes: vec2<f32>,
    uW1_: vec2<f32>,
    uW2_: vec2<f32>,
    uShC: vec2<f32>,
    uJit: vec2<f32>,
    uLow: vec2<f32>,
    pTan: vec2<f32>,
    uJitC: vec2<f32>,
    uMove: vec2<f32>,
    uCan: vec2<f32>,
    _e0_: f32,
    _e1_: f32,
}

struct VertexOutput {
    @location(0) vU: vec2<f32>,
    @location(1) vZ: f32,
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

@group(0) @binding(0)
var<uniform> global: GlobalsB;
@group(1) @binding(0)
var T_tT: texture_2d<f32>;
@group(1) @binding(1)
var S_tT: sampler;
@group(1) @binding(2)
var T_tN: texture_2d<f32>;
@group(1) @binding(3)
var S_tN: sampler;
var<private> vU: vec2<f32>;
var<private> vZ: f32;
var<private> gl_InstanceIndex_1: u32;
var<private> gl_VertexIndex_1: u32;
var<private> gl_Position: vec4<f32>;

fn H(p: vec2<f32>, lod: f32) -> f32 {
    var p_1: vec2<f32>;
    var lod_1: f32;
    var h: f32;
    var a: vec4<f32>;
    var b: vec4<f32>;
    var k: f32;

    p_1 = p;
    lod_1 = lod;
    let _e8 = p_1;
    let _e12 = lod_1;
    let _e13 = textureSampleLevel(T_tT, S_tT, (_e8 / vec2(56f)), _e12);
    h = _e13.x;
    let _e16 = h;
    if (_e16 < -0.031f) {
        let _e19 = h;
        return _e19;
    }
    let _e20 = p_1;
    let _e25 = lod_1;
    let _e29 = textureSampleLevel(T_tN, S_tN, (_e20 / vec2(1.9f)), max(0f, (_e25 - 1f)));
    a = _e29;
    let _e31 = p_1;
    let _e36 = lod_1;
    let _e39 = textureSampleLevel(T_tN, S_tN, (_e31.yx / vec2(0.53f)), (_e36 + 0.5f));
    b = _e39;
    let _e43 = h;
    k = smoothstep(-0.03f, -0.001f, _e43);
    let _e46 = h;
    let _e49 = h;
    let _e52 = a;
    h = (_e46 + ((smoothstep(0.03f, 0.22f, _e49) * (0.1f - abs((_e52.w - 0.5f)))) * 0.12f));
    let _e62 = h;
    let _e63 = k;
    let _e64 = a;
    let _e70 = b;
    let _e81 = h;
    let _e83 = a;
    let _e89 = b;
    return ((_e62 + (_e63 * (((_e64.x - 0.5f) * 0.0055f) + ((_e70.x - 0.5f) * 0.0026f)))) + (smoothstep(0.02f, 0.2f, _e81) * (((_e83.z - 0.6f) * 0.05f) + ((_e89.z - 0.6f) * 0.022f))));
}

fn main_1() {
    var f: i32;
    var L: vec4<f32>;
    var O: vec3<f32>;
    var a_1: f32;
    var d: vec3<f32>;
    var Q: array<vec2<f32>, 6> = array<vec2<f32>, 6>(vec2<f32>(0f, -1f), vec2<f32>(1f, -1f), vec2<f32>(1f, 1f), vec2<f32>(0f, -1f), vec2<f32>(1f, 1f), vec2<f32>(0f, 1f));
    var q: vec2<f32>;
    var c: vec3<f32>;
    var s: vec3<f32>;
    var w: vec3<f32>;
    var z: f32;
    var local: vec4<f32>;

    let _e19 = gl_InstanceIndex_1;
    f = (i32(_e19) / 2i);
    let _e24 = f;
    let _e26 = global.uLh[_e24];
    L = _e26;
    let _e28 = L;
    let _e30 = L;
    let _e33 = H(_e30.xy, 1f);
    let _e38 = L;
    O = vec3<f32>(_e28.x, (max(_e33, 0f) + 0.097f), _e38.y);
    let _e42 = global.uT;
    let _e45 = L;
    let _e48 = gl_InstanceIndex_1;
    a_1 = (((_e42 * 0.62f) + _e45.z) + (f32((i32(_e48) & 1i)) * 3.14159f));
    let _e57 = a_1;
    let _e60 = a_1;
    d = vec3<f32>(cos(_e57), -0.018f, sin(_e60));
    let _e85 = gl_VertexIndex_1;
    let _e88 = Q[i32(_e85)];
    q = _e88;
    let _e90 = O;
    let _e91 = d;
    let _e92 = q;
    c = (_e90 + ((_e91 * _e92.x) * 3.2f));
    let _e99 = d;
    let _e100 = c;
    let _e101 = global.uCam;
    s = normalize(cross(_e99, (_e100 - _e101)));
    let _e106 = c;
    let _e107 = s;
    let _e108 = q;
    let _e113 = q;
    let _e118 = global.uCam;
    w = ((_e106 + ((_e107 * _e108.y) * mix(0.045f, 0.46f, _e113.x))) - _e118);
    let _e121 = w;
    let _e122 = global.uF;
    z = dot(_e121, _e122);
    let _e125 = q;
    vU = _e125;
    let _e126 = w;
    vZ = length(_e126);
    let _e129 = L;
    if (_e129.w > 0f) {
        let _e133 = w;
        let _e134 = global.uR;
        let _e136 = w;
        let _e137 = global.uU;
        let _e140 = global.uTan;
        let _e141 = (vec2<f32>(dot(_e133, _e134), dot(_e136, _e137)) / _e140);
        let _e142 = z;
        let _e145 = z;
        local = vec4<f32>(_e141.x, _e141.y, ((ZA * _e142) + ZB), _e145);
    } else {
        local = vec4<f32>(2f, 2f, 0f, 1f);
    }
    let _e155 = local;
    gl_Position = _e155;
    return;
}

fn main_2() {
    main_1();
    let _e2 = gl_Position;
    let _e4 = gl_Position;
    gl_Position.z = ((_e2.z + _e4.w) * 0.5f);
    return;
}

@vertex
fn main(@builtin(instance_index) gl_InstanceIndex: u32, @builtin(vertex_index) gl_VertexIndex: u32) -> VertexOutput {
    gl_InstanceIndex_1 = gl_InstanceIndex;
    gl_VertexIndex_1 = gl_VertexIndex;
    main_2();
    let _e5 = vU;
    let _e7 = vZ;
    let _e9 = gl_Position;
    return VertexOutput(_e5, _e7, _e9);
}

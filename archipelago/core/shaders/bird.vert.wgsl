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
    uDay: f32,
    uSun: vec3<f32>,
    uNight: f32,
    uLit: vec3<f32>,
    uFrame: f32,
    uShade: vec3<f32>,
    uGlow: f32,
    uBase: vec3<f32>,
    uLamp: f32,
    uHaze: vec3<f32>,
    uLate: f32,
    uZen: vec3<f32>,
    uSquall: f32,
    uHor: vec3<f32>,
    uFlash: f32,
    uMoon: vec3<f32>,
    uSid: f32,
    pCam: vec3<f32>,
    uDark: f32,
    pR: vec3<f32>,
    uLy: i32,
    pU: vec3<f32>,
    uReset: f32,
    pF: vec3<f32>,
    uKeep: f32,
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
    uBrush: f32,
    _e0_: f32,
}

struct VertexOutput {
    @location(0) vZ: f32,
    @location(1) vS: vec2<f32>,
    @location(2) vL: f32,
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
var<private> vZ: f32;
var<private> vS: vec2<f32>;
var<private> vL: f32;
var<private> gl_InstanceIndex_1: u32;
var<private> gl_VertexIndex_1: u32;
var<private> gl_Position: vec4<f32>;

fn hh(n: f32) -> f32 {
    var n_1: f32;

    n_1 = n;
    let _e2 = n_1;
    return fract((sin((_e2 * 91.345f)) * 47453.5f));
}

fn main_1() {
    var f: i32;
    var b: i32;
    var id: f32;
    var sd: f32;
    var v: i32;
    var w: array<vec2<f32>, 9> = array<vec2<f32>, 9>(vec2<f32>(0f, 0.28f), vec2<f32>(0f, -0.34f), vec2<f32>(0.48f, 0.3f), vec2<f32>(0.48f, 0.3f), vec2<f32>(0f, -0.34f), vec2<f32>(0.48f, 0.02f), vec2<f32>(0.48f, 0.3f), vec2<f32>(0.48f, 0.02f), vec2<f32>(1f, -0.16f));
    var q: vec2<f32>;
    var hd: vec2<f32>;
    var ph: f32;
    var gl: f32;
    var fl: f32;
    var y: f32;
    var r: f32;
    var local: f32;
    var sg: f32;
    var of_: vec2<f32>;
    var S: f32;
    var lp: vec3<f32>;
    var wp: vec3<f32>;
    var d: vec3<f32>;
    var z: f32;
    var n_2: vec2<f32>;
    var local_1: f32;

    let _e19 = gl_InstanceIndex_1;
    f = (i32(_e19) / 9i);
    let _e24 = gl_InstanceIndex_1;
    b = (i32(_e24) % 9i);
    let _e29 = gl_InstanceIndex_1;
    id = f32(i32(_e29));
    let _e34 = gl_VertexIndex_1;
    sd = ((f32((i32(_e34) / 9i)) * 2f) - 1f);
    let _e44 = gl_VertexIndex_1;
    v = (i32(_e44) % 9i);
    let _e78 = v;
    let _e80 = w[_e78];
    q = _e80;
    let _e82 = f;
    let _e84 = global.uKd[_e82];
    hd = _e84.xy;
    let _e87 = global.uT;
    let _e89 = id;
    let _e90 = hh(_e89);
    let _e93 = id;
    ph = ((_e87 * (5f + _e90)) + (_e93 * 1.7f));
    let _e100 = global.uT;
    let _e103 = f;
    let _e108 = id;
    let _e109 = hh(_e108);
    gl = smoothstep(-0.2f, 0.5f, sin((((_e100 * 0.35f) + (f32(_e103) * 2f)) + _e109)));
    let _e114 = ph;
    let _e116 = gl;
    fl = (sin(_e114) * _e116);
    let _e119 = q;
    let _e121 = fl;
    let _e126 = q;
    let _e131 = ph;
    let _e136 = gl;
    let _e141 = q;
    y = ((((_e119.x * _e121) * 0.55f) + (((max(0f, (_e126.x - 0.48f)) * sin((_e131 - 0.9f))) * _e136) * 0.7f)) + (_e141.x * 0.12f));
    let _e147 = b;
    r = f32(((_e147 + 1i) / 2i));
    let _e154 = b;
    if ((_e154 & 1i) == 0i) {
        local = 1f;
    } else {
        local = -1f;
    }
    let _e162 = local;
    sg = _e162;
    let _e164 = sg;
    let _e165 = r;
    let _e169 = id;
    let _e170 = hh(_e169);
    let _e176 = r;
    let _e180 = id;
    let _e183 = hh((_e180 + 9f));
    of_ = vec2<f32>((((_e164 * _e165) * 0.05f) + ((_e170 - 0.5f) * 0.02f)), ((-(_e176) * 0.042f) + ((_e183 - 0.5f) * 0.02f)));
    let _e191 = of_;
    let _e193 = global.uT;
    let _e196 = id;
    let _e199 = global.uT;
    let _e202 = id;
    of_ = (_e191 + (0.006f * vec2<f32>(sin(((_e193 * 0.6f) + _e196)), cos(((_e199 * 0.5f) + (_e202 * 2f))))));
    let _e210 = f;
    let _e212 = global.uK[_e210];
    S = _e212.w;
    let _e215 = q;
    let _e217 = sd;
    let _e219 = S;
    let _e221 = of_;
    let _e224 = y;
    let _e225 = S;
    let _e227 = id;
    let _e230 = hh((_e227 + 3f));
    let _e236 = q;
    let _e238 = S;
    let _e242 = of_;
    lp = vec3<f32>((((_e215.x * _e217) * _e219) + _e221.x), ((_e224 * _e225) + ((_e230 - 0.5f) * 0.02f)), (((_e236.y * _e238) * 0.62f) + _e242.y));
    let _e247 = f;
    let _e249 = global.uK[_e247];
    let _e251 = hd;
    let _e253 = lp;
    let _e256 = hd;
    let _e258 = lp;
    let _e262 = lp;
    let _e264 = hd;
    let _e267 = lp;
    let _e270 = hd;
    let _e272 = lp;
    wp = (_e249.xyz + vec3<f32>(((_e251.y * _e253.x) + (_e256.x * _e258.z)), _e262.y, ((-(_e264.x) * _e267.x) + (_e270.y * _e272.z))));
    let _e279 = wp;
    let _e280 = global.uCam;
    d = (_e279 - _e280);
    let _e283 = d;
    let _e284 = global.uF;
    z = dot(_e283, _e284);
    let _e287 = d;
    vZ = length(_e287);
    let _e289 = d;
    let _e290 = global.uR;
    let _e292 = d;
    let _e293 = global.uU;
    let _e296 = global.uTan;
    n_2 = (vec2<f32>(dot(_e289, _e290), dot(_e292, _e293)) / _e296);
    let _e300 = n_2;
    let _e302 = z;
    gl_Position = vec4<f32>(_e300.x, _e300.y, 0f, _e302);
    let _e308 = fl;
    let _e310 = sd;
    let _e313 = q;
    if (_e313.x > 0.7f) {
        local_1 = -0.45f;
    } else {
        local_1 = 0f;
    }
    let _e320 = local_1;
    vL = ((0.75f + ((0.25f * _e308) * _e310)) + _e320);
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
    let _e5 = vZ;
    let _e7 = vS;
    let _e9 = vL;
    let _e11 = gl_Position;
    return VertexOutput(_e5, _e7, _e9, _e11);
}

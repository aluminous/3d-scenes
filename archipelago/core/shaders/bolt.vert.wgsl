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
const NS: i32 = 26i;

@group(0) @binding(0)
var<uniform> global: GlobalsB;
var<private> vU: vec2<f32>;
var<private> vZ: f32;
var<private> gl_InstanceIndex_1: u32;
var<private> gl_VertexIndex_1: u32;
var<private> gl_Position: vec4<f32>;

fn h1_(n: f32) -> f32 {
    var n_1: f32;

    n_1 = n;
    let _e2 = n_1;
    return fract((sin((_e2 * 127.1f)) * 43758.547f));
}

fn zig(y: f32, s: f32) -> f32 {
    var y_1: f32;
    var s_1: f32;
    var o: f32 = 0f;
    var a: f32 = 0.17f;
    var f: f32 = 5f;
    var i: i32 = 0i;
    var x: f32;
    var k: f32;

    y_1 = y;
    s_1 = s;
    loop {
        let _e12 = i;
        if !((_e12 < 4i)) {
            break;
        }
        {
            let _e19 = y_1;
            let _e20 = f;
            let _e22 = s_1;
            let _e26 = i;
            x = (((_e19 * _e20) + (_e22 * 7.3f)) + (f32(_e26) * 3.1f));
            let _e32 = x;
            k = floor(_e32);
            let _e35 = o;
            let _e36 = a;
            let _e37 = k;
            let _e38 = s_1;
            let _e40 = h1_((_e37 + _e38));
            let _e41 = k;
            let _e44 = s_1;
            let _e46 = h1_(((_e41 + 1f) + _e44));
            let _e47 = x;
            o = (_e35 + ((_e36 * (mix(_e40, _e46, fract(_e47)) - 0.5f)) * 2f));
            let _e56 = a;
            a = (_e56 * 0.5f);
            let _e59 = f;
            f = (_e59 * 2.3f);
        }
        continuing {
            let _e16 = i;
            i = (_e16 + 1i);
        }
    }
    let _e62 = o;
    return _e62;
}

fn main_1() {
    var b: i32;
    var sg: i32;
    var Q: array<vec2<f32>, 6> = array<vec2<f32>, 6>(vec2<f32>(0f, -1f), vec2<f32>(1f, -1f), vec2<f32>(1f, 1f), vec2<f32>(0f, -1f), vec2<f32>(1f, 1f), vec2<f32>(0f, 1f));
    var q: vec2<f32>;
    var u: f32;
    var top: f32 = 1.55f;
    var s_2: f32;
    var local: f32;
    var local_1: f32;
    var y0_: f32;
    var local_2: f32;
    var len: f32;
    var y_2: f32;
    var local_3: f32;
    var local_4: f32;
    var X: f32;
    var f_1: vec2<f32>;
    var g: vec2<f32>;
    var w: vec3<f32>;
    var z: f32;
    var local_5: f32;
    var W: f32;

    let _e17 = gl_InstanceIndex_1;
    b = i32(_e17);
    let _e21 = gl_VertexIndex_1;
    sg = (i32(_e21) / 6i);
    let _e46 = gl_VertexIndex_1;
    let _e51 = Q[(i32(_e46) % 6i)];
    q = _e51;
    let _e53 = sg;
    let _e55 = q;
    u = ((f32(_e53) + _e55.x) / 26f);
    let _e63 = global.uB;
    s_2 = _e63.w;
    let _e66 = b;
    if (_e66 == 0i) {
        let _e69 = top;
        local_1 = _e69;
    } else {
        let _e70 = top;
        let _e71 = b;
        if (_e71 == 1i) {
            local = 0.72f;
        } else {
            local = 0.48f;
        }
        let _e77 = local;
        local_1 = (_e70 * _e77);
    }
    let _e80 = local_1;
    y0_ = _e80;
    let _e82 = b;
    if (_e82 == 0i) {
        let _e85 = top;
        local_2 = _e85;
    } else {
        let _e86 = top;
        local_2 = (_e86 * 0.34f);
    }
    let _e90 = local_2;
    len = _e90;
    let _e92 = y0_;
    let _e93 = u;
    let _e94 = len;
    y_2 = (_e92 - (_e93 * _e94));
    let _e98 = y0_;
    let _e99 = s_2;
    let _e100 = zig(_e98, _e99);
    let _e102 = b;
    let _e106 = b;
    if (_e106 == 0i) {
        let _e109 = y_2;
        let _e110 = s_2;
        let _e111 = zig(_e109, _e110);
        local_4 = _e111;
    } else {
        let _e112 = b;
        if (_e112 == 1i) {
            local_3 = 1f;
        } else {
            local_3 = -1f;
        }
        let _e118 = local_3;
        let _e119 = u;
        let _e123 = y_2;
        let _e125 = b;
        let _e129 = s_2;
        let _e130 = zig((_e123 + (9f * f32(_e125))), _e129);
        let _e132 = y0_;
        let _e134 = b;
        let _e138 = s_2;
        let _e139 = zig((_e132 + (9f * f32(_e134))), _e138);
        local_4 = ((((_e118 * _e119) * 0.26f) + _e130) - _e139);
    }
    let _e142 = local_4;
    X = ((_e100 * step(0.5f, f32(_e102))) + _e142);
    let _e145 = global.uB;
    let _e147 = global.uCam;
    f_1 = normalize((_e145.xy - _e147.xz));
    let _e152 = f_1;
    let _e155 = f_1;
    g = vec2<f32>(-(_e152.y), _e155.x);
    let _e159 = global.uB;
    let _e161 = g;
    let _e163 = X;
    let _e166 = y_2;
    let _e167 = global.uB;
    let _e169 = g;
    let _e171 = X;
    let _e175 = global.uCam;
    w = (vec3<f32>((_e159.x + (_e161.x * _e163)), _e166, (_e167.y + (_e169.y * _e171))) - _e175);
    let _e178 = w;
    let _e179 = global.uF;
    z = dot(_e178, _e179);
    let _e183 = z;
    let _e184 = global.uTan;
    let _e192 = b;
    if (_e192 == 0i) {
        local_5 = 1f;
    } else {
        let _e198 = u;
        local_5 = (0.55f * (1f - (_e198 * 0.6f)));
    }
    let _e204 = local_5;
    W = (max(0.034f, (((_e183 * _e184.y) * 2f) * 0.0055f)) * _e204);
    let _e207 = w;
    let _e208 = g;
    let _e210 = g;
    let _e214 = q;
    let _e217 = W;
    w = (_e207 + ((vec3<f32>(_e208.x, 0f, _e210.y) * _e214.y) * _e217));
    let _e220 = w;
    let _e221 = global.uF;
    z = dot(_e220, _e221);
    let _e223 = u;
    let _e224 = q;
    vU = vec2<f32>(_e223, _e224.y);
    let _e227 = w;
    vZ = length(_e227);
    let _e230 = w;
    let _e231 = global.uR;
    let _e233 = w;
    let _e234 = global.uU;
    let _e237 = global.uTan;
    let _e238 = (vec2<f32>(dot(_e230, _e231), dot(_e233, _e234)) / _e237);
    let _e239 = z;
    let _e242 = z;
    gl_Position = vec4<f32>(_e238.x, _e238.y, ((ZA * _e239) + ZB), _e242);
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

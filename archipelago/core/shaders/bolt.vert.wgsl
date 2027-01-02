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
    uLift: f32,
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
    var top: f32;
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

    let _e19 = gl_InstanceIndex_1;
    b = i32(_e19);
    let _e23 = gl_VertexIndex_1;
    sg = (i32(_e23) / 6i);
    let _e48 = gl_VertexIndex_1;
    let _e53 = Q[(i32(_e48) % 6i)];
    q = _e53;
    let _e55 = sg;
    let _e57 = q;
    u = ((f32(_e55) + _e57.x) / 26f);
    let _e64 = global.uLift;
    top = ((1.25f + _e64) + 0.3f);
    let _e69 = global.uB;
    s_2 = _e69.w;
    let _e72 = b;
    if (_e72 == 0i) {
        let _e75 = top;
        local_1 = _e75;
    } else {
        let _e76 = top;
        let _e77 = b;
        if (_e77 == 1i) {
            local = 0.72f;
        } else {
            local = 0.48f;
        }
        let _e83 = local;
        local_1 = (_e76 * _e83);
    }
    let _e86 = local_1;
    y0_ = _e86;
    let _e88 = b;
    if (_e88 == 0i) {
        let _e91 = top;
        local_2 = _e91;
    } else {
        let _e92 = top;
        local_2 = (_e92 * 0.34f);
    }
    let _e96 = local_2;
    len = _e96;
    let _e98 = y0_;
    let _e99 = u;
    let _e100 = len;
    y_2 = (_e98 - (_e99 * _e100));
    let _e104 = y0_;
    let _e105 = s_2;
    let _e106 = zig(_e104, _e105);
    let _e108 = b;
    let _e112 = b;
    if (_e112 == 0i) {
        let _e115 = y_2;
        let _e116 = s_2;
        let _e117 = zig(_e115, _e116);
        local_4 = _e117;
    } else {
        let _e118 = b;
        if (_e118 == 1i) {
            local_3 = 1f;
        } else {
            local_3 = -1f;
        }
        let _e124 = local_3;
        let _e125 = u;
        let _e129 = y_2;
        let _e131 = b;
        let _e135 = s_2;
        let _e136 = zig((_e129 + (9f * f32(_e131))), _e135);
        let _e138 = y0_;
        let _e140 = b;
        let _e144 = s_2;
        let _e145 = zig((_e138 + (9f * f32(_e140))), _e144);
        local_4 = ((((_e124 * _e125) * 0.26f) + _e136) - _e145);
    }
    let _e148 = local_4;
    X = ((_e106 * step(0.5f, f32(_e108))) + _e148);
    let _e151 = global.uB;
    let _e153 = global.uCam;
    f_1 = normalize((_e151.xy - _e153.xz));
    let _e158 = f_1;
    let _e161 = f_1;
    g = vec2<f32>(-(_e158.y), _e161.x);
    let _e165 = global.uB;
    let _e167 = g;
    let _e169 = X;
    let _e172 = y_2;
    let _e173 = global.uB;
    let _e175 = g;
    let _e177 = X;
    let _e181 = global.uCam;
    w = (vec3<f32>((_e165.x + (_e167.x * _e169)), _e172, (_e173.y + (_e175.y * _e177))) - _e181);
    let _e184 = w;
    let _e185 = global.uF;
    z = dot(_e184, _e185);
    let _e189 = z;
    let _e190 = global.uTan;
    let _e198 = b;
    if (_e198 == 0i) {
        local_5 = 1f;
    } else {
        let _e204 = u;
        local_5 = (0.55f * (1f - (_e204 * 0.6f)));
    }
    let _e210 = local_5;
    W = (max(0.034f, (((_e189 * _e190.y) * 2f) * 0.0055f)) * _e210);
    let _e213 = w;
    let _e214 = g;
    let _e216 = g;
    let _e220 = q;
    let _e223 = W;
    w = (_e213 + ((vec3<f32>(_e214.x, 0f, _e216.y) * _e220.y) * _e223));
    let _e226 = w;
    let _e227 = global.uF;
    z = dot(_e226, _e227);
    let _e229 = u;
    let _e230 = q;
    vU = vec2<f32>(_e229, _e230.y);
    let _e233 = w;
    vZ = length(_e233);
    let _e236 = w;
    let _e237 = global.uR;
    let _e239 = w;
    let _e240 = global.uU;
    let _e243 = global.uTan;
    let _e244 = (vec2<f32>(dot(_e236, _e237), dot(_e239, _e240)) / _e243);
    let _e245 = z;
    let _e248 = z;
    gl_Position = vec4<f32>(_e244.x, _e244.y, ((ZA * _e245) + ZB), _e248);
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

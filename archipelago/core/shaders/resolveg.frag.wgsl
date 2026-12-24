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
    uBrush: f32,
    uTan: vec2<f32>,
    uRes: vec2<f32>,
    uW1_: vec2<f32>,
    uW2_: vec2<f32>,
    uShC: vec2<f32>,
    uJit: vec2<f32>,
    uLow: vec2<f32>,
    pTan: vec2<f32>,
    uMove: vec2<f32>,
    uCan: vec2<f32>,
}

struct FragmentOutput {
    @location(0) o: vec4<f32>,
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
@group(1) @binding(16)
var T_tC: texture_2d<f32>;
@group(1) @binding(24)
var T_tH: texture_2d<f32>;
@group(1) @binding(25)
var S_tH: sampler;
var<private> o: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn ray(uv: vec2<f32>) -> vec3<f32> {
    var uv_1: vec2<f32>;
    var n: vec2<f32>;

    uv_1 = uv;
    let _e10 = uv_1;
    let _e16 = global.uTan;
    n = (((_e10 * 2f) - vec2(1f)) * _e16);
    let _e19 = global.uF;
    let _e20 = n;
    let _e22 = global.uR;
    let _e25 = n;
    let _e27 = global.uU;
    return normalize(((_e19 + (_e20.x * _e22)) + (_e25.y * _e27)));
}

fn crisp(uv_2: vec2<f32>) -> vec4<f32> {
    var uv_3: vec2<f32>;
    var p: vec2<f32>;
    var c: vec2<f32>;
    var f: vec2<f32>;
    var w0_: vec2<f32>;
    var w1_: vec2<f32>;
    var w2_: vec2<f32>;
    var w3_: vec2<f32>;
    var w: vec2<f32>;
    var a: vec2<f32>;
    var b: vec2<f32>;
    var d: vec2<f32>;
    var r: vec4<f32>;

    uv_3 = uv_2;
    let _e6 = uv_3;
    let _e7 = global.uRes;
    p = (_e6 * _e7);
    let _e10 = p;
    c = (floor((_e10 - vec2(0.5f))) + vec2(0.5f));
    let _e19 = p;
    let _e20 = c;
    f = (_e19 - _e20);
    let _e23 = f;
    let _e25 = f;
    let _e28 = f;
    w0_ = (_e23 * (vec2(-0.5f) + (_e25 * (vec2(1f) - (0.5f * _e28)))));
    let _e38 = f;
    let _e39 = f;
    let _e43 = f;
    w1_ = (vec2(1f) + ((_e38 * _e39) * (vec2(-2.5f) + (1.5f * _e43))));
    let _e51 = f;
    let _e53 = f;
    let _e56 = f;
    w2_ = (_e51 * (vec2(0.5f) + (_e53 * (vec2(2f) - (1.5f * _e56)))));
    let _e65 = f;
    let _e66 = f;
    let _e70 = f;
    w3_ = ((_e65 * _e66) * (vec2(-0.5f) + (0.5f * _e70)));
    let _e76 = w1_;
    let _e77 = w2_;
    w = (_e76 + _e77);
    let _e80 = c;
    let _e84 = global.uRes;
    a = ((_e80 - vec2(1f)) / _e84);
    let _e87 = c;
    let _e88 = w2_;
    let _e89 = w;
    let _e92 = global.uRes;
    b = ((_e87 + (_e88 / _e89)) / _e92);
    let _e95 = c;
    let _e99 = global.uRes;
    d = ((_e95 + vec2(2f)) / _e99);
    let _e102 = b;
    let _e104 = textureSampleLevel(T_tH, S_tH, _e102, 0f);
    let _e105 = w;
    let _e108 = w;
    let _e111 = a;
    let _e113 = b;
    let _e117 = textureSampleLevel(T_tH, S_tH, vec2<f32>(_e111.x, _e113.y), 0f);
    let _e118 = w0_;
    let _e121 = w;
    let _e125 = d;
    let _e127 = b;
    let _e131 = textureSampleLevel(T_tH, S_tH, vec2<f32>(_e125.x, _e127.y), 0f);
    let _e132 = w3_;
    let _e135 = w;
    let _e139 = b;
    let _e141 = a;
    let _e145 = textureSampleLevel(T_tH, S_tH, vec2<f32>(_e139.x, _e141.y), 0f);
    let _e146 = w;
    let _e149 = w0_;
    let _e153 = b;
    let _e155 = d;
    let _e159 = textureSampleLevel(T_tH, S_tH, vec2<f32>(_e153.x, _e155.y), 0f);
    let _e160 = w;
    let _e163 = w3_;
    r = ((((((_e104 * _e105.x) * _e108.y) + ((_e117 * _e118.x) * _e121.y)) + ((_e131 * _e132.x) * _e135.y)) + ((_e145 * _e146.x) * _e149.y)) + ((_e159 * _e160.x) * _e163.y));
    let _e168 = r;
    let _e169 = w;
    let _e171 = w;
    let _e174 = w0_;
    let _e176 = w3_;
    let _e179 = w;
    let _e183 = w;
    let _e185 = w0_;
    let _e187 = w3_;
    return (_e168 / vec4((((_e169.x * _e171.y) + ((_e174.x + _e176.x) * _e179.y)) + (_e183.x * (_e185.y + _e187.y)))));
}

fn main_1() {
    var uv_4: vec2<f32>;
    var lp: vec2<f32>;
    var ip: vec2<i32>;
    var m1_: vec4<f32> = vec4(0f);
    var m2_: vec4<f32> = vec4(0f);
    var cur: vec4<f32> = vec4(0f);
    var ws: f32 = 0f;
    var y: i32 = -1i;
    var x: i32;
    var q: vec2<i32>;
    var s: vec4<f32>;
    var d_1: vec2<f32>;
    var w_1: f32;
    var sg: vec4<f32>;
    var za: f32;
    var z: f32;
    var wp: vec3<f32>;
    var v: vec3<f32>;
    var f_1: f32;
    var hu: vec2<f32>;
    var bad: bool;
    var h: vec4<f32>;
    var nd: vec2<f32>;
    var k: f32;
    var local: f32;
    var local_1: f32;
    var local_2: vec4<f32>;

    let _e25 = gl_FragCoord_1;
    let _e27 = global.uRes;
    uv_4 = (_e25.xy / _e27);
    let _e30 = uv_4;
    let _e31 = global.uLow;
    let _e33 = global.uJit;
    lp = ((_e30 * _e31) - _e33);
    let _e36 = lp;
    ip = vec2<i32>(floor(_e36));
    loop {
        let _e53 = y;
        if !((_e53 < 2i)) {
            break;
        }
        x = -1i;
        loop {
            let _e62 = x;
            if !((_e62 < 2i)) {
                break;
            }
            {
                let _e69 = ip;
                let _e70 = x;
                let _e71 = y;
                let _e76 = global.uLow;
                q = clamp((_e69 + vec2<i32>(_e70, _e71)), vec2(0i), (vec2<i32>(_e76) - vec2(1i)));
                let _e83 = q;
                let _e85 = textureLoad(T_tC, _e83, 0i);
                s = _e85;
                let _e87 = m1_;
                let _e88 = s;
                m1_ = (_e87 + _e88);
                let _e90 = m2_;
                let _e91 = s;
                let _e92 = s;
                m2_ = (_e90 + (_e91 * _e92));
                let _e95 = ip;
                let _e96 = x;
                let _e97 = y;
                let _e104 = lp;
                d_1 = ((vec2<f32>((_e95 + vec2<i32>(_e96, _e97))) + vec2(0.5f)) - _e104);
                let _e107 = d_1;
                let _e108 = d_1;
                w_1 = exp((-(dot(_e107, _e108)) * 3.6f));
                let _e115 = cur;
                let _e116 = s;
                let _e117 = w_1;
                cur = (_e115 + (_e116 * _e117));
                let _e120 = ws;
                let _e121 = w_1;
                ws = (_e120 + _e121);
            }
            continuing {
                let _e66 = x;
                x = (_e66 + 1i);
            }
        }
        continuing {
            let _e57 = y;
            y = (_e57 + 1i);
        }
    }
    let _e123 = cur;
    let _e124 = ws;
    cur = (_e123 / vec4(_e124));
    let _e127 = m1_;
    m1_ = (_e127 / vec4(9f));
    let _e131 = m2_;
    let _e135 = m1_;
    let _e136 = m1_;
    sg = ((sqrt(max(((_e131 / vec4(9f)) - (_e135 * _e136)), vec4(0f))) * 1.35f) + vec4(0.004f));
    let _e149 = gl_FragCoord_1;
    let _e153 = textureLoad(T_tC, vec2<i32>(_e149.xy), 0i);
    za = _e153.w;
    let _e156 = za;
    z = abs(_e156);
    let _e159 = global.uCam;
    let _e160 = uv_4;
    let _e161 = ray(_e160);
    let _e162 = z;
    wp = (_e159 + (_e161 * _e162));
    let _e166 = wp;
    let _e168 = global.uMove;
    let _e169 = (_e166.xz - _e168);
    wp.x = _e169.x;
    wp.z = _e169.y;
    let _e174 = wp;
    let _e175 = global.pCam;
    v = (_e174 - _e175);
    let _e178 = v;
    let _e179 = global.pF;
    f_1 = dot(_e178, _e179);
    let _e182 = v;
    let _e183 = global.pR;
    let _e185 = v;
    let _e186 = global.pU;
    let _e189 = f_1;
    let _e192 = global.pTan;
    hu = ((((vec2<f32>(dot(_e182, _e183), dot(_e185, _e186)) / vec2(_e189)) / _e192) * 0.5f) + vec2(0.5f));
    let _e200 = global.uReset;
    let _e203 = f_1;
    let _e207 = hu;
    bad = (((_e200 > 0.5f) || (_e203 < 0f)) || any((abs((_e207 - vec2(0.5f))) > vec2(0.5f))));
    let _e218 = hu;
    let _e219 = crisp(_e218);
    let _e220 = m1_;
    let _e221 = sg;
    let _e223 = m1_;
    let _e224 = sg;
    h = clamp(_e219, (_e220 - _e221), (_e223 + _e224));
    let _e228 = lp;
    nd = (fract(_e228) - vec2(0.5f));
    let _e236 = nd;
    let _e237 = nd;
    k = mix(0.05f, 0.16f, exp((-(dot(_e236, _e237)) * 5f)));
    let _e245 = za;
    if (_e245 < 0f) {
        local_1 = 0.34f;
    } else {
        let _e249 = za;
        if (_e249 > 499f) {
            local = 0.14f;
        } else {
            local = 0.06f;
        }
        let _e255 = local;
        local_1 = _e255;
    }
    let _e257 = local_1;
    k = _e257;
    let _e258 = sg;
    sg = (_e258 * 1.25f);
    let _e261 = bad;
    if _e261 {
        let _e262 = cur;
        local_2 = _e262;
    } else {
        let _e263 = h;
        let _e264 = cur;
        let _e265 = k;
        local_2 = mix(_e263, _e264, vec4(_e265));
    }
    let _e269 = local_2;
    o = _e269;
    return;
}

@fragment
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e3 = o;
    return FragmentOutput(_e3);
}

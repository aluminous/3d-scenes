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
@group(1) @binding(18)
var T_tD: texture_2d<f32>;
@group(1) @binding(19)
var S_tD: sampler;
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
    var z: f32;
    var wp: vec3<f32>;
    var v: vec3<f32>;
    var f_1: f32;
    var hu: vec2<f32>;
    var bad: bool;
    var h: vec4<f32>;
    var nd: vec2<f32>;
    var k: f32;
    var local: vec4<f32>;

    let _e27 = gl_FragCoord_1;
    let _e29 = global.uRes;
    uv_4 = (_e27.xy / _e29);
    let _e32 = uv_4;
    let _e33 = global.uLow;
    let _e35 = global.uJit;
    lp = ((_e32 * _e33) - _e35);
    let _e38 = lp;
    ip = vec2<i32>(floor(_e38));
    loop {
        let _e55 = y;
        if !((_e55 < 2i)) {
            break;
        }
        x = -1i;
        loop {
            let _e64 = x;
            if !((_e64 < 2i)) {
                break;
            }
            {
                let _e71 = ip;
                let _e72 = x;
                let _e73 = y;
                let _e78 = global.uLow;
                q = clamp((_e71 + vec2<i32>(_e72, _e73)), vec2(0i), (vec2<i32>(_e78) - vec2(1i)));
                let _e85 = q;
                let _e87 = textureLoad(T_tC, _e85, 0i);
                s = _e87;
                let _e89 = m1_;
                let _e90 = s;
                m1_ = (_e89 + _e90);
                let _e92 = m2_;
                let _e93 = s;
                let _e94 = s;
                m2_ = (_e92 + (_e93 * _e94));
                let _e97 = ip;
                let _e98 = x;
                let _e99 = y;
                let _e106 = lp;
                d_1 = ((vec2<f32>((_e97 + vec2<i32>(_e98, _e99))) + vec2(0.5f)) - _e106);
                let _e109 = d_1;
                let _e110 = d_1;
                w_1 = exp((-(dot(_e109, _e110)) * 3.6f));
                let _e117 = cur;
                let _e118 = s;
                let _e119 = w_1;
                cur = (_e117 + (_e118 * _e119));
                let _e122 = ws;
                let _e123 = w_1;
                ws = (_e122 + _e123);
            }
            continuing {
                let _e68 = x;
                x = (_e68 + 1i);
            }
        }
        continuing {
            let _e59 = y;
            y = (_e59 + 1i);
        }
    }
    let _e125 = cur;
    let _e126 = ws;
    cur = (_e125 / vec4(_e126));
    let _e129 = m1_;
    m1_ = (_e129 / vec4(9f));
    let _e133 = m2_;
    let _e137 = m1_;
    let _e138 = m1_;
    sg = ((sqrt(max(((_e133 / vec4(9f)) - (_e137 * _e138)), vec4(0f))) * 1.35f) + vec4(0.004f));
    let _e151 = uv_4;
    let _e153 = textureSampleLevel(T_tD, S_tD, _e151, 0f);
    z = _e153.x;
    let _e156 = global.uCam;
    let _e157 = uv_4;
    let _e158 = ray(_e157);
    let _e159 = z;
    wp = (_e156 + (_e158 * _e159));
    let _e163 = wp;
    let _e165 = global.uMove;
    let _e166 = (_e163.xz - _e165);
    wp.x = _e166.x;
    wp.z = _e166.y;
    let _e171 = wp;
    let _e172 = global.pCam;
    v = (_e171 - _e172);
    let _e175 = v;
    let _e176 = global.pF;
    f_1 = dot(_e175, _e176);
    let _e179 = v;
    let _e180 = global.pR;
    let _e182 = v;
    let _e183 = global.pU;
    let _e186 = f_1;
    let _e189 = global.pTan;
    hu = ((((vec2<f32>(dot(_e179, _e180), dot(_e182, _e183)) / vec2(_e186)) / _e189) * 0.5f) + vec2(0.5f));
    let _e197 = global.uReset;
    let _e200 = f_1;
    let _e204 = hu;
    bad = (((_e197 > 0.5f) || (_e200 < 0f)) || any((abs((_e204 - vec2(0.5f))) > vec2(0.5f))));
    let _e215 = hu;
    let _e216 = crisp(_e215);
    let _e217 = m1_;
    let _e218 = sg;
    let _e220 = m1_;
    let _e221 = sg;
    h = clamp(_e216, (_e217 - _e218), (_e220 + _e221));
    let _e225 = lp;
    nd = (fract(_e225) - vec2(0.5f));
    let _e233 = nd;
    let _e234 = nd;
    k = mix(0.05f, 0.16f, exp((-(dot(_e233, _e234)) * 5f)));
    let _e242 = bad;
    if _e242 {
        let _e243 = cur;
        local = _e243;
    } else {
        let _e244 = h;
        let _e245 = cur;
        let _e246 = k;
        local = mix(_e244, _e245, vec4(_e246));
    }
    let _e250 = local;
    o = _e250;
    return;
}

@fragment
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e3 = o;
    return FragmentOutput(_e3);
}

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

struct FragmentOutput {
    @location(0) o: vec4<f32>,
}

const SHR: f32 = 24f;
const ZN: f32 = 0.2f;
const ZF: f32 = 95f;
const ZA: f32 = 1.0042193f;
const ZB: f32 = -0.40084386f;
const MG: vec3<f32> = vec3<f32>(0.7071f, -0.169f, -0.6866f);
const MC: vec3<f32> = vec3<f32>(-0.5432f, 0.481f, -0.688f);

@group(0) @binding(0)
var<uniform> global: GlobalsB;
@group(1) @binding(4)
var T_tW: texture_2d<f32>;
@group(1) @binding(5)
var S_tW: sampler;
@group(1) @binding(28)
var T_t3_: texture_3d<f32>;
@group(1) @binding(29)
var S_t3_: sampler;
var<private> gT: f32 = 0f;
var<private> gH: f32 = 0f;
var<private> gR: f32 = 0f;
var<private> gP: f32 = 0.7f;
var<private> gW: vec4<f32> = vec4(0f);
var<private> o: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn fieldW(p: vec3<f32>, w: vec4<f32>, fine: i32, lod: f32) -> f32 {
    var p_1: vec3<f32>;
    var w_1: vec4<f32>;
    var fine_1: i32;
    var lod_1: f32;
    var h: f32;
    var hh: f32;
    var d: f32;
    var q: vec3<f32>;
    var n: vec4<f32>;
    var am: f32;
    var cr: f32;
    var m: vec4<f32>;

    p_1 = p;
    w_1 = w;
    fine_1 = fine;
    lod_1 = lod;
    let _e22 = p_1;
    let _e25 = global.uLift;
    let _e29 = global.uLift;
    let _e32 = global.uLift;
    h = ((_e22.y - (1.25f + _e25)) / ((4.75f + _e29) - (1.25f + _e32)));
    let _e37 = h;
    let _e40 = h;
    if ((_e37 < 0f) || (_e40 > 1f)) {
        return -0.3f;
    }
    let _e45 = h;
    let _e48 = w_1;
    hh = (_e45 / mix(0.2f, 1f, _e48.y));
    let _e53 = hh;
    gH = _e53;
    let _e54 = w_1;
    gT = _e54.y;
    let _e56 = w_1;
    gR = _e56.z;
    let _e58 = w_1;
    let _e60 = global.uCover;
    let _e65 = hh;
    let _e66 = hh;
    let _e68 = hh;
    let _e78 = h;
    d = ((((_e58.x + _e60) - 0.63f) - (0.4f * min(((_e65 * _e66) * sqrt(_e68)), 2f))) - (0.26f * smoothstep(0.06f, 0f, _e78)));
    let _e83 = d;
    if (_e83 < -0.36f) {
        let _e86 = d;
        return (_e86 + 0.12f);
    }
    let _e89 = p_1;
    q = _e89;
    let _e91 = q;
    let _e93 = global.uW2_;
    let _e94 = (_e91.xz - _e93);
    q.x = _e94.x;
    q.z = _e94.y;
    let _e100 = q;
    let _e102 = global.uLift;
    let _e106 = global.uT;
    q.y = (((_e100.y - _e102) * 0.86f) - (_e106 * 0.009f));
    let _e110 = q;
    let _e114 = lod_1;
    let _e115 = textureSampleLevel(T_t3_, S_t3_, (_e110 / vec3(5.2f)), _e114);
    n = _e115;
    let _e121 = d;
    am = mix(0.45f, 1f, smoothstep(-0.1f, 0.14f, _e121));
    let _e127 = hh;
    cr = smoothstep(0.05f, 0.55f, _e127);
    let _e130 = d;
    let _e131 = am;
    let _e132 = n;
    let _e138 = n;
    let _e145 = n;
    let _e151 = cr;
    d = (_e130 + (_e131 * ((((_e132.x - 0.68f) * 0.37f) + ((_e138.y - 0.68f) * 0.23f)) + ((_e145.z - 0.68f) * mix(0.05f, 0.095f, _e151)))));
    let _e157 = fine_1;
    let _e160 = d;
    if ((_e157 > 0i) && (_e160 > -0.14f)) {
        {
            let _e164 = q;
            let _e172 = lod_1;
            let _e174 = lod_1;
            let _e177 = textureSampleLevel(T_t3_, S_t3_, ((_e164.zxy / vec3(1.37f)) + vec3(0.3f)), (_e172 + max(0f, _e174)));
            m = _e177;
            let _e179 = d;
            let _e182 = cr;
            let _e184 = n;
            let _e190 = m;
            let _e197 = m;
            let _e204 = m;
            d = (_e179 + (mix(0.45f, 1f, _e182) * (((((_e184.w - 0.66f) * 0.044f) + ((_e190.y - 0.66f) * 0.046f)) + ((_e197.z - 0.66f) * 0.031f)) + ((_e204.w - 0.66f) * 0.016f))));
            let _e213 = n;
            let _e217 = n;
            let _e222 = m;
            gP = (((_e213.y * 0.45f) + (_e217.z * 0.35f)) + (_e222.y * 0.2f));
        }
    }
    let _e227 = d;
    return _e227;
}

fn field(p_2: vec3<f32>, fine_2: i32, lod_2: f32) -> f32 {
    var p_3: vec3<f32>;
    var fine_3: i32;
    var lod_3: f32;

    p_3 = p_2;
    fine_3 = fine_2;
    lod_3 = lod_2;
    let _e13 = p_3;
    let _e16 = global.uLift;
    let _e19 = p_3;
    let _e22 = global.uLift;
    if ((_e13.y < (1.25f + _e16)) || (_e19.y > (4.75f + _e22))) {
        return -0.3f;
    }
    let _e27 = p_3;
    let _e29 = global.uW1_;
    let _e35 = textureSampleLevel(T_tW, S_tW, ((_e27.xz - _e29) / vec2(38f)), 0f);
    gW = _e35;
    let _e36 = p_3;
    let _e37 = gW;
    let _e38 = fine_3;
    let _e39 = lod_3;
    let _e40 = fieldW(_e36, _e37, _e38, _e39);
    return _e40;
}

fn main_1() {
    var q_1: vec2<f32>;
    var l: vec3<f32>;
    var l1_: vec3<f32>;
    var local: i32;
    var local_1: i32;
    var N: i32;
    var od: f32 = 0f;
    var ds: f32;
    var top: f32;
    var bot: f32;
    var pr: f32 = -0.3f;
    var i: i32 = 0i;
    var y: f32;
    var p_4: vec3<f32>;
    var d_1: f32;

    let _e9 = global.uShC;
    let _e10 = gl_FragCoord_1;
    q_1 = (_e9 + ((((_e10.xy / vec2(768f)) * 2f) - vec2(1f)) * SHR));
    let _e23 = global.uL;
    let _e25 = global.uL;
    let _e29 = global.uL;
    l = normalize(vec3<f32>(_e23.x, max(_e25.y, 0.2f), _e29.z));
    let _e34 = global.uL;
    let _e36 = global.uL;
    let _e41 = (_e34.xz / vec2(max(_e36.y, 0.2f)));
    l1_ = vec3<f32>(_e41.x, _e41.y, 1f).xzy;
    let _e48 = global.uL;
    if (_e48.y < 0.34f) {
        local_1 = 44i;
    } else {
        let _e53 = global.uL;
        if (_e53.y < 0.6f) {
            local = 28i;
        } else {
            local = 18i;
        }
        let _e60 = local;
        local_1 = _e60;
    }
    let _e62 = local_1;
    N = _e62;
    let _e67 = global.uLift;
    let _e70 = global.uLift;
    let _e73 = N;
    ds = (((4.75f + _e67) - (1.25f + _e70)) / f32(_e73));
    let _e78 = global.uLift;
    top = (1.25f + _e78);
    let _e82 = global.uLift;
    bot = (1.25f + _e82);
    loop {
        let _e89 = i;
        let _e90 = N;
        if !((_e89 < _e90)) {
            break;
        }
        {
            let _e97 = global.uLift;
            let _e99 = ds;
            let _e100 = i;
            y = ((4.75f + _e97) - (_e99 * (f32(_e100) + 0.5f)));
            let _e107 = q_1;
            let _e109 = q_1;
            let _e113 = l1_;
            let _e114 = y;
            p_4 = (vec3<f32>(_e107.x, 0f, _e109.y) + (_e113 * _e114));
            let _e118 = p_4;
            let _e121 = field(_e118, 0i, 1f);
            d_1 = _e121;
            let _e123 = d_1;
            if (_e123 > 0f) {
                {
                    let _e126 = top;
                    let _e128 = global.uLift;
                    if (_e126 <= (1.25f + _e128)) {
                        let _e131 = y;
                        let _e132 = ds;
                        let _e133 = d_1;
                        let _e134 = d_1;
                        let _e135 = pr;
                        top = (_e131 + (_e132 * clamp((_e133 / (_e134 - _e135)), 0f, 1f)));
                    }
                    let _e143 = y;
                    let _e144 = ds;
                    bot = (_e143 - (_e144 * 0.5f));
                    let _e148 = od;
                    let _e149 = d_1;
                    let _e152 = ds;
                    od = (_e148 + (min(_e149, 0.25f) * _e152));
                }
            }
            let _e155 = d_1;
            pr = min(_e155, -0.001f);
        }
        continuing {
            let _e93 = i;
            i = (_e93 + 1i);
        }
    }
    let _e158 = od;
    let _e163 = top;
    let _e164 = bot;
    let _e165 = od;
    o = vec4<f32>(exp((-(_e158) * 34f)), _e163, _e164, _e165);
    return;
}

@fragment
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e3 = o;
    return FragmentOutput(_e3);
}

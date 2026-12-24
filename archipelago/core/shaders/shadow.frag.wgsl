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
var<private> o: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn field(p: vec3<f32>, fine: i32, lod: f32) -> f32 {
    var p_1: vec3<f32>;
    var fine_1: i32;
    var lod_1: f32;
    var h: f32;
    var w: vec4<f32>;
    var hh: f32;
    var d: f32;
    var q: vec3<f32>;
    var n: vec4<f32>;
    var am: f32;
    var cr: f32;
    var m: vec4<f32>;

    p_1 = p;
    fine_1 = fine;
    lod_1 = lod;
    let _e23 = p_1;
    h = ((_e23.y - CB) / 3.5f);
    let _e29 = h;
    let _e32 = h;
    if ((_e29 < 0f) || (_e32 > 1f)) {
        return -0.3f;
    }
    let _e37 = p_1;
    let _e39 = global.uW1_;
    let _e45 = textureSampleLevel(T_tW, S_tW, ((_e37.xz - _e39) / vec2(38f)), 0f);
    w = _e45;
    let _e47 = h;
    let _e50 = w;
    hh = (_e47 / mix(0.2f, 1f, _e50.y));
    let _e55 = hh;
    gH = _e55;
    let _e56 = w;
    gT = _e56.y;
    let _e58 = w;
    gR = _e58.z;
    let _e60 = w;
    let _e62 = global.uCover;
    let _e67 = hh;
    let _e68 = hh;
    let _e70 = hh;
    let _e80 = h;
    d = ((((_e60.x + _e62) - 0.63f) - (0.4f * min(((_e67 * _e68) * sqrt(_e70)), 2f))) - (0.26f * smoothstep(0.06f, 0f, _e80)));
    let _e85 = d;
    if (_e85 < -0.36f) {
        let _e88 = d;
        return (_e88 + 0.12f);
    }
    let _e91 = p_1;
    q = _e91;
    let _e93 = q;
    let _e95 = global.uW2_;
    let _e96 = (_e93.xz - _e95);
    q.x = _e96.x;
    q.z = _e96.y;
    let _e102 = q;
    let _e106 = global.uT;
    q.y = ((_e102.y * 0.86f) - (_e106 * 0.009f));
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

fn main_1() {
    var q_1: vec2<f32>;
    var l: vec3<f32>;
    var l1_: vec3<f32>;
    var local: i32;
    var local_1: i32;
    var N: i32;
    var od: f32 = 0f;
    var ds: f32;
    var top: f32 = CB;
    var bot: f32 = CB;
    var pr: f32 = -0.3f;
    var i: i32 = 0i;
    var y: f32;
    var p_2: vec3<f32>;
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
    let _e67 = N;
    ds = (3.5f / f32(_e67));
    loop {
        let _e77 = i;
        let _e78 = N;
        if !((_e77 < _e78)) {
            break;
        }
        {
            let _e84 = ds;
            let _e85 = i;
            y = (CT - (_e84 * (f32(_e85) + 0.5f)));
            let _e92 = q_1;
            let _e94 = q_1;
            let _e98 = l1_;
            let _e99 = y;
            p_2 = (vec3<f32>(_e92.x, 0f, _e94.y) + (_e98 * _e99));
            let _e103 = p_2;
            let _e106 = field(_e103, 0i, 1f);
            d_1 = _e106;
            let _e108 = d_1;
            if (_e108 > 0f) {
                {
                    let _e111 = top;
                    if (_e111 <= CB) {
                        let _e113 = y;
                        let _e114 = ds;
                        let _e115 = d_1;
                        let _e116 = d_1;
                        let _e117 = pr;
                        top = (_e113 + (_e114 * clamp((_e115 / (_e116 - _e117)), 0f, 1f)));
                    }
                    let _e125 = y;
                    let _e126 = ds;
                    bot = (_e125 - (_e126 * 0.5f));
                    let _e130 = od;
                    let _e131 = d_1;
                    let _e134 = ds;
                    od = (_e130 + (min(_e131, 0.25f) * _e134));
                }
            }
            let _e137 = d_1;
            pr = min(_e137, -0.001f);
        }
        continuing {
            let _e81 = i;
            i = (_e81 + 1i);
        }
    }
    let _e140 = od;
    let _e145 = top;
    let _e146 = bot;
    let _e147 = od;
    o = vec4<f32>(exp((-(_e140) * 34f)), _e145, _e146, _e147);
    return;
}

@fragment
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e3 = o;
    return FragmentOutput(_e3);
}

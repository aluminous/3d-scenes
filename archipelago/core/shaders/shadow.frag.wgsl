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
    let _e21 = p_1;
    h = ((_e21.y - CB) / 3.5f);
    let _e27 = h;
    let _e30 = h;
    if ((_e27 < 0f) || (_e30 > 1f)) {
        return -0.3f;
    }
    let _e35 = h;
    let _e38 = w_1;
    hh = (_e35 / mix(0.2f, 1f, _e38.y));
    let _e43 = hh;
    gH = _e43;
    let _e44 = w_1;
    gT = _e44.y;
    let _e46 = w_1;
    gR = _e46.z;
    let _e48 = w_1;
    let _e50 = global.uCover;
    let _e55 = hh;
    let _e56 = hh;
    let _e58 = hh;
    let _e68 = h;
    d = ((((_e48.x + _e50) - 0.63f) - (0.4f * min(((_e55 * _e56) * sqrt(_e58)), 2f))) - (0.26f * smoothstep(0.06f, 0f, _e68)));
    let _e73 = d;
    if (_e73 < -0.36f) {
        let _e76 = d;
        return (_e76 + 0.12f);
    }
    let _e79 = p_1;
    q = _e79;
    let _e81 = q;
    let _e83 = global.uW2_;
    let _e84 = (_e81.xz - _e83);
    q.x = _e84.x;
    q.z = _e84.y;
    let _e90 = q;
    let _e94 = global.uT;
    q.y = ((_e90.y * 0.86f) - (_e94 * 0.009f));
    let _e98 = q;
    let _e102 = lod_1;
    let _e103 = textureSampleLevel(T_t3_, S_t3_, (_e98 / vec3(5.2f)), _e102);
    n = _e103;
    let _e109 = d;
    am = mix(0.45f, 1f, smoothstep(-0.1f, 0.14f, _e109));
    let _e115 = hh;
    cr = smoothstep(0.05f, 0.55f, _e115);
    let _e118 = d;
    let _e119 = am;
    let _e120 = n;
    let _e126 = n;
    let _e133 = n;
    let _e139 = cr;
    d = (_e118 + (_e119 * ((((_e120.x - 0.68f) * 0.37f) + ((_e126.y - 0.68f) * 0.23f)) + ((_e133.z - 0.68f) * mix(0.05f, 0.095f, _e139)))));
    let _e145 = fine_1;
    let _e148 = d;
    if ((_e145 > 0i) && (_e148 > -0.14f)) {
        {
            let _e152 = q;
            let _e160 = lod_1;
            let _e162 = lod_1;
            let _e165 = textureSampleLevel(T_t3_, S_t3_, ((_e152.zxy / vec3(1.37f)) + vec3(0.3f)), (_e160 + max(0f, _e162)));
            m = _e165;
            let _e167 = d;
            let _e170 = cr;
            let _e172 = n;
            let _e178 = m;
            let _e185 = m;
            let _e192 = m;
            d = (_e167 + (mix(0.45f, 1f, _e170) * (((((_e172.w - 0.66f) * 0.044f) + ((_e178.y - 0.66f) * 0.046f)) + ((_e185.z - 0.66f) * 0.031f)) + ((_e192.w - 0.66f) * 0.016f))));
            let _e201 = n;
            let _e205 = n;
            let _e210 = m;
            gP = (((_e201.y * 0.45f) + (_e205.z * 0.35f)) + (_e210.y * 0.2f));
        }
    }
    let _e215 = d;
    return _e215;
}

fn field(p_2: vec3<f32>, fine_2: i32, lod_2: f32) -> f32 {
    var p_3: vec3<f32>;
    var fine_3: i32;
    var lod_3: f32;

    p_3 = p_2;
    fine_3 = fine_2;
    lod_3 = lod_2;
    let _e13 = p_3;
    let _e16 = p_3;
    if ((_e13.y < CB) || (_e16.y > CT)) {
        return -0.3f;
    }
    let _e21 = p_3;
    let _e23 = global.uW1_;
    let _e29 = textureSampleLevel(T_tW, S_tW, ((_e21.xz - _e23) / vec2(38f)), 0f);
    gW = _e29;
    let _e30 = p_3;
    let _e31 = gW;
    let _e32 = fine_3;
    let _e33 = lod_3;
    let _e34 = fieldW(_e30, _e31, _e32, _e33);
    return _e34;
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
            p_4 = (vec3<f32>(_e92.x, 0f, _e94.y) + (_e98 * _e99));
            let _e103 = p_4;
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

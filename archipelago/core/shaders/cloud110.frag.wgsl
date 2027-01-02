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
    @location(1) oD: vec4<f32>,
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
@group(1) @binding(0)
var T_tT: texture_2d<f32>;
@group(1) @binding(1)
var S_tT: sampler;
@group(1) @binding(2)
var T_tN: texture_2d<f32>;
@group(1) @binding(3)
var S_tN: sampler;
@group(1) @binding(4)
var T_tW: texture_2d<f32>;
@group(1) @binding(5)
var S_tW: sampler;
@group(1) @binding(8)
var T_tS: texture_2d<f32>;
@group(1) @binding(9)
var S_tS: sampler;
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
var<private> oD: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn sat(x: f32) -> f32 {
    var x_1: f32;

    x_1 = x;
    let _e2 = x_1;
    return clamp(_e2, 0f, 1f);
}

fn shafts(i: i32, s: vec2<f32>, u: f32, lo: f32) -> vec3<f32> {
    var i_1: i32;
    var s_1: vec2<f32>;
    var u_1: f32;
    var lo_1: f32;
    var tau: f32;
    var sd: f32;
    var g: vec4<f32>;
    var n: vec4<f32>;
    var b: f32;
    var rr: f32;
    var rim: f32;
    var e: f32;

    i_1 = i;
    s_1 = s;
    u_1 = u;
    lo_1 = lo;
    let _e16 = s_1;
    let _e18 = i_1;
    let _e20 = global.uSq[_e18];
    let _e24 = u_1;
    let _e26 = u_1;
    if (length(_e16) > (_e20.z * (2.05f + ((0.27f * _e24) * _e26)))) {
        return vec3<f32>(0f, 0f, 9f);
    }
    let _e35 = global.uT;
    let _e36 = u_1;
    tau = (_e35 - (_e36 * 11f));
    let _e41 = i_1;
    let _e43 = global.uSr[_e41];
    sd = _e43.w;
    let _e46 = s_1;
    let _e50 = sd;
    let _e56 = textureSampleLevel(T_tN, S_tN, ((_e46 / vec2(5.3f)) + vec2((_e50 * 0.37f))), 2f);
    g = _e56;
    let _e58 = s_1;
    let _e59 = g;
    let _e64 = u_1;
    s_1 = (_e58 + (((_e59.xw - vec2(0.5f)) * _e64) * vec2<f32>(1.1f, 0.8f)));
    let _e71 = s_1;
    let _e75 = tau;
    let _e81 = sd;
    let _e84 = lo_1;
    let _e85 = textureSampleLevel(T_tN, S_tN, (((_e71 + (vec2<f32>(0.023f, -0.012f) * _e75)) / vec2(2.9f)) + vec2(_e81)), _e84);
    n = _e85;
    let _e87 = s_1;
    let _e94 = tau;
    let _e97 = sd;
    let _e103 = textureSampleLevel(T_tN, S_tN, (((_e87 / vec2(3.7f)) - (vec2<f32>(0.006f, 0.009f) * _e94)) + vec2((_e97 * 0.5f))), 1f);
    b = _e103.x;
    let _e106 = s_1;
    let _e108 = i_1;
    let _e110 = global.uSq[_e108];
    let _e114 = u_1;
    let _e116 = u_1;
    rr = (length(_e106) / (_e110.z * (1.1f + ((0.18f * _e114) * _e116))));
    let _e124 = rr;
    rim = smoothstep(0.05f, 0.8f, _e124);
    let _e129 = rr;
    let _e130 = n;
    let _e136 = b;
    let _e142 = rim;
    let _e148 = rr;
    e = (smoothstep(1.42f, 0.45f, (_e129 + ((((_e130.x - 0.5f) * 2.2f) + ((_e136 - 0.5f) * 2.6f)) * _e142))) * smoothstep(1.5f, 0.88f, _e148));
    let _e152 = e;
    let _e158 = n;
    let _e162 = n;
    let _e167 = b;
    let _e173 = rim;
    let _e182 = u_1;
    let _e188 = n;
    let _e191 = rr;
    return vec3<f32>((_e152 * mix(0.85f, (0.42f + (0.85f * smoothstep(0.43f, 0.6f, ((((_e158.x * 0.5f) + (_e162.w * 0.12f)) + (_e167 * 0.38f)) + (0.07f * (1f - _e173)))))), smoothstep(0f, 0.45f, _e182))), smoothstep(0.4f, 0.62f, _e188.w), _e191);
}

fn lean(i_2: i32, u_2: f32) -> vec2<f32> {
    var i_3: i32;
    var u_3: f32;

    i_3 = i_2;
    u_3 = u_2;
    let _e8 = i_3;
    let _e10 = global.uSl[_e8];
    let _e13 = global.uLift;
    let _e16 = u_3;
    let _e20 = u_3;
    return (((_e10.xy * (1.25f + _e13)) * _e16) * (0.45f + (0.55f * _e20)));
}

fn flashAt(p: vec3<f32>) -> vec3<f32> {
    var p_1: vec3<f32>;
    var c: vec3<f32> = vec3(0f);
    var i_4: i32 = 0i;
    var e_1: vec3<f32>;

    p_1 = p;
    loop {
        let _e15 = i_4;
        if !((_e15 < 5i)) {
            break;
        }
        let _e22 = i_4;
        let _e24 = global.uSr[_e22];
        if (_e24.z > 0.004f) {
            {
                let _e28 = p_1;
                let _e29 = i_4;
                let _e31 = global.uSq[_e29];
                let _e33 = i_4;
                let _e35 = global.uSl[_e33];
                let _e39 = global.uLift;
                let _e41 = i_4;
                let _e43 = global.uSq[_e41];
                let _e45 = i_4;
                let _e47 = global.uSl[_e45];
                e_1 = (_e28 - vec3<f32>((_e31.x + _e35.z), (1.8f + _e39), (_e43.y + _e47.w)));
                let _e53 = c;
                let _e54 = i_4;
                let _e56 = global.uSr[_e54];
                let _e63 = e_1;
                let _e64 = e_1;
                let _e67 = i_4;
                let _e69 = global.uSr[_e67];
                let _e71 = i_4;
                let _e73 = global.uSr[_e71];
                c = (_e53 + ((_e56.z * vec3<f32>(0.42f, 0.56f, 1.2f)) * exp((-(dot(_e63, _e64)) / ((_e69.x * _e73.x) * 0.42f)))));
            }
        }
        continuing {
            let _e19 = i_4;
            i_4 = (_e19 + 1i);
        }
    }
    let _e82 = c;
    return _e82;
}

fn ray(uv: vec2<f32>) -> vec3<f32> {
    var uv_1: vec2<f32>;
    var n_1: vec2<f32>;

    uv_1 = uv;
    let _e10 = uv_1;
    let _e16 = global.uTan;
    n_1 = (((_e10 * 2f) - vec2(1f)) * _e16);
    let _e19 = global.uF;
    let _e20 = n_1;
    let _e22 = global.uR;
    let _e25 = n_1;
    let _e27 = global.uU;
    return normalize(((_e19 + (_e20.x * _e22)) + (_e25.y * _e27)));
}

fn ign(p_2: vec2<f32>) -> f32 {
    var p_3: vec2<f32>;

    p_3 = p_2;
    let _e3 = p_3;
    return fract((52.982918f * fract(dot(_e3, vec2<f32>(0.06711056f, 0.00583715f)))));
}

fn fieldW(p_4: vec3<f32>, w: vec4<f32>, fine: i32, lod: f32) -> f32 {
    var p_5: vec3<f32>;
    var w_1: vec4<f32>;
    var fine_1: i32;
    var lod_1: f32;
    var h: f32;
    var hh: f32;
    var d: f32;
    var q: vec3<f32>;
    var n_2: vec4<f32>;
    var am: f32;
    var cr: f32;
    var m: vec4<f32>;

    p_5 = p_4;
    w_1 = w;
    fine_1 = fine;
    lod_1 = lod;
    let _e22 = p_5;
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
    let _e89 = p_5;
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
    n_2 = _e115;
    let _e121 = d;
    am = mix(0.45f, 1f, smoothstep(-0.1f, 0.14f, _e121));
    let _e127 = hh;
    cr = smoothstep(0.05f, 0.55f, _e127);
    let _e130 = d;
    let _e131 = am;
    let _e132 = n_2;
    let _e138 = n_2;
    let _e145 = n_2;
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
            let _e184 = n_2;
            let _e190 = m;
            let _e197 = m;
            let _e204 = m;
            d = (_e179 + (mix(0.45f, 1f, _e182) * (((((_e184.w - 0.66f) * 0.044f) + ((_e190.y - 0.66f) * 0.046f)) + ((_e197.z - 0.66f) * 0.031f)) + ((_e204.w - 0.66f) * 0.016f))));
            let _e213 = n_2;
            let _e217 = n_2;
            let _e222 = m;
            gP = (((_e213.y * 0.45f) + (_e217.z * 0.35f)) + (_e222.y * 0.2f));
        }
    }
    let _e227 = d;
    return _e227;
}

fn field(p_6: vec3<f32>, fine_2: i32, lod_2: f32) -> f32 {
    var p_7: vec3<f32>;
    var fine_3: i32;
    var lod_3: f32;

    p_7 = p_6;
    fine_3 = fine_2;
    lod_3 = lod_2;
    let _e13 = p_7;
    let _e16 = global.uLift;
    let _e19 = p_7;
    let _e22 = global.uLift;
    if ((_e13.y < (1.25f + _e16)) || (_e19.y > (4.75f + _e22))) {
        return -0.3f;
    }
    let _e27 = p_7;
    let _e29 = global.uW1_;
    let _e35 = textureSampleLevel(T_tW, S_tW, ((_e27.xz - _e29) / vec2(38f)), 0f);
    gW = _e35;
    let _e36 = p_7;
    let _e37 = gW;
    let _e38 = fine_3;
    let _e39 = lod_3;
    let _e40 = fieldW(_e36, _e37, _e38, _e39);
    return _e40;
}

fn cloudSh(p_8: vec3<f32>) -> f32 {
    var p_9: vec3<f32>;
    var q_1: vec2<f32>;
    var u_4: vec2<f32>;
    var e_2: vec2<f32>;

    p_9 = p_8;
    let _e8 = p_9;
    let _e10 = global.uL;
    let _e12 = global.uL;
    let _e18 = p_9;
    q_1 = (_e8.xz - ((_e10.xz / vec2(max(_e12.y, 0.2f))) * _e18.y));
    let _e23 = q_1;
    let _e24 = global.uShC;
    u_4 = ((((_e23 - _e24) / vec2(24f)) * 0.5f) + vec2(0.5f));
    let _e39 = u_4;
    e_2 = smoothstep(vec2(0.5f), vec2(0.42f), abs((_e39 - vec2(0.5f))));
    let _e47 = u_4;
    let _e49 = textureSampleLevel(T_tS, S_tS, _e47, 0f);
    let _e51 = e_2;
    let _e53 = e_2;
    return mix(0.7f, _e49.x, (_e51.x * _e53.y));
}

fn cloudOD(p_10: vec3<f32>) -> f32 {
    var p_11: vec3<f32>;
    var q_2: vec2<f32>;
    var u_5: vec2<f32>;
    var e_3: vec2<f32>;
    var b_1: vec4<f32>;

    p_11 = p_10;
    let _e8 = p_11;
    let _e10 = global.uL;
    let _e12 = global.uL;
    let _e18 = p_11;
    q_2 = (_e8.xz - ((_e10.xz / vec2(max(_e12.y, 0.2f))) * _e18.y));
    let _e23 = q_2;
    let _e24 = global.uShC;
    u_5 = ((((_e23 - _e24) / vec2(24f)) * 0.5f) + vec2(0.5f));
    let _e39 = u_5;
    e_3 = smoothstep(vec2(0.5f), vec2(0.44f), abs((_e39 - vec2(0.5f))));
    let _e46 = u_5;
    let _e48 = textureSampleLevel(T_tS, S_tS, _e46, 0f);
    b_1 = _e48;
    let _e50 = b_1;
    let _e52 = b_1;
    let _e56 = p_11;
    let _e59 = b_1;
    let _e61 = b_1;
    let _e67 = sat((((_e52.y - 0.05f) - _e56.y) / max((_e59.y - _e61.z), 0.15f)));
    let _e69 = e_3;
    let _e72 = e_3;
    return (((_e50.w * _e67) * _e69.x) * _e72.y);
}

fn main_1() {
    var uv_2: vec2<f32>;
    var rd: vec3<f32>;
    var jt: f32;
    var ta: f32;
    var tb: f32;
    var t0_: f32;
    var t1_: f32;
    var local: f32;
    var c_1: vec3<f32> = vec3(0f);
    var l: vec3<f32>;
    var T: f32 = 1f;
    var dw: f32 = 0f;
    var ds: f32 = 0f;
    var mu: f32;
    var ph: f32;
    var t: f32;
    var tl: f32;
    var inside: bool = false;
    var i_5: i32 = 0i;
    var p_12: vec3<f32>;
    var lod_4: f32;
    var d_1: f32;
    var mn: f32;
    var a: f32;
    var b_2: f32;
    var k: i32;
    var m_1: f32;
    var cr_1: f32;
    var here: vec4<f32>;
    var h_1: f32;
    var den: f32;
    var a_1: f32;
    var f1_: f32;
    var f2_: f32;
    var fu: f32;
    var od: f32;
    var s_2: f32;
    var up: f32;
    var L: f32;
    var lt: f32;
    var sd_1: vec3<f32>;
    var bl: f32;
    var yb: f32;
    var q_3: vec3<f32>;
    var pt: vec3<f32>;
    var thin: f32;
    var fog: f32;
    var st: f32;
    var v: f32;
    var a_2: f32;
    var s_3: f32;
    var fog_1: f32;
    var q_4: vec3<f32>;
    var under: bool;
    var c0_: vec3<f32>;
    var k0_: vec3<f32>;
    var i_6: i32 = 0i;
    var q_5: vec4<f32>;
    var LEAN: vec2<f32>;
    var a2_: vec2<f32>;
    var v_1: vec2<f32>;
    var R: f32;
    var A: f32;
    var B: f32;
    var D: f32;
    var top: f32;
    var local_1: f32;
    var ta_1: f32;
    var local_2: f32;
    var tb_1: f32;
    var ds2_: f32;
    var lo_2: f32;
    var bow: f32;
    var rb: vec3<f32>;
    var k_1: i32;
    var tt: f32;
    var p_13: vec3<f32>;
    var u_6: f32;
    var uu: f32;
    var s_4: vec2<f32>;
    var f: vec3<f32>;
    var x_2: f32;
    var fx: vec2<f32>;
    var fine_4: f32;
    var sheet: f32;
    var reach: f32;
    var den_1: f32;
    var hem: f32;
    var mb: f32;
    var mist: f32;
    var al: f32;
    var sh: f32;
    var fog_2: f32;
    var core: f32;
    var w_2: vec3<f32>;
    var g0_: f32;
    var g1_: f32;
    var s_5: f32 = 0f;
    var i_7: i32 = 0i;
    var k_2: f32;
    var local_3: f32;

    let _e52 = gl_FragCoord_1;
    let _e54 = global.uJit;
    let _e56 = global.uRes;
    uv_2 = ((_e52.xy + _e54) / _e56);
    let _e59 = uv_2;
    let _e60 = ray(_e59);
    rd = _e60;
    let _e62 = gl_FragCoord_1;
    let _e64 = ign(_e62.xy);
    let _e65 = global.uFrame;
    jt = fract((_e64 + (_e65 * 0.618034f)));
    let _e72 = global.uLift;
    let _e74 = global.uCam;
    let _e77 = rd;
    ta = (((4.75f + _e72) - _e74.y) / _e77.y);
    let _e82 = global.uLift;
    let _e84 = global.uCam;
    let _e87 = rd;
    tb = (((1.25f + _e82) - _e84.y) / _e87.y);
    let _e91 = ta;
    let _e92 = tb;
    t0_ = min(_e91, _e92);
    let _e95 = ta;
    let _e96 = tb;
    t1_ = max(_e95, _e96);
    let _e99 = global.uCam;
    let _e102 = global.uLift;
    let _e105 = global.uCam;
    let _e108 = global.uLift;
    if ((_e99.y < (4.75f + _e102)) && (_e105.y > (1.25f + _e108))) {
        {
            t0_ = 0f;
            let _e113 = rd;
            if (_e113.y > 0f) {
                let _e117 = ta;
                local = _e117;
            } else {
                let _e118 = tb;
                local = _e118;
            }
            let _e120 = local;
            t1_ = _e120;
            let _e121 = rd;
            if (abs(_e121.y) < 0.001f) {
                t1_ = 60f;
            }
        }
    }
    let _e127 = t0_;
    t0_ = max(_e127, 0f);
    let _e130 = t1_;
    t1_ = min(_e130, 60f);
    let _e136 = global.uL;
    let _e138 = global.uL;
    let _e142 = global.uL;
    l = normalize(vec3<f32>(_e136.x, max(_e138.y, 0.07f), _e142.z));
    let _e153 = rd;
    let _e154 = global.uL;
    mu = dot(_e153, _e154);
    let _e159 = mu;
    ph = (1f + (0.35f * pow(max(_e159, 0f), 6f)));
    let _e167 = t1_;
    let _e168 = t0_;
    if (_e167 > _e168) {
        {
            let _e170 = t0_;
            let _e171 = jt;
            t = (_e170 + (_e171 * 0.09f));
            let _e176 = t;
            tl = _e176;
            loop {
                let _e182 = i_5;
                if !((_e182 < 110i)) {
                    break;
                }
                {
                    let _e189 = t;
                    let _e190 = t1_;
                    let _e192 = T;
                    if ((_e189 > _e190) || (_e192 < 0.02f)) {
                        break;
                    }
                    let _e196 = global.uCam;
                    let _e197 = rd;
                    let _e198 = t;
                    p_12 = (_e196 + (_e197 * _e198));
                    let _e202 = global.uLift;
                    let _e205 = p_12;
                    let _e210 = p_12;
                    let _e212 = p_12;
                    let _e218 = textureSampleLevel(T_tT, S_tT, (_e212.xz / vec2(56f)), 1f);
                    if (((_e202 < 0f) && (_e205.y < 1.3f)) && (_e210.y < _e218.x)) {
                        break;
                    }
                    let _e223 = t;
                    lod_4 = max(0f, (log2((_e223 * 0.055f)) - 0.4f));
                    let _e231 = p_12;
                    let _e233 = lod_4;
                    let _e234 = field(_e231, 1i, _e233);
                    let _e238 = t;
                    d_1 = (_e234 - (1.2f * smoothstep(1.9f, 0.7f, _e238)));
                    let _e244 = t;
                    mn = (0.026f + (_e244 * 0.0052f));
                    let _e249 = d_1;
                    if (_e249 > 0f) {
                        {
                            let _e252 = inside;
                            let _e254 = i_5;
                            if (!(_e252) && (_e254 > 0i)) {
                                {
                                    let _e258 = tl;
                                    a = _e258;
                                    let _e260 = t;
                                    b_2 = _e260;
                                    k = 0i;
                                    loop {
                                        let _e264 = k;
                                        if !((_e264 < 4i)) {
                                            break;
                                        }
                                        {
                                            let _e271 = a;
                                            let _e272 = b_2;
                                            m_1 = ((_e271 + _e272) * 0.5f);
                                            let _e277 = global.uCam;
                                            let _e278 = rd;
                                            let _e279 = m_1;
                                            let _e283 = lod_4;
                                            let _e284 = field((_e277 + (_e278 * _e279)), 1i, _e283);
                                            let _e288 = m_1;
                                            if (_e284 > (1.2f * smoothstep(1.9f, 0.7f, _e288))) {
                                                let _e292 = m_1;
                                                b_2 = _e292;
                                            } else {
                                                let _e293 = m_1;
                                                a = _e293;
                                            }
                                        }
                                        continuing {
                                            let _e268 = k;
                                            k = (_e268 + 1i);
                                        }
                                    }
                                    let _e294 = b_2;
                                    let _e296 = mn;
                                    let _e298 = jt;
                                    t = (_e294 + ((0.35f * _e296) * _e298));
                                    let _e301 = global.uCam;
                                    let _e302 = rd;
                                    let _e303 = t;
                                    p_12 = (_e301 + (_e302 * _e303));
                                    let _e306 = p_12;
                                    let _e308 = lod_4;
                                    let _e309 = field(_e306, 1i, _e308);
                                    let _e313 = t;
                                    d_1 = max((_e309 - (1.2f * smoothstep(1.9f, 0.7f, _e313))), 0.004f);
                                }
                            }
                            inside = true;
                            let _e322 = gP;
                            cr_1 = smoothstep(0.34f, 0.74f, _e322);
                            let _e325 = gW;
                            here = _e325;
                            let _e327 = p_12;
                            let _e330 = global.uLift;
                            let _e334 = global.uLift;
                            let _e337 = global.uLift;
                            h_1 = ((_e327.y - (1.25f + _e330)) / ((4.75f + _e334) - (1.25f + _e337)));
                            let _e342 = d_1;
                            let _e347 = gT;
                            let _e357 = h_1;
                            let _e361 = gH;
                            let _e369 = h_1;
                            let _e371 = gR;
                            den = ((min((_e342 * mix(170f, 70f, smoothstep(0.2f, 0.6f, _e347))), 1f) * mix(5f, 60f, max(smoothstep(0.03f, 0.3f, _e357), smoothstep(0.06f, 0.3f, _e361)))) * mix(1f, smoothstep(-0.004f, 0.045f, _e369), _e371));
                            let _e376 = den;
                            let _e378 = mn;
                            a_1 = (1f - exp((-(_e376) * _e378)));
                            let _e383 = p_12;
                            let _e384 = l;
                            let _e389 = lod_4;
                            let _e390 = field((_e383 + (_e384 * 0.07f)), 1i, _e389);
                            f1_ = _e390;
                            let _e392 = p_12;
                            let _e393 = l;
                            let _e398 = lod_4;
                            let _e399 = field((_e392 + (_e393 * 0.23f)), 0i, _e398);
                            f2_ = _e399;
                            let _e401 = p_12;
                            let _e407 = here;
                            let _e409 = lod_4;
                            let _e410 = fieldW((_e401 + vec3<f32>(0f, 0.2f, 0f)), _e407, 0i, _e409);
                            fu = _e410;
                            let _e412 = f1_;
                            let _e417 = f2_;
                            let _e423 = p_12;
                            let _e424 = l;
                            let _e428 = cloudOD((_e423 + (_e424 * 0.25f)));
                            let _e430 = global.uL;
                            od = (((max(_e412, 0f) * 0.1f) + (max(_e417, 0f) * 0.25f)) + (_e428 * min((1f / max(_e430.y, 0.2f)), 2.2f)));
                            let _e440 = od;
                            s_2 = exp((-(_e440) * 26f));
                            let _e448 = d_1;
                            let _e449 = fu;
                            up = smoothstep(-0.03f, 0.15f, (_e448 - _e449));
                            let _e453 = s_2;
                            let _e458 = d_1;
                            let _e459 = f2_;
                            let _e468 = d_1;
                            let _e469 = f1_;
                            let _e476 = cr_1;
                            let _e481 = up;
                            L = ((((_e453 * mix(0.3f, 1f, smoothstep(-0.08f, 0.13f, (_e458 - _e459)))) * mix(0.6f, 1f, smoothstep(-0.03f, 0.035f, (_e468 - _e469)))) * mix(0.45f, 1f, _e476)) * mix(0.66f, 1f, _e481));
                            let _e488 = L;
                            let _e494 = L;
                            lt = ((0.6f * smoothstep(0.08f, 0.42f, _e488)) + (0.4f * smoothstep(0.42f, 0.92f, _e494)));
                            let _e499 = global.uBase;
                            let _e500 = global.uShade;
                            let _e503 = up;
                            let _e509 = h_1;
                            let _e513 = sat(((0.1f + (0.52f * _e503)) + (0.5f * smoothstep(0f, 0.55f, _e509))));
                            let _e518 = cr_1;
                            let _e521 = global.uSun;
                            let _e524 = s_2;
                            sd_1 = ((mix(_e499, _e500, vec3(_e513)) * mix(0.8f, 1.07f, _e518)) + ((_e521 * 0.07f) * _e524));
                            let _e528 = gR;
                            let _e531 = h_1;
                            let _e532 = gP;
                            bl = (_e528 * smoothstep(0.2f, 0.015f, (_e531 + ((_e532 - 0.5f) * 0.14f))));
                            let _e542 = global.uLift;
                            let _e545 = gR;
                            let _e548 = sat((_e545 * 5f));
                            yb = ((1.25f + _e542) + (0.42f * _e548));
                            let _e552 = sd_1;
                            let _e554 = gR;
                            let _e559 = h_1;
                            sd_1 = (_e552 * (1f - ((_e554 * 0.5f) * smoothstep(1f, 0.15f, _e559))));
                            let _e564 = sd_1;
                            let _e565 = global.uBase;
                            let _e568 = global.uShade;
                            let _e572 = bl;
                            sd_1 = mix(_e564, ((_e565 * 0.74f) + (_e568 * 0.08f)), vec3((_e572 * 0.85f)));
                            let _e577 = lt;
                            let _e579 = gR;
                            let _e584 = h_1;
                            let _e590 = bl;
                            lt = (_e577 * ((1f - ((_e579 * 0.22f) * smoothstep(0.7f, 0.1f, _e584))) * (1f - (0.8f * _e590))));
                            let _e595 = sd_1;
                            let _e596 = global.uLit;
                            let _e597 = ph;
                            let _e599 = lt;
                            let _e600 = global.uGlow;
                            q_3 = mix(_e595, (_e596 * _e597), vec3((_e599 * _e600)));
                            let _e605 = global.uFlash;
                            if (_e605 > 0.004f) {
                                let _e608 = q_3;
                                let _e609 = p_12;
                                let _e610 = flashAt(_e609);
                                let _e613 = cr_1;
                                q_3 = (_e608 + (_e610 * (0.5f + (0.8f * _e613))));
                            }
                            let _e618 = q_3;
                            let _e619 = global.uSun;
                            let _e625 = lt;
                            let _e628 = lt;
                            q_3 = (_e618 + ((((_e619 * vec3<f32>(1f, 0.52f, 0.42f)) * _e625) * (1f - _e628)) * 0.34f));
                            let _e634 = mu;
                            if (_e634 > 0.1f) {
                                {
                                    let _e637 = p_12;
                                    let _e638 = rd;
                                    pt = (_e637 + (_e638 * 0.32f));
                                    let _e644 = pt;
                                    let _e646 = yb;
                                    pt.y = max(_e644.y, _e646);
                                    let _e650 = pt;
                                    let _e652 = lod_4;
                                    let _e653 = field(_e650, 0i, _e652);
                                    thin = smoothstep(0.03f, -0.1f, _e653);
                                    let _e656 = q_3;
                                    let _e657 = global.uSun;
                                    let _e658 = thin;
                                    let _e661 = s_2;
                                    let _e664 = mu;
                                    q_3 = (_e656 + ((((_e657 * _e658) * (0.25f + _e661)) * pow(_e664, 5f)) * 1.1f));
                                }
                            }
                            let _e672 = t;
                            fog = (1f - exp(-(pow((_e672 * 0.021f), 1.5f))));
                            let _e681 = q_3;
                            let _e682 = global.uHaze;
                            let _e683 = fog;
                            q_3 = mix(_e681, _e682, vec3(_e683));
                            let _e686 = c_1;
                            let _e687 = T;
                            let _e688 = a_1;
                            let _e690 = q_3;
                            c_1 = (_e686 + ((_e687 * _e688) * _e690));
                            let _e693 = dw;
                            let _e694 = T;
                            let _e695 = a_1;
                            let _e697 = t;
                            dw = (_e693 + ((_e694 * _e695) * _e697));
                            let _e700 = ds;
                            let _e701 = T;
                            let _e702 = a_1;
                            ds = (_e700 + (_e701 * _e702));
                            let _e705 = T;
                            let _e707 = a_1;
                            T = (_e705 * (1f - _e707));
                            let _e710 = t;
                            let _e711 = mn;
                            t = (_e710 + _e711);
                        }
                    } else {
                        {
                            let _e713 = d_1;
                            let _e717 = mn;
                            let _e719 = t;
                            st = clamp((-(_e713) * 1.05f), _e717, (0.48f + (_e719 * 0.02f)));
                            let _e727 = d_1;
                            let _e731 = gP;
                            let _e736 = gH;
                            let _e741 = gT;
                            v = (((smoothstep(-0.065f, -0.005f, _e727) * smoothstep(0.62f, 0.8f, _e731)) * smoothstep(0.55f, 0.1f, _e736)) * smoothstep(0.35f, 0.65f, _e741));
                            let _e745 = v;
                            let _e748 = t;
                            if ((_e745 > 0.02f) && (_e748 > 2.2f)) {
                                {
                                    let _e752 = st;
                                    let _e754 = t;
                                    st = min(_e752, (0.1f + (_e754 * 0.006f)));
                                    let _e760 = v;
                                    let _e764 = st;
                                    a_2 = (1f - exp(((-(_e760) * 2.2f) * _e764)));
                                    let _e769 = p_12;
                                    let _e770 = cloudOD(_e769);
                                    s_3 = exp((-(_e770) * 26f));
                                    let _e777 = t;
                                    fog_1 = (1f - exp(-(pow((_e777 * 0.021f), 1.5f))));
                                    let _e786 = global.uBase;
                                    let _e787 = global.uShade;
                                    let _e791 = global.uLit;
                                    let _e793 = s_3;
                                    let _e795 = global.uGlow;
                                    let _e799 = global.uHaze;
                                    let _e800 = fog_1;
                                    q_4 = mix(mix(mix(_e786, _e787, vec3(0.75f)), _e791, vec3(((0.62f * _e793) * _e795))), _e799, vec3(_e800));
                                    let _e804 = c_1;
                                    let _e805 = T;
                                    let _e806 = a_2;
                                    let _e808 = q_4;
                                    c_1 = (_e804 + ((_e805 * _e806) * _e808));
                                    let _e811 = dw;
                                    let _e812 = T;
                                    let _e813 = a_2;
                                    let _e815 = t;
                                    dw = (_e811 + ((_e812 * _e813) * _e815));
                                    let _e818 = ds;
                                    let _e819 = T;
                                    let _e820 = a_2;
                                    ds = (_e818 + (_e819 * _e820));
                                    let _e823 = T;
                                    let _e825 = a_2;
                                    T = (_e823 * (1f - _e825));
                                }
                            }
                            inside = false;
                            let _e829 = t;
                            tl = _e829;
                            let _e830 = t;
                            let _e831 = st;
                            t = (_e830 + _e831);
                        }
                    }
                }
                continuing {
                    let _e186 = i_5;
                    i_5 = (_e186 + 1i);
                }
            }
        }
    }
    let _e833 = T;
    if (_e833 < 0.02f) {
        {
            let _e836 = c_1;
            let _e838 = T;
            c_1 = (_e836 / vec3((1f - _e838)));
            T = 0f;
        }
    }
    let _e843 = global.uCam;
    let _e846 = global.uLift;
    under = (_e843.y < (1.25f + _e846));
    let _e850 = c_1;
    c0_ = _e850;
    let _e852 = T;
    let _e853 = dw;
    let _e854 = ds;
    k0_ = vec3<f32>(_e852, _e853, _e854);
    let _e857 = under;
    if _e857 {
        {
            c_1 = vec3(0f);
            T = 1f;
            ds = 0f;
            dw = 0f;
        }
    }
    let _e862 = global.uSquall;
    let _e865 = T;
    let _e869 = under;
    let _e870 = rd;
    if (((_e862 > 0f) && (_e865 > 0.02f)) && (_e869 || (_e870.y < -0.01f))) {
        loop {
            let _e878 = i_6;
            if !((_e878 < 5i)) {
                break;
            }
            {
                let _e885 = i_6;
                let _e887 = global.uSq[_e885];
                q_5 = _e887;
                let _e889 = q_5;
                if (_e889.w < 0.01f) {
                    continue;
                }
                let _e893 = i_6;
                let _e895 = global.uSl[_e893];
                LEAN = _e895.xy;
                let _e898 = global.uCam;
                let _e900 = LEAN;
                let _e901 = global.uCam;
                let _e904 = global.uLift;
                let _e909 = q_5;
                a2_ = ((_e898.xz - (_e900 * (_e901.y - (1.25f + _e904)))) - _e909.xy);
                let _e913 = rd;
                let _e915 = LEAN;
                let _e916 = rd;
                v_1 = (_e913.xz - (_e915 * _e916.y));
                let _e921 = q_5;
                R = ((_e921.z * 1.9f) + 0.08f);
                let _e928 = v_1;
                let _e929 = v_1;
                A = dot(_e928, _e929);
                let _e932 = a2_;
                let _e933 = v_1;
                B = dot(_e932, _e933);
                let _e936 = B;
                let _e937 = B;
                let _e939 = A;
                let _e940 = a2_;
                let _e941 = a2_;
                let _e943 = R;
                let _e944 = R;
                D = ((_e936 * _e937) - (_e939 * (dot(_e940, _e941) - (_e943 * _e944))));
                let _e950 = D;
                if (_e950 <= 0f) {
                    continue;
                }
                let _e953 = D;
                D = sqrt(_e953);
                let _e956 = global.uLift;
                let _e960 = global.uCam;
                let _e963 = rd;
                top = ((((1.25f + _e956) + 0.3f) - _e960.y) / _e963.y);
                let _e967 = B;
                let _e969 = D;
                let _e971 = A;
                let _e973 = rd;
                if (_e973.y < 0f) {
                    let _e977 = top;
                    local_1 = _e977;
                } else {
                    local_1 = 0f;
                }
                let _e980 = local_1;
                ta_1 = max(max(((-(_e967) - _e969) / _e971), _e980), 0.2f);
                let _e985 = B;
                let _e987 = D;
                let _e989 = A;
                let _e991 = rd;
                if (_e991.y < 0f) {
                    let _e995 = global.uCam;
                    let _e998 = rd;
                    local_2 = (-(_e995.y) / _e998.y);
                } else {
                    let _e1001 = top;
                    local_2 = _e1001;
                }
                let _e1003 = local_2;
                tb_1 = min(((-(_e985) + _e987) / _e989), _e1003);
                let _e1006 = tb_1;
                let _e1007 = ta_1;
                if (_e1006 <= _e1007) {
                    continue;
                }
                let _e1009 = tb_1;
                let _e1010 = ta_1;
                ds2_ = ((_e1009 - _e1010) / 14f);
                let _e1016 = ta_1;
                lo_2 = max(0f, log2((_e1016 * 0.06f)));
                let _e1022 = mu;
                bow = degrees(acos(clamp(-(_e1022), -1f, 1f)));
                let _e1034 = bow;
                let _e1044 = global.uNight;
                rb = (smoothstep(vec3(1.7f), vec3(0f), abs((vec3(_e1034) - vec3<f32>(42.4f, 41f, 39.6f)))) * (1f - _e1044));
                k_1 = 0i;
                loop {
                    let _e1050 = k_1;
                    if !((_e1050 < 14i)) {
                        break;
                    }
                    {
                        let _e1057 = ta_1;
                        let _e1058 = ds2_;
                        let _e1059 = k_1;
                        let _e1061 = jt;
                        tt = (_e1057 + (_e1058 * (f32(_e1059) + _e1061)));
                        let _e1066 = global.uCam;
                        let _e1067 = rd;
                        let _e1068 = tt;
                        p_13 = (_e1066 + (_e1067 * _e1068));
                        let _e1072 = p_13;
                        let _e1074 = p_13;
                        let _e1080 = textureSampleLevel(T_tT, S_tT, (_e1074.xz / vec2(56f)), 1f);
                        if (_e1072.y < _e1080.x) {
                            break;
                        }
                        let _e1084 = global.uLift;
                        let _e1086 = p_13;
                        let _e1090 = global.uLift;
                        u_6 = (((1.25f + _e1084) - _e1086.y) / (1.25f + _e1090));
                        let _e1094 = u_6;
                        uu = max(_e1094, 0f);
                        let _e1098 = p_13;
                        let _e1100 = q_5;
                        let _e1103 = i_6;
                        let _e1104 = uu;
                        let _e1105 = lean(_e1103, _e1104);
                        s_4 = ((_e1098.xz - _e1100.xy) + _e1105);
                        let _e1108 = i_6;
                        let _e1109 = s_4;
                        let _e1110 = uu;
                        let _e1111 = lo_2;
                        let _e1112 = shafts(_e1108, _e1109, _e1110, _e1111);
                        f = _e1112;
                        let _e1114 = f;
                        if (_e1114.x < 0.004f) {
                            continue;
                        }
                        let _e1118 = T;
                        if (_e1118 < 0.02f) {
                            break;
                        }
                        let _e1121 = s_4;
                        let _e1122 = global.uR;
                        x_2 = dot(_e1121, _e1122.xz);
                        let _e1126 = x_2;
                        let _e1129 = f;
                        let _e1134 = i_6;
                        let _e1136 = global.uSr[_e1134];
                        let _e1139 = p_13;
                        let _e1143 = global.uT;
                        let _e1148 = lo_2;
                        let _e1149 = textureSampleLevel(T_tN, S_tN, vec2<f32>((((_e1126 / 1.9f) + (_e1129.y * 0.03f)) + _e1136.w), ((_e1139.y * 0.055f) + (_e1143 * 0.016f))), _e1148);
                        fx = _e1149.xw;
                        let _e1152 = fx;
                        fine_4 = _e1152.y;
                        let _e1157 = fx;
                        sheet = smoothstep(0.38f, 0.6f, _e1157.x);
                        let _e1162 = f;
                        let _e1167 = f;
                        let _e1172 = fx;
                        let _e1183 = sheet;
                        let _e1187 = uu;
                        f.x = (_e1162.x * (smoothstep(0f, 0.75f, (((1.46f - _e1167.z) * 1.1f) + ((_e1172.x - 0.51f) * 3.4f))) * mix(1f, mix(0.66f, 1.22f, _e1183), smoothstep(-0.05f, 0.5f, _e1187))));
                        let _e1194 = f;
                        let _e1198 = uu;
                        reach = smoothstep(-0.35f, 0.55f, ((_e1194.x * 2.6f) - (_e1198 * 0.8f)));
                        let _e1204 = f;
                        let _e1206 = reach;
                        let _e1210 = f;
                        let _e1219 = fine_4;
                        let _e1223 = q_5;
                        den_1 = ((((_e1204.x * _e1206) * (0.6f + (0.7f * _e1210.y))) * mix(0.62f, 1.38f, smoothstep(0.38f, 0.62f, _e1219))) * _e1223.w);
                        let _e1229 = uu;
                        let _e1231 = q_5;
                        let _e1234 = f;
                        let _e1241 = fine_4;
                        let _e1252 = f;
                        let _e1256 = q_5;
                        hem = ((smoothstep(0.06f, -0.24f, ((_e1229 - (((0.56f * _e1231.w) * _e1234.x) * (0.35f + (0.65f * smoothstep(0.35f, 0.65f, _e1241))))) - 0.05f)) * smoothstep(0.08f, 0.85f, _e1252.x)) * _e1256.w);
                        let _e1260 = p_13;
                        let _e1262 = global.uT;
                        let _e1271 = i_6;
                        let _e1273 = global.uSr[_e1271];
                        let _e1277 = lo_2;
                        let _e1278 = textureSampleLevel(T_tN, S_tN, (((_e1260.xz - (_e1262 * vec2<f32>(0.03f, 0.016f))) / vec2(2.3f)) + vec2(_e1273.w)), _e1277);
                        mb = _e1278.w;
                        let _e1281 = p_13;
                        let _e1288 = mb;
                        let _e1296 = f;
                        let _e1304 = mb;
                        let _e1309 = q_5;
                        mist = (((exp((-(_e1281.y) / (0.05f + (0.24f * smoothstep(0.38f, 0.62f, _e1288))))) * smoothstep(0.1f, 0.75f, _e1296.x)) * (0.55f + (0.9f * smoothstep(0.4f, 0.6f, _e1304)))) * _e1309.w);
                        let _e1314 = den_1;
                        let _e1317 = hem;
                        let _e1321 = mist;
                        let _e1326 = ds2_;
                        al = (1f - exp((-((((_e1314 * 4.2f) + (_e1317 * 4.2f)) + (_e1321 * 2.7f))) * _e1326)));
                        let _e1331 = al;
                        if (_e1331 < 0.002f) {
                            continue;
                        }
                        let _e1334 = p_13;
                        let _e1335 = cloudSh(_e1334);
                        let _e1338 = uu;
                        sh = (_e1335 * smoothstep(-0.05f, 0.65f, _e1338));
                        let _e1343 = tt;
                        fog_2 = (1f - exp(-(pow((_e1343 * 0.021f), 1.5f))));
                        let _e1352 = f;
                        let _e1354 = sat(_e1352.x);
                        core = _e1354;
                        let _e1356 = global.uBase;
                        let _e1359 = global.uShade;
                        let _e1363 = global.uShade;
                        let _e1364 = global.uHaze;
                        let _e1372 = uu;
                        w_2 = mix(((_e1356 * 0.86f) + (_e1359 * 0.06f)), (mix(_e1363, _e1364, vec3(0.42f)) * 1.06f), vec3(smoothstep(-0.02f, 0.9f, _e1372)));
                        let _e1377 = w_2;
                        let _e1378 = w_2;
                        let _e1390 = core;
                        let _e1393 = uu;
                        w_2 = (mix(_e1377, vec3(dot(_e1378, vec3<f32>(0.25f, 0.5f, 0.25f))), vec3(0.38f)) * mix(1.08f, 0.8f, (_e1390 * (1f - (0.5f * _e1393)))));
                        let _e1399 = w_2;
                        let _e1400 = global.uLit;
                        let _e1401 = global.uGlow;
                        let _e1403 = sh;
                        let _e1407 = f;
                        let _e1412 = global.uSun;
                        let _e1413 = sh;
                        let _e1417 = mu;
                        let _e1425 = core;
                        w_2 = (_e1399 + ((((_e1400 * _e1401) * _e1403) * (0.1f + (0.17f * _e1407.y))) + ((_e1412 * _e1413) * (0.05f + ((0.42f * pow(max(_e1417, 0f), 5f)) * (1f - (0.5f * _e1425)))))));
                        let _e1433 = w_2;
                        let _e1434 = global.uShade;
                        let _e1437 = global.uHaze;
                        let _e1441 = global.uLit;
                        let _e1442 = global.uGlow;
                        let _e1444 = sh;
                        let _e1449 = mist;
                        let _e1452 = sat((_e1449 * 1.3f));
                        w_2 = mix(_e1433, (((_e1434 * 0.72f) + (_e1437 * 0.3f)) + (((_e1441 * _e1442) * _e1444) * 0.36f)), vec3(_e1452));
                        let _e1455 = w_2;
                        let _e1456 = global.uBase;
                        let _e1459 = global.uShade;
                        let _e1463 = hem;
                        let _e1466 = sat((_e1463 * 1.4f));
                        w_2 = mix(_e1455, ((_e1456 * 0.8f) + (_e1459 * 0.08f)), vec3((_e1466 * 0.85f)));
                        let _e1471 = w_2;
                        let _e1472 = global.uSun;
                        let _e1473 = sh;
                        let _e1475 = rb;
                        w_2 = (_e1471 + (((_e1472 * _e1473) * _e1475) * 0.55f));
                        let _e1480 = global.uFlash;
                        if (_e1480 > 0.004f) {
                            let _e1483 = w_2;
                            let _e1484 = p_13;
                            let _e1486 = p_13;
                            let _e1490 = p_13;
                            let _e1493 = flashAt(vec3<f32>(_e1484.x, (_e1486.y + 0.8f), _e1490.z));
                            w_2 = (_e1483 + (_e1493 * 0.8f));
                        }
                        let _e1497 = c_1;
                        let _e1498 = T;
                        let _e1499 = al;
                        let _e1501 = w_2;
                        let _e1502 = global.uHaze;
                        let _e1503 = fog_2;
                        c_1 = (_e1497 + ((_e1498 * _e1499) * mix(_e1501, _e1502, vec3(_e1503))));
                        let _e1508 = dw;
                        let _e1509 = T;
                        let _e1510 = al;
                        let _e1512 = tt;
                        dw = (_e1508 + ((_e1509 * _e1510) * _e1512));
                        let _e1515 = ds;
                        let _e1516 = T;
                        let _e1517 = al;
                        ds = (_e1515 + (_e1516 * _e1517));
                        let _e1520 = T;
                        let _e1522 = al;
                        T = (_e1520 * (1f - _e1522));
                    }
                    continuing {
                        let _e1054 = k_1;
                        k_1 = (_e1054 + 1i);
                    }
                }
            }
            continuing {
                let _e882 = i_6;
                i_6 = (_e882 + 1i);
            }
        }
    }
    let _e1525 = under;
    if _e1525 {
        {
            let _e1526 = c_1;
            let _e1527 = T;
            let _e1528 = c0_;
            c_1 = (_e1526 + (_e1527 * _e1528));
            let _e1531 = dw;
            let _e1532 = T;
            let _e1533 = k0_;
            dw = (_e1531 + (_e1532 * _e1533.y));
            let _e1537 = ds;
            let _e1538 = T;
            let _e1539 = k0_;
            ds = (_e1537 + (_e1538 * _e1539.z));
            let _e1543 = T;
            let _e1544 = k0_;
            T = (_e1543 * _e1544.x);
        }
    }
    let _e1547 = rd;
    if (_e1547.y < -0.02f) {
        {
            let _e1553 = global.uLift;
            let _e1557 = global.uCam;
            let _e1560 = rd;
            g0_ = max(0f, ((((1.25f + _e1553) + 0.25f) - _e1557.y) / _e1560.y));
            let _e1565 = global.uCam;
            let _e1568 = rd;
            g1_ = min((-(_e1565.y) / _e1568.y), 45f);
            let _e1574 = g1_;
            let _e1575 = g0_;
            let _e1577 = T;
            if ((_e1574 > _e1575) && (_e1577 > 0.02f)) {
                {
                    loop {
                        let _e1585 = i_7;
                        if !((_e1585 < 10i)) {
                            break;
                        }
                        let _e1592 = s_5;
                        let _e1593 = global.uCam;
                        let _e1594 = rd;
                        let _e1595 = g0_;
                        let _e1596 = g1_;
                        let _e1597 = i_7;
                        let _e1599 = jt;
                        let _e1606 = cloudSh((_e1593 + (_e1594 * mix(_e1595, _e1596, ((f32(_e1597) + _e1599) / 10f)))));
                        s_5 = (_e1592 + _e1606);
                        continuing {
                            let _e1589 = i_7;
                            i_7 = (_e1589 + 1i);
                        }
                    }
                    let _e1608 = s_5;
                    s_5 = (_e1608 * 0.1f);
                    let _e1612 = g1_;
                    let _e1613 = g0_;
                    k_2 = (1f - exp((-((_e1612 - _e1613)) * 0.1f)));
                    let _e1621 = c_1;
                    let _e1622 = T;
                    let _e1623 = global.uSun;
                    let _e1625 = s_5;
                    let _e1627 = s_5;
                    let _e1629 = k_2;
                    let _e1633 = mu;
                    let _e1647 = global.uL;
                    c_1 = (_e1621 + ((((((_e1622 * _e1623) * _e1625) * _e1627) * _e1629) * (0.1f + (0.62f * pow(max(((_e1633 * 0.5f) + 0.5f), 0f), 5f)))) * (1.15f - (0.6f * _e1647.y))));
                }
            }
        }
    }
    let _e1653 = c_1;
    let _e1655 = T;
    o = vec4<f32>(_e1653.x, _e1653.y, _e1653.z, (1f - _e1655));
    let _e1661 = ds;
    if (_e1661 > 0.01f) {
        let _e1664 = dw;
        let _e1665 = ds;
        local_3 = (_e1664 / _e1665);
    } else {
        let _e1667 = global.uCam;
        let _e1670 = rd;
        local_3 = (-(_e1667.y) / min(_e1670.y, -0.02f));
    }
    let _e1676 = local_3;
    oD = vec4<f32>(_e1676, 0f, 0f, 1f);
    return;
}

@fragment
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e3 = o;
    let _e5 = oD;
    return FragmentOutput(_e3, _e5);
}

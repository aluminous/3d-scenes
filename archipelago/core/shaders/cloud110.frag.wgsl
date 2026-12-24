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
    @location(1) oD: vec4<f32>,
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
    let _e7 = i_3;
    let _e9 = global.uSl[_e7];
    let _e12 = u_3;
    let _e16 = u_3;
    return (((_e9.xy * CB) * _e12) * (0.45f + (0.55f * _e16)));
}

fn flashAt(p: vec3<f32>) -> vec3<f32> {
    var p_1: vec3<f32>;
    var c: vec3<f32> = vec3(0f);
    var i_4: i32 = 0i;
    var e_1: vec3<f32>;

    p_1 = p;
    loop {
        let _e13 = i_4;
        if !((_e13 < 5i)) {
            break;
        }
        let _e20 = i_4;
        let _e22 = global.uSr[_e20];
        if (_e22.z > 0.004f) {
            {
                let _e26 = p_1;
                let _e27 = i_4;
                let _e29 = global.uSq[_e27];
                let _e31 = i_4;
                let _e33 = global.uSl[_e31];
                let _e37 = i_4;
                let _e39 = global.uSq[_e37];
                let _e41 = i_4;
                let _e43 = global.uSl[_e41];
                e_1 = (_e26 - vec3<f32>((_e29.x + _e33.z), 1.8f, (_e39.y + _e43.w)));
                let _e49 = c;
                let _e50 = i_4;
                let _e52 = global.uSr[_e50];
                let _e59 = e_1;
                let _e60 = e_1;
                let _e63 = i_4;
                let _e65 = global.uSr[_e63];
                let _e67 = i_4;
                let _e69 = global.uSr[_e67];
                c = (_e49 + ((_e52.z * vec3<f32>(0.42f, 0.56f, 1.2f)) * exp((-(dot(_e59, _e60)) / ((_e65.x * _e69.x) * 0.42f)))));
            }
        }
        continuing {
            let _e17 = i_4;
            i_4 = (_e17 + 1i);
        }
    }
    let _e78 = c;
    return _e78;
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
    let _e21 = p_5;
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
    let _e79 = p_5;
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
    n_2 = _e103;
    let _e109 = d;
    am = mix(0.45f, 1f, smoothstep(-0.1f, 0.14f, _e109));
    let _e115 = hh;
    cr = smoothstep(0.05f, 0.55f, _e115);
    let _e118 = d;
    let _e119 = am;
    let _e120 = n_2;
    let _e126 = n_2;
    let _e133 = n_2;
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
            let _e172 = n_2;
            let _e178 = m;
            let _e185 = m;
            let _e192 = m;
            d = (_e167 + (mix(0.45f, 1f, _e170) * (((((_e172.w - 0.66f) * 0.044f) + ((_e178.y - 0.66f) * 0.046f)) + ((_e185.z - 0.66f) * 0.031f)) + ((_e192.w - 0.66f) * 0.016f))));
            let _e201 = n_2;
            let _e205 = n_2;
            let _e210 = m;
            gP = (((_e201.y * 0.45f) + (_e205.z * 0.35f)) + (_e210.y * 0.2f));
        }
    }
    let _e215 = d;
    return _e215;
}

fn field(p_6: vec3<f32>, fine_2: i32, lod_2: f32) -> f32 {
    var p_7: vec3<f32>;
    var fine_3: i32;
    var lod_3: f32;

    p_7 = p_6;
    fine_3 = fine_2;
    lod_3 = lod_2;
    let _e13 = p_7;
    let _e16 = p_7;
    if ((_e13.y < CB) || (_e16.y > CT)) {
        return -0.3f;
    }
    let _e21 = p_7;
    let _e23 = global.uW1_;
    let _e29 = textureSampleLevel(T_tW, S_tW, ((_e21.xz - _e23) / vec2(38f)), 0f);
    gW = _e29;
    let _e30 = p_7;
    let _e31 = gW;
    let _e32 = fine_3;
    let _e33 = lod_3;
    let _e34 = fieldW(_e30, _e31, _e32, _e33);
    return _e34;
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
    var i_6: i32 = 0i;
    var q_5: vec4<f32>;
    var LEAN: vec2<f32>;
    var a2_: vec2<f32>;
    var v_1: vec2<f32>;
    var R: f32;
    var A: f32;
    var B: f32;
    var D: f32;
    var ta_1: f32;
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
    var local_1: f32;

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
    let _e71 = global.uCam;
    let _e74 = rd;
    ta = ((CT - _e71.y) / _e74.y);
    let _e78 = global.uCam;
    let _e81 = rd;
    tb = ((CB - _e78.y) / _e81.y);
    let _e85 = ta;
    let _e86 = tb;
    t0_ = min(_e85, _e86);
    let _e89 = ta;
    let _e90 = tb;
    t1_ = max(_e89, _e90);
    let _e93 = global.uCam;
    let _e96 = global.uCam;
    if ((_e93.y < CT) && (_e96.y > CB)) {
        {
            t0_ = 0f;
            let _e101 = rd;
            if (_e101.y > 0f) {
                let _e105 = ta;
                local = _e105;
            } else {
                let _e106 = tb;
                local = _e106;
            }
            let _e108 = local;
            t1_ = _e108;
            let _e109 = rd;
            if (abs(_e109.y) < 0.001f) {
                t1_ = 60f;
            }
        }
    }
    let _e115 = t0_;
    t0_ = max(_e115, 0f);
    let _e118 = t1_;
    t1_ = min(_e118, 60f);
    let _e124 = global.uL;
    let _e126 = global.uL;
    let _e130 = global.uL;
    l = normalize(vec3<f32>(_e124.x, max(_e126.y, 0.07f), _e130.z));
    let _e141 = rd;
    let _e142 = global.uL;
    mu = dot(_e141, _e142);
    let _e147 = mu;
    ph = (1f + (0.35f * pow(max(_e147, 0f), 6f)));
    let _e155 = t1_;
    let _e156 = t0_;
    if (_e155 > _e156) {
        {
            let _e158 = t0_;
            let _e159 = jt;
            t = (_e158 + (_e159 * 0.09f));
            let _e164 = t;
            tl = _e164;
            loop {
                let _e170 = i_5;
                if !((_e170 < 110i)) {
                    break;
                }
                {
                    let _e177 = t;
                    let _e178 = t1_;
                    let _e180 = T;
                    if ((_e177 > _e178) || (_e180 < 0.02f)) {
                        break;
                    }
                    let _e184 = global.uCam;
                    let _e185 = rd;
                    let _e186 = t;
                    p_12 = (_e184 + (_e185 * _e186));
                    let _e191 = t;
                    lod_4 = max(0f, (log2((_e191 * 0.055f)) - 0.4f));
                    let _e199 = p_12;
                    let _e201 = lod_4;
                    let _e202 = field(_e199, 1i, _e201);
                    let _e206 = t;
                    d_1 = (_e202 - (1.2f * smoothstep(1.9f, 0.7f, _e206)));
                    let _e212 = t;
                    mn = (0.026f + (_e212 * 0.0052f));
                    let _e217 = d_1;
                    if (_e217 > 0f) {
                        {
                            let _e220 = inside;
                            let _e222 = i_5;
                            if (!(_e220) && (_e222 > 0i)) {
                                {
                                    let _e226 = tl;
                                    a = _e226;
                                    let _e228 = t;
                                    b_2 = _e228;
                                    k = 0i;
                                    loop {
                                        let _e232 = k;
                                        if !((_e232 < 4i)) {
                                            break;
                                        }
                                        {
                                            let _e239 = a;
                                            let _e240 = b_2;
                                            m_1 = ((_e239 + _e240) * 0.5f);
                                            let _e245 = global.uCam;
                                            let _e246 = rd;
                                            let _e247 = m_1;
                                            let _e251 = lod_4;
                                            let _e252 = field((_e245 + (_e246 * _e247)), 1i, _e251);
                                            let _e256 = m_1;
                                            if (_e252 > (1.2f * smoothstep(1.9f, 0.7f, _e256))) {
                                                let _e260 = m_1;
                                                b_2 = _e260;
                                            } else {
                                                let _e261 = m_1;
                                                a = _e261;
                                            }
                                        }
                                        continuing {
                                            let _e236 = k;
                                            k = (_e236 + 1i);
                                        }
                                    }
                                    let _e262 = b_2;
                                    let _e264 = mn;
                                    let _e266 = jt;
                                    t = (_e262 + ((0.35f * _e264) * _e266));
                                    let _e269 = global.uCam;
                                    let _e270 = rd;
                                    let _e271 = t;
                                    p_12 = (_e269 + (_e270 * _e271));
                                    let _e274 = p_12;
                                    let _e276 = lod_4;
                                    let _e277 = field(_e274, 1i, _e276);
                                    let _e281 = t;
                                    d_1 = max((_e277 - (1.2f * smoothstep(1.9f, 0.7f, _e281))), 0.004f);
                                }
                            }
                            inside = true;
                            let _e290 = gP;
                            cr_1 = smoothstep(0.34f, 0.74f, _e290);
                            let _e293 = gW;
                            here = _e293;
                            let _e295 = p_12;
                            h_1 = ((_e295.y - CB) / 3.5f);
                            let _e301 = d_1;
                            let _e306 = gT;
                            let _e316 = h_1;
                            let _e320 = gH;
                            let _e328 = h_1;
                            let _e330 = gR;
                            den = ((min((_e301 * mix(170f, 70f, smoothstep(0.2f, 0.6f, _e306))), 1f) * mix(5f, 60f, max(smoothstep(0.03f, 0.3f, _e316), smoothstep(0.06f, 0.3f, _e320)))) * mix(1f, smoothstep(-0.004f, 0.045f, _e328), _e330));
                            let _e335 = den;
                            let _e337 = mn;
                            a_1 = (1f - exp((-(_e335) * _e337)));
                            let _e342 = p_12;
                            let _e343 = l;
                            let _e348 = lod_4;
                            let _e349 = field((_e342 + (_e343 * 0.07f)), 1i, _e348);
                            f1_ = _e349;
                            let _e351 = p_12;
                            let _e352 = l;
                            let _e357 = lod_4;
                            let _e358 = field((_e351 + (_e352 * 0.23f)), 0i, _e357);
                            f2_ = _e358;
                            let _e360 = p_12;
                            let _e366 = here;
                            let _e368 = lod_4;
                            let _e369 = fieldW((_e360 + vec3<f32>(0f, 0.2f, 0f)), _e366, 0i, _e368);
                            fu = _e369;
                            let _e371 = f1_;
                            let _e376 = f2_;
                            let _e382 = p_12;
                            let _e383 = l;
                            let _e387 = cloudOD((_e382 + (_e383 * 0.25f)));
                            let _e389 = global.uL;
                            od = (((max(_e371, 0f) * 0.1f) + (max(_e376, 0f) * 0.25f)) + (_e387 * min((1f / max(_e389.y, 0.2f)), 2.2f)));
                            let _e399 = od;
                            s_2 = exp((-(_e399) * 26f));
                            let _e407 = d_1;
                            let _e408 = fu;
                            up = smoothstep(-0.03f, 0.15f, (_e407 - _e408));
                            let _e412 = s_2;
                            let _e417 = d_1;
                            let _e418 = f2_;
                            let _e427 = d_1;
                            let _e428 = f1_;
                            let _e435 = cr_1;
                            let _e440 = up;
                            L = ((((_e412 * mix(0.3f, 1f, smoothstep(-0.08f, 0.13f, (_e417 - _e418)))) * mix(0.6f, 1f, smoothstep(-0.03f, 0.035f, (_e427 - _e428)))) * mix(0.45f, 1f, _e435)) * mix(0.66f, 1f, _e440));
                            let _e447 = L;
                            let _e453 = L;
                            lt = ((0.6f * smoothstep(0.08f, 0.42f, _e447)) + (0.4f * smoothstep(0.42f, 0.92f, _e453)));
                            let _e458 = global.uBase;
                            let _e459 = global.uShade;
                            let _e462 = up;
                            let _e468 = h_1;
                            let _e472 = sat(((0.1f + (0.52f * _e462)) + (0.5f * smoothstep(0f, 0.55f, _e468))));
                            let _e477 = cr_1;
                            let _e480 = global.uSun;
                            let _e483 = s_2;
                            sd_1 = ((mix(_e458, _e459, vec3(_e472)) * mix(0.8f, 1.07f, _e477)) + ((_e480 * 0.07f) * _e483));
                            let _e487 = gR;
                            let _e490 = h_1;
                            let _e491 = gP;
                            bl = (_e487 * smoothstep(0.2f, 0.015f, (_e490 + ((_e491 - 0.5f) * 0.14f))));
                            let _e501 = gR;
                            let _e504 = sat((_e501 * 5f));
                            yb = (CB + (0.42f * _e504));
                            let _e508 = sd_1;
                            let _e510 = gR;
                            let _e515 = h_1;
                            sd_1 = (_e508 * (1f - ((_e510 * 0.5f) * smoothstep(1f, 0.15f, _e515))));
                            let _e520 = sd_1;
                            let _e521 = global.uBase;
                            let _e524 = global.uShade;
                            let _e528 = bl;
                            sd_1 = mix(_e520, ((_e521 * 0.74f) + (_e524 * 0.08f)), vec3((_e528 * 0.85f)));
                            let _e533 = lt;
                            let _e535 = gR;
                            let _e540 = h_1;
                            let _e546 = bl;
                            lt = (_e533 * ((1f - ((_e535 * 0.22f) * smoothstep(0.7f, 0.1f, _e540))) * (1f - (0.8f * _e546))));
                            let _e551 = sd_1;
                            let _e552 = global.uLit;
                            let _e553 = ph;
                            let _e555 = lt;
                            let _e556 = global.uGlow;
                            q_3 = mix(_e551, (_e552 * _e553), vec3((_e555 * _e556)));
                            let _e561 = global.uFlash;
                            if (_e561 > 0.004f) {
                                let _e564 = q_3;
                                let _e565 = p_12;
                                let _e566 = flashAt(_e565);
                                let _e569 = cr_1;
                                q_3 = (_e564 + (_e566 * (0.5f + (0.8f * _e569))));
                            }
                            let _e574 = q_3;
                            let _e575 = global.uSun;
                            let _e581 = lt;
                            let _e584 = lt;
                            q_3 = (_e574 + ((((_e575 * vec3<f32>(1f, 0.52f, 0.42f)) * _e581) * (1f - _e584)) * 0.34f));
                            let _e590 = mu;
                            if (_e590 > 0.1f) {
                                {
                                    let _e593 = p_12;
                                    let _e594 = rd;
                                    pt = (_e593 + (_e594 * 0.32f));
                                    let _e600 = pt;
                                    let _e602 = yb;
                                    pt.y = max(_e600.y, _e602);
                                    let _e606 = pt;
                                    let _e608 = lod_4;
                                    let _e609 = field(_e606, 0i, _e608);
                                    thin = smoothstep(0.03f, -0.1f, _e609);
                                    let _e612 = q_3;
                                    let _e613 = global.uSun;
                                    let _e614 = thin;
                                    let _e617 = s_2;
                                    let _e620 = mu;
                                    q_3 = (_e612 + ((((_e613 * _e614) * (0.25f + _e617)) * pow(_e620, 5f)) * 1.1f));
                                }
                            }
                            let _e628 = t;
                            fog = (1f - exp(-(pow((_e628 * 0.021f), 1.5f))));
                            let _e637 = q_3;
                            let _e638 = global.uHaze;
                            let _e639 = fog;
                            q_3 = mix(_e637, _e638, vec3(_e639));
                            let _e642 = c_1;
                            let _e643 = T;
                            let _e644 = a_1;
                            let _e646 = q_3;
                            c_1 = (_e642 + ((_e643 * _e644) * _e646));
                            let _e649 = dw;
                            let _e650 = T;
                            let _e651 = a_1;
                            let _e653 = t;
                            dw = (_e649 + ((_e650 * _e651) * _e653));
                            let _e656 = ds;
                            let _e657 = T;
                            let _e658 = a_1;
                            ds = (_e656 + (_e657 * _e658));
                            let _e661 = T;
                            let _e663 = a_1;
                            T = (_e661 * (1f - _e663));
                            let _e666 = t;
                            let _e667 = mn;
                            t = (_e666 + _e667);
                        }
                    } else {
                        {
                            let _e669 = d_1;
                            let _e673 = mn;
                            let _e675 = t;
                            st = clamp((-(_e669) * 1.05f), _e673, (0.48f + (_e675 * 0.02f)));
                            let _e683 = d_1;
                            let _e687 = gP;
                            let _e692 = gH;
                            let _e697 = gT;
                            v = (((smoothstep(-0.065f, -0.005f, _e683) * smoothstep(0.62f, 0.8f, _e687)) * smoothstep(0.55f, 0.1f, _e692)) * smoothstep(0.35f, 0.65f, _e697));
                            let _e701 = v;
                            let _e704 = t;
                            if ((_e701 > 0.02f) && (_e704 > 2.2f)) {
                                {
                                    let _e708 = st;
                                    let _e710 = t;
                                    st = min(_e708, (0.1f + (_e710 * 0.006f)));
                                    let _e716 = v;
                                    let _e720 = st;
                                    a_2 = (1f - exp(((-(_e716) * 2.2f) * _e720)));
                                    let _e725 = p_12;
                                    let _e726 = cloudOD(_e725);
                                    s_3 = exp((-(_e726) * 26f));
                                    let _e733 = t;
                                    fog_1 = (1f - exp(-(pow((_e733 * 0.021f), 1.5f))));
                                    let _e742 = global.uBase;
                                    let _e743 = global.uShade;
                                    let _e747 = global.uLit;
                                    let _e749 = s_3;
                                    let _e751 = global.uGlow;
                                    let _e755 = global.uHaze;
                                    let _e756 = fog_1;
                                    q_4 = mix(mix(mix(_e742, _e743, vec3(0.75f)), _e747, vec3(((0.62f * _e749) * _e751))), _e755, vec3(_e756));
                                    let _e760 = c_1;
                                    let _e761 = T;
                                    let _e762 = a_2;
                                    let _e764 = q_4;
                                    c_1 = (_e760 + ((_e761 * _e762) * _e764));
                                    let _e767 = dw;
                                    let _e768 = T;
                                    let _e769 = a_2;
                                    let _e771 = t;
                                    dw = (_e767 + ((_e768 * _e769) * _e771));
                                    let _e774 = ds;
                                    let _e775 = T;
                                    let _e776 = a_2;
                                    ds = (_e774 + (_e775 * _e776));
                                    let _e779 = T;
                                    let _e781 = a_2;
                                    T = (_e779 * (1f - _e781));
                                }
                            }
                            inside = false;
                            let _e785 = t;
                            tl = _e785;
                            let _e786 = t;
                            let _e787 = st;
                            t = (_e786 + _e787);
                        }
                    }
                }
                continuing {
                    let _e174 = i_5;
                    i_5 = (_e174 + 1i);
                }
            }
        }
    }
    let _e789 = T;
    if (_e789 < 0.02f) {
        {
            let _e792 = c_1;
            let _e794 = T;
            c_1 = (_e792 / vec3((1f - _e794)));
            T = 0f;
        }
    }
    let _e799 = global.uSquall;
    let _e802 = T;
    let _e806 = rd;
    if (((_e799 > 0f) && (_e802 > 0.02f)) && (_e806.y < -0.01f)) {
        loop {
            let _e813 = i_6;
            if !((_e813 < 5i)) {
                break;
            }
            {
                let _e820 = i_6;
                let _e822 = global.uSq[_e820];
                q_5 = _e822;
                let _e824 = q_5;
                if (_e824.w < 0.01f) {
                    continue;
                }
                let _e828 = i_6;
                let _e830 = global.uSl[_e828];
                LEAN = _e830.xy;
                let _e833 = global.uCam;
                let _e835 = LEAN;
                let _e836 = global.uCam;
                let _e841 = q_5;
                a2_ = ((_e833.xz - (_e835 * (_e836.y - CB))) - _e841.xy);
                let _e845 = rd;
                let _e847 = LEAN;
                let _e848 = rd;
                v_1 = (_e845.xz - (_e847 * _e848.y));
                let _e853 = q_5;
                R = ((_e853.z * 1.9f) + 0.08f);
                let _e860 = v_1;
                let _e861 = v_1;
                A = dot(_e860, _e861);
                let _e864 = a2_;
                let _e865 = v_1;
                B = dot(_e864, _e865);
                let _e868 = B;
                let _e869 = B;
                let _e871 = A;
                let _e872 = a2_;
                let _e873 = a2_;
                let _e875 = R;
                let _e876 = R;
                D = ((_e868 * _e869) - (_e871 * (dot(_e872, _e873) - (_e875 * _e876))));
                let _e882 = D;
                if (_e882 <= 0f) {
                    continue;
                }
                let _e885 = D;
                D = sqrt(_e885);
                let _e887 = B;
                let _e889 = D;
                let _e891 = A;
                let _e894 = global.uCam;
                let _e897 = rd;
                ta_1 = max(max(((-(_e887) - _e889) / _e891), ((1.55f - _e894.y) / _e897.y)), 0.2f);
                let _e904 = B;
                let _e906 = D;
                let _e908 = A;
                let _e910 = global.uCam;
                let _e913 = rd;
                tb_1 = min(((-(_e904) + _e906) / _e908), (-(_e910.y) / _e913.y));
                let _e918 = tb_1;
                let _e919 = ta_1;
                if (_e918 <= _e919) {
                    continue;
                }
                let _e921 = tb_1;
                let _e922 = ta_1;
                ds2_ = ((_e921 - _e922) / 14f);
                let _e928 = ta_1;
                lo_2 = max(0f, log2((_e928 * 0.06f)));
                let _e934 = mu;
                bow = degrees(acos(clamp(-(_e934), -1f, 1f)));
                let _e946 = bow;
                let _e956 = global.uNight;
                rb = (smoothstep(vec3(1.7f), vec3(0f), abs((vec3(_e946) - vec3<f32>(42.4f, 41f, 39.6f)))) * (1f - _e956));
                k_1 = 0i;
                loop {
                    let _e962 = k_1;
                    if !((_e962 < 14i)) {
                        break;
                    }
                    {
                        let _e969 = ta_1;
                        let _e970 = ds2_;
                        let _e971 = k_1;
                        let _e973 = jt;
                        tt = (_e969 + (_e970 * (f32(_e971) + _e973)));
                        let _e978 = global.uCam;
                        let _e979 = rd;
                        let _e980 = tt;
                        p_13 = (_e978 + (_e979 * _e980));
                        let _e984 = p_13;
                        let _e986 = p_13;
                        let _e992 = textureSampleLevel(T_tT, S_tT, (_e986.xz / vec2(56f)), 1f);
                        if (_e984.y < _e992.x) {
                            break;
                        }
                        let _e995 = p_13;
                        u_6 = ((CB - _e995.y) / CB);
                        let _e1000 = u_6;
                        uu = max(_e1000, 0f);
                        let _e1004 = p_13;
                        let _e1006 = q_5;
                        let _e1009 = i_6;
                        let _e1010 = uu;
                        let _e1011 = lean(_e1009, _e1010);
                        s_4 = ((_e1004.xz - _e1006.xy) + _e1011);
                        let _e1014 = i_6;
                        let _e1015 = s_4;
                        let _e1016 = uu;
                        let _e1017 = lo_2;
                        let _e1018 = shafts(_e1014, _e1015, _e1016, _e1017);
                        f = _e1018;
                        let _e1020 = f;
                        if (_e1020.x < 0.004f) {
                            continue;
                        }
                        let _e1024 = T;
                        if (_e1024 < 0.02f) {
                            break;
                        }
                        let _e1027 = s_4;
                        let _e1028 = global.uR;
                        x_2 = dot(_e1027, _e1028.xz);
                        let _e1032 = x_2;
                        let _e1035 = f;
                        let _e1040 = i_6;
                        let _e1042 = global.uSr[_e1040];
                        let _e1045 = p_13;
                        let _e1049 = global.uT;
                        let _e1054 = lo_2;
                        let _e1055 = textureSampleLevel(T_tN, S_tN, vec2<f32>((((_e1032 / 1.9f) + (_e1035.y * 0.03f)) + _e1042.w), ((_e1045.y * 0.055f) + (_e1049 * 0.016f))), _e1054);
                        fx = _e1055.xw;
                        let _e1058 = fx;
                        fine_4 = _e1058.y;
                        let _e1063 = fx;
                        sheet = smoothstep(0.38f, 0.6f, _e1063.x);
                        let _e1068 = f;
                        let _e1073 = f;
                        let _e1078 = fx;
                        let _e1089 = sheet;
                        let _e1093 = uu;
                        f.x = (_e1068.x * (smoothstep(0f, 0.75f, (((1.46f - _e1073.z) * 1.1f) + ((_e1078.x - 0.51f) * 3.4f))) * mix(1f, mix(0.66f, 1.22f, _e1089), smoothstep(-0.05f, 0.5f, _e1093))));
                        let _e1100 = f;
                        let _e1104 = uu;
                        reach = smoothstep(-0.35f, 0.55f, ((_e1100.x * 2.6f) - (_e1104 * 0.8f)));
                        let _e1110 = f;
                        let _e1112 = reach;
                        let _e1116 = f;
                        let _e1125 = fine_4;
                        let _e1129 = q_5;
                        den_1 = ((((_e1110.x * _e1112) * (0.6f + (0.7f * _e1116.y))) * mix(0.62f, 1.38f, smoothstep(0.38f, 0.62f, _e1125))) * _e1129.w);
                        let _e1135 = uu;
                        let _e1137 = q_5;
                        let _e1140 = f;
                        let _e1147 = fine_4;
                        let _e1158 = f;
                        let _e1162 = q_5;
                        hem = ((smoothstep(0.06f, -0.24f, ((_e1135 - (((0.56f * _e1137.w) * _e1140.x) * (0.35f + (0.65f * smoothstep(0.35f, 0.65f, _e1147))))) - 0.05f)) * smoothstep(0.08f, 0.85f, _e1158.x)) * _e1162.w);
                        let _e1166 = p_13;
                        let _e1168 = global.uT;
                        let _e1177 = i_6;
                        let _e1179 = global.uSr[_e1177];
                        let _e1183 = lo_2;
                        let _e1184 = textureSampleLevel(T_tN, S_tN, (((_e1166.xz - (_e1168 * vec2<f32>(0.03f, 0.016f))) / vec2(2.3f)) + vec2(_e1179.w)), _e1183);
                        mb = _e1184.w;
                        let _e1187 = p_13;
                        let _e1194 = mb;
                        let _e1202 = f;
                        let _e1210 = mb;
                        let _e1215 = q_5;
                        mist = (((exp((-(_e1187.y) / (0.05f + (0.24f * smoothstep(0.38f, 0.62f, _e1194))))) * smoothstep(0.1f, 0.75f, _e1202.x)) * (0.55f + (0.9f * smoothstep(0.4f, 0.6f, _e1210)))) * _e1215.w);
                        let _e1220 = den_1;
                        let _e1223 = hem;
                        let _e1227 = mist;
                        let _e1232 = ds2_;
                        al = (1f - exp((-((((_e1220 * 4.2f) + (_e1223 * 4.2f)) + (_e1227 * 2.7f))) * _e1232)));
                        let _e1237 = al;
                        if (_e1237 < 0.002f) {
                            continue;
                        }
                        let _e1240 = p_13;
                        let _e1241 = cloudSh(_e1240);
                        let _e1244 = uu;
                        sh = (_e1241 * smoothstep(-0.05f, 0.65f, _e1244));
                        let _e1249 = tt;
                        fog_2 = (1f - exp(-(pow((_e1249 * 0.021f), 1.5f))));
                        let _e1258 = f;
                        let _e1260 = sat(_e1258.x);
                        core = _e1260;
                        let _e1262 = global.uBase;
                        let _e1265 = global.uShade;
                        let _e1269 = global.uShade;
                        let _e1270 = global.uHaze;
                        let _e1278 = uu;
                        w_2 = mix(((_e1262 * 0.86f) + (_e1265 * 0.06f)), (mix(_e1269, _e1270, vec3(0.42f)) * 1.06f), vec3(smoothstep(-0.02f, 0.9f, _e1278)));
                        let _e1283 = w_2;
                        let _e1284 = w_2;
                        let _e1296 = core;
                        let _e1299 = uu;
                        w_2 = (mix(_e1283, vec3(dot(_e1284, vec3<f32>(0.25f, 0.5f, 0.25f))), vec3(0.38f)) * mix(1.08f, 0.8f, (_e1296 * (1f - (0.5f * _e1299)))));
                        let _e1305 = w_2;
                        let _e1306 = global.uLit;
                        let _e1307 = global.uGlow;
                        let _e1309 = sh;
                        let _e1313 = f;
                        let _e1318 = global.uSun;
                        let _e1319 = sh;
                        let _e1323 = mu;
                        let _e1331 = core;
                        w_2 = (_e1305 + ((((_e1306 * _e1307) * _e1309) * (0.1f + (0.17f * _e1313.y))) + ((_e1318 * _e1319) * (0.05f + ((0.42f * pow(max(_e1323, 0f), 5f)) * (1f - (0.5f * _e1331)))))));
                        let _e1339 = w_2;
                        let _e1340 = global.uShade;
                        let _e1343 = global.uHaze;
                        let _e1347 = global.uLit;
                        let _e1348 = global.uGlow;
                        let _e1350 = sh;
                        let _e1355 = mist;
                        let _e1358 = sat((_e1355 * 1.3f));
                        w_2 = mix(_e1339, (((_e1340 * 0.72f) + (_e1343 * 0.3f)) + (((_e1347 * _e1348) * _e1350) * 0.36f)), vec3(_e1358));
                        let _e1361 = w_2;
                        let _e1362 = global.uBase;
                        let _e1365 = global.uShade;
                        let _e1369 = hem;
                        let _e1372 = sat((_e1369 * 1.4f));
                        w_2 = mix(_e1361, ((_e1362 * 0.8f) + (_e1365 * 0.08f)), vec3((_e1372 * 0.85f)));
                        let _e1377 = w_2;
                        let _e1378 = global.uSun;
                        let _e1379 = sh;
                        let _e1381 = rb;
                        w_2 = (_e1377 + (((_e1378 * _e1379) * _e1381) * 0.55f));
                        let _e1386 = global.uFlash;
                        if (_e1386 > 0.004f) {
                            let _e1389 = w_2;
                            let _e1390 = p_13;
                            let _e1392 = p_13;
                            let _e1396 = p_13;
                            let _e1399 = flashAt(vec3<f32>(_e1390.x, (_e1392.y + 0.8f), _e1396.z));
                            w_2 = (_e1389 + (_e1399 * 0.8f));
                        }
                        let _e1403 = c_1;
                        let _e1404 = T;
                        let _e1405 = al;
                        let _e1407 = w_2;
                        let _e1408 = global.uHaze;
                        let _e1409 = fog_2;
                        c_1 = (_e1403 + ((_e1404 * _e1405) * mix(_e1407, _e1408, vec3(_e1409))));
                        let _e1414 = dw;
                        let _e1415 = T;
                        let _e1416 = al;
                        let _e1418 = tt;
                        dw = (_e1414 + ((_e1415 * _e1416) * _e1418));
                        let _e1421 = ds;
                        let _e1422 = T;
                        let _e1423 = al;
                        ds = (_e1421 + (_e1422 * _e1423));
                        let _e1426 = T;
                        let _e1428 = al;
                        T = (_e1426 * (1f - _e1428));
                    }
                    continuing {
                        let _e966 = k_1;
                        k_1 = (_e966 + 1i);
                    }
                }
            }
            continuing {
                let _e817 = i_6;
                i_6 = (_e817 + 1i);
            }
        }
    }
    let _e1431 = rd;
    if (_e1431.y < -0.02f) {
        {
            let _e1437 = global.uCam;
            let _e1440 = rd;
            g0_ = max(0f, ((1.5f - _e1437.y) / _e1440.y));
            let _e1445 = global.uCam;
            let _e1448 = rd;
            g1_ = min((-(_e1445.y) / _e1448.y), 45f);
            let _e1454 = g1_;
            let _e1455 = g0_;
            let _e1457 = T;
            if ((_e1454 > _e1455) && (_e1457 > 0.02f)) {
                {
                    loop {
                        let _e1465 = i_7;
                        if !((_e1465 < 10i)) {
                            break;
                        }
                        let _e1472 = s_5;
                        let _e1473 = global.uCam;
                        let _e1474 = rd;
                        let _e1475 = g0_;
                        let _e1476 = g1_;
                        let _e1477 = i_7;
                        let _e1479 = jt;
                        let _e1486 = cloudSh((_e1473 + (_e1474 * mix(_e1475, _e1476, ((f32(_e1477) + _e1479) / 10f)))));
                        s_5 = (_e1472 + _e1486);
                        continuing {
                            let _e1469 = i_7;
                            i_7 = (_e1469 + 1i);
                        }
                    }
                    let _e1488 = s_5;
                    s_5 = (_e1488 * 0.1f);
                    let _e1492 = g1_;
                    let _e1493 = g0_;
                    k_2 = (1f - exp((-((_e1492 - _e1493)) * 0.1f)));
                    let _e1501 = c_1;
                    let _e1502 = T;
                    let _e1503 = global.uSun;
                    let _e1505 = s_5;
                    let _e1507 = s_5;
                    let _e1509 = k_2;
                    let _e1513 = mu;
                    let _e1527 = global.uL;
                    c_1 = (_e1501 + ((((((_e1502 * _e1503) * _e1505) * _e1507) * _e1509) * (0.1f + (0.62f * pow(max(((_e1513 * 0.5f) + 0.5f), 0f), 5f)))) * (1.15f - (0.6f * _e1527.y))));
                }
            }
        }
    }
    let _e1533 = c_1;
    let _e1535 = T;
    o = vec4<f32>(_e1533.x, _e1533.y, _e1533.z, (1f - _e1535));
    let _e1541 = ds;
    if (_e1541 > 0.01f) {
        let _e1544 = dw;
        let _e1545 = ds;
        local_1 = (_e1544 / _e1545);
    } else {
        let _e1547 = global.uCam;
        let _e1550 = rd;
        local_1 = (-(_e1547.y) / min(_e1550.y, -0.02f));
    }
    let _e1556 = local_1;
    oD = vec4<f32>(_e1556, 0f, 0f, 1f);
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

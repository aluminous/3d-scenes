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

fn field(p_4: vec3<f32>, fine: i32, lod: f32) -> f32 {
    var p_5: vec3<f32>;
    var fine_1: i32;
    var lod_1: f32;
    var h: f32;
    var w: vec4<f32>;
    var hh: f32;
    var d: f32;
    var q: vec3<f32>;
    var n_2: vec4<f32>;
    var am: f32;
    var cr: f32;
    var m: vec4<f32>;

    p_5 = p_4;
    fine_1 = fine;
    lod_1 = lod;
    let _e23 = p_5;
    h = ((_e23.y - CB) / 3.5f);
    let _e29 = h;
    let _e32 = h;
    if ((_e29 < 0f) || (_e32 > 1f)) {
        return -0.3f;
    }
    let _e37 = p_5;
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
    let _e91 = p_5;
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

fn cloudSh(p_6: vec3<f32>) -> f32 {
    var p_7: vec3<f32>;
    var q_1: vec2<f32>;
    var u_4: vec2<f32>;
    var e_2: vec2<f32>;

    p_7 = p_6;
    let _e8 = p_7;
    let _e10 = global.uL;
    let _e12 = global.uL;
    let _e18 = p_7;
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

fn cloudOD(p_8: vec3<f32>) -> f32 {
    var p_9: vec3<f32>;
    var q_2: vec2<f32>;
    var u_5: vec2<f32>;
    var e_3: vec2<f32>;
    var b_1: vec4<f32>;

    p_9 = p_8;
    let _e8 = p_9;
    let _e10 = global.uL;
    let _e12 = global.uL;
    let _e18 = p_9;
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
    let _e56 = p_9;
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
    var p_10: vec3<f32>;
    var lod_2: f32;
    var d_1: f32;
    var mn: f32;
    var a: f32;
    var b_2: f32;
    var k: i32;
    var m_1: f32;
    var cr_1: f32;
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
    var p_11: vec3<f32>;
    var u_6: f32;
    var uu: f32;
    var s_4: vec2<f32>;
    var f: vec3<f32>;
    var x_2: f32;
    var fx: vec2<f32>;
    var fine_2: f32;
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
    var w_1: vec3<f32>;
    var g0_: f32;
    var g1_: f32;
    var s_5: f32 = 0f;
    var i_7: i32 = 0i;
    var k_2: f32;
    var local_1: f32;

    let _e51 = gl_FragCoord_1;
    let _e53 = global.uJit;
    let _e55 = global.uRes;
    uv_2 = ((_e51.xy + _e53) / _e55);
    let _e58 = uv_2;
    let _e59 = ray(_e58);
    rd = _e59;
    let _e61 = gl_FragCoord_1;
    let _e63 = ign(_e61.xy);
    let _e64 = global.uFrame;
    jt = fract((_e63 + (_e64 * 0.618034f)));
    let _e70 = global.uCam;
    let _e73 = rd;
    ta = ((CT - _e70.y) / _e73.y);
    let _e77 = global.uCam;
    let _e80 = rd;
    tb = ((CB - _e77.y) / _e80.y);
    let _e84 = ta;
    let _e85 = tb;
    t0_ = min(_e84, _e85);
    let _e88 = ta;
    let _e89 = tb;
    t1_ = max(_e88, _e89);
    let _e92 = global.uCam;
    let _e95 = global.uCam;
    if ((_e92.y < CT) && (_e95.y > CB)) {
        {
            t0_ = 0f;
            let _e100 = rd;
            if (_e100.y > 0f) {
                let _e104 = ta;
                local = _e104;
            } else {
                let _e105 = tb;
                local = _e105;
            }
            let _e107 = local;
            t1_ = _e107;
            let _e108 = rd;
            if (abs(_e108.y) < 0.001f) {
                t1_ = 60f;
            }
        }
    }
    let _e114 = t0_;
    t0_ = max(_e114, 0f);
    let _e117 = t1_;
    t1_ = min(_e117, 60f);
    let _e123 = global.uL;
    let _e125 = global.uL;
    let _e129 = global.uL;
    l = normalize(vec3<f32>(_e123.x, max(_e125.y, 0.07f), _e129.z));
    let _e140 = rd;
    let _e141 = global.uL;
    mu = dot(_e140, _e141);
    let _e146 = mu;
    ph = (1f + (0.35f * pow(max(_e146, 0f), 6f)));
    let _e154 = t1_;
    let _e155 = t0_;
    if (_e154 > _e155) {
        {
            let _e157 = t0_;
            let _e158 = jt;
            t = (_e157 + (_e158 * 0.09f));
            let _e163 = t;
            tl = _e163;
            loop {
                let _e169 = i_5;
                if !((_e169 < 110i)) {
                    break;
                }
                {
                    let _e176 = t;
                    let _e177 = t1_;
                    let _e179 = T;
                    if ((_e176 > _e177) || (_e179 < 0.02f)) {
                        break;
                    }
                    let _e183 = global.uCam;
                    let _e184 = rd;
                    let _e185 = t;
                    p_10 = (_e183 + (_e184 * _e185));
                    let _e190 = t;
                    lod_2 = max(0f, (log2((_e190 * 0.055f)) - 0.4f));
                    let _e198 = p_10;
                    let _e200 = lod_2;
                    let _e201 = field(_e198, 1i, _e200);
                    let _e205 = t;
                    d_1 = (_e201 - (1.2f * smoothstep(1.9f, 0.7f, _e205)));
                    let _e211 = t;
                    mn = (0.026f + (_e211 * 0.0052f));
                    let _e216 = d_1;
                    if (_e216 > 0f) {
                        {
                            let _e219 = inside;
                            let _e221 = i_5;
                            if (!(_e219) && (_e221 > 0i)) {
                                {
                                    let _e225 = tl;
                                    a = _e225;
                                    let _e227 = t;
                                    b_2 = _e227;
                                    k = 0i;
                                    loop {
                                        let _e231 = k;
                                        if !((_e231 < 4i)) {
                                            break;
                                        }
                                        {
                                            let _e238 = a;
                                            let _e239 = b_2;
                                            m_1 = ((_e238 + _e239) * 0.5f);
                                            let _e244 = global.uCam;
                                            let _e245 = rd;
                                            let _e246 = m_1;
                                            let _e250 = lod_2;
                                            let _e251 = field((_e244 + (_e245 * _e246)), 1i, _e250);
                                            let _e255 = m_1;
                                            if (_e251 > (1.2f * smoothstep(1.9f, 0.7f, _e255))) {
                                                let _e259 = m_1;
                                                b_2 = _e259;
                                            } else {
                                                let _e260 = m_1;
                                                a = _e260;
                                            }
                                        }
                                        continuing {
                                            let _e235 = k;
                                            k = (_e235 + 1i);
                                        }
                                    }
                                    let _e261 = b_2;
                                    let _e263 = mn;
                                    let _e265 = jt;
                                    t = (_e261 + ((0.35f * _e263) * _e265));
                                    let _e268 = global.uCam;
                                    let _e269 = rd;
                                    let _e270 = t;
                                    p_10 = (_e268 + (_e269 * _e270));
                                    let _e273 = p_10;
                                    let _e275 = lod_2;
                                    let _e276 = field(_e273, 1i, _e275);
                                    let _e280 = t;
                                    d_1 = max((_e276 - (1.2f * smoothstep(1.9f, 0.7f, _e280))), 0.004f);
                                }
                            }
                            inside = true;
                            let _e289 = gP;
                            cr_1 = smoothstep(0.34f, 0.74f, _e289);
                            let _e292 = p_10;
                            h_1 = ((_e292.y - CB) / 3.5f);
                            let _e298 = d_1;
                            let _e303 = gT;
                            let _e313 = h_1;
                            let _e317 = gH;
                            let _e325 = h_1;
                            let _e327 = gR;
                            den = ((min((_e298 * mix(170f, 70f, smoothstep(0.2f, 0.6f, _e303))), 1f) * mix(5f, 60f, max(smoothstep(0.03f, 0.3f, _e313), smoothstep(0.06f, 0.3f, _e317)))) * mix(1f, smoothstep(-0.004f, 0.045f, _e325), _e327));
                            let _e332 = den;
                            let _e334 = mn;
                            a_1 = (1f - exp((-(_e332) * _e334)));
                            let _e339 = p_10;
                            let _e340 = l;
                            let _e345 = lod_2;
                            let _e346 = field((_e339 + (_e340 * 0.07f)), 1i, _e345);
                            f1_ = _e346;
                            let _e348 = p_10;
                            let _e349 = l;
                            let _e354 = lod_2;
                            let _e355 = field((_e348 + (_e349 * 0.23f)), 0i, _e354);
                            f2_ = _e355;
                            let _e357 = p_10;
                            let _e364 = lod_2;
                            let _e365 = field((_e357 + vec3<f32>(0f, 0.2f, 0f)), 0i, _e364);
                            fu = _e365;
                            let _e367 = f1_;
                            let _e372 = f2_;
                            let _e378 = p_10;
                            let _e379 = l;
                            let _e383 = cloudOD((_e378 + (_e379 * 0.25f)));
                            let _e385 = global.uL;
                            od = (((max(_e367, 0f) * 0.1f) + (max(_e372, 0f) * 0.25f)) + (_e383 * min((1f / max(_e385.y, 0.2f)), 2.2f)));
                            let _e395 = od;
                            s_2 = exp((-(_e395) * 26f));
                            let _e403 = d_1;
                            let _e404 = fu;
                            up = smoothstep(-0.03f, 0.15f, (_e403 - _e404));
                            let _e408 = s_2;
                            let _e413 = d_1;
                            let _e414 = f2_;
                            let _e423 = d_1;
                            let _e424 = f1_;
                            let _e431 = cr_1;
                            let _e436 = up;
                            L = ((((_e408 * mix(0.3f, 1f, smoothstep(-0.08f, 0.13f, (_e413 - _e414)))) * mix(0.6f, 1f, smoothstep(-0.03f, 0.035f, (_e423 - _e424)))) * mix(0.45f, 1f, _e431)) * mix(0.66f, 1f, _e436));
                            let _e443 = L;
                            let _e449 = L;
                            lt = ((0.6f * smoothstep(0.08f, 0.42f, _e443)) + (0.4f * smoothstep(0.42f, 0.92f, _e449)));
                            let _e454 = global.uBase;
                            let _e455 = global.uShade;
                            let _e458 = up;
                            let _e464 = h_1;
                            let _e468 = sat(((0.1f + (0.52f * _e458)) + (0.5f * smoothstep(0f, 0.55f, _e464))));
                            let _e473 = cr_1;
                            let _e476 = global.uSun;
                            let _e479 = s_2;
                            sd_1 = ((mix(_e454, _e455, vec3(_e468)) * mix(0.8f, 1.07f, _e473)) + ((_e476 * 0.07f) * _e479));
                            let _e483 = gR;
                            let _e486 = h_1;
                            let _e487 = gP;
                            bl = (_e483 * smoothstep(0.2f, 0.015f, (_e486 + ((_e487 - 0.5f) * 0.14f))));
                            let _e497 = gR;
                            let _e500 = sat((_e497 * 5f));
                            yb = (CB + (0.42f * _e500));
                            let _e504 = sd_1;
                            let _e506 = gR;
                            let _e511 = h_1;
                            sd_1 = (_e504 * (1f - ((_e506 * 0.5f) * smoothstep(1f, 0.15f, _e511))));
                            let _e516 = sd_1;
                            let _e517 = global.uBase;
                            let _e520 = global.uShade;
                            let _e524 = bl;
                            sd_1 = mix(_e516, ((_e517 * 0.74f) + (_e520 * 0.08f)), vec3((_e524 * 0.85f)));
                            let _e529 = lt;
                            let _e531 = gR;
                            let _e536 = h_1;
                            let _e542 = bl;
                            lt = (_e529 * ((1f - ((_e531 * 0.22f) * smoothstep(0.7f, 0.1f, _e536))) * (1f - (0.8f * _e542))));
                            let _e547 = sd_1;
                            let _e548 = global.uLit;
                            let _e549 = ph;
                            let _e551 = lt;
                            let _e552 = global.uGlow;
                            q_3 = mix(_e547, (_e548 * _e549), vec3((_e551 * _e552)));
                            let _e557 = global.uFlash;
                            if (_e557 > 0.004f) {
                                let _e560 = q_3;
                                let _e561 = p_10;
                                let _e562 = flashAt(_e561);
                                let _e565 = cr_1;
                                q_3 = (_e560 + (_e562 * (0.5f + (0.8f * _e565))));
                            }
                            let _e570 = q_3;
                            let _e571 = global.uSun;
                            let _e577 = lt;
                            let _e580 = lt;
                            q_3 = (_e570 + ((((_e571 * vec3<f32>(1f, 0.52f, 0.42f)) * _e577) * (1f - _e580)) * 0.34f));
                            let _e586 = mu;
                            if (_e586 > 0.1f) {
                                {
                                    let _e589 = p_10;
                                    let _e590 = rd;
                                    pt = (_e589 + (_e590 * 0.32f));
                                    let _e596 = pt;
                                    let _e598 = yb;
                                    pt.y = max(_e596.y, _e598);
                                    let _e602 = pt;
                                    let _e604 = lod_2;
                                    let _e605 = field(_e602, 0i, _e604);
                                    thin = smoothstep(0.03f, -0.1f, _e605);
                                    let _e608 = q_3;
                                    let _e609 = global.uSun;
                                    let _e610 = thin;
                                    let _e613 = s_2;
                                    let _e616 = mu;
                                    q_3 = (_e608 + ((((_e609 * _e610) * (0.25f + _e613)) * pow(_e616, 5f)) * 1.1f));
                                }
                            }
                            let _e624 = t;
                            fog = (1f - exp(-(pow((_e624 * 0.021f), 1.5f))));
                            let _e633 = q_3;
                            let _e634 = global.uHaze;
                            let _e635 = fog;
                            q_3 = mix(_e633, _e634, vec3(_e635));
                            let _e638 = c_1;
                            let _e639 = T;
                            let _e640 = a_1;
                            let _e642 = q_3;
                            c_1 = (_e638 + ((_e639 * _e640) * _e642));
                            let _e645 = dw;
                            let _e646 = T;
                            let _e647 = a_1;
                            let _e649 = t;
                            dw = (_e645 + ((_e646 * _e647) * _e649));
                            let _e652 = ds;
                            let _e653 = T;
                            let _e654 = a_1;
                            ds = (_e652 + (_e653 * _e654));
                            let _e657 = T;
                            let _e659 = a_1;
                            T = (_e657 * (1f - _e659));
                            let _e662 = t;
                            let _e663 = mn;
                            t = (_e662 + _e663);
                        }
                    } else {
                        {
                            let _e665 = d_1;
                            let _e669 = mn;
                            let _e671 = t;
                            st = clamp((-(_e665) * 1.05f), _e669, (0.48f + (_e671 * 0.02f)));
                            let _e679 = d_1;
                            let _e683 = gP;
                            let _e688 = gH;
                            let _e693 = gT;
                            v = (((smoothstep(-0.065f, -0.005f, _e679) * smoothstep(0.62f, 0.8f, _e683)) * smoothstep(0.55f, 0.1f, _e688)) * smoothstep(0.35f, 0.65f, _e693));
                            let _e697 = v;
                            let _e700 = t;
                            if ((_e697 > 0.02f) && (_e700 > 2.2f)) {
                                {
                                    let _e704 = st;
                                    let _e706 = t;
                                    st = min(_e704, (0.1f + (_e706 * 0.006f)));
                                    let _e712 = v;
                                    let _e716 = st;
                                    a_2 = (1f - exp(((-(_e712) * 2.2f) * _e716)));
                                    let _e721 = p_10;
                                    let _e722 = cloudOD(_e721);
                                    s_3 = exp((-(_e722) * 26f));
                                    let _e729 = t;
                                    fog_1 = (1f - exp(-(pow((_e729 * 0.021f), 1.5f))));
                                    let _e738 = global.uBase;
                                    let _e739 = global.uShade;
                                    let _e743 = global.uLit;
                                    let _e745 = s_3;
                                    let _e747 = global.uGlow;
                                    let _e751 = global.uHaze;
                                    let _e752 = fog_1;
                                    q_4 = mix(mix(mix(_e738, _e739, vec3(0.75f)), _e743, vec3(((0.62f * _e745) * _e747))), _e751, vec3(_e752));
                                    let _e756 = c_1;
                                    let _e757 = T;
                                    let _e758 = a_2;
                                    let _e760 = q_4;
                                    c_1 = (_e756 + ((_e757 * _e758) * _e760));
                                    let _e763 = dw;
                                    let _e764 = T;
                                    let _e765 = a_2;
                                    let _e767 = t;
                                    dw = (_e763 + ((_e764 * _e765) * _e767));
                                    let _e770 = ds;
                                    let _e771 = T;
                                    let _e772 = a_2;
                                    ds = (_e770 + (_e771 * _e772));
                                    let _e775 = T;
                                    let _e777 = a_2;
                                    T = (_e775 * (1f - _e777));
                                }
                            }
                            inside = false;
                            let _e781 = t;
                            tl = _e781;
                            let _e782 = t;
                            let _e783 = st;
                            t = (_e782 + _e783);
                        }
                    }
                }
                continuing {
                    let _e173 = i_5;
                    i_5 = (_e173 + 1i);
                }
            }
        }
    }
    let _e785 = T;
    if (_e785 < 0.02f) {
        {
            let _e788 = c_1;
            let _e790 = T;
            c_1 = (_e788 / vec3((1f - _e790)));
            T = 0f;
        }
    }
    let _e795 = global.uSquall;
    let _e798 = T;
    let _e802 = rd;
    if (((_e795 > 0f) && (_e798 > 0.02f)) && (_e802.y < -0.01f)) {
        loop {
            let _e809 = i_6;
            if !((_e809 < 5i)) {
                break;
            }
            {
                let _e816 = i_6;
                let _e818 = global.uSq[_e816];
                q_5 = _e818;
                let _e820 = q_5;
                if (_e820.w < 0.01f) {
                    continue;
                }
                let _e824 = i_6;
                let _e826 = global.uSl[_e824];
                LEAN = _e826.xy;
                let _e829 = global.uCam;
                let _e831 = LEAN;
                let _e832 = global.uCam;
                let _e837 = q_5;
                a2_ = ((_e829.xz - (_e831 * (_e832.y - CB))) - _e837.xy);
                let _e841 = rd;
                let _e843 = LEAN;
                let _e844 = rd;
                v_1 = (_e841.xz - (_e843 * _e844.y));
                let _e849 = q_5;
                R = ((_e849.z * 1.9f) + 0.08f);
                let _e856 = v_1;
                let _e857 = v_1;
                A = dot(_e856, _e857);
                let _e860 = a2_;
                let _e861 = v_1;
                B = dot(_e860, _e861);
                let _e864 = B;
                let _e865 = B;
                let _e867 = A;
                let _e868 = a2_;
                let _e869 = a2_;
                let _e871 = R;
                let _e872 = R;
                D = ((_e864 * _e865) - (_e867 * (dot(_e868, _e869) - (_e871 * _e872))));
                let _e878 = D;
                if (_e878 <= 0f) {
                    continue;
                }
                let _e881 = D;
                D = sqrt(_e881);
                let _e883 = B;
                let _e885 = D;
                let _e887 = A;
                let _e890 = global.uCam;
                let _e893 = rd;
                ta_1 = max(max(((-(_e883) - _e885) / _e887), ((1.55f - _e890.y) / _e893.y)), 0.2f);
                let _e900 = B;
                let _e902 = D;
                let _e904 = A;
                let _e906 = global.uCam;
                let _e909 = rd;
                tb_1 = min(((-(_e900) + _e902) / _e904), (-(_e906.y) / _e909.y));
                let _e914 = tb_1;
                let _e915 = ta_1;
                if (_e914 <= _e915) {
                    continue;
                }
                let _e917 = tb_1;
                let _e918 = ta_1;
                ds2_ = ((_e917 - _e918) / 14f);
                let _e924 = ta_1;
                lo_2 = max(0f, log2((_e924 * 0.06f)));
                let _e930 = mu;
                bow = degrees(acos(clamp(-(_e930), -1f, 1f)));
                let _e942 = bow;
                let _e952 = global.uNight;
                rb = (smoothstep(vec3(1.7f), vec3(0f), abs((vec3(_e942) - vec3<f32>(42.4f, 41f, 39.6f)))) * (1f - _e952));
                k_1 = 0i;
                loop {
                    let _e958 = k_1;
                    if !((_e958 < 14i)) {
                        break;
                    }
                    {
                        let _e965 = ta_1;
                        let _e966 = ds2_;
                        let _e967 = k_1;
                        let _e969 = jt;
                        tt = (_e965 + (_e966 * (f32(_e967) + _e969)));
                        let _e974 = global.uCam;
                        let _e975 = rd;
                        let _e976 = tt;
                        p_11 = (_e974 + (_e975 * _e976));
                        let _e980 = p_11;
                        let _e982 = p_11;
                        let _e988 = textureSampleLevel(T_tT, S_tT, (_e982.xz / vec2(56f)), 1f);
                        if (_e980.y < _e988.x) {
                            break;
                        }
                        let _e991 = p_11;
                        u_6 = ((CB - _e991.y) / CB);
                        let _e996 = u_6;
                        uu = max(_e996, 0f);
                        let _e1000 = p_11;
                        let _e1002 = q_5;
                        let _e1005 = i_6;
                        let _e1006 = uu;
                        let _e1007 = lean(_e1005, _e1006);
                        s_4 = ((_e1000.xz - _e1002.xy) + _e1007);
                        let _e1010 = i_6;
                        let _e1011 = s_4;
                        let _e1012 = uu;
                        let _e1013 = lo_2;
                        let _e1014 = shafts(_e1010, _e1011, _e1012, _e1013);
                        f = _e1014;
                        let _e1016 = f;
                        if (_e1016.x < 0.004f) {
                            continue;
                        }
                        let _e1020 = T;
                        if (_e1020 < 0.02f) {
                            break;
                        }
                        let _e1023 = s_4;
                        let _e1024 = global.uR;
                        x_2 = dot(_e1023, _e1024.xz);
                        let _e1028 = x_2;
                        let _e1031 = f;
                        let _e1036 = i_6;
                        let _e1038 = global.uSr[_e1036];
                        let _e1041 = p_11;
                        let _e1045 = global.uT;
                        let _e1050 = lo_2;
                        let _e1051 = textureSampleLevel(T_tN, S_tN, vec2<f32>((((_e1028 / 1.9f) + (_e1031.y * 0.03f)) + _e1038.w), ((_e1041.y * 0.055f) + (_e1045 * 0.016f))), _e1050);
                        fx = _e1051.xw;
                        let _e1054 = fx;
                        fine_2 = _e1054.y;
                        let _e1059 = fx;
                        sheet = smoothstep(0.38f, 0.6f, _e1059.x);
                        let _e1064 = f;
                        let _e1069 = f;
                        let _e1074 = fx;
                        let _e1085 = sheet;
                        let _e1089 = uu;
                        f.x = (_e1064.x * (smoothstep(0f, 0.75f, (((1.46f - _e1069.z) * 1.1f) + ((_e1074.x - 0.51f) * 3.4f))) * mix(1f, mix(0.66f, 1.22f, _e1085), smoothstep(-0.05f, 0.5f, _e1089))));
                        let _e1096 = f;
                        let _e1100 = uu;
                        reach = smoothstep(-0.35f, 0.55f, ((_e1096.x * 2.6f) - (_e1100 * 0.8f)));
                        let _e1106 = f;
                        let _e1108 = reach;
                        let _e1112 = f;
                        let _e1121 = fine_2;
                        let _e1125 = q_5;
                        den_1 = ((((_e1106.x * _e1108) * (0.6f + (0.7f * _e1112.y))) * mix(0.62f, 1.38f, smoothstep(0.38f, 0.62f, _e1121))) * _e1125.w);
                        let _e1131 = uu;
                        let _e1133 = q_5;
                        let _e1136 = f;
                        let _e1143 = fine_2;
                        let _e1154 = f;
                        let _e1158 = q_5;
                        hem = ((smoothstep(0.06f, -0.24f, ((_e1131 - (((0.56f * _e1133.w) * _e1136.x) * (0.35f + (0.65f * smoothstep(0.35f, 0.65f, _e1143))))) - 0.05f)) * smoothstep(0.08f, 0.85f, _e1154.x)) * _e1158.w);
                        let _e1162 = p_11;
                        let _e1164 = global.uT;
                        let _e1173 = i_6;
                        let _e1175 = global.uSr[_e1173];
                        let _e1179 = lo_2;
                        let _e1180 = textureSampleLevel(T_tN, S_tN, (((_e1162.xz - (_e1164 * vec2<f32>(0.03f, 0.016f))) / vec2(2.3f)) + vec2(_e1175.w)), _e1179);
                        mb = _e1180.w;
                        let _e1183 = p_11;
                        let _e1190 = mb;
                        let _e1198 = f;
                        let _e1206 = mb;
                        let _e1211 = q_5;
                        mist = (((exp((-(_e1183.y) / (0.05f + (0.24f * smoothstep(0.38f, 0.62f, _e1190))))) * smoothstep(0.1f, 0.75f, _e1198.x)) * (0.55f + (0.9f * smoothstep(0.4f, 0.6f, _e1206)))) * _e1211.w);
                        let _e1216 = den_1;
                        let _e1219 = hem;
                        let _e1223 = mist;
                        let _e1228 = ds2_;
                        al = (1f - exp((-((((_e1216 * 4.2f) + (_e1219 * 4.2f)) + (_e1223 * 2.7f))) * _e1228)));
                        let _e1233 = al;
                        if (_e1233 < 0.002f) {
                            continue;
                        }
                        let _e1236 = p_11;
                        let _e1237 = cloudSh(_e1236);
                        let _e1240 = uu;
                        sh = (_e1237 * smoothstep(-0.05f, 0.65f, _e1240));
                        let _e1245 = tt;
                        fog_2 = (1f - exp(-(pow((_e1245 * 0.021f), 1.5f))));
                        let _e1254 = f;
                        let _e1256 = sat(_e1254.x);
                        core = _e1256;
                        let _e1258 = global.uBase;
                        let _e1261 = global.uShade;
                        let _e1265 = global.uShade;
                        let _e1266 = global.uHaze;
                        let _e1274 = uu;
                        w_1 = mix(((_e1258 * 0.86f) + (_e1261 * 0.06f)), (mix(_e1265, _e1266, vec3(0.42f)) * 1.06f), vec3(smoothstep(-0.02f, 0.9f, _e1274)));
                        let _e1279 = w_1;
                        let _e1280 = w_1;
                        let _e1292 = core;
                        let _e1295 = uu;
                        w_1 = (mix(_e1279, vec3(dot(_e1280, vec3<f32>(0.25f, 0.5f, 0.25f))), vec3(0.38f)) * mix(1.08f, 0.8f, (_e1292 * (1f - (0.5f * _e1295)))));
                        let _e1301 = w_1;
                        let _e1302 = global.uLit;
                        let _e1303 = global.uGlow;
                        let _e1305 = sh;
                        let _e1309 = f;
                        let _e1314 = global.uSun;
                        let _e1315 = sh;
                        let _e1319 = mu;
                        let _e1327 = core;
                        w_1 = (_e1301 + ((((_e1302 * _e1303) * _e1305) * (0.1f + (0.17f * _e1309.y))) + ((_e1314 * _e1315) * (0.05f + ((0.42f * pow(max(_e1319, 0f), 5f)) * (1f - (0.5f * _e1327)))))));
                        let _e1335 = w_1;
                        let _e1336 = global.uShade;
                        let _e1339 = global.uHaze;
                        let _e1343 = global.uLit;
                        let _e1344 = global.uGlow;
                        let _e1346 = sh;
                        let _e1351 = mist;
                        let _e1354 = sat((_e1351 * 1.3f));
                        w_1 = mix(_e1335, (((_e1336 * 0.72f) + (_e1339 * 0.3f)) + (((_e1343 * _e1344) * _e1346) * 0.36f)), vec3(_e1354));
                        let _e1357 = w_1;
                        let _e1358 = global.uBase;
                        let _e1361 = global.uShade;
                        let _e1365 = hem;
                        let _e1368 = sat((_e1365 * 1.4f));
                        w_1 = mix(_e1357, ((_e1358 * 0.8f) + (_e1361 * 0.08f)), vec3((_e1368 * 0.85f)));
                        let _e1373 = w_1;
                        let _e1374 = global.uSun;
                        let _e1375 = sh;
                        let _e1377 = rb;
                        w_1 = (_e1373 + (((_e1374 * _e1375) * _e1377) * 0.55f));
                        let _e1382 = global.uFlash;
                        if (_e1382 > 0.004f) {
                            let _e1385 = w_1;
                            let _e1386 = p_11;
                            let _e1388 = p_11;
                            let _e1392 = p_11;
                            let _e1395 = flashAt(vec3<f32>(_e1386.x, (_e1388.y + 0.8f), _e1392.z));
                            w_1 = (_e1385 + (_e1395 * 0.8f));
                        }
                        let _e1399 = c_1;
                        let _e1400 = T;
                        let _e1401 = al;
                        let _e1403 = w_1;
                        let _e1404 = global.uHaze;
                        let _e1405 = fog_2;
                        c_1 = (_e1399 + ((_e1400 * _e1401) * mix(_e1403, _e1404, vec3(_e1405))));
                        let _e1410 = dw;
                        let _e1411 = T;
                        let _e1412 = al;
                        let _e1414 = tt;
                        dw = (_e1410 + ((_e1411 * _e1412) * _e1414));
                        let _e1417 = ds;
                        let _e1418 = T;
                        let _e1419 = al;
                        ds = (_e1417 + (_e1418 * _e1419));
                        let _e1422 = T;
                        let _e1424 = al;
                        T = (_e1422 * (1f - _e1424));
                    }
                    continuing {
                        let _e962 = k_1;
                        k_1 = (_e962 + 1i);
                    }
                }
            }
            continuing {
                let _e813 = i_6;
                i_6 = (_e813 + 1i);
            }
        }
    }
    let _e1427 = rd;
    if (_e1427.y < -0.02f) {
        {
            let _e1433 = global.uCam;
            let _e1436 = rd;
            g0_ = max(0f, ((1.5f - _e1433.y) / _e1436.y));
            let _e1441 = global.uCam;
            let _e1444 = rd;
            g1_ = min((-(_e1441.y) / _e1444.y), 45f);
            let _e1450 = g1_;
            let _e1451 = g0_;
            let _e1453 = T;
            if ((_e1450 > _e1451) && (_e1453 > 0.02f)) {
                {
                    loop {
                        let _e1461 = i_7;
                        if !((_e1461 < 10i)) {
                            break;
                        }
                        let _e1468 = s_5;
                        let _e1469 = global.uCam;
                        let _e1470 = rd;
                        let _e1471 = g0_;
                        let _e1472 = g1_;
                        let _e1473 = i_7;
                        let _e1475 = jt;
                        let _e1482 = cloudSh((_e1469 + (_e1470 * mix(_e1471, _e1472, ((f32(_e1473) + _e1475) / 10f)))));
                        s_5 = (_e1468 + _e1482);
                        continuing {
                            let _e1465 = i_7;
                            i_7 = (_e1465 + 1i);
                        }
                    }
                    let _e1484 = s_5;
                    s_5 = (_e1484 * 0.1f);
                    let _e1488 = g1_;
                    let _e1489 = g0_;
                    k_2 = (1f - exp((-((_e1488 - _e1489)) * 0.1f)));
                    let _e1497 = c_1;
                    let _e1498 = T;
                    let _e1499 = global.uSun;
                    let _e1501 = s_5;
                    let _e1503 = s_5;
                    let _e1505 = k_2;
                    let _e1509 = mu;
                    let _e1523 = global.uL;
                    c_1 = (_e1497 + ((((((_e1498 * _e1499) * _e1501) * _e1503) * _e1505) * (0.1f + (0.62f * pow(max(((_e1509 * 0.5f) + 0.5f), 0f), 5f)))) * (1.15f - (0.6f * _e1523.y))));
                }
            }
        }
    }
    let _e1529 = c_1;
    let _e1531 = T;
    o = vec4<f32>(_e1529.x, _e1529.y, _e1529.z, (1f - _e1531));
    let _e1537 = ds;
    if (_e1537 > 0.01f) {
        let _e1540 = dw;
        let _e1541 = ds;
        local_1 = (_e1540 / _e1541);
    } else {
        let _e1543 = global.uCam;
        let _e1546 = rd;
        local_1 = (-(_e1543.y) / min(_e1546.y, -0.02f));
    }
    let _e1552 = local_1;
    oD = vec4<f32>(_e1552, 0f, 0f, 1f);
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

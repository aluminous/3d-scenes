enable f16;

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
var<private> gT: f16 = 0h;
var<private> gH: f16 = 0h;
var<private> gR: f16 = 0h;
var<private> gP: f16 = 0.7001953h;
var<private> gW: vec4<f16> = vec4(0h);
var<private> o: vec4<f32>;
var<private> oD: vec4<f32>;
var<private> gl_FragCoord_1_: vec4<f32>;

fn sat(x: f32) -> f32 {
    var x_1_: f32;

    x_1_ = x;
    let _e4 = x_1_;
    return clamp(_e4, 0f, 1f);
}

fn shafts(i: i32, s: vec2<f32>, u: f32, lo: f32) -> vec3<f32> {
    var i_1_: i32;
    var s_1_: vec2<f32>;
    var u_1_: f32;
    var lo_1_: f32;
    var tau: f32;
    var sd: f32;
    var g: vec4<f32>;
    var n: vec4<f32>;
    var b: f32;
    var rr: f32;
    var rim: f32;
    var e: f32;

    i_1_ = i;
    s_1_ = s;
    u_1_ = u;
    lo_1_ = lo;
    let _e72 = s_1_;
    let _e73 = i_1_;
    let _e76 = global.uSq[_e73];
    let _e77 = u_1_;
    let _e78 = u_1_;
    if (length(_e72) > (_e76.z * (2.05f + ((0.27f * _e77) * _e78)))) {
        return vec3<f32>(0f, 0f, 9f);
    }
    let _e88 = global.uT;
    let _e89 = u_1_;
    tau = (_e88 - (_e89 * 11f));
    let _e92 = i_1_;
    let _e95 = global.uSr[_e92];
    sd = _e95.w;
    let _e97 = s_1_;
    let _e98 = sd;
    let _e104 = textureSampleLevel(T_tN, S_tN, ((_e97 / vec2(5.3f)) + vec2((_e98 * 0.37f))), 2f);
    g = _e104;
    let _e105 = s_1_;
    let _e106 = g;
    let _e107 = u_1_;
    s_1_ = (_e105 + (((_e106.xw - vec2(0.5f)) * _e107) * vec2<f32>(1.1f, 0.8f)));
    let _e115 = s_1_;
    let _e116 = tau;
    let _e117 = sd;
    let _e118 = lo_1_;
    let _e126 = textureSampleLevel(T_tN, S_tN, (((_e115 + (vec2<f32>(0.023f, -0.012f) * _e116)) / vec2(2.9f)) + vec2(_e117)), _e118);
    n = _e126;
    let _e127 = s_1_;
    let _e128 = tau;
    let _e129 = sd;
    let _e138 = textureSampleLevel(T_tN, S_tN, (((_e127 / vec2(3.7f)) - (vec2<f32>(0.006f, 0.009f) * _e128)) + vec2((_e129 * 0.5f))), 1f);
    b = _e138.x;
    let _e140 = s_1_;
    let _e141 = i_1_;
    let _e144 = global.uSq[_e141];
    let _e145 = u_1_;
    let _e146 = u_1_;
    rr = (length(_e140) / (_e144.z * (1.1f + ((0.18f * _e145) * _e146))));
    let _e154 = rr;
    rim = smoothstep(0.05f, 0.8f, _e154);
    let _e156 = rr;
    let _e157 = n;
    let _e158 = b;
    let _e159 = rim;
    let _e160 = rr;
    e = (smoothstep(1.42f, 0.45f, (_e156 + ((((_e157.x - 0.5f) * 2.2f) + ((_e158 - 0.5f) * 2.6f)) * _e159))) * smoothstep(1.5f, 0.88f, _e160));
    let _e172 = e;
    let _e173 = n;
    let _e174 = n;
    let _e175 = b;
    let _e176 = rim;
    let _e177 = u_1_;
    let _e178 = n;
    let _e179 = rr;
    return vec3<f32>((_e172 * mix(0.85f, (0.42f + (0.85f * smoothstep(0.43f, 0.6f, ((((_e173.x * 0.5f) + (_e174.w * 0.12f)) + (_e175 * 0.38f)) + (0.07f * (1f - _e176)))))), smoothstep(0f, 0.45f, _e177))), smoothstep(0.4f, 0.62f, _e178.w), _e179);
}

fn lean(i_2_: i32, u_2_: f32) -> vec2<f32> {
    var i_3_: i32;
    var u_3_: f32;

    i_3_ = i_2_;
    u_3_ = u_2_;
    let _e8 = i_3_;
    let _e11 = global.uSl[_e8];
    let _e12 = u_3_;
    let _e13 = u_3_;
    return (((_e11.xy * CB) * _e12) * (0.45f + (0.55f * _e13)));
}

fn flashAt(p: vec3<f32>) -> vec3<f32> {
    var p_1_: vec3<f32>;
    var c: vec3<f32> = vec3(0f);
    var i_4_: i32 = 0i;
    var e_1_: vec3<f32>;

    p_1_ = p;
    loop {
        let _e24 = i_4_;
        if !((_e24 < 5i)) {
            break;
        }
        let _e27 = i_4_;
        let _e30 = global.uSr[_e27];
        if (_e30.z > 0.004f) {
            {
                let _e33 = p_1_;
                let _e34 = i_4_;
                let _e37 = global.uSq[_e34];
                let _e38 = i_4_;
                let _e41 = global.uSl[_e38];
                let _e42 = i_4_;
                let _e45 = global.uSq[_e42];
                let _e46 = i_4_;
                let _e49 = global.uSl[_e46];
                e_1_ = (_e33 - vec3<f32>((_e37.x + _e41.z), 1.8f, (_e45.y + _e49.w)));
                let _e58 = c;
                let _e59 = i_4_;
                let _e62 = global.uSr[_e59];
                let _e63 = e_1_;
                let _e64 = e_1_;
                let _e65 = i_4_;
                let _e68 = global.uSr[_e65];
                let _e69 = i_4_;
                let _e72 = global.uSr[_e69];
                c = (_e58 + ((_e62.z * vec3<f32>(0.42f, 0.56f, 1.2f)) * exp((-(dot(_e63, _e64)) / ((_e68.x * _e72.x) * 0.42f)))));
            }
        }
        continuing {
            let _e86 = i_4_;
            i_4_ = (_e86 + 1i);
        }
    }
    let _e88 = c;
    return _e88;
}

fn ray(uv: vec2<f32>) -> vec3<f32> {
    var uv_1_: vec2<f32>;
    var n_1_: vec2<f32>;

    uv_1_ = uv;
    let _e9 = uv_1_;
    let _e11 = global.uTan;
    n_1_ = (((_e9 * 2f) - vec2(1f)) * _e11);
    let _e17 = global.uF;
    let _e18 = n_1_;
    let _e20 = global.uR;
    let _e21 = n_1_;
    let _e23 = global.uU;
    return normalize(((_e17 + (_e18.x * _e20)) + (_e21.y * _e23)));
}

fn ign(p_2_: vec2<f32>) -> f32 {
    var p_3_: vec2<f32>;

    p_3_ = p_2_;
    let _e5 = p_3_;
    return fract((52.982918f * fract(dot(_e5, vec2<f32>(0.06711056f, 0.00583715f)))));
}

fn fieldW(p_4_: vec3<f32>, w: vec4<f32>, fine: i32, lod: f32) -> f32 {
    var p_5_: vec3<f32>;
    var w_1_: vec4<f16>;
    var fine_1_: i32;
    var lod_1_: f32;
    var h: f16;
    var hh: f16;
    var d: f16;
    var q: vec3<f32>;
    var n_2_: vec4<f16>;
    var am: f16;
    var cr: f16;
    var m: vec4<f16>;
    var local: bool;
    var local_1: bool;

    p_5_ = p_4_;
    w_1_ = vec4<f16>(w);
    fine_1_ = fine;
    lod_1_ = lod;
    let _e83 = p_5_;
    h = f16(((_e83.y - CB) / 3.5f));
    let _e88 = h;
    let _e89 = h;
    if !((_e88 < 0h)) {
        local = (_e89 > 1h);
    } else {
        local = true;
    }
    let _e93 = local;
    if _e93 {
        return -0.3f;
    }
    let _e94 = h;
    let _e95 = w_1_;
    hh = (_e94 / mix(0.19995117h, 1h, _e95.y));
    let _e99 = hh;
    gH = _e99;
    let _e100 = w_1_;
    gT = _e100.y;
    let _e102 = w_1_;
    gR = _e102.z;
    let _e104 = w_1_;
    let _e106 = global.uCover;
    let _e108 = hh;
    let _e109 = hh;
    let _e110 = hh;
    let _e111 = h;
    d = ((((_e104.x + f16(_e106)) - 0.6298828h) - (0.39990234h * min(((_e108 * _e109) * sqrt(_e110)), 2h))) - (0.26000977h * smoothstep(0.05999756h, 0h, _e111)));
    let _e124 = d;
    if (_e124 < -0.36010742h) {
        let _e126 = d;
        return f32((_e126 + 0.11999512h));
    }
    let _e129 = p_5_;
    q = _e129;
    let _e130 = q;
    let _e132 = global.uW2_;
    let _e134 = (_e130.xz - _e132);
    q.x = _e134.x;
    q.z = _e134.y;
    let _e139 = q;
    let _e141 = global.uT;
    q.y = ((_e139.y * 0.86f) - (_e141 * 0.009f));
    let _e147 = q;
    let _e148 = lod_1_;
    let _e151 = textureSampleLevel(T_t3_, S_t3_, (_e147 / vec3(5.2f)), _e148);
    n_2_ = vec4<f16>(_e151);
    let _e153 = d;
    am = mix(0.44995117h, 1h, smoothstep(-0.099975586h, 0.14001465h, _e153));
    let _e156 = hh;
    cr = smoothstep(0.049987793h, 0.5498047h, _e156);
    let _e158 = d;
    let _e159 = am;
    let _e160 = n_2_;
    let _e161 = n_2_;
    let _e162 = n_2_;
    let _e163 = cr;
    d = (_e158 + (_e159 * ((((_e160.x - 0.6801758h) * 0.3701172h) + ((_e161.y - 0.6801758h) * 0.22998047h)) + ((_e162.z - 0.6801758h) * mix(0.049987793h, 0.0949707h, _e163)))));
    let _e178 = fine_1_;
    let _e179 = d;
    if (_e178 > 0i) {
        local_1 = (_e179 > -0.14001465h);
    } else {
        local_1 = false;
    }
    let _e182 = local_1;
    if _e182 {
        {
            let _e183 = q;
            let _e184 = lod_1_;
            let _e185 = lod_1_;
            let _e193 = textureSampleLevel(T_t3_, S_t3_, ((_e183.zxy / vec3(1.37f)) + vec3(0.3f)), (_e184 + max(0f, _e185)));
            m = vec4<f16>(_e193);
            let _e195 = d;
            let _e196 = cr;
            let _e197 = n_2_;
            let _e198 = m;
            let _e199 = m;
            let _e200 = m;
            d = (_e195 + (mix(0.44995117h, 1h, _e196) * (((((_e197.w - 0.66015625h) * 0.044006348h) + ((_e198.y - 0.66015625h) * 0.04598999h)) + ((_e199.z - 0.66015625h) * 0.03100586h)) + ((_e200.w - 0.66015625h) * 0.01600647h))));
            let _e219 = n_2_;
            let _e220 = n_2_;
            let _e221 = m;
            gP = (((_e219.y * 0.44995117h) + (_e220.z * 0.35009766h)) + (_e221.y * 0.19995117h));
        }
    }
    let _e230 = d;
    return f32(_e230);
}

fn field(p_6_: vec3<f32>, fine_2_: i32, lod_2_: f32) -> f32 {
    var p_7_: vec3<f32>;
    var fine_3_: i32;
    var lod_3_: f32;
    var local_2: bool;

    p_7_ = p_6_;
    fine_3_ = fine_2_;
    lod_3_ = lod_2_;
    let _e20 = p_7_;
    let _e21 = p_7_;
    if !((_e20.y < CB)) {
        local_2 = (_e21.y > CT);
    } else {
        local_2 = true;
    }
    let _e27 = local_2;
    if _e27 {
        return -0.3f;
    }
    let _e28 = p_7_;
    let _e30 = global.uW1_;
    let _e35 = textureSampleLevel(T_tW, S_tW, ((_e28.xz - _e30) / vec2(38f)), 0f);
    gW = vec4<f16>(_e35);
    let _e37 = p_7_;
    let _e38 = gW;
    let _e39 = fine_3_;
    let _e40 = lod_3_;
    let _e19 = fieldW(_e37, vec4<f32>(_e38), _e39, _e40);
    return _e19;
}

fn cloudSh(p_8_: vec3<f32>) -> f32 {
    var p_9_: vec3<f32>;
    var q_1_: vec2<f32>;
    var u_4_: vec2<f32>;
    var e_2_: vec2<f16>;

    p_9_ = p_8_;
    let _e19 = p_9_;
    let _e21 = global.uL;
    let _e23 = global.uL;
    let _e24 = p_9_;
    q_1_ = (_e19.xz - ((_e21.xz / vec2(max(_e23.y, 0.2f))) * _e24.y));
    let _e34 = q_1_;
    let _e36 = global.uShC;
    u_4_ = ((((_e34 - _e36) / vec2(24f)) * 0.5f) + vec2(0.5f));
    let _e43 = u_4_;
    e_2_ = vec2<f16>(smoothstep(vec2(0.5f), vec2(0.42f), abs((_e43 - vec2(0.5f)))));
    let _e51 = u_4_;
    let _e52 = textureSampleLevel(T_tS, S_tS, _e51, 0f);
    let _e54 = e_2_;
    let _e55 = e_2_;
    return f32(mix(0.7001953h, vec4<f16>(_e52).x, (_e54.x * _e55.y)));
}

fn cloudOD(p_10_: vec3<f32>) -> f32 {
    var p_11_: vec3<f32>;
    var q_2_: vec2<f32>;
    var u_5_: vec2<f32>;
    var e_3_: vec2<f16>;
    var b_1_: vec4<f16>;

    p_11_ = p_10_;
    let _e22 = p_11_;
    let _e24 = global.uL;
    let _e26 = global.uL;
    let _e27 = p_11_;
    q_2_ = (_e22.xz - ((_e24.xz / vec2(max(_e26.y, 0.2f))) * _e27.y));
    let _e37 = q_2_;
    let _e39 = global.uShC;
    u_5_ = ((((_e37 - _e39) / vec2(24f)) * 0.5f) + vec2(0.5f));
    let _e46 = u_5_;
    e_3_ = vec2<f16>(smoothstep(vec2(0.5f), vec2(0.44f), abs((_e46 - vec2(0.5f)))));
    let _e54 = u_5_;
    let _e55 = textureSampleLevel(T_tS, S_tS, _e54, 0f);
    b_1_ = vec4<f16>(_e55);
    let _e57 = b_1_;
    let _e58 = b_1_;
    let _e59 = p_11_;
    let _e60 = b_1_;
    let _e61 = b_1_;
    let _e21 = sat(((f32((_e58.y - 0.049987793h)) - _e59.y) / f32(max((_e60.y - _e61.z), 0.15002441h))));
    let _e73 = e_3_;
    let _e74 = e_3_;
    return (((f32(_e57.w) * _e21) * f32(_e73.x)) * f32(_e74.y));
}

fn main_1_() {
    var uv_2_: vec2<f32>;
    var rd: vec3<f32>;
    var jt: f32;
    var ta: f32;
    var tb: f32;
    var t0_: f32;
    var t1_: f32;
    var local_3: f32;
    var c_1_: vec3<f16> = vec3(0h);
    var l: vec3<f32>;
    var T: f16 = 1h;
    var dw: f32 = 0f;
    var ds: f32 = 0f;
    var mu: f16;
    var ph: f16;
    var t: f32;
    var tl: f32;
    var inside: bool = false;
    var i_5_: i32 = 0i;
    var p_12_: vec3<f32>;
    var lod_4_: f32;
    var d_1_: f16;
    var mn: f32;
    var a: f32;
    var b_2_: f32;
    var k: i32;
    var m_1_: f32;
    var cr_1_: f16;
    var here: vec4<f16>;
    var h_1_: f16;
    var den: f16;
    var a_1_: f16;
    var f1_: f16;
    var f2_: f16;
    var fu: f16;
    var od: f16;
    var s_2_: f16;
    var up: f16;
    var L: f16;
    var lt: f16;
    var sd_1_: vec3<f16>;
    var bl: f16;
    var yb: f32;
    var q_3_: vec3<f16>;
    var pt: vec3<f32>;
    var thin: f16;
    var fog: f16;
    var st: f32;
    var v: f32;
    var a_2_: f16;
    var s_3_: f16;
    var fog_1_: f16;
    var q_4_: vec3<f16>;
    var i_6_: i32 = 0i;
    var q_5_: vec4<f32>;
    var LEAN: vec2<f32>;
    var a2_: vec2<f32>;
    var v_1_: vec2<f32>;
    var R: f32;
    var A: f32;
    var B: f32;
    var D: f32;
    var ta_1_: f32;
    var tb_1_: f32;
    var ds2_: f32;
    var lo_2_: f32;
    var bow: f32;
    var rb: vec3<f16>;
    var k_1_: i32;
    var tt: f32;
    var p_13_: vec3<f32>;
    var u_6_: f32;
    var uu: f32;
    var s_4_: vec2<f32>;
    var f: vec3<f16>;
    var x_2_: f32;
    var fx: vec2<f16>;
    var fine_4_: f16;
    var sheet: f16;
    var reach: f16;
    var den_1_: f16;
    var hem: f16;
    var mb: f16;
    var mist: f16;
    var al: f16;
    var sh: f16;
    var fog_2_: f16;
    var core: f16;
    var w_2_: vec3<f16>;
    var g0_: f32;
    var g1_: f32;
    var s_5_: f32 = 0f;
    var i_7_: i32 = 0i;
    var k_2_: f32;
    var local_1_: f32;
    var local_4: bool;
    var local_5: bool;
    var local_6: bool;
    var local_7: bool;
    var local_8: bool;
    var local_9: bool;
    var local_10: bool;

    let _e569 = gl_FragCoord_1_;
    let _e571 = global.uJit;
    let _e573 = global.uRes;
    uv_2_ = ((_e569.xy + _e571) / _e573);
    let _e577 = uv_2_;
    let _e107 = ray(_e577);
    rd = _e107;
    let _e578 = gl_FragCoord_1_;
    let _e109 = ign(_e578.xy);
    let _e581 = global.uFrame;
    jt = fract((_e109 + (_e581 * 0.618034f)));
    let _e586 = global.uCam;
    let _e587 = rd;
    ta = ((CT - _e586.y) / _e587.y);
    let _e593 = global.uCam;
    let _e594 = rd;
    tb = ((CB - _e593.y) / _e594.y);
    let _e599 = ta;
    let _e600 = tb;
    t0_ = min(_e599, _e600);
    let _e602 = ta;
    let _e603 = tb;
    t1_ = max(_e602, _e603);
    let _e606 = global.uCam;
    let _e608 = global.uCam;
    if (_e606.y < CT) {
        local_4 = (_e608.y > CB);
    } else {
        local_4 = false;
    }
    let _e613 = local_4;
    if _e613 {
        {
            t0_ = 0f;
            let _e614 = rd;
            if (_e614.y > 0f) {
                let _e617 = ta;
                local_3 = _e617;
            } else {
                let _e618 = tb;
                local_3 = _e618;
            }
            let _e619 = local_3;
            t1_ = _e619;
            let _e620 = rd;
            if (abs(_e620.y) < 0.001f) {
                t1_ = 60f;
            }
        }
    }
    let _e624 = t0_;
    t0_ = max(_e624, 0f);
    let _e626 = t1_;
    t1_ = min(_e626, 60f);
    let _e629 = global.uL;
    let _e631 = global.uL;
    let _e633 = global.uL;
    l = normalize(vec3<f32>(_e629.x, max(_e631.y, 0.07f), _e633.z));
    let _e640 = rd;
    let _e642 = global.uL;
    mu = f16(dot(_e640, _e642));
    let _e645 = mu;
    ph = (1h + (0.35009766h * pow(max(_e645, 0h), 6h)));
    let _e650 = t1_;
    let _e651 = t0_;
    if (_e650 > _e651) {
        {
            let _e653 = t0_;
            let _e654 = jt;
            t = (_e653 + (_e654 * 0.09f));
            let _e657 = t;
            tl = _e657;
            loop {
                let _e658 = i_5_;
                if !((_e658 < 110i)) {
                    break;
                }
                {
                    let _e661 = t;
                    let _e662 = t1_;
                    let _e663 = T;
                    if !((_e661 > _e662)) {
                        local_5 = (_e663 < 0.020004272h);
                    } else {
                        local_5 = true;
                    }
                    let _e667 = local_5;
                    if _e667 {
                        break;
                    }
                    let _e669 = global.uCam;
                    let _e670 = rd;
                    let _e671 = t;
                    p_12_ = (_e669 + (_e670 * _e671));
                    let _e674 = t;
                    lod_4_ = max(0f, (log2((_e674 * 0.055f)) - 0.4f));
                    let _e679 = p_12_;
                    let _e680 = lod_4_;
                    let _e149 = field(_e679, 1i, _e680);
                    let _e681 = t;
                    d_1_ = f16((_e149 - (1.2f * smoothstep(1.9f, 0.7f, _e681))));
                    let _e686 = t;
                    mn = (0.026f + (_e686 * 0.0052f));
                    let _e689 = d_1_;
                    if (_e689 > 0h) {
                        {
                            let _e691 = inside;
                            let _e692 = i_5_;
                            if !(_e691) {
                                local_6 = (_e692 > 0i);
                            } else {
                                local_6 = false;
                            }
                            let _e695 = local_6;
                            if _e695 {
                                {
                                    let _e696 = tl;
                                    a = _e696;
                                    let _e697 = t;
                                    b_2_ = _e697;
                                    k = 0i;
                                    loop {
                                        let _e698 = k;
                                        if !((_e698 < 4i)) {
                                            break;
                                        }
                                        {
                                            let _e701 = a;
                                            let _e702 = b_2_;
                                            m_1_ = ((_e701 + _e702) * 0.5f);
                                            let _e706 = global.uCam;
                                            let _e707 = rd;
                                            let _e708 = m_1_;
                                            let _e709 = lod_4_;
                                            let _e165 = field((_e706 + (_e707 * _e708)), 1i, _e709);
                                            let _e712 = m_1_;
                                            if (_e165 > (1.2f * smoothstep(1.9f, 0.7f, _e712))) {
                                                let _e716 = m_1_;
                                                b_2_ = _e716;
                                            } else {
                                                let _e717 = m_1_;
                                                a = _e717;
                                            }
                                        }
                                        continuing {
                                            let _e718 = k;
                                            k = (_e718 + 1i);
                                        }
                                    }
                                    let _e720 = b_2_;
                                    let _e721 = mn;
                                    let _e722 = jt;
                                    t = (_e720 + ((0.35f * _e721) * _e722));
                                    let _e727 = global.uCam;
                                    let _e728 = rd;
                                    let _e729 = t;
                                    p_12_ = (_e727 + (_e728 * _e729));
                                    let _e732 = p_12_;
                                    let _e733 = lod_4_;
                                    let _e173 = field(_e732, 1i, _e733);
                                    let _e734 = t;
                                    d_1_ = f16(max((_e173 - (1.2f * smoothstep(1.9f, 0.7f, _e734))), 0.004f));
                                }
                            }
                            inside = true;
                            let _e740 = gP;
                            cr_1_ = smoothstep(0.3400879h, 0.7402344h, _e740);
                            let _e742 = gW;
                            here = _e742;
                            let _e743 = p_12_;
                            h_1_ = f16(((_e743.y - CB) / 3.5f));
                            let _e748 = d_1_;
                            let _e749 = gT;
                            let _e750 = h_1_;
                            let _e751 = gH;
                            let _e752 = h_1_;
                            let _e753 = gR;
                            den = ((min((_e748 * mix(170h, 70h, smoothstep(0.19995117h, 0.60009766h, _e749))), 1h) * mix(5h, 60h, max(smoothstep(0.02999878h, 0.30004883h, _e750), smoothstep(0.05999756h, 0.30004883h, _e751)))) * mix(1h, smoothstep(-0.0040016174h, 0.045013428h, _e752), _e753));
                            let _e766 = den;
                            let _e767 = mn;
                            a_1_ = f16((1f - exp((f32(-(_e766)) * _e767))));
                            let _e774 = p_12_;
                            let _e775 = l;
                            let _e776 = lod_4_;
                            let _e205 = field((_e774 + (_e775 * 0.07f)), 1i, _e776);
                            f1_ = f16(_e205);
                            let _e780 = p_12_;
                            let _e781 = l;
                            let _e782 = lod_4_;
                            let _e208 = field((_e780 + (_e781 * 0.23f)), 0i, _e782);
                            f2_ = f16(_e208);
                            let _e786 = p_12_;
                            let _e787 = here;
                            let _e788 = lod_4_;
                            let _e213 = fieldW((_e786 + vec3<f32>(0f, 0.2f, 0f)), vec4<f32>(_e787), 0i, _e788);
                            fu = f16(_e213);
                            let _e793 = f1_;
                            let _e794 = f2_;
                            let _e795 = p_12_;
                            let _e796 = l;
                            let _e215 = cloudOD((_e795 + (_e796 * 0.25f)));
                            let _e800 = global.uL;
                            od = f16((f32(((max(_e793, 0h) * 0.099975586h) + (max(_e794, 0h) * 0.25h))) + (_e215 * min((1f / max(_e800.y, 0.2f)), 2.2f))));
                            let _e814 = od;
                            s_2_ = exp((-(_e814) * 26h));
                            let _e818 = d_1_;
                            let _e819 = fu;
                            up = smoothstep(-0.02999878h, 0.15002441h, (_e818 - _e819));
                            let _e822 = s_2_;
                            let _e823 = d_1_;
                            let _e824 = f2_;
                            let _e825 = d_1_;
                            let _e826 = f1_;
                            let _e827 = cr_1_;
                            let _e828 = up;
                            L = ((((_e822 * mix(0.30004883h, 1h, smoothstep(-0.08001709h, 0.13000488h, (_e823 - _e824)))) * mix(0.60009766h, 1h, smoothstep(-0.02999878h, 0.035003662h, (_e825 - _e826)))) * mix(0.44995117h, 1h, _e827)) * mix(0.66015625h, 1h, _e828));
                            let _e841 = L;
                            let _e842 = L;
                            lt = ((0.60009766h * smoothstep(0.08001709h, 0.41992188h, _e841)) + (0.39990234h * smoothstep(0.41992188h, 0.9199219h, _e842)));
                            let _e849 = global.uBase;
                            let _e851 = global.uShade;
                            let _e852 = up;
                            let _e853 = h_1_;
                            let _e252 = sat(f32(((0.099975586h + (0.52001953h * _e852)) + (0.5h * smoothstep(0h, 0.5498047h, _e853)))));
                            let _e860 = cr_1_;
                            let _e862 = global.uSun;
                            let _e864 = s_2_;
                            sd_1_ = vec3<f16>(((mix(_e849, _e851, vec3(_e252)) * f32(mix(0.7998047h, 1.0703125h, _e860))) + vec3<f32>(((vec3<f16>(_e862) * 0.070007324h) * _e864))));
                            let _e875 = gR;
                            let _e876 = h_1_;
                            let _e877 = gP;
                            bl = (_e875 * smoothstep(0.19995117h, 0.01499939h, (_e876 + ((_e877 - 0.5h) * 0.14001465h))));
                            let _e883 = gR;
                            let _e265 = sat(f32((_e883 * 5h)));
                            yb = (CB + (0.42f * _e265));
                            let _e888 = sd_1_;
                            let _e889 = gR;
                            let _e890 = h_1_;
                            sd_1_ = (_e888 * (1h - ((_e889 * 0.5h) * smoothstep(1h, 0.15002441h, _e890))));
                            let _e896 = sd_1_;
                            let _e898 = global.uBase;
                            let _e901 = global.uShade;
                            let _e903 = bl;
                            sd_1_ = mix(_e896, ((vec3<f16>(_e898) * 0.7402344h) + (vec3<f16>(_e901) * 0.08001709h)), vec3((_e903 * 0.85009766h)));
                            let _e910 = lt;
                            let _e911 = gR;
                            let _e912 = h_1_;
                            let _e913 = bl;
                            lt = (_e910 * ((1h - ((_e911 * 0.2199707h) * smoothstep(0.7001953h, 0.099975586h, _e912))) * (1h - (0.7998047h * _e913))));
                            let _e922 = sd_1_;
                            let _e924 = global.uLit;
                            let _e926 = ph;
                            let _e927 = lt;
                            let _e929 = global.uGlow;
                            q_3_ = mix(_e922, (vec3<f16>(_e924) * _e926), vec3((_e927 * f16(_e929))));
                            let _e936 = global.uFlash;
                            if (_e936 > 0.004f) {
                                let _e938 = q_3_;
                                let _e939 = p_12_;
                                let _e289 = flashAt(_e939);
                                let _e940 = cr_1_;
                                q_3_ = vec3<f16>((vec3<f32>(_e938) + (_e289 * f32((0.5h + (0.7998047h * _e940))))));
                            }
                            let _e948 = q_3_;
                            let _e950 = global.uSun;
                            let _e952 = lt;
                            let _e953 = lt;
                            q_3_ = (_e948 + ((((vec3<f16>(_e950) * vec3<f16>(1h, 0.52001953h, 0.41992188h)) * _e952) * (1h - _e953)) * 0.3400879h));
                            let _e961 = mu;
                            if (_e961 > 0.099975586h) {
                                {
                                    let _e963 = p_12_;
                                    let _e964 = rd;
                                    pt = (_e963 + (_e964 * 0.32f));
                                    let _e967 = pt;
                                    let _e968 = yb;
                                    pt.y = max(_e967.y, _e968);
                                    let _e972 = pt;
                                    let _e973 = lod_4_;
                                    let _e301 = field(_e972, 0i, _e973);
                                    thin = f16(smoothstep(0.03f, -0.1f, _e301));
                                    let _e976 = q_3_;
                                    let _e978 = global.uSun;
                                    let _e980 = thin;
                                    let _e981 = s_2_;
                                    let _e982 = mu;
                                    q_3_ = (_e976 + ((((vec3<f16>(_e978) * _e980) * (0.25h + _e981)) * pow(_e982, 5h)) * 1.0996094h));
                                }
                            }
                            let _e990 = t;
                            fog = f16((1f - exp(-(pow((_e990 * 0.021f), 1.5f)))));
                            let _e997 = q_3_;
                            let _e999 = global.uHaze;
                            let _e1001 = fog;
                            q_3_ = mix(_e997, vec3<f16>(_e999), vec3(_e1001));
                            let _e1004 = c_1_;
                            let _e1005 = T;
                            let _e1006 = a_1_;
                            let _e1007 = q_3_;
                            c_1_ = (_e1004 + ((_e1005 * _e1006) * _e1007));
                            let _e1011 = dw;
                            let _e1012 = T;
                            let _e1013 = a_1_;
                            let _e1014 = t;
                            dw = (_e1011 + (f32((_e1012 * _e1013)) * _e1014));
                            let _e1019 = ds;
                            let _e1020 = T;
                            let _e1021 = a_1_;
                            ds = (_e1019 + f32((_e1020 * _e1021)));
                            let _e1025 = T;
                            let _e1026 = a_1_;
                            T = (_e1025 * (1h - _e1026));
                            let _e1029 = t;
                            let _e1030 = mn;
                            t = (_e1029 + _e1030);
                        }
                    } else {
                        {
                            let _e1032 = d_1_;
                            let _e1033 = mn;
                            let _e1034 = t;
                            st = clamp(f32((-(_e1032) * 1.0498047h)), _e1033, (0.48f + (_e1034 * 0.02f)));
                            let _e1041 = d_1_;
                            let _e1042 = gP;
                            let _e1043 = gH;
                            let _e1044 = gT;
                            v = f32((((smoothstep(-0.06500244h, -0.005001068h, _e1041) * smoothstep(0.6201172h, 0.7998047h, _e1042)) * smoothstep(0.5498047h, 0.099975586h, _e1043)) * smoothstep(0.35009766h, 0.64990234h, _e1044)));
                            let _e1053 = v;
                            let _e1054 = t;
                            if (_e1053 > 0.02f) {
                                local_7 = (_e1054 > 2.2f);
                            } else {
                                local_7 = false;
                            }
                            let _e1057 = local_7;
                            if _e1057 {
                                {
                                    let _e1058 = st;
                                    let _e1059 = t;
                                    st = min(_e1058, (0.1f + (_e1059 * 0.006f)));
                                    let _e1063 = v;
                                    let _e1064 = st;
                                    a_2_ = f16((1f - exp(((-(_e1063) * 2.2f) * _e1064))));
                                    let _e1071 = p_12_;
                                    let _e336 = cloudOD(_e1071);
                                    s_3_ = f16(exp((-(_e336) * 26f)));
                                    let _e1076 = t;
                                    fog_1_ = f16((1f - exp(-(pow((_e1076 * 0.021f), 1.5f)))));
                                    let _e1084 = global.uBase;
                                    let _e1087 = global.uShade;
                                    let _e1090 = global.uLit;
                                    let _e1092 = s_3_;
                                    let _e1094 = global.uGlow;
                                    let _e1097 = global.uHaze;
                                    let _e1099 = fog_1_;
                                    q_4_ = mix(mix(mix(vec3<f16>(_e1084), vec3<f16>(_e1087), vec3(0.75h)), vec3<f16>(_e1090), vec3(((0.6201172h * _e1092) * f16(_e1094)))), vec3<f16>(_e1097), vec3(_e1099));
                                    let _e1108 = c_1_;
                                    let _e1109 = T;
                                    let _e1110 = a_2_;
                                    let _e1111 = q_4_;
                                    c_1_ = (_e1108 + ((_e1109 * _e1110) * _e1111));
                                    let _e1115 = dw;
                                    let _e1116 = T;
                                    let _e1117 = a_2_;
                                    let _e1118 = t;
                                    dw = (_e1115 + (f32((_e1116 * _e1117)) * _e1118));
                                    let _e1123 = ds;
                                    let _e1124 = T;
                                    let _e1125 = a_2_;
                                    ds = (_e1123 + f32((_e1124 * _e1125)));
                                    let _e1129 = T;
                                    let _e1130 = a_2_;
                                    T = (_e1129 * (1h - _e1130));
                                }
                            }
                            inside = false;
                            let _e1133 = t;
                            tl = _e1133;
                            let _e1134 = t;
                            let _e1135 = st;
                            t = (_e1134 + _e1135);
                        }
                    }
                }
                continuing {
                    let _e1137 = i_5_;
                    i_5_ = (_e1137 + 1i);
                }
            }
        }
    }
    let _e1139 = T;
    if (_e1139 < 0.020004272h) {
        {
            let _e1141 = c_1_;
            let _e1142 = T;
            c_1_ = (_e1141 / vec3((1h - _e1142)));
            T = 0h;
        }
    }
    let _e1147 = global.uSquall;
    let _e1148 = T;
    let _e1149 = rd;
    if (_e1147 > 0f) {
        local_8 = (_e1148 > 0.020004272h);
    } else {
        local_8 = false;
    }
    let _e1152 = local_8;
    if _e1152 {
        local_9 = (_e1149.y < -0.01f);
    } else {
        local_9 = false;
    }
    let _e1155 = local_9;
    if _e1155 {
        loop {
            let _e1156 = i_6_;
            if !((_e1156 < 5i)) {
                break;
            }
            {
                let _e1159 = i_6_;
                let _e1162 = global.uSq[_e1159];
                q_5_ = _e1162;
                let _e1163 = q_5_;
                if (_e1163.w < 0.01f) {
                    continue;
                }
                let _e1166 = i_6_;
                let _e1169 = global.uSl[_e1166];
                LEAN = _e1169.xy;
                let _e1172 = global.uCam;
                let _e1173 = LEAN;
                let _e1175 = global.uCam;
                let _e1176 = q_5_;
                a2_ = ((_e1172.xz - (_e1173 * (_e1175.y - CB))) - _e1176.xy);
                let _e1184 = rd;
                let _e1185 = LEAN;
                let _e1186 = rd;
                v_1_ = (_e1184.xz - (_e1185 * _e1186.y));
                let _e1191 = q_5_;
                R = ((_e1191.z * 1.9f) + 0.08f);
                let _e1195 = v_1_;
                let _e1196 = v_1_;
                A = dot(_e1195, _e1196);
                let _e1198 = a2_;
                let _e1199 = v_1_;
                B = dot(_e1198, _e1199);
                let _e1201 = B;
                let _e1202 = B;
                let _e1203 = A;
                let _e1204 = a2_;
                let _e1205 = a2_;
                let _e1206 = R;
                let _e1207 = R;
                D = ((_e1201 * _e1202) - (_e1203 * (dot(_e1204, _e1205) - (_e1206 * _e1207))));
                let _e1214 = D;
                if (_e1214 <= 0f) {
                    continue;
                }
                let _e1216 = D;
                D = sqrt(_e1216);
                let _e1218 = B;
                let _e1219 = D;
                let _e1220 = A;
                let _e1222 = global.uCam;
                let _e1223 = rd;
                ta_1_ = max(max(((-(_e1218) - _e1219) / _e1220), ((1.55f - _e1222.y) / _e1223.y)), 0.2f);
                let _e1233 = B;
                let _e1234 = D;
                let _e1235 = A;
                let _e1237 = global.uCam;
                let _e1238 = rd;
                tb_1_ = min(((-(_e1233) + _e1234) / _e1235), (-(_e1237.y) / _e1238.y));
                let _e1247 = tb_1_;
                let _e1248 = ta_1_;
                if (_e1247 <= _e1248) {
                    continue;
                }
                let _e1250 = tb_1_;
                let _e1251 = ta_1_;
                ds2_ = ((_e1250 - _e1251) / 14f);
                let _e1254 = ta_1_;
                lo_2_ = max(0f, log2((_e1254 * 0.06f)));
                let _e1258 = mu;
                bow = f32(degrees(acos(clamp(-(_e1258), -1h, 1h))));
                let _e1264 = bow;
                let _e1266 = global.uNight;
                rb = vec3<f16>((smoothstep(vec3(1.7f), vec3(0f), abs((vec3(_e1264) - vec3<f32>(42.4f, 41f, 39.6f)))) * (1f - _e1266)));
                k_1_ = 0i;
                loop {
                    let _e1277 = k_1_;
                    if !((_e1277 < 14i)) {
                        break;
                    }
                    {
                        let _e1280 = ta_1_;
                        let _e1281 = ds2_;
                        let _e1282 = k_1_;
                        let _e1283 = jt;
                        tt = (_e1280 + (_e1281 * (f32(_e1282) + _e1283)));
                        let _e1289 = global.uCam;
                        let _e1290 = rd;
                        let _e1291 = tt;
                        p_13_ = (_e1289 + (_e1290 * _e1291));
                        let _e1294 = p_13_;
                        let _e1295 = p_13_;
                        let _e1299 = textureSampleLevel(T_tT, S_tT, (_e1295.xz / vec2(56f)), 1f);
                        if (_e1294.y < _e1299.x) {
                            break;
                        }
                        let _e1303 = p_13_;
                        u_6_ = ((CB - _e1303.y) / CB);
                        let _e1307 = u_6_;
                        uu = max(_e1307, 0f);
                        let _e1309 = p_13_;
                        let _e1310 = q_5_;
                        let _e1311 = i_6_;
                        let _e1312 = uu;
                        let _e400 = lean(_e1311, _e1312);
                        s_4_ = ((_e1309.xz - _e1310.xy) + _e400);
                        let _e1317 = i_6_;
                        let _e1318 = s_4_;
                        let _e1319 = uu;
                        let _e1320 = lo_2_;
                        let _e401 = shafts(_e1317, _e1318, _e1319, _e1320);
                        f = vec3<f16>(_e401);
                        let _e1322 = f;
                        if (_e1322.x < 0.0040016174h) {
                            continue;
                        }
                        let _e1325 = T;
                        if (_e1325 < 0.020004272h) {
                            break;
                        }
                        let _e1327 = s_4_;
                        let _e1329 = global.uR;
                        x_2_ = dot(_e1327, _e1329.xz);
                        let _e1332 = x_2_;
                        let _e1333 = f;
                        let _e1334 = i_6_;
                        let _e1337 = global.uSr[_e1334];
                        let _e1338 = p_13_;
                        let _e1340 = global.uT;
                        let _e1341 = lo_2_;
                        let _e1354 = textureSampleLevel(T_tN, S_tN, vec2<f32>((((_e1332 / 1.9f) + f32((_e1333.y * 0.02999878h))) + _e1337.w), ((_e1338.y * 0.055f) + (_e1340 * 0.016f))), _e1341);
                        fx = vec4<f16>(_e1354).xw;
                        let _e1357 = fx;
                        fine_4_ = _e1357.y;
                        let _e1359 = fx;
                        sheet = smoothstep(0.3798828h, 0.60009766h, _e1359.x);
                        let _e1362 = f;
                        let _e1363 = f;
                        let _e1364 = fx;
                        let _e1365 = sheet;
                        let _e1366 = uu;
                        f.x = f16((f32(_e1362.x) * (f32(smoothstep(0h, 0.75h, (((1.4599609h - _e1363.z) * 1.0996094h) + ((_e1364.x - 0.5097656h) * 3.4003906h)))) * mix(1f, f32(mix(0.66015625h, 1.2197266h, _e1365)), smoothstep(-0.05f, 0.5f, _e1366)))));
                        let _e1386 = f;
                        let _e1387 = uu;
                        reach = f16(smoothstep(-0.35f, 0.55f, (f32((_e1386.x * 2.5996094h)) - (_e1387 * 0.8f))));
                        let _e1395 = f;
                        let _e1396 = reach;
                        let _e1397 = f;
                        let _e1398 = fine_4_;
                        let _e1399 = q_5_;
                        den_1_ = f16((f32((((_e1395.x * _e1396) * (0.60009766h + (0.7001953h * _e1397.y))) * mix(0.6201172h, 1.3798828h, smoothstep(0.3798828h, 0.6201172h, _e1398)))) * _e1399.w));
                        let _e1413 = uu;
                        let _e1414 = q_5_;
                        let _e1415 = f;
                        let _e1416 = fine_4_;
                        let _e1417 = f;
                        let _e1418 = q_5_;
                        hem = f16(((smoothstep(0.06f, -0.24f, ((_e1413 - (((0.56f * _e1414.w) * f32(_e1415.x)) * f32((0.35009766h + (0.64990234h * smoothstep(0.35009766h, 0.64990234h, _e1416)))))) - 0.05f)) * f32(smoothstep(0.08001709h, 0.85009766h, _e1417.x))) * _e1418.w));
                        let _e1439 = p_13_;
                        let _e1441 = global.uT;
                        let _e1442 = i_6_;
                        let _e1445 = global.uSr[_e1442];
                        let _e1446 = lo_2_;
                        let _e1456 = textureSampleLevel(T_tN, S_tN, (((_e1439.xz - (_e1441 * vec2<f32>(0.03f, 0.016f))) / vec2(2.3f)) + vec2(_e1445.w)), _e1446);
                        mb = vec4<f16>(_e1456).w;
                        let _e1459 = p_13_;
                        let _e1460 = mb;
                        let _e1461 = f;
                        let _e1462 = mb;
                        let _e1463 = q_5_;
                        mist = f16((((exp((-(_e1459.y) / f32((0.049987793h + (0.23999023h * smoothstep(0.3798828h, 0.6201172h, _e1460)))))) * f32(smoothstep(0.099975586h, 0.75h, _e1461.x))) * f32((0.5498047h + (0.89990234h * smoothstep(0.39990234h, 0.60009766h, _e1462))))) * _e1463.w));
                        let _e1484 = den_1_;
                        let _e1485 = hem;
                        let _e1486 = mist;
                        let _e1487 = ds2_;
                        al = f16((1f - exp((f32(-((((_e1484 * 4.1992188h) + (_e1485 * 4.1992188h)) + (_e1486 * 2.6992188h)))) * _e1487))));
                        let _e1499 = al;
                        if (_e1499 < 0.0020008087h) {
                            continue;
                        }
                        let _e1501 = p_13_;
                        let _e468 = cloudSh(_e1501);
                        let _e1502 = uu;
                        sh = f16((_e468 * smoothstep(-0.05f, 0.65f, _e1502)));
                        let _e1506 = tt;
                        fog_2_ = f16((1f - exp(-(pow((_e1506 * 0.021f), 1.5f)))));
                        let _e1513 = f;
                        let _e474 = sat(f32(_e1513.x));
                        core = f16(_e474);
                        let _e1518 = global.uBase;
                        let _e1520 = global.uShade;
                        let _e1522 = global.uShade;
                        let _e1524 = global.uHaze;
                        let _e1525 = uu;
                        w_2_ = vec3<f16>(mix(((_e1518 * 0.86f) + (_e1520 * 0.06f)), (mix(_e1522, _e1524, vec3(0.42f)) * 1.06f), vec3(smoothstep(-0.02f, 0.9f, _e1525))));
                        let _e1536 = w_2_;
                        let _e1537 = w_2_;
                        let _e1538 = core;
                        let _e1539 = uu;
                        w_2_ = vec3<f16>((vec3<f32>(mix(_e1536, vec3(dot(_e1537, vec3<f16>(0.25h, 0.5h, 0.25h))), vec3(0.3798828h))) * mix(1.08f, 0.8f, (f32(_e1538) * (1f - (0.5f * _e1539))))));
                        let _e1553 = w_2_;
                        let _e1555 = global.uLit;
                        let _e1558 = global.uGlow;
                        let _e1560 = sh;
                        let _e1561 = f;
                        let _e1563 = global.uSun;
                        let _e1565 = sh;
                        let _e1566 = mu;
                        let _e1567 = core;
                        w_2_ = (_e1553 + ((((vec3<f16>(_e1555) * f16(_e1558)) * _e1560) * (0.099975586h + (0.17004395h * _e1561.y))) + ((vec3<f16>(_e1563) * _e1565) * (0.049987793h + ((0.41992188h * pow(max(_e1566, 0h), 5h)) * (1h - (0.5h * _e1567)))))));
                        let _e1585 = w_2_;
                        let _e1587 = global.uShade;
                        let _e1590 = global.uHaze;
                        let _e1593 = global.uLit;
                        let _e1596 = global.uGlow;
                        let _e1598 = sh;
                        let _e1599 = mist;
                        let _e509 = sat(f32((_e1599 * 1.2998047h)));
                        w_2_ = vec3<f16>(mix(vec3<f32>(_e1585), vec3<f32>((((vec3<f16>(_e1587) * 0.72021484h) + (vec3<f16>(_e1590) * 0.30004883h)) + (((vec3<f16>(_e1593) * f16(_e1596)) * _e1598) * 0.36010742h))), vec3(_e509)));
                        let _e1614 = w_2_;
                        let _e1616 = global.uBase;
                        let _e1618 = global.uShade;
                        let _e1619 = hem;
                        let _e516 = sat(f32((_e1619 * 1.4003906h)));
                        w_2_ = vec3<f16>(mix(vec3<f32>(_e1614), ((_e1616 * 0.8f) + (_e1618 * 0.08f)), vec3((_e516 * 0.85f))));
                        let _e1630 = w_2_;
                        let _e1632 = global.uSun;
                        let _e1634 = sh;
                        let _e1635 = rb;
                        w_2_ = (_e1630 + (((vec3<f16>(_e1632) * _e1634) * _e1635) * 0.5498047h));
                        let _e1641 = global.uFlash;
                        if (_e1641 > 0.004f) {
                            let _e1643 = w_2_;
                            let _e1644 = p_13_;
                            let _e1645 = p_13_;
                            let _e1646 = p_13_;
                            let _e525 = flashAt(vec3<f32>(_e1644.x, (_e1645.y + 0.8f), _e1646.z));
                            w_2_ = vec3<f16>((vec3<f32>(_e1643) + (_e525 * 0.8f)));
                        }
                        let _e1656 = c_1_;
                        let _e1657 = T;
                        let _e1658 = al;
                        let _e1659 = w_2_;
                        let _e1661 = global.uHaze;
                        let _e1663 = fog_2_;
                        c_1_ = (_e1656 + ((_e1657 * _e1658) * mix(_e1659, vec3<f16>(_e1661), vec3(_e1663))));
                        let _e1669 = dw;
                        let _e1670 = T;
                        let _e1671 = al;
                        let _e1672 = tt;
                        dw = (_e1669 + (f32((_e1670 * _e1671)) * _e1672));
                        let _e1677 = ds;
                        let _e1678 = T;
                        let _e1679 = al;
                        ds = (_e1677 + f32((_e1678 * _e1679)));
                        let _e1683 = T;
                        let _e1684 = al;
                        T = (_e1683 * (1h - _e1684));
                    }
                    continuing {
                        let _e1687 = k_1_;
                        k_1_ = (_e1687 + 1i);
                    }
                }
            }
            continuing {
                let _e1689 = i_6_;
                i_6_ = (_e1689 + 1i);
            }
        }
    }
    let _e1691 = rd;
    if (_e1691.y < -0.02f) {
        {
            let _e1695 = global.uCam;
            let _e1696 = rd;
            g0_ = max(0f, ((1.5f - _e1695.y) / _e1696.y));
            let _e1703 = global.uCam;
            let _e1704 = rd;
            g1_ = min((-(_e1703.y) / _e1704.y), 45f);
            let _e1710 = g1_;
            let _e1711 = g0_;
            let _e1712 = T;
            if (_e1710 > _e1711) {
                local_10 = (_e1712 > 0.020004272h);
            } else {
                local_10 = false;
            }
            let _e1715 = local_10;
            if _e1715 {
                {
                    loop {
                        let _e1716 = i_7_;
                        if !((_e1716 < 10i)) {
                            break;
                        }
                        let _e1719 = s_5_;
                        let _e1721 = global.uCam;
                        let _e1722 = rd;
                        let _e1723 = g0_;
                        let _e1724 = g1_;
                        let _e1725 = i_7_;
                        let _e1726 = jt;
                        let _e544 = cloudSh((_e1721 + (_e1722 * mix(_e1723, _e1724, ((f32(_e1725) + _e1726) / 10f)))));
                        s_5_ = (_e1719 + _e544);
                        continuing {
                            let _e1734 = i_7_;
                            i_7_ = (_e1734 + 1i);
                        }
                    }
                    let _e1736 = s_5_;
                    s_5_ = (_e1736 * 0.1f);
                    let _e1738 = g1_;
                    let _e1739 = g0_;
                    k_2_ = (1f - exp((-((_e1738 - _e1739)) * 0.1f)));
                    let _e1745 = c_1_;
                    let _e1746 = T;
                    let _e1748 = global.uSun;
                    let _e1750 = s_5_;
                    let _e1751 = s_5_;
                    let _e1752 = k_2_;
                    let _e1753 = mu;
                    let _e1755 = global.uL;
                    c_1_ = vec3<f16>((vec3<f32>(_e1745) + (((((vec3<f32>((_e1746 * vec3<f16>(_e1748))) * _e1750) * _e1751) * _e1752) * f32((0.099975586h + (0.6201172h * pow(max(((_e1753 * 0.5h) + 0.5h), 0h), 5h))))) * (1.15f - (0.6f * _e1755.y)))));
                }
            }
        }
    }
    let _e1776 = c_1_;
    let _e1777 = T;
    o = vec4<f32>(vec4<f16>(_e1776.x, _e1776.y, _e1776.z, (1h - _e1777)));
    let _e1784 = ds;
    if (_e1784 > 0.01f) {
        let _e1786 = dw;
        let _e1787 = ds;
        local_1_ = (_e1786 / _e1787);
    } else {
        let _e1790 = global.uCam;
        let _e1791 = rd;
        local_1_ = (-(_e1790.y) / min(_e1791.y, -0.02f));
    }
    let _e1797 = local_1_;
    oD = vec4<f32>(_e1797, 0f, 0f, 1f);
    return;
}

@fragment
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1_ = gl_FragCoord;
    main_1_();
    let _e3_ = o;
    let _e5_ = oD;
    return FragmentOutput(_e3_, _e5_);
}

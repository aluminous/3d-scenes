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
    @location(1) oS: vec4<f32>,
    @builtin(frag_depth) gl_FragDepth: f32,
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
@group(1) @binding(10)
var T_tX: texture_2d<f32>;
@group(1) @binding(11)
var S_tX: sampler;
@group(1) @binding(12)
var T_tL: texture_2d<f32>;
@group(1) @binding(13)
var S_tL: sampler;
@group(1) @binding(16)
var T_tC: texture_2d<f32>;
@group(1) @binding(17)
var S_tC: sampler;
var<private> gCi: f32 = 0f;
var<private> o: vec4<f32>;
var<private> oS: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;
var<private> gl_FragDepth: f32;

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

fn rainAt(p: vec2<f32>) -> f32 {
    var p_1: vec2<f32>;
    var w: f32 = 0f;
    var i_4: i32 = 0i;
    var s_2: vec2<f32>;

    p_1 = p;
    loop {
        let _e8 = i_4;
        if !((_e8 < 5i)) {
            break;
        }
        let _e15 = i_4;
        let _e17 = global.uSq[_e15];
        if (_e17.w > 0.01f) {
            {
                let _e21 = p_1;
                let _e22 = i_4;
                let _e24 = global.uSq[_e22];
                let _e27 = i_4;
                let _e29 = lean(_e27, 1f);
                s_2 = ((_e21 - _e24.xy) + _e29);
                let _e32 = s_2;
                let _e33 = s_2;
                let _e35 = i_4;
                let _e37 = global.uSq[_e35];
                let _e39 = i_4;
                let _e41 = global.uSq[_e39];
                if (dot(_e32, _e33) < ((_e37.z * _e41.z) * 3.7f)) {
                    let _e47 = w;
                    let _e48 = i_4;
                    let _e50 = global.uSq[_e48];
                    let _e52 = i_4;
                    let _e53 = s_2;
                    let _e56 = shafts(_e52, _e53, 1f, 1f);
                    let _e58 = sat(_e56.x);
                    w = max(_e47, (_e50.w * _e58));
                }
            }
        }
        continuing {
            let _e12 = i_4;
            i_4 = (_e12 + 1i);
        }
    }
    let _e61 = w;
    return _e61;
}

fn flashAt(p_2: vec3<f32>) -> vec3<f32> {
    var p_3: vec3<f32>;
    var c: vec3<f32> = vec3(0f);
    var i_5: i32 = 0i;
    var e_1: vec3<f32>;

    p_3 = p_2;
    loop {
        let _e13 = i_5;
        if !((_e13 < 5i)) {
            break;
        }
        let _e20 = i_5;
        let _e22 = global.uSr[_e20];
        if (_e22.z > 0.004f) {
            {
                let _e26 = p_3;
                let _e27 = i_5;
                let _e29 = global.uSq[_e27];
                let _e31 = i_5;
                let _e33 = global.uSl[_e31];
                let _e37 = i_5;
                let _e39 = global.uSq[_e37];
                let _e41 = i_5;
                let _e43 = global.uSl[_e41];
                e_1 = (_e26 - vec3<f32>((_e29.x + _e33.z), 1.8f, (_e39.y + _e43.w)));
                let _e49 = c;
                let _e50 = i_5;
                let _e52 = global.uSr[_e50];
                let _e59 = e_1;
                let _e60 = e_1;
                let _e63 = i_5;
                let _e65 = global.uSr[_e63];
                let _e67 = i_5;
                let _e69 = global.uSr[_e67];
                c = (_e49 + ((_e52.z * vec3<f32>(0.42f, 0.56f, 1.2f)) * exp((-(dot(_e59, _e60)) / ((_e65.x * _e69.x) * 0.42f)))));
            }
        }
        continuing {
            let _e17 = i_5;
            i_5 = (_e17 + 1i);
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

fn zwin(z: f32) -> f32 {
    var z_1: f32;

    z_1 = z;
    let _e6 = z_1;
    return ((0.5f * (ZA + (ZB / max(_e6, ZN)))) + 0.5f);
}

fn cloudSh(p_4: vec3<f32>) -> f32 {
    var p_5: vec3<f32>;
    var q: vec2<f32>;
    var u_4: vec2<f32>;
    var e_2: vec2<f32>;

    p_5 = p_4;
    let _e8 = p_5;
    let _e10 = global.uL;
    let _e12 = global.uL;
    let _e18 = p_5;
    q = (_e8.xz - ((_e10.xz / vec2(max(_e12.y, 0.2f))) * _e18.y));
    let _e23 = q;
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

fn rotS(v: vec3<f32>) -> vec3<f32> {
    var v_1: vec3<f32>;
    var P: vec3<f32> = vec3<f32>(0f, 0.2425f, 0.9701f);
    var c_1: f32;
    var s_3: f32;

    v_1 = v;
    let _e9 = global.uSid;
    c_1 = cos(_e9);
    let _e12 = global.uSid;
    s_3 = sin(_e12);
    let _e15 = v_1;
    let _e16 = c_1;
    let _e18 = P;
    let _e19 = v_1;
    let _e21 = s_3;
    let _e24 = P;
    let _e25 = P;
    let _e26 = v_1;
    let _e30 = c_1;
    return (((_e15 * _e16) - (cross(_e18, _e19) * _e21)) + ((_e24 * dot(_e25, _e26)) * (1f - _e30)));
}

fn galaxy(d: vec3<f32>) -> vec3<f32> {
    var d_1: vec3<f32>;
    var G: vec3<f32> = vec3<f32>(0.7071102f, -0.16900244f, -0.68661f);
    var C: vec3<f32>;
    var E: vec3<f32>;
    var b_1: f32;
    var l: f32;
    var heart: f32;
    var q_1: vec2<f32>;
    var n1_: f32;
    var n2_: f32;
    var n3_: f32;
    var bb: f32;
    var w_1: f32;
    var band: f32;
    var glow: f32;
    var lane: f32;
    var dust: f32;

    d_1 = d;
    let _e10 = G;
    let _e11 = G;
    C = normalize((MC - (_e10 * dot(MC, _e11))));
    let _e17 = G;
    let _e18 = C;
    E = cross(_e17, _e18);
    let _e21 = d_1;
    let _e22 = G;
    b_1 = asin(clamp(dot(_e21, _e22), -1f, 1f));
    let _e29 = d_1;
    let _e30 = E;
    let _e32 = d_1;
    let _e33 = C;
    l = atan2(dot(_e29, _e30), dot(_e32, _e33));
    let _e37 = l;
    let _e39 = l;
    heart = exp(((-(_e37) * _e39) * 1.3f));
    let _e45 = l;
    let _e48 = b_1;
    q_1 = vec2<f32>((_e45 / 6.28318f), (_e48 * 0.32f));
    let _e53 = q_1;
    let _e57 = textureSampleLevel(T_tN, S_tN, (_e53 * 2f), 0f);
    n1_ = _e57.x;
    let _e60 = q_1;
    let _e69 = textureSampleLevel(T_tN, S_tN, ((_e60 * vec2<f32>(5f, 5f)) + vec2(0.3f)), 0f);
    n2_ = _e69.x;
    let _e72 = q_1;
    let _e81 = textureSampleLevel(T_tN, S_tN, ((_e72 * vec2<f32>(9f, 9f)) + vec2(0.6f)), 0f);
    n3_ = _e81.w;
    let _e84 = b_1;
    let _e85 = n1_;
    bb = (_e84 + ((_e85 - 0.5f) * 0.16f));
    let _e94 = heart;
    w_1 = mix(0.105f, 0.2f, _e94);
    let _e97 = bb;
    let _e99 = bb;
    let _e101 = w_1;
    let _e102 = w_1;
    band = exp(((-(_e97) * _e99) / (_e101 * _e102)));
    let _e107 = band;
    let _e110 = heart;
    let _e116 = n2_;
    let _e120 = n3_;
    glow = ((_e107 * (0.5f + (1.15f * _e110))) * ((0.25f + (1.25f * _e116)) + (0.7f * (_e120 - 0.5f))));
    let _e127 = bb;
    let _e130 = n2_;
    let _e136 = n3_;
    lane = abs((((_e127 + 0.012f) + ((_e130 - 0.5f) * 0.17f)) + ((_e136 - 0.5f) * 0.05f)));
    let _e147 = lane;
    let _e152 = n1_;
    let _e156 = q_1;
    let _e163 = textureSampleLevel(T_tN, S_tN, ((_e156 * 3f) + vec2(0.8f)), 0f);
    let _e168 = heart;
    let _e176 = n2_;
    let _e179 = band;
    dust = (((0.85f * smoothstep(0.065f, 0f, _e147)) * smoothstep(0.43f, 0.6f, (((_e152 * 0.5f) + (0.5f * _e163.x)) + (0.1f * _e168)))) + ((0.55f * smoothstep(0.56f, 0.7f, _e176)) * _e179));
    let _e183 = glow;
    let _e186 = dust;
    let _e187 = sat(_e186);
    let _e191 = heart;
    let _e192 = band;
    let _e194 = band;
    return vec3<f32>((_e183 * (1f - (0.82f * _e187))), (_e191 * _e192), _e194);
}

fn ch4_(p_6: vec2<f32>) -> vec4<f32> {
    var p_7: vec2<f32>;
    var q_2: vec4<f32>;

    p_7 = p_6;
    let _e2 = p_7;
    q_2 = fract((vec4<f32>(_e2.xyxy) * vec4<f32>(0.1031f, 0.103f, 0.0973f, 0.1099f)));
    let _e13 = q_2;
    let _e14 = q_2;
    let _e15 = q_2;
    q_2 = (_e13 + vec4(dot(_e14, (_e15.wzxy + vec4(33.33f)))));
    let _e23 = q_2;
    let _e25 = q_2;
    let _e28 = q_2;
    return fract(((_e23.xxyz + _e25.yzzw) * _e28.zywx));
}

fn cirrus(rd: vec3<f32>) -> vec2<f32> {
    var rd_1: vec3<f32>;
    var C_1: f32 = 15f;
    var d_2: f32;
    var fp: f32;
    var A: f32 = 0f;
    var B: f32 = 0f;
    var q_3: vec2<f32>;
    var bend: vec2<f32>;
    var i0_: vec2<f32>;
    var qq: vec2<f32>;
    var k: i32 = 0i;
    var c_2: vec2<f32>;
    var h: vec4<f32>;
    var g_1: vec4<f32>;
    var T: f32;
    var n_2: f32;
    var life: f32;
    var an: f32;
    var len: f32;
    var wid: f32;
    var e_3: vec2<f32>;
    var x_2: vec2<f32>;
    var u_5: f32;
    var local: f32;
    var sg: f32;
    var f: f32;
    var sd_1: vec2<f32>;
    var lo_2: f32;
    var a: f32;
    var dr: f32;
    var v_2: f32;
    var L: f32;
    var f1_: f32;
    var f2_: f32;
    var f3_: f32;
    var hd: f32;
    var st: f32;
    var body: f32;
    var v_3: f32;
    var R: f32;
    var S: f32;
    var a0_: f32;
    var hl: f32;
    var f1_1: f32;
    var f2_1: f32;
    var f3_1: f32;
    var x2_: f32;
    var st_1: f32;
    var body_1: f32;
    var v_4: f32;
    var rr_1: f32;
    var w_2: f32;

    rd_1 = rd;
    let _e14 = rd_1;
    if (_e14.y < 0.02f) {
        return vec2(0f);
    }
    let _e23 = global.uCam;
    let _e26 = rd_1;
    d_2 = ((11f - _e23.y) / (_e26.y + 0.015f));
    let _e32 = d_2;
    let _e33 = global.uTan;
    let _e38 = global.uRes;
    let _e41 = rd_1;
    fp = ((((_e32 * _e33.y) * 2f) / _e38.y) / sqrt((_e41.y + 0.05f)));
    let _e52 = global.uCam;
    let _e54 = rd_1;
    let _e56 = d_2;
    let _e59 = global.uT;
    q_3 = ((_e52.xz + (_e54.xz * _e56)) - (_e59 * vec2<f32>(0.105f, 0.036f)));
    let _e67 = q_3;
    let _e71 = global.uT;
    let _e78 = q_3;
    let _e82 = global.uT;
    let _e91 = q_3;
    let _e95 = q_3;
    let _e100 = global.uT;
    bend = vec2<f32>((0.9f * sin(((_e67.y / 3.9f) + (_e71 * 0.006f)))), ((1f * sin((((_e78.x / 4.3f) - (_e82 * 0.007f)) + 1.7f))) + (0.26f * sin((((_e91.x / 1.7f) + (_e95.y / 2.3f)) + (_e100 * 0.011f))))));
    let _e109 = q_3;
    let _e110 = C_1;
    i0_ = floor((_e109 / vec2(_e110)));
    let _e115 = q_3;
    let _e116 = bend;
    qq = (_e115 + _e116);
    loop {
        let _e121 = k;
        if !((_e121 < 9i)) {
            break;
        }
        {
            let _e128 = i0_;
            let _e129 = k;
            let _e134 = k;
            c_2 = (_e128 + vec2<f32>(f32(((_e129 % 3i) - 1i)), f32(((_e134 / 3i) - 1i))));
            let _e144 = c_2;
            let _e148 = ch4_((_e144 + vec2(413f)));
            h = _e148;
            let _e150 = c_2;
            let _e155 = ch4_((_e150.yx + vec2(877f)));
            g_1 = _e155;
            let _e157 = global.uT;
            let _e160 = g_1;
            let _e164 = h;
            T = ((_e157 / mix(70f, 130f, _e160.w)) + (_e164.x * 7f));
            let _e170 = T;
            n_2 = floor(_e170);
            let _e175 = T;
            let _e180 = T;
            life = (smoothstep(0f, 0.25f, fract(_e175)) * smoothstep(1f, 0.7f, fract(_e180)));
            let _e185 = h;
            let _e186 = n_2;
            h = fract((_e185 + (_e186 * vec4<f32>(0.618f, 0.754f, 0.569f, 0.327f))));
            let _e195 = life;
            let _e199 = global.uCover;
            let _e206 = c_2;
            let _e213 = n_2;
            let _e219 = textureSampleLevel(T_tN, S_tN, (((_e206 / vec2(19f)) + vec2(0.31f)) + vec2((_e213 * 0.013f))), 3f);
            let _e224 = h;
            life = (_e195 * smoothstep(0f, 0.1f, (((0.59f + (_e199 * 0.6f)) + (1.1f * smoothstep(0.42f, 0.6f, _e219.x))) - _e224.x)));
            let _e229 = life;
            if (_e229 < 0.01f) {
                continue;
            }
            let _e233 = g_1;
            an = (0.36f + ((_e233.x - 0.5f) * 0.75f));
            let _e243 = g_1;
            len = mix(5f, 13.5f, _e243.y);
            let _e249 = h;
            wid = mix(2.2f, 5.8f, _e249.w);
            let _e253 = qq;
            let _e254 = c_2;
            let _e259 = h;
            let _e268 = C_1;
            e_3 = (_e253 - (((_e254 + vec2(0.5f)) + (0.38f * ((_e259.yz * 2f) - vec2(1f)))) * _e268));
            let _e272 = an;
            let _e274 = an;
            x_2 = vec2<f32>(cos(_e272), sin(_e274));
            let _e278 = e_3;
            let _e279 = x_2;
            let _e281 = e_3;
            let _e282 = x_2;
            let _e285 = x_2;
            e_3 = vec2<f32>(dot(_e278, _e279), dot(_e281, vec2<f32>(-(_e282.y), _e285.x)));
            let _e290 = e_3;
            let _e292 = len;
            u_5 = (_e290.x / _e292);
            let _e295 = g_1;
            if (_e295.z < 0.5f) {
                local = -1f;
            } else {
                local = 1f;
            }
            let _e302 = local;
            sg = _e302;
            f = 0f;
            let _e306 = u_5;
            if (abs(_e306) > 1f) {
                continue;
            }
            let _e310 = h;
            let _e316 = n_2;
            sd_1 = ((_e310.yz * vec2<f32>(3.1f, 5.7f)) + vec2((_e316 * 0.37f)));
            let _e322 = fp;
            let _e323 = wid;
            lo_2 = (log2((_e322 / _e323)) + 5.4f);
            let _e329 = u_5;
            a = ((_e329 + 1f) * 0.5f);
            let _e335 = a;
            let _e338 = sd_1;
            let _e341 = e_3;
            let _e343 = wid;
            let _e347 = sd_1;
            let _e350 = global.uT;
            let _e356 = textureSampleLevel(T_tN, S_tN, vec2<f32>(((_e335 * 0.17f) + _e338.y), ((((_e341.y / _e343) * 0.05f) + _e347.x) - (_e350 * 0.0007f))), 1.5f);
            dr = (_e356.x - 0.5f);
            let _e361 = g_1;
            if ((_e361.z * 7f) < 4.2f) {
                {
                    let _e367 = e_3;
                    let _e369 = wid;
                    let _e371 = sg;
                    let _e374 = a;
                    let _e376 = a;
                    let _e379 = dr;
                    let _e382 = a;
                    let _e387 = a;
                    v_2 = ((((_e367.y / _e369) - (((_e371 * 0.9f) * _e374) * _e376)) + ((_e379 * 0.45f) * _e382)) / mix(0.26f, 1f, sqrt(_e387)));
                    let _e392 = v_2;
                    if (abs(_e392) > 1f) {
                        continue;
                    }
                    let _e400 = sd_1;
                    let _e402 = v_2;
                    let _e405 = sd_1;
                    let _e410 = textureSampleLevel(T_tN, S_tN, vec2<f32>(_e400.x, ((_e402 * 0.11f) + _e405.y)), 0f);
                    let _e416 = v_2;
                    let _e418 = v_2;
                    L = (0.36f + ((0.9f * smoothstep(0.34f, 0.66f, _e410.x)) * (1f - ((0.55f * _e416) * _e418))));
                    let _e424 = a;
                    let _e427 = global.uT;
                    let _e431 = sd_1;
                    let _e434 = v_2;
                    let _e437 = sd_1;
                    let _e442 = lo_2;
                    let _e446 = textureSampleLevel(T_tN, S_tN, vec2<f32>((((_e424 * 0.1f) - (_e427 * 0.0011f)) + _e431.x), ((_e434 * 0.21f) + _e437.y)), max(0f, (_e442 + 0.5f)));
                    f1_ = _e446.w;
                    let _e449 = a;
                    let _e452 = global.uT;
                    let _e456 = sd_1;
                    let _e459 = v_2;
                    let _e462 = sd_1;
                    let _e467 = lo_2;
                    let _e471 = textureSampleLevel(T_tN, S_tN, vec2<f32>((((_e449 * 0.2f) - (_e452 * 0.0021f)) + _e456.y), ((_e459 * 0.66f) + _e462.x)), max(0f, (_e467 + 2.2f)));
                    f2_ = _e471.w;
                    let _e474 = a;
                    let _e477 = global.uT;
                    let _e481 = sd_1;
                    let _e484 = v_2;
                    let _e487 = sd_1;
                    let _e492 = lo_2;
                    let _e496 = textureSampleLevel(T_tN, S_tN, vec2<f32>((((_e474 * 0.42f) - (_e477 * 0.003f)) + _e481.x), ((_e484 * 1.7f) + _e487.y)), max(0f, (_e492 + 3.4f)));
                    f3_ = _e496.w;
                    let _e499 = a;
                    hd = exp((-(_e499) * 3.4f));
                    let _e507 = f1_;
                    let _e510 = f2_;
                    let _e514 = f3_;
                    st = smoothstep(0.27f, 0.74f, (((_e507 * 0.44f) + (_e510 * 0.38f)) + (_e514 * 0.18f)));
                    let _e520 = L;
                    let _e521 = L;
                    let _e524 = a;
                    let _e528 = v_2;
                    let _e534 = a;
                    let _e535 = f1_;
                    let _e545 = hd;
                    body = (((smoothstep(_e520, (_e521 * 0.05f), _e524) * smoothstep(1f, 0.15f, abs(_e528))) * smoothstep(0f, 0.13f, (_e534 + ((_e535 - 0.5f) * 0.2f)))) * (0.5f + (0.62f * _e545)));
                    let _e552 = body;
                    let _e556 = st;
                    let _e564 = st;
                    let _e569 = body;
                    let _e571 = body;
                    f = ((smoothstep(0f, 1.15f, ((_e552 * 1.62f) - ((1f - _e556) * 1.02f))) * (0.35f + (0.65f * _e564))) + ((0.17f * _e569) * _e571));
                }
            } else {
                let _e574 = g_1;
                if ((_e574.z * 7f) < 6f) {
                    {
                        let _e580 = e_3;
                        let _e582 = wid;
                        let _e584 = sg;
                        let _e587 = u_5;
                        let _e589 = u_5;
                        let _e592 = dr;
                        v_3 = (((_e580.y / _e582) - (((_e584 * 0.45f) * _e587) * _e589)) + (_e592 * 0.7f));
                        let _e597 = v_3;
                        if (abs(_e597) > 1f) {
                            continue;
                        }
                        let _e601 = sd_1;
                        let _e603 = v_3;
                        let _e606 = sd_1;
                        let _e611 = textureSampleLevel(T_tN, S_tN, vec2<f32>(_e601.y, ((_e603 * 0.13f) + _e606.x)), 0f);
                        R = _e611.x;
                        let _e614 = sd_1;
                        let _e618 = v_3;
                        let _e621 = sd_1;
                        let _e626 = textureSampleLevel(T_tN, S_tN, vec2<f32>((_e614.x + 0.5f), ((_e618 * 0.1f) + _e621.y)), 0f);
                        S = _e626.x;
                        let _e630 = S;
                        a0_ = (((0.5f - _e630) * 1.6f) + 0.25f);
                        let _e641 = R;
                        hl = (0.34f + (1f * smoothstep(0.4f, 0.64f, _e641)));
                        let _e646 = a;
                        let _e649 = global.uT;
                        let _e653 = sd_1;
                        let _e656 = v_3;
                        let _e659 = sd_1;
                        let _e664 = lo_2;
                        let _e668 = textureSampleLevel(T_tN, S_tN, vec2<f32>((((_e646 * 0.12f) - (_e649 * 0.0015f)) + _e653.x), ((_e656 * 0.13f) + _e659.y)), max(0f, (_e664 + 0.6f)));
                        f1_1 = _e668.w;
                        let _e671 = a;
                        let _e674 = global.uT;
                        let _e678 = sd_1;
                        let _e681 = v_3;
                        let _e684 = sd_1;
                        let _e689 = lo_2;
                        let _e693 = textureSampleLevel(T_tN, S_tN, vec2<f32>((((_e671 * 0.26f) - (_e674 * 0.0026f)) + _e678.y), ((_e681 * 0.4f) + _e684.x)), max(0f, (_e689 + 1.8f)));
                        f2_1 = _e693.w;
                        let _e696 = a;
                        let _e699 = global.uT;
                        let _e703 = sd_1;
                        let _e706 = v_3;
                        let _e709 = sd_1;
                        let _e714 = lo_2;
                        let _e718 = textureSampleLevel(T_tN, S_tN, vec2<f32>((((_e696 * 0.45f) - (_e699 * 0.003f)) + _e703.x), ((_e706 * 1.1f) + _e709.y)), max(0f, (_e714 + 2.9f)));
                        f3_1 = _e718.w;
                        let _e721 = u_5;
                        let _e722 = a0_;
                        let _e727 = hl;
                        x2_ = (abs(((_e721 - _e722) + 0.25f)) / _e727);
                        let _e732 = f1_1;
                        let _e735 = f2_1;
                        let _e739 = f3_1;
                        st_1 = smoothstep(0.27f, 0.74f, (((_e732 * 0.44f) + (_e735 * 0.38f)) + (_e739 * 0.18f)));
                        let _e747 = x2_;
                        let _e751 = v_3;
                        let _e757 = u_5;
                        body_1 = ((smoothstep(1f, 0f, _e747) * smoothstep(1f, 0.25f, abs(_e751))) * smoothstep(1f, 0.7f, abs(_e757)));
                        let _e764 = body_1;
                        let _e768 = st_1;
                        let _e776 = st_1;
                        let _e781 = body_1;
                        let _e783 = body_1;
                        f = ((smoothstep(0f, 1.1f, ((_e764 * 1.5f) - ((1f - _e768) * 0.98f))) * (0.35f + (0.65f * _e776))) + ((0.14f * _e781) * _e783));
                    }
                } else {
                    {
                        let _e786 = e_3;
                        let _e788 = wid;
                        v_4 = (_e786.y / (_e788 * 1.3f));
                        let _e793 = u_5;
                        let _e794 = u_5;
                        let _e796 = v_4;
                        let _e797 = v_4;
                        let _e800 = e_3;
                        let _e804 = sd_1;
                        let _e807 = textureSampleLevel(T_tN, S_tN, ((_e800 / vec2(9f)) + _e804), 1f);
                        rr_1 = (((_e793 * _e794) + (_e796 * _e797)) + ((_e807.x - 0.5f) * 2.2f));
                        let _e815 = e_3;
                        let _e819 = e_3;
                        let _e824 = e_3;
                        let _e828 = sd_1;
                        let _e832 = textureSampleLevel(T_tN, S_tN, ((_e824 / vec2(14f)) + _e828.yx), 1.5f);
                        w_2 = (((_e815.x * 9.5f) + (_e819.y * 1.7f)) + ((_e832.x - 0.5f) * 18f));
                        let _e842 = rr_1;
                        let _e849 = w_2;
                        let _e854 = e_3;
                        let _e858 = sd_1;
                        let _e861 = fp;
                        let _e866 = textureSampleLevel(T_tN, S_tN, ((_e854 / vec2(6f)) + _e858), max(0f, log2((_e861 * 85f))));
                        let _e875 = fp;
                        f = (smoothstep(1f, 0f, _e842) * mix(0.26f, (0.13f + ((0.3f * smoothstep(-0.9f, 0.9f, sin(_e849))) * (0.5f + (_e866.y * 0.7f)))), smoothstep(0.45f, 0.12f, _e875)));
                    }
                }
            }
            let _e879 = f;
            let _e880 = life;
            f = (_e879 * _e880);
            let _e882 = A;
            let _e883 = f;
            A = (_e882 + _e883);
            let _e885 = B;
            let _e886 = f;
            B = max(_e885, _e886);
        }
        continuing {
            let _e125 = k;
            k = (_e125 + 1i);
        }
    }
    let _e889 = A;
    let _e897 = rd_1;
    let _e905 = B;
    return vec2<f32>(((1f - exp((-(_e889) * 1.25f))) * smoothstep(0.02f, 0.15f, _e897.y)), (0.8f + (0.42f * smoothstep(0.05f, 0.7f, _e905))));
}

fn sky(rd_2: vec3<f32>) -> vec3<f32> {
    var rd_3: vec3<f32>;
    var y: f32;
    var c_3: vec3<f32>;
    var s_4: f32;
    var mo: f32;
    var th: f32;
    var mk: f32;
    var g_2: vec3<f32>;
    var k_1: f32;
    var ci: vec2<f32>;
    var cc: vec3<f32>;

    rd_3 = rd_2;
    let _e23 = rd_3;
    y = max(_e23.y, 0f);
    let _e28 = global.uHor;
    let _e29 = global.uZen;
    let _e30 = y;
    let _e33 = sat((_e30 * 1.6f));
    c_3 = mix(_e28, _e29, vec3(pow(_e33, 0.55f)));
    let _e39 = global.uHaze;
    let _e40 = global.uHor;
    let _e44 = c_3;
    let _e47 = rd_3;
    c_3 = mix(mix(_e39, _e40, vec3(0.35f)), _e44, vec3(smoothstep(-0.004f, 0.13f, _e47.y)));
    let _e52 = rd_3;
    let _e53 = global.uSunD;
    s_4 = max(dot(_e52, _e53), 0f);
    let _e59 = global.uSunD;
    let _e60 = global.uMoon;
    mo = step(0.9999f, dot(_e59, _e60));
    let _e64 = c_3;
    let _e65 = global.uSun;
    let _e66 = s_4;
    let _e71 = s_4;
    let _e80 = mo;
    c_3 = (_e64 + ((_e65 * ((pow(_e66, 6f) * 0.2f) + (pow(_e71, 90f) * 0.5f))) * (1f - (0.6f * _e80))));
    let _e85 = c_3;
    let _e86 = global.uSun;
    let _e89 = s_4;
    let _e95 = mo;
    c_3 = (_e85 + (((_e86 * smoothstep(0.9994f, 0.9997f, _e89)) * 4f) * (1f - _e95)));
    let _e99 = rd_3;
    let _e100 = global.uMoon;
    th = acos(clamp(dot(_e99, _e100), -1f, 1f));
    let _e107 = global.uNight;
    let _e110 = global.uMoon;
    mk = (_e107 * smoothstep(-0.02f, 0.1f, _e110.y));
    let _e115 = global.uDark;
    let _e118 = rd_3;
    if ((_e115 > 0.45f) && (_e118.y > 0f)) {
        {
            let _e123 = rd_3;
            let _e124 = rotS(_e123);
            let _e125 = galaxy(_e124);
            g_2 = _e125;
            let _e129 = global.uDark;
            let _e133 = rd_3;
            let _e139 = mk;
            let _e141 = th;
            k_1 = ((smoothstep(0.45f, 1f, _e129) * smoothstep(0.02f, 0.34f, _e133.y)) * (1f - ((0.75f * _e139) * exp((-(_e141) * 2.6f)))));
            let _e150 = c_3;
            let _e151 = k_1;
            let _e152 = g_2;
            let _e163 = g_2;
            let _e167 = sat((_e163.y * 1.1f));
            let _e171 = k_1;
            let _e172 = g_2;
            c_3 = (_e150 + (((_e151 * _e152.x) * mix(vec3<f32>(0.11f, 0.15f, 0.33f), vec3<f32>(0.36f, 0.285f, 0.31f), vec3(_e167))) + ((_e171 * _e172.z) * vec3<f32>(0.01f, 0.012f, 0.03f))));
        }
    }
    let _e182 = c_3;
    let _e183 = mk;
    let _e188 = th;
    let _e198 = th;
    let _e208 = rd_3;
    c_3 = (_e182 + ((_e183 * ((vec3<f32>(0.4f, 0.46f, 0.62f) * exp((-(_e188) * 17f))) + (vec3<f32>(0.085f, 0.115f, 0.21f) * exp((-(_e198) * 3.6f))))) * smoothstep(-0.02f, 0.06f, _e208.y)));
    let _e213 = rd_3;
    if (_e213.y > 0f) {
        {
            let _e217 = rd_3;
            let _e218 = cirrus(_e217);
            ci = _e218;
            let _e220 = ci;
            gCi = _e220.x;
            let _e222 = global.uHor;
            let _e223 = global.uLit;
            let _e229 = global.uGlow;
            let _e233 = ci;
            let _e236 = global.uSun;
            let _e237 = s_4;
            let _e242 = s_4;
            let _e250 = mk;
            let _e256 = th;
            let _e266 = th;
            cc = ((((mix(_e222, _e223, vec3(0.72f)) * (0.55f + (0.55f * _e229))) * _e233.y) + (_e236 * ((pow(_e237, 12f) * 0.55f) + (pow(_e242, 2f) * 0.08f)))) + ((_e250 * vec3<f32>(0.42f, 0.5f, 0.7f)) * ((exp((-(_e256) * 6f)) * 0.75f) + (0.2f * smoothstep(0.035f, 0f, abs((_e266 - 0.384f)))))));
            let _e276 = c_3;
            let _e277 = cc;
            let _e278 = ci;
            let _e282 = global.uNight;
            c_3 = mix(_e276, _e277, vec3((_e278.x * mix(0.9f, 0.55f, _e282))));
        }
    }
    let _e287 = c_3;
    return _e287;
}

fn H(p_8: vec2<f32>, lod: f32) -> f32 {
    var p_9: vec2<f32>;
    var lod_1: f32;
    var h_1: f32;
    var a_1: vec4<f32>;
    var b_2: vec4<f32>;
    var k_2: f32;

    p_9 = p_8;
    lod_1 = lod;
    let _e8 = p_9;
    let _e12 = lod_1;
    let _e13 = textureSampleLevel(T_tT, S_tT, (_e8 / vec2(56f)), _e12);
    h_1 = _e13.x;
    let _e16 = h_1;
    if (_e16 < -0.031f) {
        let _e19 = h_1;
        return _e19;
    }
    let _e20 = p_9;
    let _e25 = lod_1;
    let _e29 = textureSampleLevel(T_tN, S_tN, (_e20 / vec2(1.9f)), max(0f, (_e25 - 1f)));
    a_1 = _e29;
    let _e31 = p_9;
    let _e36 = lod_1;
    let _e39 = textureSampleLevel(T_tN, S_tN, (_e31.yx / vec2(0.53f)), (_e36 + 0.5f));
    b_2 = _e39;
    let _e43 = h_1;
    k_2 = smoothstep(-0.03f, -0.001f, _e43);
    let _e46 = h_1;
    let _e49 = h_1;
    let _e52 = a_1;
    h_1 = (_e46 + ((smoothstep(0.03f, 0.22f, _e49) * (0.1f - abs((_e52.w - 0.5f)))) * 0.12f));
    let _e62 = h_1;
    let _e63 = k_2;
    let _e64 = a_1;
    let _e70 = b_2;
    let _e81 = h_1;
    let _e83 = a_1;
    let _e89 = b_2;
    return ((_e62 + (_e63 * (((_e64.x - 0.5f) * 0.0055f) + ((_e70.x - 0.5f) * 0.0026f)))) + (smoothstep(0.02f, 0.2f, _e81) * (((_e83.z - 0.6f) * 0.05f) + ((_e89.z - 0.6f) * 0.022f))));
}

fn lin(c_4: vec3<f32>) -> vec3<f32> {
    var c_5: vec3<f32>;

    c_5 = c_4;
    let _e2 = c_5;
    let _e3 = c_5;
    let _e5 = c_5;
    return ((_e2 * _e3) * ((_e5 * 0.3f) + vec3(0.7f)));
}

fn leafAmb(a_2: vec3<f32>) -> vec3<f32> {
    var a_3: vec3<f32>;

    a_3 = a_2;
    let _e4 = a_3;
    let _e5 = a_3;
    let _e19 = global.uNight;
    let _e27 = global.uNight;
    return (mix(_e4, (dot(_e5, vec3<f32>(0.3f, 0.55f, 0.15f)) * vec3<f32>(0.98f, 1.12f, 1f)), vec3((0.55f * (1f - (0.55f * _e19))))) * (1.12f - (0.34f * _e27)));
}

fn aerial(c_6: vec3<f32>, t: f32, rd_4: vec3<f32>) -> vec3<f32> {
    var c_7: vec3<f32>;
    var t_1: f32;
    var rd_5: vec3<f32>;
    var f_1: f32;

    c_7 = c_6;
    t_1 = t;
    rd_5 = rd_4;
    let _e15 = t_1;
    f_1 = (1f - exp(-(pow((_e15 * 0.021f), 1.5f))));
    let _e24 = c_7;
    let _e25 = global.uHaze;
    let _e26 = global.uHor;
    let _e29 = rd_5;
    let _e36 = global.uSun;
    let _e37 = rd_5;
    let _e38 = global.uSunD;
    let _e48 = f_1;
    return mix(_e24, (mix(_e25, _e26, vec3((smoothstep(-0.25f, 0f, _e29.y) * 0.35f))) + ((_e36 * pow(max(dot(_e37, _e38), 0f), 6f)) * 0.2f)), vec3(_e48));
}

fn landUse(p_10: vec2<f32>, m: f32, sl: f32) -> vec4<f32> {
    var p_11: vec2<f32>;
    var m_1: f32;
    var sl_1: f32;
    var a_4: f32;
    var b_3: f32;
    var T_1: vec4<f32>;
    var v_5: f32;
    var dry: f32;
    var flat: f32;
    var farm: f32;
    var ham: f32;
    var f_2: f32;
    var pn: f32;
    var path: f32;

    p_11 = p_10;
    m_1 = m;
    sl_1 = sl;
    let _e10 = p_11;
    let _e18 = textureSampleLevel(T_tN, S_tN, ((_e10 / vec2(7.3f)) + vec2(0.21f)), 0f);
    a_4 = _e18.x;
    let _e21 = p_11;
    let _e29 = textureSampleLevel(T_tN, S_tN, ((_e21 / vec2(2.6f)) + vec2(0.6f)), 1f);
    b_3 = _e29.x;
    let _e32 = p_11;
    let _e37 = textureSampleLevel(T_tT, S_tT, (_e32 / vec2(56f)), 0f);
    T_1 = _e37;
    let _e39 = T_1;
    v_5 = _e39.y;
    let _e44 = T_1;
    dry = smoothstep(0.27f, 0.1f, _e44.z);
    let _e50 = sl_1;
    flat = smoothstep(0.13f, 0.04f, _e50);
    let _e53 = v_5;
    let _e56 = sl_1;
    let _e61 = m_1;
    let _e66 = m_1;
    let _e71 = b_3;
    let _e74 = a_4;
    let _e80 = dry;
    farm = (((((_e53 * smoothstep(0.19f, 0.1f, _e56)) * smoothstep(6f, 12f, _e61)) * smoothstep(210f, 120f, _e66)) * smoothstep(0.4f, 0.46f, ((_e71 * 0.6f) + (_e74 * 0.4f)))) * _e80);
    let _e83 = v_5;
    let _e84 = flat;
    let _e88 = m_1;
    let _e93 = m_1;
    let _e98 = a_4;
    let _e101 = b_3;
    let _e107 = dry;
    ham = (((((_e83 * _e84) * smoothstep(4f, 8f, _e88)) * smoothstep(75f, 30f, _e93)) * smoothstep(0.4f, 0.52f, ((_e98 * 0.4f) + (_e101 * 0.6f)))) * _e107);
    let _e112 = a_4;
    let _e115 = b_3;
    let _e122 = sl_1;
    let _e129 = m_1;
    let _e136 = T_1;
    let _e144 = sl_1;
    let _e149 = m_1;
    let _e154 = m_1;
    let _e155 = b_3;
    f_2 = (((smoothstep(0.45f, 0.56f, (((((_e112 * 0.45f) + (_e115 * 0.55f)) + (0.1f * smoothstep(0.02f, 0.12f, _e122))) + (0.05f * smoothstep(60f, 200f, _e129))) + (0.12f * smoothstep(0.02f, 0.2f, _e136.z)))) * smoothstep(0.31f, 0.2f, _e144)) * smoothstep(4f, 9f, _e149)) * smoothstep(620f, 390f, (_e154 + ((_e155 - 0.5f) * 400f))));
    let _e164 = p_11;
    let _e172 = textureSampleLevel(T_tN, S_tN, ((_e164 / vec2(5.3f)) + vec2(0.13f)), 2.2f);
    pn = abs((_e172.x - 0.5f));
    let _e180 = pn;
    let _e184 = sl_1;
    let _e189 = m_1;
    let _e194 = m_1;
    path = (((smoothstep(0.0125f, 0.006f, _e180) * smoothstep(0.17f, 0.09f, _e184)) * smoothstep(3f, 6f, _e189)) * smoothstep(330f, 200f, _e194));
    let _e198 = f_2;
    let _e200 = farm;
    let _e204 = path;
    let _e207 = dry;
    let _e209 = farm;
    let _e210 = ham;
    let _e211 = path;
    return vec4<f32>((((_e198 * (1f - _e200)) * (1f - _e204)) * _e207), _e209, _e210, _e211);
}

fn main_1() {
    var uv_2: vec2<f32>;
    var rd_6: vec3<f32>;
    var q_4: vec2<f32>;
    var u_6: vec2<f32>;
    var a_5: f32;
    var sk: vec3<f32>;
    var HM: f32 = 1.25f;
    var tp: f32;
    var t_2: f32;
    var px: f32;
    var h_2: f32 = 0f;
    var land: bool = false;
    var dist0_: f32;
    var lod_2: f32;
    var told: f32;
    var i_6: i32 = 0i;
    var p_12: vec3<f32>;
    var mx: f32;
    var d_3: f32;
    var a_6: f32;
    var b_4: f32;
    var i_7: i32 = 0i;
    var m_2: f32;
    var p_13: vec3<f32>;
    var p_14: vec3<f32>;
    var cs: f32;
    var is: f32 = 1f;
    var s_5: f32 = 0.035f;
    var l_1: vec3<f32>;
    var y0_: f32;
    var need: bool = false;
    var i_8: i32 = 0i;
    var a_7: f32;
    var b_5: f32;
    var y_1: f32;
    var i_9: i32 = 0i;
    var q_5: vec3<f32>;
    var g_3: f32;
    var local_1: f32;
    var wet: f32;
    var sh: f32;
    var amb: vec3<f32>;
    var col: vec3<f32>;
    var n1_1: vec4<f32>;
    var n2_1: vec4<f32>;
    var n3_1: vec4<f32>;
    var e_4: f32;
    var g_4: vec2<f32>;
    var n_3: vec3<f32>;
    var sl_2: f32;
    var m_3: f32;
    var ld: vec2<f32>;
    var cl: f32;
    var g0_: f32;
    var g1_: f32;
    var tree: f32;
    var cav: f32;
    var lush: f32;
    var a_8: vec3<f32>;
    var U: vec4<f32>;
    var rv: f32;
    var fp_1: vec2<f32>;
    var fs: vec2<f32> = vec2<f32>(0.105f, 0.066f);
    var fi: vec2<f32>;
    var ff: vec2<f32>;
    var fh: f32;
    var local_2: vec3<f32>;
    var local_3: vec3<f32>;
    var local_4: vec3<f32>;
    var crop: vec3<f32>;
    var w_3: f32;
    var hedge: f32;
    var plot: vec3<f32>;
    var tk: f32;
    var tf: f32;
    var th_1: f32;
    var local_5: vec3<f32>;
    var local_6: vec3<f32>;
    var step_: vec3<f32>;
    var fl: f32;
    var local_7: vec3<f32>;
    var sand: f32;
    var nl: f32;
    var rw: f32;
    var riv: f32;
    var rap: f32;
    var run: f32;
    var rc: vec3<f32>;
    var gust: f32;
    var m_4: f32;
    var e_5: f32;
    var fp_2: f32;
    var wd: vec2<f32> = vec2<f32>(0.864f, 0.503f);
    var sd_2: vec2<f32> = vec2<f32>(0.5f, -0.866f);
    var wp: vec2<f32>;
    var ls: vec2<f32>;
    var up: f32;
    var lane_1: f32;
    var gust_1: f32;
    var ruf: f32;
    var wn: vec2<f32>;
    var gl: f32;
    var c1_: f32 = 1f;
    var c2_: f32 = 1f;
    var bp: vec2<f32>;
    var see: f32;
    var bs: f32 = 0.6f;
    var coral: f32 = 0f;
    var halo: f32 = 0f;
    var grass: f32 = 0f;
    var lb: f32;
    var bv: f32;
    var cv: f32;
    var a_9: vec3<f32>;
    var off: f32;
    var g1_1: f32;
    var q1_: f32;
    var q2_: f32;
    var toSun: f32;
    var local_8: f32;
    var sgn: f32;
    var sw: f32;
    var el: vec2<f32>;
    var w0_: vec2<f32>;
    var w1_: vec2<f32>;
    var sc: vec2<f32> = vec2<f32>(0.4761905f, 0.25641024f);
    var dr_1: vec2<f32>;
    var d2_: vec2<f32>;
    var lw: f32;
    var a0_1: f32;
    var b0_: f32;
    var hw: f32;
    var hx: f32;
    var rel: f32;
    var calm: f32;
    var far: f32;
    var crest: f32;
    var surf: f32 = 0f;
    var swash: f32 = 0f;
    var ge: vec2<f32>;
    var ex: f32;
    var ph: f32;
    var id: f32;
    var f_3: f32;
    var seg: f32;
    var fw: f32;
    var en: f32;
    var lace: f32;
    var roll: f32;
    var local_9: f32;
    var net: f32;
    var n_4: vec3<f32>;
    var rf: vec3<f32>;
    var fr: f32;
    var cp: vec2<f32>;
    var cl_1: f32;
    var rs: vec3<f32>;
    var hv: vec3<f32>;
    var tl: vec2<f32>;
    var cov: f32;
    var wide: f32;
    var lit: f32;
    var mg: f32;
    var gq: vec2<f32>;
    var s1_: f32;
    var s2_: f32;
    var wdt: f32;
    var cap: f32;
    var foam: f32;
    var v_6: vec2<f32>;
    var sd2_: vec2<f32>;
    var g_5: f32 = 0f;
    var s_6: f32 = 0.02f;
    var i_10: i32 = 0i;
    var br: f32;
    var local_10: f32;

    let _e58 = gl_FragCoord_1;
    let _e60 = global.uJit;
    let _e62 = global.uRes;
    uv_2 = ((_e58.xy + _e60) / _e62);
    let _e65 = uv_2;
    let _e66 = ray(_e65);
    rd_6 = _e66;
    oS = vec4(1f);
    {
        let _e71 = global.uLow;
        q_4 = (vec2(2.5f) / _e71);
        let _e75 = gl_FragCoord_1;
        let _e77 = global.uRes;
        u_6 = (_e75.xy / _e77);
        let _e80 = u_6;
        let _e82 = textureSampleLevel(T_tC, S_tC, _e80, 0f);
        a_5 = _e82.w;
        let _e85 = a_5;
        if (_e85 > 0.9999f) {
            {
                let _e88 = u_6;
                let _e89 = q_4;
                let _e92 = textureSampleLevel(T_tC, S_tC, (_e88 + _e89), 0f);
                let _e94 = u_6;
                let _e95 = q_4;
                let _e98 = textureSampleLevel(T_tC, S_tC, (_e94 - _e95), 0f);
                let _e101 = u_6;
                let _e102 = q_4;
                let _e104 = q_4;
                let _e110 = textureSampleLevel(T_tC, S_tC, (_e101 + vec2<f32>(_e102.x, -(_e104.y))), 0f);
                let _e112 = u_6;
                let _e113 = q_4;
                let _e116 = q_4;
                let _e121 = textureSampleLevel(T_tC, S_tC, (_e112 + vec2<f32>(-(_e113.x), _e116.y)), 0f);
                a_5 = min(min(_e92.w, _e98.w), min(_e110.w, _e121.w));
                let _e125 = a_5;
                if (_e125 > 0.9999f) {
                    {
                        gl_FragDepth = 0f;
                        let _e130 = global.uShade;
                        let _e132 = global.uCam;
                        let _e135 = rd_6;
                        o = vec4<f32>(_e130.x, _e130.y, _e130.z, min(500f, (-(_e132.y) / min(_e135.y, -0.01f))));
                        return;
                    }
                }
            }
        }
    }
    let _e145 = rd_6;
    if (_e145.y > -0.004f) {
        {
            gl_FragDepth = 1f;
            let _e150 = rd_6;
            let _e151 = sky(_e150);
            sk = _e151;
            let _e153 = sk;
            let _e156 = gCi;
            o = vec4<f32>(_e153.x, _e153.y, _e153.z, (500f + (100f * _e156)));
            return;
        }
    }
    let _e165 = global.uCam;
    let _e168 = rd_6;
    tp = (-(_e165.y) / _e168.y);
    let _e173 = HM;
    let _e174 = global.uCam;
    let _e177 = rd_6;
    t_2 = max(0f, ((_e173 - _e174.y) / _e177.y));
    let _e182 = global.uTan;
    let _e186 = global.uRes;
    px = ((_e182.y * 2f) / _e186.y);
    let _e194 = t_2;
    let _e195 = tp;
    dist0_ = ((_e194 + _e195) * 0.5f);
    let _e201 = dist0_;
    let _e202 = px;
    lod_2 = max(0f, (log2(((_e201 * _e202) / 0.027f)) + 0.3f));
    let _e211 = t_2;
    told = _e211;
    let _e213 = tp;
    if (_e213 < 70f) {
        loop {
            let _e218 = i_6;
            if !((_e218 < 72i)) {
                break;
            }
            {
                let _e225 = global.uCam;
                let _e226 = rd_6;
                let _e227 = t_2;
                p_12 = (_e225 + (_e226 * _e227));
                let _e231 = p_12;
                if (_e231.y <= 0f) {
                    break;
                }
                let _e235 = p_12;
                let _e241 = textureSampleLevel(T_tX, S_tX, (_e235.xz / vec2(56f)), 0f);
                mx = _e241.x;
                let _e244 = p_12;
                let _e246 = mx;
                if (_e244.y > (_e246 + 0.0005f)) {
                    {
                        let _e250 = t_2;
                        told = _e250;
                        let _e251 = t_2;
                        let _e252 = p_12;
                        let _e254 = mx;
                        let _e256 = rd_6;
                        let _e261 = rd_6;
                        let _e267 = t_2;
                        t_2 = (_e251 + max(min(((_e252.y - _e254) / -(_e256.y)), (0.86f / length(_e261.xz))), (0.0016f * _e267)));
                        let _e271 = t_2;
                        let _e272 = tp;
                        if (_e271 >= _e272) {
                            break;
                        }
                        continue;
                    }
                }
                let _e274 = p_12;
                let _e276 = lod_2;
                let _e277 = H(_e274.xz, _e276);
                h_2 = _e277;
                let _e278 = p_12;
                let _e280 = h_2;
                d_3 = (_e278.y - _e280);
                let _e283 = d_3;
                let _e285 = t_2;
                if (_e283 < ((0.0006f * _e285) * 0.5f)) {
                    {
                        let _e290 = h_2;
                        land = (_e290 > 0f);
                        break;
                    }
                }
                let _e293 = t_2;
                told = _e293;
                let _e294 = t_2;
                let _e295 = d_3;
                let _e299 = t_2;
                t_2 = (_e294 + max((_e295 * 0.5f), (0.0016f * _e299)));
                let _e303 = t_2;
                let _e304 = tp;
                if (_e303 >= _e304) {
                    break;
                }
            }
            continuing {
                let _e222 = i_6;
                i_6 = (_e222 + 1i);
            }
        }
    }
    let _e306 = land;
    if _e306 {
        {
            let _e307 = told;
            a_6 = _e307;
            let _e309 = t_2;
            b_4 = _e309;
            loop {
                let _e313 = i_7;
                if !((_e313 < 5i)) {
                    break;
                }
                {
                    let _e320 = a_6;
                    let _e321 = b_4;
                    m_2 = ((_e320 + _e321) * 0.5f);
                    let _e326 = global.uCam;
                    let _e327 = rd_6;
                    let _e328 = m_2;
                    p_13 = (_e326 + (_e327 * _e328));
                    let _e332 = p_13;
                    let _e334 = p_13;
                    let _e336 = lod_2;
                    let _e337 = H(_e334.xz, _e336);
                    if (_e332.y < _e337) {
                        let _e339 = m_2;
                        b_4 = _e339;
                    } else {
                        let _e340 = m_2;
                        a_6 = _e340;
                    }
                }
                continuing {
                    let _e317 = i_7;
                    i_7 = (_e317 + 1i);
                }
            }
            let _e341 = b_4;
            t_2 = _e341;
        }
    } else {
        {
            let _e342 = tp;
            t_2 = _e342;
        }
    }
    let _e343 = global.uCam;
    let _e344 = rd_6;
    let _e345 = t_2;
    p_14 = (_e343 + (_e344 * _e345));
    let _e349 = p_14;
    let _e351 = lod_2;
    let _e352 = H(_e349.xz, _e351);
    h_2 = _e352;
    let _e353 = land;
    let _e355 = h_2;
    if (!(_e353) && (_e355 > 0f)) {
        land = true;
    }
    let _e360 = p_14;
    let _e361 = cloudSh(_e360);
    cs = _e361;
    let _e365 = t_2;
    if (_e365 < 60f) {
        {
            let _e370 = global.uL;
            let _e372 = global.uL;
            let _e376 = global.uL;
            l_1 = normalize(vec3<f32>(_e370.x, max(_e372.y, 0.045f), _e376.z));
            let _e381 = h_2;
            y0_ = (max(_e381, 0f) + 0.004f);
            loop {
                let _e391 = i_8;
                if !((_e391 < 7i)) {
                    break;
                }
                {
                    let _e399 = i_8;
                    a_7 = (0.86f * f32(_e399));
                    let _e403 = a_7;
                    b_5 = (_e403 + 0.86f);
                    let _e407 = y0_;
                    let _e408 = l_1;
                    let _e410 = a_7;
                    y_1 = (_e407 + (_e408.y * _e410));
                    let _e414 = y_1;
                    let _e415 = HM;
                    if (_e414 > _e415) {
                        break;
                    }
                    let _e417 = p_14;
                    let _e419 = l_1;
                    let _e421 = a_7;
                    let _e430 = textureSampleLevel(T_tX, S_tX, ((_e417.xz + (_e419.xz * (_e421 + 0.43f))) / vec2(56f)), 0f);
                    let _e432 = y_1;
                    let _e434 = b_5;
                    if (_e430.x > (_e432 - (0.5f * ((_e434 * 0.045f) + 0.004f)))) {
                        {
                            need = true;
                            break;
                        }
                    }
                }
                continuing {
                    let _e395 = i_8;
                    i_8 = (_e395 + 1i);
                }
            }
            let _e443 = need;
            if _e443 {
                loop {
                    let _e446 = i_9;
                    if !((_e446 < 24i)) {
                        break;
                    }
                    {
                        let _e453 = p_14;
                        let _e455 = y0_;
                        let _e456 = p_14;
                        let _e459 = l_1;
                        let _e460 = s_5;
                        q_5 = (vec3<f32>(_e453.x, _e455, _e456.z) + (_e459 * _e460));
                        let _e464 = q_5;
                        let _e466 = HM;
                        if (_e464.y > _e466) {
                            break;
                        }
                        let _e468 = q_5;
                        let _e474 = lod_2;
                        let _e478 = textureSampleLevel(T_tT, S_tT, (_e468.xz / vec2(56f)), max(0f, (_e474 - 0.5f)));
                        g_3 = _e478.x;
                        let _e481 = is;
                        let _e483 = q_5;
                        let _e485 = g_3;
                        let _e487 = s_5;
                        is = min(_e481, (0.5f + ((_e483.y - _e485) / ((_e487 * 0.045f) + 0.004f))));
                        let _e495 = is;
                        if (_e495 < 0f) {
                            break;
                        }
                        let _e498 = s_5;
                        s_5 = (_e498 * 1.235f);
                    }
                    continuing {
                        let _e450 = i_9;
                        i_9 = (_e450 + 1i);
                    }
                }
            }
            let _e503 = is;
            is = smoothstep(0f, 1f, _e503);
        }
    }
    let _e505 = global.uSquall;
    if (_e505 > 0f) {
        let _e508 = p_14;
        let _e510 = rainAt(_e508.xz);
        local_1 = _e510;
    } else {
        local_1 = 0f;
    }
    let _e513 = local_1;
    wet = _e513;
    let _e515 = cs;
    let _e516 = is;
    sh = (_e515 * _e516);
    let _e519 = global.uShade;
    amb = _e519;
    let _e522 = global.uFlash;
    if (_e522 > 0.004f) {
        let _e525 = amb;
        let _e526 = p_14;
        let _e529 = p_14;
        let _e532 = flashAt(vec3<f32>(_e526.x, 1.6f, _e529.z));
        amb = (_e525 + (_e532 * 0.8f));
    }
    let _e536 = sh;
    oS = vec4<f32>(_e536, 1f, 1f, 1f);
    let _e541 = t_2;
    let _e542 = rd_6;
    let _e543 = global.uF;
    let _e546 = zwin((_e541 * dot(_e542, _e543)));
    gl_FragDepth = _e546;
    let _e547 = p_14;
    let _e553 = t_2;
    let _e554 = px;
    let _e564 = textureSampleLevel(T_tN, S_tN, (_e547.xz / vec2(2.7f)), max(0f, (log2((((_e553 * _e554) * 512f) / 2.7f)) - 0.6f)));
    n1_1 = _e564;
    let _e566 = p_14;
    let _e575 = t_2;
    let _e576 = px;
    let _e586 = textureSampleLevel(T_tN, S_tN, ((_e566.xz / vec2(0.62f)) + vec2(0.37f)), max(0f, (log2((((_e575 * _e576) * 512f) / 0.62f)) - 0.6f)));
    n2_1 = _e586;
    let _e588 = p_14;
    let _e594 = textureSampleLevel(T_tN, S_tN, (_e588.xz / vec2(11f)), 0f);
    n3_1 = _e594;
    let _e596 = land;
    if !(_e596) {
        {
            let _e598 = h_2;
            let _e600 = n1_1;
            let _e607 = n2_1;
            h_2 = (_e598 * ((1f + ((_e600.w - 0.5f) * 0.42f)) + ((_e607.x - 0.5f) * 0.16f)));
        }
    }
    let _e615 = land;
    if _e615 {
        {
            let _e617 = t_2;
            let _e618 = px;
            e_4 = max(0.022f, ((_e617 * _e618) * 1.5f));
            let _e624 = p_14;
            let _e626 = e_4;
            let _e630 = lod_2;
            let _e631 = H((_e624.xz + vec2<f32>(_e626, 0f)), _e630);
            let _e632 = p_14;
            let _e634 = e_4;
            let _e638 = lod_2;
            let _e639 = H((_e632.xz - vec2<f32>(_e634, 0f)), _e638);
            let _e641 = p_14;
            let _e643 = e_4;
            let _e647 = lod_2;
            let _e648 = H((_e641.xz + vec2<f32>(0f, _e643)), _e647);
            let _e649 = p_14;
            let _e651 = e_4;
            let _e655 = lod_2;
            let _e656 = H((_e649.xz - vec2<f32>(0f, _e651)), _e655);
            let _e660 = e_4;
            g_4 = (vec2<f32>((_e631 - _e639), (_e648 - _e656)) / vec2((2f * _e660)));
            let _e665 = g_4;
            let _e669 = g_4;
            n_3 = normalize(vec3<f32>(-(_e665.x), 1f, -(_e669.y)));
            let _e676 = n_3;
            sl_2 = (1f - _e676.y);
            let _e680 = h_2;
            m_3 = (_e680 * 1000f);
            let _e684 = global.uL;
            ld = normalize((_e684.xz + vec2(0.0001f)));
            let _e692 = t_2;
            let _e693 = px;
            cl = max(0f, (log2((((_e692 * _e693) * 512f) / 1.9f)) - 0.7f));
            let _e704 = p_14;
            let _e709 = cl;
            let _e710 = textureSampleLevel(T_tN, S_tN, (_e704.xz / vec2(1.9f)), _e709);
            g0_ = _e710.y;
            let _e713 = p_14;
            let _e715 = ld;
            let _e722 = cl;
            let _e723 = textureSampleLevel(T_tN, S_tN, ((_e713.xz + (_e715 * 0.013f)) / vec2(1.9f)), _e722);
            g1_ = _e723.y;
            let _e726 = g0_;
            let _e727 = g1_;
            tree = clamp(((_e726 - _e727) * 1.5f), -1f, 1f);
            let _e735 = h_2;
            let _e736 = p_14;
            let _e742 = textureSampleLevel(T_tT, S_tT, (_e736.xz / vec2(56f)), 3.6f);
            cav = clamp(((_e735 - _e742.x) * 14f), -1f, 1f);
            let _e751 = n1_1;
            let _e757 = n3_1;
            let _e762 = sat((((_e751.x * 1.5f) - 0.3f) + (_e757.x - 0.5f)));
            lush = _e762;
            let _e768 = lin(vec3<f32>(0.2f, 0.4f, 0.24f));
            let _e773 = lin(vec3<f32>(0.52f, 0.68f, 0.33f));
            let _e776 = lush;
            a_8 = mix(_e768, _e773, vec3(smoothstep(0.3f, 0.8f, _e776)));
            let _e781 = a_8;
            let _e786 = lin(vec3<f32>(0.28f, 0.5f, 0.27f));
            let _e788 = n2_1;
            a_8 = mix(_e781, _e786, vec3((0.5f * _e788.x)));
            let _e793 = a_8;
            let _e796 = g0_;
            let _e801 = tree;
            let _e807 = n2_1;
            a_8 = (_e793 * (((0.5f + (0.62f * _e796)) * (1f + (0.42f * _e801))) * (0.85f + (0.3f * _e807.y))));
            let _e813 = p_14;
            let _e815 = m_3;
            let _e816 = sl_2;
            let _e817 = landUse(_e813.xz, _e815, _e816);
            U = _e817;
            let _e819 = p_14;
            let _e825 = textureSampleLevel(T_tT, S_tT, (_e819.xz / vec2(56f)), 0f);
            rv = _e825.z;
            let _e828 = a_8;
            let _e833 = lin(vec3<f32>(0.2f, 0.33f, 0.19f));
            let _e836 = g0_;
            let _e840 = U;
            a_8 = mix(_e828, (_e833 * (0.6f + (0.6f * _e836))), vec3((_e840.x * 0.8f)));
            let _e846 = a_8;
            let _e851 = lin(vec3<f32>(0.6f, 0.73f, 0.35f));
            let _e856 = lin(vec3<f32>(0.44f, 0.64f, 0.33f));
            let _e859 = n1_1;
            let _e866 = n2_1;
            let _e872 = U;
            let _e876 = U;
            a_8 = mix(_e846, (mix(_e851, _e856, vec3(smoothstep(0.35f, 0.65f, _e859.x))) * (0.95f + (0.1f * _e866.y))), vec3((((1f - _e872.x) * (1f - _e876.y)) * 0.55f)));
            {
                let _e891 = p_14;
                let _e894 = n3_1;
                fp_1 = ((mat2x2<f32>(vec2<f32>(0.89f, 0.45f), vec2<f32>(-0.45f, 0.89f)) * _e891.xz) + ((_e894.xz - vec2(0.5f)) * 0.25f));
                let _e908 = fp_1;
                let _e912 = fp_1;
                let _e914 = fs;
                fp_1.x = (_e908.x + (0.05f * step(0.5f, fract((floor((_e912.y / _e914.y)) * 0.5f)))));
                let _e924 = fp_1;
                let _e925 = fs;
                fi = floor((_e924 / _e925));
                let _e929 = fp_1;
                let _e930 = fs;
                ff = abs((fract((_e929 / _e930)) - vec2(0.5f)));
                let _e938 = fi;
                fh = fract((sin(dot(_e938, vec2<f32>(41.3f, 289.1f))) * 4375.5f));
                let _e948 = fh;
                if (_e948 < 0.3f) {
                    let _e955 = lin(vec3<f32>(0.9f, 0.8f, 0.45f));
                    local_4 = _e955;
                } else {
                    let _e956 = fh;
                    if (_e956 < 0.55f) {
                        let _e963 = lin(vec3<f32>(0.7f, 0.8f, 0.36f));
                        local_3 = _e963;
                    } else {
                        let _e964 = fh;
                        if (_e964 < 0.78f) {
                            let _e971 = lin(vec3<f32>(0.45f, 0.68f, 0.36f));
                            local_2 = _e971;
                        } else {
                            let _e976 = lin(vec3<f32>(0.7f, 0.55f, 0.38f));
                            local_2 = _e976;
                        }
                        let _e978 = local_2;
                        local_3 = _e978;
                    }
                    let _e980 = local_3;
                    local_4 = _e980;
                }
                let _e982 = local_4;
                crop = _e982;
                let _e984 = t_2;
                let _e985 = px;
                w_3 = (_e984 * _e985);
                let _e988 = crop;
                let _e992 = fp_1;
                let _e1001 = w_3;
                crop = (_e988 * (1f - ((0.16f * step(0.5f, fract((_e992.y / 0.0165f)))) * smoothstep(0.012f, 0.004f, _e1001))));
                let _e1008 = w_3;
                let _e1012 = fs;
                let _e1017 = ff;
                let _e1022 = w_3;
                let _e1026 = fs;
                let _e1031 = ff;
                hedge = max(smoothstep((0.5f - ((0.006f + (_e1008 * 0.6f)) / _e1012.x)), 0.5f, _e1017.x), smoothstep((0.5f - ((0.006f + (_e1022 * 0.6f)) / _e1026.y)), 0.5f, _e1031.y));
                let _e1036 = crop;
                let _e1041 = lin(vec3<f32>(0.22f, 0.36f, 0.2f));
                let _e1042 = hedge;
                plot = mix(_e1036, _e1041, vec3((_e1042 * 0.75f)));
                let _e1048 = m_3;
                let _e1049 = n1_1;
                tk = ((_e1048 + ((_e1049.x - 0.5f) * 5f)) / 9f);
                let _e1059 = tk;
                tf = fract(_e1059);
                let _e1062 = tk;
                let _e1066 = fi;
                th_1 = fract((sin(((floor(_e1062) * 37.7f) + (_e1066.x * 3.1f))) * 913.7f));
                let _e1076 = th_1;
                if (_e1076 < 0.35f) {
                    let _e1083 = lin(vec3<f32>(0.66f, 0.82f, 0.36f));
                    local_6 = _e1083;
                } else {
                    let _e1084 = th_1;
                    if (_e1084 < 0.7f) {
                        let _e1091 = lin(vec3<f32>(0.86f, 0.82f, 0.44f));
                        local_5 = _e1091;
                    } else {
                        let _e1096 = lin(vec3<f32>(0.5f, 0.76f, 0.62f));
                        local_5 = _e1096;
                    }
                    let _e1098 = local_5;
                    local_6 = _e1098;
                }
                let _e1100 = local_6;
                let _e1105 = lin(vec3<f32>(0.3f, 0.36f, 0.2f));
                let _e1108 = tf;
                step_ = mix(_e1100, _e1105, vec3((smoothstep(0.72f, 0.86f, _e1108) * 0.8f)));
                let _e1115 = a_8;
                let _e1116 = plot;
                let _e1117 = step_;
                let _e1120 = sl_2;
                let _e1126 = U;
                a_8 = mix(_e1115, mix(_e1116, _e1117, vec3(smoothstep(0.012f, 0.03f, _e1120))), vec3(smoothstep(0.35f, 0.6f, _e1126.y)));
                let _e1133 = p_14;
                let _e1139 = t_2;
                let _e1140 = px;
                let _e1148 = textureSampleLevel(T_tN, S_tN, (_e1133.xz / vec2(1.05f)), max(0f, (log2(((_e1139 * _e1140) * 488f)) - 0.8f)));
                let _e1153 = n1_1;
                let _e1157 = n3_1;
                let _e1166 = n2_1;
                let _e1171 = U;
                let _e1176 = U;
                let _e1182 = sl_2;
                let _e1187 = m_3;
                fl = ((((((smoothstep(0.86f, 0.97f, _e1148.y) * smoothstep(0.6f, 0.68f, ((_e1153.z * 0.5f) + (_e1157.z * 0.5f)))) * smoothstep(0.5f, 0.56f, _e1166.w)) * (1f - _e1171.x)) * (1f - _e1176.y)) * smoothstep(0.16f, 0.08f, _e1182)) * smoothstep(6f, 12f, _e1187));
                let _e1191 = a_8;
                let _e1192 = n3_1;
                if (fract((floor((_e1192.x * 24f)) * 0.37f)) < 0.5f) {
                    let _e1206 = lin(vec3<f32>(0.98f, 0.8f, 0.42f));
                    local_7 = _e1206;
                } else {
                    let _e1211 = lin(vec3<f32>(0.95f, 0.66f, 0.74f));
                    local_7 = _e1211;
                }
                let _e1213 = local_7;
                let _e1214 = fl;
                a_8 = mix(_e1191, _e1213, vec3((_e1214 * 0.6f)));
            }
            let _e1219 = a_8;
            let _e1224 = lin(vec3<f32>(0.6f, 0.62f, 0.42f));
            let _e1227 = m_3;
            let _e1228 = n1_1;
            a_8 = mix(_e1219, _e1224, vec3((smoothstep(480f, 900f, (_e1227 + (_e1228.x * 250f))) * 0.6f)));
            let _e1238 = a_8;
            let _e1243 = lin(vec3<f32>(0.6f, 0.54f, 0.49f));
            let _e1246 = n2_1;
            let _e1255 = n1_1;
            let _e1268 = m_3;
            let _e1269 = n1_1;
            let _e1286 = m_3;
            let _e1287 = n1_1;
            let _e1305 = sl_2;
            let _e1306 = n2_1;
            a_8 = mix(_e1238, (((_e1243 * (0.42f + (0.75f * _e1246.z))) * (1f - (0.5f * smoothstep(0.07f, 0f, abs((_e1255.w - 0.5f)))))) * (0.84f + ((0.3f * smoothstep(0.25f, 0.6f, (abs((fract(((_e1268 + (_e1269.x * 46f)) / 27f)) - 0.5f)) * 2f))) * (0.6f + (0.4f * fract((floor(((_e1286 + (_e1287.x * 46f)) / 27f)) * 0.618f))))))), vec3(smoothstep(0.22f, 0.29f, (_e1305 + ((_e1306.x - 0.5f) * 0.14f)))));
            let _e1316 = a_8;
            let _e1319 = cav;
            a_8 = (_e1316 * (1f + (0.42f * _e1319)));
            let _e1323 = a_8;
            let _e1328 = m_3;
            let _e1332 = m_3;
            a_8 = (_e1323 * mix(1f, 0.62f, (smoothstep(3f, 5.5f, _e1328) * smoothstep(11f, 6.5f, _e1332))));
            let _e1339 = m_3;
            let _e1340 = n1_1;
            let _e1350 = sl_2;
            sand = (smoothstep(7.5f, 3f, (_e1339 + ((_e1340.x - 0.5f) * 7f))) * smoothstep(0.12f, 0.04f, _e1350));
            let _e1354 = a_8;
            let _e1359 = lin(vec3<f32>(0.96f, 0.88f, 0.7f));
            let _e1360 = sand;
            a_8 = mix(_e1354, _e1359, vec3(_e1360));
            let _e1363 = a_8;
            let _e1368 = lin(vec3<f32>(0.74f, 0.66f, 0.52f));
            let _e1371 = m_3;
            a_8 = mix(_e1363, _e1368, vec3((smoothstep(1.2f, 0.2f, _e1371) * 0.6f)));
            let _e1377 = a_8;
            let _e1382 = lin(vec3<f32>(0.84f, 0.74f, 0.54f));
            let _e1383 = U;
            let _e1388 = m_3;
            a_8 = mix(_e1377, _e1382, vec3(((_e1383.w * 0.8f) * step(3f, _e1388))));
            let _e1393 = a_8;
            let _e1394 = a_8;
            let _e1399 = lin(vec3<f32>(0.72f, 0.86f, 0.7f));
            let _e1403 = rv;
            a_8 = mix(_e1393, (_e1394 * _e1399), vec3((smoothstep(0.1f, 0.36f, _e1403) * 0.8f)));
            let _e1409 = a_8;
            let _e1414 = lin(vec3<f32>(0.8f, 0.72f, 0.54f));
            let _e1417 = U;
            let _e1423 = U;
            a_8 = mix(_e1409, _e1414, vec3(((smoothstep(0.45f, 0.9f, _e1417.z) * 0.45f) * (1f - _e1423.y))));
            let _e1429 = a_8;
            let _e1432 = wet;
            a_8 = (_e1429 * (1f - (0.38f * _e1432)));
            let _e1436 = n_3;
            let _e1437 = global.uL;
            let _e1439 = global.uL;
            let _e1443 = global.uL;
            nl = max(dot(_e1436, normalize(vec3<f32>(_e1437.x, max(_e1439.y, 0.36f), _e1443.z))), 0f);
            let _e1451 = a_8;
            let _e1452 = amb;
            let _e1453 = leafAmb(_e1452);
            let _e1456 = n_3;
            let _e1463 = global.uSun;
            let _e1464 = sh;
            let _e1468 = nl;
            col = (_e1451 * (((_e1453 * (0.55f + (0.45f * _e1456.y))) * 0.95f) + (((_e1463 * _e1464) * smoothstep(0.08f, 0.72f, _e1468)) * 1.7f)));
            let _e1475 = t_2;
            let _e1476 = px;
            rw = clamp(((_e1475 * _e1476) * 5f), 0.03f, 0.3f);
            let _e1485 = rw;
            let _e1488 = rw;
            let _e1490 = rv;
            let _e1491 = n2_1;
            let _e1501 = m_3;
            riv = (smoothstep((0.5f - _e1485), (0.5f + _e1488), (_e1490 + ((_e1491.x - 0.5f) * 0.08f))) * smoothstep(0.1f, 0.9f, _e1501));
            let _e1505 = riv;
            if (_e1505 > 0.01f) {
                {
                    let _e1510 = sl_2;
                    let _e1511 = n2_1;
                    rap = smoothstep(0.05f, 0.17f, (_e1510 + ((_e1511.w - 0.5f) * 0.06f)));
                    let _e1520 = h_2;
                    let _e1523 = global.uT;
                    let _e1527 = p_14;
                    let _e1535 = t_2;
                    let _e1536 = px;
                    let _e1542 = textureSampleLevel(T_tN, S_tN, vec2<f32>(((_e1520 * 7f) + (_e1523 * 0.05f)), dot(_e1527.xz, vec2<f32>(1.3f, 0.9f))), max(0f, log2(((_e1535 * _e1536) * 600f))));
                    run = _e1542.z;
                    let _e1549 = lin(vec3<f32>(0.12f, 0.5f, 0.62f));
                    let _e1554 = lin(vec3<f32>(0.95f, 1f, 1f));
                    let _e1555 = rap;
                    let _e1557 = run;
                    let _e1562 = run;
                    rc = mix(_e1549, _e1554, vec3(clamp(((_e1555 * (0.35f + _e1557)) + (smoothstep(0.7f, 0.85f, _e1562) * 0.35f)), 0f, 1f)));
                    let _e1573 = col;
                    let _e1574 = rc;
                    let _e1575 = amb;
                    let _e1578 = global.uSun;
                    let _e1579 = sh;
                    let _e1585 = global.uHor;
                    let _e1589 = riv;
                    col = mix(_e1573, ((_e1574 * ((_e1575 * 0.75f) + ((_e1578 * _e1579) * 0.95f))) + (_e1585 * 0.05f)), vec3(_e1589));
                }
            }
            let _e1594 = p_14;
            let _e1599 = global.uT;
            let _e1606 = textureSampleLevel(T_tN, S_tN, ((_e1594.xz / vec2(3.7f)) - (_e1599 * vec2<f32>(0.022f, 0.01f))), 1f);
            gust = smoothstep(0.52f, 0.7f, _e1606.x);
            let _e1610 = col;
            let _e1613 = gust;
            let _e1616 = riv;
            let _e1619 = sh;
            col = (_e1610 * (1f + (((0.16f * _e1613) * (1f - _e1616)) * _e1619)));
            let _e1626 = nl;
            let _e1630 = cav;
            oS.y = clamp((smoothstep(-0.05f, 0.75f, _e1626) * (1f + (0.6f * _e1630))), 0f, 1f);
            let _e1637 = global.uLamp;
            if (_e1637 > 0.01f) {
                let _e1640 = col;
                let _e1641 = global.uLamp;
                let _e1642 = a_8;
                let _e1649 = p_14;
                let _e1654 = lod_2;
                let _e1655 = textureSampleLevel(T_tL, S_tL, (_e1649.xz / vec2(56f)), _e1654);
                let _e1665 = n2_1;
                let _e1674 = p_14;
                let _e1680 = textureSampleLevel(T_tL, S_tL, (_e1674.xz / vec2(56f)), 4f);
                col = (_e1640 + (_e1641 * ((((_e1642 * vec3<f32>(1.05f, 0.46f, 0.15f)) * (1f - exp((-(_e1655.x) * 0.8f)))) * (0.6f + (0.8f * _e1665.y))) + (vec3<f32>(0.1f, 0.046f, 0.018f) * _e1680.x))));
            }
        }
    } else {
        {
            let _e1686 = h_2;
            m_4 = max((-(_e1686) * 1000f), 0f);
            let _e1693 = p_14;
            let _e1699 = textureSampleLevel(T_tT, S_tT, (_e1693.xz / vec2(56f)), 0f);
            e_5 = max(-(_e1699.w), 0f);
            let _e1705 = t_2;
            let _e1706 = px;
            fp_2 = (_e1705 * _e1706);
            let _e1717 = p_14;
            let _e1719 = wd;
            let _e1721 = p_14;
            let _e1723 = wd;
            let _e1726 = wd;
            wp = vec2<f32>(dot(_e1717.xz, _e1719), dot(_e1721.xz, vec2<f32>(-(_e1723.y), _e1726.x)));
            let _e1732 = global.uL;
            ls = normalize((_e1732.xz + vec2(0.0001f)));
            let _e1739 = global.uL;
            up = max(_e1739.y, 0f);
            let _e1744 = wp;
            let _e1748 = global.uT;
            let _e1752 = wp;
            let _e1754 = n3_1;
            let _e1765 = fp_2;
            let _e1770 = textureSampleLevel(T_tN, S_tN, vec2<f32>(((_e1744.x / 11f) + (_e1748 * 0.003f)), ((_e1752.y + ((_e1754.x - 0.5f) * 2.4f)) / 1.9f)), max(0f, log2((_e1765 * 270f))));
            lane_1 = _e1770.x;
            let _e1775 = p_14;
            let _e1780 = global.uT;
            let _e1787 = textureSampleLevel(T_tN, S_tN, ((_e1775.xz / vec2(3.7f)) - (_e1780 * vec2<f32>(0.022f, 0.01f))), 1f);
            gust_1 = smoothstep(0.5f, 0.7f, _e1787.x);
            let _e1795 = lane_1;
            let _e1799 = gust_1;
            let _e1803 = wet;
            ruf = ((mix(0.35f, 1.15f, smoothstep(0.36f, 0.6f, _e1795)) + (0.45f * _e1799)) + (0.8f * _e1803));
            let _e1814 = p_14;
            let _e1820 = global.uT;
            let _e1827 = fp_2;
            let _e1834 = textureSampleLevel(T_tN, S_tN, (((mat2x2<f32>(vec2<f32>(0.8f, 0.6f), vec2<f32>(-0.6f, 0.8f)) * _e1814.xz) / vec2(1.13f)) + (_e1820 * vec2<f32>(0.021f, 0.009f))), max(0f, (log2((_e1827 * 450f)) + 0.8f)));
            let _e1843 = p_14;
            let _e1849 = global.uT;
            let _e1856 = fp_2;
            let _e1863 = textureSampleLevel(T_tN, S_tN, (((mat2x2<f32>(vec2<f32>(0.28f, 0.96f), vec2<f32>(-0.96f, 0.28f)) * _e1843.xz) / vec2(0.97f)) - (_e1849 * vec2<f32>(0.013f, 0.024f))), max(0f, (log2((_e1856 * 520f)) + 0.8f)));
            let _e1873 = ruf;
            wn = (((vec2<f32>(_e1834.w, _e1863.w) - vec2(0.5f)) * 0.3f) * mix(0.6f, 1.1f, _e1873));
            let _e1877 = fp_2;
            gl = log2(((_e1877 * 512f) / 1.3f));
            let _e1888 = m_4;
            if (_e1888 < 13f) {
                {
                    let _e1898 = p_14;
                    let _e1904 = global.uT;
                    let _e1911 = gl;
                    let _e1915 = textureSampleLevel(T_tN, S_tN, (((mat2x2<f32>(vec2<f32>(0.8f, 0.6f), vec2<f32>(-0.6f, 0.8f)) * _e1898.xz) / vec2(1.9f)) + (_e1904 * vec2<f32>(0.017f, 0.006f))), max(0f, (_e1911 - 1.1f)));
                    c1_ = _e1915.y;
                    let _e1924 = p_14;
                    let _e1930 = global.uT;
                    let _e1937 = gl;
                    let _e1941 = textureSampleLevel(T_tN, S_tN, (((mat2x2<f32>(vec2<f32>(0.28f, 0.96f), vec2<f32>(-0.96f, 0.28f)) * _e1924.xz) / vec2(1.55f)) - (_e1930 * vec2<f32>(0.009f, 0.021f))), max(0f, (_e1937 - 0.8f)));
                    c2_ = _e1941.y;
                }
            }
            let _e1943 = p_14;
            let _e1945 = wn;
            let _e1946 = m_4;
            bp = (_e1943.xz + ((_e1945 * min(_e1946, 14f)) * 0.006f));
            let _e1954 = m_4;
            see = exp((-(_e1954) / 11f));
            let _e1968 = m_4;
            if (_e1968 < 42f) {
                {
                    let _e1972 = fp_2;
                    lb = max(0f, (log2(((_e1972 * 512f) / 1.9f)) - 0.5f));
                    let _e1982 = bp;
                    let _e1989 = lb;
                    let _e1990 = textureSampleLevel(T_tN, S_tN, ((_e1982 / vec2(1.9f)) + vec2(0.17f)), _e1989);
                    bv = _e1990.z;
                    let _e1993 = bp;
                    let _e1998 = lb;
                    let _e2002 = textureSampleLevel(T_tN, S_tN, (_e1993 / vec2(0.71f)), max(0f, (_e1998 + 1.4f)));
                    bs = _e2002.z;
                    let _e2004 = bv;
                    let _e2007 = bs;
                    cv = ((_e2004 * 0.68f) + (_e2007 * 0.32f));
                    let _e2014 = cv;
                    let _e2018 = m_4;
                    let _e2025 = m_4;
                    let _e2030 = e_5;
                    let _e2037 = m_4;
                    coral = (smoothstep(0.755f, 0.785f, ((_e2014 + (0.035f * smoothstep(1f, 3f, _e2018))) + ((0.075f * smoothstep(5f, 2.6f, _e2025)) * smoothstep(0.28f, 0.42f, _e2030)))) * smoothstep(1.1f, 2.2f, _e2037));
                    let _e2042 = cv;
                    let _e2045 = coral;
                    halo = (smoothstep(0.69f, 0.755f, _e2042) * (1f - _e2045));
                    let _e2050 = bp;
                    let _e2058 = lb;
                    let _e2062 = textureSampleLevel(T_tN, S_tN, ((_e2050 / vec2(4.3f)) + vec2(0.5f)), max(0f, (_e2058 - 1f)));
                    let _e2064 = bs;
                    let _e2073 = m_4;
                    grass = (smoothstep(0.55f, 0.68f, (_e2062.x + ((_e2064 - 0.65f) * 0.34f))) * smoothstep(2.2f, 4f, _e2073));
                }
            }
            let _e2080 = lin(vec3<f32>(0.95f, 0.93f, 0.78f));
            let _e2085 = lin(vec3<f32>(0.5f, 0.91f, 0.84f));
            let _e2088 = m_4;
            a_9 = mix(_e2080, _e2085, vec3(smoothstep(0f, 2.8f, _e2088)));
            let _e2093 = a_9;
            let _e2098 = lin(vec3<f32>(0.18f, 0.76f, 0.79f));
            let _e2101 = m_4;
            a_9 = mix(_e2093, _e2098, vec3(smoothstep(2f, 9f, _e2101)));
            let _e2105 = a_9;
            let _e2110 = lin(vec3<f32>(0.09f, 0.53f, 0.73f));
            let _e2113 = m_4;
            a_9 = mix(_e2105, _e2110, vec3(smoothstep(8f, 24f, _e2113)));
            let _e2117 = a_9;
            let _e2122 = lin(vec3<f32>(0.07f, 0.36f, 0.65f));
            let _e2125 = m_4;
            a_9 = mix(_e2117, _e2122, vec3(smoothstep(20f, 70f, _e2125)));
            let _e2129 = a_9;
            let _e2134 = lin(vec3<f32>(0.055f, 0.235f, 0.52f));
            let _e2137 = m_4;
            a_9 = mix(_e2129, _e2134, vec3(smoothstep(60f, 240f, _e2137)));
            let _e2141 = a_9;
            let _e2143 = see;
            let _e2145 = halo;
            let _e2148 = bs;
            a_9 = (_e2141 * (1f + (_e2143 * ((0.22f * _e2145) + (0.1f * (_e2148 - 0.6f))))));
            let _e2156 = a_9;
            let _e2157 = a_9;
            let _e2162 = lin(vec3<f32>(0.5f, 0.76f, 0.74f));
            let _e2164 = grass;
            let _e2166 = coral;
            let _e2169 = see;
            let _e2172 = sat((_e2169 * 1.5f));
            a_9 = mix(_e2156, (_e2157 * _e2162), vec3((((_e2164 * (1f - _e2166)) * _e2172) * 0.7f)));
            let _e2178 = a_9;
            let _e2183 = lin(vec3<f32>(0.5f, 0.54f, 0.38f));
            let _e2188 = lin(vec3<f32>(0.55f, 0.46f, 0.48f));
            let _e2191 = n1_1;
            let _e2200 = lin(vec3<f32>(0.08f, 0.46f, 0.54f));
            let _e2203 = m_4;
            let _e2209 = bs;
            let _e2213 = coral;
            let _e2214 = see;
            let _e2217 = sat((_e2214 * 1.9f));
            a_9 = mix(_e2178, (mix(mix(_e2183, _e2188, vec3(smoothstep(0.58f, 0.72f, _e2191.z))), _e2200, vec3(smoothstep(1.5f, 9f, _e2203))) * (0.7f + (0.75f * _e2209))), vec3(((_e2213 * _e2217) * 0.7f)));
            let _e2223 = a_9;
            let _e2226 = n3_1;
            let _e2231 = lane_1;
            let _e2237 = gust_1;
            let _e2241 = m_4;
            a_9 = (_e2223 * (((0.86f + (0.28f * _e2226.x)) + (0.1f * (_e2231 - 0.5f))) - ((0.13f * _e2237) * smoothstep(3f, 20f, _e2241))));
            let _e2246 = wet;
            if (_e2246 > 0.01f) {
                let _e2249 = a_9;
                let _e2250 = a_9;
                let _e2251 = a_9;
                let _e2263 = wet;
                a_9 = mix(_e2249, (mix(_e2250, vec3(dot(_e2251, vec3<f32>(0.2f, 0.5f, 0.3f))), vec3(0.35f)) * 0.72f), vec3(_e2263));
            }
            let _e2268 = e_5;
            let _e2272 = m_4;
            off = (smoothstep(0.35f, 1.6f, _e2268) * smoothstep(8f, 40f, _e2272));
            let _e2278 = p_14;
            let _e2286 = global.uT;
            let _e2287 = wd;
            let _e2293 = textureSampleLevel(T_tN, S_tN, (((_e2278.xz / vec2(9f)) + vec2(0.3f)) - ((_e2286 * _e2287) * 0.0016f)), 2f);
            g1_1 = smoothstep(0.42f, 0.62f, _e2293.x);
            let _e2297 = p_14;
            let _e2299 = sd_2;
            let _e2303 = n3_1;
            let _e2310 = n1_1;
            let _e2317 = global.uT;
            q1_ = ((((dot(_e2297.xz, _e2299) / 0.29f) + ((_e2303.x - 0.5f) * 2.2f)) + ((_e2310.x - 0.5f) * 0.55f)) - (_e2317 * 0.105f));
            let _e2322 = p_14;
            let _e2330 = n3_1;
            let _e2337 = n1_1;
            let _e2344 = global.uT;
            q2_ = ((((dot(_e2322.xz, vec2<f32>(0.8f, -0.6f)) / 0.185f) + ((_e2330.z - 0.5f) * 1.3f)) + ((_e2337.z - 0.5f) * 0.4f)) - (_e2344 * 0.15f));
            let _e2351 = sd_2;
            let _e2352 = ls;
            toSun = (0.45f + (0.55f * abs(dot(_e2351, _e2352))));
            let _e2358 = sd_2;
            let _e2359 = ls;
            if (dot(_e2358, _e2359) < 0f) {
                local_8 = -1f;
            } else {
                local_8 = 1f;
            }
            let _e2366 = local_8;
            sgn = _e2366;
            let _e2368 = q1_;
            let _e2372 = g1_1;
            let _e2376 = fp_2;
            let _e2380 = q2_;
            let _e2387 = g1_1;
            let _e2393 = fp_2;
            let _e2397 = off;
            sw = ((((sin((_e2368 * 6.2832f)) * _e2372) * smoothstep(0.1f, 0.035f, _e2376)) + (((0.55f * sin((_e2380 * 6.2832f))) * (1f - (0.6f * _e2387))) * smoothstep(0.065f, 0.022f, _e2393))) * _e2397);
            let _e2400 = a_9;
            let _e2403 = sw;
            let _e2405 = sgn;
            let _e2407 = toSun;
            let _e2411 = sh;
            a_9 = (_e2400 * (1f + ((((0.2f * _e2403) * _e2405) * _e2407) * mix(0.4f, 1f, _e2411))));
            let _e2416 = ls;
            let _e2418 = fp_2;
            el = (_e2416 * max(0.013f, (_e2418 * 1.1f)));
            let _e2424 = wp;
            let _e2425 = n1_1;
            w0_ = (_e2424 + ((_e2425.xz - vec2(0.5f)) * vec2<f32>(0.26f, 0.2f)));
            let _e2436 = w0_;
            let _e2437 = el;
            let _e2438 = wd;
            let _e2440 = el;
            let _e2441 = wd;
            let _e2444 = wd;
            w1_ = (_e2436 + vec2<f32>(dot(_e2437, _e2438), dot(_e2440, vec2<f32>(-(_e2441.y), _e2444.x))));
            let _e2455 = global.uT;
            let _e2459 = global.uT;
            dr_1 = vec2<f32>((-(_e2455) * 0.019f), (_e2459 * 0.004f));
            let _e2464 = global.uT;
            let _e2468 = global.uT;
            d2_ = vec2<f32>((-(_e2464) * 0.052f), (_e2468 * 0.013f));
            let _e2474 = fp_2;
            lw = max(0f, (log2(((_e2474 * 512f) / 2.1f)) - 0.4f));
            let _e2484 = w0_;
            let _e2485 = sc;
            let _e2487 = dr_1;
            let _e2489 = lw;
            let _e2490 = textureSampleLevel(T_tN, S_tN, ((_e2484 * _e2485) + _e2487), _e2489);
            a0_1 = _e2490.w;
            let _e2493 = w0_;
            let _e2494 = sc;
            let _e2498 = d2_;
            let _e2500 = lw;
            let _e2503 = textureSampleLevel(T_tN, S_tN, (((_e2493 * _e2494) * 2.9f) + _e2498), (_e2500 + 1.5f));
            b0_ = _e2503.z;
            let _e2506 = a0_1;
            let _e2507 = b0_;
            hw = (_e2506 - (_e2507 * 0.42f));
            let _e2512 = w1_;
            let _e2513 = sc;
            let _e2515 = dr_1;
            let _e2517 = lw;
            let _e2518 = textureSampleLevel(T_tN, S_tN, ((_e2512 * _e2513) + _e2515), _e2517);
            let _e2520 = w1_;
            let _e2521 = sc;
            let _e2525 = d2_;
            let _e2527 = lw;
            let _e2530 = textureSampleLevel(T_tN, S_tN, (((_e2520 * _e2521) * 2.9f) + _e2525), (_e2527 + 1.5f));
            hx = (_e2518.w - (_e2530.z * 0.42f));
            let _e2536 = hw;
            let _e2537 = hx;
            rel = clamp(((_e2536 - _e2537) * 4.6f), -1f, 1f);
            let _e2547 = m_4;
            calm = smoothstep(0.5f, 12f, _e2547);
            let _e2552 = t_2;
            far = smoothstep(26f, 9f, _e2552);
            let _e2555 = a_9;
            let _e2557 = rel;
            let _e2558 = ruf;
            let _e2562 = calm;
            let _e2567 = sh;
            a_9 = (_e2555 * (1f + (((_e2557 * _e2558) * mix(0.06f, 0.25f, _e2562)) * mix(0.35f, 1f, _e2567))));
            let _e2574 = a0_1;
            let _e2578 = b0_;
            let _e2587 = ruf;
            let _e2590 = far;
            crest = ((smoothstep(0.024f, 0.004f, abs(((_e2574 - 0.5f) + ((0.62f - _e2578) * 0.16f)))) * smoothstep(0.55f, 1.2f, _e2587)) * _e2590);
            let _e2593 = a_9;
            let _e2594 = a_9;
            let _e2602 = crest;
            let _e2605 = calm;
            a_9 = mix(_e2593, ((_e2594 * 1.45f) + vec3<f32>(0.015f, 0.06f, 0.07f)), vec3((_e2602 * mix(0.3f, 0.42f, _e2605))));
            let _e2614 = m_4;
            if (_e2614 < 9f) {
                {
                    let _e2617 = p_14;
                    let _e2627 = textureSampleLevel(T_tT, S_tT, ((_e2617.xz + vec2<f32>(0.12f, 0f)) / vec2(56f)), 1f);
                    let _e2629 = p_14;
                    let _e2639 = textureSampleLevel(T_tT, S_tT, ((_e2629.xz + vec2<f32>(0f, 0.12f)) / vec2(56f)), 1f);
                    let _e2642 = e_5;
                    ge = (vec2<f32>(_e2627.w, _e2639.w) + vec2(_e2642));
                    let _e2650 = ge;
                    let _e2651 = ge;
                    let _e2657 = sd_2;
                    ex = mix(0.3f, 1f, smoothstep(-0.35f, 0.6f, dot((_e2650 / vec2((length(_e2651) + 0.0001f))), _e2657)));
                    let _e2662 = e_5;
                    let _e2663 = n1_1;
                    let _e2670 = n3_1;
                    let _e2679 = global.uT;
                    ph = ((((_e2662 + ((_e2663.x - 0.5f) * 0.06f)) + ((_e2670.x - 0.5f) * 0.22f)) / 0.115f) + (_e2679 * 0.17f));
                    let _e2684 = ph;
                    id = floor(_e2684);
                    let _e2687 = ph;
                    let _e2688 = id;
                    f_3 = (_e2687 - _e2688);
                    let _e2691 = p_14;
                    let _e2696 = id;
                    let _e2703 = textureSampleLevel(T_tN, S_tN, ((_e2691.xz / vec2(1.9f)) + (_e2696 * vec2<f32>(0.37f, 0.21f))), 2f);
                    seg = _e2703.x;
                    let _e2708 = fp_2;
                    fw = smoothstep(0.055f, 0.02f, _e2708);
                    let _e2711 = ex;
                    let _e2714 = seg;
                    let _e2716 = ex;
                    let _e2723 = m_4;
                    en = ((_e2711 * smoothstep(0.36f, 0.54f, (_e2714 + (0.1f * _e2716)))) * smoothstep(6.5f, 2.2f, _e2723));
                    let _e2729 = c1_;
                    let _e2730 = c2_;
                    let _e2732 = f_3;
                    lace = smoothstep(0.78f, 0.5f, (min(_e2729, _e2730) + (_e2732 * 0.35f)));
                    let _e2738 = en;
                    let _e2741 = f_3;
                    let _e2745 = f_3;
                    let _e2749 = lace;
                    let _e2753 = f_3;
                    let _e2758 = f_3;
                    let _e2763 = fw;
                    let _e2765 = en;
                    let _e2769 = fw;
                    surf = (((_e2738 * ((smoothstep(0f, 0.05f, _e2741) * smoothstep(0.21f, 0.09f, _e2745)) + (((0.85f * _e2749) * smoothstep(0.02f, 0.12f, _e2753)) * smoothstep(0.85f, 0.2f, _e2758)))) * _e2763) + ((_e2765 * 0.28f) * (1f - _e2769)));
                    let _e2773 = a_9;
                    let _e2775 = fw;
                    let _e2778 = m_4;
                    let _e2781 = ex;
                    let _e2786 = f_3;
                    let _e2791 = f_3;
                    let _e2797 = f_3;
                    a_9 = (_e2773 * (1f + (((_e2775 * smoothstep(9f, 3f, _e2778)) * _e2781) * (((0.16f * smoothstep(0f, 0.08f, _e2786)) * smoothstep(0.4f, 0.08f, _e2791)) - (0.13f * smoothstep(0.8f, 0.98f, _e2797))))));
                    let _e2804 = f_3;
                    let _e2808 = ex;
                    swash = (sin((_e2804 * 6.2832f)) * _e2808);
                    let _e2812 = m_4;
                    let _e2816 = e_5;
                    let _e2819 = ex;
                    let _e2821 = fw;
                    roll = (((smoothstep(3.4f, 1.9f, _e2812) * smoothstep(0.28f, 0.42f, _e2816)) * _e2819) * _e2821);
                    let _e2824 = surf;
                    let _e2825 = roll;
                    let _e2828 = n2_1;
                    let _e2832 = seg;
                    let _e2840 = lace;
                    surf = max(_e2824, ((_e2825 * smoothstep(0.44f, 0.6f, ((_e2828.w * 0.5f) + (_e2832 * 0.5f)))) * (0.35f + (0.65f * _e2840))));
                }
            }
            let _e2845 = a_9;
            let _e2846 = amb;
            let _e2849 = global.uSun;
            let _e2850 = sh;
            let _e2854 = up;
            col = (_e2845 * ((_e2846 * 0.6f) + ((_e2849 * _e2850) * (0.42f + (0.95f * sqrt(_e2854))))));
            let _e2861 = m_4;
            if (_e2861 > 12f) {
                local_9 = 0f;
            } else {
                let _e2867 = c1_;
                let _e2868 = c2_;
                let _e2873 = m_4;
                let _e2878 = m_4;
                let _e2883 = coral;
                local_9 = (((smoothstep(0.66f, 0.2f, min(_e2867, _e2868)) * smoothstep(0.15f, 1.2f, _e2873)) * smoothstep(12f, 2.5f, _e2878)) * (1f - (0.7f * _e2883)));
            }
            let _e2888 = local_9;
            net = _e2888;
            let _e2890 = col;
            let _e2891 = a_9;
            let _e2892 = global.uSun;
            let _e2894 = sh;
            let _e2896 = net;
            col = (_e2890 + ((((_e2891 * _e2892) * _e2894) * _e2896) * 0.8f));
            let _e2901 = col;
            let _e2902 = global.uSun;
            let _e2903 = sh;
            let _e2909 = lin(vec3<f32>(0.1f, 0.72f, 0.62f));
            let _e2911 = rel;
            let _e2915 = rd_6;
            let _e2916 = global.uL;
            let _e2929 = calm;
            let _e2931 = ruf;
            col = (_e2901 + (((((((_e2902 * _e2903) * _e2909) * max(_e2911, 0f)) * pow(max(((dot(_e2915, _e2916) * 0.5f) + 0.5f), 0f), 4f)) * 0.22f) * _e2929) * _e2931));
            let _e2934 = wn;
            let _e2937 = wn;
            n_4 = normalize(vec3<f32>(_e2934.x, 1f, _e2937.y));
            let _e2942 = rd_6;
            let _e2943 = n_4;
            rf = reflect(_e2942, _e2943);
            let _e2947 = rf;
            rf.y = max(abs(_e2947.y), 0.03f);
            let _e2955 = rd_6;
            fr = (0.025f + (0.8f * pow((1f - max(dot(-(_e2955), vec3<f32>(0f, 1f, 0f)), 0f)), 3.6f)));
            let _e2970 = p_14;
            let _e2972 = rf;
            let _e2974 = rf;
            cp = (_e2970.xz + ((_e2972.xz / vec2(_e2974.y)) * 2f));
            let _e2984 = cp;
            let _e2985 = global.uW1_;
            let _e2991 = textureSampleLevel(T_tW, S_tW, ((_e2984 - _e2985) / vec2(38f)), 0f);
            let _e2993 = global.uCover;
            let _e2998 = rf;
            cl_1 = (smoothstep(0.6f, 0.74f, (_e2991.x + _e2993)) * smoothstep(0.05f, 0.16f, _e2998.y));
            let _e3003 = global.uHor;
            let _e3004 = global.uZen;
            let _e3005 = rf;
            let _e3009 = sat((_e3005.y * 1.5f));
            let _e3012 = global.uShade;
            let _e3013 = global.uLit;
            let _e3015 = global.uGlow;
            let _e3019 = cl_1;
            rs = mix(mix(_e3003, _e3004, vec3(_e3009)), mix(_e3012, _e3013, vec3((0.55f * _e3015))), vec3((_e3019 * 0.75f)));
            let _e3025 = col;
            let _e3026 = rs;
            let _e3027 = fr;
            let _e3032 = cs;
            let _e3037 = ruf;
            let _e3038 = sat(_e3037);
            col = mix(_e3025, _e3026, vec3((((_e3027 * 0.62f) * mix(0.6f, 1f, _e3032)) * mix(1.12f, 0.88f, _e3038))));
            let _e3043 = global.uL;
            let _e3045 = global.uL;
            let _e3049 = global.uL;
            let _e3053 = rd_6;
            hv = normalize((normalize(vec3<f32>(_e3043.x, max(_e3045.y, 0.12f), _e3049.z)) - _e3053));
            let _e3057 = hv;
            let _e3059 = hv;
            tl = (_e3057.xz / vec2(_e3059.y));
            let _e3064 = tl;
            let _e3065 = wn;
            let _e3069 = tl;
            let _e3070 = wn;
            let _e3078 = ruf;
            let _e3079 = sat(_e3078);
            cov = exp((-(dot((_e3064 - (_e3065 * 0.5f)), (_e3069 - (_e3070 * 0.5f)))) / mix(0.028f, 0.055f, _e3079)));
            let _e3084 = tl;
            let _e3085 = tl;
            wide = exp((-(dot(_e3084, _e3085)) / 0.16f));
            let _e3092 = cov;
            let _e3095 = wet;
            cov = (_e3092 * (1f - (0.8f * _e3095)));
            let _e3099 = wide;
            let _e3102 = wet;
            wide = (_e3099 * (1f - (0.8f * _e3102)));
            let _e3106 = cov;
            let _e3107 = wide;
            lit = max(_e3106, (_e3107 * 0.5f));
            let _e3114 = global.uNight;
            mg = (1f + (1.7f * _e3114));
            let _e3118 = col;
            let _e3119 = global.uSun;
            let _e3120 = sh;
            let _e3122 = cov;
            let _e3125 = wide;
            let _e3130 = mg;
            col = (_e3118 + (((_e3119 * _e3120) * ((_e3122 * 0.24f) + (_e3125 * 0.07f))) * _e3130));
            let _e3133 = lit;
            let _e3136 = sh;
            if ((_e3133 > 0.02f) && (_e3136 > 0.01f)) {
                {
                    let _e3140 = p_14;
                    let _e3142 = global.uR;
                    let _e3145 = p_14;
                    let _e3147 = global.uR;
                    let _e3150 = global.uR;
                    gq = vec2<f32>(dot(_e3140.xz, _e3142.xz), (dot(_e3145.xz, vec2<f32>(-(_e3147.z), _e3150.x)) * 1.9f));
                    let _e3158 = gq;
                    let _e3162 = global.uT;
                    let _e3169 = gl;
                    let _e3173 = textureSampleLevel(T_tN, S_tN, ((_e3158 / vec2(1.35f)) + (_e3162 * vec2<f32>(0.013f, 0.04f))), max(0f, (_e3169 + 0.2f)));
                    s1_ = abs((_e3173.w - 0.5f));
                    let _e3179 = gq;
                    let _e3187 = global.uT;
                    let _e3194 = gl;
                    let _e3198 = textureSampleLevel(T_tN, S_tN, (((_e3179.yx / vec2(1.02f)) + vec2(0.4f)) - (_e3187 * vec2<f32>(0.032f, 0.019f))), max(0f, (_e3194 + 0.5f)));
                    s2_ = abs((_e3198.w - 0.5f));
                    let _e3206 = lit;
                    let _e3208 = lit;
                    wdt = (0.012f + ((0.1f * _e3206) * _e3208));
                    let _e3212 = col;
                    let _e3213 = global.uSun;
                    let _e3214 = sh;
                    let _e3216 = wdt;
                    let _e3217 = wdt;
                    let _e3220 = s1_;
                    let _e3221 = s2_;
                    let _e3229 = global.uNight;
                    let _e3233 = global.uNight;
                    let _e3235 = lit;
                    let _e3242 = global.uNight;
                    col = (_e3212 + (((((_e3213 * _e3214) * smoothstep(_e3216, (_e3217 * 0.35f), (_e3220 + (_e3221 * 0.8f)))) * smoothstep(mix(0.02f, 0.16f, _e3229), mix(0.22f, 0.5f, _e3233), _e3235)) * 1.05f) * (1f + (0.8f * _e3242))));
                }
            }
            let _e3249 = a0_1;
            let _e3253 = b0_;
            let _e3262 = b0_;
            let _e3265 = n1_1;
            let _e3274 = gust_1;
            let _e3279 = m_4;
            let _e3282 = far;
            let _e3286 = n2_1;
            cap = (((((smoothstep(0.022f, 0.008f, abs(((_e3249 - 0.5f) + ((0.62f - _e3253) * 0.16f)))) * smoothstep(0.715f, 0.76f, ((_e3262 * 0.55f) + (_e3265.w * 0.45f)))) * smoothstep(0.45f, 0.95f, _e3274)) * smoothstep(8f, 40f, _e3279)) * _e3282) * smoothstep(0.5f, 0.62f, _e3286.x));
            let _e3291 = wet;
            if (_e3291 > 0.01f) {
                let _e3294 = col;
                let _e3295 = amb;
                let _e3298 = global.uSun;
                let _e3299 = sh;
                let _e3304 = wet;
                let _e3309 = p_14;
                let _e3314 = global.uT;
                let _e3321 = fp_2;
                let _e3328 = textureSampleLevel(T_tN, S_tN, ((_e3309.xz / vec2(0.34f)) + (_e3314 * vec2<f32>(0.05f, -0.035f))), max(0f, (log2((_e3321 * 1506f)) - 0.4f)));
                col = mix(_e3294, ((_e3295 * 0.72f) + ((_e3298 * _e3299) * 0.42f)), vec3((_e3304 * (0.12f + (0.3f * smoothstep(0.44f, 0.66f, _e3328.w))))));
            }
            let _e3336 = surf;
            let _e3339 = m_4;
            let _e3340 = n2_1;
            let _e3348 = swash;
            foam = max(_e3336, smoothstep(1.15f, 0.55f, ((_e3339 + ((_e3340.x - 0.5f) * 1.1f)) - (0.45f * _e3348))));
            let _e3354 = col;
            let _e3355 = amb;
            let _e3358 = global.uSun;
            let _e3359 = sh;
            let _e3364 = cap;
            let _e3367 = foam;
            let _e3371 = sat(((_e3364 * 0.85f) + (_e3367 * 0.94f)));
            col = mix(_e3354, ((_e3355 * 0.75f) + ((_e3358 * _e3359) * 0.85f)), vec3(_e3371));
            let _e3374 = global.uLamp;
            let _e3377 = p_14;
            let _e3383 = textureSampleLevel(T_tL, S_tL, (_e3377.xz / vec2(56f)), 5f);
            if ((_e3374 > 0.01f) && (_e3383.x > 0.002f)) {
                {
                    let _e3388 = rd_6;
                    v_6 = normalize(_e3388.xz);
                    let _e3392 = v_6;
                    let _e3395 = v_6;
                    sd2_ = vec2<f32>(-(_e3392.y), _e3395.x);
                    loop {
                        let _e3405 = i_10;
                        if !((_e3405 < 8i)) {
                            break;
                        }
                        {
                            let _e3412 = g_5;
                            let _e3413 = p_14;
                            let _e3415 = v_6;
                            let _e3416 = s_6;
                            let _e3419 = sd2_;
                            let _e3420 = wn;
                            let _e3423 = s_6;
                            let _e3432 = i_10;
                            let _e3437 = textureSampleLevel(T_tL, S_tL, (((_e3413.xz + (_e3415 * _e3416)) + (((_e3419 * _e3420.x) * _e3423) * 0.9f)) / vec2(56f)), (0.4f + (f32(_e3432) * 0.22f)));
                            let _e3439 = s_6;
                            g_5 = (_e3412 + (_e3437.x * exp((-(_e3439) * 5.2f))));
                            let _e3446 = s_6;
                            s_6 = (_e3446 * 1.55f);
                        }
                        continuing {
                            let _e3409 = i_10;
                            i_10 = (_e3409 + 1i);
                        }
                    }
                    let _e3451 = p_14;
                    let _e3453 = sd2_;
                    let _e3457 = p_14;
                    let _e3459 = v_6;
                    let _e3464 = global.uT;
                    let _e3471 = fp_2;
                    let _e3476 = textureSampleLevel(T_tN, S_tN, (vec2<f32>((dot(_e3451.xz, _e3453) / 0.9f), (dot(_e3457.xz, _e3459) / 0.34f)) + (_e3464 * vec2<f32>(0.004f, 0.03f))), max(0f, log2((_e3471 * 1500f))));
                    let _e3479 = g_5;
                    br = smoothstep(0.4f, 0.62f, (_e3476.w + (0.1f * _e3479)));
                    let _e3484 = col;
                    let _e3485 = global.uLamp;
                    let _e3492 = g_5;
                    let _e3501 = br;
                    let _e3507 = m_4;
                    col = (_e3484 + ((((_e3485 * vec3<f32>(1.35f, 0.6f, 0.19f)) * (1f - exp((-(_e3492) * 0.4f)))) * (0.03f + (0.97f * _e3501))) * smoothstep(0f, 1.5f, _e3507)));
                }
            }
            let _e3511 = global.uNight;
            if (_e3511 > 0.01f) {
                let _e3514 = col;
                let _e3515 = global.uNight;
                let _e3523 = p_14;
                let _e3532 = textureSampleLevel(T_tN, S_tN, ((_e3523.xz / vec2(13f)) + vec2(0.7f)), 1f);
                let _e3536 = surf;
                let _e3539 = foam;
                let _e3545 = n2_1;
                let _e3550 = m_4;
                col = (_e3514 + (((_e3515 * vec3<f32>(0.05f, 0.62f, 0.8f)) * smoothstep(0.48f, 0.62f, _e3532.x)) * (((_e3536 * 0.62f) + (_e3539 * 0.1f)) + ((smoothstep(0.7f, 0.86f, _e3545.y) * smoothstep(8f, 1f, _e3550)) * 0.1f))));
            }
        }
    }
    let _e3558 = col;
    let _e3559 = t_2;
    let _e3560 = rd_6;
    let _e3561 = aerial(_e3558, _e3559, _e3560);
    let _e3562 = land;
    if _e3562 {
        let _e3563 = t_2;
        local_10 = _e3563;
    } else {
        let _e3564 = t_2;
        local_10 = -(_e3564);
    }
    let _e3567 = local_10;
    o = vec4<f32>(_e3561.x, _e3561.y, _e3561.z, _e3567);
    return;
}

@fragment
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e3 = o;
    let _e5 = oS;
    let _e7 = gl_FragDepth;
    return FragmentOutput(_e3, _e5, _e7);
}

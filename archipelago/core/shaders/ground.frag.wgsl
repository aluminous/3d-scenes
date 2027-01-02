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
    @location(1) oS: vec4<f32>,
    @builtin(frag_depth) gl_FragDepth: f32,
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
    let _e8 = i_3;
    let _e10 = global.uSl[_e8];
    let _e13 = global.uLift;
    let _e16 = u_3;
    let _e20 = u_3;
    return (((_e10.xy * (1.25f + _e13)) * _e16) * (0.45f + (0.55f * _e20)));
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
        let _e15 = i_5;
        if !((_e15 < 5i)) {
            break;
        }
        let _e22 = i_5;
        let _e24 = global.uSr[_e22];
        if (_e24.z > 0.004f) {
            {
                let _e28 = p_3;
                let _e29 = i_5;
                let _e31 = global.uSq[_e29];
                let _e33 = i_5;
                let _e35 = global.uSl[_e33];
                let _e39 = global.uLift;
                let _e41 = i_5;
                let _e43 = global.uSq[_e41];
                let _e45 = i_5;
                let _e47 = global.uSl[_e45];
                e_1 = (_e28 - vec3<f32>((_e31.x + _e35.z), (1.8f + _e39), (_e43.y + _e47.w)));
                let _e53 = c;
                let _e54 = i_5;
                let _e56 = global.uSr[_e54];
                let _e63 = e_1;
                let _e64 = e_1;
                let _e67 = i_5;
                let _e69 = global.uSr[_e67];
                let _e71 = i_5;
                let _e73 = global.uSr[_e71];
                c = (_e53 + ((_e56.z * vec3<f32>(0.42f, 0.56f, 1.2f)) * exp((-(dot(_e63, _e64)) / ((_e69.x * _e73.x) * 0.42f)))));
            }
        }
        continuing {
            let _e19 = i_5;
            i_5 = (_e19 + 1i);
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

    let _e60 = gl_FragCoord_1;
    let _e62 = global.uJit;
    let _e64 = global.uRes;
    uv_2 = ((_e60.xy + _e62) / _e64);
    let _e67 = uv_2;
    let _e68 = ray(_e67);
    rd_6 = _e68;
    oS = vec4(1f);
    {
        let _e73 = global.uLow;
        q_4 = (vec2(2.5f) / _e73);
        let _e77 = gl_FragCoord_1;
        let _e79 = global.uRes;
        u_6 = (_e77.xy / _e79);
        let _e82 = u_6;
        let _e84 = textureSampleLevel(T_tC, S_tC, _e82, 0f);
        a_5 = _e84.w;
        let _e87 = a_5;
        if (_e87 > 0.9999f) {
            {
                let _e90 = u_6;
                let _e91 = q_4;
                let _e94 = textureSampleLevel(T_tC, S_tC, (_e90 + _e91), 0f);
                let _e96 = u_6;
                let _e97 = q_4;
                let _e100 = textureSampleLevel(T_tC, S_tC, (_e96 - _e97), 0f);
                let _e103 = u_6;
                let _e104 = q_4;
                let _e106 = q_4;
                let _e112 = textureSampleLevel(T_tC, S_tC, (_e103 + vec2<f32>(_e104.x, -(_e106.y))), 0f);
                let _e114 = u_6;
                let _e115 = q_4;
                let _e118 = q_4;
                let _e123 = textureSampleLevel(T_tC, S_tC, (_e114 + vec2<f32>(-(_e115.x), _e118.y)), 0f);
                a_5 = min(min(_e94.w, _e100.w), min(_e112.w, _e123.w));
                let _e127 = a_5;
                if (_e127 > 0.9999f) {
                    {
                        gl_FragDepth = 0f;
                        let _e132 = global.uShade;
                        let _e134 = global.uCam;
                        let _e137 = rd_6;
                        o = vec4<f32>(_e132.x, _e132.y, _e132.z, min(500f, (-(_e134.y) / min(_e137.y, -0.01f))));
                        return;
                    }
                }
            }
        }
    }
    let _e147 = rd_6;
    if (_e147.y > -0.004f) {
        {
            gl_FragDepth = 1f;
            let _e152 = rd_6;
            let _e153 = sky(_e152);
            sk = _e153;
            let _e155 = sk;
            let _e158 = gCi;
            o = vec4<f32>(_e155.x, _e155.y, _e155.z, (500f + (100f * _e158)));
            return;
        }
    }
    let _e167 = global.uCam;
    let _e170 = rd_6;
    tp = (-(_e167.y) / _e170.y);
    let _e175 = HM;
    let _e176 = global.uCam;
    let _e179 = rd_6;
    t_2 = max(0f, ((_e175 - _e176.y) / _e179.y));
    let _e184 = global.uTan;
    let _e188 = global.uRes;
    px = ((_e184.y * 2f) / _e188.y);
    let _e196 = t_2;
    let _e197 = tp;
    dist0_ = ((_e196 + _e197) * 0.5f);
    let _e203 = dist0_;
    let _e204 = px;
    lod_2 = max(0f, (log2(((_e203 * _e204) / 0.027f)) + 0.3f));
    let _e213 = t_2;
    told = _e213;
    let _e215 = tp;
    if (_e215 < 70f) {
        loop {
            let _e220 = i_6;
            if !((_e220 < 72i)) {
                break;
            }
            {
                let _e227 = global.uCam;
                let _e228 = rd_6;
                let _e229 = t_2;
                p_12 = (_e227 + (_e228 * _e229));
                let _e233 = p_12;
                if (_e233.y <= 0f) {
                    break;
                }
                let _e237 = p_12;
                let _e243 = textureSampleLevel(T_tX, S_tX, (_e237.xz / vec2(56f)), 0f);
                mx = _e243.x;
                let _e246 = p_12;
                let _e248 = mx;
                if (_e246.y > (_e248 + 0.0005f)) {
                    {
                        let _e252 = t_2;
                        told = _e252;
                        let _e253 = t_2;
                        let _e254 = p_12;
                        let _e256 = mx;
                        let _e258 = rd_6;
                        let _e263 = rd_6;
                        let _e269 = t_2;
                        t_2 = (_e253 + max(min(((_e254.y - _e256) / -(_e258.y)), (0.86f / length(_e263.xz))), (0.0016f * _e269)));
                        let _e273 = t_2;
                        let _e274 = tp;
                        if (_e273 >= _e274) {
                            break;
                        }
                        continue;
                    }
                }
                let _e276 = p_12;
                let _e278 = lod_2;
                let _e279 = H(_e276.xz, _e278);
                h_2 = _e279;
                let _e280 = p_12;
                let _e282 = h_2;
                d_3 = (_e280.y - _e282);
                let _e285 = d_3;
                let _e287 = t_2;
                if (_e285 < ((0.0006f * _e287) * 0.5f)) {
                    {
                        let _e292 = h_2;
                        land = (_e292 > 0f);
                        break;
                    }
                }
                let _e295 = t_2;
                told = _e295;
                let _e296 = t_2;
                let _e297 = d_3;
                let _e301 = t_2;
                t_2 = (_e296 + max((_e297 * 0.5f), (0.0016f * _e301)));
                let _e305 = t_2;
                let _e306 = tp;
                if (_e305 >= _e306) {
                    break;
                }
            }
            continuing {
                let _e224 = i_6;
                i_6 = (_e224 + 1i);
            }
        }
    }
    let _e308 = land;
    if _e308 {
        {
            let _e309 = told;
            a_6 = _e309;
            let _e311 = t_2;
            b_4 = _e311;
            loop {
                let _e315 = i_7;
                if !((_e315 < 5i)) {
                    break;
                }
                {
                    let _e322 = a_6;
                    let _e323 = b_4;
                    m_2 = ((_e322 + _e323) * 0.5f);
                    let _e328 = global.uCam;
                    let _e329 = rd_6;
                    let _e330 = m_2;
                    p_13 = (_e328 + (_e329 * _e330));
                    let _e334 = p_13;
                    let _e336 = p_13;
                    let _e338 = lod_2;
                    let _e339 = H(_e336.xz, _e338);
                    if (_e334.y < _e339) {
                        let _e341 = m_2;
                        b_4 = _e341;
                    } else {
                        let _e342 = m_2;
                        a_6 = _e342;
                    }
                }
                continuing {
                    let _e319 = i_7;
                    i_7 = (_e319 + 1i);
                }
            }
            let _e343 = b_4;
            t_2 = _e343;
        }
    } else {
        {
            let _e344 = tp;
            t_2 = _e344;
        }
    }
    let _e345 = global.uCam;
    let _e346 = rd_6;
    let _e347 = t_2;
    p_14 = (_e345 + (_e346 * _e347));
    let _e351 = p_14;
    let _e353 = lod_2;
    let _e354 = H(_e351.xz, _e353);
    h_2 = _e354;
    let _e355 = land;
    let _e357 = h_2;
    if (!(_e355) && (_e357 > 0f)) {
        land = true;
    }
    let _e362 = p_14;
    let _e363 = cloudSh(_e362);
    cs = _e363;
    let _e367 = t_2;
    if (_e367 < 60f) {
        {
            let _e372 = global.uL;
            let _e374 = global.uL;
            let _e378 = global.uL;
            l_1 = normalize(vec3<f32>(_e372.x, max(_e374.y, 0.045f), _e378.z));
            let _e383 = h_2;
            y0_ = (max(_e383, 0f) + 0.004f);
            loop {
                let _e393 = i_8;
                if !((_e393 < 7i)) {
                    break;
                }
                {
                    let _e401 = i_8;
                    a_7 = (0.86f * f32(_e401));
                    let _e405 = a_7;
                    b_5 = (_e405 + 0.86f);
                    let _e409 = y0_;
                    let _e410 = l_1;
                    let _e412 = a_7;
                    y_1 = (_e409 + (_e410.y * _e412));
                    let _e416 = y_1;
                    let _e417 = HM;
                    if (_e416 > _e417) {
                        break;
                    }
                    let _e419 = p_14;
                    let _e421 = l_1;
                    let _e423 = a_7;
                    let _e432 = textureSampleLevel(T_tX, S_tX, ((_e419.xz + (_e421.xz * (_e423 + 0.43f))) / vec2(56f)), 0f);
                    let _e434 = y_1;
                    let _e436 = b_5;
                    if (_e432.x > (_e434 - (0.5f * ((_e436 * 0.045f) + 0.004f)))) {
                        {
                            need = true;
                            break;
                        }
                    }
                }
                continuing {
                    let _e397 = i_8;
                    i_8 = (_e397 + 1i);
                }
            }
            let _e445 = need;
            if _e445 {
                loop {
                    let _e448 = i_9;
                    if !((_e448 < 24i)) {
                        break;
                    }
                    {
                        let _e455 = p_14;
                        let _e457 = y0_;
                        let _e458 = p_14;
                        let _e461 = l_1;
                        let _e462 = s_5;
                        q_5 = (vec3<f32>(_e455.x, _e457, _e458.z) + (_e461 * _e462));
                        let _e466 = q_5;
                        let _e468 = HM;
                        if (_e466.y > _e468) {
                            break;
                        }
                        let _e470 = q_5;
                        let _e476 = lod_2;
                        let _e480 = textureSampleLevel(T_tT, S_tT, (_e470.xz / vec2(56f)), max(0f, (_e476 - 0.5f)));
                        g_3 = _e480.x;
                        let _e483 = is;
                        let _e485 = q_5;
                        let _e487 = g_3;
                        let _e489 = s_5;
                        is = min(_e483, (0.5f + ((_e485.y - _e487) / ((_e489 * 0.045f) + 0.004f))));
                        let _e497 = is;
                        if (_e497 < 0f) {
                            break;
                        }
                        let _e500 = s_5;
                        s_5 = (_e500 * 1.235f);
                    }
                    continuing {
                        let _e452 = i_9;
                        i_9 = (_e452 + 1i);
                    }
                }
            }
            let _e505 = is;
            is = smoothstep(0f, 1f, _e505);
        }
    }
    let _e507 = global.uSquall;
    if (_e507 > 0f) {
        let _e510 = p_14;
        let _e512 = rainAt(_e510.xz);
        local_1 = _e512;
    } else {
        local_1 = 0f;
    }
    let _e515 = local_1;
    wet = _e515;
    let _e517 = cs;
    let _e518 = is;
    sh = (_e517 * _e518);
    let _e521 = global.uShade;
    amb = _e521;
    let _e524 = global.uFlash;
    if (_e524 > 0.004f) {
        let _e527 = amb;
        let _e528 = p_14;
        let _e531 = p_14;
        let _e534 = flashAt(vec3<f32>(_e528.x, 1.6f, _e531.z));
        amb = (_e527 + (_e534 * 0.8f));
    }
    let _e538 = sh;
    oS = vec4<f32>(_e538, 1f, 1f, 1f);
    let _e543 = t_2;
    let _e544 = rd_6;
    let _e545 = global.uF;
    let _e548 = zwin((_e543 * dot(_e544, _e545)));
    gl_FragDepth = _e548;
    let _e549 = p_14;
    let _e555 = t_2;
    let _e556 = px;
    let _e566 = textureSampleLevel(T_tN, S_tN, (_e549.xz / vec2(2.7f)), max(0f, (log2((((_e555 * _e556) * 512f) / 2.7f)) - 0.6f)));
    n1_1 = _e566;
    let _e568 = p_14;
    let _e577 = t_2;
    let _e578 = px;
    let _e588 = textureSampleLevel(T_tN, S_tN, ((_e568.xz / vec2(0.62f)) + vec2(0.37f)), max(0f, (log2((((_e577 * _e578) * 512f) / 0.62f)) - 0.6f)));
    n2_1 = _e588;
    let _e590 = p_14;
    let _e596 = textureSampleLevel(T_tN, S_tN, (_e590.xz / vec2(11f)), 0f);
    n3_1 = _e596;
    let _e598 = land;
    if !(_e598) {
        {
            let _e600 = h_2;
            let _e602 = n1_1;
            let _e609 = n2_1;
            h_2 = (_e600 * ((1f + ((_e602.w - 0.5f) * 0.42f)) + ((_e609.x - 0.5f) * 0.16f)));
        }
    }
    let _e617 = land;
    if _e617 {
        {
            let _e619 = t_2;
            let _e620 = px;
            e_4 = max(0.022f, ((_e619 * _e620) * 1.5f));
            let _e626 = p_14;
            let _e628 = e_4;
            let _e632 = lod_2;
            let _e633 = H((_e626.xz + vec2<f32>(_e628, 0f)), _e632);
            let _e634 = p_14;
            let _e636 = e_4;
            let _e640 = lod_2;
            let _e641 = H((_e634.xz - vec2<f32>(_e636, 0f)), _e640);
            let _e643 = p_14;
            let _e645 = e_4;
            let _e649 = lod_2;
            let _e650 = H((_e643.xz + vec2<f32>(0f, _e645)), _e649);
            let _e651 = p_14;
            let _e653 = e_4;
            let _e657 = lod_2;
            let _e658 = H((_e651.xz - vec2<f32>(0f, _e653)), _e657);
            let _e662 = e_4;
            g_4 = (vec2<f32>((_e633 - _e641), (_e650 - _e658)) / vec2((2f * _e662)));
            let _e667 = g_4;
            let _e671 = g_4;
            n_3 = normalize(vec3<f32>(-(_e667.x), 1f, -(_e671.y)));
            let _e678 = n_3;
            sl_2 = (1f - _e678.y);
            let _e682 = h_2;
            m_3 = (_e682 * 1000f);
            let _e686 = global.uL;
            ld = normalize((_e686.xz + vec2(0.0001f)));
            let _e694 = t_2;
            let _e695 = px;
            cl = max(0f, (log2((((_e694 * _e695) * 512f) / 1.9f)) - 0.7f));
            let _e706 = p_14;
            let _e711 = cl;
            let _e712 = textureSampleLevel(T_tN, S_tN, (_e706.xz / vec2(1.9f)), _e711);
            g0_ = _e712.y;
            let _e715 = p_14;
            let _e717 = ld;
            let _e724 = cl;
            let _e725 = textureSampleLevel(T_tN, S_tN, ((_e715.xz + (_e717 * 0.013f)) / vec2(1.9f)), _e724);
            g1_ = _e725.y;
            let _e728 = g0_;
            let _e729 = g1_;
            tree = clamp(((_e728 - _e729) * 1.5f), -1f, 1f);
            let _e737 = h_2;
            let _e738 = p_14;
            let _e744 = textureSampleLevel(T_tT, S_tT, (_e738.xz / vec2(56f)), 3.6f);
            cav = clamp(((_e737 - _e744.x) * 14f), -1f, 1f);
            let _e753 = n1_1;
            let _e759 = n3_1;
            let _e764 = sat((((_e753.x * 1.5f) - 0.3f) + (_e759.x - 0.5f)));
            lush = _e764;
            let _e770 = lin(vec3<f32>(0.2f, 0.4f, 0.24f));
            let _e775 = lin(vec3<f32>(0.52f, 0.68f, 0.33f));
            let _e778 = lush;
            a_8 = mix(_e770, _e775, vec3(smoothstep(0.3f, 0.8f, _e778)));
            let _e783 = a_8;
            let _e788 = lin(vec3<f32>(0.28f, 0.5f, 0.27f));
            let _e790 = n2_1;
            a_8 = mix(_e783, _e788, vec3((0.5f * _e790.x)));
            let _e795 = a_8;
            let _e798 = g0_;
            let _e803 = tree;
            let _e809 = n2_1;
            a_8 = (_e795 * (((0.5f + (0.62f * _e798)) * (1f + (0.42f * _e803))) * (0.85f + (0.3f * _e809.y))));
            let _e815 = p_14;
            let _e817 = m_3;
            let _e818 = sl_2;
            let _e819 = landUse(_e815.xz, _e817, _e818);
            U = _e819;
            let _e821 = p_14;
            let _e827 = textureSampleLevel(T_tT, S_tT, (_e821.xz / vec2(56f)), 0f);
            rv = _e827.z;
            let _e830 = a_8;
            let _e835 = lin(vec3<f32>(0.2f, 0.33f, 0.19f));
            let _e838 = g0_;
            let _e842 = U;
            a_8 = mix(_e830, (_e835 * (0.6f + (0.6f * _e838))), vec3((_e842.x * 0.8f)));
            let _e848 = a_8;
            let _e853 = lin(vec3<f32>(0.6f, 0.73f, 0.35f));
            let _e858 = lin(vec3<f32>(0.44f, 0.64f, 0.33f));
            let _e861 = n1_1;
            let _e868 = n2_1;
            let _e874 = U;
            let _e878 = U;
            a_8 = mix(_e848, (mix(_e853, _e858, vec3(smoothstep(0.35f, 0.65f, _e861.x))) * (0.95f + (0.1f * _e868.y))), vec3((((1f - _e874.x) * (1f - _e878.y)) * 0.55f)));
            {
                let _e893 = p_14;
                let _e896 = n3_1;
                fp_1 = ((mat2x2<f32>(vec2<f32>(0.89f, 0.45f), vec2<f32>(-0.45f, 0.89f)) * _e893.xz) + ((_e896.xz - vec2(0.5f)) * 0.25f));
                let _e910 = fp_1;
                let _e914 = fp_1;
                let _e916 = fs;
                fp_1.x = (_e910.x + (0.05f * step(0.5f, fract((floor((_e914.y / _e916.y)) * 0.5f)))));
                let _e926 = fp_1;
                let _e927 = fs;
                fi = floor((_e926 / _e927));
                let _e931 = fp_1;
                let _e932 = fs;
                ff = abs((fract((_e931 / _e932)) - vec2(0.5f)));
                let _e940 = fi;
                fh = fract((sin(dot(_e940, vec2<f32>(41.3f, 289.1f))) * 4375.5f));
                let _e950 = fh;
                if (_e950 < 0.3f) {
                    let _e957 = lin(vec3<f32>(0.9f, 0.8f, 0.45f));
                    local_4 = _e957;
                } else {
                    let _e958 = fh;
                    if (_e958 < 0.55f) {
                        let _e965 = lin(vec3<f32>(0.7f, 0.8f, 0.36f));
                        local_3 = _e965;
                    } else {
                        let _e966 = fh;
                        if (_e966 < 0.78f) {
                            let _e973 = lin(vec3<f32>(0.45f, 0.68f, 0.36f));
                            local_2 = _e973;
                        } else {
                            let _e978 = lin(vec3<f32>(0.7f, 0.55f, 0.38f));
                            local_2 = _e978;
                        }
                        let _e980 = local_2;
                        local_3 = _e980;
                    }
                    let _e982 = local_3;
                    local_4 = _e982;
                }
                let _e984 = local_4;
                crop = _e984;
                let _e986 = t_2;
                let _e987 = px;
                w_3 = (_e986 * _e987);
                let _e990 = crop;
                let _e994 = fp_1;
                let _e1003 = w_3;
                crop = (_e990 * (1f - ((0.16f * step(0.5f, fract((_e994.y / 0.0165f)))) * smoothstep(0.012f, 0.004f, _e1003))));
                let _e1010 = w_3;
                let _e1014 = fs;
                let _e1019 = ff;
                let _e1024 = w_3;
                let _e1028 = fs;
                let _e1033 = ff;
                hedge = max(smoothstep((0.5f - ((0.006f + (_e1010 * 0.6f)) / _e1014.x)), 0.5f, _e1019.x), smoothstep((0.5f - ((0.006f + (_e1024 * 0.6f)) / _e1028.y)), 0.5f, _e1033.y));
                let _e1038 = crop;
                let _e1043 = lin(vec3<f32>(0.22f, 0.36f, 0.2f));
                let _e1044 = hedge;
                plot = mix(_e1038, _e1043, vec3((_e1044 * 0.75f)));
                let _e1050 = m_3;
                let _e1051 = n1_1;
                tk = ((_e1050 + ((_e1051.x - 0.5f) * 5f)) / 9f);
                let _e1061 = tk;
                tf = fract(_e1061);
                let _e1064 = tk;
                let _e1068 = fi;
                th_1 = fract((sin(((floor(_e1064) * 37.7f) + (_e1068.x * 3.1f))) * 913.7f));
                let _e1078 = th_1;
                if (_e1078 < 0.35f) {
                    let _e1085 = lin(vec3<f32>(0.66f, 0.82f, 0.36f));
                    local_6 = _e1085;
                } else {
                    let _e1086 = th_1;
                    if (_e1086 < 0.7f) {
                        let _e1093 = lin(vec3<f32>(0.86f, 0.82f, 0.44f));
                        local_5 = _e1093;
                    } else {
                        let _e1098 = lin(vec3<f32>(0.5f, 0.76f, 0.62f));
                        local_5 = _e1098;
                    }
                    let _e1100 = local_5;
                    local_6 = _e1100;
                }
                let _e1102 = local_6;
                let _e1107 = lin(vec3<f32>(0.3f, 0.36f, 0.2f));
                let _e1110 = tf;
                step_ = mix(_e1102, _e1107, vec3((smoothstep(0.72f, 0.86f, _e1110) * 0.8f)));
                let _e1117 = a_8;
                let _e1118 = plot;
                let _e1119 = step_;
                let _e1122 = sl_2;
                let _e1128 = U;
                a_8 = mix(_e1117, mix(_e1118, _e1119, vec3(smoothstep(0.012f, 0.03f, _e1122))), vec3(smoothstep(0.35f, 0.6f, _e1128.y)));
                let _e1135 = p_14;
                let _e1141 = t_2;
                let _e1142 = px;
                let _e1150 = textureSampleLevel(T_tN, S_tN, (_e1135.xz / vec2(1.05f)), max(0f, (log2(((_e1141 * _e1142) * 488f)) - 0.8f)));
                let _e1155 = n1_1;
                let _e1159 = n3_1;
                let _e1168 = n2_1;
                let _e1173 = U;
                let _e1178 = U;
                let _e1184 = sl_2;
                let _e1189 = m_3;
                fl = ((((((smoothstep(0.86f, 0.97f, _e1150.y) * smoothstep(0.6f, 0.68f, ((_e1155.z * 0.5f) + (_e1159.z * 0.5f)))) * smoothstep(0.5f, 0.56f, _e1168.w)) * (1f - _e1173.x)) * (1f - _e1178.y)) * smoothstep(0.16f, 0.08f, _e1184)) * smoothstep(6f, 12f, _e1189));
                let _e1193 = a_8;
                let _e1194 = n3_1;
                if (fract((floor((_e1194.x * 24f)) * 0.37f)) < 0.5f) {
                    let _e1208 = lin(vec3<f32>(0.98f, 0.8f, 0.42f));
                    local_7 = _e1208;
                } else {
                    let _e1213 = lin(vec3<f32>(0.95f, 0.66f, 0.74f));
                    local_7 = _e1213;
                }
                let _e1215 = local_7;
                let _e1216 = fl;
                a_8 = mix(_e1193, _e1215, vec3((_e1216 * 0.6f)));
            }
            let _e1221 = a_8;
            let _e1226 = lin(vec3<f32>(0.6f, 0.62f, 0.42f));
            let _e1229 = m_3;
            let _e1230 = n1_1;
            a_8 = mix(_e1221, _e1226, vec3((smoothstep(480f, 900f, (_e1229 + (_e1230.x * 250f))) * 0.6f)));
            let _e1240 = a_8;
            let _e1245 = lin(vec3<f32>(0.6f, 0.54f, 0.49f));
            let _e1248 = n2_1;
            let _e1257 = n1_1;
            let _e1270 = m_3;
            let _e1271 = n1_1;
            let _e1288 = m_3;
            let _e1289 = n1_1;
            let _e1307 = sl_2;
            let _e1308 = n2_1;
            a_8 = mix(_e1240, (((_e1245 * (0.42f + (0.75f * _e1248.z))) * (1f - (0.5f * smoothstep(0.07f, 0f, abs((_e1257.w - 0.5f)))))) * (0.84f + ((0.3f * smoothstep(0.25f, 0.6f, (abs((fract(((_e1270 + (_e1271.x * 46f)) / 27f)) - 0.5f)) * 2f))) * (0.6f + (0.4f * fract((floor(((_e1288 + (_e1289.x * 46f)) / 27f)) * 0.618f))))))), vec3(smoothstep(0.22f, 0.29f, (_e1307 + ((_e1308.x - 0.5f) * 0.14f)))));
            let _e1318 = a_8;
            let _e1321 = cav;
            a_8 = (_e1318 * (1f + (0.42f * _e1321)));
            let _e1325 = a_8;
            let _e1330 = m_3;
            let _e1334 = m_3;
            a_8 = (_e1325 * mix(1f, 0.62f, (smoothstep(3f, 5.5f, _e1330) * smoothstep(11f, 6.5f, _e1334))));
            let _e1341 = m_3;
            let _e1342 = n1_1;
            let _e1352 = sl_2;
            sand = (smoothstep(7.5f, 3f, (_e1341 + ((_e1342.x - 0.5f) * 7f))) * smoothstep(0.12f, 0.04f, _e1352));
            let _e1356 = a_8;
            let _e1361 = lin(vec3<f32>(0.96f, 0.88f, 0.7f));
            let _e1362 = sand;
            a_8 = mix(_e1356, _e1361, vec3(_e1362));
            let _e1365 = a_8;
            let _e1370 = lin(vec3<f32>(0.74f, 0.66f, 0.52f));
            let _e1373 = m_3;
            a_8 = mix(_e1365, _e1370, vec3((smoothstep(1.2f, 0.2f, _e1373) * 0.6f)));
            let _e1379 = a_8;
            let _e1384 = lin(vec3<f32>(0.84f, 0.74f, 0.54f));
            let _e1385 = U;
            let _e1390 = m_3;
            a_8 = mix(_e1379, _e1384, vec3(((_e1385.w * 0.8f) * step(3f, _e1390))));
            let _e1395 = a_8;
            let _e1396 = a_8;
            let _e1401 = lin(vec3<f32>(0.72f, 0.86f, 0.7f));
            let _e1405 = rv;
            a_8 = mix(_e1395, (_e1396 * _e1401), vec3((smoothstep(0.1f, 0.36f, _e1405) * 0.8f)));
            let _e1411 = a_8;
            let _e1416 = lin(vec3<f32>(0.8f, 0.72f, 0.54f));
            let _e1419 = U;
            let _e1425 = U;
            a_8 = mix(_e1411, _e1416, vec3(((smoothstep(0.45f, 0.9f, _e1419.z) * 0.45f) * (1f - _e1425.y))));
            let _e1431 = a_8;
            let _e1434 = wet;
            a_8 = (_e1431 * (1f - (0.38f * _e1434)));
            let _e1438 = n_3;
            let _e1439 = global.uL;
            let _e1441 = global.uL;
            let _e1445 = global.uL;
            nl = max(dot(_e1438, normalize(vec3<f32>(_e1439.x, max(_e1441.y, 0.36f), _e1445.z))), 0f);
            let _e1453 = a_8;
            let _e1454 = amb;
            let _e1455 = leafAmb(_e1454);
            let _e1458 = n_3;
            let _e1465 = global.uSun;
            let _e1466 = sh;
            let _e1470 = nl;
            col = (_e1453 * (((_e1455 * (0.55f + (0.45f * _e1458.y))) * 0.95f) + (((_e1465 * _e1466) * smoothstep(0.08f, 0.72f, _e1470)) * 1.7f)));
            let _e1477 = t_2;
            let _e1478 = px;
            rw = clamp(((_e1477 * _e1478) * 5f), 0.03f, 0.3f);
            let _e1487 = rw;
            let _e1490 = rw;
            let _e1492 = rv;
            let _e1493 = n2_1;
            let _e1503 = m_3;
            riv = (smoothstep((0.5f - _e1487), (0.5f + _e1490), (_e1492 + ((_e1493.x - 0.5f) * 0.08f))) * smoothstep(0.1f, 0.9f, _e1503));
            let _e1507 = riv;
            if (_e1507 > 0.01f) {
                {
                    let _e1512 = sl_2;
                    let _e1513 = n2_1;
                    rap = smoothstep(0.05f, 0.17f, (_e1512 + ((_e1513.w - 0.5f) * 0.06f)));
                    let _e1522 = h_2;
                    let _e1525 = global.uT;
                    let _e1529 = p_14;
                    let _e1537 = t_2;
                    let _e1538 = px;
                    let _e1544 = textureSampleLevel(T_tN, S_tN, vec2<f32>(((_e1522 * 7f) + (_e1525 * 0.05f)), dot(_e1529.xz, vec2<f32>(1.3f, 0.9f))), max(0f, log2(((_e1537 * _e1538) * 600f))));
                    run = _e1544.z;
                    let _e1551 = lin(vec3<f32>(0.12f, 0.5f, 0.62f));
                    let _e1556 = lin(vec3<f32>(0.95f, 1f, 1f));
                    let _e1557 = rap;
                    let _e1559 = run;
                    let _e1564 = run;
                    rc = mix(_e1551, _e1556, vec3(clamp(((_e1557 * (0.35f + _e1559)) + (smoothstep(0.7f, 0.85f, _e1564) * 0.35f)), 0f, 1f)));
                    let _e1575 = col;
                    let _e1576 = rc;
                    let _e1577 = amb;
                    let _e1580 = global.uSun;
                    let _e1581 = sh;
                    let _e1587 = global.uHor;
                    let _e1591 = riv;
                    col = mix(_e1575, ((_e1576 * ((_e1577 * 0.75f) + ((_e1580 * _e1581) * 0.95f))) + (_e1587 * 0.05f)), vec3(_e1591));
                }
            }
            let _e1596 = p_14;
            let _e1601 = global.uT;
            let _e1608 = textureSampleLevel(T_tN, S_tN, ((_e1596.xz / vec2(3.7f)) - (_e1601 * vec2<f32>(0.022f, 0.01f))), 1f);
            gust = smoothstep(0.52f, 0.7f, _e1608.x);
            let _e1612 = col;
            let _e1615 = gust;
            let _e1618 = riv;
            let _e1621 = sh;
            col = (_e1612 * (1f + (((0.16f * _e1615) * (1f - _e1618)) * _e1621)));
            let _e1628 = nl;
            let _e1632 = cav;
            oS.y = clamp((smoothstep(-0.05f, 0.75f, _e1628) * (1f + (0.6f * _e1632))), 0f, 1f);
            let _e1639 = global.uLamp;
            if (_e1639 > 0.01f) {
                let _e1642 = col;
                let _e1643 = global.uLamp;
                let _e1644 = a_8;
                let _e1651 = p_14;
                let _e1656 = lod_2;
                let _e1657 = textureSampleLevel(T_tL, S_tL, (_e1651.xz / vec2(56f)), _e1656);
                let _e1667 = n2_1;
                let _e1676 = p_14;
                let _e1682 = textureSampleLevel(T_tL, S_tL, (_e1676.xz / vec2(56f)), 4f);
                col = (_e1642 + (_e1643 * ((((_e1644 * vec3<f32>(1.05f, 0.46f, 0.15f)) * (1f - exp((-(_e1657.x) * 0.8f)))) * (0.6f + (0.8f * _e1667.y))) + (vec3<f32>(0.1f, 0.046f, 0.018f) * _e1682.x))));
            }
        }
    } else {
        {
            let _e1688 = h_2;
            m_4 = max((-(_e1688) * 1000f), 0f);
            let _e1695 = p_14;
            let _e1701 = textureSampleLevel(T_tT, S_tT, (_e1695.xz / vec2(56f)), 0f);
            e_5 = max(-(_e1701.w), 0f);
            let _e1707 = t_2;
            let _e1708 = px;
            fp_2 = (_e1707 * _e1708);
            let _e1719 = p_14;
            let _e1721 = wd;
            let _e1723 = p_14;
            let _e1725 = wd;
            let _e1728 = wd;
            wp = vec2<f32>(dot(_e1719.xz, _e1721), dot(_e1723.xz, vec2<f32>(-(_e1725.y), _e1728.x)));
            let _e1734 = global.uL;
            ls = normalize((_e1734.xz + vec2(0.0001f)));
            let _e1741 = global.uL;
            up = max(_e1741.y, 0f);
            let _e1746 = wp;
            let _e1750 = global.uT;
            let _e1754 = wp;
            let _e1756 = n3_1;
            let _e1767 = fp_2;
            let _e1772 = textureSampleLevel(T_tN, S_tN, vec2<f32>(((_e1746.x / 11f) + (_e1750 * 0.003f)), ((_e1754.y + ((_e1756.x - 0.5f) * 2.4f)) / 1.9f)), max(0f, log2((_e1767 * 270f))));
            lane_1 = _e1772.x;
            let _e1777 = p_14;
            let _e1782 = global.uT;
            let _e1789 = textureSampleLevel(T_tN, S_tN, ((_e1777.xz / vec2(3.7f)) - (_e1782 * vec2<f32>(0.022f, 0.01f))), 1f);
            gust_1 = smoothstep(0.5f, 0.7f, _e1789.x);
            let _e1797 = lane_1;
            let _e1801 = gust_1;
            let _e1805 = wet;
            ruf = ((mix(0.35f, 1.15f, smoothstep(0.36f, 0.6f, _e1797)) + (0.45f * _e1801)) + (0.8f * _e1805));
            let _e1816 = p_14;
            let _e1822 = global.uT;
            let _e1829 = fp_2;
            let _e1836 = textureSampleLevel(T_tN, S_tN, (((mat2x2<f32>(vec2<f32>(0.8f, 0.6f), vec2<f32>(-0.6f, 0.8f)) * _e1816.xz) / vec2(1.13f)) + (_e1822 * vec2<f32>(0.021f, 0.009f))), max(0f, (log2((_e1829 * 450f)) + 0.8f)));
            let _e1845 = p_14;
            let _e1851 = global.uT;
            let _e1858 = fp_2;
            let _e1865 = textureSampleLevel(T_tN, S_tN, (((mat2x2<f32>(vec2<f32>(0.28f, 0.96f), vec2<f32>(-0.96f, 0.28f)) * _e1845.xz) / vec2(0.97f)) - (_e1851 * vec2<f32>(0.013f, 0.024f))), max(0f, (log2((_e1858 * 520f)) + 0.8f)));
            let _e1875 = ruf;
            wn = (((vec2<f32>(_e1836.w, _e1865.w) - vec2(0.5f)) * 0.3f) * mix(0.6f, 1.1f, _e1875));
            let _e1879 = fp_2;
            gl = log2(((_e1879 * 512f) / 1.3f));
            let _e1890 = m_4;
            if (_e1890 < 13f) {
                {
                    let _e1900 = p_14;
                    let _e1906 = global.uT;
                    let _e1913 = gl;
                    let _e1917 = textureSampleLevel(T_tN, S_tN, (((mat2x2<f32>(vec2<f32>(0.8f, 0.6f), vec2<f32>(-0.6f, 0.8f)) * _e1900.xz) / vec2(1.9f)) + (_e1906 * vec2<f32>(0.017f, 0.006f))), max(0f, (_e1913 - 1.1f)));
                    c1_ = _e1917.y;
                    let _e1926 = p_14;
                    let _e1932 = global.uT;
                    let _e1939 = gl;
                    let _e1943 = textureSampleLevel(T_tN, S_tN, (((mat2x2<f32>(vec2<f32>(0.28f, 0.96f), vec2<f32>(-0.96f, 0.28f)) * _e1926.xz) / vec2(1.55f)) - (_e1932 * vec2<f32>(0.009f, 0.021f))), max(0f, (_e1939 - 0.8f)));
                    c2_ = _e1943.y;
                }
            }
            let _e1945 = p_14;
            let _e1947 = wn;
            let _e1948 = m_4;
            bp = (_e1945.xz + ((_e1947 * min(_e1948, 14f)) * 0.006f));
            let _e1956 = m_4;
            see = exp((-(_e1956) / 11f));
            let _e1970 = m_4;
            if (_e1970 < 42f) {
                {
                    let _e1974 = fp_2;
                    lb = max(0f, (log2(((_e1974 * 512f) / 1.9f)) - 0.5f));
                    let _e1984 = bp;
                    let _e1991 = lb;
                    let _e1992 = textureSampleLevel(T_tN, S_tN, ((_e1984 / vec2(1.9f)) + vec2(0.17f)), _e1991);
                    bv = _e1992.z;
                    let _e1995 = bp;
                    let _e2000 = lb;
                    let _e2004 = textureSampleLevel(T_tN, S_tN, (_e1995 / vec2(0.71f)), max(0f, (_e2000 + 1.4f)));
                    bs = _e2004.z;
                    let _e2006 = bv;
                    let _e2009 = bs;
                    cv = ((_e2006 * 0.68f) + (_e2009 * 0.32f));
                    let _e2016 = cv;
                    let _e2020 = m_4;
                    let _e2027 = m_4;
                    let _e2032 = e_5;
                    let _e2039 = m_4;
                    coral = (smoothstep(0.755f, 0.785f, ((_e2016 + (0.035f * smoothstep(1f, 3f, _e2020))) + ((0.075f * smoothstep(5f, 2.6f, _e2027)) * smoothstep(0.28f, 0.42f, _e2032)))) * smoothstep(1.1f, 2.2f, _e2039));
                    let _e2044 = cv;
                    let _e2047 = coral;
                    halo = (smoothstep(0.69f, 0.755f, _e2044) * (1f - _e2047));
                    let _e2052 = bp;
                    let _e2060 = lb;
                    let _e2064 = textureSampleLevel(T_tN, S_tN, ((_e2052 / vec2(4.3f)) + vec2(0.5f)), max(0f, (_e2060 - 1f)));
                    let _e2066 = bs;
                    let _e2075 = m_4;
                    grass = (smoothstep(0.55f, 0.68f, (_e2064.x + ((_e2066 - 0.65f) * 0.34f))) * smoothstep(2.2f, 4f, _e2075));
                }
            }
            let _e2082 = lin(vec3<f32>(0.95f, 0.93f, 0.78f));
            let _e2087 = lin(vec3<f32>(0.5f, 0.91f, 0.84f));
            let _e2090 = m_4;
            a_9 = mix(_e2082, _e2087, vec3(smoothstep(0f, 2.8f, _e2090)));
            let _e2095 = a_9;
            let _e2100 = lin(vec3<f32>(0.18f, 0.76f, 0.79f));
            let _e2103 = m_4;
            a_9 = mix(_e2095, _e2100, vec3(smoothstep(2f, 9f, _e2103)));
            let _e2107 = a_9;
            let _e2112 = lin(vec3<f32>(0.09f, 0.53f, 0.73f));
            let _e2115 = m_4;
            a_9 = mix(_e2107, _e2112, vec3(smoothstep(8f, 24f, _e2115)));
            let _e2119 = a_9;
            let _e2124 = lin(vec3<f32>(0.07f, 0.36f, 0.65f));
            let _e2127 = m_4;
            a_9 = mix(_e2119, _e2124, vec3(smoothstep(20f, 70f, _e2127)));
            let _e2131 = a_9;
            let _e2136 = lin(vec3<f32>(0.055f, 0.235f, 0.52f));
            let _e2139 = m_4;
            a_9 = mix(_e2131, _e2136, vec3(smoothstep(60f, 240f, _e2139)));
            let _e2143 = a_9;
            let _e2145 = see;
            let _e2147 = halo;
            let _e2150 = bs;
            a_9 = (_e2143 * (1f + (_e2145 * ((0.22f * _e2147) + (0.1f * (_e2150 - 0.6f))))));
            let _e2158 = a_9;
            let _e2159 = a_9;
            let _e2164 = lin(vec3<f32>(0.5f, 0.76f, 0.74f));
            let _e2166 = grass;
            let _e2168 = coral;
            let _e2171 = see;
            let _e2174 = sat((_e2171 * 1.5f));
            a_9 = mix(_e2158, (_e2159 * _e2164), vec3((((_e2166 * (1f - _e2168)) * _e2174) * 0.7f)));
            let _e2180 = a_9;
            let _e2185 = lin(vec3<f32>(0.5f, 0.54f, 0.38f));
            let _e2190 = lin(vec3<f32>(0.55f, 0.46f, 0.48f));
            let _e2193 = n1_1;
            let _e2202 = lin(vec3<f32>(0.08f, 0.46f, 0.54f));
            let _e2205 = m_4;
            let _e2211 = bs;
            let _e2215 = coral;
            let _e2216 = see;
            let _e2219 = sat((_e2216 * 1.9f));
            a_9 = mix(_e2180, (mix(mix(_e2185, _e2190, vec3(smoothstep(0.58f, 0.72f, _e2193.z))), _e2202, vec3(smoothstep(1.5f, 9f, _e2205))) * (0.7f + (0.75f * _e2211))), vec3(((_e2215 * _e2219) * 0.7f)));
            let _e2225 = a_9;
            let _e2228 = n3_1;
            let _e2233 = lane_1;
            let _e2239 = gust_1;
            let _e2243 = m_4;
            a_9 = (_e2225 * (((0.86f + (0.28f * _e2228.x)) + (0.1f * (_e2233 - 0.5f))) - ((0.13f * _e2239) * smoothstep(3f, 20f, _e2243))));
            let _e2248 = wet;
            if (_e2248 > 0.01f) {
                let _e2251 = a_9;
                let _e2252 = a_9;
                let _e2253 = a_9;
                let _e2265 = wet;
                a_9 = mix(_e2251, (mix(_e2252, vec3(dot(_e2253, vec3<f32>(0.2f, 0.5f, 0.3f))), vec3(0.35f)) * 0.72f), vec3(_e2265));
            }
            let _e2270 = e_5;
            let _e2274 = m_4;
            off = (smoothstep(0.35f, 1.6f, _e2270) * smoothstep(8f, 40f, _e2274));
            let _e2280 = p_14;
            let _e2288 = global.uT;
            let _e2289 = wd;
            let _e2295 = textureSampleLevel(T_tN, S_tN, (((_e2280.xz / vec2(9f)) + vec2(0.3f)) - ((_e2288 * _e2289) * 0.0016f)), 2f);
            g1_1 = smoothstep(0.42f, 0.62f, _e2295.x);
            let _e2299 = p_14;
            let _e2301 = sd_2;
            let _e2305 = n3_1;
            let _e2312 = n1_1;
            let _e2319 = global.uT;
            q1_ = ((((dot(_e2299.xz, _e2301) / 0.29f) + ((_e2305.x - 0.5f) * 2.2f)) + ((_e2312.x - 0.5f) * 0.55f)) - (_e2319 * 0.105f));
            let _e2324 = p_14;
            let _e2332 = n3_1;
            let _e2339 = n1_1;
            let _e2346 = global.uT;
            q2_ = ((((dot(_e2324.xz, vec2<f32>(0.8f, -0.6f)) / 0.185f) + ((_e2332.z - 0.5f) * 1.3f)) + ((_e2339.z - 0.5f) * 0.4f)) - (_e2346 * 0.15f));
            let _e2353 = sd_2;
            let _e2354 = ls;
            toSun = (0.45f + (0.55f * abs(dot(_e2353, _e2354))));
            let _e2360 = sd_2;
            let _e2361 = ls;
            if (dot(_e2360, _e2361) < 0f) {
                local_8 = -1f;
            } else {
                local_8 = 1f;
            }
            let _e2368 = local_8;
            sgn = _e2368;
            let _e2370 = q1_;
            let _e2374 = g1_1;
            let _e2378 = fp_2;
            let _e2382 = q2_;
            let _e2389 = g1_1;
            let _e2395 = fp_2;
            let _e2399 = off;
            sw = ((((sin((_e2370 * 6.2832f)) * _e2374) * smoothstep(0.1f, 0.035f, _e2378)) + (((0.55f * sin((_e2382 * 6.2832f))) * (1f - (0.6f * _e2389))) * smoothstep(0.065f, 0.022f, _e2395))) * _e2399);
            let _e2402 = a_9;
            let _e2405 = sw;
            let _e2407 = sgn;
            let _e2409 = toSun;
            let _e2413 = sh;
            a_9 = (_e2402 * (1f + ((((0.2f * _e2405) * _e2407) * _e2409) * mix(0.4f, 1f, _e2413))));
            let _e2418 = ls;
            let _e2420 = fp_2;
            el = (_e2418 * max(0.013f, (_e2420 * 1.1f)));
            let _e2426 = wp;
            let _e2427 = n1_1;
            w0_ = (_e2426 + ((_e2427.xz - vec2(0.5f)) * vec2<f32>(0.26f, 0.2f)));
            let _e2438 = w0_;
            let _e2439 = el;
            let _e2440 = wd;
            let _e2442 = el;
            let _e2443 = wd;
            let _e2446 = wd;
            w1_ = (_e2438 + vec2<f32>(dot(_e2439, _e2440), dot(_e2442, vec2<f32>(-(_e2443.y), _e2446.x))));
            let _e2457 = global.uT;
            let _e2461 = global.uT;
            dr_1 = vec2<f32>((-(_e2457) * 0.019f), (_e2461 * 0.004f));
            let _e2466 = global.uT;
            let _e2470 = global.uT;
            d2_ = vec2<f32>((-(_e2466) * 0.052f), (_e2470 * 0.013f));
            let _e2476 = fp_2;
            lw = max(0f, (log2(((_e2476 * 512f) / 2.1f)) - 0.4f));
            let _e2486 = w0_;
            let _e2487 = sc;
            let _e2489 = dr_1;
            let _e2491 = lw;
            let _e2492 = textureSampleLevel(T_tN, S_tN, ((_e2486 * _e2487) + _e2489), _e2491);
            a0_1 = _e2492.w;
            let _e2495 = w0_;
            let _e2496 = sc;
            let _e2500 = d2_;
            let _e2502 = lw;
            let _e2505 = textureSampleLevel(T_tN, S_tN, (((_e2495 * _e2496) * 2.9f) + _e2500), (_e2502 + 1.5f));
            b0_ = _e2505.z;
            let _e2508 = a0_1;
            let _e2509 = b0_;
            hw = (_e2508 - (_e2509 * 0.42f));
            let _e2514 = w1_;
            let _e2515 = sc;
            let _e2517 = dr_1;
            let _e2519 = lw;
            let _e2520 = textureSampleLevel(T_tN, S_tN, ((_e2514 * _e2515) + _e2517), _e2519);
            let _e2522 = w1_;
            let _e2523 = sc;
            let _e2527 = d2_;
            let _e2529 = lw;
            let _e2532 = textureSampleLevel(T_tN, S_tN, (((_e2522 * _e2523) * 2.9f) + _e2527), (_e2529 + 1.5f));
            hx = (_e2520.w - (_e2532.z * 0.42f));
            let _e2538 = hw;
            let _e2539 = hx;
            rel = clamp(((_e2538 - _e2539) * 4.6f), -1f, 1f);
            let _e2549 = m_4;
            calm = smoothstep(0.5f, 12f, _e2549);
            let _e2554 = t_2;
            far = smoothstep(26f, 9f, _e2554);
            let _e2557 = a_9;
            let _e2559 = rel;
            let _e2560 = ruf;
            let _e2564 = calm;
            let _e2569 = sh;
            a_9 = (_e2557 * (1f + (((_e2559 * _e2560) * mix(0.06f, 0.25f, _e2564)) * mix(0.35f, 1f, _e2569))));
            let _e2576 = a0_1;
            let _e2580 = b0_;
            let _e2589 = ruf;
            let _e2592 = far;
            crest = ((smoothstep(0.024f, 0.004f, abs(((_e2576 - 0.5f) + ((0.62f - _e2580) * 0.16f)))) * smoothstep(0.55f, 1.2f, _e2589)) * _e2592);
            let _e2595 = a_9;
            let _e2596 = a_9;
            let _e2604 = crest;
            let _e2607 = calm;
            a_9 = mix(_e2595, ((_e2596 * 1.45f) + vec3<f32>(0.015f, 0.06f, 0.07f)), vec3((_e2604 * mix(0.3f, 0.42f, _e2607))));
            let _e2616 = m_4;
            if (_e2616 < 9f) {
                {
                    let _e2619 = p_14;
                    let _e2629 = textureSampleLevel(T_tT, S_tT, ((_e2619.xz + vec2<f32>(0.12f, 0f)) / vec2(56f)), 1f);
                    let _e2631 = p_14;
                    let _e2641 = textureSampleLevel(T_tT, S_tT, ((_e2631.xz + vec2<f32>(0f, 0.12f)) / vec2(56f)), 1f);
                    let _e2644 = e_5;
                    ge = (vec2<f32>(_e2629.w, _e2641.w) + vec2(_e2644));
                    let _e2652 = ge;
                    let _e2653 = ge;
                    let _e2659 = sd_2;
                    ex = mix(0.3f, 1f, smoothstep(-0.35f, 0.6f, dot((_e2652 / vec2((length(_e2653) + 0.0001f))), _e2659)));
                    let _e2664 = e_5;
                    let _e2665 = n1_1;
                    let _e2672 = n3_1;
                    let _e2681 = global.uT;
                    ph = ((((_e2664 + ((_e2665.x - 0.5f) * 0.06f)) + ((_e2672.x - 0.5f) * 0.22f)) / 0.115f) + (_e2681 * 0.17f));
                    let _e2686 = ph;
                    id = floor(_e2686);
                    let _e2689 = ph;
                    let _e2690 = id;
                    f_3 = (_e2689 - _e2690);
                    let _e2693 = p_14;
                    let _e2698 = id;
                    let _e2705 = textureSampleLevel(T_tN, S_tN, ((_e2693.xz / vec2(1.9f)) + (_e2698 * vec2<f32>(0.37f, 0.21f))), 2f);
                    seg = _e2705.x;
                    let _e2710 = fp_2;
                    fw = smoothstep(0.055f, 0.02f, _e2710);
                    let _e2713 = ex;
                    let _e2716 = seg;
                    let _e2718 = ex;
                    let _e2725 = m_4;
                    en = ((_e2713 * smoothstep(0.36f, 0.54f, (_e2716 + (0.1f * _e2718)))) * smoothstep(6.5f, 2.2f, _e2725));
                    let _e2731 = c1_;
                    let _e2732 = c2_;
                    let _e2734 = f_3;
                    lace = smoothstep(0.78f, 0.5f, (min(_e2731, _e2732) + (_e2734 * 0.35f)));
                    let _e2740 = en;
                    let _e2743 = f_3;
                    let _e2747 = f_3;
                    let _e2751 = lace;
                    let _e2755 = f_3;
                    let _e2760 = f_3;
                    let _e2765 = fw;
                    let _e2767 = en;
                    let _e2771 = fw;
                    surf = (((_e2740 * ((smoothstep(0f, 0.05f, _e2743) * smoothstep(0.21f, 0.09f, _e2747)) + (((0.85f * _e2751) * smoothstep(0.02f, 0.12f, _e2755)) * smoothstep(0.85f, 0.2f, _e2760)))) * _e2765) + ((_e2767 * 0.28f) * (1f - _e2771)));
                    let _e2775 = a_9;
                    let _e2777 = fw;
                    let _e2780 = m_4;
                    let _e2783 = ex;
                    let _e2788 = f_3;
                    let _e2793 = f_3;
                    let _e2799 = f_3;
                    a_9 = (_e2775 * (1f + (((_e2777 * smoothstep(9f, 3f, _e2780)) * _e2783) * (((0.16f * smoothstep(0f, 0.08f, _e2788)) * smoothstep(0.4f, 0.08f, _e2793)) - (0.13f * smoothstep(0.8f, 0.98f, _e2799))))));
                    let _e2806 = f_3;
                    let _e2810 = ex;
                    swash = (sin((_e2806 * 6.2832f)) * _e2810);
                    let _e2814 = m_4;
                    let _e2818 = e_5;
                    let _e2821 = ex;
                    let _e2823 = fw;
                    roll = (((smoothstep(3.4f, 1.9f, _e2814) * smoothstep(0.28f, 0.42f, _e2818)) * _e2821) * _e2823);
                    let _e2826 = surf;
                    let _e2827 = roll;
                    let _e2830 = n2_1;
                    let _e2834 = seg;
                    let _e2842 = lace;
                    surf = max(_e2826, ((_e2827 * smoothstep(0.44f, 0.6f, ((_e2830.w * 0.5f) + (_e2834 * 0.5f)))) * (0.35f + (0.65f * _e2842))));
                }
            }
            let _e2847 = a_9;
            let _e2848 = amb;
            let _e2851 = global.uSun;
            let _e2852 = sh;
            let _e2856 = up;
            col = (_e2847 * ((_e2848 * 0.6f) + ((_e2851 * _e2852) * (0.42f + (0.95f * sqrt(_e2856))))));
            let _e2863 = m_4;
            if (_e2863 > 12f) {
                local_9 = 0f;
            } else {
                let _e2869 = c1_;
                let _e2870 = c2_;
                let _e2875 = m_4;
                let _e2880 = m_4;
                let _e2885 = coral;
                local_9 = (((smoothstep(0.66f, 0.2f, min(_e2869, _e2870)) * smoothstep(0.15f, 1.2f, _e2875)) * smoothstep(12f, 2.5f, _e2880)) * (1f - (0.7f * _e2885)));
            }
            let _e2890 = local_9;
            net = _e2890;
            let _e2892 = col;
            let _e2893 = a_9;
            let _e2894 = global.uSun;
            let _e2896 = sh;
            let _e2898 = net;
            col = (_e2892 + ((((_e2893 * _e2894) * _e2896) * _e2898) * 0.8f));
            let _e2903 = col;
            let _e2904 = global.uSun;
            let _e2905 = sh;
            let _e2911 = lin(vec3<f32>(0.1f, 0.72f, 0.62f));
            let _e2913 = rel;
            let _e2917 = rd_6;
            let _e2918 = global.uL;
            let _e2931 = calm;
            let _e2933 = ruf;
            col = (_e2903 + (((((((_e2904 * _e2905) * _e2911) * max(_e2913, 0f)) * pow(max(((dot(_e2917, _e2918) * 0.5f) + 0.5f), 0f), 4f)) * 0.22f) * _e2931) * _e2933));
            let _e2936 = wn;
            let _e2939 = wn;
            n_4 = normalize(vec3<f32>(_e2936.x, 1f, _e2939.y));
            let _e2944 = rd_6;
            let _e2945 = n_4;
            rf = reflect(_e2944, _e2945);
            let _e2949 = rf;
            rf.y = max(abs(_e2949.y), 0.03f);
            let _e2957 = rd_6;
            fr = (0.025f + (0.8f * pow((1f - max(dot(-(_e2957), vec3<f32>(0f, 1f, 0f)), 0f)), 3.6f)));
            let _e2972 = p_14;
            let _e2974 = rf;
            let _e2976 = rf;
            let _e2981 = global.uLift;
            cp = (_e2972.xz + ((_e2974.xz / vec2(_e2976.y)) * (2f + _e2981)));
            let _e2988 = cp;
            let _e2989 = global.uW1_;
            let _e2995 = textureSampleLevel(T_tW, S_tW, ((_e2988 - _e2989) / vec2(38f)), 0f);
            let _e2997 = global.uCover;
            let _e3002 = rf;
            cl_1 = (smoothstep(0.6f, 0.74f, (_e2995.x + _e2997)) * smoothstep(0.05f, 0.16f, _e3002.y));
            let _e3007 = global.uHor;
            let _e3008 = global.uZen;
            let _e3009 = rf;
            let _e3013 = sat((_e3009.y * 1.5f));
            let _e3016 = global.uShade;
            let _e3017 = global.uLit;
            let _e3019 = global.uGlow;
            let _e3023 = cl_1;
            rs = mix(mix(_e3007, _e3008, vec3(_e3013)), mix(_e3016, _e3017, vec3((0.55f * _e3019))), vec3((_e3023 * 0.75f)));
            let _e3029 = col;
            let _e3030 = rs;
            let _e3031 = fr;
            let _e3036 = cs;
            let _e3041 = ruf;
            let _e3042 = sat(_e3041);
            col = mix(_e3029, _e3030, vec3((((_e3031 * 0.62f) * mix(0.6f, 1f, _e3036)) * mix(1.12f, 0.88f, _e3042))));
            let _e3047 = global.uL;
            let _e3049 = global.uL;
            let _e3053 = global.uL;
            let _e3057 = rd_6;
            hv = normalize((normalize(vec3<f32>(_e3047.x, max(_e3049.y, 0.12f), _e3053.z)) - _e3057));
            let _e3061 = hv;
            let _e3063 = hv;
            tl = (_e3061.xz / vec2(_e3063.y));
            let _e3068 = tl;
            let _e3069 = wn;
            let _e3073 = tl;
            let _e3074 = wn;
            let _e3082 = ruf;
            let _e3083 = sat(_e3082);
            cov = exp((-(dot((_e3068 - (_e3069 * 0.5f)), (_e3073 - (_e3074 * 0.5f)))) / mix(0.028f, 0.055f, _e3083)));
            let _e3088 = tl;
            let _e3089 = tl;
            wide = exp((-(dot(_e3088, _e3089)) / 0.16f));
            let _e3096 = cov;
            let _e3099 = wet;
            cov = (_e3096 * (1f - (0.8f * _e3099)));
            let _e3103 = wide;
            let _e3106 = wet;
            wide = (_e3103 * (1f - (0.8f * _e3106)));
            let _e3110 = cov;
            let _e3111 = wide;
            lit = max(_e3110, (_e3111 * 0.5f));
            let _e3118 = global.uNight;
            mg = (1f + (1.7f * _e3118));
            let _e3122 = col;
            let _e3123 = global.uSun;
            let _e3124 = sh;
            let _e3126 = cov;
            let _e3129 = wide;
            let _e3134 = mg;
            col = (_e3122 + (((_e3123 * _e3124) * ((_e3126 * 0.24f) + (_e3129 * 0.07f))) * _e3134));
            let _e3137 = lit;
            let _e3140 = sh;
            if ((_e3137 > 0.02f) && (_e3140 > 0.01f)) {
                {
                    let _e3144 = p_14;
                    let _e3146 = global.uR;
                    let _e3149 = p_14;
                    let _e3151 = global.uR;
                    let _e3154 = global.uR;
                    gq = vec2<f32>(dot(_e3144.xz, _e3146.xz), (dot(_e3149.xz, vec2<f32>(-(_e3151.z), _e3154.x)) * 1.9f));
                    let _e3162 = gq;
                    let _e3166 = global.uT;
                    let _e3173 = gl;
                    let _e3177 = textureSampleLevel(T_tN, S_tN, ((_e3162 / vec2(1.35f)) + (_e3166 * vec2<f32>(0.013f, 0.04f))), max(0f, (_e3173 + 0.2f)));
                    s1_ = abs((_e3177.w - 0.5f));
                    let _e3183 = gq;
                    let _e3191 = global.uT;
                    let _e3198 = gl;
                    let _e3202 = textureSampleLevel(T_tN, S_tN, (((_e3183.yx / vec2(1.02f)) + vec2(0.4f)) - (_e3191 * vec2<f32>(0.032f, 0.019f))), max(0f, (_e3198 + 0.5f)));
                    s2_ = abs((_e3202.w - 0.5f));
                    let _e3210 = lit;
                    let _e3212 = lit;
                    wdt = (0.012f + ((0.1f * _e3210) * _e3212));
                    let _e3216 = col;
                    let _e3217 = global.uSun;
                    let _e3218 = sh;
                    let _e3220 = wdt;
                    let _e3221 = wdt;
                    let _e3224 = s1_;
                    let _e3225 = s2_;
                    let _e3233 = global.uNight;
                    let _e3237 = global.uNight;
                    let _e3239 = lit;
                    let _e3246 = global.uNight;
                    col = (_e3216 + (((((_e3217 * _e3218) * smoothstep(_e3220, (_e3221 * 0.35f), (_e3224 + (_e3225 * 0.8f)))) * smoothstep(mix(0.02f, 0.16f, _e3233), mix(0.22f, 0.5f, _e3237), _e3239)) * 1.05f) * (1f + (0.8f * _e3246))));
                }
            }
            let _e3253 = a0_1;
            let _e3257 = b0_;
            let _e3266 = b0_;
            let _e3269 = n1_1;
            let _e3278 = gust_1;
            let _e3283 = m_4;
            let _e3286 = far;
            let _e3290 = n2_1;
            cap = (((((smoothstep(0.022f, 0.008f, abs(((_e3253 - 0.5f) + ((0.62f - _e3257) * 0.16f)))) * smoothstep(0.715f, 0.76f, ((_e3266 * 0.55f) + (_e3269.w * 0.45f)))) * smoothstep(0.45f, 0.95f, _e3278)) * smoothstep(8f, 40f, _e3283)) * _e3286) * smoothstep(0.5f, 0.62f, _e3290.x));
            let _e3295 = wet;
            if (_e3295 > 0.01f) {
                let _e3298 = col;
                let _e3299 = amb;
                let _e3302 = global.uSun;
                let _e3303 = sh;
                let _e3308 = wet;
                let _e3313 = p_14;
                let _e3318 = global.uT;
                let _e3325 = fp_2;
                let _e3332 = textureSampleLevel(T_tN, S_tN, ((_e3313.xz / vec2(0.34f)) + (_e3318 * vec2<f32>(0.05f, -0.035f))), max(0f, (log2((_e3325 * 1506f)) - 0.4f)));
                col = mix(_e3298, ((_e3299 * 0.72f) + ((_e3302 * _e3303) * 0.42f)), vec3((_e3308 * (0.12f + (0.3f * smoothstep(0.44f, 0.66f, _e3332.w))))));
            }
            let _e3340 = surf;
            let _e3343 = m_4;
            let _e3344 = n2_1;
            let _e3352 = swash;
            foam = max(_e3340, smoothstep(1.15f, 0.55f, ((_e3343 + ((_e3344.x - 0.5f) * 1.1f)) - (0.45f * _e3352))));
            let _e3358 = col;
            let _e3359 = amb;
            let _e3362 = global.uSun;
            let _e3363 = sh;
            let _e3368 = cap;
            let _e3371 = foam;
            let _e3375 = sat(((_e3368 * 0.85f) + (_e3371 * 0.94f)));
            col = mix(_e3358, ((_e3359 * 0.75f) + ((_e3362 * _e3363) * 0.85f)), vec3(_e3375));
            let _e3378 = global.uLamp;
            let _e3381 = p_14;
            let _e3387 = textureSampleLevel(T_tL, S_tL, (_e3381.xz / vec2(56f)), 5f);
            if ((_e3378 > 0.01f) && (_e3387.x > 0.002f)) {
                {
                    let _e3392 = rd_6;
                    v_6 = normalize(_e3392.xz);
                    let _e3396 = v_6;
                    let _e3399 = v_6;
                    sd2_ = vec2<f32>(-(_e3396.y), _e3399.x);
                    loop {
                        let _e3409 = i_10;
                        if !((_e3409 < 8i)) {
                            break;
                        }
                        {
                            let _e3416 = g_5;
                            let _e3417 = p_14;
                            let _e3419 = v_6;
                            let _e3420 = s_6;
                            let _e3423 = sd2_;
                            let _e3424 = wn;
                            let _e3427 = s_6;
                            let _e3436 = i_10;
                            let _e3441 = textureSampleLevel(T_tL, S_tL, (((_e3417.xz + (_e3419 * _e3420)) + (((_e3423 * _e3424.x) * _e3427) * 0.9f)) / vec2(56f)), (0.4f + (f32(_e3436) * 0.22f)));
                            let _e3443 = s_6;
                            g_5 = (_e3416 + (_e3441.x * exp((-(_e3443) * 5.2f))));
                            let _e3450 = s_6;
                            s_6 = (_e3450 * 1.55f);
                        }
                        continuing {
                            let _e3413 = i_10;
                            i_10 = (_e3413 + 1i);
                        }
                    }
                    let _e3455 = p_14;
                    let _e3457 = sd2_;
                    let _e3461 = p_14;
                    let _e3463 = v_6;
                    let _e3468 = global.uT;
                    let _e3475 = fp_2;
                    let _e3480 = textureSampleLevel(T_tN, S_tN, (vec2<f32>((dot(_e3455.xz, _e3457) / 0.9f), (dot(_e3461.xz, _e3463) / 0.34f)) + (_e3468 * vec2<f32>(0.004f, 0.03f))), max(0f, log2((_e3475 * 1500f))));
                    let _e3483 = g_5;
                    br = smoothstep(0.4f, 0.62f, (_e3480.w + (0.1f * _e3483)));
                    let _e3488 = col;
                    let _e3489 = global.uLamp;
                    let _e3496 = g_5;
                    let _e3505 = br;
                    let _e3511 = m_4;
                    col = (_e3488 + ((((_e3489 * vec3<f32>(1.35f, 0.6f, 0.19f)) * (1f - exp((-(_e3496) * 0.4f)))) * (0.03f + (0.97f * _e3505))) * smoothstep(0f, 1.5f, _e3511)));
                }
            }
            let _e3515 = global.uNight;
            if (_e3515 > 0.01f) {
                let _e3518 = col;
                let _e3519 = global.uNight;
                let _e3527 = p_14;
                let _e3536 = textureSampleLevel(T_tN, S_tN, ((_e3527.xz / vec2(13f)) + vec2(0.7f)), 1f);
                let _e3540 = surf;
                let _e3543 = foam;
                let _e3549 = n2_1;
                let _e3554 = m_4;
                col = (_e3518 + (((_e3519 * vec3<f32>(0.05f, 0.62f, 0.8f)) * smoothstep(0.48f, 0.62f, _e3536.x)) * (((_e3540 * 0.62f) + (_e3543 * 0.1f)) + ((smoothstep(0.7f, 0.86f, _e3549.y) * smoothstep(8f, 1f, _e3554)) * 0.1f))));
            }
        }
    }
    let _e3562 = col;
    let _e3563 = t_2;
    let _e3564 = rd_6;
    let _e3565 = aerial(_e3562, _e3563, _e3564);
    let _e3566 = land;
    if _e3566 {
        let _e3567 = t_2;
        local_10 = _e3567;
    } else {
        let _e3568 = t_2;
        local_10 = -(_e3568);
    }
    let _e3571 = local_10;
    o = vec4<f32>(_e3565.x, _e3565.y, _e3565.z, _e3571);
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

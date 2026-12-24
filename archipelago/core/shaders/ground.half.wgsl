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
var<private> gl_FragCoord_1_: vec4<f32>;
var<private> gl_FragDepth: f32;

fn sat(x: f32) -> f32 {
    var x_1_: f32;

    x_1_ = x;
    let _e2_ = x_1_;
    return clamp(_e2_, 0f, 1f);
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
    let _e16_ = s_1_;
    let _e18_ = i_1_;
    let _e20_ = global.uSq[_e18_];
    let _e24_ = u_1_;
    let _e26_ = u_1_;
    if (length(_e16_) > (_e20_.z * (2.05f + ((0.27f * _e24_) * _e26_)))) {
        return vec3<f32>(0f, 0f, 9f);
    }
    let _e35_ = global.uT;
    let _e36_ = u_1_;
    tau = (_e35_ - (_e36_ * 11f));
    let _e41_ = i_1_;
    let _e43_ = global.uSr[_e41_];
    sd = _e43_.w;
    let _e46_ = s_1_;
    let _e50_ = sd;
    let _e56_ = textureSampleLevel(T_tN, S_tN, ((_e46_ / vec2(5.3f)) + vec2((_e50_ * 0.37f))), 2f);
    g = _e56_;
    let _e58_ = s_1_;
    let _e59_ = g;
    let _e64_ = u_1_;
    s_1_ = (_e58_ + (((_e59_.xw - vec2(0.5f)) * _e64_) * vec2<f32>(1.1f, 0.8f)));
    let _e71_ = s_1_;
    let _e75_ = tau;
    let _e81_ = sd;
    let _e84_ = lo_1_;
    let _e85_ = textureSampleLevel(T_tN, S_tN, (((_e71_ + (vec2<f32>(0.023f, -0.012f) * _e75_)) / vec2(2.9f)) + vec2(_e81_)), _e84_);
    n = _e85_;
    let _e87_ = s_1_;
    let _e94_ = tau;
    let _e97_ = sd;
    let _e103_ = textureSampleLevel(T_tN, S_tN, (((_e87_ / vec2(3.7f)) - (vec2<f32>(0.006f, 0.009f) * _e94_)) + vec2((_e97_ * 0.5f))), 1f);
    b = _e103_.x;
    let _e106_ = s_1_;
    let _e108_ = i_1_;
    let _e110_ = global.uSq[_e108_];
    let _e114_ = u_1_;
    let _e116_ = u_1_;
    rr = (length(_e106_) / (_e110_.z * (1.1f + ((0.18f * _e114_) * _e116_))));
    let _e124_ = rr;
    rim = smoothstep(0.05f, 0.8f, _e124_);
    let _e129_ = rr;
    let _e130_ = n;
    let _e136_ = b;
    let _e142_ = rim;
    let _e148_ = rr;
    e = (smoothstep(1.42f, 0.45f, (_e129_ + ((((_e130_.x - 0.5f) * 2.2f) + ((_e136_ - 0.5f) * 2.6f)) * _e142_))) * smoothstep(1.5f, 0.88f, _e148_));
    let _e152_ = e;
    let _e158_ = n;
    let _e162_ = n;
    let _e167_ = b;
    let _e173_ = rim;
    let _e182_ = u_1_;
    let _e188_ = n;
    let _e191_ = rr;
    return vec3<f32>((_e152_ * mix(0.85f, (0.42f + (0.85f * smoothstep(0.43f, 0.6f, ((((_e158_.x * 0.5f) + (_e162_.w * 0.12f)) + (_e167_ * 0.38f)) + (0.07f * (1f - _e173_)))))), smoothstep(0f, 0.45f, _e182_))), smoothstep(0.4f, 0.62f, _e188_.w), _e191_);
}

fn lean(i_2_: i32, u_2_: f32) -> vec2<f32> {
    var i_3_: i32;
    var u_3_: f32;

    i_3_ = i_2_;
    u_3_ = u_2_;
    let _e7_ = i_3_;
    let _e9_ = global.uSl[_e7_];
    let _e12_ = u_3_;
    let _e16_1 = u_3_;
    return (((_e9_.xy * CB) * _e12_) * (0.45f + (0.55f * _e16_1)));
}

fn rainAt(p: vec2<f32>) -> f32 {
    var p_1_: vec2<f32>;
    var w: f32 = 0f;
    var i_4_: i32 = 0i;
    var s_2_: vec2<f32>;

    p_1_ = p;
    loop {
        let _e8_ = i_4_;
        if !((_e8_ < 5i)) {
            break;
        }
        let _e15_ = i_4_;
        let _e17_ = global.uSq[_e15_];
        if (_e17_.w > 0.01f) {
            {
                let _e21_ = p_1_;
                let _e22_ = i_4_;
                let _e24_1 = global.uSq[_e22_];
                let _e27_ = i_4_;
                let _e27 = lean(_e27_, 1f);
                s_2_ = ((_e21_ - _e24_1.xy) + _e27);
                let _e32_ = s_2_;
                let _e33_ = s_2_;
                let _e35_1 = i_4_;
                let _e37_ = global.uSq[_e35_1];
                let _e39_ = i_4_;
                let _e41_1 = global.uSq[_e39_];
                if (dot(_e32_, _e33_) < ((_e37_.z * _e41_1.z) * 3.7f)) {
                    let _e47_ = w;
                    let _e48_ = i_4_;
                    let _e50_1 = global.uSq[_e48_];
                    let _e52_ = i_4_;
                    let _e53_ = s_2_;
                    let _e60 = shafts(_e52_, _e53_, 1f, 1f);
                    let _e62 = sat(_e60.x);
                    w = max(_e47_, (_e50_1.w * _e62));
                }
            }
        }
        continuing {
            let _e12_1 = i_4_;
            i_4_ = (_e12_1 + 1i);
        }
    }
    let _e61_ = w;
    return _e61_;
}

fn flashAt(p_2_: vec3<f32>) -> vec3<f32> {
    var p_3_: vec3<f32>;
    var c: vec3<f32> = vec3(0f);
    var i_5_: i32 = 0i;
    var e_1_: vec3<f32>;

    p_3_ = p_2_;
    loop {
        let _e13_ = i_5_;
        if !((_e13_ < 5i)) {
            break;
        }
        let _e20_1 = i_5_;
        let _e22_1 = global.uSr[_e20_1];
        if (_e22_1.z > 0.004f) {
            {
                let _e26_1 = p_3_;
                let _e27_1 = i_5_;
                let _e29_ = global.uSq[_e27_1];
                let _e31_ = i_5_;
                let _e33_1 = global.uSl[_e31_];
                let _e37_1 = i_5_;
                let _e39_1 = global.uSq[_e37_1];
                let _e41_2 = i_5_;
                let _e43_1 = global.uSl[_e41_2];
                e_1_ = (_e26_1 - vec3<f32>((_e29_.x + _e33_1.z), 1.8f, (_e39_1.y + _e43_1.w)));
                let _e49_ = c;
                let _e50_2 = i_5_;
                let _e52_1 = global.uSr[_e50_2];
                let _e59_1 = e_1_;
                let _e60_ = e_1_;
                let _e63_ = i_5_;
                let _e65_ = global.uSr[_e63_];
                let _e67_ = i_5_;
                let _e69_ = global.uSr[_e67_];
                c = (_e49_ + ((_e52_1.z * vec3<f32>(0.42f, 0.56f, 1.2f)) * exp((-(dot(_e59_1, _e60_)) / ((_e65_.x * _e69_.x) * 0.42f)))));
            }
        }
        continuing {
            let _e17_1 = i_5_;
            i_5_ = (_e17_1 + 1i);
        }
    }
    let _e78_ = c;
    return _e78_;
}

fn ray(uv: vec2<f32>) -> vec3<f32> {
    var uv_1_: vec2<f32>;
    var n_1_: vec2<f32>;

    uv_1_ = uv;
    let _e10_ = uv_1_;
    let _e16_2 = global.uTan;
    n_1_ = (((_e10_ * 2f) - vec2(1f)) * _e16_2);
    let _e19_ = global.uF;
    let _e20_2 = n_1_;
    let _e22_2 = global.uR;
    let _e25_ = n_1_;
    let _e27_2 = global.uU;
    return normalize(((_e19_ + (_e20_2.x * _e22_2)) + (_e25_.y * _e27_2)));
}

fn zwin(z: f32) -> f32 {
    var z_1_: f32;

    z_1_ = z;
    let _e6_ = z_1_;
    return ((0.5f * (ZA + (ZB / max(_e6_, ZN)))) + 0.5f);
}

fn cloudSh(p_4_: vec3<f32>) -> f32 {
    var p_5_: vec3<f32>;
    var q: vec2<f32>;
    var u_4_: vec2<f32>;
    var e_2_: vec2<f16>;

    p_5_ = p_4_;
    let _e19 = p_5_;
    let _e21 = global.uL;
    let _e23 = global.uL;
    let _e24 = p_5_;
    q = (_e19.xz - ((_e21.xz / vec2(max(_e23.y, 0.2f))) * _e24.y));
    let _e34 = q;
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

fn rotS(v: vec3<f32>) -> vec3<f32> {
    var v_1_: vec3<f32>;
    var P: vec3<f32> = vec3<f32>(0f, 0.2425f, 0.9701f);
    var c_1_: f32;
    var s_3_: f32;

    v_1_ = v;
    let _e9_1 = global.uSid;
    c_1_ = cos(_e9_1);
    let _e12_2 = global.uSid;
    s_3_ = sin(_e12_2);
    let _e15_1 = v_1_;
    let _e16_3 = c_1_;
    let _e18_1 = P;
    let _e19_1 = v_1_;
    let _e21_1 = s_3_;
    let _e24_2 = P;
    let _e25_1 = P;
    let _e26_2 = v_1_;
    let _e30_ = c_1_;
    return (((_e15_1 * _e16_3) - (cross(_e18_1, _e19_1) * _e21_1)) + ((_e24_2 * dot(_e25_1, _e26_2)) * (1f - _e30_)));
}

fn galaxy(d: vec3<f32>) -> vec3<f32> {
    var d_1_: vec3<f32>;
    var G: vec3<f32> = vec3<f32>(0.7071102f, -0.16900244f, -0.68661f);
    var C: vec3<f32>;
    var E: vec3<f32>;
    var b_1_: f32;
    var l: f32;
    var heart: f32;
    var q_1_: vec2<f32>;
    var n1_: f32;
    var n2_: f32;
    var n3_: f32;
    var bb: f32;
    var w_1_: f32;
    var band: f32;
    var glow: f32;
    var lane: f32;
    var dust: f32;

    d_1_ = d;
    let _e10_1 = G;
    let _e11_ = G;
    C = normalize((MC - (_e10_1 * dot(MC, _e11_))));
    let _e17_2 = G;
    let _e18_2 = C;
    E = cross(_e17_2, _e18_2);
    let _e21_2 = d_1_;
    let _e22_3 = G;
    b_1_ = asin(clamp(dot(_e21_2, _e22_3), -1f, 1f));
    let _e29_1 = d_1_;
    let _e30_1 = E;
    let _e32_1 = d_1_;
    let _e33_2 = C;
    l = atan2(dot(_e29_1, _e30_1), dot(_e32_1, _e33_2));
    let _e37_2 = l;
    let _e39_2 = l;
    heart = exp(((-(_e37_2) * _e39_2) * 1.3f));
    let _e45_ = l;
    let _e48_1 = b_1_;
    q_1_ = vec2<f32>((_e45_ / 6.28318f), (_e48_1 * 0.32f));
    let _e53_1 = q_1_;
    let _e57_ = textureSampleLevel(T_tN, S_tN, (_e53_1 * 2f), 0f);
    n1_ = _e57_.x;
    let _e60_1 = q_1_;
    let _e69_1 = textureSampleLevel(T_tN, S_tN, ((_e60_1 * vec2<f32>(5f, 5f)) + vec2(0.3f)), 0f);
    n2_ = _e69_1.x;
    let _e72_ = q_1_;
    let _e81_1 = textureSampleLevel(T_tN, S_tN, ((_e72_ * vec2<f32>(9f, 9f)) + vec2(0.6f)), 0f);
    n3_ = _e81_1.w;
    let _e84_1 = b_1_;
    let _e85_1 = n1_;
    bb = (_e84_1 + ((_e85_1 - 0.5f) * 0.16f));
    let _e94_1 = heart;
    w_1_ = mix(0.105f, 0.2f, _e94_1);
    let _e97_1 = bb;
    let _e99_ = bb;
    let _e101_ = w_1_;
    let _e102_ = w_1_;
    band = exp(((-(_e97_1) * _e99_) / (_e101_ * _e102_)));
    let _e107_ = band;
    let _e110_1 = heart;
    let _e116_1 = n2_;
    let _e120_ = n3_;
    glow = ((_e107_ * (0.5f + (1.15f * _e110_1))) * ((0.25f + (1.25f * _e116_1)) + (0.7f * (_e120_ - 0.5f))));
    let _e127_ = bb;
    let _e130_1 = n2_;
    let _e136_1 = n3_;
    lane = abs((((_e127_ + 0.012f) + ((_e130_1 - 0.5f) * 0.17f)) + ((_e136_1 - 0.5f) * 0.05f)));
    let _e147_ = lane;
    let _e152_1 = n1_;
    let _e156_ = q_1_;
    let _e163_ = textureSampleLevel(T_tN, S_tN, ((_e156_ * 3f) + vec2(0.8f)), 0f);
    let _e168_ = heart;
    let _e176_ = n2_;
    let _e179_ = band;
    dust = (((0.85f * smoothstep(0.065f, 0f, _e147_)) * smoothstep(0.43f, 0.6f, (((_e152_1 * 0.5f) + (0.5f * _e163_.x)) + (0.1f * _e168_)))) + ((0.55f * smoothstep(0.56f, 0.7f, _e176_)) * _e179_));
    let _e183_ = glow;
    let _e186_ = dust;
    let _e192 = sat(_e186_);
    let _e191_1 = heart;
    let _e192_ = band;
    let _e194_ = band;
    return vec3<f32>((_e183_ * (1f - (0.82f * _e192))), (_e191_1 * _e192_), _e194_);
}

fn ch4_(p_6_: vec2<f32>) -> vec4<f32> {
    var p_7_: vec2<f32>;
    var q_2_: vec4<f32>;

    p_7_ = p_6_;
    let _e2_1 = p_7_;
    q_2_ = fract((vec4<f32>(_e2_1.xyxy) * vec4<f32>(0.1031f, 0.103f, 0.0973f, 0.1099f)));
    let _e13_1 = q_2_;
    let _e14_ = q_2_;
    let _e15_2 = q_2_;
    q_2_ = (_e13_1 + vec4(dot(_e14_, (_e15_2.wzxy + vec4(33.33f)))));
    let _e23_ = q_2_;
    let _e25_2 = q_2_;
    let _e28_ = q_2_;
    return fract(((_e23_.xxyz + _e25_2.yzzw) * _e28_.zywx));
}

fn cirrus(rd: vec3<f32>) -> vec2<f32> {
    var rd_1_: vec3<f32>;
    var C_1_: f32 = 15f;
    var d_2_: f32;
    var fp: f32;
    var A: f16 = 0h;
    var B: f16 = 0h;
    var q_3_: vec2<f32>;
    var bend: vec2<f32>;
    var i0_: vec2<f32>;
    var qq: vec2<f32>;
    var k: i32 = 0i;
    var c_2_: vec2<f32>;
    var h: vec4<f32>;
    var g_1_: vec4<f32>;
    var T: f32;
    var n_2_: f32;
    var life: f16;
    var an: f32;
    var len: f32;
    var wid: f32;
    var e_3_: vec2<f32>;
    var x_2_: vec2<f32>;
    var u_5_: f32;
    var local: f32;
    var sg: f32;
    var f: f16;
    var sd_1_: vec2<f32>;
    var lo_2_: f32;
    var a: f32;
    var dr: f32;
    var v_2_: f32;
    var L: f16;
    var f1_: f16;
    var f2_: f16;
    var f3_: f16;
    var hd: f16;
    var st: f16;
    var body: f16;
    var v_3_: f32;
    var R: f16;
    var S: f16;
    var a0_: f32;
    var hl: f32;
    var f1_1_: f32;
    var f2_1_: f32;
    var f3_1_: f32;
    var x2_: f32;
    var st_1_: f16;
    var body_1_: f16;
    var v_4_: f32;
    var rr_1_: f32;
    var w_2_: f32;

    rd_1_ = rd;
    let _e319 = rd_1_;
    if (_e319.y < 0.02f) {
        return vec2(0f);
    }
    let _e324 = global.uCam;
    let _e325 = rd_1_;
    d_2_ = ((11f - _e324.y) / (_e325.y + 0.015f));
    let _e331 = d_2_;
    let _e333 = global.uTan;
    let _e335 = global.uRes;
    let _e336 = rd_1_;
    fp = ((((_e331 * _e333.y) * 2f) / _e335.y) / sqrt((_e336.y + 0.05f)));
    let _e347 = global.uCam;
    let _e348 = rd_1_;
    let _e349 = d_2_;
    let _e351 = global.uT;
    q_3_ = ((_e347.xz + (_e348.xz * _e349)) - (_e351 * vec2<f32>(0.105f, 0.036f)));
    let _e359 = q_3_;
    let _e361 = global.uT;
    let _e362 = q_3_;
    let _e364 = global.uT;
    let _e365 = q_3_;
    let _e366 = q_3_;
    let _e368 = global.uT;
    bend = vec2<f32>((0.9f * sin(((_e359.y / 3.9f) + (_e361 * 0.006f)))), ((1f * sin((((_e362.x / 4.3f) - (_e364 * 0.007f)) + 1.7f))) + (0.26f * sin((((_e365.x / 1.7f) + (_e366.y / 2.3f)) + (_e368 * 0.011f))))));
    let _e393 = q_3_;
    let _e394 = C_1_;
    i0_ = floor((_e393 / vec2(_e394)));
    let _e398 = q_3_;
    let _e399 = bend;
    qq = (_e398 + _e399);
    loop {
        let _e401 = k;
        if !((_e401 < 9i)) {
            break;
        }
        {
            let _e404 = i0_;
            let _e405 = k;
            let _e406 = k;
            c_2_ = (_e404 + vec2<f32>(f32(((_e405 % 3i) - 1i)), f32(((_e406 / 3i) - 1i))));
            let _e415 = c_2_;
            let _e90 = ch4_((_e415 + vec2(413f)));
            h = _e90;
            let _e418 = c_2_;
            let _e92 = ch4_((_e418.yx + vec2(877f)));
            g_1_ = _e92;
            let _e423 = global.uT;
            let _e424 = g_1_;
            let _e425 = h;
            T = ((_e423 / mix(70f, 130f, _e424.w)) + (_e425.x * 7f));
            let _e432 = T;
            n_2_ = floor(_e432);
            let _e434 = T;
            let _e435 = T;
            life = f16((smoothstep(0f, 0.25f, fract(_e434)) * smoothstep(1f, 0.7f, fract(_e435))));
            let _e442 = h;
            let _e443 = n_2_;
            h = fract((_e442 + (_e443 * vec4<f32>(0.618f, 0.754f, 0.569f, 0.327f))));
            let _e448 = life;
            let _e450 = global.uCover;
            let _e451 = c_2_;
            let _e452 = n_2_;
            let _e460 = textureSampleLevel(T_tN, S_tN, (((_e451 / vec2(19f)) + vec2(0.31f)) + vec2((_e452 * 0.013f))), 3f);
            let _e461 = h;
            life = f16((f32(_e448) * smoothstep(0f, 0.1f, (((0.59f + (_e450 * 0.6f)) + (1.1f * smoothstep(0.42f, 0.6f, _e460.x))) - _e461.x))));
            let _e474 = life;
            if (_e474 < 0.010002136h) {
                continue;
            }
            let _e476 = g_1_;
            an = (0.36f + ((_e476.x - 0.5f) * 0.75f));
            let _e481 = g_1_;
            len = mix(5f, 13.5f, _e481.y);
            let _e484 = h;
            wid = mix(2.2f, 5.8f, _e484.w);
            let _e487 = qq;
            let _e488 = c_2_;
            let _e489 = h;
            let _e490 = C_1_;
            e_3_ = (_e487 - (((_e488 + vec2(0.5f)) + (0.38f * ((_e489.yz * 2f) - vec2(1f)))) * _e490));
            let _e501 = an;
            let _e502 = an;
            x_2_ = vec2<f32>(cos(_e501), sin(_e502));
            let _e506 = e_3_;
            let _e507 = x_2_;
            let _e508 = e_3_;
            let _e509 = x_2_;
            let _e510 = x_2_;
            e_3_ = vec2<f32>(dot(_e506, _e507), dot(_e508, vec2<f32>(-(_e509.y), _e510.x)));
            let _e518 = e_3_;
            let _e519 = len;
            u_5_ = (_e518.x / _e519);
            let _e522 = g_1_;
            if (_e522.z < 0.5f) {
                local = -1f;
            } else {
                local = 1f;
            }
            let _e525 = local;
            sg = _e525;
            f = 0h;
            let _e526 = u_5_;
            if (abs(_e526) > 1f) {
                continue;
            }
            let _e529 = h;
            let _e530 = n_2_;
            sd_1_ = ((_e529.yz * vec2<f32>(3.1f, 5.7f)) + vec2((_e530 * 0.37f)));
            let _e537 = fp;
            let _e538 = wid;
            lo_2_ = (log2((_e537 / _e538)) + 5.4f);
            let _e542 = u_5_;
            a = ((_e542 + 1f) * 0.5f);
            let _e545 = a;
            let _e546 = sd_1_;
            let _e547 = e_3_;
            let _e548 = wid;
            let _e549 = sd_1_;
            let _e551 = global.uT;
            let _e563 = textureSampleLevel(T_tN, S_tN, vec2<f32>(((_e545 * 0.17f) + _e546.y), ((((_e547.y / _e548) * 0.05f) + _e549.x) - (_e551 * 0.0007f))), 1.5f);
            dr = (_e563.x - 0.5f);
            let _e566 = g_1_;
            if ((_e566.z * 7f) < 4.2f) {
                {
                    let _e570 = e_3_;
                    let _e571 = wid;
                    let _e572 = sg;
                    let _e573 = a;
                    let _e574 = a;
                    let _e575 = dr;
                    let _e576 = a;
                    let _e577 = a;
                    v_2_ = ((((_e570.y / _e571) - (((_e572 * 0.9f) * _e573) * _e574)) + ((_e575 * 0.45f) * _e576)) / mix(0.26f, 1f, sqrt(_e577)));
                    let _e590 = v_2_;
                    if (abs(_e590) > 1f) {
                        continue;
                    }
                    let _e593 = sd_1_;
                    let _e594 = v_2_;
                    let _e595 = sd_1_;
                    let _e601 = textureSampleLevel(T_tN, S_tN, vec2<f32>(_e593.x, ((_e594 * 0.11f) + _e595.y)), 0f);
                    let _e602 = v_2_;
                    let _e603 = v_2_;
                    L = f16((0.36f + ((0.9f * smoothstep(0.34f, 0.66f, _e601.x)) * (1f - ((0.55f * _e602) * _e603)))));
                    let _e613 = a;
                    let _e615 = global.uT;
                    let _e616 = sd_1_;
                    let _e617 = v_2_;
                    let _e618 = sd_1_;
                    let _e619 = lo_2_;
                    let _e631 = textureSampleLevel(T_tN, S_tN, vec2<f32>((((_e613 * 0.1f) - (_e615 * 0.0011f)) + _e616.x), ((_e617 * 0.21f) + _e618.y)), max(0f, (_e619 + 0.5f)));
                    f1_ = vec4<f16>(_e631).w;
                    let _e634 = a;
                    let _e636 = global.uT;
                    let _e637 = sd_1_;
                    let _e638 = v_2_;
                    let _e639 = sd_1_;
                    let _e640 = lo_2_;
                    let _e652 = textureSampleLevel(T_tN, S_tN, vec2<f32>((((_e634 * 0.2f) - (_e636 * 0.0021f)) + _e637.y), ((_e638 * 0.66f) + _e639.x)), max(0f, (_e640 + 2.2f)));
                    f2_ = vec4<f16>(_e652).w;
                    let _e655 = a;
                    let _e657 = global.uT;
                    let _e658 = sd_1_;
                    let _e659 = v_2_;
                    let _e660 = sd_1_;
                    let _e661 = lo_2_;
                    let _e673 = textureSampleLevel(T_tN, S_tN, vec2<f32>((((_e655 * 0.42f) - (_e657 * 0.003f)) + _e658.x), ((_e659 * 1.7f) + _e660.y)), max(0f, (_e661 + 3.4f)));
                    f3_ = vec4<f16>(_e673).w;
                    let _e676 = a;
                    hd = f16(exp((-(_e676) * 3.4f)));
                    let _e681 = f1_;
                    let _e682 = f2_;
                    let _e683 = f3_;
                    st = smoothstep(0.27001953h, 0.7402344h, (((_e681 * 0.4399414h) + (_e682 * 0.3798828h)) + (_e683 * 0.18005371h)));
                    let _e690 = L;
                    let _e691 = L;
                    let _e692 = a;
                    let _e693 = v_2_;
                    let _e694 = a;
                    let _e695 = f1_;
                    let _e696 = hd;
                    body = f16((((smoothstep(f32(_e690), f32((_e691 * 0.049987793h)), _e692) * smoothstep(1f, 0.15f, abs(_e693))) * smoothstep(0f, 0.13f, (_e694 + f32(((_e695 - 0.5h) * 0.19995117h))))) * f32((0.5h + (0.6201172h * _e696)))));
                    let _e715 = body;
                    let _e716 = st;
                    let _e717 = st;
                    let _e718 = body;
                    let _e719 = body;
                    f = ((smoothstep(0h, 1.1503906h, ((_e715 * 1.6201172h) - ((1h - _e716) * 1.0195313h))) * (0.35009766h + (0.64990234h * _e717))) + ((0.17004395h * _e718) * _e719));
                }
            } else {
                let _e731 = g_1_;
                if ((_e731.z * 7f) < 6f) {
                    {
                        let _e735 = e_3_;
                        let _e736 = wid;
                        let _e737 = sg;
                        let _e738 = u_5_;
                        let _e739 = u_5_;
                        let _e740 = dr;
                        v_3_ = (((_e735.y / _e736) - (((_e737 * 0.45f) * _e738) * _e739)) + (_e740 * 0.7f));
                        let _e749 = v_3_;
                        if (abs(_e749) > 1f) {
                            continue;
                        }
                        let _e752 = sd_1_;
                        let _e753 = v_3_;
                        let _e754 = sd_1_;
                        let _e760 = textureSampleLevel(T_tN, S_tN, vec2<f32>(_e752.y, ((_e753 * 0.13f) + _e754.x)), 0f);
                        R = vec4<f16>(_e760).x;
                        let _e763 = sd_1_;
                        let _e764 = v_3_;
                        let _e765 = sd_1_;
                        let _e772 = textureSampleLevel(T_tN, S_tN, vec2<f32>((_e763.x + 0.5f), ((_e764 * 0.1f) + _e765.y)), 0f);
                        S = vec4<f16>(_e772).x;
                        let _e775 = S;
                        a0_ = f32((((0.5h - _e775) * 1.5996094h) + 0.25h));
                        let _e780 = R;
                        hl = f32((0.3400879h + (1h * smoothstep(0.39990234h, 0.6401367h, _e780))));
                        let _e785 = a;
                        let _e787 = global.uT;
                        let _e788 = sd_1_;
                        let _e789 = v_3_;
                        let _e790 = sd_1_;
                        let _e791 = lo_2_;
                        let _e803 = textureSampleLevel(T_tN, S_tN, vec2<f32>((((_e785 * 0.12f) - (_e787 * 0.0015f)) + _e788.x), ((_e789 * 0.13f) + _e790.y)), max(0f, (_e791 + 0.6f)));
                        f1_1_ = _e803.w;
                        let _e805 = a;
                        let _e807 = global.uT;
                        let _e808 = sd_1_;
                        let _e809 = v_3_;
                        let _e810 = sd_1_;
                        let _e811 = lo_2_;
                        let _e823 = textureSampleLevel(T_tN, S_tN, vec2<f32>((((_e805 * 0.26f) - (_e807 * 0.0026f)) + _e808.y), ((_e809 * 0.4f) + _e810.x)), max(0f, (_e811 + 1.8f)));
                        f2_1_ = _e823.w;
                        let _e825 = a;
                        let _e827 = global.uT;
                        let _e828 = sd_1_;
                        let _e829 = v_3_;
                        let _e830 = sd_1_;
                        let _e831 = lo_2_;
                        let _e843 = textureSampleLevel(T_tN, S_tN, vec2<f32>((((_e825 * 0.45f) - (_e827 * 0.003f)) + _e828.x), ((_e829 * 1.1f) + _e830.y)), max(0f, (_e831 + 2.9f)));
                        f3_1_ = _e843.w;
                        let _e845 = u_5_;
                        let _e846 = a0_;
                        let _e847 = hl;
                        x2_ = (abs(((_e845 - _e846) + 0.25f)) / _e847);
                        let _e852 = f1_1_;
                        let _e853 = f2_1_;
                        let _e854 = f3_1_;
                        st_1_ = f16(smoothstep(0.27f, 0.74f, (((_e852 * 0.44f) + (_e853 * 0.38f)) + (_e854 * 0.18f))));
                        let _e862 = x2_;
                        let _e863 = v_3_;
                        let _e864 = u_5_;
                        body_1_ = f16(((smoothstep(1f, 0f, _e862) * smoothstep(1f, 0.25f, abs(_e863))) * smoothstep(1f, 0.7f, abs(_e864))));
                        let _e873 = body_1_;
                        let _e874 = st_1_;
                        let _e875 = st_1_;
                        let _e876 = body_1_;
                        let _e877 = body_1_;
                        f = ((smoothstep(0h, 1.0996094h, ((_e873 * 1.5h) - ((1h - _e874) * 0.97998047h))) * (0.35009766h + (0.64990234h * _e875))) + ((0.14001465h * _e876) * _e877));
                    }
                } else {
                    {
                        let _e889 = e_3_;
                        let _e890 = wid;
                        v_4_ = (_e889.y / (_e890 * 1.3f));
                        let _e894 = u_5_;
                        let _e895 = u_5_;
                        let _e896 = v_4_;
                        let _e897 = v_4_;
                        let _e898 = e_3_;
                        let _e899 = sd_1_;
                        let _e903 = textureSampleLevel(T_tN, S_tN, ((_e898 / vec2(9f)) + _e899), 1f);
                        rr_1_ = (((_e894 * _e895) + (_e896 * _e897)) + ((_e903.x - 0.5f) * 2.2f));
                        let _e911 = e_3_;
                        let _e912 = e_3_;
                        let _e913 = e_3_;
                        let _e914 = sd_1_;
                        let _e919 = textureSampleLevel(T_tN, S_tN, ((_e913 / vec2(14f)) + _e914.yx), 1.5f);
                        w_2_ = (((_e911.x * 9.5f) + (_e912.y * 1.7f)) + ((_e919.x - 0.5f) * 18f));
                        let _e929 = rr_1_;
                        let _e930 = w_2_;
                        let _e931 = e_3_;
                        let _e932 = sd_1_;
                        let _e933 = fp;
                        let _e940 = textureSampleLevel(T_tN, S_tN, ((_e931 / vec2(6f)) + _e932), max(0f, log2((_e933 * 85f))));
                        let _e941 = fp;
                        f = f16((smoothstep(1f, 0f, _e929) * mix(0.26f, (0.13f + ((0.3f * smoothstep(-0.9f, 0.9f, sin(_e930))) * (0.5f + (_e940.y * 0.7f)))), smoothstep(0.45f, 0.12f, _e941))));
                    }
                }
            }
            let _e955 = f;
            let _e956 = life;
            f = (_e955 * _e956);
            let _e958 = A;
            let _e959 = f;
            A = (_e958 + _e959);
            let _e961 = B;
            let _e962 = f;
            B = max(_e961, _e962);
        }
        continuing {
            let _e964 = k;
            k = (_e964 + 1i);
        }
    }
    let _e966 = A;
    let _e967 = rd_1_;
    let _e968 = B;
    return vec2<f32>((f32((1h - exp((-(_e966) * 1.25h)))) * smoothstep(0.02f, 0.15f, _e967.y)), f32((0.7998047h + (0.41992188h * smoothstep(0.049987793h, 0.7001953h, _e968)))));
}

fn sky(rd_2_: vec3<f32>) -> vec3<f32> {
    var rd_3_: vec3<f32>;
    var y: f32;
    var c_3_: vec3<f16>;
    var s_4_: f32;
    var mo: f32;
    var th: f32;
    var mk: f32;
    var g_2_: vec3<f16>;
    var k_1_: f32;
    var ci: vec2<f16>;
    var cc: vec3<f16>;
    var local_1: bool;

    rd_3_ = rd_2_;
    let _e110 = rd_3_;
    y = max(_e110.y, 0f);
    let _e114 = global.uHor;
    let _e116 = global.uZen;
    let _e117 = y;
    let _e16 = sat((_e117 * 1.6f));
    c_3_ = vec3<f16>(mix(_e114, _e116, vec3(pow(_e16, 0.55f))));
    let _e124 = global.uHaze;
    let _e126 = global.uHor;
    let _e127 = c_3_;
    let _e128 = rd_3_;
    c_3_ = vec3<f16>(mix(mix(_e124, _e126, vec3(0.35f)), vec3<f32>(_e127), vec3(smoothstep(-0.004f, 0.13f, _e128.y))));
    let _e137 = rd_3_;
    let _e139 = global.uSunD;
    s_4_ = max(dot(_e137, _e139), 0f);
    let _e143 = global.uSunD;
    let _e145 = global.uMoon;
    mo = step(0.9999f, dot(_e143, _e145));
    let _e148 = c_3_;
    let _e150 = global.uSun;
    let _e151 = s_4_;
    let _e152 = s_4_;
    let _e153 = mo;
    c_3_ = vec3<f16>((vec3<f32>(_e148) + ((_e150 * ((pow(_e151, 6f) * 0.2f) + (pow(_e152, 90f) * 0.5f))) * (1f - (0.6f * _e153)))));
    let _e166 = c_3_;
    let _e168 = global.uSun;
    let _e169 = s_4_;
    let _e170 = mo;
    c_3_ = vec3<f16>((vec3<f32>(_e166) + (((_e168 * smoothstep(0.9994f, 0.9997f, _e169)) * 4f) * (1f - _e170))));
    let _e179 = rd_3_;
    let _e181 = global.uMoon;
    th = acos(clamp(dot(_e179, _e181), -1f, 1f));
    let _e186 = global.uNight;
    let _e188 = global.uMoon;
    mk = (_e186 * smoothstep(-0.02f, 0.1f, _e188.y));
    let _e193 = global.uDark;
    let _e194 = rd_3_;
    if (_e193 > 0.45f) {
        local_1 = (_e194.y > 0f);
    } else {
        local_1 = false;
    }
    let _e198 = local_1;
    if _e198 {
        {
            let _e199 = rd_3_;
            let _e53 = rotS(_e199);
            let _e54 = galaxy(_e53);
            g_2_ = vec3<f16>(_e54);
            let _e202 = global.uDark;
            let _e203 = rd_3_;
            let _e204 = mk;
            let _e205 = th;
            k_1_ = ((smoothstep(0.45f, 1f, _e202) * smoothstep(0.02f, 0.34f, _e203.y)) * (1f - ((0.75f * _e204) * exp((-(_e205) * 2.6f)))));
            let _e217 = c_3_;
            let _e218 = k_1_;
            let _e219 = g_2_;
            let _e220 = g_2_;
            let _e64 = sat(f32((_e220.y * 1.0996094h)));
            let _e224 = k_1_;
            let _e225 = g_2_;
            c_3_ = vec3<f16>((vec3<f32>(_e217) + (((_e218 * f32(_e219.x)) * mix(vec3<f32>(0.11f, 0.15f, 0.33f), vec3<f32>(0.36f, 0.285f, 0.31f), vec3(_e64))) + ((_e224 * f32(_e225.z)) * vec3<f32>(0.01f, 0.012f, 0.03f)))));
        }
    }
    let _e243 = c_3_;
    let _e244 = mk;
    let _e245 = th;
    let _e246 = th;
    let _e247 = rd_3_;
    c_3_ = vec3<f16>((vec3<f32>(_e243) + ((_e244 * ((vec3<f32>(0.4f, 0.46f, 0.62f) * exp((-(_e245) * 17f))) + (vec3<f32>(0.085f, 0.115f, 0.21f) * exp((-(_e246) * 3.6f))))) * smoothstep(-0.02f, 0.06f, _e247.y))));
    let _e266 = rd_3_;
    if (_e266.y > 0f) {
        {
            let _e269 = rd_3_;
            let _e85 = cirrus(_e269);
            ci = vec2<f16>(_e85);
            let _e271 = ci;
            gCi = f32(_e271.x);
            let _e275 = global.uHor;
            let _e278 = global.uLit;
            let _e281 = global.uGlow;
            let _e283 = ci;
            let _e285 = global.uSun;
            let _e286 = s_4_;
            let _e287 = s_4_;
            let _e288 = mk;
            let _e289 = th;
            let _e290 = th;
            cc = vec3<f16>(((vec3<f32>(((mix(vec3<f16>(_e275), vec3<f16>(_e278), vec3(0.72021484h)) * (0.5498047h + (0.5498047h * f16(_e281)))) * _e283.y)) + (_e285 * ((pow(_e286, 12f) * 0.55f) + (pow(_e287, 2f) * 0.08f)))) + ((_e288 * vec3<f32>(0.42f, 0.5f, 0.7f)) * ((exp((-(_e289) * 6f)) * 0.75f) + (0.2f * smoothstep(0.035f, 0f, abs((_e290 - 0.384f))))))));
            let _e320 = c_3_;
            let _e321 = cc;
            let _e322 = ci;
            let _e324 = global.uNight;
            c_3_ = mix(_e320, _e321, vec3((_e322.x * mix(0.89990234h, 0.5498047h, f16(_e324)))));
        }
    }
    let _e331 = c_3_;
    return vec3<f32>(_e331);
}

fn H(p_8_: vec2<f32>, lod: f32) -> f32 {
    var p_9_: vec2<f32>;
    var lod_1_: f32;
    var h_1_: f32;
    var a_1_: vec4<f16>;
    var b_2_: vec4<f16>;
    var k_2_: f32;

    p_9_ = p_8_;
    lod_1_ = lod;
    let _e38 = p_9_;
    let _e39 = lod_1_;
    let _e42 = textureSampleLevel(T_tT, S_tT, (_e38 / vec2(56f)), _e39);
    h_1_ = _e42.x;
    let _e44 = h_1_;
    if (_e44 < -0.031f) {
        let _e46 = h_1_;
        return _e46;
    }
    let _e47 = p_9_;
    let _e48 = lod_1_;
    let _e53 = textureSampleLevel(T_tN, S_tN, (_e47 / vec2(1.9f)), max(0f, (_e48 - 1f)));
    a_1_ = vec4<f16>(_e53);
    let _e55 = p_9_;
    let _e56 = lod_1_;
    let _e61 = textureSampleLevel(T_tN, S_tN, (_e55.yx / vec2(0.53f)), (_e56 + 0.5f));
    b_2_ = vec4<f16>(_e61);
    let _e63 = h_1_;
    k_2_ = smoothstep(-0.03f, -0.001f, _e63);
    let _e65 = h_1_;
    let _e66 = h_1_;
    let _e67 = a_1_;
    h_1_ = (_e65 + ((smoothstep(0.03f, 0.22f, _e66) * f32((0.099975586h - abs((_e67.w - 0.5h))))) * 0.12f));
    let _e77 = h_1_;
    let _e78 = k_2_;
    let _e79 = a_1_;
    let _e80 = b_2_;
    let _e81 = h_1_;
    let _e82 = a_1_;
    let _e83 = b_2_;
    return ((_e77 + (_e78 * f32((((_e79.x - 0.5h) * 0.0055007935h) + ((_e80.x - 0.5h) * 0.0025997162h))))) + (smoothstep(0.02f, 0.2f, _e81) * f32((((_e82.z - 0.60009766h) * 0.049987793h) + ((_e83.z - 0.60009766h) * 0.022003174h)))));
}

fn lin(c_4_: vec3<f32>) -> vec3<f32> {
    var c_5_: vec3<f16>;

    c_5_ = vec3<f16>(c_4_);
    let _e5 = c_5_;
    let _e6 = c_5_;
    let _e7 = c_5_;
    return vec3<f32>(((_e5 * _e6) * ((_e7 * 0.30004883h) + vec3(0.7001953h))));
}

fn leafAmb(a_2_: vec3<f32>) -> vec3<f32> {
    var a_3_: vec3<f16>;

    a_3_ = vec3<f16>(a_2_);
    let _e16 = a_3_;
    let _e17 = a_3_;
    let _e19 = global.uNight;
    let _e22 = global.uNight;
    return vec3<f32>((mix(_e16, (dot(_e17, vec3<f16>(0.30004883h, 0.5498047h, 0.15002441h)) * vec3<f16>(0.97998047h, 1.1201172h, 1h)), vec3((0.5498047h * (1h - (0.5498047h * f16(_e19)))))) * (1.1201172h - (0.3400879h * f16(_e22)))));
}

fn aerial(c_6_: vec3<f32>, t: f32, rd_4_: vec3<f32>) -> vec3<f32> {
    var c_7_: vec3<f16>;
    var t_1_: f32;
    var rd_5_: vec3<f32>;
    var f_1_: f16;

    c_7_ = vec3<f16>(c_6_);
    t_1_ = t;
    rd_5_ = rd_4_;
    let _e21 = t_1_;
    f_1_ = f16((1f - exp(-(pow((_e21 * 0.021f), 1.5f)))));
    let _e28 = c_7_;
    let _e30 = global.uHaze;
    let _e32 = global.uHor;
    let _e33 = rd_5_;
    let _e35 = global.uSun;
    let _e36 = rd_5_;
    let _e38 = global.uSunD;
    let _e39 = f_1_;
    return mix(vec3<f32>(_e28), (mix(_e30, _e32, vec3((smoothstep(-0.25f, 0f, _e33.y) * 0.35f))) + ((_e35 * pow(max(dot(_e36, _e38), 0f), 6f)) * 0.2f)), vec3<f32>(vec3(_e39)));
}

fn landUse(p_10_: vec2<f32>, m: f32, sl: f32) -> vec4<f32> {
    var p_11_: vec2<f32>;
    var m_1_: f16;
    var sl_1_: f16;
    var a_4_: f16;
    var b_3_: f16;
    var T_1_: vec4<f16>;
    var v_5_: f16;
    var dry: f16;
    var flat: f16;
    var farm: f16;
    var ham: f16;
    var f_2_: f16;
    var pn: f16;
    var path: f16;

    p_11_ = p_10_;
    m_1_ = f16(m);
    sl_1_ = f16(sl);
    let _e92 = p_11_;
    let _e97 = textureSampleLevel(T_tN, S_tN, ((_e92 / vec2(7.3f)) + vec2(0.21f)), 0f);
    a_4_ = vec4<f16>(_e97).x;
    let _e100 = p_11_;
    let _e105 = textureSampleLevel(T_tN, S_tN, ((_e100 / vec2(2.6f)) + vec2(0.6f)), 1f);
    b_3_ = vec4<f16>(_e105).x;
    let _e108 = p_11_;
    let _e111 = textureSampleLevel(T_tT, S_tT, (_e108 / vec2(56f)), 0f);
    T_1_ = vec4<f16>(_e111);
    let _e113 = T_1_;
    v_5_ = _e113.y;
    let _e115 = T_1_;
    dry = smoothstep(0.27001953h, 0.099975586h, _e115.z);
    let _e118 = sl_1_;
    flat = smoothstep(0.13000488h, 0.040008545h, _e118);
    let _e120 = v_5_;
    let _e121 = sl_1_;
    let _e122 = m_1_;
    let _e123 = m_1_;
    let _e124 = b_3_;
    let _e125 = a_4_;
    let _e126 = dry;
    farm = (((((_e120 * smoothstep(0.1899414h, 0.099975586h, _e121)) * smoothstep(6h, 12h, _e122)) * smoothstep(210h, 120h, _e123)) * smoothstep(0.39990234h, 0.45996094h, ((_e124 * 0.60009766h) + (_e125 * 0.39990234h)))) * _e126);
    let _e139 = v_5_;
    let _e140 = flat;
    let _e141 = m_1_;
    let _e142 = m_1_;
    let _e143 = a_4_;
    let _e144 = b_3_;
    let _e145 = dry;
    ham = (((((_e139 * _e140) * smoothstep(4h, 8h, _e141)) * smoothstep(75h, 30h, _e142)) * smoothstep(0.39990234h, 0.52001953h, ((_e143 * 0.39990234h) + (_e144 * 0.60009766h)))) * _e145);
    let _e157 = a_4_;
    let _e158 = b_3_;
    let _e159 = sl_1_;
    let _e160 = m_1_;
    let _e161 = T_1_;
    let _e162 = sl_1_;
    let _e163 = m_1_;
    let _e164 = m_1_;
    let _e165 = b_3_;
    f_2_ = (((smoothstep(0.44995117h, 0.5600586h, (((((_e157 * 0.44995117h) + (_e158 * 0.5498047h)) + (0.099975586h * smoothstep(0.020004272h, 0.11999512h, _e159))) + (0.049987793h * smoothstep(60h, 200h, _e160))) + (0.11999512h * smoothstep(0.020004272h, 0.19995117h, _e161.z)))) * smoothstep(0.3100586h, 0.19995117h, _e162)) * smoothstep(4h, 9h, _e163)) * smoothstep(620h, 390h, (_e164 + ((_e165 - 0.5h) * 400h))));
    let _e189 = p_11_;
    let _e194 = textureSampleLevel(T_tN, S_tN, ((_e189 / vec2(5.3f)) + vec2(0.13f)), 2.2f);
    pn = abs((vec4<f16>(_e194).x - 0.5h));
    let _e199 = pn;
    let _e200 = sl_1_;
    let _e201 = m_1_;
    let _e202 = m_1_;
    path = (((smoothstep(0.012496948h, 0.006000519h, _e199) * smoothstep(0.17004395h, 0.090026855h, _e200)) * smoothstep(3h, 6h, _e201)) * smoothstep(330h, 200h, _e202));
    let _e210 = f_2_;
    let _e211 = farm;
    let _e212 = path;
    let _e213 = dry;
    let _e214 = farm;
    let _e215 = ham;
    let _e216 = path;
    return vec4<f32>(vec4<f16>((((_e210 * (1h - _e211)) * (1h - _e212)) * _e213), _e214, _e215, _e216));
}

fn main_1_() {
    var uv_2_: vec2<f32>;
    var rd_6_: vec3<f32>;
    var q_4_: vec2<f32>;
    var u_6_: vec2<f32>;
    var a_5_: f32;
    var sk: vec3<f32>;
    var HM: f32 = 1.25f;
    var tp: f32;
    var t_2_: f32;
    var px: f32;
    var h_2_: f32 = 0f;
    var land: bool = false;
    var dist0_: f32;
    var lod_2_: f32;
    var told: f32;
    var i_6_: i32 = 0i;
    var p_12_: vec3<f32>;
    var mx: f32;
    var d_3_: f32;
    var a_6_: f32;
    var b_4_: f32;
    var i_7_: i32 = 0i;
    var m_2_: f32;
    var p_13_: vec3<f32>;
    var p_14_: vec3<f32>;
    var cs: f16;
    var is: f16 = 1h;
    var s_5_: f32 = 0.035f;
    var l_1_: vec3<f32>;
    var y0_: f32;
    var need: bool = false;
    var i_8_: i32 = 0i;
    var a_7_: f32;
    var b_5_: f32;
    var y_1_: f32;
    var i_9_: i32 = 0i;
    var q_5_: vec3<f32>;
    var g_3_: f32;
    var local_1_: f32;
    var wet: f16;
    var sh: f16;
    var amb: vec3<f16>;
    var col: vec3<f16>;
    var n1_1_: vec4<f16>;
    var n2_1_: vec4<f16>;
    var n3_1_: vec4<f16>;
    var e_4_: f32;
    var g_4_: vec2<f32>;
    var n_3_: vec3<f32>;
    var sl_2_: f16;
    var m_3_: f16;
    var ld: vec2<f32>;
    var cl: f32;
    var g0_: f16;
    var g1_: f16;
    var tree: f16;
    var cav: f16;
    var lush: f16;
    var a_8_: vec3<f16>;
    var U: vec4<f16>;
    var rv: f16;
    var fp_1_: vec2<f32>;
    var fs: vec2<f32> = vec2<f32>(0.105f, 0.066f);
    var fi: vec2<f32>;
    var ff: vec2<f32>;
    var fh: f32;
    var local_2_: vec3<f16>;
    var local_3_: vec3<f16>;
    var local_4_: vec3<f16>;
    var crop: vec3<f16>;
    var w_3_: f32;
    var hedge: f16;
    var plot: vec3<f16>;
    var tk: f32;
    var tf: f16;
    var th_1_: f16;
    var local_5_: vec3<f16>;
    var local_6_: vec3<f16>;
    var step_: vec3<f16>;
    var fl: f16;
    var local_7_: vec3<f16>;
    var sand: f16;
    var nl: f16;
    var rw: f32;
    var riv: f16;
    var rap: f16;
    var run: f16;
    var rc: vec3<f16>;
    var gust: f16;
    var m_4_: f16;
    var e_5_: f16;
    var fp_2_: f32;
    var wd: vec2<f32> = vec2<f32>(0.864f, 0.503f);
    var sd_2_: vec2<f32> = vec2<f32>(0.5f, -0.866f);
    var wp: vec2<f32>;
    var ls: vec2<f32>;
    var up: f16;
    var lane_1_: f16;
    var gust_1_: f16;
    var ruf: f16;
    var wn: vec2<f32>;
    var gl: f32;
    var c1_: f16 = 1h;
    var c2_: f16 = 1h;
    var bp: vec2<f32>;
    var see: f16;
    var bs: f16 = 0.60009766h;
    var coral: f16 = 0h;
    var halo: f16 = 0h;
    var grass: f16 = 0h;
    var lb: f32;
    var bv: f16;
    var cv: f16;
    var a_9_: vec3<f16>;
    var off: f16;
    var g1_1_: f32;
    var q1_: f32;
    var q2_: f32;
    var toSun: f16;
    var local_8_: f16;
    var sgn: f16;
    var sw: f16;
    var el: vec2<f32>;
    var w0_: vec2<f32>;
    var w1_: vec2<f32>;
    var sc: vec2<f32> = vec2<f32>(0.4761905f, 0.25641024f);
    var dr_1_: vec2<f32>;
    var d2_: vec2<f32>;
    var lw: f32;
    var a0_1_: f16;
    var b0_: f16;
    var hw: f16;
    var hx: f16;
    var rel: f16;
    var calm: f16;
    var far: f16;
    var crest: f16;
    var surf: f16 = 0h;
    var swash: f16 = 0h;
    var ge: vec2<f32>;
    var ex: f16;
    var ph: f32;
    var id: f32;
    var f_3_: f16;
    var seg: f16;
    var fw: f16;
    var en: f16;
    var lace: f16;
    var roll: f16;
    var local_9_: f16;
    var net: f16;
    var n_4_: vec3<f32>;
    var rf: vec3<f32>;
    var fr: f16;
    var cp: vec2<f32>;
    var cl_1_: f16;
    var rs: vec3<f16>;
    var hv: vec3<f32>;
    var tl: vec2<f32>;
    var cov: f16;
    var wide: f16;
    var lit: f16;
    var mg: f16;
    var gq: vec2<f32>;
    var s1_: f16;
    var s2_: f16;
    var wdt: f16;
    var cap: f16;
    var foam: f16;
    var v_6_: vec2<f32>;
    var sd2_: vec2<f32>;
    var g_5_: f16 = 0h;
    var s_6_: f32 = 0.02f;
    var i_10_: i32 = 0i;
    var br: f16;
    var local_10_: f32;
    var local_2: bool;
    var local_3: bool;
    var local_4: bool;

    let _e1379 = gl_FragCoord_1_;
    let _e1381 = global.uJit;
    let _e1383 = global.uRes;
    uv_2_ = ((_e1379.xy + _e1381) / _e1383);
    let _e1387 = uv_2_;
    let _e208 = ray(_e1387);
    rd_6_ = _e208;
    oS = vec4(1f);
    {
        let _e1390 = global.uLow;
        q_4_ = (vec2(2.5f) / _e1390);
        let _e1393 = gl_FragCoord_1_;
        let _e1395 = global.uRes;
        u_6_ = (_e1393.xy / _e1395);
        let _e1398 = u_6_;
        let _e1399 = textureSampleLevel(T_tC, S_tC, _e1398, 0f);
        a_5_ = _e1399.w;
        let _e1401 = a_5_;
        if (_e1401 > 0.9999f) {
            {
                let _e1403 = u_6_;
                let _e1404 = q_4_;
                let _e1406 = textureSampleLevel(T_tC, S_tC, (_e1403 + _e1404), 0f);
                let _e1407 = u_6_;
                let _e1408 = q_4_;
                let _e1410 = textureSampleLevel(T_tC, S_tC, (_e1407 - _e1408), 0f);
                let _e1411 = u_6_;
                let _e1412 = q_4_;
                let _e1413 = q_4_;
                let _e1419 = textureSampleLevel(T_tC, S_tC, (_e1411 + vec2<f32>(_e1412.x, -(_e1413.y))), 0f);
                let _e1420 = u_6_;
                let _e1421 = q_4_;
                let _e1422 = q_4_;
                let _e1428 = textureSampleLevel(T_tC, S_tC, (_e1420 + vec2<f32>(-(_e1421.x), _e1422.y)), 0f);
                a_5_ = min(min(_e1406.w, _e1410.w), min(_e1419.w, _e1428.w));
                let _e1436 = a_5_;
                if (_e1436 > 0.9999f) {
                    {
                        gl_FragDepth = 0f;
                        let _e1439 = global.uShade;
                        let _e1441 = global.uCam;
                        let _e1442 = rd_6_;
                        o = vec4<f32>(_e1439.x, _e1439.y, _e1439.z, min(500f, (-(_e1441.y) / min(_e1442.y, -0.01f))));
                        return;
                    }
                }
            }
        }
    }
    let _e1453 = rd_6_;
    if (_e1453.y > -0.004f) {
        {
            gl_FragDepth = 1f;
            let _e1456 = rd_6_;
            let _e242 = sky(_e1456);
            sk = _e242;
            let _e1457 = sk;
            let _e1458 = gCi;
            o = vec4<f32>(_e1457.x, _e1457.y, _e1457.z, (500f + (100f * _e1458)));
            return;
        }
    }
    let _e1466 = global.uCam;
    let _e1467 = rd_6_;
    tp = (-(_e1466.y) / _e1467.y);
    let _e1472 = HM;
    let _e1474 = global.uCam;
    let _e1475 = rd_6_;
    t_2_ = max(0f, ((_e1472 - _e1474.y) / _e1475.y));
    let _e1482 = global.uTan;
    let _e1484 = global.uRes;
    px = ((_e1482.y * 2f) / _e1484.y);
    let _e1489 = t_2_;
    let _e1490 = tp;
    dist0_ = ((_e1489 + _e1490) * 0.5f);
    let _e1493 = dist0_;
    let _e1494 = px;
    lod_2_ = max(0f, (log2(((_e1493 * _e1494) / 0.027f)) + 0.3f));
    let _e1500 = t_2_;
    told = _e1500;
    let _e1501 = tp;
    if (_e1501 < 70f) {
        loop {
            let _e1503 = i_6_;
            if !((_e1503 < 72i)) {
                break;
            }
            {
                let _e1507 = global.uCam;
                let _e1508 = rd_6_;
                let _e1509 = t_2_;
                p_12_ = (_e1507 + (_e1508 * _e1509));
                let _e1512 = p_12_;
                if (_e1512.y <= 0f) {
                    break;
                }
                let _e1515 = p_12_;
                let _e1519 = textureSampleLevel(T_tX, S_tX, (_e1515.xz / vec2(56f)), 0f);
                mx = _e1519.x;
                let _e1521 = p_12_;
                let _e1522 = mx;
                if (_e1521.y > (_e1522 + 0.0005f)) {
                    {
                        let _e1526 = t_2_;
                        told = _e1526;
                        let _e1527 = t_2_;
                        let _e1528 = p_12_;
                        let _e1529 = mx;
                        let _e1530 = rd_6_;
                        let _e1531 = rd_6_;
                        let _e1532 = t_2_;
                        t_2_ = (_e1527 + max(min(((_e1528.y - _e1529) / -(_e1530.y)), (0.86f / length(_e1531.xz))), (0.0016f * _e1532)));
                        let _e1545 = t_2_;
                        let _e1546 = tp;
                        if (_e1545 >= _e1546) {
                            break;
                        }
                        continue;
                    }
                }
                let _e1548 = p_12_;
                let _e1549 = lod_2_;
                let _e268 = H(_e1548.xz, _e1549);
                h_2_ = _e268;
                let _e1551 = p_12_;
                let _e1552 = h_2_;
                d_3_ = (_e1551.y - _e1552);
                let _e1555 = d_3_;
                let _e1556 = t_2_;
                if (_e1555 < ((0.0006f * _e1556) * 0.5f)) {
                    {
                        let _e1560 = h_2_;
                        land = (_e1560 > 0f);
                        break;
                    }
                }
                let _e1562 = t_2_;
                told = _e1562;
                let _e1563 = t_2_;
                let _e1564 = d_3_;
                let _e1565 = t_2_;
                t_2_ = (_e1563 + max((_e1564 * 0.5f), (0.0016f * _e1565)));
                let _e1570 = t_2_;
                let _e1571 = tp;
                if (_e1570 >= _e1571) {
                    break;
                }
            }
            continuing {
                let _e1573 = i_6_;
                i_6_ = (_e1573 + 1i);
            }
        }
    }
    let _e1575 = land;
    if _e1575 {
        {
            let _e1576 = told;
            a_6_ = _e1576;
            let _e1577 = t_2_;
            b_4_ = _e1577;
            loop {
                let _e1578 = i_7_;
                if !((_e1578 < 5i)) {
                    break;
                }
                {
                    let _e1581 = a_6_;
                    let _e1582 = b_4_;
                    m_2_ = ((_e1581 + _e1582) * 0.5f);
                    let _e1586 = global.uCam;
                    let _e1587 = rd_6_;
                    let _e1588 = m_2_;
                    p_13_ = (_e1586 + (_e1587 * _e1588));
                    let _e1591 = p_13_;
                    let _e1592 = p_13_;
                    let _e1593 = lod_2_;
                    let _e278 = H(_e1592.xz, _e1593);
                    if (_e1591.y < _e278) {
                        let _e1597 = m_2_;
                        b_4_ = _e1597;
                    } else {
                        let _e1598 = m_2_;
                        a_6_ = _e1598;
                    }
                }
                continuing {
                    let _e1599 = i_7_;
                    i_7_ = (_e1599 + 1i);
                }
            }
            let _e1601 = b_4_;
            t_2_ = _e1601;
        }
    } else {
        {
            let _e1602 = tp;
            t_2_ = _e1602;
        }
    }
    let _e1604 = global.uCam;
    let _e1605 = rd_6_;
    let _e1606 = t_2_;
    p_14_ = (_e1604 + (_e1605 * _e1606));
    let _e1609 = p_14_;
    let _e1610 = lod_2_;
    let _e281 = H(_e1609.xz, _e1610);
    h_2_ = _e281;
    let _e1612 = land;
    let _e1613 = h_2_;
    if !(_e1612) {
        local_2 = (_e1613 > 0f);
    } else {
        local_2 = false;
    }
    let _e1616 = local_2;
    if _e1616 {
        land = true;
    }
    let _e1617 = p_14_;
    let _e287 = cloudSh(_e1617);
    cs = f16(_e287);
    let _e1619 = t_2_;
    if (_e1619 < 60f) {
        {
            let _e1622 = global.uL;
            let _e1624 = global.uL;
            let _e1626 = global.uL;
            l_1_ = normalize(vec3<f32>(_e1622.x, max(_e1624.y, 0.045f), _e1626.z));
            let _e1633 = h_2_;
            y0_ = (max(_e1633, 0f) + 0.004f);
            loop {
                let _e1636 = i_8_;
                if !((_e1636 < 7i)) {
                    break;
                }
                {
                    let _e1639 = i_8_;
                    a_7_ = (0.86f * f32(_e1639));
                    let _e1642 = a_7_;
                    b_5_ = (_e1642 + 0.86f);
                    let _e1644 = y0_;
                    let _e1645 = l_1_;
                    let _e1646 = a_7_;
                    y_1_ = (_e1644 + (_e1645.y * _e1646));
                    let _e1650 = y_1_;
                    let _e1651 = HM;
                    if (_e1650 > _e1651) {
                        break;
                    }
                    let _e1653 = p_14_;
                    let _e1654 = l_1_;
                    let _e1655 = a_7_;
                    let _e1663 = textureSampleLevel(T_tX, S_tX, ((_e1653.xz + (_e1654.xz * (_e1655 + 0.43f))) / vec2(56f)), 0f);
                    let _e1664 = y_1_;
                    let _e1665 = b_5_;
                    if (_e1663.x > (_e1664 - (0.5f * ((_e1665 * 0.045f) + 0.004f)))) {
                        {
                            need = true;
                            break;
                        }
                    }
                }
                continuing {
                    let _e1672 = i_8_;
                    i_8_ = (_e1672 + 1i);
                }
            }
            let _e1674 = need;
            if _e1674 {
                loop {
                    let _e1675 = i_9_;
                    if !((_e1675 < 24i)) {
                        break;
                    }
                    {
                        let _e1678 = p_14_;
                        let _e1679 = y0_;
                        let _e1680 = p_14_;
                        let _e1681 = l_1_;
                        let _e1682 = s_5_;
                        q_5_ = (vec3<f32>(_e1678.x, _e1679, _e1680.z) + (_e1681 * _e1682));
                        let _e1688 = q_5_;
                        let _e1689 = HM;
                        if (_e1688.y > _e1689) {
                            break;
                        }
                        let _e1692 = q_5_;
                        let _e1693 = lod_2_;
                        let _e1699 = textureSampleLevel(T_tT, S_tT, (_e1692.xz / vec2(56f)), max(0f, (_e1693 - 0.5f)));
                        g_3_ = _e1699.x;
                        let _e1701 = is;
                        let _e1702 = q_5_;
                        let _e1703 = g_3_;
                        let _e1704 = s_5_;
                        is = f16(min(f32(_e1701), (0.5f + ((_e1702.y - _e1703) / ((_e1704 * 0.045f) + 0.004f)))));
                        let _e1714 = is;
                        if (_e1714 < 0h) {
                            break;
                        }
                        let _e1716 = s_5_;
                        s_5_ = (_e1716 * 1.235f);
                    }
                    continuing {
                        let _e1718 = i_9_;
                        i_9_ = (_e1718 + 1i);
                    }
                }
            }
            let _e1720 = is;
            is = smoothstep(0h, 1h, _e1720);
        }
    }
    let _e1723 = global.uSquall;
    if (_e1723 > 0f) {
        let _e1725 = p_14_;
        let _e324 = rainAt(_e1725.xz);
        local_1_ = _e324;
    } else {
        local_1_ = 0f;
    }
    let _e1727 = local_1_;
    wet = f16(_e1727);
    let _e1729 = cs;
    let _e1730 = is;
    sh = (_e1729 * _e1730);
    let _e1733 = global.uShade;
    amb = vec3<f16>(_e1733);
    let _e1736 = global.uFlash;
    if (_e1736 > 0.004f) {
        let _e1738 = amb;
        let _e1739 = p_14_;
        let _e1740 = p_14_;
        let _e330 = flashAt(vec3<f32>(_e1739.x, 1.6f, _e1740.z));
        amb = vec3<f16>((vec3<f32>(_e1738) + (_e330 * 0.8f)));
    }
    let _e1748 = sh;
    oS = vec4<f32>(vec4<f16>(_e1748, 1h, 1h, 1h));
    let _e1751 = t_2_;
    let _e1752 = rd_6_;
    let _e1754 = global.uF;
    let _e337 = zwin((_e1751 * dot(_e1752, _e1754)));
    gl_FragDepth = _e337;
    let _e1757 = p_14_;
    let _e1758 = t_2_;
    let _e1759 = px;
    let _e1769 = textureSampleLevel(T_tN, S_tN, (_e1757.xz / vec2(2.7f)), max(0f, (log2((((_e1758 * _e1759) * 512f) / 2.7f)) - 0.6f)));
    n1_1_ = vec4<f16>(_e1769);
    let _e1771 = p_14_;
    let _e1772 = t_2_;
    let _e1773 = px;
    let _e1785 = textureSampleLevel(T_tN, S_tN, ((_e1771.xz / vec2(0.62f)) + vec2(0.37f)), max(0f, (log2((((_e1772 * _e1773) * 512f) / 0.62f)) - 0.6f)));
    n2_1_ = vec4<f16>(_e1785);
    let _e1787 = p_14_;
    let _e1791 = textureSampleLevel(T_tN, S_tN, (_e1787.xz / vec2(11f)), 0f);
    n3_1_ = vec4<f16>(_e1791);
    let _e1793 = land;
    if !(_e1793) {
        {
            let _e1795 = h_2_;
            let _e1796 = n1_1_;
            let _e1797 = n2_1_;
            h_2_ = (_e1795 * f32(((1h + ((_e1796.w - 0.5h) * 0.41992188h)) + ((_e1797.x - 0.5h) * 0.16003418h))));
        }
    }
    let _e1808 = land;
    if _e1808 {
        {
            let _e1809 = t_2_;
            let _e1810 = px;
            e_4_ = max(0.022f, ((_e1809 * _e1810) * 1.5f));
            let _e1814 = p_14_;
            let _e1815 = e_4_;
            let _e1816 = lod_2_;
            let _e366 = H((_e1814.xz + vec2<f32>(_e1815, 0f)), _e1816);
            let _e1820 = p_14_;
            let _e1821 = e_4_;
            let _e1822 = lod_2_;
            let _e368 = H((_e1820.xz - vec2<f32>(_e1821, 0f)), _e1822);
            let _e1826 = p_14_;
            let _e1827 = e_4_;
            let _e1828 = lod_2_;
            let _e370 = H((_e1826.xz + vec2<f32>(0f, _e1827)), _e1828);
            let _e1832 = p_14_;
            let _e1833 = e_4_;
            let _e1834 = lod_2_;
            let _e372 = H((_e1832.xz - vec2<f32>(0f, _e1833)), _e1834);
            let _e1838 = e_4_;
            g_4_ = (vec2<f32>((_e366 - _e368), (_e370 - _e372)) / vec2((2f * _e1838)));
            let _e1845 = g_4_;
            let _e1846 = g_4_;
            n_3_ = normalize(vec3<f32>(-(_e1845.x), 1f, -(_e1846.y)));
            let _e1853 = n_3_;
            sl_2_ = f16((1f - _e1853.y));
            let _e1857 = h_2_;
            m_3_ = f16((_e1857 * 1000f));
            let _e1861 = global.uL;
            ld = normalize((_e1861.xz + vec2(0.0001f)));
            let _e1866 = t_2_;
            let _e1867 = px;
            cl = max(0f, (log2((((_e1866 * _e1867) * 512f) / 1.9f)) - 0.7f));
            let _e1874 = p_14_;
            let _e1875 = cl;
            let _e1879 = textureSampleLevel(T_tN, S_tN, (_e1874.xz / vec2(1.9f)), _e1875);
            g0_ = vec4<f16>(_e1879).y;
            let _e1882 = p_14_;
            let _e1883 = ld;
            let _e1884 = cl;
            let _e1890 = textureSampleLevel(T_tN, S_tN, ((_e1882.xz + (_e1883 * 0.013f)) / vec2(1.9f)), _e1884);
            g1_ = vec4<f16>(_e1890).y;
            let _e1893 = g0_;
            let _e1894 = g1_;
            tree = clamp(((_e1893 - _e1894) * 1.5h), -1h, 1h);
            let _e1898 = h_2_;
            let _e1899 = p_14_;
            let _e1903 = textureSampleLevel(T_tT, S_tT, (_e1899.xz / vec2(56f)), 3.6f);
            cav = f16(clamp(((_e1898 - _e1903.x) * 14f), -1f, 1f));
            let _e1909 = n1_1_;
            let _e1910 = n3_1_;
            let _e403 = sat(f32((((_e1909.x * 1.5h) - 0.30004883h) + (_e1910.x - 0.5h))));
            lush = f16(_e403);
            let _e407 = lin(vec3<f32>(0.2f, 0.4f, 0.24f));
            let _e411 = lin(vec3<f32>(0.52f, 0.68f, 0.33f));
            let _e1921 = lush;
            a_8_ = vec3<f16>(mix(_e407, _e411, vec3<f32>(vec3(smoothstep(0.30004883h, 0.7998047h, _e1921)))));
            let _e1927 = a_8_;
            let _e417 = lin(vec3<f32>(0.28f, 0.5f, 0.27f));
            let _e1929 = n2_1_;
            a_8_ = vec3<f16>(mix(vec3<f32>(_e1927), _e417, vec3<f32>(vec3((0.5h * _e1929.x)))));
            let _e1937 = a_8_;
            let _e1938 = g0_;
            let _e1939 = tree;
            let _e1940 = n2_1_;
            a_8_ = (_e1937 * (((0.5h + (0.6201172h * _e1938)) * (1h + (0.41992188h * _e1939))) * (0.85009766h + (0.30004883h * _e1940.y))));
            let _e1951 = p_14_;
            let _e1952 = m_3_;
            let _e1953 = sl_2_;
            let _e425 = landUse(_e1951.xz, f32(_e1952), f32(_e1953));
            U = vec4<f16>(_e425);
            let _e1958 = p_14_;
            let _e1962 = textureSampleLevel(T_tT, S_tT, (_e1958.xz / vec2(56f)), 0f);
            rv = vec4<f16>(_e1962).z;
            let _e1965 = a_8_;
            let _e433 = lin(vec3<f32>(0.2f, 0.33f, 0.19f));
            let _e1967 = g0_;
            let _e1968 = U;
            a_8_ = vec3<f16>(mix(vec3<f32>(_e1965), (_e433 * f32((0.60009766h + (0.60009766h * _e1967)))), vec3<f32>(vec3((_e1968.x * 0.7998047h)))));
            let _e1980 = a_8_;
            let _e440 = lin(vec3<f32>(0.6f, 0.73f, 0.35f));
            let _e444 = lin(vec3<f32>(0.44f, 0.64f, 0.33f));
            let _e1983 = n1_1_;
            let _e1984 = n2_1_;
            let _e1985 = U;
            let _e1986 = U;
            a_8_ = vec3<f16>(mix(vec3<f32>(_e1980), (mix(_e440, _e444, vec3<f32>(vec3(smoothstep(0.35009766h, 0.64990234h, _e1983.x)))) * f32((0.9501953h + (0.099975586h * _e1984.y)))), vec3<f32>(vec3((((1h - _e1985.x) * (1h - _e1986.y)) * 0.5498047h)))));
            {
                let _e2008 = p_14_;
                let _e2009 = n3_1_;
                fp_1_ = ((mat2x2<f32>(vec2<f32>(0.89f, 0.45f), vec2<f32>(-0.45f, 0.89f)) * _e2008.xz) + vec2<f32>(((_e2009.xz - vec2(0.5h)) * 0.25h)));
                let _e2021 = fp_1_;
                let _e2022 = fp_1_;
                let _e2023 = fs;
                fp_1_.x = (_e2021.x + (0.05f * step(0.5f, fract((floor((_e2022.y / _e2023.y)) * 0.5f)))));
                let _e2035 = fp_1_;
                let _e2036 = fs;
                fi = floor((_e2035 / _e2036));
                let _e2039 = fp_1_;
                let _e2040 = fs;
                ff = abs((fract((_e2039 / _e2040)) - vec2(0.5f)));
                let _e2046 = fi;
                fh = fract((sin(dot(_e2046, vec2<f32>(41.3f, 289.1f))) * 4375.5f));
                let _e2052 = fh;
                if (_e2052 < 0.3f) {
                    let _e469 = lin(vec3<f32>(0.9f, 0.8f, 0.45f));
                    local_4_ = vec3<f16>(_e469);
                } else {
                    let _e2056 = fh;
                    if (_e2056 < 0.55f) {
                        let _e474 = lin(vec3<f32>(0.7f, 0.8f, 0.36f));
                        local_3_ = vec3<f16>(_e474);
                    } else {
                        let _e2060 = fh;
                        if (_e2060 < 0.78f) {
                            let _e479 = lin(vec3<f32>(0.45f, 0.68f, 0.36f));
                            local_2_ = vec3<f16>(_e479);
                        } else {
                            let _e483 = lin(vec3<f32>(0.7f, 0.55f, 0.38f));
                            local_2_ = vec3<f16>(_e483);
                        }
                        let _e2066 = local_2_;
                        local_3_ = _e2066;
                    }
                    let _e2067 = local_3_;
                    local_4_ = _e2067;
                }
                let _e2068 = local_4_;
                crop = _e2068;
                let _e2069 = t_2_;
                let _e2070 = px;
                w_3_ = (_e2069 * _e2070);
                let _e2072 = crop;
                let _e2073 = fp_1_;
                let _e2074 = w_3_;
                crop = vec3<f16>((vec3<f32>(_e2072) * (1f - ((0.16f * step(0.5f, fract((_e2073.y / 0.0165f)))) * smoothstep(0.012f, 0.004f, _e2074)))));
                let _e2086 = w_3_;
                let _e2087 = fs;
                let _e2088 = ff;
                let _e2089 = w_3_;
                let _e2090 = fs;
                let _e2091 = ff;
                hedge = f16(max(smoothstep((0.5f - ((0.006f + (_e2086 * 0.6f)) / _e2087.x)), 0.5f, _e2088.x), smoothstep((0.5f - ((0.006f + (_e2089 * 0.6f)) / _e2090.y)), 0.5f, _e2091.y)));
                let _e2108 = crop;
                let _e501 = lin(vec3<f32>(0.22f, 0.36f, 0.2f));
                let _e2110 = hedge;
                plot = vec3<f16>(mix(vec3<f32>(_e2108), _e501, vec3<f32>(vec3((_e2110 * 0.75h)))));
                let _e2117 = m_3_;
                let _e2118 = n1_1_;
                tk = f32(((_e2117 + ((_e2118.x - 0.5h) * 5h)) / 9h));
                let _e2125 = tk;
                tf = f16(fract(_e2125));
                let _e2128 = tk;
                let _e2129 = fi;
                th_1_ = f16(fract((sin(((floor(_e2128) * 37.7f) + (_e2129.x * 3.1f))) * 913.7f)));
                let _e2139 = th_1_;
                if (_e2139 < 0.35009766h) {
                    let _e513 = lin(vec3<f32>(0.66f, 0.82f, 0.36f));
                    local_6_ = vec3<f16>(_e513);
                } else {
                    let _e2143 = th_1_;
                    if (_e2143 < 0.7001953h) {
                        let _e518 = lin(vec3<f32>(0.86f, 0.82f, 0.44f));
                        local_5_ = vec3<f16>(_e518);
                    } else {
                        let _e522 = lin(vec3<f32>(0.5f, 0.76f, 0.62f));
                        local_5_ = vec3<f16>(_e522);
                    }
                    let _e2149 = local_5_;
                    local_6_ = _e2149;
                }
                let _e2150 = local_6_;
                let _e526 = lin(vec3<f32>(0.3f, 0.36f, 0.2f));
                let _e2152 = tf;
                step_ = vec3<f16>(mix(vec3<f32>(_e2150), _e526, vec3<f32>(vec3((smoothstep(0.72021484h, 0.8598633h, _e2152) * 0.7998047h)))));
                let _e2160 = a_8_;
                let _e2161 = plot;
                let _e2162 = step_;
                let _e2163 = sl_2_;
                let _e2164 = U;
                a_8_ = mix(_e2160, mix(_e2161, _e2162, vec3(smoothstep(0.012001038h, 0.02999878h, _e2163))), vec3(smoothstep(0.35009766h, 0.60009766h, _e2164.y)));
                let _e2172 = p_14_;
                let _e2173 = t_2_;
                let _e2174 = px;
                let _e2183 = textureSampleLevel(T_tN, S_tN, (_e2172.xz / vec2(1.05f)), max(0f, (log2(((_e2173 * _e2174) * 488f)) - 0.8f)));
                let _e2185 = n1_1_;
                let _e2186 = n3_1_;
                let _e2187 = n2_1_;
                let _e2188 = U;
                let _e2189 = U;
                let _e2190 = sl_2_;
                let _e2191 = m_3_;
                fl = ((((((smoothstep(0.8598633h, 0.97021484h, vec4<f16>(_e2183).y) * smoothstep(0.60009766h, 0.6801758h, ((_e2185.z * 0.5h) + (_e2186.z * 0.5h)))) * smoothstep(0.5h, 0.5600586h, _e2187.w)) * (1h - _e2188.x)) * (1h - _e2189.y)) * smoothstep(0.16003418h, 0.08001709h, _e2190)) * smoothstep(6h, 12h, _e2191));
                let _e2214 = a_8_;
                let _e2215 = n3_1_;
                if (fract((floor((_e2215.x * 24h)) * 0.3701172h)) < 0.5h) {
                    let _e560 = lin(vec3<f32>(0.98f, 0.8f, 0.42f));
                    local_7_ = vec3<f16>(_e560);
                } else {
                    let _e564 = lin(vec3<f32>(0.95f, 0.66f, 0.74f));
                    local_7_ = vec3<f16>(_e564);
                }
                let _e2226 = local_7_;
                let _e2227 = fl;
                a_8_ = mix(_e2214, _e2226, vec3((_e2227 * 0.60009766h)));
            }
            let _e2231 = a_8_;
            let _e569 = lin(vec3<f32>(0.6f, 0.62f, 0.42f));
            let _e2233 = m_3_;
            let _e2234 = n1_1_;
            a_8_ = vec3<f16>(mix(vec3<f32>(_e2231), _e569, vec3<f32>(vec3((smoothstep(480h, 900h, (_e2233 + (_e2234.x * 250h))) * 0.60009766h)))));
            let _e2245 = a_8_;
            let _e577 = lin(vec3<f32>(0.6f, 0.54f, 0.49f));
            let _e2247 = n2_1_;
            let _e2248 = n1_1_;
            let _e2249 = m_3_;
            let _e2250 = n1_1_;
            let _e2251 = m_3_;
            let _e2252 = n1_1_;
            let _e2253 = sl_2_;
            let _e2254 = n2_1_;
            a_8_ = vec3<f16>(mix(vec3<f32>(_e2245), (((_e577 * f32((0.41992188h + (0.75h * _e2247.z)))) * f32((1h - (0.5h * smoothstep(0.070007324h, 0h, abs((_e2248.w - 0.5h))))))) * f32((0.83984375h + ((0.30004883h * smoothstep(0.25h, 0.60009766h, (abs((fract(((_e2249 + (_e2250.x * 46h)) / 27h)) - 0.5h)) * 2h))) * (0.60009766h + (0.39990234h * fract((floor(((_e2251 + (_e2252.x * 46h)) / 27h)) * 0.61816406h)))))))), vec3<f32>(vec3(smoothstep(0.2199707h, 0.29003906h, (_e2253 + ((_e2254.x - 0.5h) * 0.14001465h)))))));
            let _e2301 = a_8_;
            let _e2302 = cav;
            a_8_ = (_e2301 * (1h + (0.41992188h * _e2302)));
            let _e2306 = a_8_;
            let _e2307 = m_3_;
            let _e2308 = m_3_;
            a_8_ = (_e2306 * mix(1h, 0.6201172h, (smoothstep(3h, 5.5h, _e2307) * smoothstep(11h, 6.5h, _e2308))));
            let _e2314 = m_3_;
            let _e2315 = n1_1_;
            let _e2316 = sl_2_;
            sand = (smoothstep(7.5h, 3h, (_e2314 + ((_e2315.x - 0.5h) * 7h))) * smoothstep(0.11999512h, 0.040008545h, _e2316));
            let _e2324 = a_8_;
            let _e619 = lin(vec3<f32>(0.96f, 0.88f, 0.7f));
            let _e2326 = sand;
            a_8_ = vec3<f16>(mix(vec3<f32>(_e2324), _e619, vec3<f32>(vec3(_e2326))));
            let _e2332 = a_8_;
            let _e623 = lin(vec3<f32>(0.74f, 0.66f, 0.52f));
            let _e2334 = m_3_;
            a_8_ = vec3<f16>(mix(vec3<f32>(_e2332), _e623, vec3<f32>(vec3((smoothstep(1.2001953h, 0.19995117h, _e2334) * 0.60009766h)))));
            let _e2342 = a_8_;
            let _e630 = lin(vec3<f32>(0.84f, 0.74f, 0.54f));
            let _e2344 = U;
            let _e2345 = m_3_;
            a_8_ = vec3<f16>(mix(vec3<f32>(_e2342), _e630, vec3<f32>(vec3(((_e2344.w * 0.7998047h) * step(3h, _e2345))))));
            let _e2355 = a_8_;
            let _e2356 = a_8_;
            let _e636 = lin(vec3<f32>(0.72f, 0.86f, 0.7f));
            let _e2358 = rv;
            a_8_ = vec3<f16>(mix(vec3<f32>(_e2355), (vec3<f32>(_e2356) * _e636), vec3<f32>(vec3((smoothstep(0.099975586h, 0.36010742h, _e2358) * 0.7998047h)))));
            let _e2368 = a_8_;
            let _e643 = lin(vec3<f32>(0.8f, 0.72f, 0.54f));
            let _e2370 = U;
            let _e2371 = U;
            a_8_ = vec3<f16>(mix(vec3<f32>(_e2368), _e643, vec3<f32>(vec3(((smoothstep(0.44995117h, 0.89990234h, _e2370.z) * 0.44995117h) * (1h - _e2371.y))))));
            let _e2383 = a_8_;
            let _e2384 = wet;
            a_8_ = (_e2383 * (1h - (0.3798828h * _e2384)));
            let _e2388 = n_3_;
            let _e2390 = global.uL;
            let _e2392 = global.uL;
            let _e2394 = global.uL;
            nl = f16(max(dot(_e2388, normalize(vec3<f32>(_e2390.x, max(_e2392.y, 0.36f), _e2394.z))), 0f));
            let _e2404 = a_8_;
            let _e2405 = amb;
            let _e655 = leafAmb(vec3<f32>(_e2405));
            let _e2407 = n_3_;
            let _e2409 = global.uSun;
            let _e2411 = sh;
            let _e2412 = nl;
            col = vec3<f16>((vec3<f32>(_e2404) * (((_e655 * (0.55f + (0.45f * _e2407.y))) * 0.95f) + vec3<f32>((((vec3<f16>(_e2409) * _e2411) * smoothstep(0.08001709h, 0.72021484h, _e2412)) * 1.7001953h)))));
            let _e2427 = t_2_;
            let _e2428 = px;
            rw = clamp(((_e2427 * _e2428) * 5f), 0.03f, 0.3f);
            let _e2432 = rw;
            let _e2433 = rw;
            let _e2434 = rv;
            let _e2435 = n2_1_;
            let _e2436 = m_3_;
            riv = f16((smoothstep((0.5f - _e2432), (0.5f + _e2433), f32((_e2434 + ((_e2435.x - 0.5h) * 0.08001709h)))) * f32(smoothstep(0.099975586h, 0.89990234h, _e2436))));
            let _e2449 = riv;
            if (_e2449 > 0.010002136h) {
                {
                    let _e2451 = sl_2_;
                    let _e2452 = n2_1_;
                    rap = smoothstep(0.049987793h, 0.17004395h, (_e2451 + ((_e2452.w - 0.5h) * 0.05999756h)));
                    let _e2458 = h_2_;
                    let _e2460 = global.uT;
                    let _e2461 = p_14_;
                    let _e2462 = t_2_;
                    let _e2463 = px;
                    let _e2475 = textureSampleLevel(T_tN, S_tN, vec2<f32>(((_e2458 * 7f) + (_e2460 * 0.05f)), dot(_e2461.xz, vec2<f32>(1.3f, 0.9f))), max(0f, log2(((_e2462 * _e2463) * 600f))));
                    run = vec4<f16>(_e2475).z;
                    let _e689 = lin(vec3<f32>(0.12f, 0.5f, 0.62f));
                    let _e693 = lin(vec3<f32>(0.95f, 1f, 1f));
                    let _e2480 = rap;
                    let _e2481 = run;
                    let _e2482 = run;
                    rc = vec3<f16>(mix(_e689, _e693, vec3<f32>(vec3(clamp(((_e2480 * (0.35009766h + _e2481)) + (smoothstep(0.7001953h, 0.85009766h, _e2482) * 0.35009766h)), 0h, 1h)))));
                    let _e2493 = col;
                    let _e2494 = rc;
                    let _e2495 = amb;
                    let _e2497 = global.uSun;
                    let _e2499 = sh;
                    let _e2501 = global.uHor;
                    let _e2503 = riv;
                    col = mix(_e2493, ((_e2494 * ((_e2495 * 0.75h) + ((vec3<f16>(_e2497) * _e2499) * 0.9501953h))) + (vec3<f16>(_e2501) * 0.049987793h)), vec3(_e2503));
                }
            }
            let _e2513 = p_14_;
            let _e2515 = global.uT;
            let _e2522 = textureSampleLevel(T_tN, S_tN, ((_e2513.xz / vec2(3.7f)) - (_e2515 * vec2<f32>(0.022f, 0.01f))), 1f);
            gust = smoothstep(0.52001953h, 0.7001953h, vec4<f16>(_e2522).x);
            let _e2526 = col;
            let _e2527 = gust;
            let _e2528 = riv;
            let _e2529 = sh;
            col = (_e2526 * (1h + (((0.16003418h * _e2527) * (1h - _e2528)) * _e2529)));
            let _e2536 = nl;
            let _e2537 = cav;
            oS.y = f32(clamp((smoothstep(-0.049987793h, 0.75h, _e2536) * (1h + (0.60009766h * _e2537))), 0h, 1h));
            let _e2546 = global.uLamp;
            if (_e2546 > 0.01f) {
                let _e2548 = col;
                let _e2550 = global.uLamp;
                let _e2552 = a_8_;
                let _e2553 = p_14_;
                let _e2554 = lod_2_;
                let _e2558 = textureSampleLevel(T_tL, S_tL, (_e2553.xz / vec2(56f)), _e2554);
                let _e2560 = n2_1_;
                let _e2561 = p_14_;
                let _e2565 = textureSampleLevel(T_tL, S_tL, (_e2561.xz / vec2(56f)), 4f);
                col = (_e2548 + (f16(_e2550) * ((((_e2552 * vec3<f16>(1.0498047h, 0.45996094h, 0.15002441h)) * (1h - exp((-(vec4<f16>(_e2558).x) * 0.7998047h)))) * (0.60009766h + (0.7998047h * _e2560.y))) + (vec3<f16>(0.099975586h, 0.04598999h, 0.018005371h) * vec4<f16>(_e2565).x))));
            }
        }
    } else {
        {
            let _e2585 = h_2_;
            m_4_ = f16(max((-(_e2585) * 1000f), 0f));
            let _e2590 = p_14_;
            let _e2594 = textureSampleLevel(T_tT, S_tT, (_e2590.xz / vec2(56f)), 0f);
            e_5_ = max(-(vec4<f16>(_e2594).w), 0h);
            let _e2599 = t_2_;
            let _e2600 = px;
            fp_2_ = (_e2599 * _e2600);
            let _e2602 = p_14_;
            let _e2603 = wd;
            let _e2604 = p_14_;
            let _e2605 = wd;
            let _e2606 = wd;
            wp = vec2<f32>(dot(_e2602.xz, _e2603), dot(_e2604.xz, vec2<f32>(-(_e2605.y), _e2606.x)));
            let _e2617 = global.uL;
            ls = normalize((_e2617.xz + vec2(0.0001f)));
            let _e2623 = global.uL;
            up = max(vec3<f16>(_e2623).y, 0h);
            let _e2627 = wp;
            let _e2629 = global.uT;
            let _e2630 = wp;
            let _e2631 = n3_1_;
            let _e2632 = fp_2_;
            let _e2648 = textureSampleLevel(T_tN, S_tN, vec2<f32>(((_e2627.x / 11f) + (_e2629 * 0.003f)), ((_e2630.y + f32(((_e2631.x - 0.5h) * 2.4003906h))) / 1.9f)), max(0f, log2((_e2632 * 270f))));
            lane_1_ = vec4<f16>(_e2648).x;
            let _e2651 = p_14_;
            let _e2653 = global.uT;
            let _e2660 = textureSampleLevel(T_tN, S_tN, ((_e2651.xz / vec2(3.7f)) - (_e2653 * vec2<f32>(0.022f, 0.01f))), 1f);
            gust_1_ = smoothstep(0.5h, 0.7001953h, vec4<f16>(_e2660).x);
            let _e2664 = lane_1_;
            let _e2665 = gust_1_;
            let _e2666 = wet;
            ruf = ((mix(0.35009766h, 1.1503906h, smoothstep(0.36010742h, 0.60009766h, _e2664)) + (0.44995117h * _e2665)) + (0.7998047h * _e2666));
            let _e2673 = p_14_;
            let _e2675 = global.uT;
            let _e2676 = fp_2_;
            let _e2691 = textureSampleLevel(T_tN, S_tN, (((mat2x2<f32>(vec2<f32>(0.8f, 0.6f), vec2<f32>(-0.6f, 0.8f)) * _e2673.xz) / vec2(1.13f)) + (_e2675 * vec2<f32>(0.021f, 0.009f))), max(0f, (log2((_e2676 * 450f)) + 0.8f)));
            let _e2693 = p_14_;
            let _e2695 = global.uT;
            let _e2696 = fp_2_;
            let _e2711 = textureSampleLevel(T_tN, S_tN, (((mat2x2<f32>(vec2<f32>(0.28f, 0.96f), vec2<f32>(-0.96f, 0.28f)) * _e2693.xz) / vec2(0.97f)) - (_e2695 * vec2<f32>(0.013f, 0.024f))), max(0f, (log2((_e2696 * 520f)) + 0.8f)));
            let _e2713 = ruf;
            wn = vec2<f32>((((vec2<f16>(vec4<f16>(_e2691).w, vec4<f16>(_e2711).w) - vec2(0.5h)) * 0.30004883h) * mix(0.60009766h, 1.0996094h, _e2713)));
            let _e2723 = fp_2_;
            gl = log2(((_e2723 * 512f) / 1.3f));
            let _e2727 = m_4_;
            if (_e2727 < 13h) {
                {
                    let _e2729 = p_14_;
                    let _e2731 = global.uT;
                    let _e2732 = gl;
                    let _e2745 = textureSampleLevel(T_tN, S_tN, (((mat2x2<f32>(vec2<f32>(0.8f, 0.6f), vec2<f32>(-0.6f, 0.8f)) * _e2729.xz) / vec2(1.9f)) + (_e2731 * vec2<f32>(0.017f, 0.006f))), max(0f, (_e2732 - 1.1f)));
                    c1_ = vec4<f16>(_e2745).y;
                    let _e2748 = p_14_;
                    let _e2750 = global.uT;
                    let _e2751 = gl;
                    let _e2764 = textureSampleLevel(T_tN, S_tN, (((mat2x2<f32>(vec2<f32>(0.28f, 0.96f), vec2<f32>(-0.96f, 0.28f)) * _e2748.xz) / vec2(1.55f)) - (_e2750 * vec2<f32>(0.009f, 0.021f))), max(0f, (_e2751 - 0.8f)));
                    c2_ = vec4<f16>(_e2764).y;
                }
            }
            let _e2767 = p_14_;
            let _e2768 = wn;
            let _e2769 = m_4_;
            bp = (_e2767.xz + ((_e2768 * f32(min(_e2769, 14h))) * 0.006f));
            let _e2776 = m_4_;
            see = exp((-(_e2776) / 11h));
            let _e2780 = m_4_;
            if (_e2780 < 42h) {
                {
                    let _e2782 = fp_2_;
                    lb = max(0f, (log2(((_e2782 * 512f) / 1.9f)) - 0.5f));
                    let _e2788 = bp;
                    let _e2789 = lb;
                    let _e2794 = textureSampleLevel(T_tN, S_tN, ((_e2788 / vec2(1.9f)) + vec2(0.17f)), _e2789);
                    bv = vec4<f16>(_e2794).z;
                    let _e2797 = bp;
                    let _e2798 = lb;
                    let _e2803 = textureSampleLevel(T_tN, S_tN, (_e2797 / vec2(0.71f)), max(0f, (_e2798 + 1.4f)));
                    bs = vec4<f16>(_e2803).z;
                    let _e2806 = bv;
                    let _e2807 = bs;
                    cv = ((_e2806 * 0.6801758h) + (_e2807 * 0.32006836h));
                    let _e2811 = cv;
                    let _e2812 = m_4_;
                    let _e2813 = m_4_;
                    let _e2814 = e_5_;
                    let _e2815 = m_4_;
                    coral = (smoothstep(0.7548828h, 0.78515625h, ((_e2811 + (0.035003662h * smoothstep(1h, 3h, _e2812))) + ((0.07501221h * smoothstep(5h, 2.5996094h, _e2813)) * smoothstep(0.2800293h, 0.41992188h, _e2814)))) * smoothstep(1.0996094h, 2.1992188h, _e2815));
                    let _e2827 = cv;
                    let _e2828 = coral;
                    halo = (smoothstep(0.6899414h, 0.7548828h, _e2827) * (1h - _e2828));
                    let _e2832 = bp;
                    let _e2833 = lb;
                    let _e2840 = textureSampleLevel(T_tN, S_tN, ((_e2832 / vec2(4.3f)) + vec2(0.5f)), max(0f, (_e2833 - 1f)));
                    let _e2842 = bs;
                    let _e2843 = m_4_;
                    grass = (smoothstep(0.5498047h, 0.6801758h, (vec4<f16>(_e2840).x + ((_e2842 - 0.64990234h) * 0.3400879h))) * smoothstep(2.1992188h, 4h, _e2843));
                }
            }
            let _e886 = lin(vec3<f32>(0.95f, 0.93f, 0.78f));
            let _e890 = lin(vec3<f32>(0.5f, 0.91f, 0.84f));
            let _e2853 = m_4_;
            a_9_ = vec3<f16>(mix(_e886, _e890, vec3<f32>(vec3(smoothstep(0h, 2.8007813h, _e2853)))));
            let _e2859 = a_9_;
            let _e896 = lin(vec3<f32>(0.18f, 0.76f, 0.79f));
            let _e2861 = m_4_;
            a_9_ = vec3<f16>(mix(vec3<f32>(_e2859), _e896, vec3<f32>(vec3(smoothstep(2h, 9h, _e2861)))));
            let _e2868 = a_9_;
            let _e902 = lin(vec3<f32>(0.09f, 0.53f, 0.73f));
            let _e2870 = m_4_;
            a_9_ = vec3<f16>(mix(vec3<f32>(_e2868), _e902, vec3<f32>(vec3(smoothstep(8h, 24h, _e2870)))));
            let _e2877 = a_9_;
            let _e908 = lin(vec3<f32>(0.07f, 0.36f, 0.65f));
            let _e2879 = m_4_;
            a_9_ = vec3<f16>(mix(vec3<f32>(_e2877), _e908, vec3<f32>(vec3(smoothstep(20h, 70h, _e2879)))));
            let _e2886 = a_9_;
            let _e914 = lin(vec3<f32>(0.055f, 0.235f, 0.52f));
            let _e2888 = m_4_;
            a_9_ = vec3<f16>(mix(vec3<f32>(_e2886), _e914, vec3<f32>(vec3(smoothstep(60h, 240h, _e2888)))));
            let _e2895 = a_9_;
            let _e2896 = see;
            let _e2897 = halo;
            let _e2898 = bs;
            a_9_ = (_e2895 * (1h + (_e2896 * ((0.2199707h * _e2897) + (0.099975586h * (_e2898 - 0.60009766h))))));
            let _e2906 = a_9_;
            let _e2907 = a_9_;
            let _e924 = lin(vec3<f32>(0.5f, 0.76f, 0.74f));
            let _e2909 = grass;
            let _e2910 = coral;
            let _e2911 = see;
            let _e926 = sat(f32((_e2911 * 1.5h)));
            a_9_ = vec3<f16>(mix(vec3<f32>(_e2906), (vec3<f32>(_e2907) * _e924), vec3(((f32((_e2909 * (1h - _e2910))) * _e926) * 0.7f))));
            let _e2925 = a_9_;
            let _e932 = lin(vec3<f32>(0.5f, 0.54f, 0.38f));
            let _e936 = lin(vec3<f32>(0.55f, 0.46f, 0.48f));
            let _e2928 = n1_1_;
            let _e940 = lin(vec3<f32>(0.08f, 0.46f, 0.54f));
            let _e2930 = m_4_;
            let _e2931 = bs;
            let _e2932 = coral;
            let _e2933 = see;
            let _e942 = sat(f32((_e2933 * 1.9003906h)));
            a_9_ = vec3<f16>(mix(vec3<f32>(_e2925), (mix(mix(_e932, _e936, vec3<f32>(vec3(smoothstep(0.5800781h, 0.72021484h, _e2928.z)))), _e940, vec3<f32>(vec3(smoothstep(1.5h, 9h, _e2930)))) * f32((0.7001953h + (0.75h * _e2931)))), vec3(((f32(_e2932) * _e942) * 0.7f))));
            let _e2956 = a_9_;
            let _e2957 = n3_1_;
            let _e2958 = lane_1_;
            let _e2959 = gust_1_;
            let _e2960 = m_4_;
            a_9_ = (_e2956 * (((0.8598633h + (0.2800293h * _e2957.x)) + (0.099975586h * (_e2958 - 0.5h))) - ((0.13000488h * _e2959) * smoothstep(3h, 20h, _e2960))));
            let _e2972 = wet;
            if (_e2972 > 0.010002136h) {
                let _e2974 = a_9_;
                let _e2975 = a_9_;
                let _e2976 = a_9_;
                let _e2977 = wet;
                a_9_ = mix(_e2974, (mix(_e2975, vec3(dot(_e2976, vec3<f16>(0.19995117h, 0.5h, 0.30004883h))), vec3(0.35009766h)) * 0.72021484h), vec3(_e2977));
            }
            let _e2986 = e_5_;
            let _e2987 = m_4_;
            off = (smoothstep(0.35009766h, 1.5996094h, _e2986) * smoothstep(8h, 40h, _e2987));
            let _e2991 = p_14_;
            let _e2993 = global.uT;
            let _e2994 = wd;
            let _e3003 = textureSampleLevel(T_tN, S_tN, (((_e2991.xz / vec2(9f)) + vec2(0.3f)) - ((_e2993 * _e2994) * 0.0016f)), 2f);
            g1_1_ = smoothstep(0.42f, 0.62f, _e3003.x);
            let _e3006 = p_14_;
            let _e3007 = sd_2_;
            let _e3008 = n3_1_;
            let _e3009 = n1_1_;
            let _e3011 = global.uT;
            q1_ = ((((dot(_e3006.xz, _e3007) / 0.29f) + f32(((_e3008.x - 0.5h) * 2.1992188h))) + f32(((_e3009.x - 0.5h) * 0.5498047h))) - (_e3011 * 0.105f));
            let _e3027 = p_14_;
            let _e3028 = n3_1_;
            let _e3029 = n1_1_;
            let _e3031 = global.uT;
            q2_ = ((((dot(_e3027.xz, vec2<f32>(0.8f, -0.6f)) / 0.185f) + f32(((_e3028.z - 0.5h) * 1.2998047h))) + f32(((_e3029.z - 0.5h) * 0.39990234h))) - (_e3031 * 0.15f));
            let _e3048 = sd_2_;
            let _e3049 = ls;
            toSun = f16((0.45f + (0.55f * abs(dot(_e3048, _e3049)))));
            let _e3055 = sd_2_;
            let _e3056 = ls;
            if (dot(_e3055, _e3056) < 0f) {
                local_8_ = -1h;
            } else {
                local_8_ = 1h;
            }
            let _e3059 = local_8_;
            sgn = _e3059;
            let _e3060 = q1_;
            let _e3061 = g1_1_;
            let _e3062 = fp_2_;
            let _e3063 = q2_;
            let _e3064 = g1_1_;
            let _e3065 = fp_2_;
            let _e3066 = off;
            sw = f16(((((sin((_e3060 * 6.2832f)) * _e3061) * smoothstep(0.1f, 0.035f, _e3062)) + (((0.55f * sin((_e3063 * 6.2832f))) * (1f - (0.6f * _e3064))) * smoothstep(0.065f, 0.022f, _e3065))) * f32(_e3066)));
            let _e3084 = a_9_;
            let _e3085 = sw;
            let _e3086 = sgn;
            let _e3087 = toSun;
            let _e3088 = sh;
            a_9_ = (_e3084 * (1h + ((((0.19995117h * _e3085) * _e3086) * _e3087) * mix(0.39990234h, 1h, _e3088))));
            let _e3096 = ls;
            let _e3097 = fp_2_;
            el = (_e3096 * max(0.013f, (_e3097 * 1.1f)));
            let _e3101 = wp;
            let _e3102 = n1_1_;
            w0_ = (_e3101 + vec2<f32>(((_e3102.xz - vec2(0.5h)) * vec2<f16>(0.26000977h, 0.19995117h))));
            let _e3110 = w0_;
            let _e3111 = el;
            let _e3112 = wd;
            let _e3113 = el;
            let _e3114 = wd;
            let _e3115 = wd;
            w1_ = (_e3110 + vec2<f32>(dot(_e3111, _e3112), dot(_e3113, vec2<f32>(-(_e3114.y), _e3115.x))));
            let _e3125 = global.uT;
            let _e3127 = global.uT;
            dr_1_ = vec2<f32>((-(_e3125) * 0.019f), (_e3127 * 0.004f));
            let _e3133 = global.uT;
            let _e3135 = global.uT;
            d2_ = vec2<f32>((-(_e3133) * 0.052f), (_e3135 * 0.013f));
            let _e3140 = fp_2_;
            lw = max(0f, (log2(((_e3140 * 512f) / 2.1f)) - 0.4f));
            let _e3146 = w0_;
            let _e3147 = sc;
            let _e3148 = dr_1_;
            let _e3149 = lw;
            let _e3152 = textureSampleLevel(T_tN, S_tN, ((_e3146 * _e3147) + _e3148), _e3149);
            a0_1_ = vec4<f16>(_e3152).w;
            let _e3155 = w0_;
            let _e3156 = sc;
            let _e3157 = d2_;
            let _e3158 = lw;
            let _e3163 = textureSampleLevel(T_tN, S_tN, (((_e3155 * _e3156) * 2.9f) + _e3157), (_e3158 + 1.5f));
            b0_ = vec4<f16>(_e3163).z;
            let _e3166 = a0_1_;
            let _e3167 = b0_;
            hw = (_e3166 - (_e3167 * 0.41992188h));
            let _e3170 = w1_;
            let _e3171 = sc;
            let _e3172 = dr_1_;
            let _e3173 = lw;
            let _e3176 = textureSampleLevel(T_tN, S_tN, ((_e3170 * _e3171) + _e3172), _e3173);
            let _e3178 = w1_;
            let _e3179 = sc;
            let _e3180 = d2_;
            let _e3181 = lw;
            let _e3186 = textureSampleLevel(T_tN, S_tN, (((_e3178 * _e3179) * 2.9f) + _e3180), (_e3181 + 1.5f));
            hx = (vec4<f16>(_e3176).w - (vec4<f16>(_e3186).z * 0.41992188h));
            let _e3192 = hw;
            let _e3193 = hx;
            rel = clamp(((_e3192 - _e3193) * 4.6015625h), -1h, 1h);
            let _e3197 = m_4_;
            calm = smoothstep(0.5h, 12h, _e3197);
            let _e3199 = t_2_;
            far = f16(smoothstep(26f, 9f, _e3199));
            let _e3202 = a_9_;
            let _e3203 = rel;
            let _e3204 = ruf;
            let _e3205 = calm;
            let _e3206 = sh;
            a_9_ = (_e3202 * (1h + (((_e3203 * _e3204) * mix(0.05999756h, 0.25h, _e3205)) * mix(0.35009766h, 1h, _e3206))));
            let _e3214 = a0_1_;
            let _e3215 = b0_;
            let _e3216 = ruf;
            let _e3217 = far;
            crest = ((smoothstep(0.024002075h, 0.0040016174h, abs(((_e3214 - 0.5h) + ((0.6201172h - _e3215) * 0.16003418h)))) * smoothstep(0.5498047h, 1.2001953h, _e3216)) * _e3217);
            let _e3227 = a_9_;
            let _e3228 = a_9_;
            let _e3229 = crest;
            let _e3230 = calm;
            a_9_ = mix(_e3227, ((_e3228 * 1.4501953h) + vec3<f16>(0.01499939h, 0.05999756h, 0.070007324h)), vec3((_e3229 * mix(0.30004883h, 0.41992188h, _e3230))));
            let _e3238 = m_4_;
            if (_e3238 < 9h) {
                {
                    let _e3240 = p_14_;
                    let _e3246 = textureSampleLevel(T_tT, S_tT, ((_e3240.xz + vec2<f32>(0.12f, 0f)) / vec2(56f)), 1f);
                    let _e3248 = p_14_;
                    let _e3254 = textureSampleLevel(T_tT, S_tT, ((_e3248.xz + vec2<f32>(0f, 0.12f)) / vec2(56f)), 1f);
                    let _e3256 = e_5_;
                    ge = vec2<f32>((vec2<f16>(vec4<f16>(_e3246).w, vec4<f16>(_e3254).w) + vec2(_e3256)));
                    let _e3263 = ge;
                    let _e3264 = ge;
                    let _e3265 = sd_2_;
                    ex = f16(mix(0.3f, 1f, smoothstep(-0.35f, 0.6f, dot((_e3263 / vec2((length(_e3264) + 0.0001f))), _e3265))));
                    let _e3274 = e_5_;
                    let _e3275 = n1_1_;
                    let _e3276 = n3_1_;
                    let _e3278 = global.uT;
                    ph = (f32((((_e3274 + ((_e3275.x - 0.5h) * 0.05999756h)) + ((_e3276.x - 0.5h) * 0.2199707h)) / 0.114990234h)) + (_e3278 * 0.17f));
                    let _e3291 = ph;
                    id = floor(_e3291);
                    let _e3293 = ph;
                    let _e3294 = id;
                    f_3_ = f16((_e3293 - _e3294));
                    let _e3297 = p_14_;
                    let _e3298 = id;
                    let _e3305 = textureSampleLevel(T_tN, S_tN, ((_e3297.xz / vec2(1.9f)) + (_e3298 * vec2<f32>(0.37f, 0.21f))), 2f);
                    seg = vec4<f16>(_e3305).x;
                    let _e3308 = fp_2_;
                    fw = f16(smoothstep(0.055f, 0.02f, _e3308));
                    let _e3311 = ex;
                    let _e3312 = seg;
                    let _e3313 = ex;
                    let _e3314 = m_4_;
                    en = ((_e3311 * smoothstep(0.36010742h, 0.54003906h, (_e3312 + (0.099975586h * _e3313)))) * smoothstep(6.5h, 2.1992188h, _e3314));
                    let _e3321 = c1_;
                    let _e3322 = c2_;
                    let _e3323 = f_3_;
                    lace = smoothstep(0.77978516h, 0.5h, (min(_e3321, _e3322) + (_e3323 * 0.35009766h)));
                    let _e3328 = en;
                    let _e3329 = f_3_;
                    let _e3330 = f_3_;
                    let _e3331 = lace;
                    let _e3332 = f_3_;
                    let _e3333 = f_3_;
                    let _e3334 = fw;
                    let _e3335 = en;
                    let _e3336 = fw;
                    surf = (((_e3328 * ((smoothstep(0h, 0.049987793h, _e3329) * smoothstep(0.20996094h, 0.090026855h, _e3330)) + (((0.85009766h * _e3331) * smoothstep(0.020004272h, 0.11999512h, _e3332)) * smoothstep(0.85009766h, 0.19995117h, _e3333)))) * _e3334) + ((_e3335 * 0.2800293h) * (1h - _e3336)));
                    let _e3352 = a_9_;
                    let _e3353 = fw;
                    let _e3354 = m_4_;
                    let _e3355 = ex;
                    let _e3356 = f_3_;
                    let _e3357 = f_3_;
                    let _e3358 = f_3_;
                    a_9_ = (_e3352 * (1h + (((_e3353 * smoothstep(9h, 3h, _e3354)) * _e3355) * (((0.16003418h * smoothstep(0h, 0.08001709h, _e3356)) * smoothstep(0.39990234h, 0.08001709h, _e3357)) - (0.13000488h * smoothstep(0.7998047h, 0.97998047h, _e3358))))));
                    let _e3372 = f_3_;
                    let _e3373 = ex;
                    swash = (sin((_e3372 * 6.28125h)) * _e3373);
                    let _e3377 = m_4_;
                    let _e3378 = e_5_;
                    let _e3379 = ex;
                    let _e3380 = fw;
                    roll = (((smoothstep(3.4003906h, 1.9003906h, _e3377) * smoothstep(0.2800293h, 0.41992188h, _e3378)) * _e3379) * _e3380);
                    let _e3386 = surf;
                    let _e3387 = roll;
                    let _e3388 = n2_1_;
                    let _e3389 = seg;
                    let _e3390 = lace;
                    surf = max(_e3386, ((_e3387 * smoothstep(0.4399414h, 0.60009766h, ((_e3388.w * 0.5h) + (_e3389 * 0.5h)))) * (0.35009766h + (0.64990234h * _e3390))));
                }
            }
            let _e3401 = a_9_;
            let _e3402 = amb;
            let _e3404 = global.uSun;
            let _e3406 = sh;
            let _e3407 = up;
            col = (_e3401 * ((_e3402 * 0.60009766h) + ((vec3<f16>(_e3404) * _e3406) * (0.41992188h + (0.9501953h * sqrt(_e3407))))));
            let _e3416 = m_4_;
            if (_e3416 > 12h) {
                local_9_ = 0h;
            } else {
                let _e3418 = c1_;
                let _e3419 = c2_;
                let _e3420 = m_4_;
                let _e3421 = m_4_;
                let _e3422 = coral;
                local_9_ = (((smoothstep(0.66015625h, 0.19995117h, min(_e3418, _e3419)) * smoothstep(0.15002441h, 1.2001953h, _e3420)) * smoothstep(12h, 2.5h, _e3421)) * (1h - (0.7001953h * _e3422)));
            }
            let _e3432 = local_9_;
            net = _e3432;
            let _e3433 = col;
            let _e3434 = a_9_;
            let _e3436 = global.uSun;
            let _e3438 = sh;
            let _e3439 = net;
            col = (_e3433 + ((((_e3434 * vec3<f16>(_e3436)) * _e3438) * _e3439) * 0.7998047h));
            let _e3445 = col;
            let _e3447 = global.uSun;
            let _e3449 = sh;
            let _e1160 = lin(vec3<f32>(0.1f, 0.72f, 0.62f));
            let _e3451 = rel;
            let _e3452 = rd_6_;
            let _e3454 = global.uL;
            let _e3455 = calm;
            let _e3456 = ruf;
            col = vec3<f16>((vec3<f32>(_e3445) + ((((((vec3<f32>((vec3<f16>(_e3447) * _e3449)) * _e1160) * f32(max(_e3451, 0h))) * pow(max(((dot(_e3452, _e3454) * 0.5f) + 0.5f), 0f), 4f)) * 0.22f) * f32(_e3455)) * f32(_e3456))));
            let _e3477 = wn;
            let _e3478 = wn;
            n_4_ = normalize(vec3<f32>(_e3477.x, 1f, _e3478.y));
            let _e3483 = rd_6_;
            let _e3484 = n_4_;
            rf = reflect(_e3483, _e3484);
            let _e3486 = rf;
            rf.y = max(abs(_e3486.y), 0.03f);
            let _e3491 = rd_6_;
            fr = f16((0.025f + (0.8f * pow((1f - max(dot(-(_e3491), vec3<f32>(0f, 1f, 0f)), 0f)), 3.6f))));
            let _e3501 = p_14_;
            let _e3502 = rf;
            let _e3503 = rf;
            cp = (_e3501.xz + ((_e3502.xz / vec2(_e3503.y)) * 2f));
            let _e3511 = cp;
            let _e3513 = global.uW1_;
            let _e3517 = textureSampleLevel(T_tW, S_tW, ((_e3511 - _e3513) / vec2(38f)), 0f);
            let _e3519 = global.uCover;
            let _e3520 = rf;
            cl_1_ = f16((smoothstep(0.6f, 0.74f, (_e3517.x + _e3519)) * smoothstep(0.05f, 0.16f, _e3520.y)));
            let _e3529 = global.uHor;
            let _e3531 = global.uZen;
            let _e3532 = rf;
            let _e1192 = sat((_e3532.y * 1.5f));
            let _e3536 = global.uShade;
            let _e3538 = global.uLit;
            let _e3540 = global.uGlow;
            let _e3541 = cl_1_;
            rs = vec3<f16>(mix(mix(_e3529, _e3531, vec3(_e1192)), mix(_e3536, _e3538, vec3((0.55f * _e3540))), vec3<f32>(vec3((_e3541 * 0.75h)))));
            let _e3552 = col;
            let _e3553 = rs;
            let _e3554 = fr;
            let _e3555 = cs;
            let _e3556 = ruf;
            let _e1198 = sat(f32(_e3556));
            col = vec3<f16>(mix(vec3<f32>(_e3552), vec3<f32>(_e3553), vec3((f32(((_e3554 * 0.6201172h) * mix(0.60009766h, 1h, _e3555))) * mix(1.12f, 0.88f, _e1198)))));
            let _e3570 = global.uL;
            let _e3572 = global.uL;
            let _e3574 = global.uL;
            let _e3575 = rd_6_;
            hv = normalize((normalize(vec3<f32>(_e3570.x, max(_e3572.y, 0.12f), _e3574.z)) - _e3575));
            let _e3584 = hv;
            let _e3585 = hv;
            tl = (_e3584.xz / vec2(_e3585.y));
            let _e3590 = tl;
            let _e3591 = wn;
            let _e3592 = tl;
            let _e3593 = wn;
            let _e3594 = ruf;
            let _e1208 = sat(f32(_e3594));
            cov = f16(exp((-(dot((_e3590 - (_e3591 * 0.5f)), (_e3592 - (_e3593 * 0.5f)))) / mix(0.028f, 0.055f, _e1208))));
            let _e3606 = tl;
            let _e3607 = tl;
            wide = f16(exp((-(dot(_e3606, _e3607)) / 0.16f)));
            let _e3613 = cov;
            let _e3614 = wet;
            cov = (_e3613 * (1h - (0.7998047h * _e3614)));
            let _e3618 = wide;
            let _e3619 = wet;
            wide = (_e3618 * (1h - (0.7998047h * _e3619)));
            let _e3623 = cov;
            let _e3624 = wide;
            lit = max(_e3623, (_e3624 * 0.5h));
            let _e3628 = global.uNight;
            mg = (1h + (1.7001953h * f16(_e3628)));
            let _e3632 = col;
            let _e3634 = global.uSun;
            let _e3636 = sh;
            let _e3637 = cov;
            let _e3638 = wide;
            let _e3639 = mg;
            col = (_e3632 + (((vec3<f16>(_e3634) * _e3636) * ((_e3637 * 0.23999023h) + (_e3638 * 0.070007324h))) * _e3639));
            let _e3647 = lit;
            let _e3648 = sh;
            if (_e3647 > 0.020004272h) {
                local_3 = (_e3648 > 0.010002136h);
            } else {
                local_3 = false;
            }
            let _e3651 = local_3;
            if _e3651 {
                {
                    let _e3652 = p_14_;
                    let _e3654 = global.uR;
                    let _e3655 = p_14_;
                    let _e3657 = global.uR;
                    let _e3659 = global.uR;
                    gq = vec2<f32>(dot(_e3652.xz, _e3654.xz), (dot(_e3655.xz, vec2<f32>(-(_e3657.z), _e3659.x)) * 1.9f));
                    let _e3671 = gq;
                    let _e3673 = global.uT;
                    let _e3674 = gl;
                    let _e3682 = textureSampleLevel(T_tN, S_tN, ((_e3671 / vec2(1.35f)) + (_e3673 * vec2<f32>(0.013f, 0.04f))), max(0f, (_e3674 + 0.2f)));
                    s1_ = abs((vec4<f16>(_e3682).w - 0.5h));
                    let _e3687 = gq;
                    let _e3689 = global.uT;
                    let _e3690 = gl;
                    let _e3701 = textureSampleLevel(T_tN, S_tN, (((_e3687.yx / vec2(1.02f)) + vec2(0.4f)) - (_e3689 * vec2<f32>(0.032f, 0.019f))), max(0f, (_e3690 + 0.5f)));
                    s2_ = abs((vec4<f16>(_e3701).w - 0.5h));
                    let _e3706 = lit;
                    let _e3707 = lit;
                    wdt = (0.012001038h + ((0.099975586h * _e3706) * _e3707));
                    let _e3711 = col;
                    let _e3713 = global.uSun;
                    let _e3715 = sh;
                    let _e3716 = wdt;
                    let _e3717 = wdt;
                    let _e3718 = s1_;
                    let _e3719 = s2_;
                    let _e3721 = global.uNight;
                    let _e3724 = global.uNight;
                    let _e3726 = lit;
                    let _e3728 = global.uNight;
                    col = (_e3711 + (((((vec3<f16>(_e3713) * _e3715) * smoothstep(_e3716, (_e3717 * 0.35009766h), (_e3718 + (_e3719 * 0.7998047h)))) * smoothstep(mix(0.020004272h, 0.16003418h, f16(_e3721)), mix(0.2199707h, 0.5h, f16(_e3724)), _e3726)) * 1.0498047h) * (1h + (0.7998047h * f16(_e3728)))));
                }
            }
            let _e3745 = a0_1_;
            let _e3746 = b0_;
            let _e3747 = b0_;
            let _e3748 = n1_1_;
            let _e3749 = gust_1_;
            let _e3750 = m_4_;
            let _e3751 = far;
            let _e3752 = n2_1_;
            cap = (((((smoothstep(0.022003174h, 0.008003235h, abs(((_e3745 - 0.5h) + ((0.6201172h - _e3746) * 0.16003418h)))) * smoothstep(0.71484375h, 0.7597656h, ((_e3747 * 0.5498047h) + (_e3748.w * 0.44995117h)))) * smoothstep(0.44995117h, 0.9501953h, _e3749)) * smoothstep(8h, 40h, _e3750)) * _e3751) * smoothstep(0.5h, 0.6201172h, _e3752.x));
            let _e3773 = wet;
            if (_e3773 > 0.010002136h) {
                let _e3775 = col;
                let _e3776 = amb;
                let _e3778 = global.uSun;
                let _e3780 = sh;
                let _e3781 = wet;
                let _e3782 = p_14_;
                let _e3784 = global.uT;
                let _e3785 = fp_2_;
                let _e3796 = textureSampleLevel(T_tN, S_tN, ((_e3782.xz / vec2(0.34f)) + (_e3784 * vec2<f32>(0.05f, -0.035f))), max(0f, (log2((_e3785 * 1506f)) - 0.4f)));
                col = mix(_e3775, ((_e3776 * 0.72021484h) + ((vec3<f16>(_e3778) * _e3780) * 0.41992188h)), vec3((_e3781 * (0.11999512h + (0.30004883h * smoothstep(0.4399414h, 0.66015625h, vec4<f16>(_e3796).w))))));
            }
            let _e3809 = surf;
            let _e3810 = m_4_;
            let _e3811 = n2_1_;
            let _e3812 = swash;
            foam = max(_e3809, smoothstep(1.1503906h, 0.5498047h, ((_e3810 + ((_e3811.x - 0.5h) * 1.0996094h)) - (0.44995117h * _e3812))));
            let _e3821 = col;
            let _e3822 = amb;
            let _e3824 = global.uSun;
            let _e3826 = sh;
            let _e3827 = cap;
            let _e3828 = foam;
            let _e1308 = sat(f32(((_e3827 * 0.85009766h) + (_e3828 * 0.9399414h))));
            col = vec3<f16>(mix(vec3<f32>(_e3821), vec3<f32>(((_e3822 * 0.75h) + ((vec3<f16>(_e3824) * _e3826) * 0.85009766h))), vec3(_e1308)));
            let _e3843 = global.uLamp;
            let _e3844 = p_14_;
            let _e3848 = textureSampleLevel(T_tL, S_tL, (_e3844.xz / vec2(56f)), 5f);
            if (_e3843 > 0.01f) {
                local_4 = (_e3848.x > 0.002f);
            } else {
                local_4 = false;
            }
            let _e3852 = local_4;
            if _e3852 {
                {
                    let _e3853 = rd_6_;
                    v_6_ = normalize(_e3853.xz);
                    let _e3856 = v_6_;
                    let _e3857 = v_6_;
                    sd2_ = vec2<f32>(-(_e3856.y), _e3857.x);
                    loop {
                        let _e3862 = i_10_;
                        if !((_e3862 < 8i)) {
                            break;
                        }
                        {
                            let _e3865 = g_5_;
                            let _e3866 = p_14_;
                            let _e3867 = v_6_;
                            let _e3868 = s_6_;
                            let _e3869 = sd2_;
                            let _e3870 = wn;
                            let _e3871 = s_6_;
                            let _e3872 = i_10_;
                            let _e3886 = textureSampleLevel(T_tL, S_tL, (((_e3866.xz + (_e3867 * _e3868)) + (((_e3869 * _e3870.x) * _e3871) * 0.9f)) / vec2(56f)), (0.4f + (f32(_e3872) * 0.22f)));
                            let _e3887 = s_6_;
                            g_5_ = f16((f32(_e3865) + (_e3886.x * exp((-(_e3887) * 5.2f)))));
                            let _e3896 = s_6_;
                            s_6_ = (_e3896 * 1.55f);
                        }
                        continuing {
                            let _e3898 = i_10_;
                            i_10_ = (_e3898 + 1i);
                        }
                    }
                    let _e3900 = p_14_;
                    let _e3901 = sd2_;
                    let _e3902 = p_14_;
                    let _e3903 = v_6_;
                    let _e3905 = global.uT;
                    let _e3906 = fp_2_;
                    let _e3920 = textureSampleLevel(T_tN, S_tN, (vec2<f32>((dot(_e3900.xz, _e3901) / 0.9f), (dot(_e3902.xz, _e3903) / 0.34f)) + (_e3905 * vec2<f32>(0.004f, 0.03f))), max(0f, log2((_e3906 * 1500f))));
                    let _e3922 = g_5_;
                    br = smoothstep(0.39990234h, 0.6201172h, (vec4<f16>(_e3920).w + (0.099975586h * _e3922)));
                    let _e3927 = col;
                    let _e3929 = global.uLamp;
                    let _e3931 = g_5_;
                    let _e3932 = br;
                    let _e3933 = m_4_;
                    col = (_e3927 + ((((f16(_e3929) * vec3<f16>(1.3496094h, 0.60009766h, 0.1899414h)) * (1h - exp((-(_e3931) * 0.39990234h)))) * (0.02999878h + (0.97021484h * _e3932))) * smoothstep(0h, 1.5h, _e3933)));
                }
            }
            let _e3948 = global.uNight;
            if (_e3948 > 0.01f) {
                let _e3950 = col;
                let _e3952 = global.uNight;
                let _e3954 = p_14_;
                let _e3960 = textureSampleLevel(T_tN, S_tN, ((_e3954.xz / vec2(13f)) + vec2(0.7f)), 1f);
                let _e3962 = surf;
                let _e3963 = foam;
                let _e3964 = n2_1_;
                let _e3965 = m_4_;
                col = (_e3950 + (((f16(_e3952) * vec3<f16>(0.049987793h, 0.6201172h, 0.7998047h)) * smoothstep(0.47998047h, 0.6201172h, vec4<f16>(_e3960).x)) * (((_e3962 * 0.6201172h) + (_e3963 * 0.099975586h)) + ((smoothstep(0.7001953h, 0.8598633h, _e3964.y) * smoothstep(8h, 1h, _e3965)) * 0.099975586h))));
            }
        }
    }
    let _e3982 = col;
    let _e3983 = t_2_;
    let _e3984 = rd_6_;
    let _e1373 = aerial(vec3<f32>(_e3982), _e3983, _e3984);
    let _e3986 = land;
    if _e3986 {
        let _e3987 = t_2_;
        local_10_ = _e3987;
    } else {
        let _e3988 = t_2_;
        local_10_ = -(_e3988);
    }
    let _e3990 = local_10_;
    o = vec4<f32>(_e1373.x, _e1373.y, _e1373.z, _e3990);
    return;
}

@fragment
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1_ = gl_FragCoord;
    main_1_();
    let _e3_ = o;
    let _e5_ = oS;
    let _e7_1 = gl_FragDepth;
    return FragmentOutput(_e3_, _e5_, _e7_1);
}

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
    @location(0) oC: vec4<f32>,
    @location(1) oG: vec4<f32>,
    @location(2) o: vec4<f32>,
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
@group(1) @binding(16)
var T_tC: texture_2d<f32>;
@group(1) @binding(18)
var T_tD: texture_2d<f32>;
@group(1) @binding(19)
var S_tD: sampler;
@group(1) @binding(20)
var T_tE: texture_2d<f32>;
@group(1) @binding(21)
var S_tE: sampler;
@group(1) @binding(22)
var T_tG: texture_2d<f32>;
@group(1) @binding(24)
var T_tH: texture_2d<f32>;
@group(1) @binding(25)
var S_tH: sampler;
var<private> oC: vec4<f32>;
var<private> oG: vec4<f32>;
var<private> o: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn sat(x: f32) -> f32 {
    var x_1: f32;

    x_1 = x;
    let _e2 = x_1;
    return clamp(_e2, 0f, 1f);
}

fn ray(uv: vec2<f32>) -> vec3<f32> {
    var uv_1: vec2<f32>;
    var n: vec2<f32>;

    uv_1 = uv;
    let _e10 = uv_1;
    let _e16 = global.uTan;
    n = (((_e10 * 2f) - vec2(1f)) * _e16);
    let _e19 = global.uF;
    let _e20 = n;
    let _e22 = global.uR;
    let _e25 = n;
    let _e27 = global.uU;
    return normalize(((_e19 + (_e20.x * _e22)) + (_e25.y * _e27)));
}

fn clouds(uv_2: vec2<f32>, low: vec2<f32>, jit: vec2<f32>, z: f32, mv: vec2<f32>, k: f32) -> vec4<f32> {
    var uv_3: vec2<f32>;
    var low_1: vec2<f32>;
    var jit_1: vec2<f32>;
    var z_1: f32;
    var mv_1: vec2<f32>;
    var k_1: f32;
    var wp: vec3<f32>;
    var v: vec3<f32>;
    var f: f32;
    var hu: vec2<f32>;
    var bad: bool;
    var p: vec2<f32>;
    var c: vec2<f32>;
    var g: vec2<f32>;
    var w0_: vec2<f32>;
    var w1_: vec2<f32>;
    var w2_: vec2<f32>;
    var w3_: vec2<f32>;
    var w: vec2<f32>;
    var a: vec2<f32>;
    var b: vec2<f32>;
    var e: vec2<f32>;
    var old: vec4<f32>;
    var lp: vec2<f32>;
    var ip: vec2<i32>;
    var m1_: vec4<f32> = vec4(0f);
    var m2_: vec4<f32> = vec4(0f);
    var cur: vec4<f32> = vec4(0f);
    var ws: f32 = 0f;
    var y: i32 = -1i;
    var x_2: i32;
    var q: vec2<i32>;
    var s: vec4<f32>;
    var d: vec2<f32>;
    var w_1: f32;
    var sg: vec4<f32>;
    var local: vec4<f32>;

    uv_3 = uv_2;
    low_1 = low;
    jit_1 = jit;
    z_1 = z;
    mv_1 = mv;
    k_1 = k;
    let _e31 = global.uCam;
    let _e32 = uv_3;
    let _e33 = ray(_e32);
    let _e34 = z_1;
    wp = (_e31 + (_e33 * _e34));
    let _e38 = wp;
    let _e40 = mv_1;
    let _e41 = (_e38.xz - _e40);
    wp.x = _e41.x;
    wp.z = _e41.y;
    let _e46 = wp;
    let _e47 = global.pCam;
    v = (_e46 - _e47);
    let _e50 = v;
    let _e51 = global.pF;
    f = dot(_e50, _e51);
    let _e54 = v;
    let _e55 = global.pR;
    let _e57 = v;
    let _e58 = global.pU;
    let _e61 = f;
    let _e64 = global.pTan;
    hu = ((((vec2<f32>(dot(_e54, _e55), dot(_e57, _e58)) / vec2(_e61)) / _e64) * 0.5f) + vec2(0.5f));
    let _e72 = global.uReset;
    let _e75 = f;
    let _e79 = hu;
    bad = (((_e72 > 0.5f) || (_e75 < 0f)) || any((abs((_e79 - vec2(0.5f))) > vec2(0.5f))));
    let _e90 = hu;
    let _e91 = global.uRes;
    p = (_e90 * _e91);
    let _e94 = p;
    c = (floor((_e94 - vec2(0.5f))) + vec2(0.5f));
    let _e103 = p;
    let _e104 = c;
    g = (_e103 - _e104);
    let _e107 = g;
    let _e109 = g;
    let _e112 = g;
    w0_ = (_e107 * (vec2(-0.5f) + (_e109 * (vec2(1f) - (0.5f * _e112)))));
    let _e122 = g;
    let _e123 = g;
    let _e127 = g;
    w1_ = (vec2(1f) + ((_e122 * _e123) * (vec2(-2.5f) + (1.5f * _e127))));
    let _e135 = g;
    let _e137 = g;
    let _e140 = g;
    w2_ = (_e135 * (vec2(0.5f) + (_e137 * (vec2(2f) - (1.5f * _e140)))));
    let _e149 = g;
    let _e150 = g;
    let _e154 = g;
    w3_ = ((_e149 * _e150) * (vec2(-0.5f) + (0.5f * _e154)));
    let _e160 = w1_;
    let _e161 = w2_;
    w = (_e160 + _e161);
    let _e164 = c;
    let _e168 = global.uRes;
    a = ((_e164 - vec2(1f)) / _e168);
    let _e171 = c;
    let _e172 = w2_;
    let _e173 = w;
    let _e176 = global.uRes;
    b = ((_e171 + (_e172 / _e173)) / _e176);
    let _e179 = c;
    let _e183 = global.uRes;
    e = ((_e179 + vec2(2f)) / _e183);
    let _e186 = b;
    let _e188 = textureSampleLevel(T_tH, S_tH, _e186, 0f);
    let _e189 = w;
    let _e192 = w;
    let _e195 = a;
    let _e197 = b;
    let _e201 = textureSampleLevel(T_tH, S_tH, vec2<f32>(_e195.x, _e197.y), 0f);
    let _e202 = w0_;
    let _e205 = w;
    let _e209 = e;
    let _e211 = b;
    let _e215 = textureSampleLevel(T_tH, S_tH, vec2<f32>(_e209.x, _e211.y), 0f);
    let _e216 = w3_;
    let _e219 = w;
    let _e223 = b;
    let _e225 = a;
    let _e229 = textureSampleLevel(T_tH, S_tH, vec2<f32>(_e223.x, _e225.y), 0f);
    let _e230 = w;
    let _e233 = w0_;
    let _e237 = b;
    let _e239 = e;
    let _e243 = textureSampleLevel(T_tH, S_tH, vec2<f32>(_e237.x, _e239.y), 0f);
    let _e244 = w;
    let _e247 = w3_;
    let _e251 = w;
    let _e253 = w;
    let _e256 = w0_;
    let _e258 = w3_;
    let _e261 = w;
    let _e265 = w;
    let _e267 = w0_;
    let _e269 = w3_;
    old = (((((((_e188 * _e189.x) * _e192.y) + ((_e201 * _e202.x) * _e205.y)) + ((_e215 * _e216.x) * _e219.y)) + ((_e229 * _e230.x) * _e233.y)) + ((_e243 * _e244.x) * _e247.y)) / vec4((((_e251.x * _e253.y) + ((_e256.x + _e258.x) * _e261.y)) + (_e265.x * (_e267.y + _e269.y)))));
    let _e277 = k_1;
    let _e280 = bad;
    if ((_e277 < 0f) && !(_e280)) {
        let _e283 = old;
        return max(_e283, vec4(0f));
    }
    let _e287 = uv_3;
    let _e288 = low_1;
    let _e290 = jit_1;
    lp = ((_e287 * _e288) - _e290);
    let _e293 = lp;
    ip = vec2<i32>(floor(_e293));
    loop {
        let _e310 = y;
        if !((_e310 < 2i)) {
            break;
        }
        x_2 = -1i;
        loop {
            let _e319 = x_2;
            if !((_e319 < 2i)) {
                break;
            }
            {
                let _e326 = ip;
                let _e327 = x_2;
                let _e328 = y;
                let _e333 = low_1;
                q = clamp((_e326 + vec2<i32>(_e327, _e328)), vec2(0i), (vec2<i32>(_e333) - vec2(1i)));
                let _e340 = q;
                let _e342 = textureLoad(T_tC, _e340, 0i);
                s = _e342;
                let _e344 = m1_;
                let _e345 = s;
                m1_ = (_e344 + _e345);
                let _e347 = m2_;
                let _e348 = s;
                let _e349 = s;
                m2_ = (_e347 + (_e348 * _e349));
                let _e352 = ip;
                let _e353 = x_2;
                let _e354 = y;
                let _e361 = lp;
                d = ((vec2<f32>((_e352 + vec2<i32>(_e353, _e354))) + vec2(0.5f)) - _e361);
                let _e364 = d;
                let _e365 = d;
                w_1 = exp((-(dot(_e364, _e365)) * 3.6f));
                let _e372 = cur;
                let _e373 = s;
                let _e374 = w_1;
                cur = (_e372 + (_e373 * _e374));
                let _e377 = ws;
                let _e378 = w_1;
                ws = (_e377 + _e378);
            }
            continuing {
                let _e323 = x_2;
                x_2 = (_e323 + 1i);
            }
        }
        continuing {
            let _e314 = y;
            y = (_e314 + 1i);
        }
    }
    let _e380 = cur;
    let _e381 = ws;
    cur = (_e380 / vec4(_e381));
    let _e384 = m1_;
    m1_ = (_e384 / vec4(9f));
    let _e388 = m2_;
    let _e392 = m1_;
    let _e393 = m1_;
    sg = ((sqrt(max(((_e388 / vec4(9f)) - (_e392 * _e393)), vec4(0f))) * 1.35f) + vec4(0.004f));
    let _e406 = bad;
    if _e406 {
        let _e407 = cur;
        local = _e407;
    } else {
        let _e408 = old;
        let _e409 = m1_;
        let _e410 = sg;
        let _e412 = m1_;
        let _e413 = sg;
        let _e416 = cur;
        let _e417 = k_1;
        local = mix(clamp(_e408, (_e409 - _e410), (_e412 + _e413)), _e416, vec4(_e417));
    }
    let _e421 = local;
    return _e421;
}

fn ground(uv_4: vec2<f32>, low_2: vec2<f32>, jit_2: vec2<f32>, z_2: f32, mv_2: vec2<f32>, k_2: f32) -> vec4<f32> {
    var uv_5: vec2<f32>;
    var low_3: vec2<f32>;
    var jit_3: vec2<f32>;
    var z_3: f32;
    var mv_3: vec2<f32>;
    var k_3: f32;
    var wp_1: vec3<f32>;
    var v_1: vec3<f32>;
    var f_1: f32;
    var hu_1: vec2<f32>;
    var bad_1: bool;
    var p_1: vec2<f32>;
    var c_1: vec2<f32>;
    var g_1: vec2<f32>;
    var w0_1: vec2<f32>;
    var w1_1: vec2<f32>;
    var w2_1: vec2<f32>;
    var w3_1: vec2<f32>;
    var w_2: vec2<f32>;
    var a_1: vec2<f32>;
    var b_1: vec2<f32>;
    var e_1: vec2<f32>;
    var old_1: vec4<f32>;
    var lp_1: vec2<f32>;
    var ip_1: vec2<i32>;
    var m1_1: vec4<f32> = vec4(0f);
    var m2_1: vec4<f32> = vec4(0f);
    var cur_1: vec4<f32> = vec4(0f);
    var ws_1: f32 = 0f;
    var y_1: i32 = -1i;
    var x_3: i32;
    var q_1: vec2<i32>;
    var s_1: vec4<f32>;
    var d_1: vec2<f32>;
    var w_3: f32;
    var sg_1: vec4<f32>;
    var local_1: vec4<f32>;

    uv_5 = uv_4;
    low_3 = low_2;
    jit_3 = jit_2;
    z_3 = z_2;
    mv_3 = mv_2;
    k_3 = k_2;
    let _e31 = global.uCam;
    let _e32 = uv_5;
    let _e33 = ray(_e32);
    let _e34 = z_3;
    wp_1 = (_e31 + (_e33 * _e34));
    let _e38 = wp_1;
    let _e40 = mv_3;
    let _e41 = (_e38.xz - _e40);
    wp_1.x = _e41.x;
    wp_1.z = _e41.y;
    let _e46 = wp_1;
    let _e47 = global.pCam;
    v_1 = (_e46 - _e47);
    let _e50 = v_1;
    let _e51 = global.pF;
    f_1 = dot(_e50, _e51);
    let _e54 = v_1;
    let _e55 = global.pR;
    let _e57 = v_1;
    let _e58 = global.pU;
    let _e61 = f_1;
    let _e64 = global.pTan;
    hu_1 = ((((vec2<f32>(dot(_e54, _e55), dot(_e57, _e58)) / vec2(_e61)) / _e64) * 0.5f) + vec2(0.5f));
    let _e72 = global.uReset;
    let _e75 = f_1;
    let _e79 = hu_1;
    bad_1 = (((_e72 > 0.5f) || (_e75 < 0f)) || any((abs((_e79 - vec2(0.5f))) > vec2(0.5f))));
    let _e90 = hu_1;
    let _e91 = global.uRes;
    p_1 = (_e90 * _e91);
    let _e94 = p_1;
    c_1 = (floor((_e94 - vec2(0.5f))) + vec2(0.5f));
    let _e103 = p_1;
    let _e104 = c_1;
    g_1 = (_e103 - _e104);
    let _e107 = g_1;
    let _e109 = g_1;
    let _e112 = g_1;
    w0_1 = (_e107 * (vec2(-0.5f) + (_e109 * (vec2(1f) - (0.5f * _e112)))));
    let _e122 = g_1;
    let _e123 = g_1;
    let _e127 = g_1;
    w1_1 = (vec2(1f) + ((_e122 * _e123) * (vec2(-2.5f) + (1.5f * _e127))));
    let _e135 = g_1;
    let _e137 = g_1;
    let _e140 = g_1;
    w2_1 = (_e135 * (vec2(0.5f) + (_e137 * (vec2(2f) - (1.5f * _e140)))));
    let _e149 = g_1;
    let _e150 = g_1;
    let _e154 = g_1;
    w3_1 = ((_e149 * _e150) * (vec2(-0.5f) + (0.5f * _e154)));
    let _e160 = w1_1;
    let _e161 = w2_1;
    w_2 = (_e160 + _e161);
    let _e164 = c_1;
    let _e168 = global.uRes;
    a_1 = ((_e164 - vec2(1f)) / _e168);
    let _e171 = c_1;
    let _e172 = w2_1;
    let _e173 = w_2;
    let _e176 = global.uRes;
    b_1 = ((_e171 + (_e172 / _e173)) / _e176);
    let _e179 = c_1;
    let _e183 = global.uRes;
    e_1 = ((_e179 + vec2(2f)) / _e183);
    let _e186 = b_1;
    let _e188 = textureSampleLevel(T_tE, S_tE, _e186, 0f);
    let _e189 = w_2;
    let _e192 = w_2;
    let _e195 = a_1;
    let _e197 = b_1;
    let _e201 = textureSampleLevel(T_tE, S_tE, vec2<f32>(_e195.x, _e197.y), 0f);
    let _e202 = w0_1;
    let _e205 = w_2;
    let _e209 = e_1;
    let _e211 = b_1;
    let _e215 = textureSampleLevel(T_tE, S_tE, vec2<f32>(_e209.x, _e211.y), 0f);
    let _e216 = w3_1;
    let _e219 = w_2;
    let _e223 = b_1;
    let _e225 = a_1;
    let _e229 = textureSampleLevel(T_tE, S_tE, vec2<f32>(_e223.x, _e225.y), 0f);
    let _e230 = w_2;
    let _e233 = w0_1;
    let _e237 = b_1;
    let _e239 = e_1;
    let _e243 = textureSampleLevel(T_tE, S_tE, vec2<f32>(_e237.x, _e239.y), 0f);
    let _e244 = w_2;
    let _e247 = w3_1;
    let _e251 = w_2;
    let _e253 = w_2;
    let _e256 = w0_1;
    let _e258 = w3_1;
    let _e261 = w_2;
    let _e265 = w_2;
    let _e267 = w0_1;
    let _e269 = w3_1;
    old_1 = (((((((_e188 * _e189.x) * _e192.y) + ((_e201 * _e202.x) * _e205.y)) + ((_e215 * _e216.x) * _e219.y)) + ((_e229 * _e230.x) * _e233.y)) + ((_e243 * _e244.x) * _e247.y)) / vec4((((_e251.x * _e253.y) + ((_e256.x + _e258.x) * _e261.y)) + (_e265.x * (_e267.y + _e269.y)))));
    let _e277 = k_3;
    let _e280 = bad_1;
    if ((_e277 < 0f) && !(_e280)) {
        let _e283 = old_1;
        return max(_e283, vec4(0f));
    }
    let _e287 = uv_5;
    let _e288 = low_3;
    let _e290 = jit_3;
    lp_1 = ((_e287 * _e288) - _e290);
    let _e293 = lp_1;
    ip_1 = vec2<i32>(floor(_e293));
    loop {
        let _e310 = y_1;
        if !((_e310 < 2i)) {
            break;
        }
        x_3 = -1i;
        loop {
            let _e319 = x_3;
            if !((_e319 < 2i)) {
                break;
            }
            {
                let _e326 = ip_1;
                let _e327 = x_3;
                let _e328 = y_1;
                let _e333 = low_3;
                q_1 = clamp((_e326 + vec2<i32>(_e327, _e328)), vec2(0i), (vec2<i32>(_e333) - vec2(1i)));
                let _e340 = q_1;
                let _e342 = textureLoad(T_tG, _e340, 0i);
                s_1 = _e342;
                let _e344 = m1_1;
                let _e345 = s_1;
                m1_1 = (_e344 + _e345);
                let _e347 = m2_1;
                let _e348 = s_1;
                let _e349 = s_1;
                m2_1 = (_e347 + (_e348 * _e349));
                let _e352 = ip_1;
                let _e353 = x_3;
                let _e354 = y_1;
                let _e361 = lp_1;
                d_1 = ((vec2<f32>((_e352 + vec2<i32>(_e353, _e354))) + vec2(0.5f)) - _e361);
                let _e364 = d_1;
                let _e365 = d_1;
                w_3 = exp((-(dot(_e364, _e365)) * 3.6f));
                let _e372 = cur_1;
                let _e373 = s_1;
                let _e374 = w_3;
                cur_1 = (_e372 + (_e373 * _e374));
                let _e377 = ws_1;
                let _e378 = w_3;
                ws_1 = (_e377 + _e378);
            }
            continuing {
                let _e323 = x_3;
                x_3 = (_e323 + 1i);
            }
        }
        continuing {
            let _e314 = y_1;
            y_1 = (_e314 + 1i);
        }
    }
    let _e380 = cur_1;
    let _e381 = ws_1;
    cur_1 = (_e380 / vec4(_e381));
    let _e384 = m1_1;
    m1_1 = (_e384 / vec4(9f));
    let _e388 = m2_1;
    let _e392 = m1_1;
    let _e393 = m1_1;
    sg_1 = ((sqrt(max(((_e388 / vec4(9f)) - (_e392 * _e393)), vec4(0f))) * 1.35f) + vec4(0.004f));
    let _e406 = bad_1;
    if _e406 {
        let _e407 = cur_1;
        local_1 = _e407;
    } else {
        let _e408 = old_1;
        let _e409 = m1_1;
        let _e410 = sg_1;
        let _e412 = m1_1;
        let _e413 = sg_1;
        let _e416 = cur_1;
        let _e417 = k_3;
        local_1 = mix(clamp(_e408, (_e409 - _e410), (_e412 + _e413)), _e416, vec4(_e417));
    }
    let _e421 = local_1;
    return _e421;
}

fn main_1() {
    var uv_6: vec2<f32>;
    var nd: vec2<f32>;
    var za: f32;
    var local_2: f32;
    var local_3: f32;
    var local_4: f32;
    var x_4: vec3<f32>;

    let _e19 = gl_FragCoord_1;
    let _e21 = global.uRes;
    uv_6 = (_e19.xy / _e21);
    let _e24 = uv_6;
    let _e25 = global.uLow;
    let _e27 = global.uJitC;
    nd = (fract(((_e24 * _e25) - _e27)) - vec2(0.5f));
    let _e34 = gl_FragCoord_1;
    let _e38 = textureLoad(T_tG, vec2<i32>(_e34.xy), 0i);
    za = _e38.w;
    let _e41 = uv_6;
    let _e42 = global.uLow;
    let _e43 = global.uJitC;
    let _e44 = uv_6;
    let _e46 = textureSampleLevel(T_tD, S_tD, _e44, 0f);
    let _e48 = global.uMove;
    let _e49 = global.uKeep;
    if (_e49 > 0.5f) {
        local_2 = -1f;
    } else {
        let _e55 = nd;
        let _e56 = nd;
        local_2 = mix(0.05f, 0.16f, exp((-(dot(_e55, _e56)) * 5f)));
    }
    let _e64 = local_2;
    let _e65 = clouds(_e41, _e42, _e43, _e46.x, _e48, _e64);
    oC = _e65;
    let _e66 = uv_6;
    let _e67 = global.uRes;
    let _e68 = global.uJit;
    let _e69 = za;
    let _e73 = za;
    if (_e73 < 0f) {
        local_4 = 0.34f;
    } else {
        let _e77 = za;
        if (_e77 > 499f) {
            local_3 = 0.14f;
        } else {
            local_3 = 0.06f;
        }
        let _e83 = local_3;
        local_4 = _e83;
    }
    let _e85 = local_4;
    let _e86 = ground(_e66, _e67, _e68, abs(_e69), vec2(0f), _e85);
    oG = _e86;
    let _e87 = oG;
    let _e90 = oC;
    let _e94 = oC;
    x_4 = (max(((_e87.xyz * (1f - _e90.w)) + _e94.xyz), vec3(0f)) * 1.06f);
    let _e103 = x_4;
    let _e107 = x_4;
    let _e122 = x_4;
    x_4 = mix(_e103, (vec3(0.7f) + (0.3f * (vec3(1f) - exp((-((_e107 - vec3(0.7f))) / vec3(0.3f)))))), step(vec3(0.7f), _e122));
    let _e126 = x_4;
    x_4 = pow(_e126, vec3(0.45454544f));
    let _e130 = x_4;
    let _e137 = x_4;
    x_4 = mix(vec3(dot(_e130, vec3<f32>(0.3f, 0.59f, 0.11f))), _e137, vec3(1.1f));
    let _e141 = x_4;
    let _e146 = clamp(_e141, vec3(0f), vec3(1f));
    let _e148 = oG;
    let _e152 = oC;
    let _e158 = oG;
    let _e164 = sat(((_e158.w - 500f) / 100f));
    o = vec4<f32>(_e146.x, _e146.y, _e146.z, ((step(499f, _e148.w) * (1f - _e152.w)) * (1f - (0.8f * _e164))));
    return;
}

@fragment
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e3 = oC;
    let _e5 = oG;
    let _e7 = o;
    return FragmentOutput(_e3, _e5, _e7);
}

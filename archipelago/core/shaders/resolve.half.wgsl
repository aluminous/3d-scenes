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
var<private> gl_FragCoord_1_: vec4<f32>;

fn sat(x: f32) -> f32 {
    var x_1_: f32;

    x_1_ = x;
    let _e2_ = x_1_;
    return clamp(_e2_, 0f, 1f);
}

fn ray(uv: vec2<f32>) -> vec3<f32> {
    var uv_1_: vec2<f32>;
    var n: vec2<f32>;

    uv_1_ = uv;
    let _e10_ = uv_1_;
    let _e16_ = global.uTan;
    n = (((_e10_ * 2f) - vec2(1f)) * _e16_);
    let _e19_ = global.uF;
    let _e20_ = n;
    let _e22_ = global.uR;
    let _e25_ = n;
    let _e27_ = global.uU;
    return normalize(((_e19_ + (_e20_.x * _e22_)) + (_e25_.y * _e27_)));
}

fn clouds(uv_2_: vec2<f32>, low: vec2<f32>, jit: vec2<f32>, z: f32, mv: vec2<f32>, k: f32) -> vec4<f32> {
    var uv_3_: vec2<f32>;
    var low_1_: vec2<f32>;
    var jit_1_: vec2<f32>;
    var z_1_: f32;
    var mv_1_: vec2<f32>;
    var k_1_: f32;
    var wp: vec3<f32>;
    var v: vec3<f32>;
    var f: f32;
    var hu: vec2<f32>;
    var bad: bool;
    var p: vec2<f32>;
    var c: vec2<f32>;
    var g: vec2<f16>;
    var w0_: vec2<f16>;
    var w1_: vec2<f16>;
    var w2_: vec2<f16>;
    var w3_: vec2<f16>;
    var w: vec2<f16>;
    var a: vec2<f32>;
    var b: vec2<f32>;
    var e: vec2<f32>;
    var old: vec4<f16>;
    var lp: vec2<f32>;
    var ip: vec2<i32>;
    var m1_: vec4<f32> = vec4(0f);
    var m2_: vec4<f32> = vec4(0f);
    var cur: vec4<f16> = vec4(0h);
    var ws: f16 = 0h;
    var y: i32 = -1i;
    var x_2_: i32;
    var q: vec2<i32>;
    var s: vec4<f32>;
    var d: vec2<f16>;
    var w_1_: f16;
    var sg: vec4<f32>;
    var local: vec4<f32>;
    var local_1: bool;
    var local_2: bool;
    var local_3: bool;

    uv_3_ = uv_2_;
    low_1_ = low;
    jit_1_ = jit;
    z_1_ = z;
    mv_1_ = mv;
    k_1_ = k;
    let _e127 = global.uCam;
    let _e128 = uv_3_;
    let _e49 = ray(_e128);
    let _e129 = z_1_;
    wp = (_e127 + (_e49 * _e129));
    let _e132 = wp;
    let _e133 = mv_1_;
    let _e135 = (_e132.xz - _e133);
    wp.x = _e135.x;
    wp.z = _e135.y;
    let _e140 = wp;
    let _e142 = global.pCam;
    v = (_e140 - _e142);
    let _e144 = v;
    let _e146 = global.pF;
    f = dot(_e144, _e146);
    let _e148 = v;
    let _e150 = global.pR;
    let _e151 = v;
    let _e153 = global.pU;
    let _e154 = f;
    let _e156 = global.pTan;
    hu = ((((vec2<f32>(dot(_e148, _e150), dot(_e151, _e153)) / vec2(_e154)) / _e156) * 0.5f) + vec2(0.5f));
    let _e167 = global.uReset;
    let _e168 = f;
    let _e169 = hu;
    if !((_e167 > 0.5f)) {
        local_1 = (_e168 < 0f);
    } else {
        local_1 = true;
    }
    let _e173 = local_1;
    if !(_e173) {
        local_2 = any((abs((_e169 - vec2(0.5f))) > vec2(0.5f)));
    } else {
        local_2 = true;
    }
    let _e181 = local_2;
    bad = _e181;
    let _e182 = hu;
    let _e184 = global.uRes;
    p = (_e182 * _e184);
    let _e186 = p;
    c = (floor((_e186 - vec2(0.5f))) + vec2(0.5f));
    let _e192 = p;
    let _e193 = c;
    g = vec2<f16>((_e192 - _e193));
    let _e196 = g;
    let _e197 = g;
    let _e198 = g;
    w0_ = (_e196 * (vec2(-0.5h) + (_e197 * (vec2(1h) - (0.5h * _e198)))));
    let _e206 = g;
    let _e207 = g;
    let _e208 = g;
    w1_ = (vec2(1h) + ((_e206 * _e207) * (vec2(-2.5h) + (1.5h * _e208))));
    let _e216 = g;
    let _e217 = g;
    let _e218 = g;
    w2_ = (_e216 * (vec2(0.5h) + (_e217 * (vec2(2h) - (1.5h * _e218)))));
    let _e226 = g;
    let _e227 = g;
    let _e228 = g;
    w3_ = ((_e226 * _e227) * (vec2(-0.5h) + (0.5h * _e228)));
    let _e234 = w1_;
    let _e235 = w2_;
    w = (_e234 + _e235);
    let _e237 = c;
    let _e239 = global.uRes;
    a = ((_e237 - vec2(1f)) / _e239);
    let _e243 = c;
    let _e244 = w2_;
    let _e245 = w;
    let _e247 = global.uRes;
    b = ((_e243 + vec2<f32>((_e244 / _e245))) / _e247);
    let _e252 = c;
    let _e254 = global.uRes;
    e = ((_e252 + vec2(2f)) / _e254);
    let _e258 = b;
    let _e259 = textureSampleLevel(T_tH, S_tH, _e258, 0f);
    let _e261 = w;
    let _e262 = w;
    let _e263 = a;
    let _e264 = b;
    let _e268 = textureSampleLevel(T_tH, S_tH, vec2<f32>(_e263.x, _e264.y), 0f);
    let _e270 = w0_;
    let _e271 = w;
    let _e272 = e;
    let _e273 = b;
    let _e277 = textureSampleLevel(T_tH, S_tH, vec2<f32>(_e272.x, _e273.y), 0f);
    let _e279 = w3_;
    let _e280 = w;
    let _e281 = b;
    let _e282 = a;
    let _e286 = textureSampleLevel(T_tH, S_tH, vec2<f32>(_e281.x, _e282.y), 0f);
    let _e288 = w;
    let _e289 = w0_;
    let _e290 = b;
    let _e291 = e;
    let _e295 = textureSampleLevel(T_tH, S_tH, vec2<f32>(_e290.x, _e291.y), 0f);
    let _e297 = w;
    let _e298 = w3_;
    let _e299 = w;
    let _e300 = w;
    let _e301 = w0_;
    let _e302 = w3_;
    let _e303 = w;
    let _e304 = w;
    let _e305 = w0_;
    let _e306 = w3_;
    old = (((((((vec4<f16>(_e259) * _e261.x) * _e262.y) + ((vec4<f16>(_e268) * _e270.x) * _e271.y)) + ((vec4<f16>(_e277) * _e279.x) * _e280.y)) + ((vec4<f16>(_e286) * _e288.x) * _e289.y)) + ((vec4<f16>(_e295) * _e297.x) * _e298.y)) / vec4((((_e299.x * _e300.y) + ((_e301.x + _e302.x) * _e303.y)) + (_e304.x * (_e305.y + _e306.y)))));
    let _e348 = k_1_;
    let _e349 = bad;
    if (_e348 < 0f) {
        local_3 = !(_e349);
    } else {
        local_3 = false;
    }
    let _e352 = local_3;
    if _e352 {
        let _e353 = old;
        return vec4<f32>(max(_e353, vec4(0h)));
    }
    let _e357 = uv_3_;
    let _e358 = low_1_;
    let _e359 = jit_1_;
    lp = ((_e357 * _e358) - _e359);
    let _e362 = lp;
    ip = vec2<i32>(floor(_e362));
    loop {
        let _e365 = y;
        if !((_e365 < 2i)) {
            break;
        }
        x_2_ = -1i;
        loop {
            let _e368 = x_2_;
            if !((_e368 < 2i)) {
                break;
            }
            {
                let _e371 = ip;
                let _e372 = x_2_;
                let _e373 = y;
                let _e374 = low_1_;
                q = clamp((_e371 + vec2<i32>(_e372, _e373)), vec2(0i), (vec2<i32>(_e374) - vec2(1i)));
                let _e382 = q;
                let _e383 = textureLoad(T_tC, _e382, 0i);
                s = _e383;
                let _e384 = m1_;
                let _e385 = s;
                m1_ = (_e384 + _e385);
                let _e387 = m2_;
                let _e388 = s;
                let _e389 = s;
                m2_ = (_e387 + (_e388 * _e389));
                let _e392 = ip;
                let _e393 = x_2_;
                let _e394 = y;
                let _e395 = lp;
                d = vec2<f16>(((vec2<f32>((_e392 + vec2<i32>(_e393, _e394))) + vec2(0.5f)) - _e395));
                let _e403 = d;
                let _e404 = d;
                w_1_ = exp((-(dot(_e403, _e404)) * 3.5996094h));
                let _e409 = cur;
                let _e410 = s;
                let _e411 = w_1_;
                cur = vec4<f16>((vec4<f32>(_e409) + (_e410 * f32(_e411))));
                let _e417 = ws;
                let _e418 = w_1_;
                ws = (_e417 + _e418);
            }
            continuing {
                let _e420 = x_2_;
                x_2_ = (_e420 + 1i);
            }
        }
        continuing {
            let _e422 = y;
            y = (_e422 + 1i);
        }
    }
    let _e424 = cur;
    let _e425 = ws;
    cur = (_e424 / vec4(_e425));
    let _e428 = m1_;
    m1_ = (_e428 / vec4(9f));
    let _e431 = m2_;
    let _e432 = m1_;
    let _e433 = m1_;
    sg = ((sqrt(max(((_e431 / vec4(9f)) - (_e432 * _e433)), vec4(0f))) * 1.35f) + vec4(0.004f));
    let _e444 = bad;
    if _e444 {
        let _e445 = cur;
        local = vec4<f32>(_e445);
    } else {
        let _e447 = old;
        let _e448 = m1_;
        let _e449 = sg;
        let _e450 = m1_;
        let _e451 = sg;
        let _e452 = cur;
        let _e453 = k_1_;
        local = mix(clamp(vec4<f32>(_e447), (_e448 - _e449), (_e450 + _e451)), vec4<f32>(_e452), vec4(_e453));
    }
    let _e461 = local;
    return _e461;
}

fn ground(uv_4_: vec2<f32>, low_2_: vec2<f32>, jit_2_: vec2<f32>, z_2_: f32, mv_2_: vec2<f32>, k_2_: f32) -> vec4<f32> {
    var uv_5_: vec2<f32>;
    var low_3_: vec2<f32>;
    var jit_3_: vec2<f32>;
    var z_3_: f32;
    var mv_3_: vec2<f32>;
    var k_3_: f32;
    var wp_1_: vec3<f32>;
    var v_1_: vec3<f32>;
    var f_1_: f32;
    var hu_1_: vec2<f32>;
    var bad_1_: bool;
    var p_1_: vec2<f32>;
    var c_1_: vec2<f32>;
    var g_1_: vec2<f16>;
    var w0_1_: vec2<f16>;
    var w1_1_: vec2<f16>;
    var w2_1_: vec2<f16>;
    var w3_1_: vec2<f16>;
    var w_2_: vec2<f16>;
    var a_1_: vec2<f32>;
    var b_1_: vec2<f32>;
    var e_1_: vec2<f32>;
    var old_1_: vec4<f16>;
    var lp_1_: vec2<f32>;
    var ip_1_: vec2<i32>;
    var m1_1_: vec4<f32> = vec4(0f);
    var m2_1_: vec4<f32> = vec4(0f);
    var cur_1_: vec4<f16> = vec4(0h);
    var ws_1_: f16 = 0h;
    var y_1_: i32 = -1i;
    var x_3_: i32;
    var q_1_: vec2<i32>;
    var s_1_: vec4<f32>;
    var d_1_: vec2<f16>;
    var w_3_: f16;
    var sg_1_: vec4<f32>;
    var local_1_: vec4<f32>;
    var local_4: bool;
    var local_5: bool;
    var local_6: bool;

    uv_5_ = uv_4_;
    low_3_ = low_2_;
    jit_3_ = jit_2_;
    z_3_ = z_2_;
    mv_3_ = mv_2_;
    k_3_ = k_2_;
    let _e127 = global.uCam;
    let _e128 = uv_5_;
    let _e49 = ray(_e128);
    let _e129 = z_3_;
    wp_1_ = (_e127 + (_e49 * _e129));
    let _e132 = wp_1_;
    let _e133 = mv_3_;
    let _e135 = (_e132.xz - _e133);
    wp_1_.x = _e135.x;
    wp_1_.z = _e135.y;
    let _e140 = wp_1_;
    let _e142 = global.pCam;
    v_1_ = (_e140 - _e142);
    let _e144 = v_1_;
    let _e146 = global.pF;
    f_1_ = dot(_e144, _e146);
    let _e148 = v_1_;
    let _e150 = global.pR;
    let _e151 = v_1_;
    let _e153 = global.pU;
    let _e154 = f_1_;
    let _e156 = global.pTan;
    hu_1_ = ((((vec2<f32>(dot(_e148, _e150), dot(_e151, _e153)) / vec2(_e154)) / _e156) * 0.5f) + vec2(0.5f));
    let _e167 = global.uReset;
    let _e168 = f_1_;
    let _e169 = hu_1_;
    if !((_e167 > 0.5f)) {
        local_4 = (_e168 < 0f);
    } else {
        local_4 = true;
    }
    let _e173 = local_4;
    if !(_e173) {
        local_5 = any((abs((_e169 - vec2(0.5f))) > vec2(0.5f)));
    } else {
        local_5 = true;
    }
    let _e181 = local_5;
    bad_1_ = _e181;
    let _e182 = hu_1_;
    let _e184 = global.uRes;
    p_1_ = (_e182 * _e184);
    let _e186 = p_1_;
    c_1_ = (floor((_e186 - vec2(0.5f))) + vec2(0.5f));
    let _e192 = p_1_;
    let _e193 = c_1_;
    g_1_ = vec2<f16>((_e192 - _e193));
    let _e196 = g_1_;
    let _e197 = g_1_;
    let _e198 = g_1_;
    w0_1_ = (_e196 * (vec2(-0.5h) + (_e197 * (vec2(1h) - (0.5h * _e198)))));
    let _e206 = g_1_;
    let _e207 = g_1_;
    let _e208 = g_1_;
    w1_1_ = (vec2(1h) + ((_e206 * _e207) * (vec2(-2.5h) + (1.5h * _e208))));
    let _e216 = g_1_;
    let _e217 = g_1_;
    let _e218 = g_1_;
    w2_1_ = (_e216 * (vec2(0.5h) + (_e217 * (vec2(2h) - (1.5h * _e218)))));
    let _e226 = g_1_;
    let _e227 = g_1_;
    let _e228 = g_1_;
    w3_1_ = ((_e226 * _e227) * (vec2(-0.5h) + (0.5h * _e228)));
    let _e234 = w1_1_;
    let _e235 = w2_1_;
    w_2_ = (_e234 + _e235);
    let _e237 = c_1_;
    let _e239 = global.uRes;
    a_1_ = ((_e237 - vec2(1f)) / _e239);
    let _e243 = c_1_;
    let _e244 = w2_1_;
    let _e245 = w_2_;
    let _e247 = global.uRes;
    b_1_ = ((_e243 + vec2<f32>((_e244 / _e245))) / _e247);
    let _e252 = c_1_;
    let _e254 = global.uRes;
    e_1_ = ((_e252 + vec2(2f)) / _e254);
    let _e258 = b_1_;
    let _e259 = textureSampleLevel(T_tE, S_tE, _e258, 0f);
    let _e261 = w_2_;
    let _e262 = w_2_;
    let _e263 = a_1_;
    let _e264 = b_1_;
    let _e268 = textureSampleLevel(T_tE, S_tE, vec2<f32>(_e263.x, _e264.y), 0f);
    let _e270 = w0_1_;
    let _e271 = w_2_;
    let _e272 = e_1_;
    let _e273 = b_1_;
    let _e277 = textureSampleLevel(T_tE, S_tE, vec2<f32>(_e272.x, _e273.y), 0f);
    let _e279 = w3_1_;
    let _e280 = w_2_;
    let _e281 = b_1_;
    let _e282 = a_1_;
    let _e286 = textureSampleLevel(T_tE, S_tE, vec2<f32>(_e281.x, _e282.y), 0f);
    let _e288 = w_2_;
    let _e289 = w0_1_;
    let _e290 = b_1_;
    let _e291 = e_1_;
    let _e295 = textureSampleLevel(T_tE, S_tE, vec2<f32>(_e290.x, _e291.y), 0f);
    let _e297 = w_2_;
    let _e298 = w3_1_;
    let _e299 = w_2_;
    let _e300 = w_2_;
    let _e301 = w0_1_;
    let _e302 = w3_1_;
    let _e303 = w_2_;
    let _e304 = w_2_;
    let _e305 = w0_1_;
    let _e306 = w3_1_;
    old_1_ = (((((((vec4<f16>(_e259) * _e261.x) * _e262.y) + ((vec4<f16>(_e268) * _e270.x) * _e271.y)) + ((vec4<f16>(_e277) * _e279.x) * _e280.y)) + ((vec4<f16>(_e286) * _e288.x) * _e289.y)) + ((vec4<f16>(_e295) * _e297.x) * _e298.y)) / vec4((((_e299.x * _e300.y) + ((_e301.x + _e302.x) * _e303.y)) + (_e304.x * (_e305.y + _e306.y)))));
    let _e348 = k_3_;
    let _e349 = bad_1_;
    if (_e348 < 0f) {
        local_6 = !(_e349);
    } else {
        local_6 = false;
    }
    let _e352 = local_6;
    if _e352 {
        let _e353 = old_1_;
        return vec4<f32>(max(_e353, vec4(0h)));
    }
    let _e357 = uv_5_;
    let _e358 = low_3_;
    let _e359 = jit_3_;
    lp_1_ = ((_e357 * _e358) - _e359);
    let _e362 = lp_1_;
    ip_1_ = vec2<i32>(floor(_e362));
    loop {
        let _e365 = y_1_;
        if !((_e365 < 2i)) {
            break;
        }
        x_3_ = -1i;
        loop {
            let _e368 = x_3_;
            if !((_e368 < 2i)) {
                break;
            }
            {
                let _e371 = ip_1_;
                let _e372 = x_3_;
                let _e373 = y_1_;
                let _e374 = low_3_;
                q_1_ = clamp((_e371 + vec2<i32>(_e372, _e373)), vec2(0i), (vec2<i32>(_e374) - vec2(1i)));
                let _e382 = q_1_;
                let _e383 = textureLoad(T_tG, _e382, 0i);
                s_1_ = _e383;
                let _e384 = m1_1_;
                let _e385 = s_1_;
                m1_1_ = (_e384 + _e385);
                let _e387 = m2_1_;
                let _e388 = s_1_;
                let _e389 = s_1_;
                m2_1_ = (_e387 + (_e388 * _e389));
                let _e392 = ip_1_;
                let _e393 = x_3_;
                let _e394 = y_1_;
                let _e395 = lp_1_;
                d_1_ = vec2<f16>(((vec2<f32>((_e392 + vec2<i32>(_e393, _e394))) + vec2(0.5f)) - _e395));
                let _e403 = d_1_;
                let _e404 = d_1_;
                w_3_ = exp((-(dot(_e403, _e404)) * 3.5996094h));
                let _e409 = cur_1_;
                let _e410 = s_1_;
                let _e411 = w_3_;
                cur_1_ = vec4<f16>((vec4<f32>(_e409) + (_e410 * f32(_e411))));
                let _e417 = ws_1_;
                let _e418 = w_3_;
                ws_1_ = (_e417 + _e418);
            }
            continuing {
                let _e420 = x_3_;
                x_3_ = (_e420 + 1i);
            }
        }
        continuing {
            let _e422 = y_1_;
            y_1_ = (_e422 + 1i);
        }
    }
    let _e424 = cur_1_;
    let _e425 = ws_1_;
    cur_1_ = (_e424 / vec4(_e425));
    let _e428 = m1_1_;
    m1_1_ = (_e428 / vec4(9f));
    let _e431 = m2_1_;
    let _e432 = m1_1_;
    let _e433 = m1_1_;
    sg_1_ = ((sqrt(max(((_e431 / vec4(9f)) - (_e432 * _e433)), vec4(0f))) * 1.35f) + vec4(0.004f));
    let _e444 = bad_1_;
    if _e444 {
        let _e445 = cur_1_;
        local_1_ = vec4<f32>(_e445);
    } else {
        let _e447 = old_1_;
        let _e448 = m1_1_;
        let _e449 = sg_1_;
        let _e450 = m1_1_;
        let _e451 = sg_1_;
        let _e452 = cur_1_;
        let _e453 = k_3_;
        local_1_ = mix(clamp(vec4<f32>(_e447), (_e448 - _e449), (_e450 + _e451)), vec4<f32>(_e452), vec4(_e453));
    }
    let _e461 = local_1_;
    return _e461;
}

fn main_1_() {
    var uv_6_: vec2<f32>;
    var nd: vec2<f32>;
    var za: f32;
    var local_2_: f32;
    var local_3_: f32;
    var local_4_: f32;
    var x_4_: vec3<f16>;

    let _e69 = gl_FragCoord_1_;
    let _e71 = global.uRes;
    uv_6_ = (_e69.xy / _e71);
    let _e74 = uv_6_;
    let _e76 = global.uLow;
    let _e78 = global.uJitC;
    nd = (fract(((_e74 * _e76) - _e78)) - vec2(0.5f));
    let _e84 = gl_FragCoord_1_;
    let _e87 = textureLoad(T_tG, vec2<i32>(_e84.xy), 0i);
    za = _e87.w;
    let _e89 = uv_6_;
    let _e91 = global.uLow;
    let _e93 = global.uJitC;
    let _e94 = uv_6_;
    let _e95 = textureSampleLevel(T_tD, S_tD, _e94, 0f);
    let _e97 = global.uMove;
    let _e99 = global.uKeep;
    if (_e99 > 0.5f) {
        local_2_ = -1f;
    } else {
        let _e101 = nd;
        let _e102 = nd;
        local_2_ = mix(0.05f, 0.16f, exp((-(dot(_e101, _e102)) * 5f)));
    }
    let _e108 = local_2_;
    let _e27 = clouds(_e89, _e91, _e93, _e95.x, _e97, _e108);
    oC = _e27;
    let _e110 = uv_6_;
    let _e112 = global.uRes;
    let _e114 = global.uJit;
    let _e115 = za;
    let _e116 = za;
    if (_e116 < 0f) {
        local_4_ = 0.34f;
    } else {
        let _e118 = za;
        if (_e118 > 499f) {
            local_3_ = 0.14f;
        } else {
            local_3_ = 0.06f;
        }
        let _e120 = local_3_;
        local_4_ = _e120;
    }
    let _e121 = local_4_;
    let _e37 = ground(_e110, _e112, _e114, abs(_e115), vec2(0f), _e121);
    oG = _e37;
    let _e124 = oG;
    let _e125 = oC;
    let _e126 = oC;
    x_4_ = vec3<f16>((max(((_e124.xyz * (1f - _e125.w)) + _e126.xyz), vec3(0f)) * 1.06f));
    let _e137 = x_4_;
    let _e138 = x_4_;
    let _e139 = x_4_;
    x_4_ = mix(_e137, (vec3(0.7001953h) + (0.30004883h * (vec3(1h) - exp((-((_e138 - vec3(0.7001953h))) / vec3(0.30004883h)))))), step(vec3(0.7001953h), _e139));
    let _e154 = x_4_;
    x_4_ = pow(_e154, vec3(0.45458984h));
    let _e157 = x_4_;
    let _e158 = x_4_;
    x_4_ = mix(vec3(dot(_e157, vec3<f16>(0.30004883h, 0.58984375h, 0.10998535h))), _e158, vec3(1.0996094h));
    let _e164 = x_4_;
    let _e167 = clamp(_e164, vec3(0h), vec3(1h));
    let _e168 = oG;
    let _e169 = oC;
    let _e170 = oG;
    let _e63 = sat(((_e170.w - 500f) / 100f));
    o = vec4<f32>(f32(_e167.x), f32(_e167.y), f32(_e167.z), ((step(499f, _e168.w) * (1f - _e169.w)) * (1f - (0.8f * _e63))));
    return;
}

@fragment
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1_ = gl_FragCoord;
    main_1_();
    let _e3_ = oC;
    let _e5_ = oG;
    let _e7_ = o;
    return FragmentOutput(_e3_, _e5_, _e7_);
}

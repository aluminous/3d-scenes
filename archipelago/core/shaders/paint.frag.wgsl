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
@group(1) @binding(2)
var T_tN: texture_2d<f32>;
@group(1) @binding(3)
var S_tN: sampler;
@group(1) @binding(22)
var T_tG: texture_2d<f32>;
@group(1) @binding(23)
var S_tG: sampler;
var<private> gl_FragCoord_1: vec4<f32>;
var<private> o: vec4<f32>;

fn FC() -> vec4<f32> {
    let _e3 = gl_FragCoord_1;
    let _e5 = global.uCan;
    let _e7 = gl_FragCoord_1;
    let _e10 = gl_FragCoord_1;
    let _e11 = _e10.zw;
    return vec4<f32>(_e3.x, (_e5.y - _e7.y), _e11.x, _e11.y);
}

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

fn ign(p: vec2<f32>) -> f32 {
    var p_1: vec2<f32>;

    p_1 = p;
    let _e3 = p_1;
    return fract((52.982918f * fract(dot(_e3, vec2<f32>(0.06711056f, 0.00583715f)))));
}

fn rotS(v: vec3<f32>) -> vec3<f32> {
    var v_1: vec3<f32>;
    var P: vec3<f32> = vec3<f32>(0f, 0.2425f, 0.9701f);
    var c: f32;
    var s: f32;

    v_1 = v;
    let _e9 = global.uSid;
    c = cos(_e9);
    let _e12 = global.uSid;
    s = sin(_e12);
    let _e15 = v_1;
    let _e16 = c;
    let _e18 = P;
    let _e19 = v_1;
    let _e21 = s;
    let _e24 = P;
    let _e25 = P;
    let _e26 = v_1;
    let _e30 = c;
    return (((_e15 * _e16) - (cross(_e18, _e19) * _e21)) + ((_e24 * dot(_e25, _e26)) * (1f - _e30)));
}

fn galaxy(d: vec3<f32>) -> vec3<f32> {
    var d_1: vec3<f32>;
    var G: vec3<f32> = vec3<f32>(0.7071102f, -0.16900244f, -0.68661f);
    var C: vec3<f32>;
    var E: vec3<f32>;
    var b: f32;
    var l: f32;
    var heart: f32;
    var q: vec2<f32>;
    var n1_: f32;
    var n2_: f32;
    var n3_: f32;
    var bb: f32;
    var w: f32;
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
    b = asin(clamp(dot(_e21, _e22), -1f, 1f));
    let _e29 = d_1;
    let _e30 = E;
    let _e32 = d_1;
    let _e33 = C;
    l = atan2(dot(_e29, _e30), dot(_e32, _e33));
    let _e37 = l;
    let _e39 = l;
    heart = exp(((-(_e37) * _e39) * 1.3f));
    let _e45 = l;
    let _e48 = b;
    q = vec2<f32>((_e45 / 6.28318f), (_e48 * 0.32f));
    let _e53 = q;
    let _e57 = textureSampleLevel(T_tN, S_tN, (_e53 * 2f), 0f);
    n1_ = _e57.x;
    let _e60 = q;
    let _e69 = textureSampleLevel(T_tN, S_tN, ((_e60 * vec2<f32>(5f, 5f)) + vec2(0.3f)), 0f);
    n2_ = _e69.x;
    let _e72 = q;
    let _e81 = textureSampleLevel(T_tN, S_tN, ((_e72 * vec2<f32>(9f, 9f)) + vec2(0.6f)), 0f);
    n3_ = _e81.w;
    let _e84 = b;
    let _e85 = n1_;
    bb = (_e84 + ((_e85 - 0.5f) * 0.16f));
    let _e94 = heart;
    w = mix(0.105f, 0.2f, _e94);
    let _e97 = bb;
    let _e99 = bb;
    let _e101 = w;
    let _e102 = w;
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
    let _e156 = q;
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

fn h4_(p_2: vec3<f32>) -> vec4<f32> {
    var p_3: vec3<f32>;
    var q_1: vec4<f32>;

    p_3 = p_2;
    let _e2 = p_3;
    q_1 = fract((vec4<f32>(_e2.xyzx) * vec4<f32>(0.1031f, 0.103f, 0.0973f, 0.1099f)));
    let _e13 = q_1;
    let _e14 = q_1;
    let _e15 = q_1;
    q_1 = (_e13 + vec4(dot(_e14, (_e15.wzxy + vec4(33.33f)))));
    let _e23 = q_1;
    let _e25 = q_1;
    let _e28 = q_1;
    return fract(((_e23.xxyz + _e25.yzzw) * _e28.zywx));
}

fn heavens(c_1: vec3<f32>, rd: vec3<f32>, vis: f32) -> vec3<f32> {
    var c_2: vec3<f32>;
    var rd_1: vec3<f32>;
    var vis_1: f32;
    var px: f32;
    var mn: f32;
    var mv: f32;
    var M: vec3<f32>;
    var mx: vec3<f32>;
    var my: vec3<f32>;
    var MR: f32 = 0.04f;
    var m: vec2<f32>;
    var r: f32;
    var front: f32;
    var disc: f32;
    var d_2: vec3<f32>;
    var sx: vec3<f32>;
    var sy: vec3<f32>;
    var a: vec3<f32>;
    var f: f32;
    var band_1: f32;
    var u: vec2<f32>;
    var local: f32;
    var local_1: f32;
    var local_2: f32;
    var dens: f32;
    var ext: f32;
    var wash: f32;
    var st: vec3<f32> = vec3(0f);
    var k: i32 = 0i;
    var local_3: f32;
    var local_4: f32;
    var N: f32;
    var i: vec2<f32>;
    var h: vec4<f32>;
    var g: vec4<f32>;
    var local_5: f32;
    var local_6: f32;
    var pr: f32;
    var v_2: vec2<f32>;
    var local_7: vec3<f32>;
    var local_8: vec3<f32>;
    var local_9: vec3<f32>;
    var local_10: vec3<f32>;
    var local_11: vec3<f32>;
    var e: vec3<f32>;
    var w_1: vec2<f32>;
    var local_12: f32;
    var mag: f32;
    var local_13: f32;
    var local_14: f32;
    var b_1: f32;
    var local_15: f32;
    var local_16: f32;
    var sz: f32;
    var r2_: f32;
    var local_17: f32;
    var tw: f32;
    var s_1: f32;
    var local_18: vec3<f32>;
    var local_19: vec3<f32>;
    var tc: vec3<f32>;
    var when: f32;
    var e_1: vec3<f32>;
    var w_2: vec3<f32>;
    var q_2: f32;
    var dd: f32;
    var z: f32;
    var nn: vec3<f32>;
    var s_2: vec2<f32>;
    var a1_: f32;
    var a2_: f32;
    var sea: f32;
    var cr: f32 = 0f;
    var k_1: i32 = 0i;
    var h_1: vec4<f32>;
    var e_2: vec2<f32>;
    var lt: f32;
    var mc: vec3<f32>;

    c_2 = c_1;
    rd_1 = rd;
    vis_1 = vis;
    let _e28 = global.uTan;
    let _e32 = global.uCan;
    px = ((_e28.y * 2f) / _e32.y);
    let _e37 = global.uCan;
    mn = max(1f, (_e37.y / 850f));
    let _e43 = global.uNight;
    let _e46 = global.uMoon;
    mv = (_e43 * smoothstep(-0.03f, 0.02f, _e46.y));
    let _e51 = global.uMoon;
    M = _e51;
    let _e57 = M;
    mx = normalize(cross(vec3<f32>(0f, 1f, 0f), _e57));
    let _e61 = M;
    let _e62 = mx;
    my = cross(_e61, _e62);
    let _e67 = rd_1;
    let _e68 = mx;
    let _e70 = rd_1;
    let _e71 = my;
    let _e74 = MR;
    m = (vec2<f32>(dot(_e67, _e68), dot(_e70, _e71)) / vec2(_e74));
    let _e78 = m;
    r = length(_e78);
    let _e82 = rd_1;
    let _e83 = M;
    front = step(0f, dot(_e82, _e83));
    let _e87 = front;
    let _e89 = px;
    let _e90 = MR;
    let _e94 = px;
    let _e95 = MR;
    let _e98 = r;
    let _e103 = mv;
    disc = ((_e87 * smoothstep((1f + (_e89 / _e90)), (1f - (_e94 / _e95)), _e98)) * smoothstep(0f, 0.35f, _e103));
    let _e107 = global.uDark;
    if (_e107 > 0.01f) {
        {
            let _e110 = rd_1;
            let _e111 = rotS(_e110);
            d_2 = _e111;
            let _e113 = global.uR;
            let _e114 = rotS(_e113);
            sx = _e114;
            let _e116 = global.uU;
            let _e117 = rotS(_e116);
            sy = _e117;
            let _e119 = d_2;
            a = abs(_e119);
            let _e123 = d_2;
            let _e124 = galaxy(_e123);
            band_1 = _e124.x;
            let _e128 = a;
            let _e130 = a;
            let _e133 = a;
            let _e135 = a;
            if ((_e128.x > _e130.y) && (_e133.x > _e135.z)) {
                {
                    let _e139 = d_2;
                    if (_e139.x > 0f) {
                        local = 0f;
                    } else {
                        local = 1f;
                    }
                    let _e146 = local;
                    f = _e146;
                    let _e147 = d_2;
                    let _e149 = a;
                    u = (_e147.yz / vec2(_e149.x));
                }
            } else {
                let _e153 = a;
                let _e155 = a;
                if (_e153.y > _e155.z) {
                    {
                        let _e158 = d_2;
                        if (_e158.y > 0f) {
                            local_1 = 2f;
                        } else {
                            local_1 = 3f;
                        }
                        let _e165 = local_1;
                        f = _e165;
                        let _e166 = d_2;
                        let _e168 = a;
                        u = (_e166.xz / vec2(_e168.y));
                    }
                } else {
                    {
                        let _e172 = d_2;
                        if (_e172.z > 0f) {
                            local_2 = 4f;
                        } else {
                            local_2 = 5f;
                        }
                        let _e179 = local_2;
                        f = _e179;
                        let _e180 = d_2;
                        let _e182 = a;
                        u = (_e180.xy / vec2(_e182.z));
                    }
                }
            }
            let _e187 = u;
            let _e188 = u;
            dens = pow((1f + dot(_e187, _e188)), -1.5f);
            let _e196 = rd_1;
            ext = smoothstep(0f, 0.3f, _e196.y);
            let _e202 = mv;
            let _e204 = rd_1;
            let _e205 = M;
            wash = (1f - ((0.7f * _e202) * exp((-(acos(clamp(dot(_e204, _e205), -1f, 1f))) * 3f))));
            loop {
                let _e223 = k;
                if !((_e223 < 3i)) {
                    break;
                }
                {
                    let _e230 = k;
                    if (_e230 == 0i) {
                        local_4 = 10f;
                    } else {
                        let _e234 = k;
                        if (_e234 == 1i) {
                            local_3 = 34f;
                        } else {
                            local_3 = 92f;
                        }
                        let _e240 = local_3;
                        local_4 = _e240;
                    }
                    let _e242 = local_4;
                    N = _e242;
                    let _e244 = u;
                    let _e245 = N;
                    i = floor((_e244 * _e245));
                    let _e249 = i;
                    let _e252 = (_e249 + vec2(200f));
                    let _e253 = f;
                    let _e256 = k;
                    let _e264 = h4_(vec3<f32>(_e252.x, _e252.y, ((_e253 * 7f) + (f32(_e256) * 31f))));
                    h = _e264;
                    let _e266 = i;
                    let _e270 = (_e266.yx + vec2(300f));
                    let _e271 = f;
                    let _e274 = k;
                    let _e284 = h4_(vec3<f32>(_e270.x, _e270.y, (((_e271 * 11f) + (f32(_e274) * 17f)) + 3f)));
                    g = _e284;
                    let _e286 = k;
                    if (_e286 == 0i) {
                        local_6 = 0.55f;
                    } else {
                        let _e290 = k;
                        if (_e290 == 1i) {
                            let _e295 = band_1;
                            local_5 = (0.6f + (0.5f * _e295));
                        } else {
                            let _e300 = band_1;
                            local_5 = (0.34f + (1.6f * _e300));
                        }
                        let _e304 = local_5;
                        local_6 = _e304;
                    }
                    let _e306 = local_6;
                    let _e307 = dens;
                    pr = ((_e306 * _e307) * 1.7f);
                    let _e312 = h;
                    let _e314 = pr;
                    if (_e312.z > _e314) {
                        continue;
                    }
                    let _e316 = i;
                    let _e321 = h;
                    let _e325 = N;
                    v_2 = (((_e316 + vec2(0.22f)) + (0.56f * _e321.xy)) / vec2(_e325));
                    let _e329 = f;
                    if (_e329 < 1f) {
                        let _e332 = v_2;
                        local_11 = vec3<f32>(1f, _e332.x, _e332.y);
                    } else {
                        let _e337 = f;
                        if (_e337 < 2f) {
                            let _e340 = v_2;
                            local_10 = vec3<f32>(-1f, _e340.x, _e340.y);
                        } else {
                            let _e345 = f;
                            if (_e345 < 3f) {
                                let _e348 = v_2;
                                let _e350 = v_2;
                                local_9 = vec3<f32>(_e348.x, 1f, _e350.y);
                            } else {
                                let _e354 = f;
                                if (_e354 < 4f) {
                                    let _e357 = v_2;
                                    let _e359 = v_2;
                                    local_8 = vec3<f32>(_e357.x, -1f, _e359.y);
                                } else {
                                    let _e363 = f;
                                    if (_e363 < 5f) {
                                        let _e366 = v_2;
                                        local_7 = vec3<f32>(_e366.x, _e366.y, 1f);
                                    } else {
                                        let _e371 = v_2;
                                        local_7 = vec3<f32>(_e371.x, _e371.y, -1f);
                                    }
                                    let _e377 = local_7;
                                    local_8 = _e377;
                                }
                                let _e379 = local_8;
                                local_9 = _e379;
                            }
                            let _e381 = local_9;
                            local_10 = _e381;
                        }
                        let _e383 = local_10;
                        local_11 = _e383;
                    }
                    let _e385 = local_11;
                    e = _e385;
                    let _e387 = e;
                    let _e389 = d_2;
                    e = (normalize(_e387) - _e389);
                    let _e391 = e;
                    let _e392 = sx;
                    let _e394 = e;
                    let _e395 = sy;
                    let _e398 = px;
                    let _e401 = mn;
                    w_1 = ((vec2<f32>(dot(_e391, _e392), dot(_e394, _e395)) / vec2(_e398)) / vec2(_e401));
                    let _e405 = h;
                    let _e407 = k;
                    if (_e407 == 0i) {
                        local_12 = 4f;
                    } else {
                        local_12 = 2.4f;
                    }
                    let _e413 = local_12;
                    mag = pow(_e405.w, _e413);
                    let _e416 = k;
                    if (_e416 == 0i) {
                        let _e421 = mag;
                        local_14 = (0.38f + (1.1f * _e421));
                    } else {
                        let _e424 = k;
                        if (_e424 == 1i) {
                            let _e429 = mag;
                            local_13 = (0.2f + (0.62f * _e429));
                        } else {
                            let _e434 = mag;
                            local_13 = (0.1f + (0.34f * _e434));
                        }
                        let _e438 = local_13;
                        local_14 = _e438;
                    }
                    let _e440 = local_14;
                    b_1 = _e440;
                    let _e442 = k;
                    if (_e442 == 0i) {
                        let _e447 = mag;
                        local_16 = (0.72f + (0.85f * _e447));
                    } else {
                        let _e450 = k;
                        if (_e450 == 1i) {
                            let _e455 = mag;
                            local_15 = (0.62f + (0.28f * _e455));
                        } else {
                            local_15 = 0.56f;
                        }
                        let _e460 = local_15;
                        local_16 = _e460;
                    }
                    let _e462 = local_16;
                    sz = _e462;
                    let _e464 = w_1;
                    let _e465 = w_1;
                    r2_ = dot(_e464, _e465);
                    let _e473 = rd_1;
                    let _e477 = k;
                    if (_e477 == 2i) {
                        local_17 = 0.5f;
                    } else {
                        local_17 = 1f;
                    }
                    let _e483 = local_17;
                    let _e486 = global.uT;
                    let _e489 = g;
                    let _e494 = g;
                    let _e502 = global.uT;
                    let _e505 = g;
                    let _e510 = g;
                    tw = (1f + ((mix(0.75f, 0.28f, smoothstep(0.1f, 0.8f, _e473.y)) * _e483) * ((0.6f * sin(((_e486 * (2.3f + (5f * _e489.x))) + (_e494.y * 40f)))) + (0.4f * sin(((_e502 * (6.1f + (7f * _e505.y))) + (_e510.x * 40f)))))));
                    let _e521 = r2_;
                    let _e523 = sz;
                    let _e524 = sz;
                    s_1 = exp((-(_e521) / (_e523 * _e524)));
                    let _e529 = k;
                    if (_e529 == 0i) {
                        let _e532 = s_1;
                        let _e533 = mag;
                        let _e535 = r2_;
                        let _e543 = w_1;
                        let _e549 = w_1;
                        let _e556 = w_1;
                        let _e562 = w_1;
                        let _e573 = mag;
                        s_1 = (_e532 + (_e533 * ((0.16f * exp((-(sqrt(_e535)) * 0.42f))) + ((0.38f * (exp(((-(abs(_e543.x)) * 2.2f) - (abs(_e549.y) * 0.3f))) + exp(((-(abs(_e556.y)) * 2.2f) - (abs(_e562.x) * 0.3f))))) * smoothstep(0.35f, 1f, _e573)))));
                    }
                    let _e579 = g;
                    if (_e579.z < 0.55f) {
                        let _e591 = g;
                        local_19 = mix(vec3<f32>(0.66f, 0.79f, 1f), vec3<f32>(0.93f, 0.96f, 1f), vec3(_e591.w));
                    } else {
                        let _e595 = g;
                        if (_e595.z < 0.85f) {
                            local_18 = vec3<f32>(1f, 0.95f, 0.84f);
                        } else {
                            let _e611 = g;
                            local_18 = mix(vec3<f32>(1f, 0.8f, 0.56f), vec3<f32>(1f, 0.66f, 0.5f), vec3(_e611.w));
                        }
                        let _e616 = local_18;
                        local_19 = _e616;
                    }
                    let _e618 = local_19;
                    tc = _e618;
                    let _e620 = k;
                    let _e626 = mag;
                    when = ((f32(_e620) * 0.26f) + (0.22f * (1f - _e626)));
                    let _e631 = st;
                    let _e632 = tc;
                    let _e633 = s_1;
                    let _e635 = b_1;
                    let _e637 = tw;
                    let _e641 = when;
                    let _e642 = when;
                    let _e645 = global.uDark;
                    st = (_e631 + ((((_e632 * _e633) * _e635) * max(_e637, 0.12f)) * smoothstep(_e641, (_e642 + 0.24f), _e645)));
                }
                continuing {
                    let _e227 = k;
                    k = (_e227 + 1i);
                }
            }
            let _e649 = c_2;
            let _e651 = c_2;
            let _e654 = st;
            let _e657 = ext;
            let _e659 = wash;
            let _e662 = disc;
            let _e665 = vis_1;
            c_2 = (_e649 + ((vec3(1f) - _e651) * min((((((_e654 * 1.3f) * _e657) * _e659) * (1f - _e662)) * _e665), vec3(1f))));
            let _e672 = global.uMa;
            if (_e672.w > 0.01f) {
                {
                    let _e676 = global.uMb;
                    let _e678 = global.uMa;
                    e_1 = (_e676.xyz - _e678.xyz);
                    let _e682 = rd_1;
                    let _e683 = global.uMa;
                    w_2 = (_e682 - _e683.xyz);
                    let _e687 = w_2;
                    let _e688 = e_1;
                    let _e690 = e_1;
                    let _e691 = e_1;
                    q_2 = clamp((dot(_e687, _e688) / dot(_e690, _e691)), 0f, 1f);
                    let _e698 = w_2;
                    let _e699 = e_1;
                    let _e700 = q_2;
                    let _e704 = px;
                    let _e706 = mn;
                    dd = ((length((_e698 - (_e699 * _e700))) / _e704) / _e706);
                    let _e709 = c_2;
                    let _e711 = c_2;
                    let _e719 = global.uMa;
                    let _e722 = vis_1;
                    let _e725 = q_2;
                    let _e730 = dd;
                    let _e732 = dd;
                    let _e736 = q_2;
                    c_2 = (_e709 + ((((((vec3(1f) - _e711) * vec3<f32>(1.1f, 1.15f, 1.2f)) * _e719.w) * _e722) * pow((1f - _e725), 1.4f)) * exp(((-(_e730) * _e732) / (2.2f - (1.6f * _e736))))));
                }
            }
        }
    }
    let _e743 = disc;
    if (_e743 > 0f) {
        {
            let _e748 = r;
            let _e749 = r;
            z = sqrt(max(0f, (1f - (_e748 * _e749))));
            let _e755 = m;
            let _e756 = z;
            nn = vec3<f32>(_e755.x, _e755.y, _e756);
            let _e761 = m;
            let _e763 = z;
            s_2 = (_e761 / vec2((1f + (_e763 * 0.55f))));
            let _e770 = s_2;
            let _e778 = textureSampleLevel(T_tN, S_tN, ((_e770 * 0.115f) + vec2<f32>(0.31f, 0.62f)), 1f);
            a1_ = _e778.x;
            let _e781 = s_2;
            let _e788 = textureSampleLevel(T_tN, S_tN, ((_e781 * 0.42f) + vec2(0.2f)), 1f);
            a2_ = _e788.w;
            let _e793 = a1_;
            let _e794 = a2_;
            let _e801 = s_2;
            sea = smoothstep(0.47f, 0.57f, ((_e793 + ((_e794 - 0.5f) * 0.22f)) + (0.05f * _e801.x)));
            loop {
                let _e811 = k_1;
                if !((_e811 < 4i)) {
                    break;
                }
                {
                    let _e818 = k_1;
                    let _e825 = h4_(vec3<f32>((f32(_e818) + 3f), 7f, 1f));
                    h_1 = _e825;
                    let _e827 = s_2;
                    let _e828 = h_1;
                    e_2 = (_e827 - ((_e828.xy - vec2(0.5f)) * 1.15f));
                    let _e837 = cr;
                    let _e840 = e_2;
                    let _e845 = h_1;
                    cr = (_e837 + (smoothstep(0.16f, 0.02f, length(_e840)) * (0.4f + (0.6f * _e845.z))));
                }
                continuing {
                    let _e815 = k_1;
                    k_1 = (_e815 + 1i);
                }
            }
            let _e853 = nn;
            lt = smoothstep(-0.12f, 0.42f, dot(_e853, vec3<f32>(-0.6787417f, 0.3284234f, 0.6568468f)));
            let _e869 = sea;
            let _e874 = cr;
            mc = (mix(vec3<f32>(1f, 0.985f, 0.93f), vec3<f32>(0.7f, 0.75f, 0.86f), vec3((_e869 * 0.62f))) + vec3((_e874 * 0.1f)));
            let _e880 = mc;
            let _e883 = z;
            let _e888 = lt;
            mc = (_e880 * ((0.9f + (0.1f * _e883)) * mix(0.3f, 1f, _e888)));
            let _e892 = mc;
            let _e893 = mc;
            let _e901 = M;
            mc = mix(_e892, (_e893 * vec3<f32>(1f, 0.8f, 0.56f)), vec3(smoothstep(0.22f, 0f, _e901.y)));
            let _e906 = c_2;
            let _e907 = mc;
            let _e911 = disc;
            let _e912 = vis_1;
            let _e916 = rd_1;
            c_2 = mix(_e906, min(_e907, vec3(1f)), vec3(((_e911 * _e912) * smoothstep(0f, 0.05f, _e916.y))));
        }
    }
    let _e922 = c_2;
    return _e922;
}

fn main_1() {
    var px_1: vec2<f32>;
    var uv_2: vec2<f32>;
    var best: vec3<f32> = vec3(0f);
    var av: vec3<f32> = vec3(0f);
    var mid: vec3<f32>;
    var tw_1: f32 = 0f;
    var sm: array<vec3<f32>, 16>;
    var sq: array<vec3<f32>, 16>;
    var k_2: i32 = 0i;
    var a_1: f32;
    var d_3: vec2<f32>;
    var m_1: vec3<f32>;
    var q_3: vec3<f32>;
    var i_1: i32;
    var w_3: f32;
    var c_3: vec3<f32>;
    var k_3: i32 = 0i;
    var a_2: i32;
    var b_2: i32;
    var c_4: i32;
    var n_1: f32;
    var m_2: vec3<f32>;
    var s_3: vec3<f32>;
    var w_4: f32;
    var c_5: vec3<f32>;
    var vis_2: f32;
    var rd_2: vec3<f32>;
    var q_4: vec2<f32>;

    let _e11 = global.uBrush;
    let _e12 = global.uRes;
    px_1 = (vec2(_e11) / _e12);
    let _e16 = FC();
    let _e18 = global.uCan;
    uv_2 = (_e16.xy / _e18);
    let _e27 = uv_2;
    let _e29 = textureSampleLevel(T_tG, S_tG, _e27, 0f);
    mid = _e29.xyz;
    loop {
        let _e38 = k_2;
        if !((_e38 < 16i)) {
            break;
        }
        {
            let _e45 = k_2;
            a_1 = ((f32(_e45) + 0.35f) * 0.3927f);
            let _e52 = a_1;
            let _e54 = a_1;
            let _e59 = px_1;
            d_3 = ((vec2<f32>(cos(_e52), sin(_e54)) * 1.15f) * _e59);
            m_1 = vec3(0f);
            q_3 = vec3(0f);
            i_1 = 1i;
            loop {
                let _e70 = i_1;
                if !((_e70 < 4i)) {
                    break;
                }
                {
                    let _e79 = i_1;
                    w_3 = (1.25f - (0.2f * f32(_e79)));
                    let _e84 = uv_2;
                    let _e85 = d_3;
                    let _e86 = i_1;
                    let _e91 = textureSampleLevel(T_tG, S_tG, (_e84 + (_e85 * f32(_e86))), 0f);
                    c_3 = _e91.xyz;
                    let _e94 = m_1;
                    let _e95 = c_3;
                    let _e96 = w_3;
                    m_1 = (_e94 + (_e95 * _e96));
                    let _e99 = q_3;
                    let _e100 = c_3;
                    let _e101 = c_3;
                    let _e103 = w_3;
                    q_3 = (_e99 + ((_e100 * _e101) * _e103));
                }
                continuing {
                    let _e74 = i_1;
                    i_1 = (_e74 + 1i);
                }
            }
            let _e106 = k_2;
            let _e108 = m_1;
            sm[_e106] = _e108;
            let _e109 = k_2;
            let _e111 = q_3;
            sq[_e109] = _e111;
        }
        continuing {
            let _e42 = k_2;
            k_2 = (_e42 + 1i);
        }
    }
    loop {
        let _e114 = k_3;
        if !((_e114 < 8i)) {
            break;
        }
        {
            let _e122 = k_3;
            a_2 = (((2i * _e122) + 15i) % 16i);
            let _e130 = k_3;
            b_2 = (2i * _e130);
            let _e134 = k_3;
            c_4 = ((2i * _e134) + 1i);
            n_1 = 8.849999f;
            let _e141 = mid;
            let _e144 = a_2;
            let _e146 = sm[_e144];
            let _e148 = b_2;
            let _e150 = sm[_e148];
            let _e152 = c_4;
            let _e154 = sm[_e152];
            let _e156 = n_1;
            m_2 = (((((_e141 * 1.2f) + _e146) + _e150) + _e154) / vec3(_e156));
            let _e160 = mid;
            let _e161 = mid;
            let _e165 = a_2;
            let _e167 = sq[_e165];
            let _e169 = b_2;
            let _e171 = sq[_e169];
            let _e173 = c_4;
            let _e175 = sq[_e173];
            let _e177 = n_1;
            let _e180 = m_2;
            let _e181 = m_2;
            s_3 = abs((((((((_e160 * _e161) * 1.2f) + _e167) + _e171) + _e175) / vec3(_e177)) - (_e180 * _e181)));
            let _e186 = av;
            let _e187 = m_2;
            av = (_e186 + _e187);
            let _e191 = s_3;
            let _e193 = s_3;
            let _e196 = s_3;
            w_4 = (1f / (0.00001f + pow((((_e191.x + _e193.y) + _e196.z) * 300f), 3f)));
            let _e206 = best;
            let _e207 = m_2;
            let _e208 = w_4;
            best = (_e206 + (_e207 * _e208));
            let _e211 = tw_1;
            let _e212 = w_4;
            tw_1 = (_e211 + _e212);
        }
        continuing {
            let _e118 = k_3;
            k_3 = (_e118 + 1i);
        }
    }
    let _e214 = mid;
    let _e215 = best;
    let _e216 = tw_1;
    c_5 = mix(_e214, (_e215 / vec3(_e216)), vec3(0.62f));
    let _e223 = c_5;
    let _e224 = mid;
    let _e225 = av;
    c_5 = (_e223 + clamp(((_e224 - (_e225 / vec3(8f))) * 0.95f), vec3(-0.15f), vec3(0.15f)));
    let _e238 = uv_2;
    let _e240 = textureSampleLevel(T_tG, S_tG, _e238, 0f);
    vis_2 = _e240.w;
    let _e243 = vis_2;
    let _e246 = global.uNight;
    if ((_e243 > 0.004f) && (_e246 > 0.01f)) {
        {
            let _e250 = uv_2;
            let _e251 = ray(_e250);
            rd_2 = _e251;
            let _e253 = rd_2;
            if (_e253.y > 0f) {
                let _e257 = c_5;
                let _e258 = rd_2;
                let _e259 = vis_2;
                let _e260 = heavens(_e257, _e258, _e259);
                c_5 = _e260;
            }
        }
    }
    let _e261 = uv_2;
    q_4 = (_e261 - vec2(0.5f));
    let _e266 = c_5;
    let _e268 = q_4;
    let _e269 = q_4;
    c_5 = (_e266 * (1f - (dot(_e268, _e269) * 0.28f)));
    let _e275 = c_5;
    let _e276 = FC();
    let _e278 = ign(_e276.xy);
    let _e284 = (_e275 + vec3(((_e278 - 0.5f) / 200f)));
    o = vec4<f32>(_e284.x, _e284.y, _e284.z, 1f);
    return;
}

@fragment
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e3 = o;
    return FragmentOutput(_e3);
}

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
    uSquall: f32,
    uZen: vec3<f32>,
    uFlash: f32,
    uHor: vec3<f32>,
    uSid: f32,
    uMoon: vec3<f32>,
    uDark: f32,
    pCam: vec3<f32>,
    uLy: i32,
    pR: vec3<f32>,
    uReset: f32,
    pU: vec3<f32>,
    uKeep: f32,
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
    uJitC: vec2<f32>,
    uMove: vec2<f32>,
    uCan: vec2<f32>,
    _e0_: f32,
    _e1_: f32,
}

struct PerDrawB {
    uOff: vec2<f32>,
    uRng: vec2<f32>,
    uCnt: f32,
    uSeg: i32,
    _e0_: f32,
    _e1_: f32,
}

struct VertexOutput {
    @location(0) vN: vec3<f32>,
    @location(1) vP: vec3<f32>,
    @location(2) vO: vec3<f32>,
    @location(3) vY: f32,
    @location(4) vShd: f32,
    @location(5) vRel: f32,
    @location(6) vTone: f32,
    @location(7) vGust: f32,
    @location(8) vLm: f32,
    @location(9) @interpolate(flat) vK: f32,
    @location(10) @interpolate(flat) vHue: f32,
    @builtin(position) gl_Position: vec4<f32>,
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
@group(0) @binding(1)
var<uniform> global_1: PerDrawB;
@group(1) @binding(0)
var T_tT: texture_2d<f32>;
@group(1) @binding(1)
var S_tT: sampler;
@group(1) @binding(2)
var T_tN: texture_2d<f32>;
@group(1) @binding(3)
var S_tN: sampler;
@group(1) @binding(12)
var T_tL: texture_2d<f32>;
@group(1) @binding(13)
var S_tL: sampler;
@group(1) @binding(26)
var T_tSh: texture_2d<f32>;
@group(1) @binding(27)
var S_tSh: sampler;
var<private> aT_1: vec4<f32>;
var<private> vN: vec3<f32>;
var<private> vP: vec3<f32>;
var<private> vO: vec3<f32>;
var<private> vY: f32;
var<private> vShd: f32;
var<private> vRel: f32;
var<private> vTone: f32;
var<private> vGust: f32;
var<private> vLm: f32;
var<private> vK: f32;
var<private> vHue: f32;
var<private> gl_InstanceIndex_1: u32;
var<private> gl_VertexIndex_1: u32;
var<private> gl_Position: vec4<f32>;

fn H(p: vec2<f32>, lod: f32) -> f32 {
    var p_1: vec2<f32>;
    var lod_1: f32;
    var h: f32;
    var a: vec4<f32>;
    var b: vec4<f32>;
    var k: f32;

    p_1 = p;
    lod_1 = lod;
    let _e8 = p_1;
    let _e12 = lod_1;
    let _e13 = textureSampleLevel(T_tT, S_tT, (_e8 / vec2(56f)), _e12);
    h = _e13.x;
    let _e16 = h;
    if (_e16 < -0.031f) {
        let _e19 = h;
        return _e19;
    }
    let _e20 = p_1;
    let _e25 = lod_1;
    let _e29 = textureSampleLevel(T_tN, S_tN, (_e20 / vec2(1.9f)), max(0f, (_e25 - 1f)));
    a = _e29;
    let _e31 = p_1;
    let _e36 = lod_1;
    let _e39 = textureSampleLevel(T_tN, S_tN, (_e31.yx / vec2(0.53f)), (_e36 + 0.5f));
    b = _e39;
    let _e43 = h;
    k = smoothstep(-0.03f, -0.001f, _e43);
    let _e46 = h;
    let _e49 = h;
    let _e52 = a;
    h = (_e46 + ((smoothstep(0.03f, 0.22f, _e49) * (0.1f - abs((_e52.w - 0.5f)))) * 0.12f));
    let _e62 = h;
    let _e63 = k;
    let _e64 = a;
    let _e70 = b;
    let _e81 = h;
    let _e83 = a;
    let _e89 = b;
    return ((_e62 + (_e63 * (((_e64.x - 0.5f) * 0.0055f) + ((_e70.x - 0.5f) * 0.0026f)))) + (smoothstep(0.02f, 0.2f, _e81) * (((_e83.z - 0.6f) * 0.05f) + ((_e89.z - 0.6f) * 0.022f))));
}

fn hs(n: f32) -> f32 {
    var n_1: f32;

    n_1 = n;
    let _e2 = n_1;
    return fract((sin((_e2 * 12.9898f)) * 43758.547f));
}

fn awake(id: f32) -> f32 {
    var id_1: f32;

    id_1 = id;
    let _e8 = global.uNight;
    let _e12 = id_1;
    let _e15 = hs((_e12 + 11f));
    let _e21 = id_1;
    let _e24 = hs((_e21 + 4f));
    let _e25 = global.uLate;
    return (smoothstep(0f, 0.1f, ((_e8 - 0.18f) - (0.55f * _e15))) * smoothstep(-0.03f, 0.03f, (_e24 - (_e25 * 0.62f))));
}

fn main_1() {
    var b_1: vec2<f32>;
    var kind: f32;
    var hue: f32;
    var id_2: f32;
    var dist: f32;
    var lod_2: f32;
    var h_1: f32;
    var S: f32;
    var keep: f32;
    var u: f32;
    var v: i32;
    var lobe: i32;
    var seg: i32;
    var c: i32;
    var q: vec3<f32> = vec3(0f);
    var n_2: vec3<f32> = vec3<f32>(0f, 1f, 0f);
    var y: f32 = 0f;
    var local: i32;
    var local_1: i32;
    var ring: i32;
    var local_2: i32;
    var st: i32;
    var j: f32;
    var local_3: f32;
    var a_1: f32;
    var w: f32;
    var local_4: vec2<f32>;
    var local_5: vec2<f32>;
    var R: vec2<f32>;
    var local_6: vec2<f32>;
    var local_7: vec2<f32>;
    var Y: vec2<f32>;
    var local_8: f32;
    var local_9: f32;
    var top: f32;
    var local_10: f32;
    var local_11: f32;
    var local_12: f32;
    var local_13: f32;
    var local_14: f32;
    var rr: f32;
    var local_15: f32;
    var local_16: f32;
    var a_2: f32;
    var d: vec2<f32>;
    var s: vec2<f32>;
    var H0_: f32;
    var lean: vec2<f32>;
    var local_17: i32;
    var local_18: i32;
    var local_19: i32;
    var k_1: i32;
    var local_20: f32;
    var local_21: vec2<f32>;
    var local_22: vec2<f32>;
    var f: vec2<f32>;
    var local_23: f32;
    var local_24: f32;
    var local_25: f32;
    var local_26: f32;
    var local_27: f32;
    var w_1: f32;
    var local_28: vec2<f32>;
    var t: vec2<f32>;
    var local_29: vec3<f32>;
    var a_3: f32;
    var Q: array<vec2<f32>, 6> = array<vec2<f32>, 6>(vec2(0f), vec2<f32>(1f, 0f), vec2(1f), vec2(0f), vec2(1f), vec2<f32>(0f, 1f));
    var p_2: vec3<f32> = vec3(0f);
    var E: vec3<f32> = vec3<f32>(0.62f, 0.5f, 0.42f);
    var w_2: i32;
    var f_1: vec2<f32>;
    var x: f32;
    var local_30: vec3<f32>;
    var local_31: vec3<f32>;
    var local_32: vec3<f32>;
    var local_33: vec3<f32>;
    var local_34: vec3<f32>;
    var local_35: vec3<f32>;
    var f_2: vec2<f32>;
    var local_36: f32;
    var s_1: f32;
    var k_2: i32;
    var local_37: f32;
    var s_2: f32;
    var local_38: f32;
    var local_39: f32;
    var local_40: f32;
    var M: mat2x2<f32>;
    var local_41: f32;
    var g: f32;
    var a_4: f32;
    var local_42: vec3<f32>;
    var local_43: vec3<f32>;
    var of_: vec3<f32>;
    var local_44: vec3<f32>;
    var gust: f32;
    var local_45: f32;
    var local_46: f32;
    var gh: f32;
    var wp: vec3<f32>;
    var zb: f32 = 0f;
    var d_1: vec3<f32>;
    var bd: vec3<f32>;
    var z: f32;
    var bz: f32;
    var bu: vec2<f32>;
    var sr: vec2<f32>;
    var local_47: f32;
    var local_48: f32;
    var local_49: f32;

    let _e48 = aT_1;
    let _e50 = global_1.uOff;
    b_1 = (_e48.xy + _e50);
    let _e53 = aT_1;
    kind = floor(_e53.w);
    let _e57 = aT_1;
    hue = fract(_e57.w);
    let _e61 = aT_1;
    let _e65 = aT_1;
    id_2 = ((_e61.x * 91.7f) + (_e65.y * 37.3f));
    let _e71 = b_1;
    let _e74 = b_1;
    let _e77 = global.uCam;
    dist = length((vec3<f32>(_e71.x, 0f, _e74.y) - _e77));
    let _e82 = dist;
    let _e83 = global.uTan;
    let _e88 = global.uRes;
    lod_2 = max(0f, (log2(((((_e82 * _e83.y) * 2f) / _e88.y) / 0.027f)) + 0.3f));
    let _e98 = b_1;
    let _e99 = lod_2;
    let _e100 = H(_e98, _e99);
    h_1 = _e100;
    let _e102 = aT_1;
    S = (_e102.z * 0.052f);
    let _e107 = global_1.uRng;
    let _e109 = dist;
    let _e110 = global_1.uRng;
    keep = clamp((_e107.x - (_e109 / _e110.y)), 0f, 1f);
    let _e119 = gl_InstanceIndex_1;
    let _e122 = global_1.uCnt;
    u = (f32(i32(_e119)) / _e122);
    let _e125 = S;
    let _e128 = keep;
    let _e129 = u;
    let _e133 = keep;
    let _e141 = keep;
    S = (_e125 * (smoothstep(0f, 0.12f, ((_e128 - _e129) + (0.12f * step(0.999f, _e133)))) * (1f + (0.35f * (1f - _e141)))));
    let _e147 = kind;
    let _e153 = h_1;
    if ((abs((_e147 - 4f)) > 0.5f) && (_e153 < 0.0016f)) {
        S = 0f;
    }
    let _e159 = gl_VertexIndex_1;
    v = (i32(_e159) % 54i);
    let _e164 = gl_VertexIndex_1;
    lobe = (i32(_e164) / 54i);
    let _e169 = v;
    seg = (_e169 / 9i);
    let _e173 = v;
    c = (_e173 % 9i);
    let _e187 = kind;
    let _e190 = kind;
    if ((_e187 < 1.5f) || (_e190 > 3.5f)) {
        {
            let _e194 = c;
            if (_e194 == 0i) {
                local_1 = 0i;
            } else {
                let _e198 = c;
                let _e201 = c;
                let _e205 = c;
                let _e209 = c;
                let _e213 = c;
                if (((((_e198 == 1i) || (_e201 == 2i)) || (_e205 == 3i)) || (_e209 == 6i)) || (_e213 == 8i)) {
                    local = 1i;
                } else {
                    local = 2i;
                }
                let _e220 = local;
                local_1 = _e220;
            }
            let _e222 = local_1;
            ring = _e222;
            let _e224 = c;
            let _e227 = c;
            let _e231 = c;
            let _e235 = c;
            if ((((_e224 == 2i) || (_e227 == 5i)) || (_e231 == 7i)) || (_e235 == 8i)) {
                local_2 = 1i;
            } else {
                local_2 = 0i;
            }
            let _e242 = local_2;
            st = _e242;
            let _e244 = seg;
            let _e245 = st;
            let _e247 = global_1.uSeg;
            j = f32(((_e244 + _e245) % _e247));
            let _e251 = j;
            let _e254 = global_1.uSeg;
            let _e257 = hue;
            let _e261 = ring;
            if (_e261 == 2i) {
                local_3 = 0.5f;
            } else {
                local_3 = 0f;
            }
            let _e267 = local_3;
            a_1 = ((((_e251 * 6.2832f) / f32(_e254)) + (_e257 * 6.28f)) + _e267);
            let _e272 = j;
            let _e273 = id_2;
            let _e275 = ring;
            let _e280 = hs(((_e272 + _e273) + (f32(_e275) * 7f)));
            w = (0.8f + (0.4f * _e280));
            let _e284 = kind;
            if (_e284 > 4.5f) {
                w = 1f;
            }
            let _e288 = kind;
            if (_e288 < 0.5f) {
                local_5 = vec2<f32>(0.86f, 0.92f);
            } else {
                let _e294 = kind;
                if (_e294 < 1.5f) {
                    local_4 = vec2<f32>(0.44f, 0.72f);
                } else {
                    local_4 = vec2<f32>(0.8f, 1.2f);
                }
                let _e304 = local_4;
                local_5 = _e304;
            }
            let _e306 = local_5;
            R = _e306;
            let _e308 = kind;
            if (_e308 < 0.5f) {
                local_7 = vec2<f32>(0.86f, 0.2f);
            } else {
                let _e314 = kind;
                if (_e314 < 1.5f) {
                    local_6 = vec2<f32>(0.95f, 0.16f);
                } else {
                    local_6 = vec2<f32>(0.62f, -0.25f);
                }
                let _e324 = local_6;
                local_7 = _e324;
            }
            let _e326 = local_7;
            Y = _e326;
            let _e328 = kind;
            if (_e328 < 0.5f) {
                local_9 = 1.22f;
            } else {
                let _e332 = kind;
                if (_e332 < 1.5f) {
                    local_8 = 2.1f;
                } else {
                    let _e337 = id_2;
                    let _e338 = hs(_e337);
                    local_8 = (0.95f + (_e338 * 0.3f));
                }
                let _e343 = local_8;
                local_9 = _e343;
            }
            let _e345 = local_9;
            top = _e345;
            let _e347 = kind;
            if (_e347 > 4.5f) {
                {
                    R = vec2<f32>(0.2f, 0.3f);
                    Y = vec2<f32>(2.1f, 0f);
                    top = 2.75f;
                }
            }
            let _e357 = ring;
            if (_e357 == 0i) {
                let _e360 = top;
                local_12 = _e360;
            } else {
                let _e361 = ring;
                if (_e361 == 1i) {
                    let _e364 = Y;
                    let _e366 = kind;
                    if (abs((_e366 - 4f)) < 0.5f) {
                        let _e372 = w;
                        local_10 = (_e372 * 1.1f);
                    } else {
                        local_10 = 1f;
                    }
                    let _e377 = local_10;
                    local_11 = (_e364.x * _e377);
                } else {
                    let _e379 = Y;
                    local_11 = _e379.y;
                }
                let _e382 = local_11;
                local_12 = _e382;
            }
            let _e384 = local_12;
            y = _e384;
            let _e385 = ring;
            if (_e385 == 0i) {
                local_14 = 0f;
            } else {
                let _e389 = ring;
                if (_e389 == 1i) {
                    let _e392 = R;
                    local_13 = _e392.x;
                } else {
                    let _e394 = R;
                    local_13 = _e394.y;
                }
                let _e397 = local_13;
                let _e398 = w;
                local_14 = (_e397 * _e398);
            }
            let _e401 = local_14;
            rr = _e401;
            let _e403 = a_1;
            let _e405 = rr;
            let _e407 = y;
            let _e408 = a_1;
            let _e410 = rr;
            q = vec3<f32>((cos(_e403) * _e405), _e407, (sin(_e408) * _e410));
            let _e413 = q;
            let _e415 = ring;
            if (_e415 == 0i) {
                local_16 = 1f;
            } else {
                let _e419 = ring;
                if (_e419 == 1i) {
                    local_15 = 0.62f;
                } else {
                    local_15 = -0.15f;
                }
                let _e425 = local_15;
                local_16 = _e425;
            }
            let _e427 = local_16;
            let _e428 = q;
            n_2 = normalize(vec3<f32>(_e413.x, _e427, _e428.z));
            let _e432 = y;
            let _e433 = top;
            y = (_e432 / _e433);
        }
    } else {
        let _e435 = kind;
        if (_e435 < 2.5f) {
            {
                let _e438 = seg;
                let _e440 = seg;
                let _e442 = id_2;
                let _e444 = hs((f32(_e440) + _e442));
                let _e450 = hue;
                a_2 = (((f32(_e438) + (_e444 * 0.5f)) * 1.0472f) + (_e450 * 6f));
                let _e455 = a_2;
                let _e457 = a_2;
                d = vec2<f32>(cos(_e455), sin(_e457));
                let _e461 = d;
                let _e464 = d;
                s = vec2<f32>(-(_e461.y), _e464.x);
                let _e470 = hue;
                H0_ = (1.55f + (0.5f * _e470));
                let _e474 = id_2;
                let _e475 = hs(_e474);
                let _e478 = id_2;
                let _e481 = hs((_e478 + 3f));
                lean = (vec2<f32>((_e475 - 0.5f), (_e481 - 0.5f)) * 0.7f);
                let _e488 = c;
                if (_e488 < 6i) {
                    {
                        let _e491 = c;
                        if (_e491 == 0i) {
                            local_19 = 0i;
                        } else {
                            let _e495 = c;
                            let _e498 = c;
                            if ((_e495 == 1i) || (_e498 == 3i)) {
                                local_18 = 1i;
                            } else {
                                let _e503 = c;
                                let _e506 = c;
                                if ((_e503 == 2i) || (_e506 == 4i)) {
                                    local_17 = 2i;
                                } else {
                                    local_17 = 3i;
                                }
                                let _e513 = local_17;
                                local_18 = _e513;
                            }
                            let _e515 = local_18;
                            local_19 = _e515;
                        }
                        let _e517 = local_19;
                        k_1 = _e517;
                        let _e519 = k_1;
                        if (_e519 == 0i) {
                            local_22 = vec2(0f);
                        } else {
                            let _e524 = k_1;
                            if (_e524 == 3i) {
                                let _e527 = d;
                                local_21 = (_e527 * 1.15f);
                            } else {
                                let _e530 = d;
                                let _e533 = s;
                                let _e534 = k_1;
                                if (_e534 == 1i) {
                                    local_20 = 0.24f;
                                } else {
                                    local_20 = -0.24f;
                                }
                                let _e540 = local_20;
                                local_21 = ((_e530 * 0.62f) + (_e533 * _e540));
                            }
                            let _e544 = local_21;
                            local_22 = _e544;
                        }
                        let _e546 = local_22;
                        f = _e546;
                        let _e548 = f;
                        let _e550 = lean;
                        let _e553 = H0_;
                        let _e554 = k_1;
                        if (_e554 == 0i) {
                            local_24 = 0f;
                        } else {
                            let _e558 = k_1;
                            if (_e558 == 3i) {
                                local_23 = -0.42f;
                            } else {
                                local_23 = 0.1f;
                            }
                            let _e564 = local_23;
                            local_24 = _e564;
                        }
                        let _e566 = local_24;
                        let _e568 = f;
                        let _e570 = lean;
                        q = vec3<f32>((_e548.x + _e550.x), (_e553 + _e566), (_e568.y + _e570.y));
                        let _e574 = d;
                        let _e579 = d;
                        let _e584 = s;
                        let _e586 = s;
                        let _e590 = k_1;
                        if (_e590 == 1i) {
                            local_26 = 0.5f;
                        } else {
                            let _e594 = k_1;
                            if (_e594 == 2i) {
                                local_25 = -0.5f;
                            } else {
                                local_25 = 0f;
                            }
                            let _e600 = local_25;
                            local_26 = _e600;
                        }
                        let _e602 = local_26;
                        n_2 = normalize((vec3<f32>((_e574.x * 0.5f), 1f, (_e579.y * 0.5f)) + (vec3<f32>(_e584.x, 0f, _e586.y) * _e602)));
                        let _e606 = k_1;
                        if (_e606 == 3i) {
                            local_27 = 0.6f;
                        } else {
                            local_27 = 0.95f;
                        }
                        let _e612 = local_27;
                        y = _e612;
                    }
                } else {
                    {
                        let _e614 = c;
                        w_1 = (0.07f * f32((_e614 - 7i)));
                        let _e620 = seg;
                        if ((_e620 % 2i) == 0i) {
                            let _e625 = global.uR;
                            let _e627 = global.uR;
                            local_28 = vec2<f32>(_e625.x, _e627.z);
                        } else {
                            let _e630 = global.uR;
                            let _e633 = global.uR;
                            local_28 = vec2<f32>(-(_e630.z), _e633.x);
                        }
                        let _e637 = local_28;
                        t = _e637;
                        let _e639 = c;
                        if (_e639 == 8i) {
                            let _e642 = lean;
                            let _e644 = H0_;
                            let _e645 = lean;
                            local_29 = vec3<f32>(_e642.x, _e644, _e645.y);
                        } else {
                            let _e648 = t;
                            let _e650 = w_1;
                            let _e657 = t;
                            let _e659 = w_1;
                            local_29 = vec3<f32>((((_e648.x * _e650) * 2f) + 0.035f), 0f, ((_e657.y * _e659) * 2f));
                        }
                        let _e665 = local_29;
                        q = _e665;
                        let _e666 = c;
                        if (_e666 == 6i) {
                            let _e669 = q;
                            let _e673 = (_e669.xz - vec2(0.07f));
                            q.x = _e673.x;
                            q.z = _e673.y;
                        }
                        n_2 = vec3<f32>(0f, 0.3f, 0f);
                        y = 0.1f;
                    }
                }
            }
        } else {
            {
                let _e683 = hue;
                a_3 = (_e683 * 6.28f);
                let _e711 = v;
                if (_e711 < 24i) {
                    {
                        let _e714 = v;
                        w_2 = (_e714 / 6i);
                        let _e718 = v;
                        let _e722 = Q[(_e718 % 6i)];
                        f_1 = _e722;
                        let _e724 = f_1;
                        x = ((_e724.x * 2f) - 1f);
                        let _e731 = w_2;
                        if (_e731 == 0i) {
                            let _e734 = x;
                            let _e735 = f_1;
                            local_32 = vec3<f32>(_e734, _e735.y, 1f);
                        } else {
                            let _e739 = w_2;
                            if (_e739 == 1i) {
                                let _e742 = x;
                                let _e744 = f_1;
                                local_31 = vec3<f32>(-(_e742), _e744.y, -1f);
                            } else {
                                let _e748 = w_2;
                                if (_e748 == 2i) {
                                    let _e751 = f_1;
                                    let _e753 = x;
                                    local_30 = vec3<f32>(1f, _e751.y, -(_e753));
                                } else {
                                    let _e757 = f_1;
                                    let _e759 = x;
                                    local_30 = vec3<f32>(-1f, _e757.y, _e759);
                                }
                                let _e763 = local_30;
                                local_31 = _e763;
                            }
                            let _e765 = local_31;
                            local_32 = _e765;
                        }
                        let _e767 = local_32;
                        p_2 = _e767;
                        let _e768 = p_2;
                        let _e769 = E;
                        p_2 = (_e768 * _e769);
                        let _e771 = w_2;
                        if (_e771 == 0i) {
                            local_35 = vec3<f32>(0f, 0f, 1f);
                        } else {
                            let _e778 = w_2;
                            if (_e778 == 1i) {
                                local_34 = vec3<f32>(0f, 0f, -1f);
                            } else {
                                let _e785 = w_2;
                                if (_e785 == 2i) {
                                    local_33 = vec3<f32>(1f, 0f, 0f);
                                } else {
                                    local_33 = vec3<f32>(-1f, 0f, 0f);
                                }
                                let _e797 = local_33;
                                local_34 = _e797;
                            }
                            let _e799 = local_34;
                            local_35 = _e799;
                        }
                        let _e801 = local_35;
                        n_2 = _e801;
                        y = 0.3f;
                    }
                } else {
                    let _e803 = v;
                    if (_e803 < 36i) {
                        {
                            let _e806 = v;
                            let _e812 = Q[((_e806 - 24i) % 6i)];
                            f_2 = _e812;
                            let _e814 = v;
                            if (_e814 < 30i) {
                                local_36 = 1f;
                            } else {
                                local_36 = -1f;
                            }
                            let _e820 = local_36;
                            s_1 = _e820;
                            let _e822 = f_2;
                            let _e828 = E;
                            let _e835 = f_2;
                            let _e838 = s_1;
                            let _e839 = E;
                            let _e844 = f_2;
                            p_2 = vec3<f32>(((((_e822.x * 2f) - 1f) * _e828.x) * 1.12f), mix(0.44f, 0.92f, _e835.y), (_e838 * mix((_e839.z * 1.2f), 0f, _e844.y)));
                            let _e850 = s_1;
                            n_2 = normalize(vec3<f32>(0f, 1f, (_e850 * 0.95f)));
                            y = 1f;
                        }
                    } else {
                        let _e857 = v;
                        if (_e857 < 42i) {
                            {
                                let _e860 = v;
                                k_2 = ((_e860 - 36i) % 3i);
                                let _e866 = v;
                                if (_e866 < 39i) {
                                    local_37 = 1f;
                                } else {
                                    local_37 = -1f;
                                }
                                let _e872 = local_37;
                                s_2 = _e872;
                                let _e874 = s_2;
                                let _e875 = E;
                                let _e878 = k_2;
                                if (_e878 == 2i) {
                                    local_38 = 0.9f;
                                } else {
                                    local_38 = 0.5f;
                                }
                                let _e884 = local_38;
                                let _e885 = k_2;
                                if (_e885 == 0i) {
                                    let _e888 = E;
                                    local_40 = _e888.z;
                                } else {
                                    let _e890 = k_2;
                                    if (_e890 == 1i) {
                                        let _e893 = E;
                                        local_39 = -(_e893.z);
                                    } else {
                                        local_39 = 0f;
                                    }
                                    let _e898 = local_39;
                                    local_40 = _e898;
                                }
                                let _e900 = local_40;
                                p_2 = vec3<f32>((_e874 * _e875.x), _e884, _e900);
                                let _e902 = s_2;
                                n_2 = vec3<f32>(_e902, 0f, 0f);
                                y = 0.3f;
                            }
                        }
                    }
                }
                let _e907 = a_3;
                let _e909 = a_3;
                let _e911 = a_3;
                let _e914 = a_3;
                M = mat2x2<f32>(vec2<f32>(cos(_e907), sin(_e909)), vec2<f32>(-(sin(_e911)), cos(_e914)));
                let _e920 = p_2;
                q = _e920;
                let _e921 = M;
                let _e922 = p_2;
                let _e924 = (_e921 * _e922.xz);
                q.x = _e924.x;
                q.z = _e924.y;
                let _e929 = M;
                let _e930 = n_2;
                let _e932 = (_e929 * _e930.xz);
                n_2.x = _e932.x;
                n_2.z = _e932.y;
            }
        }
    }
    let _e937 = lobe;
    if (_e937 == 1i) {
        {
            let _e942 = dist;
            let _e944 = kind;
            if (_e944 > 4.5f) {
                local_41 = 0f;
            } else {
                local_41 = 1f;
            }
            let _e950 = local_41;
            g = (smoothstep(6.6f, 5.4f, _e942) * _e950);
            let _e953 = id_2;
            let _e956 = hs((_e953 + 5f));
            a_4 = (_e956 * 6.28f);
            let _e960 = kind;
            if (_e960 < 0.5f) {
                let _e963 = a_4;
                let _e969 = id_2;
                let _e972 = hs((_e969 + 2f));
                let _e975 = a_4;
                local_43 = vec3<f32>((cos(_e963) * 0.62f), (0.3f + (0.35f * _e972)), (sin(_e975) * 0.62f));
            } else {
                let _e980 = kind;
                if (_e980 < 1.5f) {
                    local_42 = vec3<f32>(0f, -0.1f, 0f);
                } else {
                    let _e987 = a_4;
                    let _e991 = a_4;
                    local_42 = vec3<f32>((cos(_e987) * 0.95f), 0f, (sin(_e991) * 0.95f));
                }
                let _e998 = local_42;
                local_43 = _e998;
            }
            let _e1000 = local_43;
            of_ = _e1000;
            let _e1002 = q;
            let _e1003 = kind;
            let _e1006 = kind;
            if ((_e1003 > 0.5f) && (_e1006 < 1.5f)) {
                local_44 = vec3<f32>(1.42f, 0.66f, 1.42f);
            } else {
                let _e1016 = id_2;
                let _e1019 = hs((_e1016 + 8f));
                local_44 = vec3((0.6f + (0.15f * _e1019)));
            }
            let _e1024 = local_44;
            let _e1026 = of_;
            q = ((_e1002 * _e1024) + _e1026);
            let _e1032 = q;
            let _e1033 = g;
            q = mix(vec3<f32>(0f, 0.3f, 0f), _e1032, vec3(_e1033));
        }
    }
    let _e1036 = q;
    vO = _e1036;
    let _e1037 = q;
    let _e1038 = S;
    q = (_e1037 * _e1038);
    let _e1042 = b_1;
    let _e1046 = global.uT;
    let _e1053 = textureSampleLevel(T_tN, S_tN, ((_e1042 / vec2(3.7f)) - (_e1046 * vec2<f32>(0.022f, 0.01f))), 1f);
    gust = smoothstep(0.48f, 0.72f, _e1053.x);
    let _e1057 = q;
    let _e1062 = gust;
    let _e1064 = q;
    let _e1071 = kind;
    if (_e1071 < 2.5f) {
        local_45 = 1f;
    } else {
        local_45 = 0f;
    }
    let _e1077 = local_45;
    let _e1079 = (_e1057.xz + ((((vec2<f32>(0.86f, 0.5f) * _e1062) * max(_e1064.y, 0f)) * 0.16f) * _e1077));
    q.x = _e1079.x;
    q.z = _e1079.y;
    let _e1084 = kind;
    if (abs((_e1084 - 4f)) < 0.5f) {
        let _e1090 = h_1;
        local_46 = max(_e1090, -0.002f);
    } else {
        let _e1093 = h_1;
        local_46 = _e1093;
    }
    let _e1095 = local_46;
    gh = _e1095;
    let _e1097 = b_1;
    let _e1099 = gh;
    let _e1102 = b_1;
    let _e1105 = q;
    wp = (vec3<f32>(_e1097.x, (_e1099 - 0.0015f), _e1102.y) + _e1105);
    if false {
        {
            let _e1111 = wp;
            let _e1113 = global.uL;
            let _e1115 = global.uL;
            let _e1121 = q;
            let _e1126 = (_e1111.xz - ((_e1113.xz / vec2(max(_e1115.y, 0.28f))) * max(_e1121.y, 0f)));
            wp.x = _e1126.x;
            wp.z = _e1126.y;
            let _e1132 = wp;
            let _e1134 = lod_2;
            let _e1135 = H(_e1132.xz, _e1134);
            wp.y = (max(_e1135, 0f) + 0.001f);
            zb = 0.016f;
        }
    }
    let _e1141 = wp;
    let _e1142 = global.uCam;
    d_1 = (_e1141 - _e1142);
    let _e1145 = b_1;
    let _e1147 = h_1;
    let _e1148 = b_1;
    let _e1151 = global.uCam;
    bd = (vec3<f32>(_e1145.x, _e1147, _e1148.y) - _e1151);
    let _e1154 = d_1;
    let _e1155 = global.uF;
    z = dot(_e1154, _e1155);
    let _e1158 = bd;
    let _e1159 = global.uF;
    bz = max(dot(_e1158, _e1159), 0.1f);
    let _e1164 = bd;
    let _e1165 = global.uR;
    let _e1167 = bd;
    let _e1168 = global.uU;
    let _e1171 = global.uTan;
    let _e1173 = bz;
    bu = ((((vec2<f32>(dot(_e1164, _e1165), dot(_e1167, _e1168)) / _e1171) / vec2(_e1173)) * 0.5f) + vec2(0.5f));
    let _e1182 = bu;
    let _e1184 = textureSampleLevel(T_tSh, S_tSh, _e1182, 0f);
    sr = _e1184.xy;
    let _e1187 = sr;
    vShd = _e1187.x;
    let _e1189 = sr;
    vRel = _e1189.y;
    let _e1191 = kind;
    if (_e1191 < 2.5f) {
        let _e1194 = gust;
        local_48 = _e1194;
    } else {
        let _e1195 = kind;
        if (_e1195 < 3.5f) {
            let _e1198 = id_2;
            let _e1199 = awake(_e1198);
            local_47 = _e1199;
        } else {
            local_47 = 0f;
        }
        let _e1202 = local_47;
        local_48 = _e1202;
    }
    let _e1204 = local_48;
    vGust = _e1204;
    let _e1205 = global.uLamp;
    if (_e1205 > 0.01f) {
        let _e1209 = b_1;
        let _e1214 = textureSampleLevel(T_tL, S_tL, (_e1209 / vec2(56f)), 0f);
        local_49 = (1f - exp((-(_e1214.x) * 0.8f)));
    } else {
        local_49 = 0f;
    }
    let _e1223 = local_49;
    vLm = _e1223;
    let _e1224 = b_1;
    let _e1232 = textureSampleLevel(T_tN, S_tN, ((_e1224 / vec2(3.1f)) + vec2(0.4f)), 0f);
    let _e1236 = b_1;
    let _e1241 = textureSampleLevel(T_tN, S_tN, (_e1236 / vec2(0.9f)), 0f);
    vTone = ((_e1232.x * 0.6f) + (_e1241.x * 0.4f));
    let _e1246 = n_2;
    vN = _e1246;
    let _e1247 = wp;
    vP = _e1247;
    let _e1248 = y;
    vY = clamp(_e1248, 0f, 1f);
    let _e1252 = kind;
    vK = _e1252;
    let _e1253 = hue;
    vHue = _e1253;
    let _e1255 = d_1;
    let _e1256 = global.uR;
    let _e1258 = d_1;
    let _e1259 = global.uU;
    let _e1262 = global.uTan;
    let _e1265 = global.uJit;
    let _e1267 = global.uRes;
    let _e1269 = z;
    let _e1271 = ((vec2<f32>(dot(_e1255, _e1256), dot(_e1258, _e1259)) / _e1262) - (((2f * _e1265) / _e1267) * _e1269));
    let _e1272 = z;
    let _e1273 = zb;
    let _e1277 = z;
    gl_Position = vec4<f32>(_e1271.x, _e1271.y, ((ZA * (_e1272 - _e1273)) + ZB), _e1277);
    return;
}

fn main_2() {
    main_1();
    let _e2 = gl_Position;
    gl_Position.y = -(_e2.y);
    let _e6 = gl_Position;
    let _e8 = gl_Position;
    gl_Position.z = ((_e6.z + _e8.w) * 0.5f);
    return;
}

@vertex
fn main(@location(0) aT: vec4<f32>, @builtin(instance_index) gl_InstanceIndex: u32, @builtin(vertex_index) gl_VertexIndex: u32) -> VertexOutput {
    aT_1 = aT;
    gl_InstanceIndex_1 = gl_InstanceIndex;
    gl_VertexIndex_1 = gl_VertexIndex;
    main_2();
    let _e7 = vN;
    let _e9 = vP;
    let _e11 = vO;
    let _e13 = vY;
    let _e15 = vShd;
    let _e17 = vRel;
    let _e19 = vTone;
    let _e21 = vGust;
    let _e23 = vLm;
    let _e25 = vK;
    let _e27 = vHue;
    let _e29 = gl_Position;
    return VertexOutput(_e7, _e9, _e11, _e13, _e15, _e17, _e19, _e21, _e23, _e25, _e27, _e29);
}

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
var<private> vN_1: vec3<f32>;
var<private> vP_1: vec3<f32>;
var<private> vO_1: vec3<f32>;
var<private> vY_1: f32;
var<private> vShd_1: f32;
var<private> vRel_1: f32;
var<private> vTone_1: f32;
var<private> vGust_1: f32;
var<private> vLm_1: f32;
var<private> vK_1: f32;
var<private> vHue_1: f32;
var<private> o: vec4<f32>;

fn lin(c: vec3<f32>) -> vec3<f32> {
    var c_1: vec3<f32>;

    c_1 = c;
    let _e2 = c_1;
    let _e3 = c_1;
    let _e5 = c_1;
    return ((_e2 * _e3) * ((_e5 * 0.3f) + vec3(0.7f)));
}

fn leafAmb(a: vec3<f32>) -> vec3<f32> {
    var a_1: vec3<f32>;

    a_1 = a;
    let _e4 = a_1;
    let _e5 = a_1;
    let _e19 = global.uNight;
    let _e27 = global.uNight;
    return (mix(_e4, (dot(_e5, vec3<f32>(0.3f, 0.55f, 0.15f)) * vec3<f32>(0.98f, 1.12f, 1f)), vec3((0.55f * (1f - (0.55f * _e19))))) * (1.12f - (0.34f * _e27)));
}

fn aerial(c_2: vec3<f32>, t: f32, rd: vec3<f32>) -> vec3<f32> {
    var c_3: vec3<f32>;
    var t_1: f32;
    var rd_1: vec3<f32>;
    var f: f32;

    c_3 = c_2;
    t_1 = t;
    rd_1 = rd;
    let _e15 = t_1;
    f = (1f - exp(-(pow((_e15 * 0.021f), 1.5f))));
    let _e24 = c_3;
    let _e25 = global.uHaze;
    let _e26 = global.uHor;
    let _e29 = rd_1;
    let _e36 = global.uSun;
    let _e37 = rd_1;
    let _e38 = global.uSunD;
    let _e48 = f;
    return mix(_e24, (mix(_e25, _e26, vec3((smoothstep(-0.25f, 0f, _e29.y) * 0.35f))) + ((_e36 * pow(max(dot(_e37, _e38), 0f), 6f)) * 0.2f)), vec3(_e48));
}

fn main_1() {
    var am: vec3<f32>;
    var n: vec3<f32>;
    var l: vec3<f32>;
    var d: vec3<f32>;
    var t_2: f32;
    var nl: f32;
    var hu: f32;
    var a_2: vec3<f32>;
    var px: f32;
    var leaf: f32 = 0f;
    var f_1: f32;
    var local: f32;
    var w: f32;
    var local_1: vec3<f32>;
    var local_2: vec3<f32>;
    var local_3: vec3<f32>;
    var local_4: vec3<f32>;
    var local_5: vec3<f32>;
    var c0_: f32;
    var band: f32;
    var local_6: f32;
    var foot: f32;
    var local_7: f32;
    var rl: f32;
    var local_8: f32;
    var c_4: vec3<f32>;
    var local_9: f32;
    var local_10: vec3<f32>;

    if false {
        {
            let _e31 = global.uShade;
            am = (_e31 * 0.8f);
            let _e35 = am;
            let _e36 = am;
            let _e37 = global.uSun;
            let _e38 = vShd_1;
            let _e43 = (_e35 / (_e36 + ((_e37 * _e38) * 1.2f)));
            o = vec4<f32>(_e43.x, _e43.y, _e43.z, 1f);
            return;
        }
    }
    let _e49 = vN_1;
    n = normalize(_e49);
    let _e52 = global.uL;
    let _e54 = global.uL;
    let _e58 = global.uL;
    l = normalize(vec3<f32>(_e52.x, max(_e54.y, 0.36f), _e58.z));
    let _e63 = vP_1;
    let _e64 = global.uCam;
    d = (_e63 - _e64);
    let _e67 = d;
    t_2 = length(_e67);
    let _e70 = n;
    let _e71 = l;
    nl = dot(_e70, _e71);
    let _e74 = vHue_1;
    hu = _e74;
    let _e77 = global.uTan;
    let _e81 = global.uRes;
    px = ((_e77.y * 2f) / _e81.y);
    let _e87 = vK_1;
    let _e90 = vK_1;
    if ((_e87 < 1.5f) || (abs((_e90 - 4f)) < 0.5f)) {
        {
            let _e97 = t_2;
            let _e98 = px;
            f_1 = ((((_e97 * _e98) / 0.03f) * 0.085f) * 512f);
            let _e107 = vO_1;
            let _e109 = vO_1;
            let _e114 = vO_1;
            let _e116 = vO_1;
            let _e124 = hu;
            let _e127 = hu;
            let _e133 = f_1;
            let _e138 = textureSampleLevel(T_tN, S_tN, ((vec2<f32>((_e107.x + (_e109.y * 0.35f)), (_e114.z - (_e116.y * 0.6f))) * 0.085f) + vec2<f32>((_e124 * 3.7f), (_e127 * 9.1f))), max(0f, (log2(_e133) - 0.6f)));
            leaf = (_e138.y - 0.7f);
            let _e142 = nl;
            let _e143 = leaf;
            let _e144 = vK_1;
            if (_e144 < 1.5f) {
                local = 1.15f;
            } else {
                local = 0.7f;
            }
            let _e150 = local;
            nl = (_e142 + (_e143 * _e150));
        }
    }
    let _e153 = vK_1;
    if (_e153 < 0.5f) {
        {
            let _e158 = vTone_1;
            let _e159 = hu;
            w = smoothstep(0.38f, 0.7f, (_e158 + ((_e159 - 0.5f) * 0.16f)));
            let _e171 = lin(vec3<f32>(0.13f, 0.36f, 0.27f));
            let _e176 = lin(vec3<f32>(0.3f, 0.55f, 0.24f));
            let _e179 = w;
            a_2 = mix(_e171, _e176, vec3(smoothstep(0f, 0.55f, _e179)));
            let _e183 = a_2;
            let _e188 = lin(vec3<f32>(0.47f, 0.6f, 0.27f));
            let _e191 = w;
            a_2 = mix(_e183, _e188, vec3((smoothstep(0.55f, 1f, _e191) * 0.85f)));
            let _e197 = a_2;
            let _e200 = hu;
            a_2 = (_e197 * (0.9f + (0.2f * fract((_e200 * 7f)))));
            let _e207 = hu;
            if (_e207 > 0.96f) {
                let _e210 = vTone_1;
                if (_e210 > 0.5f) {
                    let _e217 = lin(vec3<f32>(0.98f, 0.62f, 0.6f));
                    local_1 = _e217;
                } else {
                    let _e222 = lin(vec3<f32>(0.99f, 0.8f, 0.42f));
                    local_1 = _e222;
                }
                let _e224 = local_1;
                a_2 = _e224;
            }
        }
    } else {
        let _e225 = vK_1;
        if (_e225 < 1.5f) {
            let _e232 = lin(vec3<f32>(0.12f, 0.31f, 0.25f));
            let _e237 = lin(vec3<f32>(0.22f, 0.44f, 0.3f));
            let _e238 = hu;
            a_2 = mix(_e232, _e237, vec3(_e238));
        } else {
            let _e241 = vK_1;
            if (_e241 < 2.5f) {
                let _e244 = vY_1;
                if (_e244 < 0.2f) {
                    let _e251 = lin(vec3<f32>(0.52f, 0.42f, 0.32f));
                    local_2 = _e251;
                } else {
                    let _e256 = lin(vec3<f32>(0.34f, 0.6f, 0.27f));
                    let _e261 = lin(vec3<f32>(0.55f, 0.74f, 0.32f));
                    let _e262 = hu;
                    local_2 = mix(_e256, _e261, vec3(_e262));
                }
                let _e266 = local_2;
                a_2 = _e266;
            } else {
                let _e267 = vK_1;
                if (_e267 > 4.5f) {
                    let _e270 = vY_1;
                    if (_e270 > 0.8f) {
                        let _e277 = lin(vec3<f32>(0.9f, 0.32f, 0.26f));
                        local_4 = _e277;
                    } else {
                        let _e278 = vY_1;
                        if (abs((_e278 - 0.42f)) < 0.1f) {
                            let _e288 = lin(vec3<f32>(0.9f, 0.36f, 0.3f));
                            local_3 = _e288;
                        } else {
                            let _e293 = lin(vec3<f32>(0.99f, 0.97f, 0.93f));
                            local_3 = _e293;
                        }
                        let _e295 = local_3;
                        local_4 = _e295;
                    }
                    let _e297 = local_4;
                    a_2 = _e297;
                } else {
                    let _e298 = vK_1;
                    if (_e298 < 3.5f) {
                        let _e301 = vY_1;
                        if (_e301 > 0.8f) {
                            let _e308 = lin(vec3<f32>(0.86f, 0.44f, 0.32f));
                            let _e313 = lin(vec3<f32>(0.95f, 0.62f, 0.42f));
                            let _e314 = hu;
                            local_5 = mix(_e308, _e313, vec3(fract((_e314 * 7f))));
                        } else {
                            let _e324 = lin(vec3<f32>(0.98f, 0.94f, 0.86f));
                            local_5 = _e324;
                        }
                        let _e326 = local_5;
                        a_2 = _e326;
                    } else {
                        let _e331 = lin(vec3<f32>(0.44f, 0.4f, 0.4f));
                        let _e336 = lin(vec3<f32>(0.66f, 0.6f, 0.55f));
                        let _e337 = hu;
                        let _e342 = vY_1;
                        a_2 = (mix(_e331, _e336, vec3(_e337)) * (0.7f + (0.3f * _e342)));
                    }
                }
            }
        }
    }
    let _e347 = vK_1;
    let _e349 = vK_1;
    c0_ = (step(2.5f, _e347) * step(_e349, 3.5f));
    let _e357 = nl;
    let _e363 = nl;
    band = ((0.35f * smoothstep(-0.25f, 0.25f, _e357)) + (0.65f * smoothstep(0.22f, 0.48f, _e363)));
    let _e368 = a_2;
    let _e370 = leaf;
    a_2 = (_e368 * (1f + (_e370 * 0.5f)));
    let _e375 = vK_1;
    if (_e375 > 2.5f) {
        local_6 = 1f;
    } else {
        let _e383 = vY_1;
        local_6 = mix(0.34f, 1.12f, smoothstep(0f, 0.95f, _e383));
    }
    let _e387 = local_6;
    foot = _e387;
    let _e389 = vK_1;
    if (_e389 > 4.5f) {
        c0_ = 1f;
    }
    let _e393 = c0_;
    if (_e393 > 0.5f) {
        local_7 = 1f;
    } else {
        let _e399 = vRel_1;
        local_7 = mix(0.3f, 1.15f, _e399);
    }
    let _e402 = local_7;
    rl = _e402;
    let _e404 = a_2;
    let _e405 = global.uShade;
    let _e406 = leafAmb(_e405);
    let _e409 = n;
    let _e414 = foot;
    let _e418 = vRel_1;
    let _e421 = global.uSun;
    let _e422 = vShd_1;
    let _e424 = band;
    let _e426 = rl;
    let _e429 = vK_1;
    if (_e429 < 2.5f) {
        let _e433 = vGust_1;
        local_8 = (0.45f * _e433);
    } else {
        local_8 = 0f;
    }
    let _e437 = local_8;
    let _e442 = foot;
    c_4 = (_e404 * ((((_e406 * (0.6f + (0.4f * _e409.y))) * _e414) * mix(0.72f, 1f, _e418)) + (((((_e421 * _e422) * _e424) * _e426) * (1.8f + _e437)) * mix(0.6f, 1f, _e442))));
    let _e448 = vK_1;
    if (_e448 < 1.5f) {
        let _e451 = c_4;
        let _e452 = a_2;
        let _e453 = global.uSun;
        let _e455 = vShd_1;
        let _e457 = d;
        let _e459 = global.uL;
        let _e468 = vY_1;
        c_4 = (_e451 + (((((_e452 * _e453) * _e455) * pow(max(dot(normalize(_e457), _e459), 0f), 3f)) * 0.35f) * _e468));
    }
    let _e471 = c_4;
    let _e472 = a_2;
    let _e475 = a_2;
    let _e488 = vLm_1;
    let _e490 = global.uLamp;
    let _e492 = vK_1;
    if (_e492 < 1.5f) {
        let _e497 = vY_1;
        local_9 = (1.15f - (0.95f * _e497));
    } else {
        local_9 = 0.8f;
    }
    let _e502 = local_9;
    c_4 = (_e471 + ((((((_e472 * 0.7f) + vec3((dot(_e475, vec3(0.33f)) * 0.3f))) * vec3<f32>(1.05f, 0.45f, 0.15f)) * _e488) * _e490) * _e502));
    let _e505 = vK_1;
    let _e508 = vK_1;
    if ((_e505 > 2.5f) && (_e508 < 3.5f)) {
        let _e512 = c_4;
        let _e513 = vGust_1;
        let _e514 = vY_1;
        if (_e514 < 0.8f) {
            let _e525 = hu;
            local_10 = mix(vec3<f32>(1.7f, 0.8f, 0.26f), vec3<f32>(1.6f, 1.1f, 0.62f), vec3(fract((_e525 * 5f))));
        } else {
            local_10 = vec3<f32>(0.05f, 0.03f, 0.015f);
        }
        let _e536 = local_10;
        c_4 = (_e512 + (_e513 * _e536));
    }
    let _e539 = vK_1;
    if (_e539 > 4.5f) {
        let _e542 = c_4;
        let _e543 = global.uNight;
        let _e546 = vY_1;
        c_4 = (_e542 + ((_e543 * smoothstep(0.72f, 0.8f, _e546)) * vec3<f32>(3f, 2.2f, 1.1f)));
    }
    let _e555 = c_4;
    let _e556 = t_2;
    let _e557 = d;
    let _e559 = aerial(_e555, _e556, normalize(_e557));
    let _e560 = t_2;
    o = vec4<f32>(_e559.x, _e559.y, _e559.z, _e560);
    return;
}

@fragment
fn main(@location(0) vN: vec3<f32>, @location(1) vP: vec3<f32>, @location(2) vO: vec3<f32>, @location(3) vY: f32, @location(4) vShd: f32, @location(5) vRel: f32, @location(6) vTone: f32, @location(7) vGust: f32, @location(8) vLm: f32, @location(9) @interpolate(flat) vK: f32, @location(10) @interpolate(flat) vHue: f32) -> FragmentOutput {
    vN_1 = vN;
    vP_1 = vP;
    vO_1 = vO;
    vY_1 = vY;
    vShd_1 = vShd;
    vRel_1 = vRel;
    vTone_1 = vTone;
    vGust_1 = vGust;
    vLm_1 = vLm;
    vK_1 = vK;
    vHue_1 = vHue;
    main_1();
    let _e23 = o;
    return FragmentOutput(_e23);
}

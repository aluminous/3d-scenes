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
@group(1) @binding(0)
var T_tT: texture_2d<f32>;
@group(1) @binding(1)
var S_tT: sampler;
@group(1) @binding(2)
var T_tN: texture_2d<f32>;
@group(1) @binding(3)
var S_tN: sampler;
var<private> o: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn pcg(v: vec3<u32>) -> vec3<u32> {
    var v_1: vec3<u32>;

    v_1 = v;
    let _e2 = v_1;
    v_1 = ((_e2 * 1664525u) + vec3(1013904223u));
    let _e9 = v_1;
    let _e11 = v_1;
    let _e13 = v_1;
    v_1.x = (_e9.x + (_e11.y * _e13.z));
    let _e18 = v_1;
    let _e20 = v_1;
    let _e22 = v_1;
    v_1.y = (_e18.y + (_e20.z * _e22.x));
    let _e27 = v_1;
    let _e29 = v_1;
    let _e31 = v_1;
    v_1.z = (_e27.z + (_e29.x * _e31.y));
    let _e35 = v_1;
    let _e36 = v_1;
    v_1 = (_e35 ^ (_e36 >> vec3(16u)));
    let _e42 = v_1;
    let _e44 = v_1;
    let _e46 = v_1;
    v_1.x = (_e42.x + (_e44.y * _e46.z));
    let _e51 = v_1;
    let _e53 = v_1;
    let _e55 = v_1;
    v_1.y = (_e51.y + (_e53.z * _e55.x));
    let _e60 = v_1;
    let _e62 = v_1;
    let _e64 = v_1;
    v_1.z = (_e60.z + (_e62.x * _e64.y));
    let _e68 = v_1;
    return _e68;
}

fn h3_(p: vec3<i32>) -> vec3<f32> {
    var p_1: vec3<i32>;

    p_1 = p;
    let _e2 = p_1;
    let _e7 = pcg(vec3<u32>((_e2 + vec3(4096i))));
    return (vec3<f32>(_e7) / vec3(4294967300f));
}

fn H(p_2: vec2<f32>, lod: f32) -> f32 {
    var p_3: vec2<f32>;
    var lod_1: f32;
    var h: f32;
    var a: vec4<f32>;
    var b: vec4<f32>;
    var k: f32;

    p_3 = p_2;
    lod_1 = lod;
    let _e8 = p_3;
    let _e12 = lod_1;
    let _e13 = textureSampleLevel(T_tT, S_tT, (_e8 / vec2(56f)), _e12);
    h = _e13.x;
    let _e16 = h;
    if (_e16 < -0.031f) {
        let _e19 = h;
        return _e19;
    }
    let _e20 = p_3;
    let _e25 = lod_1;
    let _e29 = textureSampleLevel(T_tN, S_tN, (_e20 / vec2(1.9f)), max(0f, (_e25 - 1f)));
    a = _e29;
    let _e31 = p_3;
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

fn landUse(p_4: vec2<f32>, m: f32, sl: f32) -> vec4<f32> {
    var p_5: vec2<f32>;
    var m_1: f32;
    var sl_1: f32;
    var a_1: f32;
    var b_1: f32;
    var T: vec4<f32>;
    var v_2: f32;
    var dry: f32;
    var flat: f32;
    var farm: f32;
    var ham: f32;
    var f: f32;
    var pn: f32;
    var path: f32;

    p_5 = p_4;
    m_1 = m;
    sl_1 = sl;
    let _e10 = p_5;
    let _e18 = textureSampleLevel(T_tN, S_tN, ((_e10 / vec2(7.3f)) + vec2(0.21f)), 0f);
    a_1 = _e18.x;
    let _e21 = p_5;
    let _e29 = textureSampleLevel(T_tN, S_tN, ((_e21 / vec2(2.6f)) + vec2(0.6f)), 1f);
    b_1 = _e29.x;
    let _e32 = p_5;
    let _e37 = textureSampleLevel(T_tT, S_tT, (_e32 / vec2(56f)), 0f);
    T = _e37;
    let _e39 = T;
    v_2 = _e39.y;
    let _e44 = T;
    dry = smoothstep(0.27f, 0.1f, _e44.z);
    let _e50 = sl_1;
    flat = smoothstep(0.13f, 0.04f, _e50);
    let _e53 = v_2;
    let _e56 = sl_1;
    let _e61 = m_1;
    let _e66 = m_1;
    let _e71 = b_1;
    let _e74 = a_1;
    let _e80 = dry;
    farm = (((((_e53 * smoothstep(0.19f, 0.1f, _e56)) * smoothstep(6f, 12f, _e61)) * smoothstep(210f, 120f, _e66)) * smoothstep(0.4f, 0.46f, ((_e71 * 0.6f) + (_e74 * 0.4f)))) * _e80);
    let _e83 = v_2;
    let _e84 = flat;
    let _e88 = m_1;
    let _e93 = m_1;
    let _e98 = a_1;
    let _e101 = b_1;
    let _e107 = dry;
    ham = (((((_e83 * _e84) * smoothstep(4f, 8f, _e88)) * smoothstep(75f, 30f, _e93)) * smoothstep(0.4f, 0.52f, ((_e98 * 0.4f) + (_e101 * 0.6f)))) * _e107);
    let _e112 = a_1;
    let _e115 = b_1;
    let _e122 = sl_1;
    let _e129 = m_1;
    let _e136 = T;
    let _e144 = sl_1;
    let _e149 = m_1;
    let _e154 = m_1;
    let _e155 = b_1;
    f = (((smoothstep(0.45f, 0.56f, (((((_e112 * 0.45f) + (_e115 * 0.55f)) + (0.1f * smoothstep(0.02f, 0.12f, _e122))) + (0.05f * smoothstep(60f, 200f, _e129))) + (0.12f * smoothstep(0.02f, 0.2f, _e136.z)))) * smoothstep(0.31f, 0.2f, _e144)) * smoothstep(4f, 9f, _e149)) * smoothstep(620f, 390f, (_e154 + ((_e155 - 0.5f) * 400f))));
    let _e164 = p_5;
    let _e172 = textureSampleLevel(T_tN, S_tN, ((_e164 / vec2(5.3f)) + vec2(0.13f)), 2.2f);
    pn = abs((_e172.x - 0.5f));
    let _e180 = pn;
    let _e184 = sl_1;
    let _e189 = m_1;
    let _e194 = m_1;
    path = (((smoothstep(0.0125f, 0.006f, _e180) * smoothstep(0.17f, 0.09f, _e184)) * smoothstep(3f, 6f, _e189)) * smoothstep(330f, 200f, _e194));
    let _e198 = f;
    let _e200 = farm;
    let _e204 = path;
    let _e207 = dry;
    let _e209 = farm;
    let _e210 = ham;
    let _e211 = path;
    return vec4<f32>((((_e198 * (1f - _e200)) * (1f - _e204)) * _e207), _e209, _e210, _e211);
}

fn main_1() {
    var c: vec2<i32>;
    var r: vec3<f32>;
    var q: vec3<f32>;
    var p_6: vec2<f32>;
    var h_1: f32;
    var m_2: f32;
    var e: f32 = 0.03f;
    var g: vec2<f32>;
    var sl_2: f32;
    var L: vec4<f32>;
    var k_1: f32 = -1f;
    var s: f32 = 0f;
    var town: f32;
    var edge: f32;
    var local: f32;
    var local_1: f32;
    var local_2: f32;
    var up: f32;
    var local_3: f32;

    let _e6 = gl_FragCoord_1;
    c = vec2<i32>(_e6.xy);
    let _e10 = c;
    let _e12 = global.uLy;
    let _e19 = h3_(vec3<i32>(_e10.x, _e10.y, (7i + (_e12 * 10i))));
    r = _e19;
    let _e21 = c;
    let _e23 = global.uLy;
    let _e30 = h3_(vec3<i32>(_e21.x, _e21.y, (8i + (_e23 * 10i))));
    q = _e30;
    let _e32 = c;
    let _e34 = r;
    p_6 = (((vec2<f32>(_e32) + _e34.xy) / vec2(1280f)) * 56f);
    let _e43 = p_6;
    let _e45 = H(_e43, 0f);
    h_1 = _e45;
    let _e47 = h_1;
    m_2 = (_e47 * 1000f);
    o = vec4(0f);
    let _e53 = m_2;
    if (_e53 < -7f) {
        return;
    }
    let _e58 = p_6;
    let _e59 = e;
    let _e64 = H((_e58 + vec2<f32>(_e59, 0f)), 0f);
    let _e65 = p_6;
    let _e66 = e;
    let _e71 = H((_e65 - vec2<f32>(_e66, 0f)), 0f);
    let _e73 = p_6;
    let _e74 = e;
    let _e79 = H((_e73 + vec2<f32>(0f, _e74)), 0f);
    let _e80 = p_6;
    let _e81 = e;
    let _e86 = H((_e80 - vec2<f32>(0f, _e81)), 0f);
    let _e90 = e;
    g = (vec2<f32>((_e64 - _e71), (_e79 - _e86)) / vec2((2f * _e90)));
    let _e97 = g;
    let _e98 = g;
    sl_2 = (1f - inverseSqrt((1f + dot(_e97, _e98))));
    let _e104 = p_6;
    let _e105 = m_2;
    let _e106 = sl_2;
    let _e107 = landUse(_e104, _e105, _e106);
    L = _e107;
    let _e113 = global.uLy;
    if (_e113 == 1i) {
        {
            let _e116 = p_6;
            let _e121 = textureSampleLevel(T_tT, S_tT, (_e116 / vec2(56f)), 2f);
            town = _e121.y;
            let _e124 = town;
            let _e127 = sl_2;
            let _e131 = L;
            let _e135 = m_2;
            let _e139 = q;
            let _e144 = m_2;
            let _e147 = m_2;
            let _e151 = q;
            let _e156 = town;
            if (((_e124 > 0.3f) && (_e127 < 0.16f)) && ((((_e131.w > 0.35f) && (_e135 > 2f)) && (_e139.z < 0.62f)) || (((_e144 > 1.6f) && (_e147 < 4.2f)) && (_e151.z < (0.55f * smoothstep(0.35f, 0.7f, _e156)))))) {
                {
                    let _e163 = r;
                    let _e164 = _e163.xy;
                    let _e167 = q;
                    o = vec4<f32>(_e164.x, _e164.y, 0.5f, ((192f + floor((_e167.y * 31f))) / 255f));
                    return;
                }
            }
            let _e178 = m_2;
            let _e181 = L;
            let _e186 = L;
            let _e191 = L;
            if ((((_e178 < 2.5f) || (_e181.w > 0.4f)) || (_e186.y > 0.5f)) || (_e191.z > 0.8f)) {
                return;
            }
            let _e196 = L;
            let _e199 = L;
            edge = ((_e196.x * (1f - _e199.x)) * 4f);
            let _e206 = sl_2;
            if (_e206 > 0.24f) {
                {
                    let _e209 = q;
                    if (_e209.z < 0.16f) {
                        {
                            let _e213 = r;
                            if (_e213.z < 0.5f) {
                                local = 4f;
                            } else {
                                local = 0f;
                            }
                            let _e220 = local;
                            k_1 = _e220;
                            let _e223 = q;
                            s = (0.12f + (0.16f * _e223.x));
                        }
                    }
                }
            } else {
                let _e227 = m_2;
                let _e230 = q;
                if ((_e227 < 14f) && (_e230.z < 0.16f)) {
                    {
                        let _e235 = r;
                        if (_e235.z < 0.6f) {
                            local_1 = 2f;
                        } else {
                            local_1 = 0f;
                        }
                        let _e242 = local_1;
                        k_1 = _e242;
                        let _e243 = k_1;
                        if (_e243 > 1f) {
                            let _e248 = q;
                            local_2 = (0.34f + (0.2f * _e248.x));
                        } else {
                            let _e254 = q;
                            local_2 = (0.16f + (0.1f * _e254.x));
                        }
                        let _e259 = local_2;
                        s = _e259;
                    }
                } else {
                    let _e260 = q;
                    let _e263 = edge;
                    let _e265 = L;
                    let _e272 = m_2;
                    if (_e260.z < max((0.45f * _e263), max((_e265.x * 0.4f), (0.1f * smoothstep(4f, 9f, _e272))))) {
                        {
                            k_1 = 0f;
                            let _e281 = q;
                            let _e284 = q;
                            let _e289 = L;
                            s = ((0.16f + ((0.24f * _e281.x) * _e284.x)) + (0.1f * _e289.x));
                        }
                    }
                }
            }
        }
    } else {
        let _e293 = m_2;
        if (_e293 < 1.2f) {
            {
                let _e296 = r;
                let _e302 = sl_2;
                if (_e296.z < (0.01f + (0.05f * smoothstep(0.25f, 0.5f, _e302)))) {
                    {
                        k_1 = 4f;
                        let _e310 = q;
                        let _e313 = q;
                        s = (0.25f + ((0.6f * _e310.x) * _e313.x));
                    }
                }
            }
        } else {
            let _e317 = m_2;
            let _e320 = m_2;
            let _e324 = sl_2;
            let _e328 = r;
            if ((((_e317 > 3f) && (_e320 < 18f)) && (_e324 < 0.14f)) && (_e328.z > 0.95f)) {
                {
                    k_1 = 5f;
                    s = 0.75f;
                }
            } else {
                let _e335 = r;
                let _e337 = L;
                if (_e335.z < (_e337.z * 0.34f)) {
                    {
                        k_1 = 3f;
                        let _e345 = q;
                        s = (0.35f + (0.3f * _e345.x));
                    }
                } else {
                    let _e349 = m_2;
                    let _e352 = m_2;
                    let _e356 = q;
                    let _e360 = m_2;
                    let _e366 = sl_2;
                    if (((_e349 < 20f) && (_e352 > 2.2f)) && (_e356.z < ((smoothstep(24f, 5f, _e360) * 0.42f) * smoothstep(0.2f, 0.08f, _e366)))) {
                        {
                            k_1 = 2f;
                            let _e374 = q;
                            s = (0.45f + (0.35f * _e374.x));
                        }
                    } else {
                        let _e378 = q;
                        let _e380 = L;
                        let _e387 = m_2;
                        let _e392 = sl_2;
                        let _e396 = L;
                        if (_e378.z < max((_e380.x * 0.97f), (((0.045f * smoothstep(3f, 8f, _e387)) * smoothstep(0.3f, 0.2f, _e392)) * (1f - (_e396.y * 0.7f))))) {
                            {
                                let _e406 = m_2;
                                let _e407 = q;
                                up = smoothstep(170f, 420f, (_e406 + ((_e407.y - 0.5f) * 200f)));
                                let _e416 = r;
                                let _e421 = up;
                                if ((_e416.z * 1.1f) > (1.02f - (_e421 * 0.75f))) {
                                    local_3 = 1f;
                                } else {
                                    local_3 = 0f;
                                }
                                let _e429 = local_3;
                                k_1 = _e429;
                                let _e432 = q;
                                let _e434 = q;
                                let _e440 = up;
                                s = (mix(0.42f, 0.85f, (_e432.x * _e434.x)) * mix(1f, 0.8f, _e440));
                            }
                        } else {
                            let _e443 = sl_2;
                            let _e446 = q;
                            if ((_e443 > 0.27f) && (_e446.z < 0.05f)) {
                                {
                                    k_1 = 4f;
                                    let _e454 = q;
                                    s = (0.25f + (0.35f * _e454.x));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let _e458 = k_1;
    if (_e458 < 0f) {
        return;
    }
    let _e461 = r;
    let _e462 = _e461.xy;
    let _e463 = s;
    let _e464 = k_1;
    let _e467 = q;
    o = vec4<f32>(_e462.x, _e462.y, _e463, (((_e464 * 32f) + floor((_e467.y * 31f))) / 255f));
    return;
}

@fragment
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e3 = o;
    return FragmentOutput(_e3);
}

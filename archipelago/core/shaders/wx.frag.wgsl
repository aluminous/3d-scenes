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
@group(1) @binding(6)
var T_tW0_: texture_2d<f32>;
@group(1) @binding(7)
var S_tW0_: sampler;
var<private> o: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn main_1() {
    var p: vec2<f32>;
    var a: vec4<f32>;
    var b: vec4<f32>;
    var e: vec4<f32>;
    var c: f32;
    var core: f32;
    var g: f32;
    var local: f32;
    var dk: f32 = 0f;
    var i: i32 = 0i;
    var d: vec2<f32>;
    var q: f32;
    var i_1: i32 = 0i;
    var d_1: vec2<f32>;
    var R: f32;
    var n: f32;
    var dm: f32;
    var tp: f32;
    var rg: f32;
    var j: i32;
    var t: f32;
    var local_1: vec2<f32>;
    var q_1: vec2<f32>;
    var local_2: f32;
    var x: f32;
    var u: f32;
    var local_3: f32;
    var y: f32;
    var e0_: vec2<f32>;

    let _e20 = gl_FragCoord_1;
    p = (_e20.xy / vec2(1024f));
    let _e26 = p;
    let _e28 = textureSampleLevel(T_tW0_, S_tW0_, _e26, 0f);
    a = _e28;
    let _e30 = p;
    let _e35 = global.uT;
    let _e42 = textureSampleLevel(T_tW0_, S_tW0_, ((_e30 + vec2<f32>(0.37f, 0.61f)) + (_e35 * vec2<f32>(0.00055f, -0.0004f))), 0f);
    b = _e42;
    let _e44 = p;
    let _e51 = global.uT;
    let _e58 = textureSampleLevel(T_tW0_, S_tW0_, (((_e44 * 2f) + vec2<f32>(0.13f, 0.29f)) - (_e51 * vec2<f32>(0.0005f, 0.0007f))), 0f);
    e = _e58;
    let _e62 = a;
    let _e64 = b;
    let _e70 = a;
    let _e77 = a;
    let _e79 = e;
    let _e88 = e;
    c = ((((0.475f + (0.44f * (_e62.x + _e64.x))) + (0.42f * (_e70.y - 0.72f))) + (0.13f * (mix(_e77.z, _e79.y, 0.5f) - 0.72f))) + (0.06f * _e88.x));
    let _e95 = c;
    core = smoothstep(0.62f, 0.8f, _e95);
    let _e100 = core;
    let _e104 = b;
    let _e106 = a;
    let _e115 = a;
    g = ((0.2f + ((0.8f * _e100) * smoothstep(-0.3f, 0.28f, (_e104.w + (_e106.w * 0.6f))))) + (0.22f * (_e115.w + 0.1f)));
    let _e122 = c;
    if (_e122 < 0.8f) {
        let _e125 = c;
        local = _e125;
    } else {
        let _e128 = c;
        local = (0.8f + (0.4f * (_e128 - 0.8f)));
    }
    let _e134 = local;
    c = _e134;
    let _e137 = global.uSquall;
    if (_e137 > 0f) {
        loop {
            let _e142 = i;
            if !((_e142 < 5i)) {
                break;
            }
            {
                let _e149 = p;
                let _e152 = global.uW1_;
                let _e154 = i;
                let _e156 = global.uSq[_e154];
                let _e159 = i;
                let _e161 = global.uSl[_e159];
                d = ((((_e149 * 38f) + _e152) - _e156.xy) - _e161.zw);
                let _e165 = d;
                let _e167 = d;
                d = (_e165 - (38f * floor(((_e167 / vec2(38f)) + vec2(0.5f)))));
                let _e177 = d;
                let _e179 = i;
                let _e181 = global.uSr[_e179];
                q = (length(_e177) / _e181.x);
                let _e185 = c;
                let _e186 = i;
                let _e188 = global.uSr[_e186];
                let _e194 = q;
                let _e199 = q;
                c = (_e185 - (((_e188.y * 0.34f) * smoothstep(1.1f, 1.7f, _e194)) * smoothstep(4f, 2.3f, _e199)));
            }
            continuing {
                let _e146 = i;
                i = (_e146 + 1i);
            }
        }
    }
    let _e203 = global.uSquall;
    if (_e203 > 0f) {
        loop {
            let _e208 = i_1;
            if !((_e208 < 5i)) {
                break;
            }
            let _e215 = i_1;
            let _e217 = global.uSr[_e215];
            if (_e217.y > 0.004f) {
                {
                    let _e221 = p;
                    let _e224 = global.uW1_;
                    let _e226 = i_1;
                    let _e228 = global.uSq[_e226];
                    let _e231 = i_1;
                    let _e233 = global.uSl[_e231];
                    d_1 = ((((_e221 * 38f) + _e224) - _e228.xy) - _e233.zw);
                    let _e237 = d_1;
                    let _e239 = d_1;
                    d_1 = (_e237 - (38f * floor(((_e239 / vec2(38f)) + vec2(0.5f)))));
                    let _e249 = i_1;
                    let _e251 = global.uSr[_e249];
                    R = _e251.x;
                    let _e254 = p;
                    let _e258 = textureSampleLevel(T_tN, S_tN, (_e254 * 9f), 1f);
                    n = (_e258.x - 0.5f);
                    dm = 0f;
                    tp = 0f;
                    let _e267 = d_1;
                    let _e269 = R;
                    rg = (length(_e267) / _e269);
                    let _e272 = d_1;
                    let _e273 = n;
                    let _e274 = p;
                    let _e281 = textureSampleLevel(T_tN, S_tN, ((_e274 * 9f) + vec2(0.4f)), 1f);
                    let _e286 = R;
                    d_1 = (_e272 + ((vec2<f32>(_e273, (_e281.x - 0.5f)) * _e286) * 0.34f));
                    j = 0i;
                    loop {
                        let _e293 = j;
                        if !((_e293 < 5i)) {
                            break;
                        }
                        {
                            let _e300 = i_1;
                            let _e302 = global.uSr[_e300];
                            let _e306 = j;
                            t = ((_e302.w * 2.1f) + (f32(_e306) * 2.4f));
                            let _e312 = j;
                            if (_e312 == 0i) {
                                local_1 = vec2(0f);
                            } else {
                                let _e317 = t;
                                let _e319 = t;
                                let _e322 = R;
                                let _e326 = j;
                                local_1 = ((vec2<f32>(cos(_e317), sin(_e319)) * _e322) * (0.46f + (0.08f * f32(_e326))));
                            }
                            let _e332 = local_1;
                            q_1 = _e332;
                            let _e334 = d_1;
                            let _e335 = q_1;
                            let _e338 = R;
                            let _e339 = j;
                            if (_e339 == 0i) {
                                local_2 = 1.55f;
                            } else {
                                let _e345 = j;
                                local_2 = (1.2f - (0.09f * f32(_e345)));
                            }
                            let _e350 = local_2;
                            x = (length((_e334 - _e335)) / (_e338 * _e350));
                            let _e356 = x;
                            u = max(0f, (1f - _e356));
                            let _e360 = dm;
                            let _e361 = u;
                            dm = max(_e360, _e361);
                            let _e363 = tp;
                            let _e364 = j;
                            if (_e364 == 0i) {
                                local_3 = 0.5f;
                            } else {
                                let _e370 = j;
                                local_3 = (0.42f - (0.05f * f32(_e370)));
                            }
                            let _e375 = local_3;
                            let _e377 = u;
                            tp = max(_e363, (_e375 * sqrt(min(1f, (_e377 * 2.6f)))));
                        }
                        continuing {
                            let _e297 = j;
                            j = (_e297 + 1i);
                        }
                    }
                    let _e384 = i_1;
                    let _e386 = global.uSr[_e384];
                    y = _e386.y;
                    let _e389 = c;
                    let _e392 = dm;
                    let _e395 = global.uCover;
                    let _e397 = n;
                    let _e401 = y;
                    let _e404 = rg;
                    c = mix(_e389, (((0.665f + (0.2f * _e392)) - _e395) + (_e397 * 0.17f)), (_e401 * smoothstep(2.05f, 1.55f, _e404)));
                    let _e408 = g;
                    let _e409 = g;
                    let _e413 = tp;
                    let _e416 = y;
                    let _e419 = dm;
                    g = mix(_e408, max((_e409 * 0.8f), (0.12f + _e413)), (_e416 * smoothstep(0f, 0.18f, _e419)));
                    let _e423 = p;
                    let _e426 = global.uW1_;
                    let _e428 = i_1;
                    let _e430 = global.uSq[_e428];
                    e0_ = (((_e423 * 38f) + _e426) - _e430.xy);
                    let _e434 = e0_;
                    let _e436 = e0_;
                    e0_ = (_e434 - (38f * floor(((_e436 / vec2(38f)) + vec2(0.5f)))));
                    let _e446 = dk;
                    let _e447 = i_1;
                    let _e449 = global.uSq[_e447];
                    let _e454 = dm;
                    let _e459 = e0_;
                    let _e461 = i_1;
                    let _e463 = global.uSq[_e461];
                    let _e466 = n;
                    dk = max(_e446, (_e449.w * max((0.6f * smoothstep(0.1f, 0.5f, _e454)), smoothstep(1.55f, 0.75f, ((length(_e459) / _e463.z) + (_e466 * 0.9f))))));
                }
            }
            continuing {
                let _e212 = i_1;
                i_1 = (_e212 + 1i);
            }
        }
    }
    let _e474 = c;
    let _e478 = g;
    let _e482 = dk;
    o = vec4<f32>(clamp(_e474, 0f, 1.5f), clamp(_e478, 0.06f, 1f), _e482, 1f);
    return;
}

@fragment
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e3 = o;
    return FragmentOutput(_e3);
}

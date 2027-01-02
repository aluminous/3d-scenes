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

struct IslandsB {
    uI: array<vec4<f32>, 40>,
    uJ: array<vec4<f32>, 40>,
}

struct FragmentOutput {
    @location(0) o: vec4<f32>,
}

@group(0) @binding(0)
var<uniform> global: GlobalsB;
@group(0) @binding(2)
var<uniform> global_1: IslandsB;
var<private> o_1: vec4<f32>;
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

fn md(a: i32, n: i32) -> i32 {
    var a_1: i32;
    var n_1: i32;

    a_1 = a;
    n_1 = n;
    let _e4 = a_1;
    let _e5 = n_1;
    let _e7 = n_1;
    let _e9 = n_1;
    return (((_e4 % _e5) + _e7) % _e9);
}

fn perlin(p_2: vec2<f32>, per: i32, s: i32) -> f32 {
    var p_3: vec2<f32>;
    var per_1: i32;
    var s_1: i32;
    var i: vec2<i32>;
    var f: vec2<f32>;
    var u: vec2<f32>;
    var v_2: array<f32, 4>;
    var k: i32 = 0i;
    var o: vec2<i32>;
    var a_2: f32;

    p_3 = p_2;
    per_1 = per;
    s_1 = s;
    let _e6 = p_3;
    i = vec2<i32>(floor(_e6));
    let _e10 = p_3;
    f = fract(_e10);
    let _e13 = f;
    let _e14 = f;
    let _e16 = f;
    let _e18 = f;
    let _e19 = f;
    u = (((_e13 * _e14) * _e16) * ((_e18 * ((_e19 * 6f) - vec2(15f))) + vec2(10f)));
    loop {
        let _e34 = k;
        if !((_e34 < 4i)) {
            break;
        }
        {
            let _e41 = k;
            let _e44 = k;
            o = vec2<i32>((_e41 & 1i), (_e44 >> 1u));
            let _e49 = i;
            let _e51 = o;
            let _e54 = per_1;
            let _e55 = md((_e49.x + _e51.x), _e54);
            let _e56 = i;
            let _e58 = o;
            let _e61 = per_1;
            let _e62 = md((_e56.y + _e58.y), _e61);
            let _e63 = s_1;
            let _e65 = h3_(vec3<i32>(_e55, _e62, _e63));
            a_2 = (_e65.x * 6.2832f);
            let _e70 = k;
            let _e72 = a_2;
            let _e74 = a_2;
            let _e77 = f;
            let _e78 = o;
            v_2[_e70] = dot(vec2<f32>(cos(_e72), sin(_e74)), (_e77 - vec2<f32>(_e78)));
        }
        continuing {
            let _e38 = k;
            k = (_e38 + 1i);
        }
    }
    let _e83 = v_2[0];
    let _e85 = v_2[1];
    let _e86 = u;
    let _e90 = v_2[2];
    let _e92 = v_2[3];
    let _e93 = u;
    let _e96 = u;
    return (mix(mix(_e83, _e85, _e86.x), mix(_e90, _e92, _e93.x), _e96.y) * 1.5f);
}

fn pfbm(p_4: vec2<f32>, per_2: i32, oct: i32, s_2: i32) -> f32 {
    var p_5: vec2<f32>;
    var per_3: i32;
    var oct_1: i32;
    var s_3: i32;
    var a_3: f32 = 0.5f;
    var r: f32 = 0f;
    var i_1: i32 = 0i;

    p_5 = p_4;
    per_3 = per_2;
    oct_1 = oct;
    s_3 = s_2;
    loop {
        let _e14 = i_1;
        let _e15 = oct_1;
        if !((_e14 < _e15)) {
            break;
        }
        {
            let _e21 = r;
            let _e22 = a_3;
            let _e23 = p_5;
            let _e24 = per_3;
            let _e27 = per_3;
            let _e28 = s_3;
            let _e29 = i_1;
            let _e31 = perlin((_e23 * f32(_e24)), _e27, (_e28 + _e29));
            r = (_e21 + (_e22 * _e31));
            let _e34 = per_3;
            per_3 = (_e34 * 2i);
            let _e37 = a_3;
            a_3 = (_e37 * 0.5f);
        }
        continuing {
            let _e18 = i_1;
            i_1 = (_e18 + 1i);
        }
    }
    let _e40 = r;
    return _e40;
}

fn ridge(p_6: vec2<f32>, per_4: i32, s_4: i32) -> f32 {
    var p_7: vec2<f32>;
    var per_5: i32;
    var s_5: i32;
    var a_4: f32 = 0.55f;
    var r_1: f32 = 0f;
    var w: f32 = 1f;
    var i_2: i32 = 0i;
    var n_2: f32;

    p_7 = p_6;
    per_5 = per_4;
    s_5 = s_4;
    loop {
        let _e14 = i_2;
        if !((_e14 < 6i)) {
            break;
        }
        {
            let _e22 = p_7;
            let _e23 = per_5;
            let _e26 = per_5;
            let _e27 = s_5;
            let _e28 = i_2;
            let _e30 = perlin((_e22 * f32(_e23)), _e26, (_e27 + _e28));
            n_2 = (1f - (abs(_e30) * 1.5f));
            let _e36 = n_2;
            n_2 = max(_e36, 0f);
            let _e39 = n_2;
            let _e40 = n_2;
            let _e41 = w;
            n_2 = (_e39 * (_e40 * _e41));
            let _e44 = n_2;
            w = clamp((_e44 * 1.6f), 0f, 1f);
            let _e50 = r_1;
            let _e51 = n_2;
            let _e52 = a_4;
            r_1 = (_e50 + (_e51 * _e52));
            let _e55 = a_4;
            a_4 = (_e55 * 0.48f);
            let _e58 = per_5;
            per_5 = (_e58 * 2i);
        }
        continuing {
            let _e18 = i_2;
            i_2 = (_e18 + 1i);
        }
    }
    let _e61 = r_1;
    return _e61;
}

fn smax(a_5: f32, b: f32, k_1: f32) -> f32 {
    var a_6: f32;
    var b_1: f32;
    var k_2: f32;
    var h: f32;

    a_6 = a_5;
    b_1 = b;
    k_2 = k_1;
    let _e6 = k_2;
    let _e7 = a_6;
    let _e8 = b_1;
    let _e14 = k_2;
    h = (max((_e6 - abs((_e7 - _e8))), 0f) / _e14);
    let _e17 = a_6;
    let _e18 = b_1;
    let _e20 = h;
    let _e21 = h;
    let _e23 = k_2;
    return (max(_e17, _e18) + (((_e20 * _e21) * _e23) * 0.25f));
}

fn main_1() {
    var u_1: vec2<f32>;
    var p_8: vec2<f32>;
    var s_6: i32;
    var w_1: vec2<f32>;
    var sd: f32 = -9f;
    var hgt: f32 = 0f;
    var i_3: i32 = 0i;
    var d: vec2<f32>;
    var c: f32;
    var sn: f32;
    var r_2: f32;
    var k_3: f32;
    var rg: f32;
    var nz: f32;
    var land: f32;
    var e: f32;
    var rw: f32;
    var R0_: f32;
    var rm: f32;
    var x: f32;
    var open: f32;
    var lagoon: f32;
    var slope: f32;
    var reefy: f32;
    var sea: f32;
    var local: f32;
    var h_1: f32;
    var bq: vec2<f32>;
    var bar: f32;
    var shelf: f32;
    var bank: f32;

    let _e10 = gl_FragCoord_1;
    u_1 = (_e10.xy / vec2(2048f));
    let _e16 = u_1;
    p_8 = (_e16 * 56f);
    let _e20 = global.uS;
    s_6 = (_e20 * 97i);
    let _e24 = u_1;
    let _e27 = s_6;
    let _e30 = pfbm(_e24, 14i, 5i, (_e27 + 1i));
    let _e31 = u_1;
    let _e34 = s_6;
    let _e37 = pfbm(_e31, 14i, 5i, (_e34 + 11i));
    let _e41 = u_1;
    let _e44 = s_6;
    let _e47 = pfbm(_e41, 60i, 4i, (_e44 + 21i));
    let _e48 = u_1;
    let _e51 = s_6;
    let _e54 = pfbm(_e48, 60i, 4i, (_e51 + 31i));
    w_1 = ((vec2<f32>(_e30, _e37) * 2.6f) + (vec2<f32>(_e47, _e54) * 0.5f));
    loop {
        let _e66 = i_3;
        let _e67 = global.uN;
        if !((_e66 < _e67)) {
            break;
        }
        {
            let _e73 = p_8;
            let _e74 = i_3;
            let _e76 = global_1.uI[_e74];
            d = (_e73 - _e76.xy);
            let _e80 = d;
            let _e82 = d;
            d = (_e80 - (56f * round((_e82 / vec2(56f)))));
            let _e89 = d;
            let _e90 = w_1;
            let _e93 = i_3;
            let _e95 = global_1.uI[_e93];
            d = (_e89 + (_e90 * min(1f, (0.25f + (_e95.z * 0.45f)))));
            let _e103 = i_3;
            let _e105 = global_1.uJ[_e103];
            c = cos(_e105.x);
            let _e109 = i_3;
            let _e111 = global_1.uJ[_e109];
            sn = sin(_e111.x);
            let _e115 = c;
            let _e116 = sn;
            let _e117 = sn;
            let _e119 = c;
            let _e123 = d;
            d = (mat2x2<f32>(vec2<f32>(_e115, _e116), vec2<f32>(-(_e117), _e119)) * _e123);
            let _e126 = d;
            let _e128 = i_3;
            let _e130 = global_1.uJ[_e128];
            let _e132 = d;
            let _e135 = d;
            let _e138 = i_3;
            let _e140 = global_1.uI[_e138];
            d.y = (_e126.y + (((_e130.w * _e132.x) * _e135.x) / _e140.z));
            let _e144 = d;
            let _e146 = i_3;
            let _e148 = global_1.uJ[_e146];
            let _e153 = i_3;
            let _e155 = global_1.uI[_e153];
            r_2 = (length((_e144 * vec2<f32>(1f, _e148.y))) / _e155.z);
            let _e160 = r_2;
            let _e162 = i_3;
            let _e164 = global_1.uI[_e162];
            let _e168 = i_3;
            let _e170 = global_1.uJ[_e168];
            k_3 = (((1f - _e160) * _e164.z) / mix(1f, _e170.y, 0.5f));
            let _e176 = i_3;
            let _e178 = global_1.uJ[_e176];
            if (_e178.z > 0.5f) {
                let _e183 = r_2;
                let _e188 = i_3;
                let _e190 = global_1.uI[_e188];
                let _e195 = u_1;
                let _e198 = s_6;
                let _e201 = pfbm(_e195, 30i, 3i, (_e198 + 41i));
                k_3 = (((((0.13f - abs((_e183 - 1f))) * _e190.z) * 0.9f) + (_e201 * 0.9f)) - 0.12f);
            } else {
                let _e207 = hgt;
                let _e208 = i_3;
                let _e210 = global_1.uI[_e208];
                let _e215 = r_2;
                hgt = max(_e207, (_e210.w * smoothstep(0f, 1.05f, (1f - _e215))));
            }
            let _e220 = sd;
            let _e221 = k_3;
            let _e223 = smax(_e220, _e221, 0.5f);
            sd = _e223;
        }
        continuing {
            let _e70 = i_3;
            i_3 = (_e70 + 1i);
        }
    }
    let _e224 = u_1;
    let _e225 = w_1;
    let _e230 = s_6;
    let _e233 = ridge((_e224 + (_e225 * 0.003f)), 20i, (_e230 + 51i));
    rg = _e233;
    let _e235 = u_1;
    let _e238 = s_6;
    let _e241 = pfbm(_e235, 24i, 5i, (_e238 + 61i));
    nz = _e241;
    let _e243 = sd;
    let _e249 = sd;
    let _e253 = hgt;
    let _e255 = rg;
    let _e262 = sd;
    land = (((_e243 * 0.05f) + (0.012f * smoothstep(0f, 0.12f, _e249))) + ((_e253 * (0.18f + (_e255 * 1.15f))) * smoothstep(0f, 0.9f, _e262)));
    let _e267 = land;
    let _e269 = nz;
    let _e275 = sd;
    let _e279 = hgt;
    land = (_e267 + (((max(0f, _e269) * 0.09f) * smoothstep(0.02f, 0.35f, _e275)) * step(0.01f, _e279)));
    let _e283 = sd;
    e = max(-(_e283), 0f);
    let _e288 = u_1;
    let _e291 = s_6;
    let _e294 = pfbm(_e288, 9i, 3i, (_e291 + 101i));
    rw = _e294;
    let _e298 = rw;
    let _e302 = nz;
    R0_ = ((0.72f + (0.9f * _e298)) + (0.3f * _e302));
    let _e308 = u_1;
    let _e311 = s_6;
    let _e314 = pfbm(_e308, 15i, 3i, (_e311 + 111i));
    rm = smoothstep(-0.16f, 0.1f, _e314);
    let _e317 = e;
    let _e318 = R0_;
    x = (_e317 - _e318);
    let _e321 = e;
    let _e327 = e;
    let _e334 = e;
    let _e335 = nz;
    let _e345 = e;
    let _e346 = nz;
    open = -(((((_e321 * 0.013f) + (0.004f * smoothstep(0f, 0.25f, _e327))) + (0.055f * smoothstep(0.5f, 1.9f, (_e334 + (_e335 * 1.1f))))) + (0.2f * smoothstep(1.4f, 5f, (_e345 + (_e346 * 1.4f))))));
    let _e359 = e;
    let _e364 = x;
    let _e369 = nz;
    lagoon = -(((0.0022f + ((0.005f * smoothstep(0f, 0.35f, _e359)) * smoothstep(0f, -0.3f, _e364))) + (0.0022f * (_e369 + 0.4f))));
    let _e380 = x;
    let _e387 = x;
    let _e394 = x;
    slope = -((((0.0035f + (0.017f * smoothstep(0.03f, 0.55f, _e380))) + (0.045f * smoothstep(0.45f, 1.7f, _e387))) + (0.2f * smoothstep(1.2f, 5f, _e394))));
    let _e400 = slope;
    let _e401 = lagoon;
    let _e402 = e;
    let _e409 = x;
    reefy = mix(_e400, min(_e401, (-(_e402) * 0.012f)), smoothstep(0.06f, -0.1f, _e409));
    let _e413 = reefy;
    let _e416 = rw;
    let _e422 = x;
    let _e429 = x;
    reefy = max(_e413, (((-0.0017f - (0.001f * _e416)) - (0.004f * smoothstep(0.02f, 0.1f, abs(_e422)))) - (1f * step(0.16f, abs(_e429)))));
    let _e435 = open;
    let _e436 = reefy;
    let _e437 = rm;
    let _e440 = R0_;
    sea = mix(_e435, _e436, (_e437 * smoothstep(0.1f, 0.32f, _e440)));
    let _e445 = sd;
    if (_e445 > 0f) {
        let _e448 = land;
        local = _e448;
    } else {
        let _e449 = sea;
        local = _e449;
    }
    let _e451 = local;
    h_1 = _e451;
    let _e453 = u_1;
    let _e454 = w_1;
    bq = (_e453 + (_e454 * 0.006f));
    let _e460 = bq;
    let _e464 = s_6;
    let _e467 = perlin((_e460 * 44f), 44i, (_e464 + 71i));
    let _e469 = bq;
    let _e473 = s_6;
    let _e476 = perlin((_e469 * 88f), 88i, (_e473 + 72i));
    bar = (1f - (abs((_e467 + (0.4f * _e476))) * 2.6f));
    let _e486 = e;
    let _e487 = nz;
    let _e492 = e;
    shelf = (smoothstep(2.5f, 0.7f, (_e486 + _e487)) * smoothstep(0.12f, 0.4f, _e492));
    let _e496 = sd;
    if (_e496 < 0f) {
        let _e499 = h_1;
        let _e502 = nz;
        let _e507 = bar;
        let _e509 = shelf;
        let _e513 = u_1;
        let _e516 = s_6;
        let _e519 = pfbm(_e513, 12i, 3i, (_e516 + 81i));
        h_1 = mix(_e499, (-0.0004f + (0.0016f * _e502)), ((smoothstep(0.45f, 1f, _e507) * _e509) * smoothstep(-0.25f, 0.3f, _e519)));
    }
    let _e525 = u_1;
    let _e528 = s_6;
    let _e531 = pfbm(_e525, 11i, 4i, (_e528 + 91i));
    bank = smoothstep(0.22f, 0.55f, _e531);
    let _e534 = h_1;
    let _e539 = bank;
    let _e543 = nz;
    let _e548 = bank;
    let _e555 = bank;
    h_1 = max(_e534, ((mix(-0.26f, -0.0062f, smoothstep(0f, 0.8f, _e539)) + ((min(0f, _e543) * 0.02f) * (1f - _e548))) + (0.0042f * smoothstep(0.1f, 0.02f, abs((_e555 - 0.88f))))));
    let _e563 = h_1;
    let _e566 = u_1;
    let _e569 = s_6;
    let _e572 = pfbm(_e566, 40i, 3i, (_e569 + 95i));
    let _e574 = sd;
    o_1 = vec4<f32>(_e563, smoothstep(0.02f, 0.3f, _e572), 0f, _e574);
    return;
}

@fragment
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e3 = o_1;
    return FragmentOutput(_e3);
}

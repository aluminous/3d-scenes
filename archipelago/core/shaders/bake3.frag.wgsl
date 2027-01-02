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
}

@group(0) @binding(0)
var<uniform> global: GlobalsB;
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

fn puff3_(p_2: vec3<f32>, per: i32, s: i32) -> f32 {
    var p_3: vec3<f32>;
    var per_1: i32;
    var s_1: i32;
    var i: vec3<i32>;
    var f: vec3<f32>;
    var m: f32 = 9f;
    var z: i32 = -1i;
    var y: i32;
    var x: i32;
    var h: vec3<f32>;
    var d: vec3<f32>;

    p_3 = p_2;
    per_1 = per;
    s_1 = s;
    let _e6 = p_3;
    let _e7 = per_1;
    p_3 = (_e6 * f32(_e7));
    let _e10 = p_3;
    i = vec3<i32>(floor(_e10));
    let _e14 = p_3;
    f = fract(_e14);
    loop {
        let _e21 = z;
        if !((_e21 < 2i)) {
            break;
        }
        y = -1i;
        loop {
            let _e30 = y;
            if !((_e30 < 2i)) {
                break;
            }
            x = -1i;
            loop {
                let _e39 = x;
                if !((_e39 < 2i)) {
                    break;
                }
                {
                    let _e46 = i;
                    let _e48 = x;
                    let _e50 = per_1;
                    let _e51 = md((_e46.x + _e48), _e50);
                    let _e52 = i;
                    let _e54 = y;
                    let _e56 = per_1;
                    let _e57 = md((_e52.y + _e54), _e56);
                    let _e58 = i;
                    let _e60 = z;
                    let _e62 = per_1;
                    let _e63 = md((_e58.z + _e60), _e62);
                    let _e64 = s_1;
                    let _e69 = h3_(vec3<i32>(_e51, _e57, (_e63 + (_e64 * 64i))));
                    h = _e69;
                    let _e71 = x;
                    let _e72 = y;
                    let _e73 = z;
                    let _e78 = h;
                    let _e80 = f;
                    d = ((vec3<f32>(f32(_e71), f32(_e72), f32(_e73)) + _e78) - _e80);
                    let _e83 = m;
                    let _e84 = d;
                    let _e85 = d;
                    m = min(_e83, dot(_e84, _e85));
                }
                continuing {
                    let _e43 = x;
                    x = (_e43 + 1i);
                }
            }
            continuing {
                let _e34 = y;
                y = (_e34 + 1i);
            }
        }
        continuing {
            let _e25 = z;
            z = (_e25 + 1i);
        }
    }
    let _e89 = m;
    return (1f - min(_e89, 1f));
}

fn main_1() {
    var p_4: vec3<f32>;

    let _e4 = gl_FragCoord_1;
    let _e8 = (_e4.xy / vec2(128f));
    let _e9 = global.uZ;
    p_4 = vec3<f32>(_e8.x, _e8.y, _e9);
    let _e14 = p_4;
    let _e17 = puff3_(_e14, 4i, 1i);
    let _e18 = p_4;
    let _e21 = puff3_(_e18, 8i, 2i);
    let _e22 = p_4;
    let _e25 = puff3_(_e22, 16i, 3i);
    let _e26 = p_4;
    let _e29 = puff3_(_e26, 32i, 4i);
    o = vec4<f32>(_e17, _e21, _e25, _e29);
    return;
}

@fragment
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e3 = o;
    return FragmentOutput(_e3);
}

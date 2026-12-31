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
@group(1) @binding(16)
var T_tC: texture_2d<f32>;
@group(1) @binding(17)
var S_tC: sampler;
@group(1) @binding(18)
var T_tD: texture_2d<f32>;
@group(1) @binding(19)
var S_tD: sampler;
var<private> gl_FragCoord_1: vec4<f32>;
var<private> vZ_1: f32;
var<private> vL_1: f32;
var<private> o: vec4<f32>;

fn FC() -> vec4<f32> {
    let _e3 = gl_FragCoord_1;
    let _e5 = global.uCan;
    let _e7 = gl_FragCoord_1;
    let _e10 = gl_FragCoord_1;
    let _e11 = _e10.zw;
    return vec4<f32>(_e3.x, (_e5.y - _e7.y), _e11.x, _e11.y);
}

fn main_1() {
    var uv: vec2<f32>;
    var a: f32;
    var d: f32;
    var local: f32;
    var vis: f32;
    var c: vec3<f32>;

    let _e15 = FC();
    let _e17 = global.uCan;
    uv = (_e15.xy / _e17);
    let _e20 = uv;
    let _e22 = textureSampleLevel(T_tC, S_tC, _e20, 0f);
    a = _e22.w;
    let _e25 = uv;
    let _e27 = textureSampleLevel(T_tD, S_tD, _e25, 0f);
    d = _e27.x;
    let _e30 = d;
    let _e31 = vZ_1;
    if (_e30 < _e31) {
        let _e34 = a;
        local = (1f - _e34);
    } else {
        local = 1f;
    }
    let _e38 = local;
    vis = _e38;
    let _e40 = global.uShade;
    let _e43 = global.uLit;
    let _e44 = global.uGlow;
    let _e47 = vL_1;
    c = (mix((_e40 * 0.9f), _e43, vec3(_e44)) * _e47);
    let _e50 = c;
    let _e53 = pow(_e50, vec3(0.45454544f));
    let _e54 = vis;
    o = vec4<f32>(_e53.x, _e53.y, _e53.z, (_e54 * 0.92f));
    return;
}

@fragment
fn main(@builtin(position) gl_FragCoord: vec4<f32>, @location(0) vZ: f32, @location(2) vL: f32) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    vZ_1 = vZ;
    vL_1 = vL;
    main_1();
    let _e7 = o;
    return FragmentOutput(_e7);
}

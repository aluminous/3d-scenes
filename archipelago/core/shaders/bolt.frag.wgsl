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
@group(1) @binding(20)
var T_tE: texture_2d<f32>;
@group(1) @binding(21)
var S_tE: sampler;
var<private> gl_FragCoord_1: vec4<f32>;
var<private> vU_1: vec2<f32>;
var<private> vZ_1: f32;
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
    var g: f32;
    var a: f32;
    var v: f32;
    var d: f32;

    let _e11 = FC();
    let _e13 = global.uCan;
    uv = (_e11.xy / _e13);
    let _e16 = uv;
    let _e18 = textureSampleLevel(T_tE, S_tE, _e16, 0f);
    g = abs(_e18.w);
    let _e22 = uv;
    let _e24 = textureSampleLevel(T_tC, S_tC, _e22, 0f);
    a = _e24.w;
    let _e27 = vZ_1;
    let _e30 = vZ_1;
    let _e31 = g;
    let _e37 = a;
    let _e44 = a;
    v = (smoothstep((_e27 - 0.08f), _e30, _e31) * ((1f - (0.55f * smoothstep(0.5f, 0.95f, _e37))) - (0.45f * smoothstep(0.975f, 0.998f, _e44))));
    let _e50 = vU_1;
    d = abs(_e50.y);
    let _e60 = d;
    let _e67 = d;
    let _e69 = d;
    let _e76 = d;
    let _e82 = v;
    let _e84 = global.uB;
    let _e90 = ((((vec3<f32>(1f, 0.98f, 1f) * smoothstep(0.26f, 0.1f, _e60)) + (((vec3<f32>(0.55f, 0.62f, 1f) * exp(((-(_e67) * _e69) * 7f))) * (1f - _e76)) * 0.8f)) * _e82) * min((_e84.z * 1.3f), 1f));
    o = vec4<f32>(_e90.x, _e90.y, _e90.z, 0f);
    return;
}

@fragment
fn main(@builtin(position) gl_FragCoord: vec4<f32>, @location(0) vU: vec2<f32>, @location(1) vZ: f32) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    vU_1 = vU;
    vZ_1 = vZ;
    main_1();
    let _e7 = o;
    return FragmentOutput(_e7);
}

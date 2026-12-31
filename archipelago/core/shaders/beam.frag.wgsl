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
    var v: f32;
    var x: f32;
    var w: f32;
    var k: f32;

    let _e11 = FC();
    let _e13 = global.uCan;
    uv = (_e11.xy / _e13);
    let _e16 = uv;
    let _e18 = textureSampleLevel(T_tE, S_tE, _e16, 0f);
    g = abs(_e18.w);
    let _e22 = vZ_1;
    let _e25 = vZ_1;
    let _e28 = g;
    let _e31 = uv;
    let _e33 = textureSampleLevel(T_tC, S_tC, _e31, 0f);
    v = (smoothstep((_e22 - 0.1f), (_e25 + 0.02f), _e28) * (1f - _e33.w));
    let _e38 = vU_1;
    x = _e38.x;
    let _e42 = vU_1;
    let _e44 = vU_1;
    w = (1f - (_e42.y * _e44.y));
    let _e49 = vU_1;
    let _e52 = vU_1;
    let _e61 = w;
    let _e64 = w;
    let _e67 = x;
    let _e73 = x;
    let _e78 = vZ_1;
    k = ((((((exp(((-(_e49.y) * _e52.y) * 7f)) * 0.55f) + (0.45f * _e61)) * _e64) * pow((1f - _e67), 1.9f)) / (1f + (_e73 * 3f))) * exp(-(pow((_e78 * 0.021f), 1.5f))));
    let _e91 = k;
    let _e93 = v;
    let _e99 = global.uNight;
    let _e101 = ((((vec3<f32>(1f, 0.93f, 0.74f) * _e91) * _e93) * 0.85f) * smoothstep(0.1f, 0.5f, _e99));
    o = vec4<f32>(_e101.x, _e101.y, _e101.z, 0f);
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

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
    uBrush: f32,
    uTan: vec2<f32>,
    uRes: vec2<f32>,
    uW1_: vec2<f32>,
    uW2_: vec2<f32>,
    uShC: vec2<f32>,
    uJit: vec2<f32>,
    uLow: vec2<f32>,
    pTan: vec2<f32>,
    uMove: vec2<f32>,
    uCan: vec2<f32>,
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
@group(1) @binding(22)
var T_tG: texture_2d<f32>;
@group(1) @binding(23)
var S_tG: sampler;
var<private> o: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn sat(x: f32) -> f32 {
    var x_1: f32;

    x_1 = x;
    let _e2 = x_1;
    return clamp(_e2, 0f, 1f);
}

fn main_1() {
    var uv: vec2<f32>;
    var c: vec4<f32>;
    var x_2: vec3<f32>;
    var l: f32;
    var d: f32;

    let _e8 = gl_FragCoord_1;
    let _e10 = global.uRes;
    uv = (_e8.xy / _e10);
    let _e13 = uv;
    let _e15 = textureSampleLevel(T_tC, S_tC, _e13, 0f);
    c = _e15;
    let _e17 = uv;
    let _e19 = textureSampleLevel(T_tG, S_tG, _e17, 0f);
    let _e22 = c;
    let _e26 = c;
    x_2 = ((_e19.xyz * (1f - _e22.w)) + _e26.xyz);
    let _e30 = x_2;
    x_2 = max(_e30, vec3(0f));
    let _e34 = x_2;
    x_2 = (_e34 * 1.06f);
    let _e37 = x_2;
    let _e41 = x_2;
    let _e56 = x_2;
    x_2 = mix(_e37, (vec3(0.7f) + (0.3f * (vec3(1f) - exp((-((_e41 - vec3(0.7f))) / vec3(0.3f)))))), step(vec3(0.7f), _e56));
    let _e60 = x_2;
    x_2 = pow(_e60, vec3(0.45454544f));
    let _e64 = x_2;
    l = dot(_e64, vec3<f32>(0.3f, 0.59f, 0.11f));
    let _e71 = l;
    let _e73 = x_2;
    x_2 = mix(vec3(_e71), _e73, vec3(1.1f));
    let _e77 = uv;
    let _e79 = textureSampleLevel(T_tG, S_tG, _e77, 0f);
    d = _e79.w;
    let _e82 = x_2;
    let _e87 = clamp(_e82, vec3(0f), vec3(1f));
    let _e89 = d;
    let _e92 = c;
    let _e98 = d;
    let _e103 = sat(((_e98 - 500f) / 100f));
    o = vec4<f32>(_e87.x, _e87.y, _e87.z, ((step(499f, _e89) * (1f - _e92.w)) * (1f - (0.8f * _e103))));
    return;
}

@fragment
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e3 = o;
    return FragmentOutput(_e3);
}

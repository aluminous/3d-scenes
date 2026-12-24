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

@group(1) @binding(0)
var T_tT: texture_2d<f32>;
@group(1) @binding(14)
var T_tR: texture_2d<f32>;
@group(1) @binding(15)
var S_tR: sampler;
var<private> o: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn main_1() {
    var t: vec4<f32>;
    var v: f32;
    var h: f32;

    let _e5 = gl_FragCoord_1;
    let _e9 = textureLoad(T_tT, vec2<i32>(_e5.xy), 0i);
    t = _e9;
    let _e11 = gl_FragCoord_1;
    let _e17 = textureSampleLevel(T_tR, S_tR, (_e11.xy / vec2(2048f)), 0f);
    v = _e17.x;
    let _e20 = t;
    h = _e20.x;
    let _e23 = h;
    if (_e23 > 0f) {
        let _e26 = h;
        let _e29 = h;
        let _e33 = v;
        h = max(min(_e26, 0.0022f), (_e29 - (0.011f * smoothstep(0.12f, 0.55f, _e33))));
    }
    let _e38 = h;
    let _e39 = t;
    let _e41 = v;
    let _e42 = t;
    o = vec4<f32>(_e38, _e39.y, _e41, _e42.w);
    return;
}

@fragment
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e3 = o;
    return FragmentOutput(_e3);
}

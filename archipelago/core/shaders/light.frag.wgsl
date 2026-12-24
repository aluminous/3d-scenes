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

var<private> vPC_1: vec2<f32>;
var<private> gl_FragCoord_1: vec4<f32>;
var<private> vC_1: vec3<f32>;
var<private> vA_1: f32;
var<private> o: vec4<f32>;

fn main_1() {
    var q: vec2<f32>;
    var d: f32;

    let _e4 = vPC_1;
    q = ((_e4 * 2f) - vec2(1f));
    let _e11 = q;
    let _e12 = q;
    d = dot(_e11, _e12);
    let _e15 = d;
    if (_e15 > 1f) {
        discard;
    }
    let _e18 = vC_1;
    let _e19 = vA_1;
    let _e22 = d;
    let _e36 = d;
    let _e46 = ((_e18 * _e19) * (vec3((max(0f, (exp((-(_e22) * 4f)) - 0.018f)) * 0.5f)) + ((vec3<f32>(1f, 0.92f, 0.78f) * exp((-(_e36) * 22f))) * 0.85f)));
    o = vec4<f32>(_e46.x, _e46.y, _e46.z, 0f);
    return;
}

@fragment
fn main(@location(0) vPC: vec2<f32>, @builtin(position) gl_FragCoord: vec4<f32>, @location(1) vC: vec3<f32>, @location(2) vA: f32) -> FragmentOutput {
    vPC_1 = vPC;
    gl_FragCoord_1 = gl_FragCoord;
    vC_1 = vC;
    vA_1 = vA;
    main_1();
    let _e9 = o;
    return FragmentOutput(_e9);
}

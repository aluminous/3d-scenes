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
var<private> o: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn main_1() {
    var c: vec2<i32>;
    var m: f32 = -1f;
    var y: i32 = -32i;
    var x: i32;
    var local: f32;

    let _e3 = gl_FragCoord_1;
    c = vec2<i32>(_e3.xy);
    loop {
        let _e11 = y;
        if !((_e11 < 64i)) {
            break;
        }
        x = -32i;
        loop {
            let _e20 = x;
            if !((_e20 < 64i)) {
                break;
            }
            let _e27 = m;
            let _e28 = c;
            let _e31 = x;
            let _e32 = y;
            let _e42 = textureLoad(T_tT, ((((_e28 * 32i) + vec2<i32>(_e31, _e32)) + vec2(2048i)) % vec2(2048i)), 0i);
            m = max(_e27, _e42.x);
            continuing {
                let _e24 = x;
                x = (_e24 + 1i);
            }
        }
        continuing {
            let _e15 = y;
            y = (_e15 + 1i);
        }
    }
    let _e45 = m;
    if (_e45 > -0.03f) {
        let _e48 = m;
        local = (_e48 + 0.045f);
    } else {
        local = 0f;
    }
    let _e53 = local;
    o = vec4<f32>(_e53, 0f, 0f, 1f);
    return;
}

@fragment
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e3 = o;
    return FragmentOutput(_e3);
}
